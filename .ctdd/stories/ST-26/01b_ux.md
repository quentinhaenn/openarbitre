# UX: ST-26 (a list in the summary and in the PR panel; no new screen)

Users: the **pilot**, who reads decisions in the PR panel (frames 05a to 05c, "What it decides") and in the output of `arbitre diff summarize`; the **author of the extractor**, who runs `diff-eval run` then `score`. The route to accept a decision is ST-27's; the panel text is ST-64's and ST-53's.

## What the pilot reads (text rendering; the interface shows the same fields)

```
decisions (4)
  high    adds dependency "sha2" to crates/diff/Cargo.toml                                  respects
  high    changes the public API of crates/core/src/lib.rs: adds 1, removes 1, changes 0   violates
  medium  creates module rust:arbitre_diff::extract                                         uncovered
  low     changes configuration .github/workflows/ci.yml                                    uncovered
```
Columns: `risk`, `summary`, `coverage`. In the interface the files and `file:line` sit under each row. Order: category (`dependency`, `public_api`, `module`, `migration`, `config`), then first file, then id. No decision: `no structural decision in 12 changed files`. Over the limit: `decisions unavailable: change too large (1204 changed files, limit 1000)`, verdict and rules as usual.

The invariants file reads `high  changes the repository's invariants (.arbitre/invariants.toml)`. ST-24's distinct "invariant weakened" alert stays its own block above the list, never merged into it.

## Summaries (fixed templates, one sentence)
- dependency: `adds dependency "x" to <manifest>` · `removes dependency "x" from <manifest>` · `changes dependency "x" in <manifest>`.
- public_api: `changes the public API of <file>: adds A, removes R, changes C`.
- module: `creates module <name>` · `removes module <name>`.
- migration: `adds migration <file>` · `changes migration <file>` · `removes migration <file>`.
- config: `adds configuration <file>` · `changes configuration <file>` · `removes configuration <file>` · `changes build settings of <manifest>`.

## `diff-eval run` (author of the extractor)
```
cargo run -q -p arbitre-diff --bin diff-eval -- run [--extractor structural|baseline] [--split dev|test|all] --out predictions.toml
cargo run -q -p arbitre-diff --bin diff-eval -- score --predictions predictions.toml --split dev
```
`run` defaults to `--split dev`. `--split test` or `all` first prints `held-out test split: run once, at the end of the story`. One line per case (`tokio-7123: 3 decisions`), then the predictions file that `score` already reads. A commit that cannot be materialised is exit 3, as in the other commands.

## Edge cases
A binary or non-UTF-8 file in `changed`: no fact from it, a decision only by path (config, migration). A deleted file gives removal decisions from the base side. A path in `changed` found in neither snapshot is ignored. A manifest that does not parse gives a `config` decision, never silence.
