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

/// Seven faults; per call kind they form a FIFO queue, one fault consumed per call.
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

/// Panic payload of `CrashBeforeLaunch`.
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
}

/// Clones share one state, like `SimLauncher`.
#[derive(Debug, Clone)]
pub struct FaultyLauncher<L: Launcher> {
    inner: L,
    shared: Arc<Mutex<Shared>>,
}

impl<L: Launcher> FaultyLauncher<L> {
    pub fn new(_inner: L) -> Self {
        todo!("ST-202 T-2")
    }

    pub fn with(self, _fault: Fault) -> Self {
        todo!("ST-202 T-2")
    }

    pub fn crashed(&self) -> bool {
        todo!("ST-202 T-2")
    }

    pub fn calls(&self) -> Calls {
        todo!("ST-202 T-2")
    }
}

impl<L: Launcher> Launcher for FaultyLauncher<L> {
    fn capabilities(&self) -> Vec<Capability> {
        todo!("ST-202 T-2")
    }

    fn launch(&self, _spec: &LaunchSpec) -> Result<String, LaunchError> {
        todo!("ST-202 T-2")
    }

    fn read(&self, _timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        todo!("ST-202 T-2")
    }

    fn stop(&self, _tool_ref: &str) -> Result<(), String> {
        todo!("ST-202 T-2")
    }

    fn resume(&self, _reference: &str, _message: Option<&str>) -> Result<Resumed, LaunchError> {
        todo!("ST-202 T-2")
    }

    fn effective_model(&self, _tool_session: &str) -> Option<String> {
        todo!("ST-202 T-2")
    }

    fn limit_event(&self, _tool_session: &str) -> Read<Option<LimitFact>> {
        todo!("ST-202 T-2")
    }
}
