//! Docker adapter against a fake `docker` script (ST-39 T-4; matrix rows 44, 57, 58; INV-ST39-11).

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use arbitre_agents::adapters::docker::{CliDocker, Docker, DockerError, SimDocker};

/// A fake `docker` that logs its argv and answers `ls` from `$FAKE/ls.json`.
fn fake(tag: &str) -> (CliDocker, PathBuf) {
    let dir = std::env::temp_dir().join(format!("arbitre-docker-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("docker");
    let script = format!(
        "#!/bin/sh\necho \"$@\" >> '{d}/argv.log'\n[ -f '{d}/fail' ] && {{ echo boom >&2; exit 1; }}\n\
         case \"$2\" in ls) cat '{d}/ls.json' ;; esac\n",
        d = dir.display()
    );
    std::fs::write(&bin, script).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    // Linux: a parallel test's fork can still hold the write fd (ETXTBSY); wait until the script runs.
    for _ in 0..100 {
        match std::process::Command::new(&bin).arg("probe").status() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => break,
        }
    }
    let _ = std::fs::remove_file(dir.join("argv.log"));
    (CliDocker::with_bin(bin.to_str().unwrap()), dir)
}

fn argv(dir: &std::path::Path) -> Vec<String> {
    let log = std::fs::read_to_string(dir.join("argv.log")).unwrap_or_default();
    log.lines().map(String::from).collect()
}

#[test]
fn down_runs_exactly_compose_p_name_down_and_nothing_else() {
    let (d, dir) = fake("down");
    d.down("s-ab12cd").unwrap();
    assert_eq!(argv(&dir), ["compose -p s-ab12cd down"]);
}

#[test]
fn an_invalid_project_name_is_refused_before_any_process() {
    let (d, dir) = fake("name");
    for bad in ["", "A", "a b", "a;b", "-v", "a/b", "$(x)"] {
        let r = d.down(bad);
        // `-v` is a valid name by charset but only ever passed after `-p`: still no process for the rest
        if bad == "-v" {
            assert!(r.is_ok());
        } else {
            assert!(matches!(r, Err(DockerError::Failed(_))), "{bad:?}");
        }
    }
    assert_eq!(argv(&dir), ["compose -p -v down"]);
}

#[test]
fn ls_is_parsed_into_names() {
    let (d, dir) = fake("ls");
    std::fs::write(
        dir.join("ls.json"),
        r#"[{"Name":"s-1","Status":"running(1)"},{"Name":"other"}]"#,
    )
    .unwrap();
    assert_eq!(d.projects().unwrap(), ["s-1", "other"]);
    assert_eq!(argv(&dir), ["compose ls -a --format json"]);
    std::fs::write(dir.join("ls.json"), "[]\n").unwrap();
    assert_eq!(d.projects().unwrap(), Vec::<String>::new());
}

#[test]
fn garbage_output_is_an_error_not_an_empty_list() {
    let (d, dir) = fake("garbage");
    for text in ["", "not json", r#"{"Name":"x"}"#, r#"[{"Nom":"x"}]"#] {
        std::fs::write(dir.join("ls.json"), text).unwrap();
        assert!(
            matches!(d.projects(), Err(DockerError::Failed(_))),
            "{text:?}"
        );
    }
}

#[test]
fn a_failing_docker_is_failed_and_a_missing_binary_is_unavailable() {
    let (d, dir) = fake("fail");
    std::fs::write(dir.join("fail"), "").unwrap();
    assert_eq!(d.down("a"), Err(DockerError::Failed("boom".into())));
    assert_eq!(d.projects(), Err(DockerError::Failed("boom".into())));
    let missing = CliDocker::with_bin("/nonexistent/docker");
    assert_eq!(missing.projects(), Err(DockerError::Unavailable));
    assert_eq!(missing.down("a"), Err(DockerError::Unavailable));
}

/// R-2: `down -p <name>` resolves a project without its compose file. Needs a running Docker
/// daemon and the image `busybox`; run by hand, never in CI.
#[test]
#[ignore = "ST-39: local, needs Docker"]
fn down_by_name_removes_a_project_started_from_a_file_it_no_longer_has() {
    let dir = std::env::temp_dir().join(format!("arbitre-docker-live-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("compose.yml");
    std::fs::write(
        &file,
        "services:\n  probe:\n    image: busybox\n    command: sleep 300\n",
    )
    .unwrap();
    let name = "arbitre-st39-probe";
    let compose = |args: &[&str]| {
        let out = std::process::Command::new("docker")
            .args(["compose", "-p", name, "-f", file.to_str().unwrap()])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    compose(&["up", "-d"]);
    let d = CliDocker::new();
    assert!(d.projects().unwrap().iter().any(|p| p == name));
    std::fs::remove_file(&file).unwrap();
    d.down(name).unwrap();
    assert!(!d.projects().unwrap().iter().any(|p| p == name));
}

#[test]
fn the_simulator_records_downs_and_injects_failures() {
    let s = SimDocker::default();
    s.add_project("a");
    s.add_project("b");
    s.down("a").unwrap();
    assert_eq!(
        (s.downs(), s.projects().unwrap()),
        (vec!["a".to_string()], vec!["b".to_string()])
    );
    s.set_down_error(Some("nope"));
    assert_eq!(s.down("b"), Err(DockerError::Failed("nope".into())));
    s.set_unavailable(true);
    assert_eq!(s.projects(), Err(DockerError::Unavailable));
}
