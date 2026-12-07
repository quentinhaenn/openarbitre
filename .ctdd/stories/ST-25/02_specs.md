# Specifications: ST-25, extractor eval harness

## Traceability
- Story `01_story.md`, UX `01b_ux.md`; cadre `02_specs.md` RG-16.1, RG-16.2, RG-16.6, CONFLIT-14, CONFLIT-15, AMB-18, MANQUE-1, MANQUE-4; `.ctdd/stories/ST-22/02_specs.md` (refusal format `path:line:column: text`, determinism), ST-23 (violation fields `rule`, `found`), ST-24 (not used: labels come from head-only verification, F-19).
- Code read: `crates/diff/src/{lib,check,facts,invariants,repo,report}.rs`, `crates/diff/tests/{repo,dogfood}.rs`, `.arbitre/invariants.toml`, `.ctdd/stories/ST-22/trials/`.
- Ids: `RG-ST25-n` rules, `INV-ST25-n` invariants, `D-n` decisions within the specs' latitude. `[DA F-n]` marks a change made after the devil's advocate review (`05_da_review.md`).

## Rules

### RG-ST25-1: the case file
`eval/extractor/cases/<id>.toml`, TOML, `format = 1`. Keys:

| Key | Type | Rule |
|---|---|---|
| `format` | int | must be 1 |
| `id` | string | `[a-z0-9-]+`, equals the file stem |
| `repo` | string | non-empty URL or path accepted by `git clone` |
| `pr` | int, optional | positive |
| `title` | string, optional | one line |
| `base`, `head` | string | 40 lowercase hex, `base != head` |
| `split` | string | `dev` or `test` |
| `changed` | array of strings | non-empty, sorted, no duplicate, no `..` segment, no leading `/` |
| `labelled` | bool | default false |
| `cosmetic` | bool | default false |
| `[[violation]]` | tables, optional | `invariant` (string), `file` (string), `line` (int ≥ 1); generated, never read by the scorer |
| `[[decision]]` | tables | `category`, `files` (non-empty, each in `changed`, no duplicate), `summary` optional |

`category` ∈ `dependency`, `public_api`, `migration`, `module`, `config`, `other` (D-1: the five categories of RG-16.1 are an arbitrated list; `other` exists only in gold).
Refused, **whole file**, with position, every problem listed: unknown key (at the key), wrong type, bad value, decision file not in `changed`, `labelled = true` with no decision and `cosmetic = false`, `cosmetic = true` with a decision, `id` not the stem. Positions: the value for value problems, the table header for a missing key (as ST-22). A non-`.toml` file or a subdirectory under `cases/` is refused by name.
A case with `labelled = false` may hold partial decisions (work in progress); it is parsed, validated, and not scored.

### RG-ST25-2: units and matching [DA F-2]
For a labelled case, **gold units** = the distinct `(category, file)` pairs of its decisions with category ≠ `other`; **other units** = the pairs with `other` (counted, never scored). **Predicted units** = the distinct `(category, file)` pairs of the predicted decisions. A **hit** is a pair in both. A decision's summary, count and grouping play no part (D-2). A file may appear under two categories: two units.

### RG-ST25-3: predictions file
TOML, `format = 1`, `[[case]]` tables with `id` and `[[case.decision]]` (`category` among the five, no `other`; `files` non-empty). A case with no decision is a valid "predicted nothing". Same refusal style. Cross-check against the set: an `id` not in the set, or a **scored** case (labelled, in the chosen split) with no `[[case]]`, refuses the file naming all ids. Entries for unlabelled or out-of-split cases are accepted and ignored. A predicted file not in the case's `changed` is **not** an error: it is a false positive (it is the extractor's fault).

### RG-ST25-4: the scores
For the scored cases (labelled and in the chosen split), per category of the five: `gold` = number of gold units, `predicted` = predicted units, `hit`. Then:
- `recall` = hit / gold, `precision` = hit / predicted, each `n/a` when the denominator is 0;
- percentages are **integer-exact**: `tenths = (2000·hit + den) / (2·den)` (half up) printed as `tenths/10.tenths%10` with `%` (D-3; no float anywhere, which also keeps the repository's own rules, ST-23, quiet);
- `cosmetic cases` = scored cases with `cosmetic = true`; `false alarms` = those with at least one predicted unit; those units also count in the categories' `predicted`;
- `other units` = the sum of other units, `unlabelled skipped` = cases of the split with `labelled = false`;
- `unmeasured` = categories with `gold = 0`, in category order.

### RG-ST25-5: gates
`--min-recall P` and `--min-precision P`, `P` an integer 0 to 100. A category **fails** the recall gate iff `gold > 0 ∧ hit·100 < P·gold`; the precision gate iff `predicted > 0 ∧ hit·100 < P·predicted`. A category with `gold = 0` or `predicted = 0` does not fail that gate (printed `n/a`, listed unmeasured when gold is 0). Boundary: equal passes. Any failure ⇒ exit 1, one line per failure (`public_api precision 58.5% < 70%`). A bad `P` is a usage error (exit 2).

### RG-ST25-6: splits [DA F-1]
`split` is written once by `add`: `test` iff the last hex digit of `head` is `0` to `3` (25 %), else `dev`; Quentin may edit it before labelling. `score --split dev|test|all`, default `all`. ST-26 develops on `dev` and runs `test` once, for its completion run; the plan of ST-26 inherits this rule (D-4).

### RG-ST25-7: `status`
Loads every case, validates, and prints: total, per-split counts, labelled and to-label counts, gold units per category so far (labelled cases only, `other` shown), number of cases carrying at least one `[[violation]]`, and the **next three** unlabelled cases in file order with `path` and link (`repo` + `/pull/<pr>` when `repo` starts with `https://github.com/` and `pr` is set, else the `head` hash). Exit 2 listing every refused file (nothing else printed but the refusals); an empty set is exit 2 with a message.

### RG-ST25-8: `add`
`add --repo <url> --commit <sha> [--pr N] [--title T] [--set DIR]`: resolves `base` = first parent of `commit` through the cache (RG-ST25-10), `head` = the full hash; `changed` = `git diff --name-only --no-renames -z base head`, sorted, deduplicated; `id` = `<repo name>-<pr>` or `<repo name>-<first 7 hex of head>`; writes the skeleton with `labelled = false`. Refuses: existing id, a root commit (no parent), an empty `changed`, a `commit` that is not a full or abbreviated hash (never an option, never a ref name: `--end-of-options`).

### RG-ST25-9: `prelabel`
For each case with `labelled = false`: materialises `head` (RG-ST25-10), loads `eval/extractor/invariants/<owner>-<name>.toml` for the repository (absent file ⇒ the case gets no violation, said once per repository), runs the verifier on the materialised worktree exactly as `arbitre diff check` would (`prepare`, `run` over `repo::snapshot`), and replaces the case's `[[violation]]` tables by one per violation **whose file is in `changed`** (D-5: AMB-18 asks whether a violation falls on a decision's locations, which are changed files; the rest is the repository's pre-existing state and would repeat in every case): `invariant`, `file`, `line`, sorted by (file, line, invariant). Idempotent: running twice yields the same bytes. A case with `labelled = true` is skipped and named. An invariants file the verifier refuses is a tool error (exit 3) naming the file; the cases are left untouched. The whole rewrite of one case file keeps every other byte (comments, label lines) as they were [DA F-5].

### RG-ST25-10: materialising (dev binary only)
`target/eval-cache/<owner>-<name>/` holds a blobless clone (`git clone --no-checkout --filter=blob:none <repo>`), created on first use; a missing commit is fetched (`git fetch origin <sha>`); a worktree per (case, side) at `target/eval-cache/wt/<id>-<base|head>` (`git worktree add --detach`), reused when present at the right commit. A commit that cannot be found is `commit_unreachable` (exit 3); any other git failure is `git_failed` with git's own message. The library never runs `git clone`, `git fetch` or any network command (INV-ST25-5).

## Invariants
- INV-ST25-1: scoring is a pure function of (cases, predictions, split, gates): byte-identical output on repeat, independent of file order on disk.
- INV-ST25-2: an unlabelled case never changes any number; a labelled case's `[[violation]]` tables never change any number.
- INV-ST25-3: recall and precision are exact: for every integer pair `(hit, den)` with `0 ≤ hit ≤ den`, `den > 0`, the printed tenths are the nearest to `1000·hit/den`, ties up, and `100.0%` iff `hit = den`, `0.0%` iff `hit = 0`.
- INV-ST25-4: `prelabel` and `status` never change a label (anything at or below the label marker, `labelled`, `cosmetic`, `[[decision]]`).
- INV-ST25-5: nothing under `crates/diff/src/` (outside `src/bin/`) starts a process that touches the network; the library reads the local filesystem and runs local git reads at most (`repo::list`).
- INV-ST25-6: a refused set scores nothing: `score` on a set with any refused case exits 2 and prints no table.

## Case matrix (literal; the synthetic set of `crates/diff/tests/fixtures/eval/`)

Cases (`split`, labels): **c1** dev: dependency `Cargo.toml`; public_api `src/lib.rs`. **c2** dev: dependency `Cargo.toml` (twice, two decisions); config `ci.yml`. **c3** dev: cosmetic. **c4** test: module `src/new.rs`, `src/lib.rs`; migration `db/001.sql`. **c5** dev: `labelled = false`, one partial decision. **c6** dev: public_api `src/a.rs`, `src/b.rs`; other `notes.md`.
Predictions **P1**: c1: dependency `Cargo.toml`, public_api `src/lib.rs`, config `Cargo.toml`. c2: dependency `Cargo.toml`, dependency `Cargo.toml` (two decisions). c3: dependency `Cargo.toml`. c4: module `src/new.rs`, migration `db/001.sql`. c5: dependency `Cargo.toml`. c6: public_api `src/a.rs`, public_api `src/c.rs`. **P0**: every case present, no decision.

| # | Case | Input | Expected |
|---|---|---|---|
| 1 | All splits | P1, `all` | 5 scored, 1 unlabelled skipped. dependency 2/3/2 → recall `100.0%`, precision `66.7%`; public_api gold 3, predicted 3, hit 2 → `66.7%` / `66.7%`; migration 1/1/1 → `100.0%` / `100.0%`; module 2/1/1 → `50.0%` / `100.0%`; config 1/1/0 → `0.0%` / `0.0%`; cosmetic cases 1, false alarms 1; other units 1; unmeasured none |
| 2 | Dev split | P1, `dev` | 4 scored (c4 out). migration and module: gold 0, predicted 0 → `n/a` / `n/a`, unmeasured `migration, module`; dependency, public_api, config as row 1 |
| 3 | Test split | P1, `test` | 1 scored (c4): module 2/1/1, migration 1/1/1, the other three categories `n/a`; cosmetic cases 0 |
| 4 | Predict nothing | P0, `all` | every recall `0.0%` where gold > 0, every precision `n/a`; false alarms 0 |
| 5 | Duplicate unit | c2 predicted twice | dependency predicted counts c2 once (row 1 total 3 includes it once) |
| 6 | File under two categories | c1 `Cargo.toml` as dependency and config | two units; config predicted 1, hit 0 |
| 7 | Cosmetic false alarm | c3 predicts dependency | false alarms 1; dependency predicted includes it, hit 0 for it |
| 8 | Gate on recall, boundary | row 1, `--min-recall 50` | fails only config (`0.0% < 50%`); module `50.0%` passes (equal); exit 1 |
| 9 | Gate on recall | row 1, `--min-recall 70` | fails public_api, module, config; exit 1 |
| 10 | Gate on precision | row 1, `--min-precision 70` | fails dependency, public_api, config; exit 1 |
| 11 | Gate with unmeasured | row 2, `--min-recall 100` | migration, module not failures; exit 1 for config, public_api only |
| 12 | No gate | row 1 | exit 0 regardless of numbers |
| 13 | Unknown id in predictions | `[[case]] id = "zz"` | refused naming `zz`, exit 2 |
| 14 | Scored case missing | P1 without c6 | refused naming `c6`; with `--split test` the same file is accepted (c6 out of split) |
| 15 | Prediction with `other` | category `other` | refused with line |
| 16 | Predicted file not in `changed` | c1 predicts `ghost.rs` | accepted; one false positive |
| 17 | Labelled with nothing | `labelled = true`, no decision, `cosmetic = false` | refused: `labelled = true but nothing is labelled: add a decision or set cosmetic = true` |
| 18 | Cosmetic with a decision | both | refused at the decision |
| 19 | Decision file not in `changed` | `src/x.rs` | refused at the value, line exact |
| 20 | Unknown key `categroy` | typo | refused at the key |
| 21 | Bad hash, `base == head`, `id` ≠ stem | one each | three refusals, all listed in one run |
| 22 | Several broken files | 3 files | all three listed, none scored (INV-ST25-6) |
| 23 | Ratio arithmetic | (hit, den) = (1,3), (2,3), (1,2), (5,7), (0,4), (4,4), (1,16) | `33.3%`, `66.7%`, `50.0%`, `71.4%`, `0.0%`, `100.0%`, `6.3%` (1/16 = 6.25, half up) |
| 24 | `status` | the synthetic set | 6 cases (5 dev, 1 test); 5 labelled, 1 to label; gold units dependency 2, public_api 3, migration 1, module 2, config 1, other 1; violations on 1 case (c1 carries one `[[violation]]`); next: c5 only (one left) |
| 25 | `status` link | `repo` GitHub + `pr` | `https://github.com/<o>/<r>/pull/<n>`; no `pr` ⇒ head hash |
| 26 | `add` | temp repo, two commits | skeleton with base = first parent, `changed` sorted, split by last digit, `labelled = false` |
| 27 | `add` refusals | root commit; existing id; `--commit -x` | each refused; `-x` never reaches git |
| 28 | `prelabel` | temp repo whose head violates `never_imports` at `src/a.rs:3` (changed) and `src/old.rs:1` (not changed) | one `[[violation]]`, `src/old.rs` left out; literal `invariant`, `file = "src/a.rs"`, `line = 3`; second run byte-identical (INV-ST25-4 and idempotence) |
| 29 | `prelabel` preserves labels | file with comments and a hand-written decision, `labelled = false` | every non-violation byte unchanged |
| 30 | `prelabel` skips labelled | `labelled = true` | untouched, named |
| 31 | `prelabel` refused invariants | bad file | exit 3, no case touched |
| 32 | Unreachable commit | hash absent | exit 3, `commit_unreachable` |
| 33 | Empty set | no case file | `status` and `score` exit 2 with a message |
