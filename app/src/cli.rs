//! The command line.

use crate::error::Result;
use sidehop_core::switcher::Side;
use std::net::SocketAddr;

pub const DEFAULT_PORT: u16 = 24_850;

pub const USAGE: &str = "\
Share one keyboard, mouse and clipboard between two Macs.

Usage:
  sidehop init                                Create the secret and show it, on the first Mac
  sidehop pair                                Read that secret from standard input, on the other Mac
  sidehop serve [--side SIDE] [--listen ADDR] Share this Mac's keyboard and mouse
  sidehop connect HOST[:PORT]                 Let a server control this Mac
  sidehop doctor                              Check this Mac's permissions and secret
  sidehop invite                              Show the secret again, or create it
  sidehop unpair                              Forget the secret

SIDE is where the other Mac is: left, right (the default), top or bottom.
ADDR is 0.0.0.0:24850 by default.
serve, connect and doctor take --ui, which is for the graphical app.";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Init,
    Pair,
    Invite,
    Unpair,
    Serve { listen: SocketAddr, side: Side, is_child: bool },
    Connect { server: String, is_child: bool },
    Doctor { is_child: bool },
    Help,
}

pub fn parse(arguments: &[String]) -> Result<Command> {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let (words, is_child) = match words.as_slice() {
        [command @ ("serve" | "connect" | "doctor"), "--ui", rest @ ..] => ([&[*command], rest].concat(), true),
        _ => (words, false),
    };
    match words.as_slice() {
        [] | ["help" | "-h" | "--help"] => Ok(Command::Help),
        ["init"] => Ok(Command::Init),
        ["pair"] => Ok(Command::Pair),
        ["invite"] => Ok(Command::Invite),
        ["unpair"] => Ok(Command::Unpair),
        ["doctor"] => Ok(Command::Doctor { is_child }),
        ["connect", server] => Ok(Command::Connect { server: with_port(server), is_child }),
        ["serve", options @ ..] => parse_serve(options, is_child),
        _ => Err("unknown command or arguments; see `sidehop help`".into()),
    }
}

fn parse_serve(options: &[&str], is_child: bool) -> Result<Command> {
    let mut listen = SocketAddr::from(([0, 0, 0, 0], DEFAULT_PORT));
    let mut side = Side::Right;
    for option in options.chunks(2) {
        match option {
            ["--side", value] => side = parse_side(value)?,
            ["--listen", value] => {
                listen = value.parse().map_err(|_| "--listen needs an address like 0.0.0.0:24850")?
            }
            _ => return Err("unknown option; see `sidehop help`".into()),
        }
    }
    Ok(Command::Serve { listen, side, is_child })
}

fn parse_side(value: &str) -> Result<Side> {
    match value {
        "left" => Ok(Side::Left),
        "right" => Ok(Side::Right),
        "top" => Ok(Side::Top),
        "bottom" => Ok(Side::Bottom),
        _ => Err("--side must be left, right, top or bottom".into()),
    }
}

/// An IPv6 address needs its brackets to have a port, as in `[fe80::1]:24850`.
fn with_port(server: &str) -> String {
    let has_port = server.rsplit_once(':').is_some_and(|(host, _)| !host.contains(':') || host.ends_with(']'));
    if has_port {
        return server.to_owned();
    }
    let is_bare_ipv6 = server.contains(':') && !server.starts_with('[');
    if is_bare_ipv6 { format!("[{server}]:{DEFAULT_PORT}") } else { format!("{server}:{DEFAULT_PORT}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_words(line: &str) -> Result<Command> {
        parse(&line.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
    }

    #[test]
    fn commands_are_parsed() {
        assert_eq!(parse_words("").unwrap(), Command::Help);
        assert_eq!(parse_words("init").unwrap(), Command::Init);
        assert_eq!(parse_words("pair").unwrap(), Command::Pair);
        assert_eq!(parse_words("invite").unwrap(), Command::Invite);
        assert_eq!(parse_words("unpair").unwrap(), Command::Unpair);
        assert_eq!(parse_words("doctor --ui").unwrap(), Command::Doctor { is_child: true });
        let command = parse_words("connect --ui mac.local").unwrap();
        assert_eq!(command, Command::Connect { server: "mac.local:24850".into(), is_child: true });
        let listen = "0.0.0.0:24850".parse().unwrap();
        assert_eq!(parse_words("serve").unwrap(), Command::Serve { listen, side: Side::Right, is_child: false });
        let listen = "10.0.0.1:9".parse().unwrap();
        let command = parse_words("serve --listen 10.0.0.1:9 --side top").unwrap();
        assert_eq!(command, Command::Serve { listen, side: Side::Top, is_child: false });
    }

    #[test]
    fn mistakes_are_refused() {
        for line in ["nope", "init now", "connect", "serve --side", "serve --side up", "serve --listen x", "serve -x 1"]
        {
            assert!(parse_words(line).is_err(), "{line}");
        }
    }

    #[test]
    fn the_port_is_optional() {
        for (given, expected) in [
            ("mac.local", "mac.local:24850"),
            ("mac.local:9", "mac.local:9"),
            ("fe80::1", "[fe80::1]:24850"),
            ("[fe80::1]", "[fe80::1]:24850"),
            ("[fe80::1]:9", "[fe80::1]:9"),
        ] {
            assert_eq!(with_port(given), expected);
        }
    }
}
