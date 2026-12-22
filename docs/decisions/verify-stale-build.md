# Known limit: a verdict can be wrong after a file is replaced by an older one

- Date: 2026-12-22 · Status: **open defect; the correction waits for the pilot** · Concerns `law.verify`, from the page, a session or the command line.

## The limit

Cargo decides what to rebuild from file dates, not from contents. If a source file is replaced by another one with an older date, cargo keeps the old program. The test of the **old** code then passes, and `law.verify` records PASS for the **new** code.

Reproduced on small crates, 2026-12-22: `cp -p`, a directory swapped with `mv`, a link to an older file, and the same in a crate the tested one depends on.

**It is rare.** Git is not a cause: `switch`, `restore`, `stash pop`, `merge`, `reset --hard` and `worktree add` write the current date (tried). It takes a copy that keeps dates, a move, an archive or a synchronisation tool.

**Until it is corrected**, after such an operation: `touch` the replaced files, then verify again.

## Corrections compared

| | Give the source files the current date before each verify | `cargo clean -p <our crates>` in the same build folder |
|---|---|---|
| Catches the cases above | yes (tried on three) | yes (tried on four) |
| Dependencies kept | yes | yes: same files, same dates (tried) |
| Another cargo **building** in the folder | both end well, ours waits for its turn and still sees a file replaced meanwhile (tried) | waits for its end (tried) |
| Another cargo **testing** in the folder | it ends normally (tried) | **breaks it**: its next program is gone, "never executed" (tried) |
| Side effect | changes dates, never contents, in the checkout; the next build there is longer once | removes the development programs of our crates, not the release one |
| Time | 43 s and 48 s in two tries (the two builds Verify runs, dependencies kept, on a loaded Mac: upper figures). About 0 s today when nothing changed; 72 s from an empty folder, with or without it | the same, not measured |

**Recommended: the dates.** Its rules:

- **Which files:** those of the checkout being verified, and nothing else: no other worktree, no submodule, no file git ignores. Files git does not track yet are included, because cargo compiles them too: a new module copied with an old date is the same defect.
- **A link** is followed only when its target is inside the checkout. A link to an old file outside is not corrected: it stays a known limit.
- **A date that cannot be written** (read-only file, other owner): Verify refuses, names the file, starts no test and records nothing. It never goes on with a build it cannot vouch for.
- A dependency outside the repository (`path = "../.."`) is not covered.

Refused: rebuilding only when dates look suspicious. It misses the swapped directory and fires after ordinary edits.
