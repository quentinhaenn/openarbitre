# ST-118: coder brief B5a (Sonnet): T-1 and T-2

Make the red tests of T-1 and T-2 green without touching any test. Read only: this brief, `06_red.md` (decisions 4 and 5), `crates/diff/src/summary.rs`, `crates/diff/src/lib.rs` (`summarize`), `crates/diff/src/extract/mod.rs` (enums), `crates/diff/tests/summary_st118.rs`, `crates/diff/tests/summarize_st118.rs`. Record the start commit first (`git rev-parse HEAD`). No new dependency.

## Rules

- Never edit a test. A test you think is wrong: stop and report the test and the reason.
- Tests written from the spec are the authority; OLD tests are only a net for behaviour the spec keeps. If an old test blocks, stop and report it; the owner classifies it in `06_red.md`: (a) real regression, fix the code; (b) pins the old contract: it must cite the spec rule the old test contradicts, then the test is rewritten to the spec by the owner; without that citation it is a (c); (c) forces a design compromise (duplicate, exception, workaround): decided by the PILOT ONLY, you stop and report. Never keep or bend code just to satisfy an old test. `crates/cli/tests/diff_summary.rs:189` is a predicted (b): if it fails, report it, do not edit it.
- Allowed files: `crates/diff/src/summary.rs`, `crates/diff/src/lib.rs`, `crates/diff/src/extract/mod.rs`. Nothing else (`lib.rs` and `summary.rs` are Full zone: smallest diff).
- Comments: one line saying what, no history. Boring code. Add-only: no key of today's output changes.

## Change per site

1. `extract/mod.rs`: add `Category::parse(&str) -> Option<Self>`, and for `Risk` and `Coverage` an `as_str` and a `parse` (`high|medium|low|unrated`, `respects|violates|uncovered`). `Category::as_str` exists.
2. `summary.rs`, `to_value`: emit, only when set, `decisions` (list of objects: `id`, `category`, `summary`, `files` (strings), `locations` (list of `{file, line}`), `risk`, `coverage`; an empty `Some([])` is emitted as `[]`), `decisions_error` (string), `impact` (`{untouched_callers: [{symbol, file}], tests: [strings]}`). Keys are sorted by the encoder; the literal strings in `summary_st118.rs` are the contract.
3. `summary.rs`, `from_body`: decode the three keys strictly. A missing key is `None`; a malformed decision (missing field, unknown `category`/`risk`/`coverage`) gives `None` for the whole body; `decisions_error` only accepts `change_too_large` and `decisions_unreadable`; both `decisions` and `decisions_error` present gives `None`. A body without the keys still decodes (old records).
4. `summary.rs`, `output_schema`: add `decisions`, `decisions_error`, `impact` as `required: false` with the shapes above (the existing props stay required). Note `prop` in the function sets `required: true`: build the three optional ones with `required: false`.
5. `lib.rs`, `summarize`: after the report and `zones_lowered`, compute the decisions and set `summary.decisions` / `decisions_error` (leave `impact` `None`, T-4):
   - `changed` is already the report's `changed_files`; base commit is `base_sha`.
   - Build the head and base snapshots through nested `checkout::with_checkout` (head `&head`, base `base_sha`) with `repo::snapshot(tree, repo::list(tree)?)`; run inside the closures.
   - `extract::extract(&base_snap, &head_snap, &changed, &readers)`: `Err(ChangeTooLarge)` gives `decisions_error = "change_too_large"`, `decisions = None`.
   - If some reader's `read(&head_snap).unreadable` has a path in `changed`, give `decisions_error = "decisions_unreadable"`, `decisions = None`. Any other failure in this block (checkout, listing) also gives `decisions_unreadable`; it must never fail the summary (AC-4).
   - Otherwise map each `extract::Decision` to a `SummaryDecision` (copy `id, category, summary, files, locations, risk, coverage`; drop `digest` and `origin`), in the order `extract` returns. `Some(vec![])` when none.
   - Coverage and risk stay at the defaults `Uncovered` / `Unrated` here (T-3).
   - Put the computation in one private function (`decisions_of`) so T-3 and T-4 extend it.

## Tests to turn green

- `cargo test -p arbitre-diff --test summary_st118` (11 tests, `old_body_without_decisions_decodes` is already green and must stay so).
- `cargo test -p arbitre-diff --test summarize_st118`: `summarize_lists_a_new_public_fn`, `no_structural_change_gives_empty_list`, `too_large_is_an_error_key`, `unreadable_reader_keeps_rules`, plus the defaults `file_outside_every_rule_is_uncovered`, `no_zones_declared_is_unrated`, `head_without_rust_has_no_impact_key`. The other seven of that file are T-3/T-4 and stay red.
- Every other test of `arbitre-diff` stays green.

## Checks (run from the worktree, `PATH` has `~/.cargo/bin`; no workspace run)

```
cargo fmt --check
cargo clippy -p arbitre-diff -p arbitre-codegraph --all-targets --all-features -- -D warnings
cargo test -q -p arbitre-diff --all-features
cargo test -q -p arbitre-codegraph --all-features
cargo clippy -p arbitre -p arbitre-prs --all-targets --all-features -- -D warnings
cargo test -q -p arbitre --all-features
cargo test -q -p arbitre-prs --all-features
```

Expected red left after B5a in `arbitre-diff`: only the seven T-3/T-4 tests of `summarize_st118`. In `arbitre`: the nine tests of `serve::gate::st118_tests` (eight red, T-5 is B5b) and possibly `diff_summary.rs:189`.

Then `git diff --name-only <start>..HEAD` must list only the three allowed files and no test. Report: tests green, checks run, any test you contested, any old test that blocked.
