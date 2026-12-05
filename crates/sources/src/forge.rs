//! `Forge` by the GitHub CLI: read-only `gh api`, fixed argument vector, never a shell
//! (ST-34 RG-ST34-5.4, D-8).

use std::time::Duration;

use arbitre_core::{Forge, ForgeKind, ForgeObject, LocalBoxFuture, PortError};

/// GitHub through `gh`.
pub struct Gh {
    bin: String,
    timeout: Duration,
}

impl Gh {
    /// `gh` from `PATH`, killed after `timeout_ms`.
    pub fn new(_timeout_ms: u64) -> Self {
        todo!("T-3: Gh::new")
    }

    /// Another executable (tests).
    pub fn with_bin(_bin: &str, _timeout_ms: u64) -> Self {
        todo!("T-3: Gh::with_bin")
    }
}

/// The `gh` arguments reading `locator`; refuses a locator outside the ST-33 grammar
/// (`..`, space, shell characters) before anything runs.
pub fn argv(_kind: ForgeKind, _locator: &str) -> Result<Vec<String>, PortError> {
    todo!("T-3: argv, RG-ST34-5.4")
}

/// The object a `gh api` response describes.
pub fn parse(_kind: ForgeKind, _body: &str) -> Result<ForgeObject, PortError> {
    todo!("T-3: parse, D-8")
}

impl Forge for Gh {
    fn read<'a>(
        &'a self,
        _kind: ForgeKind,
        _locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        let _ = (&self.bin, self.timeout);
        todo!("T-3: Gh::read")
    }
}
