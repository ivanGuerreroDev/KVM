//! Turns each input event captured on the server into what to send, swallow and do with the cursor.

use crate::inputs::{Input, InputRouter, Target};
use crate::protocol::Message;
use crate::switcher::{Motion, Switcher};

const KEY_ESCAPE: u16 = 53;
const KEYS_COMMAND: [u16; 2] = [55, 54];
const KEYS_OPTION: [u16; 2] = [58, 61];
const KEYS_CONTROL: [u16; 2] = [59, 62];

/// An event from the server's own keyboard or mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Captured {
    Motion { at: (i32, i32), delta: (i32, i32) },
    Button { button: u8, pressed: bool, clicks: u8 },
    Scroll { dx: i32, dy: i32 },
    Key { code: u16, pressed: bool },
}

/// What to do with the server's cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    /// Hold it still while the client has the pointer.
    Freeze,
    /// Let it move again, from this position.
    Release { x: i32, y: i32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub message: Option<Message>,
    /// Whether to hide the event from the server's own apps.
    pub consume: bool,
    pub cursor: Option<Cursor>,
}

impl Step {
    /// Leaves the event alone.
    pub fn pass() -> Step {
        Step { message: None, consume: false, cursor: None }
    }

    fn forward(message: Message) -> Step {
        Step { message: Some(message), consume: true, cursor: None }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Engine {
    router: InputRouter,
    switcher: Option<Switcher>,
}

impl Engine {
    pub fn connect(self, switcher: Switcher) -> Engine {
        Engine { router: self.router, switcher: Some(switcher) }
    }

    /// Forgets the client. Returns what to do with the cursor if the client had the pointer.
    pub fn disconnect(self) -> (Engine, Option<Cursor>) {
        let cursor = match self.switcher {
            Some(switcher) => release(switcher.force_local().1),
            None => None,
        };
        (Engine { router: self.router, switcher: None }, cursor)
    }

    pub fn handle(self, event: Captured) -> (Engine, Step) {
        match event {
            Captured::Motion { at, delta } => self.on_motion(at, delta),
            Captured::Scroll { dx, dy } => {
                let step = if self.is_remote() { Step::forward(Message::Scroll { dx, dy }) } else { Step::pass() };
                (self, step)
            }
            Captured::Button { button, pressed, clicks } => {
                self.on_press(Input::Button(button), pressed, Message::MouseButton { button, pressed, clicks })
            }
            Captured::Key { code, pressed } => {
                if pressed && self.is_emergency(code) {
                    return self.come_back();
                }
                self.on_press(Input::Key(code), pressed, Message::Key { code, pressed })
            }
        }
    }

    fn is_remote(&self) -> bool {
        match &self.switcher {
            Some(switcher) => switcher.is_remote(),
            None => false,
        }
    }

    fn on_motion(self, at: (i32, i32), delta: (i32, i32)) -> (Engine, Step) {
        let Some(switcher) = self.switcher else {
            return (self, Step::pass());
        };
        let (switcher, motion) = switcher.on_motion(at, delta, self.router.has_held_button());
        let step = match motion {
            Motion::Stay => Step::pass(),
            Motion::Enter { x, y } => {
                Step { message: Some(Message::Enter { x, y }), consume: true, cursor: Some(Cursor::Freeze) }
            }
            Motion::Move { x, y } => Step::forward(Message::MouseMove { x, y }),
            Motion::Return { .. } => Step { message: Some(Message::Leave), consume: true, cursor: release(motion) },
        };
        (Engine { router: self.router, switcher: Some(switcher) }, step)
    }

    fn on_press(self, input: Input, is_pressed: bool, message: Message) -> (Engine, Step) {
        let focus = if self.is_remote() { Target::Remote } else { Target::Local };
        let is_connected = self.switcher.is_some();
        let (router, target) = self.router.route(input, is_pressed, focus);
        let step = match target {
            Target::Local => Step::pass(),
            Target::Remote if is_connected => Step::forward(message),
            // The client that got the press is gone, and it released everything by itself.
            Target::Remote => Step { message: None, consume: true, cursor: None },
        };
        (Engine { router, switcher: self.switcher }, step)
    }

    /// Control + Option + Command + Escape, while the client has the pointer.
    fn is_emergency(&self, code: u16) -> bool {
        code == KEY_ESCAPE
            && self.is_remote()
            && self.is_either_held(KEYS_COMMAND)
            && self.is_either_held(KEYS_OPTION)
            && self.is_either_held(KEYS_CONTROL)
    }

    fn is_either_held(&self, keys: [u16; 2]) -> bool {
        let [left, right] = keys;
        self.router.is_held(Input::Key(left)) || self.router.is_held(Input::Key(right))
    }

    fn come_back(self) -> (Engine, Step) {
        let Some(switcher) = self.switcher else {
            return (self, Step::pass());
        };
        let (switcher, motion) = switcher.force_local();
        let step = Step { message: Some(Message::Leave), consume: true, cursor: release(motion) };
        (Engine { router: self.router, switcher: Some(switcher) }, step)
    }
}

fn release(motion: Motion) -> Option<Cursor> {
    match motion {
        Motion::Return { x, y } => Some(Cursor::Release { x, y }),
        _ => None,
    }
}
