//! Intercepts the server's keyboard and mouse with an event tap.

use crate::error::Result;
use crate::macos::modifiers;
use core_foundation::runloop::{CFRunLoop, kCFRunLoopCommonModes, kCFRunLoopDefaultMode};
use core_graphics::event::{
    CGEvent, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, CallbackResult,
    EventField,
};
use sidehop_core::engine::Captured;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CHECK_INTERVAL: Duration = Duration::from_millis(250);

/// Calls `on_event` for each input event, and hides from the system those for which it returns `true`.
/// Runs on this thread until the tap can't be created.
pub fn run(on_event: impl Fn(Captured) -> bool + Send + 'static) -> Result<()> {
    let is_disabled = Arc::new(AtomicBool::new(false));
    let was_disabled = Arc::clone(&is_disabled);
    let tap = CGEventTap::new(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        events_of_interest(),
        move |_, kind, event| {
            if matches!(kind, CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput) {
                was_disabled.store(true, Ordering::Relaxed);
                return CallbackResult::Keep;
            }
            match read(kind, event) {
                Some(captured) if on_event(captured) => CallbackResult::Drop,
                _ => CallbackResult::Keep,
            }
        },
    )
    .map_err(|()| "macOS refused to share the keyboard and the mouse; run `sidehop doctor`")?;
    let source = tap.mach_port().create_runloop_source(0).map_err(|()| "can't listen to the event tap")?;
    // SAFETY: Core Foundation defines both modes, and we link it.
    let (common, default) = unsafe { (kCFRunLoopCommonModes, kCFRunLoopDefaultMode) };
    CFRunLoop::get_current().add_source(&source, common);
    tap.enable();
    loop {
        CFRunLoop::run_in_mode(default, CHECK_INTERVAL, false);
        // macOS turns off a tap that was once too slow, and it stays off until we ask.
        if is_disabled.swap(false, Ordering::Relaxed) {
            tap.enable();
        }
    }
}

fn events_of_interest() -> Vec<CGEventType> {
    vec![
        CGEventType::MouseMoved,
        CGEventType::LeftMouseDragged,
        CGEventType::RightMouseDragged,
        CGEventType::OtherMouseDragged,
        CGEventType::LeftMouseDown,
        CGEventType::LeftMouseUp,
        CGEventType::RightMouseDown,
        CGEventType::RightMouseUp,
        CGEventType::OtherMouseDown,
        CGEventType::OtherMouseUp,
        CGEventType::ScrollWheel,
        CGEventType::KeyDown,
        CGEventType::KeyUp,
        CGEventType::FlagsChanged,
    ]
}

/// Returns `None` for what isn't shared, which then stays on this Mac.
fn read(kind: CGEventType, event: &CGEvent) -> Option<Captured> {
    let field = |field| event.get_integer_value_field(field);
    let small = |value: i64| value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    let button = |pressed| {
        let button = u8::try_from(field(EventField::MOUSE_EVENT_BUTTON_NUMBER)).ok()?;
        let clicks = field(EventField::MOUSE_EVENT_CLICK_STATE).clamp(0, i64::from(u8::MAX)) as u8;
        Some(Captured::Button { button, pressed, clicks })
    };
    let code = || u16::try_from(field(EventField::KEYBOARD_EVENT_KEYCODE)).ok();
    match kind {
        CGEventType::MouseMoved
        | CGEventType::LeftMouseDragged
        | CGEventType::RightMouseDragged
        | CGEventType::OtherMouseDragged => {
            let at = event.location();
            let delta = (small(field(EventField::MOUSE_EVENT_DELTA_X)), small(field(EventField::MOUSE_EVENT_DELTA_Y)));
            Some(Captured::Motion { at: (at.x.floor() as i32, at.y.floor() as i32), delta })
        }
        CGEventType::LeftMouseDown | CGEventType::RightMouseDown | CGEventType::OtherMouseDown => button(true),
        CGEventType::LeftMouseUp | CGEventType::RightMouseUp | CGEventType::OtherMouseUp => button(false),
        CGEventType::ScrollWheel => Some(Captured::Scroll {
            dx: small(field(EventField::SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS_2)),
            dy: small(field(EventField::SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS_1)),
        }),
        CGEventType::KeyDown => Some(Captured::Key { code: code()?, pressed: true }),
        CGEventType::KeyUp => Some(Captured::Key { code: code()?, pressed: false }),
        CGEventType::FlagsChanged => {
            let code = code()?;
            let pressed = modifiers::is_down(code, event.get_flags().bits())?;
            Some(Captured::Key { code, pressed })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_graphics::event::{CGEventFlags, CGMouseButton};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    use core_graphics::geometry::CGPoint;

    // These events are only created and never posted, so the tests need no permission.
    fn source() -> CGEventSource {
        CGEventSource::new(CGEventSourceStateID::Private).unwrap()
    }

    #[test]
    fn keys_and_modifiers_are_read() {
        let event = CGEvent::new_keyboard_event(source(), 4, true).unwrap();
        assert_eq!(read(CGEventType::KeyDown, &event), Some(Captured::Key { code: 4, pressed: true }));

        let event = CGEvent::new_keyboard_event(source(), 55, true).unwrap();
        event.set_flags(CGEventFlags::from_bits_retain(modifiers::COMMAND | 0x08));
        assert_eq!(read(CGEventType::FlagsChanged, &event), Some(Captured::Key { code: 55, pressed: true }));
        event.set_flags(CGEventFlags::from_bits_retain(0));
        assert_eq!(read(CGEventType::FlagsChanged, &event), Some(Captured::Key { code: 55, pressed: false }));
    }

    #[test]
    fn mouse_events_are_read() {
        let at = CGPoint::new(10.9, -0.5);
        let event = CGEvent::new_mouse_event(source(), CGEventType::MouseMoved, at, CGMouseButton::Left).unwrap();
        event.set_integer_value_field(EventField::MOUSE_EVENT_DELTA_X, 7);
        event.set_integer_value_field(EventField::MOUSE_EVENT_DELTA_Y, -2);
        let Some(Captured::Motion { at, delta }) = read(CGEventType::MouseMoved, &event) else { panic!() };
        assert_eq!((at, delta), ((10, -1), (7, -2)));

        event.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, 2);
        event.set_integer_value_field(EventField::MOUSE_EVENT_BUTTON_NUMBER, 1);
        let read = read(CGEventType::RightMouseDown, &event);
        assert_eq!(read, Some(Captured::Button { button: 1, pressed: true, clicks: 2 }));
    }
}
