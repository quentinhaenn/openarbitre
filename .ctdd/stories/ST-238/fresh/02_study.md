# ST-238: rebuild only what cannot be shown fresh

Asked by the pilot on 2026-12-22, when he suspended A-06. Measured on 2026-12-22 and 23, cargo 1.99.1, macOS (APFS).

## Answer

There is a better solution than 45 s at each Verify. Verify builds in a folder of its own and keeps the content hash and date of each file it was built from. Nothing changed: nothing is built. An ordinary edit: cargo's incremental build. Anything else: every artefact is made older than the sources, so cargo builds our crates again, with rustc's cache kept. The dates of the checkout are no longer touched.

It also closes false PASSes that the forced dates (first version of #659) left open.

## Measures on this repository

The commands of `cargo_test` for the two crates our laws select, `anvil` (`test-actions`) and `anvil-agents`, with `--no-run`: **build time only, the tests were not run or timed**. Edits: a comment in `crates/agents/src/card.rs` (S2, S3), in `crates/core/src/value.rs` (S4). Two tries, seconds.

| | S1 nothing changed | S2 edit | S3 other content, older date | S4 local dependency edited | Load |
|---|---|---|---|---|---|
| Before #659 | 0.3 / 0.2 | 13.8 / 13.8 | 0.3 / 0.2, **nothing built: wrong** | 17.5 / 17.1 | 13-15 |
| Forced dates | 18.9 / 22.8 | 21.9 / 23.7 | 22.7 / 26.2 | 23.7 / 26.7 | 13-16 |
| Cargo's own checksums | 0.3 / 0.2 | 7.6 / 11.7 | 7.7 / 12.3 | 11.4 / 15.9 | 22-26 |
| **Chosen** (prototype) | **0.8 / 0.8** | **9.5 / 11.9** | **10.1 / 14.4** | **12.2 / 13.0** | 17-22 |
| Crates built, chosen | 0 | 2 | our 13 | 9 | |

- The forced dates cost 19 to 27 s here, not the 43 to 48 s first reported: rustc's cache was warm. The first build after another worktree took 46 s.
- The first two rows and the last two were built in different folders, under different loads: compare orders of magnitude, not seconds.
- Hashing alone: 0.09 to 0.33 s for 2,979 files, 66.5 MB. The whole check, before and after: about 0.5 s.
- First build of the folder: 58 and 65 s, once. Test file added: 23 s; removed: 31 and 33 s.
- The figures are the prototype's (Python, around the same cargo commands). The Rust version was not timed on this repository.

## The five leads

1. **Fingerprint of the contents: kept.** Not enough alone, see the trap.
2. **Fingerprints Anvil already computes: discarded.** `law_hash` and `spec_hash` cover two files; `blob_sha` of the code index covers Rust files only, without manifests or included files; `HEAD` and `clean` say nothing of a tree with changes. Hashing everything takes 0.1 to 0.3 s: nothing to save. The helper `sha256_hex` is reused.
3. **Memory of the last verified state: kept**, tied to the folder. Features, profile, `RUSTFLAGS`, the compiler and declared environment variables are left to cargo: its fingerprint holds them by value, not by date. The verdict itself is never reused: the tests always run.
4. **Forced rebuild only in doubt: kept.**
5. **Cargo's own mechanism: discarded for now.** `-Zchecksum-freshness` compares contents, and is refused on a stable toolchain. It works with `RUSTC_BOOTSTRAP=1`, which also makes the compiler accept unstable code: Verify would pass code that does not compile for anyone else. It still misses build scripts (a documented limit) and a second file for a module (both tried). Cargo is preparing `build.fingerprint = "content"`; to look at again once stable.

Sources: module documentation of `src/compiler/fingerprint/mod.rs` at cargo `5f94df47`; Cargo book, "Unstable features" (`checksum-freshness`) and "Build cache"; tracking issue rust-lang/cargo#14136, still open, call for testing of 2026-09-03.

Also discarded: `cargo clean`. `--workspace` took 59 and 80 s, because it drops rustc's cache. With `-p`, one name cargo does not know (our fixture `atlas`) makes it delete nothing; with its result ignored, the old program ran.

## The rule

The folder is `<target>/law-verify`, with a record and a lock beside it. One Verify at a time holds it; another takes `law-verify-2`, and so on: a command line is not held by a run of the page. `build.build-dir` of a config is overridden.

**What the record states**, for each file: any artefact of the folder that reads it was built from this content, or is older than this date.

**Watched files:** those the compiler read (rustc's dep-info, files outside the checkout or ignored by git included) and every file git lists in a package. With a build script or a procedural macro of ours: every file git lists.

**Before the build**, for each watched file:

| Found | Done |
|---|---|
| same content, date not earlier | nothing |
| other content, read by the compiler, newer than the end of the last run | nothing: cargo sees it |
| anything else: older date, added, removed, unreadable, not named by the compiler | all artefacts aged |
| no record, damaged, other format; something was compiled in the folder since | all artefacts aged |
| a vendored package changed, or a source older than an aged artefact | folder removed |

**After the tests:** a file the compiler read has another content, date, inode or change time, or a folder above it was replaced: `revision_moved`, nothing recorded.

## The trap, and other attacks

A record "file, hash" is wrong once somebody else builds in the folder. So the folder is Verify's own, and the record holds the dates of rustc's dep-info files: a build by hand inside it shows.

Tried on a throwaway crate where the wrong program can be seen running:

| Attack | Before | Forced dates | Chosen |
|---|---|---|---|
| older file; in a dependency; swapped folder; link outside | false PASS | right | right |
| content A, then B built by hand, then A put back old | false PASS | right | right |
| `path` dependency outside the repository, older file | false PASS | **false PASS** | right |
| two checkouts, one build folder | false PASS | right; **false PASS** if the other builds a dependency after our dates | right |
| second file for the same module | false PASS | right | right |
| build script that does not name what it reads | false PASS | right | right |
| build folder not ignored; `build-dir` in the config | false PASS | right | right |
| `RUSTFLAGS`, features changed in an old manifest | right | right | right |
| record damaged, run killed, build failed in between | n/a | n/a | right |
| file or folder swapped during the run, then put back | not tried | not tried | refused |

A vendored package was tried in the Rust tests: false PASS with the forced dates, right now.

**False PASSes found in the prototype, then fixed:** a build by hand in the private folder; a folder swapped during the run; a source dated exactly 1970; a refused `cargo clean`. No deadlock when a test runs `law.verify` itself: it takes the next free folder.

## Limits left

- A procedural macro of the registry that reads a file outside every package without declaring it.
- A build script that reads outside what git lists; environment variables read without declaring them.
- The registry sources in `CARGO_HOME`, which cargo holds immutable too.
- A system clock set back between two runs, combined with an older file: not tried.
- Linux: not tried.

## Cost

- **Disk: 4.7 GB** for the folder on this repository, one per target folder and per simultaneous run; it grows like any target folder. This is the price of the solution.
- `wiring/law_build.rs` (new), `wiring/law.rs`, their tests. No new dependency, no new error id: `revision_moved` is given in more cases (the tree already had changes when the run began), `law_unwritable` when the folder cannot be prepared.
