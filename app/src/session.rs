//! What a connection does on either side: greets, keeps itself alive and shares the clipboard.

use crate::error::{Error, Problem, Result};
use crate::events::{self, Event};
use crate::transport::{Channel, Receiver, Sender};
use sidehop_core::clipboard::{Assembler, split};
use sidehop_core::protocol::{Message, PROTOCOL_VERSION};
use sidehop_core::switcher::Size;
use std::net::{Shutdown, TcpStream};
use std::sync::mpsc::{Receiver as Queue, RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::Duration;

const PING_INTERVAL: Duration = Duration::from_secs(1);
const WATCH_INTERVAL: Duration = Duration::from_millis(300);
/// If this many messages are waiting, the network has stalled.
const QUEUE_LENGTH: usize = 1024;

/// Sends messages from outside the session's own threads.
pub struct Link {
    outbox: SyncSender<Message>,
    stream: TcpStream,
}

impl Link {
    /// Never waits. If the message can't be queued, this ends the whole session and returns `false`, since a
    /// peer that missed a message could be left with a key down.
    pub fn try_send(&self, message: Message) -> bool {
        let is_queued = self.outbox.try_send(message).is_ok();
        if !is_queued {
            close(&self.stream);
        }
        is_queued
    }
}

/// Ends the session: every read and write on this connection now fails. It may be closed already.
pub fn close(stream: &TcpStream) {
    let _ = stream.shutdown(Shutdown::Both);
}

/// This Mac's side of a session.
pub struct Local<'a, C> {
    pub screen: Size,
    pub clipboard: &'a C,
    /// Whether the screens are still as they were at the start. If not, the session ends, and the next one
    /// greets with the new size.
    pub is_screen_current: &'a (dyn Fn() -> bool + Sync),
}

pub trait Clipboard: Sync {
    /// Forgets what was copied before the session, so that it isn't shared.
    fn start(&self);
    /// Returns the text that the user has copied since the last call, if any.
    fn take_new_text(&self) -> Option<String>;
    fn write(&self, text: &str);
}

/// Handles one connection, after its handshake, until it ends. `on_ready` gets the peer's screen and a way to send messages,
/// and `on_message` gets every message that isn't about the session itself.
pub fn run<C: Clipboard>(
    channel: Channel,
    local: &Local<C>,
    on_ready: impl FnOnce(Link, Size),
    on_message: impl FnMut(Message) -> Result<()>,
) -> Result<()> {
    let Channel { mut sender, mut receiver, stream: closer } = channel;
    let link_stream = closer.try_clone()?;
    let Size { width, height } = local.screen;
    sender.send(&Message::Hello { version: PROTOCOL_VERSION, width, height })?;
    let peer = greet(&mut receiver)?;
    let (outbox, queue) = sync_channel(QUEUE_LENGTH);
    let (stop, stopped) = sync_channel::<()>(0);
    local.clipboard.start();

    thread::scope(|scope| {
        let closer = &closer;
        scope.spawn(move || {
            if let Err(error) = write_all(sender, &queue) {
                report(format!("can't send: {error}"));
            }
            // This also ends the reader, which reports the end of the session.
            close(closer);
        });
        let watcher_outbox = outbox.clone();
        scope.spawn(move || {
            watch(local, &watcher_outbox, &stopped);
            close(closer);
        });
        on_ready(Link { outbox, stream: link_stream }, peer);
        let result = read_all(receiver, local.clipboard, on_message);
        // The other two threads end here, since the scope waits for them.
        close(closer);
        drop(stop);
        result
    })
}

fn report(error: impl Into<Error>) {
    events::emit(Event::problem(&error.into()));
}

fn greet(receiver: &mut Receiver) -> Result<Size> {
    match receiver.receive()? {
        Message::Hello { version: PROTOCOL_VERSION, width, height } => Ok(Size { width, height }),
        Message::Hello { .. } => Err(Problem::Version.into()),
        _ => Err("the peer didn't greet".into()),
    }
}

fn write_all(mut sender: Sender, queue: &Queue<Message>) -> Result<()> {
    loop {
        match queue.recv_timeout(PING_INTERVAL) {
            Ok(message) => sender.send(&message)?,
            Err(RecvTimeoutError::Timeout) => sender.send(&Message::Ping)?,
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

/// Shares what the user copies, until the session stops or the screens change.
fn watch<C: Clipboard>(local: &Local<C>, outbox: &SyncSender<Message>, stopped: &Queue<()>) {
    let mut id = 0_u32;
    while stopped.recv_timeout(WATCH_INTERVAL) == Err(RecvTimeoutError::Timeout) {
        if !(local.is_screen_current)() {
            report("this Mac's screens changed, so the session starts again");
            return;
        }
        let Some(text) = local.clipboard.take_new_text() else { continue };
        id = id.wrapping_add(1);
        let Ok(chunks) = split(id, text.as_bytes()) else {
            report("the copied text is too long to share");
            continue;
        };
        for chunk in chunks {
            if outbox.send(chunk).is_err() {
                return;
            }
        }
    }
}

fn read_all(
    mut receiver: Receiver,
    clipboard: &impl Clipboard,
    mut on_message: impl FnMut(Message) -> Result<()>,
) -> Result<()> {
    let mut assembler = Assembler::default();
    loop {
        match receiver.receive()? {
            Message::Ping => {}
            Message::ClipboardChunk { id, total, offset, data } => {
                let (next, text) = assembler
                    .accept(id, total, offset, &data)
                    .map_err(|error| format!("invalid clipboard transfer: {error:?}"))?;
                assembler = next;
                if let Some(text) = text {
                    clipboard.write(&String::from_utf8(text)?);
                }
            }
            message => on_message(message)?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::{self, Role};
    use std::io::Read;
    use std::net::TcpListener;
    use std::sync::Mutex;
    use std::sync::mpsc::channel;
    use std::time::Instant;
    use zeroize::Zeroizing;

    const SCREEN: Size = Size { width: 1000, height: 500 };

    #[derive(Default)]
    struct FakeClipboard {
        copied: Mutex<Option<String>>,
        written: Mutex<Vec<String>>,
    }

    impl Clipboard for FakeClipboard {
        fn start(&self) {}
        fn take_new_text(&self) -> Option<String> {
            self.copied.lock().unwrap().take()
        }
        fn write(&self, text: &str) {
            self.written.lock().unwrap().push(text.to_owned());
        }
    }

    fn local<'a>(
        clipboard: &'a FakeClipboard,
        is_screen_current: &'a (dyn Fn() -> bool + Sync),
    ) -> Local<'a, FakeClipboard> {
        Local { screen: SCREEN, clipboard, is_screen_current }
    }

    fn establish(stream: TcpStream, role: Role) -> Channel {
        transport::establish(stream, &Zeroizing::new([7; 32]), role).unwrap()
    }

    fn connected_streams() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        (listener.accept().unwrap().0, client)
    }

    #[test]
    fn a_session_shares_the_clipboard_and_input_and_ends_on_both_sides() {
        let (server_stream, client_stream) = connected_streams();
        let hang_up = server_stream.try_clone().unwrap();
        let text = "ñandú 🦤 ".repeat(10_000);
        let ours = FakeClipboard { copied: Mutex::new(Some(text.clone())), ..Default::default() };
        let theirs = FakeClipboard::default();
        let (got_key, key) = channel();

        thread::scope(|scope| {
            let client = scope.spawn(|| {
                let on_message = |message| Ok(got_key.send(message)?);
                let local = local(&theirs, &|| true);
                run(establish(client_stream, Role::Client), &local, |_, peer| assert_eq!(peer, SCREEN), on_message)
            });
            let server = scope.spawn(|| {
                let on_ready = |link: Link, _| assert!(link.try_send(Message::Key { code: 4, pressed: true }));
                run(establish(server_stream, Role::Server), &local(&ours, &|| true), on_ready, |_| Ok(()))
            });

            assert_eq!(key.recv_timeout(Duration::from_secs(5)).unwrap(), Message::Key { code: 4, pressed: true });
            for _ in 0..50 {
                if !theirs.written.lock().unwrap().is_empty() {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
            assert_eq!(*theirs.written.lock().unwrap(), [text]);
            close(&hang_up);
            assert!(server.join().unwrap().is_err() && client.join().unwrap().is_err());
        });
    }

    #[test]
    fn a_full_queue_ends_the_session() {
        let (stream, mut peer) = connected_streams();
        let (outbox, _queue) = sync_channel(1);
        let link = Link { outbox, stream };
        assert!(link.try_send(Message::Ping));
        assert!(!link.try_send(Message::Ping));
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        assert_eq!(peer.read(&mut [0]).unwrap(), 0, "the peer must see that the connection is closed");
    }

    #[test]
    fn a_change_of_screens_ends_the_session_on_both_sides() {
        let (server_stream, client_stream) = connected_streams();
        let (ours, theirs) = (FakeClipboard::default(), FakeClipboard::default());
        let start = Instant::now();
        thread::scope(|scope| {
            let client = scope.spawn(|| {
                run(establish(client_stream, Role::Client), &local(&theirs, &|| true), |_, _| (), |_| Ok(()))
            });
            let server = local(&ours, &|| false);
            assert!(run(establish(server_stream, Role::Server), &server, |_, _| (), |_| Ok(())).is_err());
            assert!(client.join().unwrap().is_err());
        });
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}
