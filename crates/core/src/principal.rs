//! Who is acting, typed (ST-105, RG-105-1). Built by a surface, never read from the environment here.

use alloc::string::String;

use crate::Author;

/// The acting identity of one call, built by the surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    /// The interface user (HTTP / GUI).
    Pilot,
    /// A person at the command line, no agent session.
    LocalCli,
    /// An agent, with its opaque `ARBITRE_SESSION` when it has one.
    Agent { session: Option<String> },
    /// A client not trusted to write; only tests build it until chantier 5.
    UntrustedClient,
}

impl Principal {
    /// The write author this principal stamps (RG-105-1.1).
    pub fn author(&self) -> Author {
        match self {
            Self::Pilot => Author::UiUser,
            Self::LocalCli => Author::CliUser,
            Self::Agent { .. } | Self::UntrustedClient => Author::Assistant,
        }
    }

    /// The agent session, `Some` only for `Agent { session: Some(_) }`.
    pub fn session(&self) -> Option<&str> {
        match self {
            Self::Agent { session } => session.as_deref(),
            _ => None,
        }
    }

    /// True only for `Pilot`.
    pub fn is_pilot(&self) -> bool {
        matches!(self, Self::Pilot)
    }
}
