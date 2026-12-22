# Evaluation: build folders, one per worktree (ST-229)

- Date: 2026-12-22 · Status: **proposal, the pilot decides** · Builds on `session-resource-lifecycle.md` ("Build directories", Q-4) and `test-temp.md` (the runner).

## The defect, reproduced

Two worktrees, one function body apart, sources older than the first build, one shared `CARGO_TARGET_DIR`: the tests of the wrong worktree **pass**, with `cargo test` and with nextest. Cargo compares dates and takes the program of the other worktree as fresh. Touching the sources first avoids it, when somebody remembers.

## Proposal

1. **Each worktree builds in its own `target/`.** No slot, no claim file. A slot can change hands only after a purge (pilot rule), so its next build is as cold as in a new folder: slots save no time, and they need a claim, a lock and a purge that this does not. Cargo already locks a folder during a build, and `git worktree remove` takes it away.
2. **The test runner refuses a program built outside its worktree** (two lines in `scripts/test-tmp.pl`). Tried on the case above: refused through `cargo test` and nextest; each worktree's own folder still works.
3. **`debug = "line-tables-only"`** for dev and test builds: to measure on the next full run that is needed anyway, before it is decided.
4. **Old copies.** Cargo never deletes a superseded build. The simplest limit is to delete `target/` when its size passes a budget, at the start of a session. The value needs the measure of point 3.
5. **sccache**: not now, nothing measured asks for it.

## Measured without building anything (2026-12-22)

| | `target` | `target-a` | `target-b` | `target-c` | `target-d` |
|---|---|---|---|---|---|
| `debug/deps`, GB | 11.2 | 8.1 | 7.3 | 11.0 | 10.5 |
| of which `.o` files (debug information), GB | 7.1 | 4.4 | 4.0 | 7.0 | 7.1 |

- `target-c` and `target-d` also hold about 6 GB each in `debug/incremental`; the three others hold none.
- Superseded copies are a large part: between a quarter and more than three quarters by a rough count (all but the 3 newest variants of each crate). `anvil` alone has 8 to 16 variants in four of the five folders.
- Spotlight lists no file under `~/Perso`: excluding the build folders would gain nothing there.

## Cargo's `build-dir`, tried and not kept

`build.build-dir` with `{workspace-path-hash}` gives each worktree a folder under one parent, and it does isolate the library code. But a test keeps the path of the program it starts (`CARGO_BIN_EXE_*`): after a change of `CARGO_TARGET_DIR`, a test of the wrong worktree started the other's program and passed. It is worth another look only if one parent folder is wanted. `-Z checksum-freshness` would remove the cause, but it is still unstable (cargo 1.99.1).

## Limits

- The runner sees tests only. `cargo clippy` and `cargo build` in a foreign folder are not refused.
- If a worktree builds in the folder of another one, the owner can then test the wrong code (tried: it happens). Nobody should set `CARGO_TARGET_DIR` any more; the runner refuses only the visitor.
- `law.verify` with a folder outside the repository would be refused when it runs on this repository; its default, `target/`, is fine.
- Disk: every active worktree has its own folder. The number of sessions that build at once becomes the limit.

## Not known yet

- Size and time with `line-tables-only`.
- Processor use of `syspolicyd` and XProtect during a build: the one sample taken had no compiler running (XProtect alone used 50 to 80 % of a core).
- The pilot's regression test (two worktrees, one function body apart, old dates) is written as a script only, below; it is not in the test suite yet.

## Prototype

Check added to `scripts/test-tmp.pl`, in the `--cargo` block, after the line that lets `cargo run` through (needs `use Cwd qw(abs_path);`):

```perl
  my ($from, $own) = map { my $d = abs_path($_) // ""; $d =~ s{/[^/]*$}{} until $d eq "" || -e "$d/.git"; $d } $ARGV[0], $ENV{CARGO_MANIFEST_DIR} // ".";
  $from eq $own or die "$ARGV[0] was built outside $own: it may hold the code of another worktree. Unset CARGO_TARGET_DIR.\n";
```

Script of the trial (`old`: today's runner, `new`: with the check). It works in a throwaway repository; `runner.pl` is a copy of `scripts/test-tmp.pl` beside it, and the first line names a scratch folder to replace:

```bash
#!/bin/bash
# Two worktrees of a throwaway repository, one function body apart, sources older than the first build.
P=$(mktemp -d /Users/quentin-pro/.claude/jobs/57a2b8e6/tmp/own-XXXX); cd $P; export TMPDIR=$P/tmp/; mkdir tmp; unset CARGO_TARGET_DIR; export CARGO_INCREMENTAL=0
git init -q -b main main; cd main; mkdir -p src scripts .cargo; cp ../../runner.pl scripts/test-tmp.pl; chmod +x scripts/test-tmp.pl
printf '[target."cfg(unix)"]\nrunner = "scripts/test-tmp.pl --cargo"\n' > .cargo/config.toml
printf '[package]\nname="probe"\nversion="0.0.0"\nedition="2021"\n' > Cargo.toml; echo /target > .gitignore
printf 'pub fn answer() -> u32 { 42 }\n#[test] fn right() { assert_eq!(answer(), 42) }\n' > src/lib.rs
[ "$1" = new ] && perl -0pi -e 's|(exec \{ \$ARGV\[0\] \} \@ARGV or die "\$ARGV\[0\]: \$!\\n" \}\n)|$1  # A test runs only from the build folder of its own worktree: docs/decisions/build-dirs.md\n  my (\$from, \$own) = map { my \$d = abs_path(\$_) // ""; \$d =~ s{/[^/]*\$}{} until \$d eq "" \|\| -e "\$d/.git"; \$d } \$ARGV[0], \$ENV{CARGO_MANIFEST_DIR} // ".";\n  \$from eq \$own or die "\$ARGV[0] was built outside \$own: it may hold the code of another worktree. Unset CARGO_TARGET_DIR.\\n";\n|; s|use Fcntl|use Cwd qw(abs_path);\nuse Fcntl|' scripts/test-tmp.pl
perl -c scripts/test-tmp.pl; git add -A; git -c user.name=t -c user.email=t@t commit -qm x --no-verify
git worktree add -q .claude/worktrees/bad -b bad; sed -i '' 's/{ 42 }/{ 41 }/' .claude/worktrees/bad/src/lib.rs
find . -name '*.rs' -exec touch -t 202612010000 {} +
t() { (cd $1; shift; env "$@" cargo test -q 2>&1 | grep -E "^test result|panicked|built outside" | cut -c1-190 | sort -u; env "$@" cargo nextest run --status-level none --final-status-level none 2>&1 | grep -E "Summary|built outside|error" | cut -c1-190 | sort -u); }
B=.claude/worktrees/bad
echo "= shared folder: good, then bad"; t . CARGO_TARGET_DIR=$P/shared; t $B CARGO_TARGET_DIR=$P/shared
echo "= a folder of the main checkout, used by the worktree"; t . CARGO_TARGET_DIR=$P/main/target-c; t $B CARGO_TARGET_DIR=$P/main/target-c
echo "= own target/"; t .; t $B; t .
echo "= hole: the worktree only builds in main's folder, then main tests there"
rm -rf target-h; (cd $B; CARGO_TARGET_DIR=$P/main/target-h cargo test -q --no-run 2>&1 | tail -1); t . CARGO_TARGET_DIR=$P/main/target-h
```
