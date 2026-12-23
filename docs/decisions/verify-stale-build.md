# `law.verify` builds what is on the disk

- Date: 2026-12-23 · Status: **corrected by the change that carries this line**. Replaces the forced dates of 2026-12-22, suspended by the pilot (A-06). · Concerns `law.verify`, from the page, a session or the command line.

## The defect

Cargo decides what to rebuild from file dates, not from contents. When a source file was replaced by an older one, cargo kept the old program, its tests passed, and `law.verify` recorded PASS for code it never ran.

**Proved with the real `law.verify`** (test `a_source_replaced_by_an_older_file_is_built_again`), verdicts read in the store, each version committed:

| Code | File date | Verdict before | After |
|---|---|---|---|
| broken | today | FAIL | FAIL |
| the same | old | **PASS** | FAIL |

It is rare. `git switch`, `restore`, `stash pop`, `merge`, `reset --hard` and `worktree add` write the current date (tried). It takes a copy that keeps dates, a move, an archive or a synchronisation tool.

A stored verdict does not tell whether it was false: verify the same commit again. A PASS that becomes FAIL was.

## The decision

Verify builds in its own folder, `<target>/law-verify`, and records the content hash and date of each file that folder was built from. It builds again only what it cannot show to be fresh. Code: `crates/cli/src/wiring/law_build.rs`.

| Found | Done |
|---|---|
| nothing changed | nothing is built |
| an ordinary edit, newer than the last run | cargo's incremental build |
| an older, added, removed or unreadable file; no usable record; a build by someone else in the folder | every artefact gets an old date: cargo builds our crates again, rustc's cache kept |
| a vendored package changed; a source older than 1970 plus one second | the folder is removed |
| a file changed while the tests ran | `revision_moved`, nothing recorded |

The tests always run: only the build is reused. The checkout is never written.

A run that finds the folder held takes the next one, `law-verify-2`: it never waits.

Forced dates, `cargo clean` and cargo's unstable `-Zchecksum-freshness` were discarded. Measures, attacks tried and sources: `.ctdd/stories/ST-238/fresh/02_study.md`.

## Known limits

- 4.7 GB of disk for this repository, one folder per target folder and per simultaneous run. Deleting it is safe: the next verify builds it again, in about a minute.
- A file read without being declared: by a macro of the registry outside every package, or by a build script outside what git lists.
- The registry sources in `CARGO_HOME` are taken as unchanged, as cargo does.
