# ST-64: Decision summary of a pull request

Epic 3, story 4 (`.ctdd/cadre/04_plan.md`, "Plan v4.3: by epics"). Light cycle (`docs/decisions/light-cycle.md`) **as long as it stays a read over the output of ST-24**: new files in `Std`/`Gen` zones only. If it needs to change a `Full` file of `crates/diff/src/` (check, compare, report, repo, invariants), it switches to the full cycle.

Depends on: ST-23 (rule families, `rule`/`found`), ST-24 (`diff.check --base`: `verdict`, `base`, `violations[]`, `weakened[]`, `changed_files`). Consumed by: ST-53 "Pull requests for me" (epic 4), merge gate `decision_input` in `crates/web/src/serve/gate.rs`, and the panel sections "What it decides" / "Rules that must hold" (wireframe ST-45, frames 05a to 05c).

## Need

The pilot reads, in one place and without the code, what a pull request does to the repository's rules: the verdict, every declared rule with its state, and the zones the PR touches. The merge of "Pull requests for me" is refused when a rule is violated.

## Contract with epic 4 (agreed 2026-12-07; mirrored in ST-53 `02_specs.md`, A-10)

Catalogue action `diff.summary`, read-only, reachable from CLI, MCP and the interface's read route.

- **Input**: `{pr: "<owner/repo#n>", head: "<40 lowercase hex>"}`. Locator grammar of ST-33/ST-53 (segments `[A-Za-z0-9._-]`, never `.`/`..`, `n` without a leading zero).
- **Output** (success): `{verdict: "pass"|"fail", head: "<sha checked>", base: "<merge-base sha>", rules: [{name, state: "ok"|"violated"|"weakened", violations: <n>}], zones: [...]}`.
  - `verdict = "fail"` iff at least one rule has `state = "violated"`; `weakened` alone passes (ST-24 A-2).
  - `rules` lists **every** declared rule of base ∪ head, `ok` ones included, sorted by name.
  - `state` is a closed set of three values. New keys may be added later (`decisions` once ST-26 lands, with `risk` and `files` per decision); consumers ignore unknown keys.
  - `output.head` equals `input.head`; a consumer treats a mismatch as unreadable.
- **Errors** (a consumer reads all of them as "unreadable"): `pr_input_invalid` (locator or head outside the grammar), `pr_not_local` (no local clone of that repository known to arbitre), `head_unavailable` (the head sha cannot be made present locally), `check_failed_unreadable` (the underlying check could not read the code or the invariants).
- An absent action means "not available yet" (ST-53's rule).

## Acceptance criteria

1. A PR whose head violates a rule declared on base or head: `verdict = fail`, that rule `violated` with its count, every other declared rule present as `ok` or `weakened`.
2. A PR that only removes or loosens a rule it does not violate: `verdict = pass`, that rule `weakened`.
3. A clean PR: `verdict = pass`, every rule `ok`.
4. `zones` = the zones (`Full`, `Std`, `Gen`, per the repository's `zones.toml` convention, `Full` by omission) of `changed_files`, deduplicated, ordered `Full`, `Std`, `Gen`. A repository without `zones.toml` files gives `[]`.
5. `head` in the output equals the input; a head absent locally is fetched (`refs/pull/<n>/head`) by the CLI wiring only, never by `arbitre-diff` (which stays offline); if it still is absent, `head_unavailable`.
6. Each error of the contract, with its exact code, on its own case.
7. The interface's greyed PR panel (`crates/web/ui/src/greyed.ts`, `prs`/`prsSummary`) names this story and the decision-diff stories beside ST-53.

## Tasks (sizes in hours)

- T-1 (0.5): `summary` as a pure function over the ST-24 report and the declared rules → `rules[]`, `verdict` (new file in `crates/diff/src/`, zone `Std`).
- T-2 (0.3): zones of `changed_files` (pure, same file or `Gen` helper).
- T-3 (0.5): CLI wiring `diff.summary`: locator → local clone, head present or fetched, `check_against(base)` at that head (data-only worktree as in the judge), errors. `crates/cli/src/wiring/diff.rs` (`Gen`).
- T-4 (0.2): `greyed.ts` text; docs `docs/diff-check.md` section "Decision summary".
- Review (phase 8): `reviewer` and `ponytail-review`, `07_review.md`.

## Questions (both accepted by Quentin, 2026-12-07)

- Q-1: how a locator finds its local clone. Default: the clone of a declared project (ST-49) whose `origin` remote is `github.com/<owner>/<repo>`; else `pr_not_local`. Alternative: a path argument.
- Q-2: fetching the head is network in the CLI wiring only (`git fetch origin refs/pull/<n>/head`, no credentials beyond the clone's). Default: yes, since the summary is otherwise unusable for PRs the pilot has not checked out.
