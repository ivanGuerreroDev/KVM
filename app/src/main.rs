#[cfg(not(target_os = "macos"))]
compile_error!("The app only supports macOS for now. The `sidehop_core` crate builds anywhere.");

mod cli;
mod client;
mod error;
mod events;
mod macos;
mod secret;
mod server;
mod session;
mod stop;
mod transport;

use cli::Command;
use error::{Problem, Result};
use events::{Event, Style};
use macos::permissions;
use secret::Secret;
use std::io::IsTerminal;
use std::path::Path;
use std::process::ExitCode;
use zeroize::Zeroizing;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse(&arguments).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sidehop: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<()> {
    let path = secret::default_path()?;
    match command {
        Command::Help => println!("{}", cli::USAGE),
        Command::Init => {
            let secret = secret::generate()?;
            secret::save(&path, &secret)?;
            println!("Saved to {}. Run `sidehop pair` on the other Mac and paste this there:\n", path.display());
            println!("{}\n", *secret::to_hex(&secret));
            println!("Whoever has this secret can control the paired Macs. Don't share it.");
        }
        Command::Pair => {
            secret::save(&path, &secret::parse(&read_secret()?)?)?;
            println!("Paired. Saved to {}.", path.display());
        }
        Command::Invite => println!("{}", *secret::to_hex(&secret::load_or_create(&path)?)),
        Command::Unpair => secret::delete(&path)?,
        Command::Serve { listen, side, is_child } => {
            let is_allowed = permissions::can_listen() && permissions::can_post();
            report(is_child, || server::run(listen, side, prepare(&path, is_allowed, is_child)?, is_child))?;
        }
        Command::Connect { server, is_child } => {
            let is_allowed = permissions::can_post();
            report(is_child, || client::run(&server, &prepare(&path, is_allowed, is_child)?, is_child))?;
        }
        Command::Doctor { is_child: true } => {
            println!("listen\t{}", permissions::can_listen());
            println!("post\t{}", permissions::can_post());
            println!("paired\t{}", secret::load(&path).is_ok());
        }
        Command::Doctor { is_child: false } => {
            let describe = |is_fine| if is_fine { "ok" } else { "missing" };
            println!("Input Monitoring (server only): {}", describe(permissions::can_listen()));
            println!("Accessibility: {}", describe(permissions::can_post()));
            match secret::load(&path) {
                Ok(_) => println!("Secret: ok"),
                Err(error) => println!("Secret: {error}"),
            }
        }
    }
    Ok(())
}

/// Reports events while `work` runs. The graphical app gets the final error as an event too.
fn report(is_child: bool, work: impl FnOnce() -> Result<()>) -> Result<()> {
    events::start(if is_child { Style::Lines } else { Style::Text });
    let result = work();
    if let (true, Err(error)) = (is_child, &result) {
        // The events' thread may not get to print before we exit, so this doesn't go through it.
        println!("{}", events::format(&Event::problem(error), Style::Lines).unwrap_or_default());
    }
    result
}

fn prepare(path: &Path, is_allowed: bool, is_child: bool) -> Result<Secret> {
    let secret = secret::load(path)?;
    if is_allowed {
        return Ok(secret);
    }
    // The graphical app asks by itself, at a better time.
    if !is_child {
        permissions::request();
    }
    Err(Problem::Permission.into())
}

/// Doesn't show what is pasted in a terminal, where it would stay in the scrollback.
fn read_secret() -> Result<Zeroizing<String>> {
    if std::io::stdin().is_terminal() {
        let prompt = "Paste the secret from `sidehop init` and press Return (it won't be shown): ";
        return Ok(Zeroizing::new(rpassword::prompt_password(prompt)?));
    }
    let mut line = Zeroizing::new(String::new());
    std::io::stdin().read_line(&mut line)?;
    Ok(line)
}
