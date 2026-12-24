//! Creates the input events that the server asks for.

use crate::error::Result;
use crate::macos::modifiers;
use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton, EventField, ScrollEventUnit,
};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;
use sidehop_core::inputs::{HeldInputs, Input};
use sidehop_core::protocol::Message;

const BUTTON_LEFT: u8 = 0;
const BUTTON_RIGHT: u8 = 1;
/// macOS numbers up to 32 buttons.
const MAX_BUTTON: u8 = 31;
const MODIFIER_FLAGS: u64 = modifiers::SHIFT | modifiers::CONTROL | modifiers::OPTION | modifiers::COMMAND;

/// Releases everything that it holds when it is dropped, so that a lost connection leaves no key stuck.
pub struct Injector {
    source: CGEventSource,
    held: HeldInputs,
    at: (i32, i32),
}

impl Injector {
    pub fn new() -> Result<Injector> {
        let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState).map_err(|()| "can't create events")?;
        Ok(Injector { source, held: HeldInputs::default(), at: (0, 0) })
    }

    pub fn apply(&mut self, message: &Message) -> Result<()> {
        match *message {
            Message::Enter { x, y } | Message::MouseMove { x, y } => {
                self.at = (x, y);
                self.move_mouse()
            }
            Message::MouseButton { button, pressed, clicks } if button <= MAX_BUTTON => {
                self.hold(Input::Button(button), pressed);
                self.press_button(button, pressed, clicks)
            }
            Message::Key { code, pressed } => {
                let is_repeat = pressed && self.held.items().contains(&Input::Key(code));
                self.hold(Input::Key(code), pressed);
                self.press_key(code, pressed, is_repeat)
            }
            Message::Scroll { dx, dy } => self.scroll(dx, dy),
            // The pointer stays where it is, and the session handles the other messages.
            _ => Ok(()),
        }
    }

    fn hold(&mut self, input: Input, is_pressed: bool) {
        self.held = std::mem::take(&mut self.held).update(input, is_pressed);
    }

    fn move_mouse(&self) -> Result<()> {
        let held = self.held.items().iter().find_map(|input| match input {
            Input::Button(button) => Some(*button),
            Input::Key(_) => None,
        });
        let kind = match held {
            None => CGEventType::MouseMoved,
            Some(BUTTON_LEFT) => CGEventType::LeftMouseDragged,
            Some(BUTTON_RIGHT) => CGEventType::RightMouseDragged,
            Some(_) => CGEventType::OtherMouseDragged,
        };
        self.post(self.mouse_event(kind, held.unwrap_or(BUTTON_LEFT))?);
        Ok(())
    }

    fn press_button(&self, button: u8, is_pressed: bool, clicks: u8) -> Result<()> {
        let kind = match (button, is_pressed) {
            (BUTTON_LEFT, true) => CGEventType::LeftMouseDown,
            (BUTTON_LEFT, false) => CGEventType::LeftMouseUp,
            (BUTTON_RIGHT, true) => CGEventType::RightMouseDown,
            (BUTTON_RIGHT, false) => CGEventType::RightMouseUp,
            (_, true) => CGEventType::OtherMouseDown,
            (_, false) => CGEventType::OtherMouseUp,
        };
        let event = self.mouse_event(kind, button)?;
        event.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, i64::from(clicks));
        self.post(event);
        Ok(())
    }

    fn mouse_event(&self, kind: CGEventType, button: u8) -> Result<CGEvent> {
        let at = CGPoint::new(f64::from(self.at.0), f64::from(self.at.1));
        let named = match button {
            BUTTON_LEFT => CGMouseButton::Left,
            BUTTON_RIGHT => CGMouseButton::Right,
            _ => CGMouseButton::Center,
        };
        let event = CGEvent::new_mouse_event(self.source.clone(), kind, at, named)
            .map_err(|()| "can't create a mouse event")?;
        event.set_integer_value_field(EventField::MOUSE_EVENT_BUTTON_NUMBER, i64::from(button));
        Ok(event)
    }

    fn press_key(&self, code: u16, is_pressed: bool, is_repeat: bool) -> Result<()> {
        let event = CGEvent::new_keyboard_event(self.source.clone(), code, is_pressed)
            .map_err(|()| "can't create a keyboard event")?;
        event.set_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT, i64::from(is_repeat));
        self.post(event);
        Ok(())
    }

    fn scroll(&self, dx: i32, dy: i32) -> Result<()> {
        let event = CGEvent::new_scroll_event(self.source.clone(), ScrollEventUnit::PIXEL, 2, dy, dx, 0)
            .map_err(|()| "can't create a scroll event")?;
        self.post(event);
        Ok(())
    }

    /// Sets the modifiers that the server holds. The other flags stay, since arrow keys need theirs.
    fn post(&self, event: CGEvent) {
        let held = modifiers::flags_of(self.held.items().iter().filter_map(|input| match input {
            Input::Key(code) => Some(*code),
            Input::Button(_) => None,
        }));
        let flags = (event.get_flags().bits() & !MODIFIER_FLAGS) | held;
        event.set_flags(CGEventFlags::from_bits_retain(flags));
        event.post(CGEventTapLocation::HID);
    }
}

impl Drop for Injector {
    fn drop(&mut self) {
        for input in self.held.items().to_vec() {
            let release = match input {
                Input::Key(code) => Message::Key { code, pressed: false },
                Input::Button(button) => Message::MouseButton { button, pressed: false, clicks: 1 },
            };
            if let Err(error) = self.apply(&release) {
                eprintln!("sidehop: can't release {input:?}: {error}");
            }
        }
    }
}
