//! Screens and the cursor.

use crate::error::Result;
use crate::events::{self, Event};
use core_graphics::display::CGDisplay;
use core_graphics::geometry::CGPoint;
use kvm_core::engine::Cursor;
use kvm_core::switcher::{Rect, Size};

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

pub fn apply(cursor: Cursor) {
    let result = match cursor {
        // The mouse still reports how far it moves.
        Cursor::Freeze => CGDisplay::associate_mouse_and_mouse_cursor_position(false),
        // Associating after the warp avoids the pause that macOS adds after one.
        Cursor::Release { x, y } => CGDisplay::warp_mouse_cursor_position(CGPoint::new(f64::from(x), f64::from(y)))
            .and(CGDisplay::associate_mouse_and_mouse_cursor_position(true)),
    };
    if let Err(code) = result {
        events::emit(Event::problem(&format!("can't control the cursor (error {code})").into()));
    }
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
