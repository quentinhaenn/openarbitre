# ST-118: coder brief B5b (Sonnet): T-3, T-4, T-5

After B5a is merged into the branch. Make the red tests of T-3, T-4 and T-5 green without touching any test. Read only: this brief, `06_red.md` (decisions 1 to 5), `crates/diff/src/lib.rs` (`summarize`, `check_against`), `crates/diff/src/coverage.rs`, `crates/diff/src/extract/risk.rs`, `crates/diff/src/check.rs` (`run_union_detailed`), `crates/codegraph/src/project.rs` and `query/impact.rs` (API only), `crates/diff/src/rust/cargo.rs` (crate names), `crates/cli/src/serve/gate.rs`, the three test files `summarize_st118.rs`, `summary_st118.rs`, `gate/st118_tests.rs`. Record the start commit first. No new dependency (`arbitre-codegraph` is already a dependency of `arbitre-diff`).

## Rules

- Never edit a test. A test you think is wrong: stop and report the test and the reason.
- Tests written from the spec are the authority; OLD tests are only a net for behaviour the spec keeps. If an old test blocks, stop and report it; the owner classifies it in `06_red.md`: (a) real regression, fix the code; (b) pins the old contract: it must cite the spec rule the old test contradicts, then the test is rewritten to the spec by the owner; without that citation it is a (c); (c) forces a design compromise (duplicate, exception, workaround): decided by the PILOT ONLY, you stop and report. Never keep or bend code just to satisfy an old test. `crates/cli/tests/diff_summary.rs:189` is a predicted (b): report it, do not edit it.
- Allowed files: `crates/diff/src/lib.rs`, `crates/diff/src/summary.rs`, new `crates/diff/src/radius.rs` (declare `pub mod radius;` in `lib.rs`), `crates/diff/src/check.rs` (only to expose what coverage needs), `crates/cli/src/serve/gate.rs`, `crates/cli/src/wiring/prs.rs` (the `decision()` schema fn only), `crates/codegraph/src/project.rs` (one accessor, below), new `docs/contract/ST-118.md`. Nothing else. Do not touch the `code.*` actions or the CLI catalogue for them (another session, ST-114).
- Comments: one line saying what, no history. Boring code. Add-only.

## T-3: coverage and risk (`crates/diff/src/lib.rs`, extend `decisions_of`)

- Coverage: the rules summary already comes from the `check_against` report. Get the `covered` set the same way: factor the body of `check_against` so one variant also returns the covered files (`check::run_union_detailed` / `run_detailed` already return them), keep `check_against` as the thin wrapper (no behaviour change). Build `coverage::Covering { violated, covered }` (`from_report` reads a `Report`; from the report `Value` use the `violations[*].at` file, the part before the last two `:`), then `coverage::coverage(decisions, &covering)`. The covering is computed on the head snapshot with the union of base and head invariants, as the summary's rules are.
- Risk: `extract::risk::risk(decisions, &all)` with `all` = the strictest of the three zone sides already built in `summarize` (head, base with its list, tip of the default base). Do not recompute the zones.
- Tests: `violating_file_marks_the_decision`, `covered_file_respects`, `risk_comes_from_the_strictest_zone`, `risk_cannot_be_lowered_by_the_head`; `file_outside_every_rule_is_uncovered` and `no_zones_declared_is_unrated` stay green.

## T-4: impact (`crates/diff/src/radius.rs`, called from `summarize`)

- Crates: for each `Cargo.toml` of the head tree with a `[package] name`, `(name, directory prefix)` (prefix `""` at the root, else `dir/`); reuse the name reading of `rust/cargo.rs` if it is reachable, else `toml_edit` (already a dependency).
- Index every head `.rs` file with `arbitre_codegraph::extract_rust`, `Project::build(files, &crates)`; same for the base files of the changed `.rs` paths (only to compare text).
- Changed symbol (06_red.md decision 5): a head symbol of a changed `.rs` file whose source text differs from the base symbol with the same id, or absent at base. Source text = the file text sliced at the node's span (`SymbolNode.span`; check the field names in `crates/codegraph/src/model.rs`).
- `project.impact(&changed_ids)`: `untouched_callers` = `symbols` that are not tests and whose file is not in `changed`, as `Caller { symbol, file }` (the file of a symbol id: no public accessor exists, add `pub fn file_of(&self, id: &str) -> Option<&str>` to `Project` in `crates/codegraph/src/project.rs`, one line over `by_id`/`symbols`; nothing else in codegraph); `tests` = `Impact.tests` whose file is not in `changed`. Both sorted.
- `impact = Some(Radius)` iff the head has at least one `.rs` file with a readable index; else `None`. Never let an impact failure fail the summary (leave `None`).
- Tests: `untouched_callers_are_listed`, `callers_changed_by_the_pr_are_not_listed`, `an_unchanged_symbol_has_no_radius`; `head_without_rust_has_no_impact_key` stays green.

## T-5: `prs.merge` (`crates/cli/src/serve/gate.rs`, `crates/cli/src/wiring/prs.rs`)

- `with_decision`: call `diff.summarize` (const `SUMMARIZE = "diff.summarize"`, same `pr`/`head` arguments) instead of `diff.summary`; remove the `SUMMARY` const if unused. Catalogue without it: no verdict, as today.
- `decision_input`: also remove a caller-sent `decision_impact`; after reading the summary, when it has `impact` (object with `untouched_callers` list and `tests` list) set `decision_impact` = `untouched_callers=<n> tests=<m>`.
- `read_summary`: after the rules, read `decisions` (when a list): each entry's optional `review`: `rejected` adds the rule line `decision <id>` after the violated rules and makes the state `fail` even when `verdict` is `pass`; `accepted`, `to_review`, absent: nothing; any other word: `unreadable`. `decisions_error` and an absent `decisions` change nothing. The existing rules (`head` must match, unknown rule state is unreadable, newlines in names replaced) stay. Replace newlines in the decision id like rule names.
- `prs.rs`, `decision()` schema fn: add the optional string prop `decision_impact` ("untouched_callers=<n> tests=<m>; set by the gate, never by the caller"). It reaches `merge_input()` through `decision()` already.
- Tests: the nine of `serve::gate::st118_tests` (`undecided_or_failed_decisions_do_not_fail_the_merge` is green today and stays so). Existing gate and prs tests stay green.

## AC-5: `docs/contract/ST-118.md`

One short page, English: the add-only keys of `diff.summarize` / `diff.summary` (`decisions`, `decisions_error` exclusive with it, `impact`), the optional `review` key the gate reads, the add-only `decision_impact` input of `prs.merge`, the migration (none: old stored bodies decode), and that `prs.merge` recomputes through `diff.summarize` and never trusts a stored summary or a client `decision_*`. Match the style of `docs/contract/ST-104.md`.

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

`git diff --name-only <start>..HEAD` must list only allowed files and no test file. Report: tests green, checks run, any test you contested, any old test that blocked (with the assertion that failed).

## Pilot decisions (2026-12-09), added by the owner

- `MAX_CHANGED_FILES` in `crates/diff/src/extract/mod.rs` goes from 1000 to **300** (a human reviewer cannot check decision logic across more). The red test `too_large_is_an_error_key` now uses 301 files. Allowed file added: `crates/diff/src/extract/mod.rs` (that constant only).
- `decisions_error` never fails the merge, and the gate sets the `prs.merge` input `decision_warning` to exactly `decisions not extracted (<error>): review the full diff`, dropping any client-sent `decision_warning` (red test `failed_extraction_passes_with_a_visible_warning`). Add `decision_warning` to `docs/contract/ST-118.md` as an add-only input.
- A `rejected` decision still fails the merge (the pilot's own gesture).
