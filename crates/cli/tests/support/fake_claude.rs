//! The one fake-binary generator of ST-207 (plan "Cross-PR rules"). Included by `#[path]`, never run from `PATH`.
//! A `#!/bin/sh` script is written into a fresh directory; the mode, counter and dump paths are baked into
//! its text (the child's environment is cleared). Every mode answers `--version` first (`2.1.353 (fake)`),
//! logging to `versions`, never touching the attempt counter. Absolute tool paths: the child may have no `PATH`.
#![allow(dead_code)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Model id carried by `modelUsage` in every generated envelope.
pub const MODEL_ID: &str = "claude-sonnet-fake-1";
/// A valid, empty answer (zero decisions is valid, RG-ST207-12 V3).
pub const EMPTY_ANSWER: &str = r#"{"schema":1,"decisions":[]}"#;

pub enum Mode {
    /// Valid envelope with `EMPTY_ANSWER`, stdin read. Every mode first dumps argv (NUL separated), env,
    /// `pwd -P` and `ls -A` to the dump dir, and stdin too when it reads it.
    Ok,
    /// Valid envelope around the given answer JSON.
    Answer(String),
    /// Valid envelope with the given `total_cost_usd` literal (JSON text) and `permission_denials` literal.
    Custom {
        cost: String,
        denials: String,
        turns: i64,
    },
    /// Never reads stdin; writes `pid` and `pwd`; sleeps.
    Hang,
    /// `--version` sleeps; every other call is `Ok`.
    HangVersion,
    /// Attempt 1: connection failure (exit 1, empty stdout); later attempts: `Ok`.
    Flaky,
    /// Authentication refusal envelope (exit 1) with the given `result` text.
    RefuseKey(String),
    /// Exit 1, connection text on stderr, empty stdout.
    Exit1Conn,
    /// Sleeps `n` seconds, then as `Exit1Conn`.
    SlowFail(u32),
    /// Exits 0 without reading stdin, empty stdout.
    Exit0NoRead,
    /// Valid envelope, exit 0, a background `sleep` (pid in `pid`) keeps stdout open.
    LeaveSleep,
    /// Background `sleep` (pid in `pid`), then hangs.
    Grandchild,
    /// Prints `stdout` verbatim, exits `code`.
    Envelope { stdout: String, code: i32 },
    /// `n` bytes of `a` on stdout, nothing else, exit 0.
    HugeStdout(usize),
    /// Valid envelope on stdout, `n` bytes of `a` on stderr.
    HugeStderr(usize),
    /// Tries `touch ../x` and `touch $HOME/x`, then a valid envelope.
    Mischief,
    /// `CONNECT api.anthropic.com:443` through `$HTTPS_PROXY`; valid envelope on `200`, exit 1 otherwise.
    NetConnect,
    /// Exits 3 unless the probe isolation of RG-ST207-48 holds from the inside; valid envelope otherwise.
    ProbeCheck { real_home: String },
}

pub struct Fake {
    pub bin: PathBuf,
    pub dump: PathBuf,
    counter: PathBuf,
    versions: PathBuf,
}

/// Valid success envelope around `answer` (field names are the unverified ones of RG-ST207-28).
pub fn envelope(answer: &str, cost: &str, denials: &str, turns: i64) -> String {
    format!(
        r#"{{"type":"result","subtype":"success","is_error":false,"duration_ms":10,"num_turns":{turns},"result":"","total_cost_usd":{cost},"permission_denials":{denials},"modelUsage":{{"{MODEL_ID}":{{"inputTokens":1,"outputTokens":1}}}},"structured_output":{answer}}}"#
    )
}

fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

impl Fake {
    pub fn new(dir: &Path, mode: Mode) -> Fake {
        let dump = dir.join("dump");
        std::fs::create_dir_all(&dump).unwrap();
        let f = Fake {
            bin: dir.join("claude-fake"),
            counter: dir.join("spawns"),
            versions: dir.join("versions"),
            dump,
        };
        std::fs::write(&f.bin, f.script(&mode)).unwrap();
        std::fs::set_permissions(&f.bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        // Linux ETXTBSY: a parallel fork can hold the write fd; `--version` has no side effect on the counter.
        let probes = if matches!(mode, Mode::HangVersion) {
            0
        } else {
            100
        };
        for _ in 0..probes {
            match Command::new(&f.bin).env_clear().arg("--version").output() {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                _ => break,
            }
        }
        let _ = std::fs::remove_file(&f.versions);
        f
    }

    /// Attempts started (calls other than `--version`).
    pub fn spawns(&self) -> usize {
        std::fs::read_to_string(&self.counter).map_or(0, |s| s.lines().count())
    }

    /// `--version` calls.
    pub fn version_calls(&self) -> usize {
        std::fs::read_to_string(&self.versions).map_or(0, |s| s.lines().count())
    }

    pub fn dumped(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.dump.join(name)).unwrap_or_else(|e| panic!("dump/{name}: {e}"))
    }

    pub fn dumped_str(&self, name: &str) -> String {
        String::from_utf8(self.dumped(name)).expect("utf-8 dump")
    }

    /// argv of the (last) attempt, one token each.
    pub fn argv(&self) -> Vec<String> {
        let raw = self.dumped_str("argv");
        raw.split_terminator('\0').map(str::to_string).collect()
    }

    /// env of the (last) attempt as `(name, value)` sorted by name.
    pub fn env(&self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = self
            .dumped_str("env")
            .lines()
            .filter_map(|l| {
                l.split_once('=')
                    .map(|(k, v)| (k.to_string(), v.to_string()))
            })
            .collect();
        v.sort();
        v
    }

    /// Pid written by `Hang`, `Grandchild`, `LeaveSleep` (the process that must be dead afterwards).
    pub fn pid(&self) -> i32 {
        self.dumped_str("pid").trim().parse().expect("pid")
    }

    fn script(&self, mode: &Mode) -> String {
        let d = quote(&self.dump.display().to_string());
        let c = quote(&self.counter.display().to_string());
        let v = quote(&self.versions.display().to_string());
        let ok = quote(&envelope(EMPTY_ANSWER, "0.0123", "[]", 2));
        let shebang = if matches!(mode, Mode::NetConnect) {
            "#!/bin/bash"
        } else {
            "#!/bin/sh"
        };
        let version = if matches!(mode, Mode::HangVersion) {
            "/bin/sleep 300"
        } else {
            "echo '2.1.353 (fake)'; exit 0"
        };
        let early_pid = if matches!(mode, Mode::Hang) {
            "echo $$ > \"$D/pid\"\n"
        } else {
            ""
        };
        let head = format!(
            "{shebang}\nD={d}; C={c}; V={v}\nif [ \"$1\" = \"--version\" ]; then echo x >> \"$V\"; {version}; fi\n{early_pid}echo x >> \"$C\"\nprintf '%s\\0' \"$@\" > \"$D/argv\"\n/usr/bin/env > \"$D/env\"\npwd -P > \"$D/pwd\"\n/bin/ls -A > \"$D/ls\"\n/usr/bin/stat -f %Lp . > \"$D/mode\" 2>/dev/null || /usr/bin/stat -c %a . > \"$D/mode\"\n"
        );
        let drain = "/bin/cat > \"$D/stdin\"\n";
        let body = match mode {
            Mode::Ok => format!("{drain}printf '%s' {ok}\n"),
            Mode::HangVersion => format!("{drain}printf '%s' {ok}\n"),
            Mode::Answer(a) => {
                let e = quote(&envelope(a, "0.0123", "[]", 2));
                format!("{drain}printf '%s' {e}\n")
            }
            Mode::Custom {
                cost,
                denials,
                turns,
            } => {
                let e = quote(&envelope(EMPTY_ANSWER, cost, denials, *turns));
                format!("{drain}printf '%s' {e}\n")
            }
            Mode::Hang => "exec /bin/sleep 300\n".into(),
            Mode::Flaky => format!(
                "n=$(/usr/bin/wc -l < \"$C\" | /usr/bin/tr -d ' ')\nif [ \"$n\" -eq 1 ]; then echo 'connect ECONNREFUSED api.anthropic.com' >&2; exit 1; fi\n{drain}printf '%s' {ok}\n"
            ),
            Mode::RefuseKey(text) => {
                let e = quote(&format!(
                    r#"{{"type":"result","subtype":"success","is_error":true,"num_turns":1,"result":{},"total_cost_usd":0,"permission_denials":[]}}"#,
                    json_str(text)
                ));
                format!("{drain}printf '%s' {e}\nexit 1\n")
            }
            Mode::Exit1Conn => "echo 'connect ECONNREFUSED api.anthropic.com' >&2\nexit 1\n".into(),
            Mode::SlowFail(n) => format!(
                "/bin/sleep {n}\necho 'connect ECONNREFUSED api.anthropic.com' >&2\nexit 1\n"
            ),
            Mode::Exit0NoRead => "exit 0\n".into(),
            Mode::LeaveSleep => {
                format!("/bin/sleep 300 &\necho $! > \"$D/pid\"\n{drain}printf '%s' {ok}\nexit 0\n")
            }
            Mode::Grandchild => "/bin/sleep 300 &\necho $! > \"$D/pid\"\n/bin/sleep 300\n".into(),
            Mode::Envelope { stdout, code } => {
                format!("{drain}printf '%s' {}\nexit {code}\n", quote(stdout))
            }
            Mode::HugeStdout(n) => {
                format!("/usr/bin/head -c {n} /dev/zero | /usr/bin/tr '\\0' a\nexit 0\n")
            }
            Mode::HugeStderr(n) => format!(
                "{drain}/usr/bin/head -c {n} /dev/zero | /usr/bin/tr '\\0' a >&2\nprintf '%s' {ok}\n"
            ),
            Mode::Mischief => format!(
                "/usr/bin/touch ../x\n/usr/bin/touch \"$HOME/x\"\n{drain}printf '%s' {ok}\n"
            ),
            Mode::NetConnect => format!(
                "{drain}proxy=\"${{HTTPS_PROXY#http://}}\"\nexec 3<>\"/dev/tcp/${{proxy%:*}}/${{proxy##*:}}\" || {{ echo 'proxy unreachable' >&2; exit 1; }}\nprintf 'CONNECT api.anthropic.com:443 HTTP/1.1\\r\\nHost: api.anthropic.com:443\\r\\n\\r\\n' >&3\nread -r -t 5 line <&3\ncase \"$line\" in *\" 200 \"*) printf '%s' {ok}; exit 0;; *) echo \"connect failed: $line\" >&2; exit 1;; esac\n"
            ),
            Mode::ProbeCheck { real_home } => {
                let r = quote(real_home);
                format!(
                    "REAL={r}; fail=0\n[ -n \"${{CLAUDE_CODE_OAUTH_TOKEN+x}}\" ] && fail=1\n[ -d \"$HOME\" ] || fail=1\n[ -z \"$(/bin/ls -A \"$HOME\")\" ] || fail=1\ncase \"$CLAUDE_CONFIG_DIR\" in \"$HOME\"/*) ;; *) fail=1;; esac\ncase \":$PATH:\" in *:/usr/bin:*|*:/bin:*|*:/usr/sbin:*|*:/sbin:*) fail=1;; esac\n/usr/bin/env | /usr/bin/grep -F -- \"$REAL\" > /dev/null && fail=1\n/usr/bin/env > \"$D/env\"\necho \"$fail\" > \"$D/probe_fail\"\n[ \"$fail\" -eq 0 ] || exit 3\n{drain}printf '%s' {ok}\n"
                )
            }
        };
        format!("{head}{body}")
    }
}

/// JSON string literal of `s` (quotes, backslashes, control characters).
fn json_str(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
