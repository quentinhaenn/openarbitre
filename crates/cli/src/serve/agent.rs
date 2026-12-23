//! The per-user launchd agent that runs `anvil serve` (ST-35 T-10, RG-ST35-4.4, 5.1, 5.2).
//! The plist text is pure; `launchctl` is a command passed in. Rationale: the decision record.

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::{ActionError, Value};

pub const LABEL: &str = "dev.anvil.serve";

/// The machine the agent is installed on: everything the functions read from the system.
pub struct Host<'a> {
    /// `std::env::consts::OS`.
    pub os: &'a str,
    pub home: &'a Path,
    pub uid: u32,
    /// The `launchctl` command (a fake one in tests).
    pub launchctl: &'a str,
}

impl Host<'_> {
    pub fn plist_path(&self) -> PathBuf {
        self.home
            .join(format!("Library/LaunchAgents/{LABEL}.plist"))
    }

    pub fn log_path(&self) -> PathBuf {
        self.home.join("Library/Logs/anvil-serve.log")
    }
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The agent definition: throttled restart on failure only, low priority, logs in `~/Library/Logs`.
pub fn plist(binary: &Path, port: u16, store_env: Option<&Path>, path: &str, log: &Path) -> String {
    let s = |v: &str| format!("<string>{}</string>", xml(v));
    let store = store_env.map_or(String::new(), |p| {
        format!("<key>ANVIL_STORE</key>{}", s(&p.to_string_lossy()))
    });
    let env = format!(
        "  <key>EnvironmentVariables</key>\n  <dict><key>PATH</key>{}{store}</dict>\n",
        s(path)
    );
    let (binary, log) = (binary.to_string_lossy(), log.to_string_lossy());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>{label}
  <key>ProgramArguments</key>
  <array>{binary}{serve}<string>--port</string>{port}</array>
{env}  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key>
  <dict><key>SuccessfulExit</key><false/></dict>
  <key>ThrottleInterval</key><integer>30</integer>
  <key>ProcessType</key>{background}
  <key>LowPriorityIO</key><true/>
  <key>StandardOutPath</key>{log}
  <key>StandardErrorPath</key>{log}
</dict>
</plist>
"#,
        label = s(LABEL),
        binary = s(&binary),
        serve = s("serve"),
        port = s(&port.to_string()),
        background = s("Background"),
        log = s(&log),
    )
}

fn io(what: &str, e: std::io::Error) -> ActionError {
    ActionError::tool_error("install_failed", format!("{what}: {e}"))
}

/// Runs `launchctl args`; `Err` carries its message.
fn launchctl(host: &Host, args: &[&str]) -> Result<(), String> {
    let out = Command::new(host.launchctl)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", host.launchctl))?;
    if out.status.success() {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
}

fn domain(host: &Host) -> String {
    format!("gui/{}", host.uid)
}

/// Replaces `to` with a copy of `from` (files and directories; no links followed out of it).
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_type()?.is_dir() {
            copy_dir(&src, &dst)?;
        } else if e.file_type()?.is_file() {
            std::fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// `PATH` for the agent: launchd gives none of the shell's, so `gh` and `claude` would be missing.
pub fn launch_path(shell_path: Option<&str>) -> String {
    let mut dirs: Vec<&str> = shell_path
        .unwrap_or("/usr/bin:/bin:/usr/sbin:/sbin")
        .split(':')
        .filter(|d| !d.is_empty())
        .collect();
    for d in ["/opt/homebrew/bin", "/usr/local/bin"] {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    dirs.join(":")
}

pub struct Install<'a> {
    pub binary: &'a Path,
    /// The built interface (`index.html` inside).
    pub web_src: &'a Path,
    /// `<data>/web/`.
    pub web_dest: &'a Path,
    pub port: u16,
    /// Set when the store location was given at install.
    pub store_env: Option<&'a Path>,
    /// The `PATH` the agent runs with (`launch_path`).
    pub path: &'a str,
}

fn out(pairs: &[(&str, String)]) -> Value {
    Value::Object(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), Value::Str(v.clone())))
            .collect(),
    )
}

/// Puts the interface next to the store, after the checks of an install.
pub fn install_page(host: &Host, i: &Install) -> Result<(), ActionError> {
    if host.os != "macos" {
        return Err(ActionError::refusal(
            "unsupported_system",
            "serve install needs macOS; run anvil serve by hand",
        ));
    }
    if !i.web_src.join("index.html").is_file() {
        return Err(ActionError::refusal(
            "interface_not_built",
            "the interface is not built: run scripts/build-ui.sh, then retry",
        ));
    }
    let _ = std::fs::remove_dir_all(i.web_dest);
    copy_dir(i.web_src, i.web_dest).map_err(|e| io("cannot copy the interface", e))
}

/// RG-ST35-5.1: copy the interface, write the agent file, load it. Idempotent.
pub fn install(host: &Host, i: &Install) -> Result<Value, ActionError> {
    install_page(host, i)?;
    let (plist_path, log) = (host.plist_path(), host.log_path());
    for dir in [plist_path.parent(), log.parent()].into_iter().flatten() {
        std::fs::create_dir_all(dir).map_err(|e| io("cannot create a directory", e))?;
    }
    let text = plist(i.binary, i.port, i.store_env, i.path, &log);
    std::fs::write(&plist_path, text).map_err(|e| io("cannot write the agent file", e))?;
    // Not loaded yet is not an error for the unload.
    let _ = launchctl(host, &["bootout", &format!("{}/{LABEL}", domain(host))]);
    let load = ["bootstrap", &domain(host), &plist_path.to_string_lossy()];
    // bootout returns before the old job is gone; bootstrap meanwhile fails with error 5.
    let mut tries = 10;
    while let Err(m) = launchctl(host, &load) {
        tries -= 1;
        if tries == 0 {
            return Err(ActionError::tool_error("launchctl_failed", m));
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    Ok(out(&[
        ("address", format!("http://localhost:{}", i.port)),
        ("agent", plist_path.to_string_lossy().into()),
        ("interface", i.web_dest.to_string_lossy().into()),
        ("log", log.to_string_lossy().into()),
    ]))
}

/// RG-ST35-5.2: unload and remove the agent file; the store, the interface and the log stay.
pub fn uninstall(host: &Host) -> Result<Value, ActionError> {
    let plist_path = host.plist_path();
    let status = if plist_path.exists() {
        let _ = launchctl(host, &["bootout", &format!("{}/{LABEL}", domain(host))]);
        std::fs::remove_file(&plist_path).map_err(|e| io("cannot remove the agent file", e))?;
        "removed"
    } else {
        "not installed"
    };
    Ok(out(&[
        ("agent", plist_path.to_string_lossy().into()),
        ("status", status.into()),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_definition_is_exactly_this_text() {
        // INV-ST35-8: RunAtLoad, restart on failure only and throttled, background, low I/O
        let got = plist(
            Path::new("/opt/anvil"),
            8406,
            None,
            "/usr/bin:/opt/homebrew/bin",
            Path::new("/Users/q/Library/Logs/anvil-serve.log"),
        );
        let want = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>dev.anvil.serve</string>
  <key>ProgramArguments</key>
  <array><string>/opt/anvil</string><string>serve</string><string>--port</string><string>8406</string></array>
  <key>EnvironmentVariables</key>
  <dict><key>PATH</key><string>/usr/bin:/opt/homebrew/bin</string></dict>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key>
  <dict><key>SuccessfulExit</key><false/></dict>
  <key>ThrottleInterval</key><integer>30</integer>
  <key>ProcessType</key><string>Background</string>
  <key>LowPriorityIO</key><true/>
  <key>StandardOutPath</key><string>/Users/q/Library/Logs/anvil-serve.log</string>
  <key>StandardErrorPath</key><string>/Users/q/Library/Logs/anvil-serve.log</string>
</dict>
</plist>
"#;
        assert_eq!(got, want);
    }

    #[test]
    fn a_store_given_at_install_goes_through_the_environment_and_text_is_escaped() {
        let got = plist(
            Path::new("/o&p"),
            9000,
            Some(Path::new("/s/<a>.db")),
            "/p",
            Path::new("/l"),
        );
        assert!(got.contains(
            "<key>EnvironmentVariables</key>\n  <dict><key>PATH</key><string>/p</string><key>ANVIL_STORE</key><string>/s/&lt;a&gt;.db</string></dict>"
        ));
        assert!(got.contains("<string>/o&amp;p</string>"));
        assert!(got.contains("<string>9000</string>"));
    }

    #[test]
    fn the_agent_path_keeps_the_shell_dirs_and_adds_the_homebrew_ones_once() {
        assert_eq!(
            launch_path(Some("/a:/usr/local/bin")),
            "/a:/usr/local/bin:/opt/homebrew/bin"
        );
        assert_eq!(
            launch_path(None),
            "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin"
        );
    }

    #[test]
    fn install_refuses_outside_macos_and_writes_nothing() {
        let home = std::env::temp_dir().join(format!("anvil-agent-{}", std::process::id()));
        let host = Host {
            os: "linux",
            home: &home,
            uid: 1,
            launchctl: "false",
        };
        let i = Install {
            binary: Path::new("/b"),
            web_src: Path::new("/w"),
            web_dest: &home.join("web"),
            port: 1,
            store_env: None,
            path: "/p",
        };
        let e = install(&host, &i).unwrap_err();
        assert_eq!(e.id(), "unsupported_system");
        assert!(!home.exists());
    }
}
