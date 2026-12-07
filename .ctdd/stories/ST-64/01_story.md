# ST-64: Decision summary of a pull request

Epic 3, story 4 (`.ctdd/cadre/04_plan.md`, "Plan v4.3: by epics").

**Cycle: full** (amended 2026-12-07). The first version was light, as a read over the output of ST-24. Quentin's offline-first amendment (A-1 below) makes the summary a stored record, written to the store and installable as a git hook, so the story touches the store contract and writes outside the repository's code: in doubt, full (`docs/decisions/light-cycle.md`). This sheet is phase 1; phases 2 to 8 follow.

Depends on: ST-23 (rule families, `rule`/`found`), ST-24 (`diff.check --base`: `verdict`, `base`, `violations[]`, `weakened[]`, `changed_files`). Consumed by: ST-53 "Pull requests for me" (epic 4), merge gate `decision_input` in `crates/web/src/serve/gate.rs`, and the panel sections "What it decides" / "Rules that must hold" (wireframe ST-45, frames 05a to 05c).

## Need

The pilot reads, in one place and without the code, what a pull request does to the repository's rules: the verdict, every declared rule with its state, and the zones the PR touches. The merge of "Pull requests for me" is refused when a rule is violated. **Offline first**: the summary exists before any push and with no remote at all.

## How it is produced (A-1, Quentin 2026-12-07)

- The summary is computed **locally on the working copy**, against the merge base of the branch with its target (default `main`), and **stored in OpenArbitre keyed by the head commit sha**.
- **Trigger chosen: one command plus one opt-in hook calling it.**
  - `arbitre diff summarize [--base <rev>]` (catalogue action `diff.summarize`, a write): checks HEAD against the merge base and stores the summary under HEAD's sha. Recomputing for the same sha overwrites nothing new: same inputs give the same summary.
  - The agents' workflow runs it before every `git push`. It is one line in the session's push step, and the C-TDD cycle already runs local checks before pushing.
  - `arbitre diff hook install` (opt-in, per clone) writes a `pre-push` hook that runs `arbitre diff summarize` for each pushed head. The hook **never blocks the push**: a failure prints a warning and exits 0. The merge gate blocks; the push does not.
  - **Head moves are covered by the push.** A PR's head only changes through a push (or a forced push), and every push runs the hook or the workflow line. Local commits that are never pushed need no summary. No file watcher, no daemon.
- **A PR nobody summarized locally** (another contributor's PR): `arbitre diff summarize --pr <owner/repo#n>` resolves the clone found through the declared projects (Q-1, Q-2), fetches `refs/pull/<n>/head` if missing, computes the summary and stores it. This is the only network path, and it lives in the CLI wiring only. `diff.summary` never fetches and never writes (pure read, Q-4): it answers from the store, else computes offline when the head is already in the clone, else `head_unavailable`.

## Contract with epic 4 (agreed 2026-12-07, amended the same day; mirrored in ST-53 `02_specs.md`, A-10)

Same shape as agreed. Only where the answer comes from changes: the stored summary for that head.

- **Read action** `diff.summary`, a pure read (no store write, no fetch, no side effect; the interface reads it through the GET route, "no write by GET", ST-35 INV-166), reachable from CLI, MCP and that route.
- **Input**: `{pr: "<owner/repo#n>", head: "<40 lowercase hex>"}`. Locator grammar of ST-33/ST-53 (segments `[A-Za-z0-9._-]`, never `.`/`..`, `n` without a leading zero).
- **Answer**: the stored summary whose `head` equals `input.head`. If none is stored and the head's objects are in the registered clone, the summary is computed offline and returned **without being stored**; else `head_unavailable`.
- **Output** (success): `{verdict: "pass"|"fail", head: "<sha checked>", base: "<merge-base sha>", rules: [{name, state: "ok"|"violated"|"weakened", violations: <n>}], zones: [...]}`.
  - `verdict = "fail"` iff at least one rule has `state = "violated"`; `weakened` alone passes (ST-24 A-2).
  - `rules` lists **every** declared rule of base ∪ head, `ok` ones included, sorted by name.
  - `state` is a closed set of three values. New keys may be added later (`decisions` once ST-26 lands, with `risk` and `files` per decision); consumers ignore unknown keys.
  - `output.head` equals `input.head`; a consumer treats a mismatch as unreadable.
- **Errors** (a consumer reads all of them as "unreadable"): `pr_input_invalid` (locator or head outside the grammar), `pr_not_local` (no stored summary for that head and no local clone of that repository), `head_unavailable` (no stored summary, and the head is not computed nor present locally), `check_failed_unreadable` (the check could not read the code or the invariants).
- An absent action means "not available yet" (ST-53's rule).

## Acceptance criteria

1. A head that violates a rule declared on base or head: `verdict = fail`, that rule `violated` with its count, every other declared rule present as `ok` or `weakened`.
2. A head that only removes or loosens a rule it does not violate: `verdict = pass`, that rule `weakened`.
3. A clean head: `verdict = pass`, every rule `ok`.
4. `zones` = the zones (`Full`, `Std`, `Gen`, per the repository's `zones.toml` convention, `Full` by omission) of `changed_files`, deduplicated, ordered `Full`, `Std`, `Gen`. A repository without `zones.toml` files gives `[]`.
5. **Offline**: in a clone with no remote, `arbitre diff summarize` stores a summary for HEAD, and `diff.summary` with that head answers it without any network.
6. After a new commit and a push (hook installed), the stored summary for the new head exists, and the old head's summary is still readable under its own sha.
7. The hook never makes `git push` fail, including when `arbitre` is missing or the check errors.
8. Pure read: no stored summary, head present in the clone → computed and answered, store and clone object database unchanged; head absent → `head_unavailable`, nothing fetched. `summarize --pr`: head fetchable → fetched, computed, stored; not fetchable → `head_unavailable`.
9. Each error of the contract, with its exact code, on its own case.
10. The interface's greyed PR panel (`crates/web/ui/src/greyed.ts`, `prs`/`prsSummary`) names this story and the decision-diff stories beside ST-53.

## Tasks (rough; phase 4 sizes them)

- `summary` as a pure function over the ST-24 report and the declared rules → `rules[]`, `verdict`, `zones`.
- Storage keyed by head sha, in the diff module's namespace.
- `diff.summarize` (write, with `--pr`) and `diff.summary` (pure read, offline compute from the clone) in the CLI wiring.
- `arbitre diff hook install`: opt-in `pre-push` hook that never blocks.
- Agents' push step: one line calling `arbitre diff summarize`.
- `greyed.ts` text; `docs/diff-check.md` section "Decision summary".

## Questions

- Q-1 (accepted by Quentin, 2026-12-07): the clone of a declared project (ST-49) whose `origin` remote is `github.com/<owner>/<repo>` is used for `diff.summary` and `summarize --pr`; else `pr_not_local`.
- Q-2 (accepted by Quentin, 2026-12-07): `summarize --pr` fetches `git fetch origin refs/pull/<n>/head` in the CLI wiring only, with no credentials beyond the clone's. `diff.summary` never fetches (Q-4).
- A-1 (decided by Quentin, 2026-12-07): offline first, stored by head, local triggers. Trigger chosen by epic 3 (reversible): the command, plus the opt-in `pre-push` hook, plus the agents' push step; head moves are covered by the push. Details in `arbitrations.md`.
