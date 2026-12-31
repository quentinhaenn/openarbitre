//! ST-202 T-2: fault-injecting wrapper over a `Launcher` (stub; the logic lands in phase 7).
#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anvil_agents::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Observation, Read, ReadError, Resumed,
};
use anvil_agents::limit::LimitFact;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadKind {
    Timeout,
    Failed,
}

/// Eight faults; per call kind they form a FIFO queue, one fault consumed per call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    LaunchErrStarted {
        times: usize,
        listed_after_reads: usize,
    },
    LaunchOkListedLate {
        reads: usize,
    },
    LaunchErrNothing {
        times: usize,
    },
    CrashBeforeLaunch,
    /// The inner launch runs, then the call panics `SimCrash` (the tool answered, nothing recorded).
    CrashAfterLaunch,
    ReadUnavailable {
        reads: usize,
        kind: ReadKind,
    },
    ResumeErr {
        times: usize,
    },
    StopErr {
        times: usize,
    },
}

/// Panic payload of `CrashBeforeLaunch` and `CrashAfterLaunch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimCrash;

/// Calls received, crashing one included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Calls {
    pub launch: usize,
    pub read: usize,
    pub resume: usize,
    pub stop: usize,
}

#[derive(Debug, Default)]
struct Shared {
    faults: Vec<Fault>,
    calls: Calls,
    crashed: bool,
    /// `(session name, last read count at which it stays hidden)`.
    hidden: Vec<(String, usize)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Launch,
    Read,
    Resume,
    Stop,
}

fn kind(f: &Fault) -> Kind {
    match f {
        Fault::LaunchErrStarted { .. }
        | Fault::LaunchOkListedLate { .. }
        | Fault::LaunchErrNothing { .. }
        | Fault::CrashBeforeLaunch
        | Fault::CrashAfterLaunch => Kind::Launch,
        Fault::ReadUnavailable { .. } => Kind::Read,
        Fault::ResumeErr { .. } => Kind::Resume,
        Fault::StopErr { .. } => Kind::Stop,
    }
}

impl Shared {
    /// Fires the first queued fault of `k` once: a counted fault stays until spent.
    fn take(&mut self, k: Kind) -> Option<Fault> {
        let i = self.faults.iter().position(|f| kind(f) == k)?;
        let fired = self.faults[i].clone();
        let left = match &mut self.faults[i] {
            Fault::LaunchErrStarted { times, .. }
            | Fault::LaunchErrNothing { times }
            | Fault::ResumeErr { times }
            | Fault::StopErr { times } => Some(times),
            Fault::ReadUnavailable { reads, .. } => Some(reads),
            _ => None,
        };
        match left {
            Some(n) if *n > 1 => *n -= 1,
            _ => {
                self.faults.remove(i);
            }
        }
        Some(fired)
    }
}

/// Clones share one state, like `SimLauncher`.
#[derive(Debug, Clone)]
pub struct FaultyLauncher<L: Launcher> {
    inner: L,
    shared: Arc<Mutex<Shared>>,
}

impl<L: Launcher> FaultyLauncher<L> {
    pub fn new(inner: L) -> Self {
        Self {
            inner,
            shared: Arc::default(),
        }
    }

    pub fn with(self, fault: Fault) -> Self {
        self.lock().faults.push(fault);
        self
    }

    pub fn crashed(&self) -> bool {
        self.lock().crashed
    }

    pub fn calls(&self) -> Calls {
        self.lock().calls
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn hide(&self, name: &str, reads: usize) {
        let mut s = self.lock();
        if reads > 0 {
            let until = s.calls.read + reads; // reads counted from the launch
            s.hidden.push((name.into(), until));
        }
    }
}

impl<L: Launcher> Launcher for FaultyLauncher<L> {
    fn capabilities(&self) -> Vec<Capability> {
        self.inner.capabilities()
    }

    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        let fault = {
            let mut s = self.lock();
            s.calls.launch += 1;
            s.take(Kind::Launch)
        };
        match fault {
            Some(Fault::LaunchErrNothing { .. }) => {
                Err(LaunchError::Refused("sim: exits 1".into()))
            }
            Some(Fault::CrashBeforeLaunch) => {
                self.lock().crashed = true;
                std::panic::panic_any(SimCrash)
            }
            Some(Fault::LaunchErrStarted {
                listed_after_reads, ..
            }) => {
                self.inner.launch(spec)?;
                self.hide(&spec.name, listed_after_reads);
                Err(LaunchError::Unconfirmed("sim: no reference".into()))
            }
            Some(Fault::CrashAfterLaunch) => {
                self.inner.launch(spec)?;
                self.lock().crashed = true;
                std::panic::panic_any(SimCrash)
            }
            Some(Fault::LaunchOkListedLate { reads }) => {
                let r = self.inner.launch(spec)?;
                self.hide(&spec.name, reads);
                Ok(r)
            }
            _ => self.inner.launch(spec),
        }
    }

    fn read(&self, timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        let fault = {
            let mut s = self.lock();
            s.calls.read += 1;
            s.take(Kind::Read)
        };
        if let Some(Fault::ReadUnavailable { kind, .. }) = fault {
            return Err(match kind {
                ReadKind::Timeout => ReadError::Timeout,
                ReadKind::Failed => ReadError::Failed("sim: read failed".into()),
            });
        }
        let seen = self.inner.read(timeout)?;
        let s = self.lock();
        let hidden = |name: &str| {
            s.hidden
                .iter()
                .any(|(n, until)| n == name && s.calls.read <= *until)
        };
        Ok(seen.into_iter().filter(|o| !hidden(&o.name)).collect())
    }

    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        let fault = {
            let mut s = self.lock();
            s.calls.stop += 1;
            s.take(Kind::Stop)
        };
        match fault {
            Some(_) => Err("sim: stop failed".into()),
            None => self.inner.stop(tool_ref),
        }
    }

    fn resume(
        &self,
        reference: &str,
        message: Option<&str>,
        limits: anvil_agents::settings::RunLimits,
    ) -> Result<Resumed, LaunchError> {
        let fault = {
            let mut s = self.lock();
            s.calls.resume += 1;
            s.take(Kind::Resume)
        };
        match fault {
            Some(_) => Err(LaunchError::Refused("sim: resume refused".into())),
            None => self.inner.resume(reference, message, limits),
        }
    }

    fn effective_model(&self, tool_session: &str) -> Option<String> {
        self.inner.effective_model(tool_session)
    }

    fn last_sign(&self, tool_session: &str) -> Option<u64> {
        self.inner.last_sign(tool_session)
    }

    fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>> {
        self.inner.limit_event(tool_session)
    }
}
