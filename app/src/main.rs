#[cfg(not(target_os = "macos"))]
compile_error!("The app only supports macOS for now. The `kvm_core` crate builds anywhere.");

mod cli;
mod client;
mod error;
mod macos;
mod secret;
mod server;
mod session;
mod transport;

use cli::Command;
use error::Result;
use macos::permissions;
use std::io::IsTerminal;
use std::process::ExitCode;
use zeroize::Zeroizing;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse(&arguments).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("kvm: {error}");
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
            println!("Saved to {}. Run `kvm pair` on the other Mac and paste this there:\n", path.display());
            println!("{}\n", *secret::to_hex(&secret));
            println!("Whoever has this secret can control the paired Macs. Don't share it.");
        }
        Command::Pair => {
            secret::save(&path, &secret::parse(&read_secret()?)?)?;
            println!("Paired. Saved to {}.", path.display());
        }
        Command::Serve { listen, side } => {
            let secret = secret::load(&path)?;
            require_permissions(permissions::can_listen() && permissions::can_post())?;
            server::run(listen, side, secret)?;
        }
        Command::Connect { server } => {
            let secret = secret::load(&path)?;
            require_permissions(permissions::can_post())?;
            client::run(&server, &secret)?;
        }
        Command::Doctor => {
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

/// Doesn't show what is pasted in a terminal, where it would stay in the scrollback.
fn read_secret() -> Result<Zeroizing<String>> {
    if std::io::stdin().is_terminal() {
        let prompt = "Paste the secret from `kvm init` and press Return (it won't be shown): ";
        return Ok(Zeroizing::new(rpassword::prompt_password(prompt)?));
    }
    let mut line = Zeroizing::new(String::new());
    std::io::stdin().read_line(&mut line)?;
    Ok(line)
}

fn require_permissions(is_allowed: bool) -> Result<()> {
    if is_allowed {
        return Ok(());
    }
    permissions::request();
    Err("allow your terminal in System Settings > Privacy & Security, under Accessibility and \
         Input Monitoring, and run this again"
        .into())
}
