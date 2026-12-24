//! The two permissions that macOS asks the user for, under Privacy & Security.

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
}

/// Input Monitoring: reading the keyboard and the mouse.
pub fn can_listen() -> bool {
    // SAFETY: These four functions take nothing and may be called at any time.
    unsafe { CGPreflightListenEventAccess() }
}

/// Accessibility: swallowing and creating events.
pub fn can_post() -> bool {
    // SAFETY: As above.
    unsafe { CGPreflightPostEventAccess() }
}

/// Shows the system's dialogs for what is missing.
pub fn request() {
    // SAFETY: As above.
    unsafe {
        if !CGPreflightListenEventAccess() {
            CGRequestListenEventAccess();
        }
        if !CGPreflightPostEventAccess() {
            CGRequestPostEventAccess();
        }
    }
}
