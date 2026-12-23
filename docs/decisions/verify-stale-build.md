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

Verify builds in its own folder, `<target>/law-verify`, and records, for each file it watches, where the system resolves it, its content hash and its date. Code: `crates/cli/src/wiring/law_build.rs`. Rule in full: `.ctdd/stories/ST-238/fresh/03_rule.md`.

| Found | Done |
|---|---|
| the record reads, names this checkout, nothing was compiled in the folder since, and every watched file has the recorded path, content and a date not earlier | nothing is built |
| anything else, whatever the dates (an edit included), or a file that cannot be resolved or read | every artefact gets an old date: our crates are built again, rustc's cache kept |
| a vendored package changed; a source dated at or before 1970 plus one second | the folder is removed |
| a non-empty `law-verify` without cargo's `CACHEDIR.TAG`, or a link | `law_unwritable`, untouched |
| after the tests, a watched file has another content, inode or change time, or the check cannot be made | `revision_moved`, nothing recorded |

Cargo is never left to judge an edit: it cost 1 to 3 s out of 10 to 14, and it let through a link pointed at another file and a clock set back. The tests always run: only the build is reused. The checkout is never written. `<folder>/tmp`, where tests write, is neither read nor aged.

A run that finds the folder held takes the next one, `law-verify-2`: it never waits. Its cargo inherits the lock, so a Verify that dies does not free the folder while cargo builds.

Forced dates, `cargo clean` and cargo's unstable `-Zchecksum-freshness` were discarded. Measures, attacks tried and sources: `.ctdd/stories/ST-238/fresh/02_study.md`.

## Known limits

- 4.7 GB of disk for this repository, one folder per target folder and per simultaneous run. Deleting it is safe: the next verify builds it again, in about a minute.
- A file read without being declared: by a macro of the registry outside every package, or by a build script outside what git lists.
- The registry sources in `CARGO_HOME` are taken as unchanged, as cargo does.
- A folder swapped and put back during the run; a rustc that outlives its cargo; a cargo started by a test, which uses its own folder.
