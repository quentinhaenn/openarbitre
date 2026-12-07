# Decision ST-25: the extractor eval set and how it is scored

- Date: 2026-12-07 · Story: ST-25 · Sources: `.ctdd/stories/ST-25/` (specs, architecture, plan v2, devil's advocate review, arbitrations A-1 to A-7).
- Status: the selection rule below is adopted; the defaults A-1 to A-7 were accepted by Quentin on 2026-12-07. The set is selected and frozen (section "The selection run").

## Decision

The extractor of ST-26 is measured on a labelled set of about 40 merged pull requests, kept as one TOML file per case under `eval/extractor/cases/` (references only: repository, pull request, base and head hashes, changed files; no third-party code). A dev tool, `diff-eval` (crate `arbitre-diff`, `src/bin/`), validates the set, builds new cases, pre-labels violations and scores predictions. Nothing of it runs in CI except a synthetic six-case set under `cargo test`.

## Why units, not decisions

A hit is a `(category, file)` pair present in both gold and prediction. Matching decision to decision needs an assignment algorithm and a granularity two people never share (one decision for two dependencies in one `Cargo.toml`, or two). Units need neither; the loss (decision counts, summaries) is acceptable. Decision-level and line-level matching are follow-ups.

## Why a held-out split

With about 40 cases a tuned extractor scores well on cases it has seen. `split = test` for the last hex digit of `head` in 0 to 3 (one case in four); ST-26 develops on `dev` and runs `test` once, at the end of its cycle.

## Why no baseline extractor here

It would duplicate the first thing ST-26 writes (path triggers), and a suggested category beside each file would anchor the labeller. Skeletons carry none; the guide says not to look at any extractor output.

## Why integer ratios

`tenths = (2000·hit + den) / (2·den)`, half up, and gates by cross-multiplication: exact, portable, testable at the boundary, no float.

## Selection rule

- **Repositories (40 cases)**: this repository (agent-written merged pull requests), 16; `tokio-rs/tokio`, 8; `BurntSushi/ripgrep`, 5; `rust-lang/regex`, 5; `LemmyNet/lemmy`, 6 (the only one with SQL migrations).
- **Case**: a merged pull request as `base` = first parent of its merge commit, `head` = the merge commit. A rebase-merged pull request is detected by the host's file list not matching `changed`, and dropped.
- **Filters**: at least one `.rs` or `Cargo.toml` file changed; at most 40 changed files; in this repository, not touching `crates/diff/` or `eval/` (the harness and the extractor are not measured on their own construction); at most 3 dependency-bot pull requests in all.
- **Strata** (computed from `changed` and titles, never from reading a diff): at least 6 touching a `Cargo.toml`; 5 touching `migrations/` or a `.sql` file; 6 adding a `mod.rs`, a `lib.rs` or a new `Cargo.toml`; 6 touching a config file (`.yml`, `.yaml`, a `.toml` other than `Cargo.toml`, or under `.github/`); 5 whose title announces formatting, typo, docs, rename or clippy.
- **Sampling**: merged pull requests in reverse merge order, every k-th qualifying one until the repository's quota is met, then older qualifying ones to top up a short stratum. No choosing by interest.
- **Freeze**: the date of the selection run is recorded here; the set is not extended afterwards without a new decision record.

## The selection run (frozen 2026-12-07)

- **Window**: the 100 most recent merged pull requests of each repository (`gh pr list --state merged --limit 100`). Qualifying after the filters: this repository 35, tokio 85, ripgrep 79, regex 87, lemmy 91. Every k-th qualifying one in reverse merge order, k = qualifying / quota (2, 10, 15, 17, 15).
- **Strata top-up**: the sql, new-module and title strata were short after sampling; older qualifying pull requests were taken for them, each replacing an untagged sampled pull request of the same repository, so the total stays 40.
- **Dropped** (`changed` differs from the host's file list, rule above): `openarbitre-181` (a generated `crates/web/dist` asset the host does not list), `openarbitre-187` (host lists more files than the merge's first-parent diff), `regex-1423` and `ripgrep-3487` (rebase-merged). The next qualifying pull request of the same repository took each place.
- **Dependency-bot pull requests**: none (bots and `bump` titles excluded; the cap of 3 was not needed).
- **Counts**: 40 cases: this repository 16 (13 dev, 3 test), tokio 8 (7, 1), lemmy 6 (6, 0), ripgrep 5 (5, 0), regex 5 (3, 2): 34 dev, 6 test. Strata, from `changed` and titles: `Cargo.toml` 13, `migrations/` or `.sql` 5 (all lemmy), new `mod.rs`/`lib.rs`/`Cargo.toml` 6, config file 10, title announcing formatting, typo, docs, rename or clippy 5.
- **Violations**: probe files in `eval/extractor/invariants/` (this repository's own invariants plus probe rules; three probe rules per external repository, import boundaries chosen so that real code trips them). 18 of the 40 cases carry at least one violation on a changed file. Probes are arbitrary on purpose: they feed ST-26's coverage reading, never a score.
- **Network**: blobless clones under `target/eval-cache/`; `git worktree add` failed intermittently on the first checkout of some heads and succeeded on a second `prelabel` run (the command is idempotent).

## Violations

Pre-labelling records, per case, the verifier's violations on `head` for files in `changed`, from `eval/extractor/invariants/<owner>-<name>.toml` (this repository's current invariants applied retroactively; probe rules for the others). It is data for ST-26's coverage reading (does a violation fall on a decision's files), never scored.

## Known limits

- Single labeller: no agreement figure (follow-up: relabel 8 cases after a week).
- `status` does not re-derive `changed` from the hashes (follow-up: `add --check`).
- About 40 cases make per-category numbers coarse: `gold` and `predicted` are printed beside every ratio, and categories with no gold are listed as unmeasured.
