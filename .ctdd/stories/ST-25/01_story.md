# Requirements: ST-25, extractor eval harness

Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-25 (MANQUE-1, MANQUE-4, F-19, R-12, G-3); `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 5 (full cycle, about 3 h) and § Voie D (order ST-25, then G-3, then ST-26); `.ctdd/cadre/02_specs.md` RG-16.1, RG-16.2, RG-16.6, CONFLIT-14, CONFLIT-15, AMB-18, RENVOI-9; `.ctdd/cadre/03_archi.md` (`decisions_structurelles`, `couverture`; MANQUE-1 is a dev tool of `arbitre-diff`, outside the shipped product); `.ctdd/stories/ST-22/` (`trials.md`: the three OSS repositories already used), `ST-23/`, `ST-24/` (rules and report shapes; both stories are at phase 5, code not merged).

Names follow the `CONTRIBUTING.md` glossary. New terms: **case** (one pull request frozen as a pair of commits, base and head), **label** (what a human says the case's decisions are), **gold** (the labels), **prediction** (what an extractor says for a case), **category** (one of `dependency`, `public_api`, `migration`, `module`, `config`; `other` is allowed in gold only), **unit** (a `(category, file)` pair, the thing recall and precision count), **cosmetic case** (a case labelled as having no decision), **set** (the directory `eval/extractor/`), **gesture G-3** (Quentin's labelling of the set).

## Context

ST-26 will build the extractor of structural decisions (RG-16.1): "what decisions does this PR make". Without a measure it cannot be called good, and R-12 already warned that annotating 30 to 50 cases by hand is underestimated. ST-25 builds the **measure** and prepares the **labelling** so that Quentin's part (G-3) is as short as possible. It builds no extractor, not even a baseline (named follow-up: it is ST-26's first task, so the two never duplicate path triggers).

Three things come out: a **format** for a case and its labels (one TOML file per case, strict, with line-exact refusals as in `.arbitre/invariants.toml`); a **scorer** (`recall` and `precision` per category, integer arithmetic, from a gold set and a predictions file, held-out split, optional gates); a **prepared set** (about 40 cases chosen by a written rule, skeleton files committed, changed files and verifier violations pre-filled, a labelling guide), so that G-3 is: read the guide, open each case, write its decisions, run `status`.

Zone Supporting / Std (dev tool, not the product), size M. The harness runs and is tested on a small synthetic set before any real label exists (US-4).

## User Stories

### US-1: A labelled case is one strict, readable file
**As** Quentin labelling, **I want** a case file that shows me the pull request (title, link, changed files) and where I write its decisions, **so that** I never write boilerplate and a typo is refused with its line instead of silently scoring zero.
- [ ] AC-1.1: `eval/extractor/cases/<id>.toml` holds the frozen pair (`repo` URL, `base`, `head`, 40 hex each), the PR's `title` and `pr` number when known, the sorted `changed` list, a `split` (`dev` or `test`), then the labels: `labelled`, `cosmetic`, and `[[decision]]` tables (`category`, `files`, optional one-line `summary`).
- [ ] AC-1.2: Any unknown key, unknown category, empty `files`, a decision file that is not in `changed`, `id` different from the file name, a bad hash, `labelled = true` with neither `cosmetic = true` nor a decision, or `cosmetic = true` together with a decision, refuses that file with `path:line:column: text` (same shape as ST-22). All files are checked and all problems listed, not the first only.
- [ ] AC-1.3: `labelled = false` cases are never scored; the scorer says how many it skipped.

### US-2: One command measures an extractor
**As** the author of ST-26, **I want** recall and precision per category from a predictions file, **so that** "objectives reached on the harness" (ST-26's completion criterion) is a number I can run.
- [ ] AC-2.1 (completion): `diff-eval score --predictions <file>` prints, per category, gold units, predicted units, hits, recall and precision, then the cosmetic-case false alarms; recall and precision are integer-exact (one decimal, no float), and `n/a` when the denominator is 0.
- [ ] AC-2.2: Units are `(category, file)` pairs, not decision objects, so an extractor that emits one decision per dependency and a labeller who wrote one per PR score the same (devil's advocate F-2).
- [ ] AC-2.3: `--split dev|test|all` (default `all`); the held-out `test` split is for ST-26's last run only (A-4).
- [ ] AC-2.4: `--min-recall <pct>` and `--min-precision <pct>` make the exit code 1 when any measured category falls below; a category with no gold is reported `n/a`, listed as unmeasured, and never passes silently as 100 %.
- [ ] AC-2.5: A predictions file naming an unknown case, or missing a scored case, is refused naming the ids (a typo never reads as "predicted nothing").

### US-3: Quentin's gesture is short and resumable
**As** Quentin, **I want** the set prepared, a guide, and one command that tells me what is left, **so that** G-3 is two short sittings, not a project.
- [ ] AC-3.1 (completion, "prêt pour G-3"): the set holds about 40 case skeletons, each already carrying title, link, changed files, split and, when the verifier finds any, its violations; `diff-eval status` runs clean on it (no refused file).
- [ ] AC-3.2: `diff-eval status` prints labelled and unlabelled counts per split, gold units per category so far, how many cases carry violations, the three next cases to label (path and link), and exits 2 listing every refused file.
- [ ] AC-3.3: `docs/eval-labelling.md` defines the five categories with one example each, the one-decision-per-intent rule, cosmetic, lockfile-only, private renames, mixed PRs, and says how long it takes.
- [ ] AC-3.4: The case-selection rule is written (`docs/decisions/ST-25-eval-set.md`) and the set follows it: which repositories, how many cases each, strata, exclusions, freeze date.

### US-4: The harness works before the labels exist
**As** the author of ST-26, **I want** the harness and its tests to run on a small synthetic labelled set, **so that** nothing waits for G-3 and the scorer's arithmetic is checked against numbers computed by hand.
- [ ] AC-4.1: `crates/diff/tests/fixtures/eval/` holds a synthetic set (about 6 cases, literal) and two predictions files; tests assert exact expected counts and ratios, including a category with no gold, a cosmetic false alarm, a duplicate unit and a file in two categories.
- [ ] AC-4.2: The synthetic set and the real set use the same loader; no code path is reserved for tests.

### US-5: The set can be extended and pre-labelled by verification
**As** a maintainer, **I want** commands that add a case from a commit and pre-fill the verifier's violations, **so that** the set is built by a written rule, and ST-26's coverage status (RG-16.2, AMB-18) has data.
- [ ] AC-5.1: `diff-eval add --repo <url> --commit <sha> [--pr N --title T]` writes the skeleton: `head` = the commit, `base` = its first parent, `changed` = `git diff --name-only base head`, `split` from the last hex digit of `head`. It refuses an existing id and a commit with no parent.
- [ ] AC-5.2: `diff-eval prelabel` materialises each unlabelled case's head in a cache, runs the verifier with the set's invariants for that repository (`eval/extractor/invariants/<owner>-<name>.toml`), and writes one `[[violation]]` per violation located in a changed file (`invariant`, `file`, `line`). It never rewrites a case with `labelled = true`.
- [ ] AC-5.3: Network access (`git clone`, `git fetch`) lives only in the dev binary, never in the library; the `arbitre-diff` library keeps the "no network" property of `diff.check` (RG-15.1) by construction.

## Global business rules
- The scorer is a pure function of (gold, predictions, filters); no clock, no network, no process; same input gives the same bytes.
- Gold is human: no AI writes or edits a label. An agent writes skeletons only (A-6).
- A case is frozen by commit hashes: if a repository later rewrites history, the case fails loudly (`commit_unreachable`), never rescored on other code.
- The set contains third-party pull request titles and links only, never their code.

## Out of scope (named follow-ups)
1. A baseline extractor and `diff-eval run` that calls ST-26's `extract` over materialised cases (ST-26 first task).
2. Decision-level scoring (granularity, summaries) and line-level matching (A-3).
3. `--json` output.
4. Labeller-consistency check: Quentin relabels 8 cases a week later (about 20 min), agreement reported.
5. A Python set, after the Python reader exists.
6. Agent-written PRs from outside this repository (none found at a size worth labelling).

## Hypotheses
- H-1: the five categories of RG-16.1 are the ones ST-26 will try to emit; `other` in gold flags any decision that fits none (input to ST-26's "à trancher au cycle").
- H-2: file-level matching is enough to compare extractors; ST-26 can ask for finer matching with evidence (A-3).
- H-3: public repositories and their titles can be committed here (A-5).

## Arbitrations
See `arbitrations.md` (A-1 to A-7). Defaults taken, pending Quentin.
