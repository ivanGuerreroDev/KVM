use std::fmt;

/// Most errors are only for a person to read, so one boxed type is enough.
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// The errors that the user can solve, which the graphical app explains in its own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    WrongSecret,
    Unreachable,
    PortInUse,
    Permission,
    Version,
}

impl Problem {
    pub fn code(self) -> &'static str {
        match self {
            Problem::WrongSecret => "wrong-secret",
            Problem::Unreachable => "unreachable",
            Problem::PortInUse => "port-in-use",
            Problem::Permission => "permission",
            Problem::Version => "version",
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Problem::WrongSecret => "the other Mac doesn't have the same secret",
            Problem::Unreachable => "can't reach the other Mac; is it on, sharing and on this network?",
            Problem::PortInUse => "another program uses this port; is Sidehop already running?",
            Problem::Permission => {
                "allow this in System Settings > Privacy & Security, under Accessibility and Input Monitoring, \
                 and run it again"
            }
            Problem::Version => "the other Mac has a different version of Sidehop",
        })
    }
}

impl std::error::Error for Problem {}
