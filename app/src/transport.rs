//! Encrypted and mutually authenticated messages over TCP, with Noise. See `docs/PROTOCOL.md`.

use crate::error::{Problem, Result};
use crate::secret::Secret;
use sidehop_core::protocol::{MAX_CHUNK, Message};
use snow::{Builder, HandshakeState, StatelessTransportState};
use std::fmt;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const NOISE_PATTERN: &str = "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s";
/// Binds the handshake to this protocol and its version.
const PROLOGUE: &[u8] = b"ivanGuerreroDev/Sidehop 1";
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// Several times longer than the interval between pings.
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(5);
/// An ephemeral public key and an authentication tag.
const HANDSHAKE_LENGTH: usize = 32 + TAG_LENGTH;
const TAG_LENGTH: usize = 16;
/// The shortest message is a tag alone, and the longest is a full clipboard chunk after its tag and three numbers.
const MIN_FRAME: usize = 1 + TAG_LENGTH;
const MAX_FRAME: usize = 1 + 3 * 4 + MAX_CHUNK + TAG_LENGTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Server,
    Client,
}

#[derive(Debug)]
struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the peer closed the connection")
    }
}

impl std::error::Error for Closed {}

pub struct Sender {
    stream: TcpStream,
    state: Arc<StatelessTransportState>,
    nonce: u64,
}

pub struct Receiver {
    stream: TcpStream,
    state: Arc<StatelessTransportState>,
    nonce: u64,
    /// How long a whole frame may take, with the wait for it.
    timeout: Duration,
}

/// A connection whose peer has the same secret.
pub struct Channel {
    pub sender: Sender,
    pub receiver: Receiver,
    /// To close the connection from any thread.
    pub stream: TcpStream,
}

/// Runs the handshake, which fails unless the peer has the same secret.
pub fn establish(stream: TcpStream, secret: &Secret, role: Role) -> Result<Channel> {
    stream.set_nodelay(true)?;
    stream.set_write_timeout(Some(IDLE_TIMEOUT))?;
    let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
    let builder = Builder::new(NOISE_PATTERN.parse()?).prologue(PROLOGUE)?.psk(0, secret)?;
    let state = match role {
        Role::Client => {
            let mut state = builder.build_initiator()?;
            write_handshake(&stream, &mut state)?;
            // A server hangs up at once if it can't read our message, which means that the secrets differ.
            read_handshake(&stream, &mut state, deadline).map_err(|error| match error.downcast_ref::<Closed>() {
                Some(Closed) => Problem::WrongSecret.into(),
                None => error,
            })?;
            state
        }
        Role::Server => {
            let mut state = builder.build_responder()?;
            read_handshake(&stream, &mut state, deadline)?;
            write_handshake(&stream, &mut state)?;
            state
        }
    };
    let state = Arc::new(state.into_stateless_transport_mode()?);
    let sender = Sender { stream: stream.try_clone()?, state: Arc::clone(&state), nonce: 0 };
    let receiver = Receiver { stream: stream.try_clone()?, state, nonce: 0, timeout: IDLE_TIMEOUT };
    Ok(Channel { sender, receiver, stream })
}

fn write_handshake(mut stream: &TcpStream, state: &mut HandshakeState) -> Result<()> {
    let mut message = [0; HANDSHAKE_LENGTH];
    let length = state.write_message(&[], &mut message)?;
    stream.write_all(&message[..length])?;
    Ok(())
}

fn read_handshake(stream: &TcpStream, state: &mut HandshakeState, deadline: Instant) -> Result<()> {
    let mut message = [0; HANDSHAKE_LENGTH];
    read_exact_by(stream, &mut message, deadline)?;
    let mut payload = [0; HANDSHAKE_LENGTH];
    state.read_message(&message, &mut payload).map_err(|_| Problem::WrongSecret)?;
    Ok(())
}

/// Unlike a read timeout, the deadline covers the whole buffer. Otherwise anyone on the network could stall us
/// by sending a byte at a time.
fn read_exact_by(mut stream: &TcpStream, buffer: &mut [u8], deadline: Instant) -> Result<()> {
    let mut filled = 0;
    while filled < buffer.len() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the peer took too long".into());
        }
        stream.set_read_timeout(Some(left))?;
        match stream.read(&mut buffer[filled..]) {
            Ok(0) => return Err(Closed.into()),
            Err(error) if error.kind() == ErrorKind::ConnectionReset => return Err(Closed.into()),
            Ok(count) => filled += count,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Err("the peer took too long".into());
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

impl Sender {
    pub fn send(&mut self, message: &Message) -> Result<()> {
        let plain = Zeroizing::new(message.encode());
        let mut frame = vec![0; 2 + plain.len() + TAG_LENGTH];
        let length = self.state.write_message(self.nonce, &plain, &mut frame[2..])?;
        frame[..2].copy_from_slice(&u16::try_from(length)?.to_be_bytes());
        // First of all, so that no error can lead to using a nonce twice.
        self.nonce += 1;
        self.stream.write_all(&frame)?;
        Ok(())
    }
}

impl Receiver {
    pub fn receive(&mut self) -> Result<Message> {
        let deadline = Instant::now() + self.timeout;
        let mut header = [0; 2];
        read_exact_by(&self.stream, &mut header, deadline)?;
        // Nothing authenticates the length by itself, so don't wait for a frame that can't be valid.
        let length = usize::from(u16::from_be_bytes(header));
        if !(MIN_FRAME..=MAX_FRAME).contains(&length) {
            return Err("invalid frame length".into());
        }
        let mut frame = vec![0; length];
        read_exact_by(&self.stream, &mut frame, deadline)?;
        let mut plain = Zeroizing::new(vec![0; length]);
        let length = self.state.read_message(self.nonce, &frame, &mut plain)?;
        self.nonce += 1;
        Message::decode(&plain[..length]).map_err(|error| format!("invalid message: {error:?}").into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sidehop_core::clipboard::split;
    use std::net::TcpListener;
    use std::thread;

    type Ends = (Result<(Sender, Receiver)>, Result<(Sender, Receiver)>);

    fn ends(channel: Channel) -> (Sender, Receiver) {
        (channel.sender, channel.receiver)
    }

    fn connect(server: [u8; 32], client: [u8; 32]) -> Ends {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let stream = listener.accept().unwrap().0;
            establish(stream, &Zeroizing::new(server), Role::Server)
        });
        let client = establish(TcpStream::connect(address).unwrap(), &Zeroizing::new(client), Role::Client);
        (server.join().unwrap().map(ends), client.map(ends))
    }

    #[test]
    fn messages_arrive_in_both_directions() {
        let (server, client) = connect([7; 32], [7; 32]);
        let ((mut to_client, mut from_client), (mut to_server, mut from_server)) = (server.unwrap(), client.unwrap());
        for code in 0..100 {
            to_client.send(&Message::Key { code, pressed: true }).unwrap();
            assert_eq!(from_server.receive().unwrap(), Message::Key { code, pressed: true });
        }
        for chunk in split(1, &[9; 100_000]).unwrap() {
            to_server.send(&chunk).unwrap();
            assert_eq!(from_client.receive().unwrap(), chunk);
        }
    }

    #[test]
    fn a_different_secret_is_refused_by_both_sides() {
        let (server, client) = connect([7; 32], [8; 32]);
        for error in [server.err().unwrap(), client.err().unwrap()] {
            assert_eq!(error.downcast_ref(), Some(&Problem::WrongSecret));
        }
    }

    #[test]
    fn tampered_and_replayed_frames_are_refused() {
        for is_replay in [true, false] {
            let (server, client) = connect([7; 32], [7; 32]);
            let (mut to_client, mut from_server) = (server.unwrap().0, client.unwrap().1);
            let plain = Message::Ping.encode();
            let mut frame = vec![0; plain.len() + TAG_LENGTH];
            to_client.state.write_message(0, &plain, &mut frame).unwrap();
            let header = (frame.len() as u16).to_be_bytes();
            let mut send = |frame: &[u8]| to_client.stream.write_all(&[&header, frame].concat()).unwrap();
            if is_replay {
                send(&frame);
                assert_eq!(from_server.receive().unwrap(), Message::Ping);
            } else {
                frame[0] ^= 1;
            }
            send(&frame);
            assert!(from_server.receive().is_err());
        }
    }

    /// Sends `bytes` one at a time, each well within the timeout, and returns how long the receiver put up with it.
    fn trickle(bytes: Vec<u8>) -> Duration {
        let (server, client) = connect([7; 32], [7; 32]);
        let (to_client, mut from_server) = (server.unwrap().0, client.unwrap().1);
        from_server.timeout = Duration::from_millis(300);
        thread::spawn(move || {
            for byte in bytes {
                if (&to_client.stream).write_all(&[byte]).is_err() {
                    return;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
        let start = Instant::now();
        assert!(from_server.receive().is_err());
        start.elapsed()
    }

    #[test]
    fn a_peer_cannot_stall_the_session_by_trickling_a_frame() {
        assert!(trickle([vec![0, 100], vec![0; 30]].concat()) < Duration::from_secs(1));
    }

    #[test]
    fn impossible_lengths_are_refused_at_once() {
        for length in [0, TAG_LENGTH as u16, u16::MAX] {
            assert!(trickle(length.to_be_bytes().to_vec()) < Duration::from_millis(250), "{length}");
        }
    }
}
