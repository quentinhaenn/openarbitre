//! Port `Docker` (Compose projects), its CLI adapter and a simulator (ST-39 RG-ST39-3.2, 4.3).
//! Fixed argument vectors, never a shell, never `-v` or `--rmi`.

use std::process::Command;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockerError {
    /// No `docker`, or its daemon is down: nothing is known, never "no projects".
    Unavailable,
    Failed(String),
}

pub trait Docker {
    /// Names of the Compose projects, running or not.
    fn projects(&self) -> Result<Vec<String>, DockerError>;
    /// `docker compose -p <name> down`: containers and networks, never volumes or images.
    fn down(&self, name: &str) -> Result<(), DockerError>;
}

/// `[a-z0-9_-]+`, what Compose accepts as a project name.
fn valid_project(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub struct CliDocker {
    bin: String,
}

impl CliDocker {
    /// `docker` on `PATH`.
    pub fn new() -> Self {
        Self::with_bin("docker")
    }

    pub fn with_bin(bin: &str) -> Self {
        Self { bin: bin.into() }
    }

    fn run(&self, args: &[&str]) -> Result<String, DockerError> {
        let out = Command::new(&self.bin)
            .args(args)
            .output()
            .map_err(|_| DockerError::Unavailable)?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        Err(DockerError::Failed(
            String::from_utf8_lossy(&out.stderr).trim().into(),
        ))
    }
}

impl Default for CliDocker {
    fn default() -> Self {
        Self::new()
    }
}

impl Docker for CliDocker {
    fn projects(&self) -> Result<Vec<String>, DockerError> {
        let text = self.run(&["compose", "ls", "-a", "--format", "json"])?;
        let garbage = || DockerError::Failed("unreadable `docker compose ls` output".into());
        let rows: serde_json::Value = serde_json::from_str(text.trim()).map_err(|_| garbage())?;
        let rows = rows.as_array().ok_or_else(garbage)?;
        rows.iter()
            .map(|r| {
                r.get("Name")
                    .and_then(|n| n.as_str())
                    .map(String::from)
                    .ok_or_else(garbage)
            })
            .collect()
    }

    fn down(&self, name: &str) -> Result<(), DockerError> {
        if !valid_project(name) {
            return Err(DockerError::Failed(format!(
                "invalid project name {name:?}"
            )));
        }
        self.run(&["compose", "-p", name, "down"]).map(drop)
    }
}

#[derive(Debug, Default)]
struct Sim {
    projects: Vec<String>,
    unavailable: bool,
    down_error: Option<String>,
    downs: Vec<String>,
}

/// Scripted `Docker`; clones share one state.
#[derive(Debug, Clone, Default)]
pub struct SimDocker(Arc<Mutex<Sim>>);

impl SimDocker {
    fn with<T>(&self, f: impl FnOnce(&mut Sim) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub fn add_project(&self, name: &str) {
        self.with(|s| s.projects.push(name.into()));
    }

    pub fn set_unavailable(&self, on: bool) {
        self.with(|s| s.unavailable = on);
    }

    /// Every `down` fails with `why` (`None` restores it).
    pub fn set_down_error(&self, why: Option<&str>) {
        self.with(|s| s.down_error = why.map(String::from));
    }

    /// Projects `down` was called on, in order.
    pub fn downs(&self) -> Vec<String> {
        self.with(|s| s.downs.clone())
    }
}

impl Docker for SimDocker {
    fn projects(&self) -> Result<Vec<String>, DockerError> {
        self.with(|s| match s.unavailable {
            true => Err(DockerError::Unavailable),
            false => Ok(s.projects.clone()),
        })
    }

    fn down(&self, name: &str) -> Result<(), DockerError> {
        self.with(|s| {
            if s.unavailable {
                return Err(DockerError::Unavailable);
            }
            if let Some(why) = &s.down_error {
                return Err(DockerError::Failed(why.clone()));
            }
            s.downs.push(name.into());
            s.projects.retain(|p| p != name);
            Ok(())
        })
    }
}
