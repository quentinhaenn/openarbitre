"""Tests of scripts/test-tmp.pl (ST-228). Run: python3 -m unittest scripts/lib/test_tmp_runner.py"""
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
RUNNER = REPO / "scripts/test-tmp.pl"
QUIET = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}


class Runner(unittest.TestCase):
    def setUp(self):
        # A job started with `&` ignores SIGINT, and so would every command under test.
        self.addCleanup(signal.signal, signal.SIGINT, signal.signal(signal.SIGINT, signal.default_int_handler))
        self.base = tempfile.TemporaryDirectory(prefix="tmp-runner-")
        self.addCleanup(self.base.cleanup)
        self.root = Path(self.base.name) / "anvil-tests"
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("NEXTEST")}
        self.env["TMPDIR"] = self.base.name + "/"

    def left(self):
        return sorted(p.name for p in self.root.iterdir()) if self.root.is_dir() else []

    def refused(self, why):
        r = self.sh('touch "$TMPDIR/ran"; echo ran')
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(r.stdout, "", "the command does not start")
        self.assertIn(str(self.root), r.stderr)
        self.assertIn(why, r.stderr)

    def sh(self, script, **env):
        return subprocess.run([RUNNER, "sh", "-c", script], env={**self.env, **env}, capture_output=True, text=True, timeout=20)

    def start(self, **more):
        # one program, not a shell: a shell ignores Ctrl-C while its command ends
        waits = 'open my $f, ">", "$ENV{TMPDIR}/used"; close $f; sleep 30'
        p = subprocess.Popen([RUNNER, "perl", "-e", waits], env=self.env, **QUIET, **more)
        self.addCleanup(lambda: (p.poll() is None and p.kill(), p.wait()))
        end = time.time() + 10
        while not list(self.root.glob("*/used")):
            self.assertLess(time.time(), end, "the command did not start")
            time.sleep(0.02)
        return p

    def child(self, p):
        return int(subprocess.check_output(["pgrep", "-P", str(p.pid)], text=True))

    def test_a_folder_of_its_own_removed_at_the_end(self):
        r = self.sh('touch "$TMPDIR/used"; mkdir "$TMPDIR/ro"; touch "$TMPDIR/ro/f"; chmod 555 "$TMPDIR/ro"; echo "$TMPDIR"')
        self.assertEqual(Path(r.stdout.strip()).parent, self.root)
        self.assertEqual(self.left(), [])

    def test_a_failed_and_a_crashed_command_leave_nothing(self):
        self.assertEqual(self.sh('touch "$TMPDIR/used"; exit 101').returncode, 101)
        self.assertEqual(self.sh('touch "$TMPDIR/used"; kill -SEGV $$').returncode, -signal.SIGSEGV)
        self.assertEqual(self.left(), [])

    def test_streams_pass(self):
        r = subprocess.run([RUNNER, "sh", "-c", "cat; echo err >&2"], env=self.env, input="in", capture_output=True, text=True)
        self.assertEqual((r.stdout, r.stderr), ("in", "err\n"))

    def test_a_signal_ends_the_command_and_is_reported(self):
        for s in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
            for send in (os.kill, os.killpg):
                with self.subTest(signal=s.name, to=send.__name__):
                    p = self.start(start_new_session=True)
                    send(p.pid, s)
                    self.assertEqual(p.wait(5), -s)
                    self.assertEqual(self.left(), [])

    def test_a_signal_at_any_moment_of_the_start_is_never_lost(self):
        for batch in range(12):
            ps = [subprocess.Popen([RUNNER, "sleep", "30"], env=self.env, **QUIET) for _ in range(20)]
            for i, p in enumerate(ps):
                time.sleep(0.001 * (batch % 4))
                p.send_signal((signal.SIGTERM, signal.SIGHUP)[i % 2])
            self.assertEqual([p.wait(10) for p in ps], [-signal.SIGTERM, -signal.SIGHUP] * 10)
        self.assertEqual(self.left(), [])

    def test_a_folder_that_exists_is_never_given_again(self):
        self.sh("true")
        used = 'd="$TMPDIR/anvil-tests/$$-0"; mkdir -p "$d"; touch "$d/stale"; exec "$0" sh -c \'ls "$TMPDIR"\''
        r = subprocess.run(["sh", "-c", used, RUNNER], env={**self.env, "NEXTEST_TEST_PHASE": "run"}, capture_output=True, text=True)
        self.assertEqual((r.returncode, r.stdout), (0, ""))
        self.assertEqual(len(list(self.root.glob("*/stale"))), 1)

    def test_a_link_inside_the_folder_is_removed_not_followed(self):
        out = Path(self.base.name) / "outside"
        out.mkdir()
        (out / "f").touch()
        self.sh(f'ln -s "{out}" "$TMPDIR/link"; mkdir "$TMPDIR/ro"; ln -s "{out}" "$TMPDIR/ro/link"; chmod 555 "$TMPDIR/ro"')
        self.assertEqual(self.left(), [])
        self.assertTrue((out / "f").exists())

    def test_a_command_that_removes_its_own_folder_ends_as_usual(self):
        r = self.sh('rm -r "$TMPDIR"; exit 3')
        self.assertEqual((r.returncode, r.stderr, self.left()), (3, "", []))

    def test_no_mode_changes_outside_the_folder(self):
        out = Path(self.base.name) / "outside"
        out.touch()
        out.chmod(0o444)
        self.sh(f'mkdir "$TMPDIR/ro"; ln "{out}" "$TMPDIR/ro/link"; chmod 555 "$TMPDIR/ro"')
        self.assertEqual(self.left(), [])
        self.assertEqual(out.stat().st_mode & 0o777, 0o444)

    def test_it_gives_up_when_no_folder_can_be_used(self):
        r = subprocess.run(["sh", "-c", 'umask 777; exec "$0" true', RUNNER], env=self.env, capture_output=True, text=True, timeout=20)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn(str(self.root), r.stderr)
        self.assertEqual(self.left(), [])

    @unittest.skipIf(sys.executable.startswith("/usr/bin"), "macOS removes DYLD_* from its own programs")
    def test_the_library_paths_nextest_keeps_are_given_back(self):
        env = {**self.env, "NEXTEST_DYLD_FALLBACK_LIBRARY_PATH": "/kept"}
        r = subprocess.run([RUNNER, sys.executable, "-c", "import os; print(os.environ.get('DYLD_FALLBACK_LIBRARY_PATH'))"], env=env, capture_output=True, text=True)
        self.assertEqual(r.stdout.strip(), "/kept")

    def test_a_run_in_progress_is_kept(self):
        self.start()
        self.sh("true")
        self.assertEqual(len(list(self.root.glob("*/used"))), 1)

    def test_a_killed_run_is_removed_by_the_next_one_once_its_command_is_dead(self):
        p = self.start()
        command = self.child(p)
        p.kill()
        p.wait()
        self.sh("true")
        self.assertEqual(len(self.left()), 1, "the command still runs: kept")
        os.kill(command, signal.SIGKILL)
        time.sleep(0.2)
        self.sh("true")
        self.assertEqual(self.left(), [])

    def test_a_child_that_outlives_the_command_keeps_the_folder(self):
        pid = int(self.sh('touch "$TMPDIR/used"; sleep 30 >/dev/null 2>&1 & echo $!').stdout)
        self.assertEqual(len(self.left()), 1)
        os.kill(pid, signal.SIGKILL)
        time.sleep(0.2)
        self.sh("true")
        self.assertEqual(self.left(), [])

    def test_a_child_given_the_lock_by_its_number_keeps_the_folder(self):
        # Python, like Node, closes the files its child would inherit
        for given, kept in (("", 0), ("int(os.environ['ANVIL_TEST_LOCK'])", 1)):
            script = f"import os, subprocess as s; print(s.Popen(['sleep', '30'], pass_fds=[{given}], stdout=-3, stderr=-3).pid)"
            pid = int(self.sh(f'"{sys.executable}" -c "{script}"').stdout or 0)
            self.assertTrue(pid, "the child was started")
            self.addCleanup(os.kill, pid, signal.SIGKILL)
            self.assertEqual(len(self.left()), kept)

    @unittest.skipUnless(shutil.which("chflags"), "needs a file that cannot be removed for a while")
    def test_a_folder_still_being_closed_is_tried_again_without_a_word(self):
        unlock = 'import os,subprocess as s; s.Popen(["sh","-c","sleep 0.6; chflags nouchg $TMPDIR/busy"], stdout=-3, stderr=-3)'  # closes the lock, as Chrome does
        r = self.sh(f"touch $TMPDIR/busy; chflags uchg $TMPDIR/busy; python3 -c '{unlock}'")
        self.assertEqual((r.returncode, r.stderr, self.left()), (0, "", []))

    def test_a_child_that_ends_just_after_its_test_leaves_nothing(self):
        self.sh('touch "$TMPDIR/used"; sleep 0.5 >/dev/null 2>&1 &')
        self.assertEqual(self.left(), [])

    def test_what_is_not_ours_or_cannot_be_read_is_kept(self):
        out = Path(self.base.name) / "elsewhere"
        self.sh("true")
        for d in (out, self.root / "other", self.root / "1-0"):
            d.mkdir()
        (out / "f").touch()
        (self.root / "2-0").symlink_to(out)
        (self.root / "1-0").chmod(0)
        self.sh("true")
        (self.root / "1-0").chmod(0o700)
        self.assertEqual(self.left(), ["1-0", "2-0", "other"])
        self.assertTrue((out / "f").exists())

    def test_a_foreign_folder_at_the_place_of_the_root_is_refused_and_kept(self):
        (self.root / "123-0").mkdir(parents=True)  # a name the runner would use itself
        (self.root / "123-0/precious").write_text("x")
        self.root.chmod(0o700)
        self.refused("not made by")
        self.assertEqual((self.root / "123-0/precious").read_text(), "x")
        self.assertEqual(self.left(), ["123-0"])

    def test_an_empty_foreign_folder_is_refused_and_kept(self):
        self.root.mkdir(0o700)
        inode = self.root.stat().st_ino
        self.refused("not made by")
        self.assertEqual((self.root.stat().st_ino, self.left()), (inode, []))

    def test_a_root_that_others_can_open_is_refused(self):
        self.sh("true")
        (self.root / "123-0").mkdir()
        self.root.chmod(0o1750)
        self.refused("not private")
        self.assertEqual(self.left(), ["123-0"])

    def test_a_root_that_is_a_link_is_refused(self):
        self.sh("true")
        (self.root / "123-0").mkdir()
        away = self.root.rename(self.root.with_name("away"))
        self.root.symlink_to(away)
        self.refused("not a folder")
        self.assertTrue((away / "123-0").is_dir())

    def test_the_first_runs_at_once_agree_on_the_root(self):
        for i in range(8):
            env = {**self.env, "TMPDIR": f"{self.base.name}/{i}/"}
            Path(env["TMPDIR"]).mkdir()
            ps = [subprocess.Popen([RUNNER, "true"], env=env, **QUIET) for _ in range(12)]
            self.assertEqual([p.wait(20) for p in ps], [0] * 12)
            self.assertEqual([p.name for p in Path(env["TMPDIR"]).iterdir()], ["anvil-tests"])
            self.assertEqual(list((Path(env["TMPDIR"]) / "anvil-tests").iterdir()), [])

    def test_a_test_of_a_nextest_run_touches_its_own_folder_only(self):
        self.sh("true")
        (self.root / "1-0").mkdir()
        self.sh('touch "$TMPDIR/used"', NEXTEST_TEST_PHASE="run")
        self.assertEqual(self.left(), ["1-0"])
        self.sh("true")
        self.assertEqual(self.left(), [])

    def test_many_at_once_never_lose_their_folder(self):
        script = 'touch "$TMPDIR/used"; sleep 0.05; test -e "$TMPDIR/used"'
        for _ in range(4):
            ps = [subprocess.Popen([RUNNER, "sh", "-c", script], env=self.env, **QUIET) for _ in range(20)]
            self.assertEqual([p.wait(20) for p in ps], [0] * 20)
        self.assertEqual(self.left(), [])

    def test_the_folder_is_outside_any_repository(self):
        env = {k: v for k, v in os.environ.items() if k != "TMPDIR"} | {"TMPDIR": os.environ.get("TMPDIR", "/tmp")}
        r = subprocess.run([RUNNER, "sh", "-c", 'cd "$TMPDIR" && git rev-parse --show-toplevel'], env=env, capture_output=True, text=True)
        self.assertIn("not a git repository", r.stderr)

    def test_cargo_and_nextest_use_it_and_cargo_run_does_not(self):
        (REPO / "target").mkdir(exist_ok=True)
        crate = Path(tempfile.mkdtemp(prefix="st228-crate-", dir=REPO / "target"))  # inside the repository: cargo reads its .cargo/config.toml
        self.addCleanup(shutil.rmtree, crate, ignore_errors=True)
        (crate / "src").mkdir(parents=True)
        (crate / "Cargo.toml").write_text('[package]\nname = "probe"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n')
        (crate / "src/main.rs").write_text(
            'fn main() { println!("{}", std::env::temp_dir().display()) }\n'
            '#[test] fn writes() { let d = std::env::temp_dir(); std::fs::write(d.join("used"), "").unwrap(); assert!(d.to_str().unwrap().contains("/anvil-tests/")); }\n'
            '#[test] fn hangs() { if std::env::var_os("HANG").is_some() { std::thread::sleep(std::time::Duration::from_secs(30)) } }\n'
        )
        env = {**self.env, "CARGO_TARGET_DIR": str(crate / "target"), "CARGO_INCREMENTAL": "0"}

        def cargo(*args, **more):
            return subprocess.run(["cargo", *args], cwd=crate, env={**env, **more}, capture_output=True, text=True, timeout=120)

        self.assertEqual(cargo("run", "-q").stdout.strip(), self.env["TMPDIR"])
        self.assertFalse(self.root.exists(), "`cargo run` creates nothing")
        for args in (("test", "-q"), ("nextest", "run")):
            with self.subTest(args=args):
                r = cargo(*args)
                self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
                self.assertEqual(self.left(), [])
        config = crate / "slow.toml"
        config.write_text('[profile.default]\nslow-timeout = { period = "1s", terminate-after = 1, grace-period = "0s" }\n')
        r = cargo("nextest", "run", "--config-file", str(config), "hangs", HANG="1")
        self.assertIn("TIMEOUT", r.stderr)
        self.assertEqual(len(self.left()), 1, "killed at once by nextest: left for the next run")
        cargo("nextest", "run", "writes")
        self.assertEqual(self.left(), [])

    def test_a_worktree_never_tests_what_another_one_built(self):
        # ST-229: one function body apart, sources older than the first build, one shared build folder
        (REPO / "target").mkdir(exist_ok=True)
        base = Path(tempfile.mkdtemp(prefix="st229-worktrees-", dir=REPO / "target"))
        self.addCleanup(shutil.rmtree, base, ignore_errors=True)
        for name, answer in (("good", 42), ("bad", 41)):
            (base / name / "src").mkdir(parents=True)
            (base / name / ".git").write_text("")
            (base / name / "Cargo.toml").write_text('[package]\nname = "probe"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n')
            (base / name / "src/lib.rs").write_text(f"/// ```\n/// assert_eq!(probe::answer(), 42)\n/// ```\npub fn answer() -> u32 {{ {answer} }}\n#[test] fn right() {{ assert_eq!(answer(), 42) }}\n")
            for p in (base / name).rglob("*.*"):
                os.utime(p, (1.7e9, 1.7e9))

        def cargo(name, folder, *args):
            env = {**self.env, "CARGO_INCREMENTAL": "0"}
            if args[-1] == "--doc":  # cargo gives the runner of a doctest nothing else to judge
                env["CARGO_TARGET_DIR"] = str(folder)
            else:
                args = (*args, "--target-dir", str(folder))
            r = subprocess.run(["cargo", *args], cwd=base / name, env=env, capture_output=True, text=True, timeout=120)
            return r.returncode, r.stdout + r.stderr

        for args in (("test", "--lib"), ("test", "--doc"), ("nextest", "run")):
            with self.subTest(args=args):
                self.assertEqual(cargo("good", base / "good/target", *args)[0], 0)
                code, said = cargo("bad", base / "good/target", *args)
                self.assertNotEqual(code, 0, "the other worktree's program passed")
                self.assertIn("Unset CARGO_TARGET_DIR", said)
                self.assertNotIn("1 passed", said)
                code, said = cargo("bad", base / "bad/target", *args)
                self.assertNotEqual(code, 0)
                self.assertIn("1 failed", said, "in its own folder it tests its own code")
                self.assertEqual(cargo("good", base / "good/target", *args)[0], 0)
        self.assertEqual(cargo("good/src", "../build/out", "test", "--doc")[0], 0, "its own folder, but relative to where cargo was started")

    def test_a_build_folder_over_its_limit_stops_nextest_before_the_first_test(self):
        copy = Path(self.base.name) / "copy"
        program = copy / f"target/debug/deps/probe-{1:016x}"
        program.parent.mkdir(parents=True)
        (copy / ".git").write_text("")
        program.write_text("#!/bin/sh\necho ran\n")
        program.chmod(0o700)
        du = Path(self.base.name) / "bin/du"
        du.parent.mkdir()

        def run(phase, kb):
            du.write_text(f'#!/bin/sh\necho "$@" >> {du}.log\necho "{kb}\t$2"\n')
            du.chmod(0o700)
            env = {**self.env, "PATH": f"{du.parent}:{self.env['PATH']}", "CARGO_MANIFEST_DIR": str(copy), "NEXTEST_TEST_PHASE": phase}
            r = subprocess.run([RUNNER, "--cargo", program], env=env, capture_output=True, text=True, timeout=20)
            return r.returncode == 0 and r.stdout == "ran\n", r.stderr

        def measured():
            log = Path(f"{du}.log")
            return log.read_text().splitlines() if log.exists() else []

        over = 10 * 1024 * 1024 + 1
        for phase in ("", "run"):
            self.assertTrue(run(phase, over)[0], "only the start of a nextest run is stopped")
        self.assertEqual(measured(), [])
        for _ in range(2):  # refused until it is emptied
            ran, said = run("list", over)
            self.assertFalse(ran)
            self.assertIn("/debug/incremental` (nothing is built again), or run `cargo clean --profile dev`", said)
        self.assertTrue(run("list", over - 1)[0])
        self.assertEqual(measured(), [f"-sk {program.parents[1]}"] * 3)
        self.assertTrue(run("list", over)[0], "measured once an hour")
        checked = copy / "target/.anvil-size-checked"
        os.utime(checked, (time.time() - 3700,) * 2)
        self.assertFalse(run("list", over)[0])
        for _ in range(2):
            ran, said = run("list", "no number: ")
            self.assertFalse(ran)
            self.assertIn("cannot be read", said)


if __name__ == "__main__":
    unittest.main()
