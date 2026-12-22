# ST-225 review (a summary says what it could not check)

Independent Opus reviewer, 2026-12-22, commit `729d08c7`, tree `b721267a`, diff against `origin/main` (`dd9a2422`). By reading only: the scenarios are traced in the code, not run.

## Verdict: CHANGES REQUESTED (small)

The stored key is right end to end and the rules row of the review page never reads an old or refused summary as clean. One other page still does (F1), half of AC-4 has no test (F2), and one kind of unreadable test file still gives a wrong claim (F3).

## Findings

**F1, medium. The old review list ignores `base_refused`.** `crates/web/ui/src/screens/Review.tsx:135` and `:203`.
Still served at `#/review?m=live`, linked as "Open the old list" (`screens/ReviewG3.tsx`). Scenario: a stored summary with no `base_refused`, or with `true`. The page prints "Decisions by the rules that read their files: 5 without a violation, 0 with a violation", with Accept and Merge under it, and nothing about the base. The coverage was computed without the base's rules, or possibly so. AC-3 is met on one page only.
Fix: keep `gateOf(r)`'s `baseRefused` next to `toReview` and show the existing sentence (`BASE_UNKNOWN` or `BASE_REFUSED`, to export) above the coverage line, with `ComputeSummary` when unknown; or remove the link and the page if it is retired. One browser case with `oldSummary` on `m=live`.

**F2, medium (test). Nothing tests tests that cannot be read (AC-4).** `crates/diff/src/summary.rs:510`, `:573-580`; `crates/diff/tests/untested_st163.rs`.
All three new tests break a spec, never a test file. Replacing `Err(CannotRead) => return Err(..)` by `continue` (the old behaviour) leaves them green: a base whose test blob is missing then finds no check there and the claim is wrong again. The six broken versions listed by the author do not include this one. The `laws/` listing failure (`:544-553`) has no test either.
Fix: one test calling `summary::untested_rules` on the existing `repo()` after deleting the loose object of `src/lib.rs`; expect no rule and "tests at <sha>".

**F3, low. A test file that is not UTF-8 still counts as absent.** `crates/diff/src/summary.rs:511`.
Scenario: the head changes `REF-01` and also its test, and that test file now holds a Latin-1 byte. It is skipped, `untested` finds no check at head, and `REF-01` is named as untested although its test changed, with no note. AC-4 and the new line of `docs/diff-check.md` ("never count as absent") say otherwise. The reverse (bad byte at base only) hides a claim. Low because such a file does not compile.
Refusing every such file would put a note on each law change in a repository with a binary `.rs` fixture, so do not simply merge the arms. Fix: remember that a file was skipped and return `Err` only when one of `checks` found no match; or state the limit in the doc and in a comment.

**F4, low. The note does not name the test file, and "cannot be read" also covers a malformed spec.** `crates/diff/src/summary.rs:510`, `:573`, `:484`; `crates/diff/src/report.rs:313`.
`checks_in` builds "`<path>` cannot be read", then `map_err(|_| at("tests", sha))` drops it: the reader gets "tests at 1234abcd cannot be read" and must search the whole tree. A spec that is valid text but does not parse gets "cannot be read" too, which points at git rather than at its syntax.
Fix: return the path as the error and use `at(&path, sha)`; word the note "cannot be read or parsed".

**F5, low. An old summary with no rule still states a cause it cannot know.** `crates/web/ui/src/gateReads.ts:81`.
Before `4ac08f3b` (2026-12-22), a refused base with no rule at head was a pass with `rules: []`, and could be stored. For it the row says "This repository declares no rule: nothing was evaluated", while the callout below says the base is unknown. The state is `unknown`, so it is not shown as clean.
Fix: in the empty case, return `BASE_UNKNOWN` when `baseRefused` is `null`.

## Over-engineering (ponytail-review)

- `summary.rs:481-492`: shrink. `blob_at` lists the tree again and starts a `cat-file` for each spec, unchanged ones included, though the entry is in hand. Make `checkout::utf8` `pub(crate)`, read by entry with one `Batch` as `zone_files` does. Optional: this repository has two specs.
- `summary.rs:510`: delete the message nobody reads, if F4 is not taken.
- Otherwise lean. net: about -5 lines possible.

## Checked, no finding

- Merge gate: `with_decision` calls `diff.summarize`, never the stored record, and `read_summary` ignores unknown keys. The new key changes no merge verdict; a refused base still passes there, as before and as the contract says.
- `store`: an old body differs from the recomputed one, so computing again rewrites it once (`written: true`), then is idempotent. `--base` is still never stored. The callout's button uses the default base, so it does clear the unknown state.
- `diff.summary` returns an old record without the key; `from_body` refuses a non-boolean, which falls back to computing. `revalidate` and the count in `prs.list` still decode old records. The count claims nothing about rules.
- `from_report` leaves `None`; its only production caller, `summarize_with`, sets the value from the report itself.
- Rules row: `violated` and `weakened` keep their word and add the base sentence; `mergeRow` never says pass.
- No note for nothing: equal blob ids are skipped, and `compile_contract` of equal specs yields no rule, so no claim is lost. With no changed rule the trees are not read.
- `read_tree` has no size cap, so a large `.rs` file is not `CannotRead` here; only a missing or damaged object is. An absent path cannot occur, since paths come from the same listing.
- A spec added, removed or repaired is handled; an unread spec does not silence the claims on the others.
- The verdict and the headline do not read `note`. `action/annotate.jq:15` matches the start of `note`: the base sentence comes first, so its warning still fires. An unread spec alone gives no annotation, as `untested_rules` gives none.

## Not checked

- No test, build or browser suite was run; the 32 passing tests and the six broken versions are the author's.
- The freshness amendment, recorded and not built here, beyond reading it.
- Real stored records, on purpose. How many predate the key is unknown.
- Old Anvil binaries sharing the store with this one, and Windows paths.
