//! The Mac that is controlled from the server.

use crate::error::Result;
use crate::macos::display;
use crate::macos::inject::Injector;
use crate::macos::pasteboard::Pasteboard;
use crate::secret::Secret;
use crate::session::{self, Local};
use crate::transport::Role;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::net::{TcpStream, ToSocketAddrs};
use std::process;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const RETRY_INTERVAL: Duration = Duration::from_secs(2);
/// How long the session has to release the keys that it holds, once we are told to stop.
const STOP_TIMEOUT: Duration = Duration::from_millis(500);

/// The current connection, for the thread that waits for signals.
#[derive(Clone, Default)]
struct Current(Arc<Mutex<Option<TcpStream>>>);

impl Current {
    fn set(&self, stream: Option<TcpStream>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = stream;
    }

    fn close(&self) {
        if let Some(stream) = self.0.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            session::close(stream);
        }
    }
}

/// Connects again whenever the connection drops, until the process is stopped.
pub fn run(server: &str, secret: &Secret) -> Result<()> {
    let current = Current::default();
    stop_cleanly(current.clone())?;
    let pasteboard = Pasteboard::default();
    loop {
        if let Err(error) = connect(server, secret, &pasteboard, &current) {
            eprintln!("kvm: {server}: {error}");
        }
        current.set(None);
        thread::sleep(RETRY_INTERVAL);
    }
}

/// Without this, Control + C typed from the server would kill us with Control still down on this Mac.
fn stop_cleanly(current: Current) -> Result<()> {
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM])?;
    thread::spawn(move || {
        if signals.forever().next().is_some() {
            // Ending the session drops its injector, which releases everything.
            current.close();
            thread::sleep(STOP_TIMEOUT);
            process::exit(0);
        }
    });
    Ok(())
}

fn connect(server: &str, secret: &Secret, pasteboard: &Pasteboard, current: &Current) -> Result<()> {
    let stream = open(server)?;
    current.set(Some(stream.try_clone()?));
    let mut injector = Injector::new()?;
    let screen = display::main_screen();
    let local = Local {
        secret,
        role: Role::Client,
        screen,
        clipboard: pasteboard,
        is_screen_current: &|| display::main_screen() == screen,
    };
    let on_ready = |_, _| println!("kvm: connected to {server}");
    session::run(stream, &local, on_ready, |message| injector.apply(&message))
}

fn open(server: &str) -> Result<TcpStream> {
    let mut last_error = None;
    for address in server.to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.map_or_else(|| "the name has no address".into(), Into::into))
}
