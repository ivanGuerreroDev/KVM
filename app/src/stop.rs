//! Stops without leaving a key down or a cursor frozen.

use crate::error::Result;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::io::{ErrorKind, Read};
use std::process;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// How long the session has to end after the cleanup, which releases the keys that it holds.
const GRACE: Duration = Duration::from_millis(500);

/// Runs `clean_up` and exits when a signal asks to. With `is_child`, also when standard input closes, which
/// is how we learn that the graphical app is gone, even if it crashed.
pub fn when_asked(is_child: bool, clean_up: impl Fn() + Send + Sync + 'static) -> Result<()> {
    let clean_up = Arc::new(clean_up);
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM])?;
    let on_signal = Arc::clone(&clean_up);
    thread::spawn(move || {
        if signals.forever().next().is_some() {
            exit_after(&*on_signal);
        }
    });
    if is_child {
        thread::spawn(move || {
            wait_for_end(std::io::stdin());
            exit_after(&*clean_up);
        });
    }
    Ok(())
}

fn exit_after(clean_up: &impl Fn()) -> ! {
    clean_up();
    thread::sleep(GRACE);
    process::exit(0)
}

fn wait_for_end(mut input: impl Read) {
    let mut buffer = [0; 64];
    loop {
        match input.read(&mut buffer) {
            Ok(0) => return,
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::time::Instant;

    const READY: &str = "child is ready";
    const CLEANED: &str = "child cleaned up";
    const TOO_LONG: Duration = Duration::from_secs(20);

    /// Not a test by itself: the others run it as another process, since stopping ends the whole process.
    #[test]
    #[ignore = "the other tests run it"]
    fn child() {
        when_asked(true, || println!("{CLEANED}")).unwrap();
        println!("{READY}");
        thread::sleep(TOO_LONG);
        process::exit(1);
    }

    /// Starts the child, stops it with `stop`, and checks that it cleaned up and ended soon.
    fn check(stop: impl FnOnce(&mut Child)) {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["stop::tests::child", "--exact", "--ignored", "--nocapture"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines().map_while(|line| line.ok());
        assert!(lines.any(|line| line.contains(READY)));
        let start = Instant::now();
        stop(&mut child);
        assert!(lines.any(|line| line.contains(CLEANED)));
        assert!(child.wait().unwrap().success());
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn it_stops_when_the_graphical_app_is_gone() {
        check(|child| drop(child.stdin.take()));
    }

    #[test]
    fn it_stops_when_a_signal_asks() {
        check(|child| {
            let id = child.id().to_string();
            assert!(Command::new("kill").args(["-TERM", &id]).status().unwrap().success());
        });
    }
}
