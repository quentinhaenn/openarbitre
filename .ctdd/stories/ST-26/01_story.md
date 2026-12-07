# Requirements: ST-26, structural decisions of a PR, with their coverage

Epic 3, story 6 (`.ctdd/cadre/04_plan.md`, "Plan v4.3: by epics"). Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-26; `.ctdd/cadre/02_specs.md` SPEC-US-16 (RG-16.1, 16.2, 16.5, 16.6; INV-70, 71, 74, 75), CONFLIT-12, 14, 15, AMB-18, RENVOI-9; `.ctdd/cadre/03_archi.md` (`decisions_structurelles`, `couverture`, D-3, D-5); `.ctdd/stories/ST-25/` (the eval harness, merged: units `(category, file)`, `dev`/`test` split), `ST-22/` to `ST-24/` (the verifier, its report, `--base`, `weakened`), `ST-64/` (decision summary: gains a `decisions` key from this story), `ST-45/wireframe` frames 05a to 05c ("What it decides: each decision with its risk and files, instead of the code").

Names follow the `CONTRIBUTING.md` glossary. New terms: **decision** (one structural intent of a PR: category, one-sentence summary, files and lines, coverage, risk), **subject key** (what identifies a decision across iterations, never its line numbers), **coverage** (`respects`, `violates`, `uncovered`: RG-16.2), **risk** (`high`, `medium`, `low`, `unrated`, from the zone factor of the touched files), **baseline** (the extractor made of path triggers only: the number the real one must beat).

## Context

ST-25 built the measure; ST-26 builds the thing measured: **what decisions does this pull request make**, read from the code and not from the diff text, deterministic, offline, no key. Four of the five categories (dependency, public API, module, config) are read from facts parsed on both sides of the change, so a reformatting, a comment or a private rename produces nothing; migrations are read from paths. Each decision then gets its **coverage** (does a declared rule cover its files, is one violated) and its **risk** (how critical the zone it touches is): the two things the pilot's panel shows beside it.

Size **L**, zone Supporting / Std for the extractor, Core / Full for coverage (the sheet). Code tasks do not wait for Quentin's labelling (G-3); only the final measurement does.

## User Stories

### US-1: the decisions of a change, read from the code
**As** a pilot reviewing an agent's PR, **I want** the decisions the PR makes, each in one sentence with the files and lines that carry it, **so that** I read 5 decisions instead of 40 files (US-16, AC-16.1).
- [ ] AC-1.1: `extract` of two snapshots and the changed paths returns decisions of the five categories `dependency`, `public_api`, `migration`, `module`, `config`; each has `id`, `category`, `summary`, `origin` (`structural`), `files` (at least one), `locations` (`file`, `line`), `coverage`, `risk`.
- [ ] AC-1.2: no AI, no network, no clock: same input, same bytes (INV-70).
- [ ] AC-1.3: ids are stable across iterations: two pushes that differ only by a shift of lines keep every id (ST-28 relies on it, ST-27 stores it).

### US-2: a cosmetic change decides nothing, and says so
- [ ] AC-2.1: formatting, comments, whitespace, a private rename, a change inside a function body produce no decision; the result carries the note `no structural decision in N changed files` (RG-16.6, INV-75).
- [ ] AC-2.2: renaming a **public** item is a decision (CONFLIT-15).
- [ ] AC-2.3: the tool's own file (`.arbitre/decisions/**`) produces no decision (RG-16.5, INV-74); the invariants file always produces one, with risk `high` (CONFLIT-12; the distinct `weakened` alert stays ST-24's).

### US-3: each decision says whether a rule covers it
- [ ] AC-3.1: `violates` when the verifier reports a violation in one of its files; `respects` when a declared rule covers one of its files and none is violated; `uncovered` otherwise (AMB-18, RG-16.2). Computed from the deterministic check only (INV-71).

### US-4: each decision carries its risk and files
- [ ] AC-4.1: `risk` is the strictest zone (`Full` high, `Std` medium, `Gen` low) of its files, zones read from base and head together so a PR cannot lower its own zone; `unrated` when the repository declares no zone. `files` are repository paths, sorted (wireframe 05a).

### US-5: the extractor is measured, and beats a baseline
- [ ] AC-5.1 (completion, once G-3 is done): on the `dev` split the extractor reaches the targets (A-3: default 80 % recall and 70 % precision per measured category) **and** beats the baseline on precision with no loss of recall in every measured category; then the `test` split is run **once** and its numbers recorded as they are.
- [ ] AC-5.2: `diff-eval run` produces predictions from the set (extractor `structural` or `baseline`) and `score` reads them.

### US-6: the decisions reach the summary
- [ ] AC-6.1: `diff.summarize` stores and `diff.summary` returns a `decisions` key (add-only, ST-64 contract); over the size limit (A-4) the summary has no `decisions` and carries `decisions_error = "change_too_large"`, verdict and rules intact.

## Global business rules
- Origin is always `structural` here; ST-31 adds `ai` without changing the shape.
- A decision never decides the verdict: the verdict is ST-24's (INV-72 stays true).
- `extract` takes snapshots from its caller and reads nothing else: no git, no disk (the shell of ST-24 and ST-64 owns that).

## Out of scope (named follow-ups)
1. Dependencies of other ecosystems (`package.json`, `go.mod`, `pyproject`) and the public API of other languages: one reader each.
2. Line-level coverage (a violation on the decision's own lines, not anywhere in its files): needs diff hunks.
3. Public API by reachability from the crate root (this version: declared `pub` in a library crate).
4. Accept or reject, delta, publication: ST-27, ST-28, ST-29. ST-27 needs a pilot route in the interface; this story only keeps ids stable for it.
5. Decisions proposed by AI (ST-31).

## Hypotheses
- H-1: facts diffs beat path triggers on precision without losing recall; the baseline exists to show it.
- H-2: file-level matching and file-level coverage are enough for v1 (as ST-25 A-3).
- H-3: the labelling guide (`docs/eval-labelling.md`) is the reference for what a decision is.

## Arbitrations
See `arbitrations.md` (A-1 to A-6). Defaults taken, pending Quentin.
