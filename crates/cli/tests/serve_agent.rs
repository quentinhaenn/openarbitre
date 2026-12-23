//! `serve install` and `uninstall` with a fake `launchctl` and a temporary HOME (ST-35 T-10;
//! matrix US-5 rows 1 to 8, PROP-ST35-7). The real launchd is never touched.
mod support;

use std::path::{Path, PathBuf};

use anvil_sqlite::{Options, SqliteStore};

use support::*;

struct Rig {
    home: PathBuf,
    store: PathBuf,
    dist: PathBuf,
    launchctl: PathBuf,
    calls: PathBuf,
}

/// A home with a store, a built interface and a `launchctl` that records its arguments and
/// fails `bootstrap` when `<home>/fail` exists, or once when `<home>/fail-once` does.
fn rig(tag: &str) -> Rig {
    let home = tmp(tag);
    let store = home.join("anvil.db");
    assert_eq!(run(&mut on(&store, &[], &["module", "list"])).code, 0);
    let dist = home.join("dist");
    std::fs::create_dir_all(dist.join("sub")).unwrap();
    std::fs::write(dist.join("index.html"), "<p>ui").unwrap();
    std::fs::write(dist.join("sub/app.js"), "js").unwrap();
    let calls = home.join("calls.log");
    let launchctl = home.join("launchctl");
    let script = format!(
        "#!/bin/sh\necho \"$@\" >> '{}'\nif [ \"$1\" = bootstrap ] && [ -e '{h}/fail' ]; then echo 'bootstrap refused' >&2; exit 5; fi\nif [ \"$1\" = bootstrap ] && [ -e '{h}/fail-once' ]; then rm '{h}/fail-once'; exit 5; fi\nexit 0\n",
        calls.display(),
        h = home.display()
    );
    write_exec(&launchctl, &script, &[&calls]);
    Rig {
        home,
        store,
        dist,
        launchctl,
        calls,
    }
}

impl Rig {
    fn serve(&self, os: &str, args: &[&str]) -> Run {
        let vars = [
            (
                "ANVIL_LAUNCHCTL".into(),
                self.launchctl.clone().into_os_string(),
            ),
            ("ANVIL_TEST_OS".into(), os.into()),
        ];
        run(&mut on(&self.store, &vars, args))
    }

    fn install(&self, extra: &[&str]) -> Run {
        let dist = self.dist.to_str().unwrap();
        let mut a = vec!["serve", "install", "--web", dist];
        a.extend(extra);
        self.serve("macos", &a)
    }

    fn agent(&self) -> PathBuf {
        self.home.join("Library/LaunchAgents/dev.anvil.serve.plist")
    }

    fn calls(&self) -> Vec<String> {
        let t = std::fs::read_to_string(&self.calls).unwrap_or_default();
        t.lines().map(String::from).collect()
    }
}

fn uid() -> String {
    let o = std::process::Command::new("id").arg("-u").output().unwrap();
    String::from_utf8(o.stdout).unwrap().trim().to_string()
}

fn binary() -> String {
    Path::new(env!("CARGO_BIN_EXE_anvil"))
        .canonicalize()
        .unwrap()
        .display()
        .to_string()
}

#[test]
fn install_writes_the_agent_copies_the_interface_and_loads_it() {
    // rows 1 and 2
    let r = rig("agent-install");
    let first = r.install(&[]);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let lines: Vec<&str> = first.stdout.lines().collect();
    let keys: Vec<&str> = lines.iter().map(|l| l.split(':').next().unwrap()).collect();
    assert_eq!(keys, ["address", "agent", "interface", "log"]);
    assert_eq!(lines[0], "address: http://localhost:8406");
    assert_eq!(lines[1], format!("agent: {}", r.agent().display()));
    assert_eq!(
        lines[2],
        format!("interface: {}", r.home.join("web").display())
    );
    assert_eq!(
        lines[3],
        format!(
            "log: {}",
            r.home.join("Library/Logs/anvil-serve.log").display()
        )
    );
    let plist = std::fs::read_to_string(r.agent()).unwrap();
    assert!(
        plist.contains(&format!("<string>{}</string>", binary())),
        "{plist}"
    );
    assert!(plist.contains("<string>--port</string><string>8406</string>"));
    // no store given at install (the rig passes `--store`): it is recorded
    assert!(plist.contains("ANVIL_STORE"));
    assert_eq!(
        std::fs::read_to_string(r.home.join("web/index.html")).unwrap(),
        "<p>ui"
    );
    assert_eq!(
        std::fs::read_to_string(r.home.join("web/sub/app.js")).unwrap(),
        "js"
    );
    let u = uid();
    let want = vec![
        format!("bootout gui/{u}/dev.anvil.serve"),
        format!("bootstrap gui/{u} {}", r.agent().display()),
    ];
    assert_eq!(r.calls(), want);
    let second = r.install(&[]);
    assert_eq!((second.code, &second.stdout), (0, &first.stdout));
    assert_eq!(r.calls(), [want.clone(), want].concat());
}

#[test]
fn install_takes_a_port_and_replaces_the_previous_interface() {
    let r = rig("agent-port");
    assert_eq!(r.install(&[]).code, 0);
    std::fs::remove_file(r.dist.join("sub/app.js")).unwrap();
    let again = r.install(&["--port", "9000"]);
    assert!(
        again.stdout.starts_with("address: http://localhost:9000\n"),
        "{}",
        again.stdout
    );
    assert!(
        std::fs::read_to_string(r.agent())
            .unwrap()
            .contains("<string>9000</string>")
    );
    assert!(
        !r.home.join("web/sub/app.js").exists(),
        "the old copy is replaced"
    );
}

#[test]
fn install_without_a_built_interface_writes_nothing() {
    // row 3
    let r = rig("agent-nobuild");
    std::fs::remove_file(r.dist.join("index.html")).unwrap();
    let out = r.install(&[]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains("scripts/build-ui.sh"), "{}", out.stderr);
    assert!(!r.home.join("Library").exists() && !r.home.join("web").exists());
    assert_eq!(r.calls(), Vec::<String>::new());
}

#[test]
fn install_is_refused_outside_macos() {
    // row 4
    let r = rig("agent-linux");
    let dist = r.dist.to_str().unwrap();
    let out = r.serve("linux", &["serve", "install", "--web", dist]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains("needs macOS"), "{}", out.stderr);
    assert!(!r.home.join("Library").exists());
}

#[test]
fn a_failing_launchctl_is_a_tool_error_with_its_message() {
    // row 5: files stay as written
    let r = rig("agent-fail");
    std::fs::write(r.home.join("fail"), "").unwrap();
    let out = r.install(&[]);
    assert_eq!(out.code, 3, "{}", out.stderr);
    assert!(out.stderr.contains("bootstrap refused"), "{}", out.stderr);
    assert!(r.agent().exists());
}

#[test]
fn a_bootstrap_refused_while_the_old_job_unloads_is_retried() {
    let r = rig("agent-retry");
    std::fs::write(r.home.join("fail-once"), "").unwrap();
    let out = r.install(&[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let boots = r
        .calls()
        .iter()
        .filter(|c| c.starts_with("bootstrap"))
        .count();
    assert_eq!(boots, 2);
}

#[test]
fn uninstall_removes_the_agent_and_keeps_the_rest() {
    // rows 6 and 7
    let r = rig("agent-uninstall");
    assert_eq!(r.install(&[]).code, 0);
    let before = snapshot(&r.store);
    let out = r.serve("macos", &["serve", "uninstall"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("status: removed"), "{}", out.stdout);
    assert!(!r.agent().exists());
    assert!(r.home.join("web/index.html").exists());
    assert_eq!(snapshot(&r.store), before);
    assert_eq!(
        r.calls().last().unwrap(),
        &format!("bootout gui/{}/dev.anvil.serve", uid())
    );
    let calls = r.calls().len();
    // no store named: uninstall uses none (ST-227)
    let again = run(cmd(&r.home, &["serve", "uninstall"])
        .env_remove("ANVIL_STORE")
        .env("ANVIL_LAUNCHCTL", &r.launchctl)
        .env("ANVIL_TEST_OS", "macos"));
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        again.stdout.contains("status: not installed"),
        "{}",
        again.stdout
    );
    assert_eq!(r.calls().len(), calls, "nothing to unload");
}

/// ST-243 step 0 R-2: on a copy the page is put in place, and the service is never pointed at it.
#[test]
fn install_on_a_copy_only_puts_the_page_in_place() {
    let r = rig("agent-copy");
    let folder = r.home.join("copy");
    std::fs::create_dir_all(&folder).unwrap();
    let copy = folder.join("anvil.db");
    let store = SqliteStore::open(&r.store, &Options::default()).unwrap();
    store.backup_to(&copy).unwrap();
    let before = snapshot(&copy);
    let vars = [
        (
            "ANVIL_LAUNCHCTL".into(),
            r.launchctl.clone().into_os_string(),
        ),
        ("ANVIL_TEST_OS".into(), "macos".into()),
    ];
    let dist = r.dist.to_str().unwrap();
    let args = ["serve", "install", "--web", dist, "--json"];
    let done = run(&mut on(&copy, &vars, &args));
    assert_eq!(done.code, 1, "{}", done.stdout);
    let d = doc(&done);
    assert_eq!(failure(&d).2, "store_is_copy");
    assert!(r.calls().is_empty(), "{:?}", r.calls());
    // HOME is the copy's folder
    assert!(!folder.join("Library").exists());
    assert!(!r.agent().exists());
    assert_eq!(snapshot(&copy), before);
    let web = |f: &str| std::fs::read_to_string(folder.join("web").join(f)).ok();
    assert_eq!(web("index.html").as_deref(), Some("<p>ui"));
    assert_eq!(web("sub/app.js").as_deref(), Some("js"));
    // the next step: start serve, then take the store over in the page
    let message = d["error"]["message"].as_str().unwrap();
    assert!(message.contains("anvil serve"), "{message}");
    assert!(message.contains("take it over"), "{message}");
}

#[test]
fn a_moved_binary_is_recorded_by_the_next_install() {
    // row 8
    let r = rig("agent-moved");
    assert_eq!(r.install(&[]).code, 0);
    let moved = r.home.join("bin/anvil");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_anvil"), &moved).unwrap();
    let dist = r.dist.to_str().unwrap();
    let store = r.store.to_str().unwrap();
    let mut c = std::process::Command::new(&moved);
    c.args(["serve", "install", "--web", dist, "--store", store])
        .env("HOME", &r.home)
        .env("ANVIL_TEST_OS", "macos")
        .env("ANVIL_LAUNCHCTL", &r.launchctl);
    assert_eq!(run(&mut c).code, 0);
    let want = moved.canonicalize().unwrap().display().to_string();
    assert!(
        std::fs::read_to_string(r.agent())
            .unwrap()
            .contains(&format!("<string>{want}</string>"))
    );
}

#[test]
fn json_output_carries_the_four_keys() {
    let r = rig("agent-json");
    let out = r.install(&["--json"]);
    let d = success(&doc(&out));
    let mut keys: Vec<_> = d.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["address", "agent", "interface", "log"]);
}
