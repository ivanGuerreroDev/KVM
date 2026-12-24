//! The system's clipboard. macOS doesn't announce changes, so this compares a counter.

use crate::session::Clipboard;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Password managers mark what shouldn't be kept or shared with these. See nspasteboard.org.
const PRIVATE_TYPES: [&str; 2] = ["org.nspasteboard.ConcealedType", "org.nspasteboard.TransientType"];

#[derive(Default)]
pub struct Pasteboard {
    /// The counter at the last change that we have seen or made.
    seen: Mutex<isize>,
}

impl Pasteboard {
    fn seen(&self) -> MutexGuard<'_, isize> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Clipboard for Pasteboard {
    fn start(&self) {
        *self.seen() = NSPasteboard::generalPasteboard().changeCount();
    }

    fn take_new_text(&self) -> Option<String> {
        let mut seen = self.seen();
        autoreleasepool(|_| {
            let pasteboard = NSPasteboard::generalPasteboard();
            let count = pasteboard.changeCount();
            if count == *seen {
                return None;
            }
            *seen = count;
            let types = pasteboard.types()?;
            if types.iter().any(|kind| PRIVATE_TYPES.contains(&kind.to_string().as_str())) {
                return None;
            }
            // SAFETY: AppKit defines this constant, and we link it.
            let text = pasteboard.stringForType(unsafe { NSPasteboardTypeString })?.to_string();
            // If something else was copied meanwhile, the types that we checked may not be this text's.
            if pasteboard.changeCount() != count {
                return None;
            }
            (!text.is_empty()).then_some(text)
        })
    }

    fn write(&self, text: &str) {
        let mut seen = self.seen();
        autoreleasepool(|_| {
            let pasteboard = NSPasteboard::generalPasteboard();
            pasteboard.clearContents();
            // SAFETY: As above.
            if !pasteboard.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString }) {
                eprintln!("sidehop: can't write to the clipboard");
            }
            // Our own change isn't news, so it never goes back to the other Mac.
            *seen = pasteboard.changeCount();
        });
    }
}
