# Architecture: ST-25, extractor eval harness

Zone Supporting / Std (dev tool; `.ctdd/cadre/03_archi.md`: MANQUE-1 is "un binaire ou des tests dans cette crate, hors du produit livré"). Crate `arbitre-diff`. No new crate, no new dependency (`toml_edit` is already local to this crate, ST-22), no change to `arbitre-core`, `arbitre` (the CLI), `.github/`, `scripts/`.

## Reuse (read before write)
- `facts::Location::at(path, text, offset)`: line and column of a TOML span, as `invariants.rs` does for refusals. No copy of the position logic.
- `invariants::prepare` + `check::run` + `repo::{root, list, snapshot}`: the verifier, called the way `lib.rs::check` calls it, for the pre-labelling. No second verification path.
- ST-22's three OSS trials (ripgrep, regex, tokio; `.ctdd/stories/ST-22/trials/*.toml`) give the shape of "probe" invariants files for repositories that have none.
- `repo.rs` already runs local `git` through one `Command` helper; the dev binary uses its own (network) calls, see "Boundaries".
- Not reused, not needed: `arbitre-core` actions and schemas (no action is added: `diff-eval` is not an `arbitre` action, so no conformance, no schema, no CLI wiring).

## Target changes

| File | Change | Zone |
|---|---|---|
| `crates/diff/src/eval/mod.rs` (new) | `pub mod case; pub mod score; pub mod prelabel;` re-exports | Std |
| `crates/diff/src/eval/case.rs` (new) | `Category`, `Decision`, `Case`, `Problem`; `parse_case(path, text) -> Result<Case, Vec<Problem>>`; `load_set(dir) -> Result<Vec<Case>, Vec<Problem>>`; `Predictions` parse and cross-check; `skeleton(&NewCase) -> String` | Std |
| `crates/diff/src/eval/score.rs` (new) | `Split`, `Scores`, `score(cases, predictions, split) -> Scores`, `Scores::render() -> String`, `Scores::failures(min_recall, min_precision) -> Vec<String>`, `tenths(hit, den) -> Option<u32>` | Std |
| `crates/diff/src/eval/prelabel.rs` (new) | `violations_of(root, invariants_text) -> Result<Vec<Violation>, String>`; `with_violations(case_text, &[Violation]) -> String` (toml_edit, preserves other bytes) | Std |
| `crates/diff/src/lib.rs` | one line: `pub mod eval;` | Full (existing file, unchanged zone) |
| `crates/diff/src/bin/diff-eval.rs` (new) | argument parsing by hand, `status`, `score`, `add`, `prelabel` commands, materialising (git) | Gen |
| `crates/diff/Cargo.toml` | **no change**: `src/bin/diff-eval.rs` and `tests/*.rs` are auto-discovered (this crate declares no `[[test]]`; verified) [DA F-14] | n/a |
| `crates/diff/tests/eval_{case,score,cli}.rs`, `crates/diff/tests/fixtures/eval/**` | tests and the synthetic set | tests |
| `eval/extractor/{cases,invariants}/` | the real set (PR 2) | data |
| `docs/eval-labelling.md`, `docs/decisions/ST-25-eval-set.md` | guide for Quentin; selection rule and why | doc |

## Boundaries
- **Library (`src/eval/**`) is pure or local**: parse text, compute numbers, run the verifier over a directory it is handed, rewrite a string. It starts no network process (INV-ST25-5), keeping the property `diff.check` promises (RG-15.1, `network.rs`) true of the crate as a whole.
- **Binary (`src/bin/diff-eval.rs`) owns the world**: argument parsing, reading and writing files, `git clone`/`fetch`/`worktree`, exit codes. It exists because the cache needs the network once. Tested by running it (`CARGO_BIN_EXE_diff-eval`) against temporary local repositories used as `repo` (a path is a valid `git clone` source), so CI never touches the network.
- **Seam for ST-26**: `score(cases, &predictions, split)` takes `predictions: BTreeMap<String, Vec<Decision>>`. ST-26 builds that map by running its `extract` over materialised cases and calls the same function; it adds a `run` command to the binary (named follow-up). The file format of predictions is the same loader, for extractors in other languages or by hand.

## Data model

```
Category   = Dependency | PublicApi | Migration | Module | Config      // scored
Gold       = Category + Other                                          // other: gold only
Decision   { category, files: Vec<String>, summary: Option<String> }
Case       { id, repo, pr: Option<u32>, title: Option<String>, base, head, split, changed: Vec<String>,
             labelled, cosmetic, decisions: Vec<(Gold, Decision)>, violations: Vec<Violation> }
Violation  { invariant, file, line }                                   // generated, never scored
Unit       = (case id, Category, file)                                 // BTreeSet, so dedup and order are free
Scores     { scored, unlabelled_skipped, rows: [Row; 5], cosmetic, false_alarms, other_units, unmeasured }
Row        { category, gold, predicted, hit }                          // ratios computed at render
```
Units are `BTreeSet`s of tuples: duplicate decisions collapse, `hit` is the size of an intersection, ordering is deterministic without sorting code.

## Flows

**score**: `load_set` (all problems or the cases) → parse predictions → cross-check ids against the set and split → for each scored case build `gold` and `predicted` unit sets → fill rows → render. Refusals stop before any number (INV-ST25-6).

**status**: `load_set` → counts → next three unlabelled in file-name order → print.

**add** (agent, once per case): resolve repository cache → verify commit and first parent → `git diff --name-only` → `skeleton` → write `cases/<id>.toml` (create-new, never overwrite).

**prelabel** (agent, once): for each unlabelled case: cache + worktree at `head` → `violations_of(worktree, invariants_text)` → `with_violations` rewrites only the `[[violation]]` tables in the file text.

## Key decisions
- **Units, not decision objects** [DA F-2]: matching decision to decision needs an assignment algorithm and a granularity convention that two humans never share; `(category, file)` sets need neither. The loss (decision counts, summaries) is acceptable: ST-26's "5 decisions out of 40 files" count is its own test, not a recall number.
- **Integer ratios**: `tenths(hit, den) = (2000·hit + den) / (2·den)`, gates by cross-multiplication. Exact, portable, mutation-testable, and the verifier's own float rule (ST-23 dogfood) stays quiet.
- **One file per case**: Quentin edits one small file at a time, git diffs show exactly what he labelled, an unfinished sitting is resumable by `status`.
- **Skeleton above a marker, labels below** [DA F-5]: generated fields (`changed`, `[[violation]]`) and human fields sit in different regions of the same file; `prelabel` rewrites only the `[[violation]]` tables with `toml_edit` (comments and layout preserved), so a later regeneration cannot damage a label.
- **Verifier violations come from a per-repository probe file, applied to the case's head** [DA F-6]: merged pull requests passed the repository's own check, so its own invariants on its own heads give no violation. The set therefore carries `eval/extractor/invariants/<owner>-<name>.toml` (the current `.arbitre/invariants.toml` for this repository, applied retroactively; probe rules for the others, as the ST-22 trials). A repository without such a file yields no violation, said so.
- **Hand-rolled arguments**: four commands, a handful of flags; `clap` would be a new dependency (foundation amendment) for nothing.
- **`main` returns `ExitCode`**: no `std::process::exit`, which the repository's own `never_calls` rule (ST-23) may forbid in `arbitre_diff`; also the better practice.

## Alternatives rejected
- A new crate `arbitre-eval`: a crate with one story and no second reader; crate edges and a new `Cargo.toml` for a dev tool. The sheet says `arbitre-diff`.
- Decision-level matching (greedy or Hungarian): see above; kept as follow-up 2.
- Storing the diff or the files of each case: size, licensing, staleness; hashes plus a cache are enough and are honest (a rewritten history fails loudly).
- An extractor baseline in this story: duplicates what ST-26 must write (path triggers), and is the first thing ST-26 does with this harness.
- Python or `gh` in the tooling: the story's tools are Rust and `git`; candidate selection (T-5) uses `gh` by hand, not committed code.
- JSON for labels: a human edits them; TOML takes comments and has the `toml_edit` already in the crate.
- Interactive labelling prompt: more code than the editor already gives, and slower for 40 files of free text.
- Gating in CI: the real set is not run in CI (needs network, and an extractor that does not exist yet). CI runs the synthetic set only, through `cargo test`. No change to `scripts/` or `.github/`.

## Risks
- The labelled set is small (about 40 cases): per-category numbers are coarse; `gold` and `predicted` are printed beside every ratio so nobody reads `100.0%` of 2.
- A single labeller: no agreement measure (named follow-up 4).
- The set rots if a repository rewrites history: `commit_unreachable`, never a silent rescoring.
