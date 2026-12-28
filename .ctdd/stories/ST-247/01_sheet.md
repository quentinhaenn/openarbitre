# ST-247: fast and small daily builds

Hand-run. Light for every crate but `cli`: its helpers (`crates/cli/tests/support/**`) are always Full, so that commit stands alone; the pilot validated it on 2026-12-28 without the Full cycle. Mandate of the pilot, 2026-12-28: turn incremental compilation back on, group the integration tests, measure both together. No business logic, no project rule changes. No merge, no deployment.

## Need

After an edit, a build takes 7 to 36 s and a build folder several GB. Two causes, measured: `incremental = false`, and one linked program per test file (264 files).

## Rules

- **RG-247-1** A grouped crate has one program `all` (`tests/all.rs`) that mounts its test files by `#[path = "x.rs"] mod x;`. No test file is moved or renamed.
- **RG-247-2** Every `tests/*.rs` has exactly one program: mounted in `all.rs`, or declared `[[test]]` in the manifest. A test fails otherwise, so a new file is never silently left out.
- **RG-247-3** A file keeps its own program when it needs one:
  - it starts its own program again by test name (`current_exe`), or changes the environment or the folder of the process;
  - it installs something for the whole process (the SQLite test VFS);
  - it carries a `// CTDD:` tag: the machine seals a red test with `cargo test --test <file>`;
  - a law names one of its tests, or a rule or a documented command names its program (`conformance`, `s1_verdict`, `*_live`, the cost probes).
- **RG-247-4** `required-features` of a grouped file becomes `#[cfg(feature = "...")]` on its line, with the same feature.
- **RG-247-5** The set of tests is the same before and after, file by file and name by name, `#[ignore]` included. Only additions: the test of RG-247-2, once per grouped crate.
- **RG-247-6** Helpers mounted by several files of one program never hand out the same temporary folder twice (plain `cargo test` runs them in one process).
- **RG-247-7** `law.verify` gives the same verdict for every rule before and after.
- **RG-247-8** No file is named `tests/main.rs` or `tests/lib.rs`: proptest would then look for the recorded seeds elsewhere and stop replaying them.

## Tasks

- **T-1** Red test: `crates/core/tests/support/grouped_tests.rs`, mounted by each `all.rs`.
- **T-2** Group `anvil-diff`, then each crate where RG-247-3 to 7 hold.
- **T-3** `incremental` in `.cargo/config.toml`, if the combined measures support it.
- **T-4** Record: `docs/decisions/test-programs.md`, amendment of `build-dirs.md`.

## Out of scope

`law.rs`. In `AGENTS.md`, only the limit of a build folder changes (8 to 10 GB, decided by the pilot). In `crates/cli/tests/support/**`, only the name of the temporary folder of `tmp()` changes. Not grouped, too few programs to gain: `calendar`, `inbox`, `memory`, `prs`, `sources`. Shared build folders. Cleaning `target-a`, `target-b`, `target-c`.
