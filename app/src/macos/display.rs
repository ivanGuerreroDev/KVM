//! Screens and the cursor.

use crate::error::Result;
use crate::events::{self, Event};
use core_foundation::base::{CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::base::CGError;
use core_graphics::display::CGDisplay;
use core_graphics::geometry::CGPoint;
use sidehop_core::engine::Cursor;
use sidehop_core::switcher::{Rect, Size};

/// The smallest rectangle that has every screen.
pub fn desktop() -> Result<Rect> {
    let displays = CGDisplay::active_displays().map_err(|code| format!("can't list the screens (error {code})"))?;
    displays
        .into_iter()
        .map(|id| {
            let bounds = CGDisplay::new(id).bounds();
            let (left, top) = (bounds.origin.x as i32, bounds.origin.y as i32);
            Rect { left, top, right: left + bounds.size.width as i32, bottom: top + bounds.size.height as i32 }
        })
        .reduce(union)
        .ok_or_else(|| "this Mac has no active screen".into())
}

fn union(a: Rect, b: Rect) -> Rect {
    Rect {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    }
}

pub fn main_screen() -> Size {
    let bounds = CGDisplay::main().bounds();
    Size { width: bounds.size.width as u32, height: bounds.size.height as u32 }
}

/// macOS ignores a background process that hides the cursor, unless its connection has this property.
/// It is private, but every software KVM for macOS relies on it. Without it, the cursor just stays visible.
pub fn allow_hiding_cursor() {
    let name = CFString::from_static_string("SetsCursorInBackground");
    let value = CFBoolean::true_value();
    // SAFETY: the signatures are those that WindowServer's clients use, and both objects outlive the call.
    let code = unsafe {
        let connection = CGSMainConnectionID();
        CGSSetConnectionProperty(connection, connection, name.as_concrete_TypeRef(), value.as_CFTypeRef())
    };
    report(if code == 0 { Ok(()) } else { Err(code) });
}

/// Hiding is counted by macOS, so each `Hide` needs one `Show`. If the process dies, macOS shows the cursor.
pub fn apply(cursor: Cursor) {
    match cursor {
        Cursor::Hide { x, y } => {
            report(CGDisplay::main().hide_cursor());
            report(place(x, y));
        }
        Cursor::Hold { x, y } => report(place(x, y)),
        Cursor::Show { x, y } => {
            report(place(x, y));
            report(CGDisplay::main().show_cursor());
        }
    }
}

/// Disconnecting the mouse from the cursor would be simpler, but it has no effect in a background process.
fn place(x: i32, y: i32) -> std::result::Result<(), CGError> {
    CGDisplay::warp_mouse_cursor_position(CGPoint::new(f64::from(x), f64::from(y)))?;
    // Avoids the pause that macOS adds after moving the cursor.
    CGDisplay::associate_mouse_and_mouse_cursor_position(true)
}

fn report(result: std::result::Result<(), CGError>) {
    if let Err(code) = result {
        events::emit(Event::problem(&format!("can't control the cursor (error {code})").into()));
    }
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGSMainConnectionID() -> i32;
    fn CGSSetConnectionProperty(owner: i32, target: i32, name: CFStringRef, value: CFTypeRef) -> CGError;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_union_covers_both_screens() {
        let main = Rect { left: 0, top: 0, right: 1512, bottom: 982 };
        let left = Rect { left: -1920, top: -100, right: 0, bottom: 980 };
        assert_eq!(union(main, left), Rect { left: -1920, top: -100, right: 1512, bottom: 982 });
    }
}
