# UX: ST-25 (files and a dev command; no screen)

Two users: **Quentin**, who edits case files in his editor and runs `status`; the **author of ST-26**, who runs `score`. The product's `arbitre` binary does not change.

## The commands (`diff-eval`, dev binary of `arbitre-diff`)

```
cargo run -q -p arbitre-diff --bin diff-eval -- status
cargo run -q -p arbitre-diff --bin diff-eval -- score --predictions out.toml [--split dev|test|all] [--min-recall 80] [--min-precision 70]
cargo run -q -p arbitre-diff --bin diff-eval -- add --repo <url> --commit <sha> [--pr N --title T]      # agent, once
cargo run -q -p arbitre-diff --bin diff-eval -- prelabel                                               # agent, once
```
Default set directory `eval/extractor` (flag `--set`). Exit codes as the ST-03 table where they apply: 0 done, 1 a gate failed, 2 usage or refused files, 3 tool error (git failed, commit unreachable).

## The case file (what Quentin sees and edits)

```toml
format = 1
id = "tokio-7123"
repo = "https://github.com/tokio-rs/tokio"
pr = 7123
title = "sync: add Semaphore::forget_permits"
base = "3f2c…(40 hex)"
head = "9ab1…(40 hex)"
split = "dev"
changed = [
  "tokio/src/sync/semaphore.rs",
  "tokio/tests/sync_semaphore.rs",
]
# Auto, from the verifier with eval/extractor/invariants/tokio-rs-tokio.toml. Do not edit.
[[violation]]
invariant = "stream-does-not-use-util"
file = "tokio-stream/src/wrappers/watch.rs"
line = 7

# ---- Labels: yours below this line (guide: docs/eval-labelling.md) ----
labelled = false
cosmetic = false          # true when the PR makes no decision: formatting, comments, private renames

[[decision]]
category = "public_api"   # dependency | public_api | migration | module | config | other
files = ["tokio/src/sync/semaphore.rs"]
summary = "adds a public method"   # optional, one line, for you
```
Everything above the line is generated; below it is the only part he writes. Finishing a case = fill the decisions (or `cosmetic = true`), set `labelled = true`.

## `status` (what he runs between cases)

```
set eval/extractor: 40 cases (30 dev, 10 test); 12 labelled, 28 to label
gold so far: dependency 9, public_api 14, migration 3, module 7, config 5, other 1 (units)
verifier violations pre-filled on 11 cases
next:
  eval/extractor/cases/tokio-7040.toml   https://github.com/tokio-rs/tokio/pull/7040
  eval/extractor/cases/tokio-7051.toml   https://github.com/tokio-rs/tokio/pull/7051
  eval/extractor/cases/lemmy-5521.toml   https://github.com/LemmyNet/lemmy/pull/5521
```
Refusals (exit 2), same shape as the invariants file, all listed:
- `eval/extractor/cases/tokio-7123.toml:24:9: decision file "tokio/src/x.rs" is not in changed`
- `…:19:1: decision has unknown category "deps" (dependency, public_api, migration, module, config, other)`
- `…:17:1: labelled = true but nothing is labelled: add a decision or set cosmetic = true`

## `score` (what ST-26 reads)

```
extractor eval, split dev: 22 cases scored, 0 unlabelled skipped
category      gold  predicted  hit   recall  precision
dependency      14         13   12    85.7%      92.3%
public_api      30         41   24    80.0%      58.5%
migration        0          0    0      n/a        n/a
module          11         10    8    72.7%      80.0%
config           9         12    7    77.7%      58.3%
cosmetic cases: 6, with a predicted decision: 1
unmeasured (no gold): migration
gold with category other: 2 units, not scored
gate: public_api precision 58.5% < 70%   -> exit 1
```
Message style: one line per fact, nothing decorative. A category with no gold is never shown as 100 %.

## The guide (`docs/eval-labelling.md`, outline)
1. What you are doing and how long (about 2 h, two sittings of 20 cases; stop any time, `status` resumes).
2. The five categories, each with a definition and one real example; `other`.
3. The rules: one decision per intent (not per file), a file may appear in two decisions; behaviour changes inside a function are not structural; `Cargo.lock` alone is not a decision; renaming an exported item is, renaming a private one is not (CONFLIT-15); a PR with 40 files and 5 intents has 5 decisions.
4. Procedure per case: read title and changed list first; open the link only if the intent is unclear; write; do not look at any extractor output.
5. Three worked examples (a dependency bump, a refactor that moves a module, a typo fix).

## Edge cases
Empty set (message, exit 2); a case dir with a stray non-case file (named, refused); predictions that are all empty (valid: recall 0, precision `n/a`); the gate flag on an unmeasured category (not a failure, printed).
