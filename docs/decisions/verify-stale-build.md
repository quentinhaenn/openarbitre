# Known limit: a verdict can be wrong after a file is replaced by an older one

- Date: 2026-12-22 · Status: **corrected by the change that carries this line** (pilot, 2026-12-22, A-06) · Concerns `law.verify`, from the page, a session or the command line.

## The limit

Cargo decides what to rebuild from file dates, not from contents. If a source file is replaced by another one with an older date, cargo keeps the old program. The test of the **old** code then passes, and `law.verify` records PASS for the **new** code.

Reproduced on small crates, 2026-12-22: `cp -p`, a directory swapped with `mv`, a link to an older file, and the same in a crate the tested one depends on.

**Proved with the real `law.verify`** (test `a_source_replaced_by_an_older_file_is_built_again`), verdicts read in the store, each version committed:

| Code | File date | Verdict before the correction | After |
|---|---|---|---|
| broken | today | FAIL | FAIL |
| the same | old | **PASS** | FAIL |

**It is rare.** Git is not a cause: `switch`, `restore`, `stash pop`, `merge`, `reset --hard` and `worktree add` write the current date (tried). It takes a copy that keeps dates, a move, an archive or a synchronisation tool.

**How to detect one after the fact:** a stored verdict does not tell. Verify the same commit again with the correction: a PASS that becomes FAIL was false.

## Corrections compared

| | Give the source files the current date before each verify | `cargo clean -p <our crates>` in the same build folder |
|---|---|---|
| Catches the cases above | yes (tried on three) | yes (tried on four) |
| Dependencies kept | yes | yes: same files, same dates (tried) |
| Another cargo **building** in the folder | same checkout only: both end well, ours waits for its turn and still sees a file replaced meanwhile (tried) | waits for its end (tried) |
| Another cargo **testing** in the folder | it ends normally (tried) | **breaks it**: its next program is gone, "never executed" (tried) |
| Side effect | changes dates, never contents, in the checkout; the next build there is longer once | removes the development programs of our crates, not the release one |
| Time | one rebuild of our crates: 43 s and 48 s in two tries on a loaded Mac | the same |

**Recommended: the dates.** For a build folder outside the checkout, links resolved, the clean stays as well: two checkouts give the same artefact name to the same crate, so another checkout's build made after our dates would be taken as ours. Two known costs: it removes the programs of another run in that folder; a build of another checkout made between the clean and the test is still taken as ours, a narrow gap that ends when shared folders end (ST-229).

Rules of the dates:

- **Which files:** those of the checkout being verified, and nothing else: no other worktree, no submodule, no file git ignores. Files git does not track yet are included, because cargo compiles them too: a new module copied with an old date is the same defect.
- **A link** is followed only when its target is inside the checkout. This holds for a linked folder too. A link to an old file outside is not corrected: it stays a known limit.
- **The build folder**, inside the checkout and not ignored, is left: cargo reads an artefact dated as its source as fresh.
- **A date that cannot be written** (read-only file, other owner): Verify refuses, names the file, starts no test and records nothing. It never goes on with a build it cannot vouch for.
- A dependency outside the repository (`path = "../.."`) is not covered.
- With a git clean filter (LFS, git-crypt), git can read a renewed file as changed, and the verify answers `revision_moved`.

Refused: rebuilding only when dates look suspicious. It misses the swapped directory and fires after ordinary edits.
