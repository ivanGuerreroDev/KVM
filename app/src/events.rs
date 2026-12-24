//! Tells the user, or the graphical app, what is going on.

use crate::error::{Error, Problem};
use std::io::Write;
use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Listening(String),
    Connected(String),
    Disconnected,
    /// Whether the client has the pointer now.
    Focus {
        is_remote: bool,
    },
    Problem {
        code: &'static str,
        text: String,
    },
}

impl Event {
    pub fn problem(error: &Error) -> Event {
        let code = error.downcast_ref::<Problem>().map_or("other", |problem| problem.code());
        Event::Problem { code, text: error.to_string() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Sentences for a terminal.
    Text,
    /// One line per event, with its fields between tabs. `docs/ARCHITECTURE.md` lists them.
    Lines,
}

static EVENTS: OnceLock<Sender<Event>> = OnceLock::new();

/// Starts the thread that prints. Events from before this are lost.
pub fn start(style: Style) {
    let (sender, events) = channel();
    if EVENTS.set(sender).is_err() {
        return;
    }
    thread::spawn(move || {
        for event in events {
            let Some(line) = format(&event, style) else { continue };
            // Nobody may be reading any more, and that's no reason to stop sharing.
            let _ = writeln!(std::io::stdout(), "{line}");
        }
    });
}

/// Never waits for whoever reads the output, so the event tap may call this.
pub fn emit(event: Event) {
    if let Some(sender) = EVENTS.get() {
        let _ = sender.send(event);
    }
}

pub fn format(event: &Event, style: Style) -> Option<String> {
    let line = match (style, event) {
        (Style::Text, Event::Listening(address)) => {
            format!(
                "sidehop: listening on {address}\nsidehop: Control + Option + Command + Escape brings the pointer back"
            )
        }
        (Style::Text, Event::Connected(peer)) => format!("sidehop: connected to {peer}"),
        (Style::Text, Event::Disconnected) => "sidehop: disconnected".to_owned(),
        (Style::Text, Event::Focus { .. }) => return None,
        (Style::Text, Event::Problem { text, .. }) => format!("sidehop: {text}"),
        (Style::Lines, Event::Listening(address)) => format!("listening\t{}", one_field(address)),
        (Style::Lines, Event::Connected(peer)) => format!("connected\t{}", one_field(peer)),
        (Style::Lines, Event::Disconnected) => "disconnected".to_owned(),
        (Style::Lines, Event::Focus { is_remote }) => {
            format!("focus\t{}", if *is_remote { "remote" } else { "local" })
        }
        (Style::Lines, Event::Problem { code, text }) => format!("problem\t{code}\t{}", one_field(text)),
    };
    Some(line)
}

fn one_field(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_have_one_event_each() {
        let lines = |event: Event| format(&event, Style::Lines).unwrap();
        assert_eq!(lines(Event::Connected("a\tb\nc".into())), "connected\ta b c");
        assert_eq!(lines(Event::Focus { is_remote: true }), "focus\tremote");
        assert_eq!(lines(Event::Disconnected), "disconnected");
    }

    #[test]
    fn known_problems_have_a_code() {
        let known = Event::problem(&Problem::WrongSecret.into());
        assert!(format(&known, Style::Lines).unwrap().starts_with("problem\twrong-secret\t"));
        let other = Event::problem(&"something else".into());
        assert_eq!(format(&other, Style::Lines).unwrap(), "problem\tother\tsomething else");
    }

    #[test]
    fn a_terminal_does_not_hear_of_each_crossing() {
        assert_eq!(format(&Event::Focus { is_remote: true }, Style::Text), None);
    }
}
