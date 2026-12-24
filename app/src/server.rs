//! The Mac that has the physical keyboard and mouse.

use crate::error::{Error, Problem, Result};
use crate::events::{self, Event};
use crate::macos::pasteboard::Pasteboard;
use crate::macos::{capture, display};
use crate::secret::Secret;
use crate::session::{self, Link, Local};
use crate::stop;
use crate::transport::{self, Role};
use sidehop_core::engine::{Captured, Cursor, Engine};
use sidehop_core::protocol::Message;
use sidehop_core::switcher::{Rect, Side, Size, Switcher};
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

const ACCEPT_RETRY: Duration = Duration::from_secs(1);

/// What the event tap and the connection's thread share.
#[derive(Default)]
struct State {
    engine: Engine,
    link: Option<Link>,
}

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<State>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn connect(&self, switcher: Switcher, link: Link) {
        let mut state = self.lock();
        let engine = std::mem::take(&mut state.engine).connect(switcher);
        *state = State { engine, link: Some(link) };
    }

    fn disconnect(&self) {
        disconnect(&mut self.lock());
    }

    /// Runs on the event tap, so it must never wait for the network.
    fn handle(&self, event: Captured) -> bool {
        let mut state = self.lock();
        let (engine, step) = std::mem::take(&mut state.engine).handle(event);
        state.engine = engine;
        if let Some(cursor) = step.cursor {
            move_cursor(cursor);
        }
        let is_lost = match (step.message, &state.link) {
            (Some(message), Some(link)) => !link.try_send(message),
            _ => false,
        };
        if is_lost {
            // The network has stalled or the session is over, so the user gets this Mac back at once.
            disconnect(&mut state);
        }
        step.consume
    }
}

fn disconnect(state: &mut State) {
    let (engine, cursor) = std::mem::take(&mut state.engine).disconnect();
    *state = State { engine, link: None };
    if let Some(cursor) = cursor {
        move_cursor(cursor);
    }
}

fn move_cursor(cursor: Cursor) {
    display::apply(cursor);
    match cursor {
        Cursor::Hide { .. } => events::emit(Event::Focus { is_remote: true }),
        Cursor::Show { .. } => events::emit(Event::Focus { is_remote: false }),
        Cursor::Hold { .. } => {}
    }
}

/// Serves one client at a time, until the process is stopped.
pub fn run(listen: SocketAddr, side: Side, secret: Secret, is_child: bool) -> Result<()> {
    let listener = TcpListener::bind(listen).map_err(|error| match error.kind() {
        ErrorKind::AddrInUse => Problem::PortInUse.into(),
        _ => Error::from(format!("can't listen on {listen}: {error}")),
    })?;
    display::allow_hiding_cursor();
    let shared = Shared::default();
    let for_stop = shared.clone();
    stop::when_asked(is_child, move || for_stop.disconnect())?;
    events::emit(Event::Listening(listen.to_string()));
    let for_clients = shared.clone();
    thread::spawn(move || accept_all(&listener, side, &secret, &for_clients));
    capture::run(move |event| shared.handle(event))
}

fn accept_all(listener: &TcpListener, side: Side, secret: &Secret, shared: &Shared) {
    let pasteboard = Pasteboard::default();
    loop {
        match listener.accept() {
            Ok((stream, address)) => {
                let result = serve(stream, address, side, secret, shared, &pasteboard);
                shared.disconnect();
                if let Err(error) = result {
                    events::emit(Event::problem(&error));
                }
                events::emit(Event::Disconnected);
            }
            Err(error) => {
                events::emit(Event::problem(&format!("can't accept a connection: {error}").into()));
                thread::sleep(ACCEPT_RETRY);
            }
        }
    }
}

fn serve(
    stream: TcpStream,
    address: SocketAddr,
    side: Side,
    secret: &Secret,
    shared: &Shared,
    pasteboard: &Pasteboard,
) -> Result<()> {
    let channel = transport::establish(stream, secret, Role::Server)?;
    // Not before the handshake, since a client takes a hang-up during it for a wrong secret.
    let desktop = display::desktop()?;
    let on_ready = |link, remote| {
        shared.connect(Switcher::new(desktop, remote, side), link);
        events::emit(Event::Connected(address.ip().to_string()));
    };
    // With every screen asleep there is no desktop to compare, and that isn't a change.
    let is_screen_current = || display::desktop().map_or(true, |now| now == desktop);
    let local = Local { screen: size_of(desktop), clipboard: pasteboard, is_screen_current: &is_screen_current };
    session::run(channel, &local, on_ready, refuse_input)
}

/// Only the server's keyboard and mouse are shared, so a client has no input to send.
fn refuse_input(message: Message) -> Result<()> {
    // Its content may be private, so it isn't in the error.
    drop(message);
    Err("the client sent a message that only a server may send".into())
}

fn size_of(rect: Rect) -> Size {
    Size { width: rect.right.abs_diff(rect.left), height: rect.bottom.abs_diff(rect.top) }
}
