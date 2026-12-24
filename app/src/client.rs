//! The Mac that is controlled from the server.

use crate::error::{Problem, Result};
use crate::events::{self, Event};
use crate::macos::display;
use crate::macos::inject::Injector;
use crate::macos::pasteboard::Pasteboard;
use crate::secret::Secret;
use crate::session::{self, Local};
use crate::stop;
use crate::transport::{self, Role};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const RETRY_INTERVAL: Duration = Duration::from_secs(2);

/// The current connection, for the threads that stop us.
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
pub fn run(server: &str, secret: &Secret, is_child: bool) -> Result<()> {
    let current = Current::default();
    let for_stop = current.clone();
    // Ending the session drops its injector. Otherwise, Control + C typed from the server would kill us with
    // Control still down on this Mac.
    stop::when_asked(is_child, move || for_stop.close())?;
    let pasteboard = Pasteboard::default();
    loop {
        if let Err(error) = connect(server, secret, &pasteboard, &current) {
            events::emit(Event::problem(&error));
        }
        events::emit(Event::Disconnected);
        current.set(None);
        thread::sleep(RETRY_INTERVAL);
    }
}

fn connect(server: &str, secret: &Secret, pasteboard: &Pasteboard, current: &Current) -> Result<()> {
    let stream = open(server)?;
    current.set(Some(stream.try_clone()?));
    let channel = transport::establish(stream, secret, Role::Client)?;
    let mut injector = Injector::new()?;
    let screen = display::main_screen();
    let local = Local { screen, clipboard: pasteboard, is_screen_current: &|| display::main_screen() == screen };
    let on_ready = |_, _| events::emit(Event::Connected(server.to_owned()));
    session::run(channel, &local, on_ready, |message| injector.apply(&message))
}

fn open(server: &str) -> Result<TcpStream> {
    let addresses = server.to_socket_addrs().map_err(|_| Problem::Unreachable)?;
    addresses
        .into_iter()
        .find_map(|address| TcpStream::connect_timeout(&address, CONNECT_TIMEOUT).ok())
        .ok_or_else(|| Problem::Unreachable.into())
}
