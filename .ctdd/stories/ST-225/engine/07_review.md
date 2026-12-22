# ST-225 review (PR 2, engine)

Independent Opus reviewer, 2026-12-22, commit `20f18ac2`, tree `b0bfc805`. By reading, plus plain `git` in throwaway repositories. No cargo, no anvil binary: no test of this repository was run by the reviewer.

## Final verdict: APPROVED at `2d060738` (see "Third pass")

## First pass: CHANGES REQUESTED (small)

`diff.report` itself is sound: no case was found, on a well-formed repository, where a stored comparison differs from the one `main` stores. M1 and M2 are to be settled before merge, each by a few lines or by the pilot's explicit acceptance. The lows are at the author's choice.

## Medium

### M1 `anvil diff check --base` in a partial clone passes without the base's rules
`crates/diff/src/repo.rs:36-38` (the ban), `crates/diff/src/lib.rs:119-126` (the effect).

- **Case**: clone with `--filter=blob:none`, on a branch that weakens `.anvil/invariants.toml`. `git diff --name-only` still works, but `cat-file blob <merge-base>:<file>` now exits 128 (checked with git 2.56.1; without `GIT_NO_LAZY_FETCH` it downloads and answers). `check_body` turns that error into "no base rules" and a note. The change that weakens the rules is exactly the one that makes the base file missing, so the base protection goes when it is needed. The note says "base invariants file refused (1 problem)", which is not what happened.
- `docs/diff-check.md:50` promises that a pull request "cannot get past a rule by deleting, emptying or loosening it"; a CI checkout with `filter: blob:none` now breaks that. `main` downloaded the file and enforced it. The plan states this as a fact for the pilot; no acceptance is recorded.
- **Fix**: in the `Err(_)` arm of `lib.rs:119`, refuse when `checkout::partial_clone_guard(root)` fails, as `diff.summarize` and `diff.report` do. One test on the partial clone of `tests/partial_clone.rs`.

### M2 The new core file is declared `Std`
`.ctdd/stories/ST-225/zones.toml:3`.

- `blobs.rs` now decides what `evidence.rs` verifies and what every stored comparison contains; the logic moved there from `evidence.rs`, which is Full. Declared `Std`, it lowers the mutation threshold from 85 % to 70 % for that logic.
- **Fix**: remove it from the list; an unlisted file is Full.

## Low

- **L1 A failed listing is kept for the whole build** (`blobs.rs:53-59`). One transient `ls-tree` failure in `symbols::annotate`, which runs first, now makes both `impact` and `structural` fail; on `main` each listed for itself. Bounded: `diff_read.rs:348` stores nothing when an analyzer failed, so the next request rebuilds. Fix: keep only `Ok` in `trees`.
- **L2 Two malformed trees read differently** (checked with git on hand-made trees). (a) A `100644` entry that names a commit: `cat-file blob` refuses it, `cat-file --batch` returns the commit's text, so `text` goes from `None` to `Some`. (b) Two entries of one name: `entry_at` takes the first, the listing's map keeps the last. `git fsck` reports both. Fix for (a): in `blob_capped`, require `blob` as the second word of the header. (b) can stay.
- **L3 Memory has no stated ceiling in the code.** `Blobs.files` keeps every text asked by path. The `rules` analyzer asks both sides of every changed file, so 300 files near 1 MiB give about 600 MB per build, and `serve` runs two at once. `main` dropped each text after use. Measured peak: 242 MB. Fix: a `ponytail:` comment on `files` with the ceiling and the way out (AGENTS.md asks for one).
- **L4 Documents behind the code.** `docs/contract/ST-206.md:149` lists the fields of `Context` without `blobs`. `02_plan.md` says `cache_db` ignores `--store`: since the merge of `main` it follows it (`agents_exec.rs:79-87`, `store.rs:17`).
- **L5 Tests that check less than their name.** `a_reader_that_dies_drops_no_evidence` checks only the test's own citations, not `impact` or `structural`. `a_report_leaves_the_files_it_parsed_in_the_index` proves the write, not the read. No test fails if `known` is removed. The byte identity was measured by hand on eight pull requests; the repository keeps only its existing goldens.

## Over-engineering

- `checkout.rs:413-414`: delete: the two `.env(..)` lines, now set by `git_prog`.
- Otherwise lean: one struct, no new dependency, thin `_in` variants needed to keep the public signatures.

net: -2 lines possible.

## The points asked

- **`text` and `regular` against `entry_at` + `read_at`**: same on names (only ASCII paths use the listing, so U+FFFD and decomposed names never do), modes (both keep 100644 and 100755; a link is `None`), caps (over `MAX_READ` falls back and is refused again), and order (`paths` are the keys of a `BTreeMap<String, _>`, the byte order the search uses). A missing subtree or blob falls back to the single reads. Exceptions: L2. By reading only: in a SHA-256 repository the old code dropped base-side evidence (64-hex id refused by `rev_safe`) and the new one keeps it.
- **Dead reader**: `blob_capped` kills the process and the next read starts another, so one failure costs one file. `impact` and `structural` see `CannotRead` for that file, as on `main`. The only shared failure is L1.
- **Borrows**: no panic path. `load` borrows `trees` while `files` is borrowed, two different cells; nothing called inside comes back to `file`, `tree` or `commit`, and the indexer is never called under a borrow.
- **Parse cache**: unreadable file, busy database, undecodable row or other version all end in a fresh parse; a busy one costs up to 100 ms per call. A row that decodes but came from another extractor under the same version would enter a stored comparison; only the two pinned digests guard this.
- **`git_floor.rs`**: a fair edit. Generic calls are now held to the stricter list; `--no-lazy-fetch` is still checked on reads.
- **`ST-35-serve.md`**: true to `serve/mod.rs`, `compute.rs`, `changes.rs` and `live.ts`. One nuance: a waiting run also joined by another page is not pushed out, only this page's wait is.

## Callers that change because `git_prog` forbids downloads

Only partial clones are concerned.

| Caller | Effect |
|---|---|
| `diff check --base` | M1 |
| `diff check` without base | none: reads the disk |
| `diff.report`, `diff.summarize`, `diff.summary`, the pre-push hook | none: `comparison::guards` refuses first |
| `prs` triage (`prs_triage.rs:83`) | zone `Unknown` when a zones file is missing |
| agents (`agents_chantier.rs`, `agents_pack.rs`: `blob_at`, `read_tree`, `zone_files`) | a missing blob reads as absent, silently; files of checked-out commits are local, so exposure is small |
| `code`, `law`, `kg`, `repo` | none: disk reads, or already without download |

No fetch on purpose goes through `git_prog`: `fetch_pull` (`wiring/diff.rs:149`), `diff-eval` and `crates/sources` build their own commands.

## The pilot's conditions

1. **Immutable ids at the start**: met. Head must be 40 hex, base is resolved before the key, the merge base before `Blobs` exists; both are recorded with `known`.
2. **No implicit download**: met. Every git process of the library is built in `git_prog`, `cat-file --batch` included; the one exception, `git --version`, reads no object. No network access added.
3. **Guards first**: met. `diff_read.rs:305` runs them before the stored comparison is looked up, `comparison.rs:169` before any object read. They no longer run per evidence item, as planned.
4. **Caps and refusals**: met. No constant or refusal changed.
5. **Byte-identical**: met by reading on well-formed repositories, and by the author's eight measures, which the reviewer did not replay.

## Not checked

Test results, the figures of T-7, the byte comparison of the eight pull requests, behaviour on Linux, and whether a hosting service accepts the trees of L2.

# Second pass (2026-12-22, `e548b316`, diff from `20f18ac2`)

By reading, plus plain `git` in throwaway repositories. No test of this repository was run by the reviewer.

## Final verdict: APPROVED, on condition that the pull request on `diff check` below merges first

| Finding | State |
|---|---|
| M1 | Moved to the other branch. Until that one is in `main`, this branch alone still has the hole. |
| M2 | Fixed: `blobs.rs` is unlisted, so Full. |
| L1 | Fixed: only a listing that succeeded is kept; the read borrow ends before the insert. A clone with a missing subtree now pays one failed listing per file, which is acceptable. |
| L2 (a) | Fixed: the header must say `blob`. An entry naming a tag of a blob still answers as before, through the single reads. The new test fails without the fix, since the commit's text would come back. |
| L2 (b) | Left, agreed. |
| L3 | Fixed: the ceiling is stated. |
| L4 | Plan corrected. The `Context` line of `docs/contract/ST-206.md:149` is open, for the pilot. |
| L5 | `known` is now covered (no `rev-parse --verify` in a build). The dead-reader test still checks only its own citations, and the report's read of the cache rests on the tests of the shared helper. Accepted. |

The two `.env` lines are gone and `git_prog` still sets both variables. No new finding.

# Review of `fix/diff-check-explicit-refusal` (phase 8)

First pass only; the whole review, approved, is in `../diff-check/07_review.md`. Merged as #602.

Uncommitted diff on `fcb82baa`: `crates/diff/src/lib.rs`, `src/repo.rs`, `tests/base.rs`. Same limits as above.

## Verdict: CHANGES REQUESTED (small)

The core is right and closes M1: a base file git cannot read is `base_unreadable` (exit 3), a file it read and does not accept keeps its note, as ST-24 decided. A missing `.anvil` directory object is caught too (`ls-tree` exits 1, checked). C1 and C2 are to be fixed before merge.

## Medium

### C1 `diff check --base` now needs git 2.45 on every repository
`lib.rs`, `check_report`: `partial_clone_guard` goes through `git_binary()`, which refuses git below 2.45.0, and every error of the guard is returned.

- **Case**: a complete clone with Apple's git 2.39.5 (`/usr/bin/git` on this Mac), or any older distribution git. The check worked; it now ends in `git_unsupported`.
- **Fix**: refuse only on `Err(ReadError::PartialCloneUnsupported)` and let the check go on otherwise. Nothing is lost: a base file that is really missing is still `base_unreadable`.

### C2 A check that could not run exits 1, like a broken rule, and is not documented
Same lines: `ActionError::refusal` is exit 1. `docs/diff-check.md` gives 1 to `check_failed` only, and `action.yml` describes it as "check failed". Every other "could not run" of this command is exit 3. The message is the bare id, so the Action's annotation reads `partial_clone_unsupported` with no way out.

- **Fix**: `ActionError::tool_error` with a sentence ("this is a partial clone: fetch it without `--filter`"); the id in the exit 3 row of `docs/diff-check.md`, and one line under `--base`. The test's category changes with it.

## Low

- **C3 No test on `diff summarize`.** The change there is good: with an unreadable base it used to store a summary that said nothing of the base's rules, and now ends in `check_failed_unreadable` with nothing stored. One assertion on `summarize_with` in the "hole" test would hold it.

## Other paths where a check that could not run looks like a success

Both exist on `main`; not for this pull request.

- **Sparse checkout** (`repo.rs`, `list`): tracked files missing on disk are left out, and nothing in the report says so. A CI checkout with `sparse-checkout` passes on the files it has. Worth a follow-up: count them in the report, or refuse.
- **`untested_rules`** (`summary.rs`, `specs_of`, `checks_in`): an unreadable spec or tree reads as absent, so an alert can be missing or extra. It never changes the verdict.

Checked and sound: a failed `git diff` or merge-base is an error, an unreadable head file in scope fails the check, an unreadable zones list makes every path Full. A malformed base file or a link in its place passes with a note, by the ST-24 decision.

## Effect on `diff summarize`

It runs its own guards first, so the new guard in `check_report` does not touch it. Through `check_body` it gains the refusal of C3. An unreadable head file now names `repository_unreadable` instead of `invariants_refused` inside the same `check_failed_unreadable`.

# Third pass (2026-12-22, `2d060738`, tree `022703c9`, changes since `e548b316`)

By reading, plus one plain `git diff` in a throwaway repository.

## Final verdict: APPROVED

#602 is merged, so the condition of the second pass is met. The branch's own changes since then are the merge resolution in `compose.rs` and `evidence.rs`, the contract line and the review files. The two other merges changed nothing by hand (`git show --remerge-diff` is empty).

## `compose.rs`, `Files`

Same answers as the `text_at` it replaces: a missing commit, a missing file, a file over `MAX_READ` or not UTF-8 is `None`; names that are not ASCII take the single reads; the partial clone guard still runs, once per revision instead of once per file. The callers in `compose`, `carry` and `revision` treat `None` as before.

- **Memory**: each `Files` lives for one call. It holds every text twice, in `Blobs` and as lines, and `carry` can open four commits. Bounded by the files the blocks and the evidence name.
- **Cost**: `revision::evidence` opens a `Files` per decision, so a decision lists each tree it reads again. By process count this is still no more than the single reads. Passing one `Files` in is the way out if it is ever measured as slow.

`text_at` had no other user; dropping it in `evidence.rs` is right.

## "An unreadable file read as empty cannot be observed": not quite

- True for `carry.rs:311`: `wanted` has at least one line, and an empty file has no window of that size. True for one-line spans, which start at line 1 or later.
- **False in `candidates`** (`compose.rs:249-258`). An unreadable file gives `len` 0, so a block that starts in the first 11 lines gets the range `{1, 0}`. `span` on an empty file answers `Some("")` for it, since `[][0..0]` exists, and an empty excerpt would be sent. With `None` nothing is.
- **Case**: a file whose first line goes from UTF-8 to Latin-1. Git shows it as text (checked), the old line is read, the new side is not.
- The code is right today, since it answers `None`. **E1 (low)**: a test on `candidates` with that file, asserting that no excerpt has an empty text, would catch the wrong case that no test catches now.

## Contract

The line matches the code and names the signature. **E2 (low)**: the document says amendments are listed in the sign-off tables; the one of PR 3a has no row for `blobs`.

## Readers of git objects that came with `main`

None skips the rules. `declared.rs`, `carry.rs` (`canon_diff`, `is_ancestor`) and `compose.rs` all go through `git_prog`, so no download. `diff.report` and `diff.interpret` run `comparison::guards` before they read (`diff_read.rs:348`, `diff_interpret.rs:224`). #580 and #587 add no process of their own outside tests.
