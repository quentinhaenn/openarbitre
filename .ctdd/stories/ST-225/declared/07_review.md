# ST-225 declared sources: phase 8 review

Commit `4ea178e6` (tree `4ff805e2`), diff against `origin/main`. Read only: nothing was run.

## Verdict: APPROVED

No blocking or major finding. The three below are low and can wait.

## Does `collect` still give the same result?

Yes on any repository git considers well formed. When the shared reader has no text, `head_text` runs the old code unchanged, so errors and limits come from the same place as before. Only a text the reader returns could differ:

| Case | Reader | Result |
|---|---|---|
| Symlink, submodule, directory, absent path | no text | old read: `PathAbsent` |
| Over 1 MiB, not UTF-8 | no text (same cap, same strict decoding) | old read: same error |
| Missing blob, entry naming a commit | no text, reader killed then respawned | old read: same error |
| Dead reader | falls back inside `Blobs::load` | same text |
| Missing subtree | whole listing fails, single reads | same text for the other files |
| Non-ASCII path | never matched against the lossy listing | same single read |
| Odd ASCII path (newline, `:/`, `*`) | exact match on `-z` output | same as the literal pathspec |
| Replace refs | `--no-replace-objects` on both paths | same object |

- Order: the loops over blocks and stories are unchanged; the reader decides no order.
- Callers: only `Analysis::new` (`crates/cli/src/wiring/diff_read.rs:258`), reached from `diff.report` and `diff_interpret.rs:231`. Both run `comparison::guards` first, so git below 2.45 and partial clones are refused before the reader starts.
- Two theoretical differences: a passing git failure gets another try, so a file once reported unreadable may now be read; a malformed tree with the same name twice gives the last entry, where the old read took the first.

## Findings

1. **Low. The count is constant only for files the reader has text for.** `crates/diff/src/declared.rs:371`. A change touching 40 stories without a sheet runs 40 `ls-tree`, as before. A file over the cap costs four single reads instead of two, and if the whole listing fails it is tried again for each file. This is rare: one story directory at this commit has no sheet. Smallest fix: say in AC-1 "for the files that can be read".
2. **Low. The count test has no story sheet.** `crates/diff/tests/blobs.rs:277`. If `cycle_docs` built its own `Blobs` for each story, the results would be right and every test would pass. Smallest fix: add a readable sheet per file to the prepared repository, and count the `cycle_doc` items in the child.
3. **Low. Texts are kept although each is read once.** `crates/diff/src/declared.rs:247`. With 300 changed code files near 1 MiB, one opening holds about 300 MB until `collect` returns, where it held one file before. The note at `crates/diff/src/blobs.rs:20` covers a build only. It does not add to the build's own reader, already dropped. Smallest fix: name `collect` in that note; drop the texts if a real change comes near it.

## Tests

- The count test fails on the old code (the author reports 27 and 57 processes), and its child checks one comment per file, so an empty result cannot pass.
- `a_reader_that_dies_drops_no_evidence` runs the same child, so it now covers the fallback of the declared sources too.
- The new sheet test separates the two outcomes: treating an absent sheet as unreadable fails its first assertion, ignoring a read error fails its second.
- Not covered, before or now: the `declared_unreadable` limit of a code file (`declared.rs:447`). The sheet test covers the shared `head_text`, not that branch.

## Over-engineering

Lean already. Ship. The second look in `head_text` is needed: `Blobs` does not say why it has no text.

## Not checked

- No test, build or lint was run; the author's counts and the two broken versions are taken as reported.
- Timings, and the cost of listing the whole tree for a small change in a very large repository.
- The eight real pull requests named in step A ("same reports"): no comparison of reports was seen.
