# Implementation plan: ST-53, Pull requests for me (list and merge) (v3)

v3 folds Quentin's answers of 2026-12-07 (`arbitrations.md`): merge commit only (A-2, the squash spike R-3 is dropped), one account per environment (A-5: new action `prs.account.set`, port `Accounts`, `environment` on list and merge, per-environment single flight), window only (A-6), A-1, A-3, A-4 as recommended.

v2 folds DA iteration 1 (`05_da_review.md`): F-1 (window ceiling named), F-2 (`-f` never `-F`), F-3 (explicit squash message), F-4 (fork never holds), F-5 (cycle warning, not a rule), F-6 (lost answer verified), F-7 (single flight), F-8 to F-13 as notes or tasks.

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST53-*, INV-ST53-*, PROP-ST53-*), `03_archi.md` (decisions 1 to 11), `arbitrations.md` (defaults taken), frame `.ctdd/cadre/04_plan.md` v4.3 epic 4 row 8 (Full, L, about 4 h of session).
- **Hard constraint: nothing under `crates/agents/` changes** (another writer). If a task needs it, stop and ask (A-8 of `arbitrations.md` lists the only candidate and why it is not needed).
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `crates/prs/src/rules.rs` and `crates/sources/src/pulls.rs`. Every test asserts literal values and a boundary; each is tried against one broken variant and the PR says so ("wrong case tried").
- Task status: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task.
- **Two PRs**, each green by itself: **PR 1** server (T-1 to T-5, nothing visible until PR 2), **PR 2** interface (T-6 to T-8, with `dist`). PR 2 starts after PR 1 merges (it reads the real catalogue); T-6 may be built on fixtures meanwhile. The merge of `.ctdd/stories/ST-53/` itself is this docs PR.

## Technical context
- **Codebase**: new `arbitre-prs`; `arbitre-sources` (`pulls.rs`); `crates/cli` wiring (`prs.rs`, `modules.rs`, `serve/routes.rs`); `crates/web/ui`.
- **Stack**: Rust 2024 (`arbitre-prs` has no dependency; `serde_json` stays in the adapter), `gh` as a subprocess with fixed argv, `SimPullForge`; React and vitest (no new package).
- **Patterns**: pure rules plus thin wiring; port + simulator + adapter; `pilot_only` through the ST-36 gate; `refresh::joined`; view-model in `.ts`.

## Pre-plan analysis

### Over-engineering detected
- A cache of PRs in the store with ST-34-style readings: not built; the list is read on demand, one call, single flight (`ponytail:` ceiling: one reader; a store-side cache if the list is read from several places).
- A server-side join of PR to session and work item: not built (module namespace rule, `crates/agents/` frozen for us); the interface joins.
- A setting for the query or the merge method: not built (A-2: merge commit only). The account is a record of the module, not a settings key (A-5).
- A per-merge Touch ID proof: not built (A-6); the gate would need a branch.
- Update-branch, review actions, notifications, administrator bypass: not built.
- A trait per call of the adapter: one trait, three methods.

### Under-engineering detected
- `Forge` cannot carry checks or merge: a new port is needed (decision 1), not a widening.
- `Gh::run` and `exit_error` are private: T-2 shares them (`pub(crate)`) instead of copying.
- The merge race (read then merge) is closed only by GitHub's `sha`: T-2's test must prove the adapter sends it.
- `-F` would read local files: T-2 has the `@file` test (INV-ST53-5).
- The conformance run executes `prs.list` for real on a dev machine where `gh` is signed in: see R-2.

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | GraphQL `search` with `assignee:@me` and `review-requested:@me` aliases behaves differently from the REST search (`@me` resolution, drafts, fork heads) | Medium | wrong list | T-2 starts with a **local `gh api graphql` run on the real account** (spike, output saved as the parse fixture, secrets and private titles scrubbed); parse tests use that shape |
| R-2 | Conformance check 6 (network cut) calls `prs.list` on a machine with `gh` signed in: `gh` honours the observer's proxy variables and is "seen" while `requires_network` is empty (no `Network::Forge` exists: `Network` is `Calendar`, `Relay`, `Ai`) | Medium | red CI or a frozen enum change | T-3 first step: run `cargo test -p arbitre --all-features --test conformance` locally with `gh` present. If it fails, ask A-7 (additive `Network::Forge`); never edit the test to hide it |
| R-3 | (dropped with A-2) squash message fallback | - | - | the adapter still always sends `commit_title` and `commit_message` |
| R-4 | `mergeable` is `UNKNOWN` on first read | High | refusal on a good PR | RG-ST53-3.3 row 5 + "Check again" in the panel; no sleep in the server |
| R-5 | A slow `gh` starves the 4 workers | Medium | page stalls | single flight (T-3), 10 s / 8 s timeouts |
| R-6 | The token of one environment is used for the other | Low | two accounts mix | the token is a parameter of every port call; sim tests assert which token acted (INV-ST53-9) |
| R-9 | `gh auth token --user` output format or a keychain prompt blocks | Medium | list hangs | the child has the same timeout as any `gh` call; stdin closed; failure is `pr_account_unavailable` |
| R-7 | The `prs` module is off by default | High | screen looks broken | greyed state names `arbitre module enable prs` (T-6); no foundation change |
| R-8 | `crates/web/dist` conflicts between concurrent interface PRs | Medium | rebase noise | rebuild `dist` after rebasing, never merge it by hand |

## Tasks

### T-1: Crate `arbitre-prs`: model, port, rules, simulator (PR 1)
- **Zone DDD**: Full for `rules.rs`; Std for `port.rs`, `model.rs`, `sim.rs`
- **Réf specs**: RG-ST53-1.2 to 1.4, 3.2, 3.3; INV-ST53-1 to 4, 8
- **Dépendances**: none
- **Description**: `Cargo.toml` (no dependency), `Verdict`, `Checked`, `decide(pr, head, verdict, override_reason)` with row 10 and the override (RG-ST53-3.3, 3.8, 3.9), `reason_ok`, `message_with_override`, `Pr`, `Checks`, `Listing`, `PullForge`, `MergeError`, `decide`, `blocker`, `rollup`, `merge_input_ok`, `holder`-free (the interface owns it), `SimPullForge` (mutable rows, per-call failure injection, records merge calls with their arguments). `lib.rs` exports; `crates/cli/Cargo.toml` is not touched yet.
- **Livrable**: `crates/prs/src/{lib,port,model,rules,sim}.rs`, `crates/prs/tests/rules.rs`
- **Critère de complétion**: a table test with one literal row per line of the RG-ST53-3.3 table (matrix rows 4 to 15, 47 to 50, 52 to 59; the literal `Fail(["a","b"])` refusal names both rules; wrong cases tried: row 10 dropped, override accepted with a blank reason, override passing a non-decision row, trailer missing); `blocker` equals `decide`'s refusal for every row (INV-ST53-2); rollup precedence; input bounds (title 256, message 20000, newline, NUL); wrong cases tried: row order swapped, `unknown` treated as ok, `none` treated as success.
- **Effort**: M

### T-2: Adapter `GhPulls` over `gh api` (PR 1)
- **Zone DDD**: Std
- **Réf specs**: RG-ST53-1.1, 1.3, 3.4, 3.5, 3.7; INV-ST53-5, 8; PROP-ST53-2
- **Dépendances**: T-1
- **Description**: steps in order: (a) spike R-1 by hand (documented in the PR body, fixtures kept under `crates/sources/tests/fixtures/`); (b) `pub(crate)` on `Gh::run`/`exit_error`/`segment_ok`/`number_ok` in `forge.rs`; (c) `pulls.rs`: constant GraphQL query for the list (aliases `assignee`, `review`; `first: 50`, viewer login, `pageInfo`/total count for `truncated`), `get` by GraphQL `repository(...).pullRequest(number)`, `merge` = `gh api -X PUT repos/o/r/pulls/n/merge -f merge_method=merge -f sha=<head> -f commit_title=... -f commit_message=...`; HTTP status mapping from `gh`'s stderr (`HTTP 409`, `405`, `422`, `403`, `404`) to `MergeError`; timeout or unparsable answer to `MergeError::Unknown`; `argv` exposed for tests like `forge::argv`; locator validation reuses the ST-34 rules.
- **Livrable**: `crates/sources/src/{pulls.rs, forge.rs, lib.rs}`, `crates/sources/Cargo.toml` (+ `arbitre-prs`), `crates/sources/tests/pulls.rs`
- **Critère de complétion**: argv table (list, get, merge) with literal vectors; `@/etc/hosts` message appears only after `-f`, never `-F`, and `-F` appears nowhere (INV-ST53-5); `sha`, `commit_title`, `commit_message` always present, empty message present as empty (INV-ST53-8); fixture parse of the real list (two roles, draft, fork, no checks, 51 hits truncated); status mapping rows 16 to 18, 5; fake `gh` executable (`Gh::with_bin` pattern) for timeout (row 19 inputs) and exit-code cases; wrong cases tried: `-F` instead of `-f`, `sha` dropped, 409 read as refused.
- **Effort**: L

### T-3: Module `prs`, accounts, wiring and single flight (PR 1)
- **Zone DDD**: Generic (Gen)
- **Réf specs**: RG-ST53-1.1, 1.7, 3.1, 3.4 to 3.6; INV-ST53-6, 7; PROP-ST53-1, 3, 4, 5
- **Dépendances**: T-1, T-2
- **Description**: first, run conformance locally (R-2) and record the result. `wiring/prs.rs`: descriptors (`prs.list {environment}` and `prs.account.list` read; `prs.merge {environment, locator, head, title, message}` and `prs.account.set {environment, login}` `pilot_only`, no `id`), `execute` (list; merge = `get` → `decide` → `merge` → on `Unknown` re-read (RG-ST53-3.5) → record write in `prs/merge/<id>`, `recorded` on write failure), `Prs::new(impl PullForge)`; `modules.rs` (2 lines, `GhPulls::new(LIST_MS)` / merge timeout via a second constructor argument); `cli/Cargo.toml`; `serve/routes.rs`: `prs.list` through `refresh::joined`-style single flight per environment (a second static pair, not a reuse of the source one, so a source refresh never returns a PR list).
- **Livrable**: `crates/cli/src/wiring/prs.rs`, `crates/cli/src/{modules.rs, serve/routes.rs, serve/gate.rs}`, `crates/cli/Cargo.toml`, `crates/cli/tests/prs.rs`
- **Description (added 2026-12-07; override added the same day)**: the optional `override_reason` input and `decision_check = overridden`; the `decision` field of `prs.merge` (optional object `{state, violated}`), mapped to `Option<Verdict>` in the wiring; the gate step (RG-ST53-3.8): `decision_input(summary_result) -> Option<Value>` is a pure function (pass, fail with the `violated` names, weakened-only = pass, error or unknown shape = unreadable), and `go` strips a client `decision`, calls `diff.summary` through `run.call` when the catalogue has it, and inserts the result; `prs.merge` answers `decision_check`.
- **Critère de complétion**: store-level tests with `SimPullForge` for matrix rows 1, 4, 5, 14, 19 to 22, 24, 47 to 50, 53 to 57 (the record carries `override_reason` and `override_check`; the message sent to the simulator ends with the two trailer lines); unit tests of `decision_input` with literal shapes (row 51: a client `decision` is dropped even when the catalogue has no `diff.summary`; row 52); refusals leave the store unchanged (INV-ST53-7); two calls leave one record (PROP-ST53-3); author `Author::Assistant` and `CliUser` get `pilot_only`; the existing conformance tests pass with the module present; a `serve` test through `POST /api/pilot/prs.merge` with the window closed answers `presence_required` and the sim saw no call (row 2); with an open window it merges (row 1); `prs.list` from three threads makes one sim call (row 30); wrong cases tried: window check bypassed in the test double, record written on refusal, `Unknown` read as success.
- **Effort**: L

### T-4: Contract and decision docs (PR 1)
- **Zone DDD**: docs
- **Réf specs**: all
- **Dépendances**: T-3
- **Description**: `CONTRIBUTING.md` amendment line ("ST-53 adds ..." ids, actions, record `prs/merge`, crate `arbitre-prs`, port `PullForge`), glossary rows, the `Network` outcome of R-2; `docs/decisions/ST-53-pull-requests.md` (the why of decisions 1, 4, 5, 7; the ceiling of DA F-1; the account note); `.ctdd/stories/ST-53/state.json` tasks and phases; the `crates/agents/` untouched statement.
- **Livrable**: `CONTRIBUTING.md`, `docs/decisions/ST-53-pull-requests.md`
- **Critère de complétion**: ids in the doc equal the ids in code (grep check by hand); no `crates/agents/` path in the diff (`git diff --stat`).
- **Effort**: S

### T-5: PR 1 review gate (PR 1)
- **Zone DDD**: process
- **Dépendances**: T-1 to T-4
- **Description**: `scripts/ci.sh` green; `reviewer` and `ponytail-review`; `07_review.md`; draft PR then ready.
- **Livrable**: `07_review.md`, PR 1
- **Critère de complétion**: CI green, review file present, "wrong cases tried" listed in the PR body.
- **Effort**: S

### T-6: Interface view-model and store wiring (PR 2)
- **Zone DDD**: Gen
- **Réf specs**: RG-ST53-1.4 to 1.6, 2.1, 2.2, 4.1; INV-ST53-4
- **Dépendances**: PR 1 merged (T-6 may start on fixtures)
- **Description**: `prs.ts`: `toPrs` (decode `prs.list`, text only), `holder(pr, sessions)` (same branch, `cross_repo` false, latest start wins), `projectOf(pr, holder, requests, placement)` (RG-ST53-6.2), `agentRequest(pr, cards)` (RG-ST53-6.3: active merge request citing `code_review:<locator>`), `footerText(window)` (RG-ST53-6.4), `blockerText`, `needsConfirm` (session active or waiting; first unvalidated phase of the work item from `agents.chantier.show`), `mergeBody` (`{input: {locator, head, title, message}}` with the title prefilled, message empty). `greyed.ts`: `prs` removed from the placeholder use; new greyed ids `prsSummary` (epic 3) and `prsHand` (ST-57); update `greyed.test.ts`. `store.tsx`: list read on open, manual refresh, 60 s while visible, last good list with `read_at` and "old" flag; `merge` through the existing `alone` + `ensureWindow` + `pilot` flow (no proof).
- **Livrable**: `crates/web/ui/src/{prs.ts, prs.test.ts, greyed.ts, greyed.test.ts, store.tsx}` ("Merge anyway": offered when the refusal is `pr_decision_failed` or `pr_decision_unreadable`, reason field required, same window flow)
- **Critère de complétion**: vitest with literal expectations: project of a row (holder, request, none), agent request found / not found, footer by window state, holder for same-repo, fork with same branch name, two sessions, none; `blockerText` for every refusal id of the table; merge disabled when the list is old; confirmation text names session and phase; wrong cases tried: `cross_repo` ignored, old list allowed to merge.
- **Effort**: M

### T-7: The screen and the panel (PR 2)
- **Zone DDD**: Gen
- **Réf specs**: US-1 to US-4; RG-ST53-1.5, 2.2, 4.1
- **Dépendances**: T-6
- **Description**: `screens/Prs.tsx` (frame 05a: header sentence, columns PR with lines, project, session, checks; one list per environment with the account form (`prs.account.set` behind the window) and "Reading as"; sidebar entry no longer `grey`, App route; empty state; "Reading as <viewer>"; "more than 50"; old-list banner), the side panel exactly as 05a to 05c (breadcrumb `owner/repo #n` with lines and role words, "Worked on by the session X, updated T ago", the two summary sections as `NotYet prsSummary`, checks with names, exclusive merge state "Direct merge (by you)" or "Agent merge requested #id" with only "Open the agent's request" and GitHub in the second case, `Merge now`, `Hand to an agent` disabled with `prsHand` naming ST-57, `GitHub` link built from the locator, footer sentence by window state, the line "To let an agent merge instead, open its request and pick Hand the merge to an agent"), the merge form (title, message), the confirmation of RG-ST53-2.2, the `module prs` greyed state; `App.tsx` route replaces the placeholder; `route.ts` unchanged unless the panel is a hash param (`?g=` already exists, reuse for `?pr=` only if needed). Frames compared one by one against 05a, 05b, 05c at the end of the task (a checklist in the PR body).
- **Livrable**: `crates/web/ui/src/{screens/Prs.tsx, App.tsx}`
- **Critère de complétion**: with `serve` on a store seeded by the simulator (feature `sim` serve test hook, or a recorded `gh` shim on `PATH`) the three frames can be reproduced by hand; text from a PR is rendered as text (a title `<img onerror>` shows literally); no fetch outside `api.ts`.
- **Effort**: M

### T-8: Build, docs, PR 2 review gate (PR 2)
- **Zone DDD**: process
- **Dépendances**: T-7
- **Description**: `(cd crates/web/ui && npm ci && npm run build)`, commit `crates/web/dist`; a short "Pull requests" paragraph in the interface README if one exists; `scripts/ci.sh` green (`63-st46-web-build.sh`); `reviewer` and `ponytail-review`; `07_review.md` extended; mark `state.json`; the decision-summary slice listed as the next story in the PR body.
- **Livrable**: `crates/web/dist/**`, `07_review.md`, PR 2
- **Critère de complétion**: CI green, `dist` equals a fresh build, review file present.
- **Effort**: S

## Execution order
```
T-1 → T-2 → T-3 → T-4 → T-5            (PR 1, server)
                     ↘ T-6 (fixtures) → T-7 → T-8   (PR 2, after PR 1 merges)
```

## C-TDD invariants to verify after implementation

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST53-1, 2, 3 | T-1 | table tests, one literal expectation per row |
| INV-ST53-4 | T-6 | vitest on `holder` |
| INV-ST53-5, 8 | T-2 | argv vectors |
| INV-ST53-6 | T-3 | conformance check 7 plus an explicit catalogue test |
| INV-ST53-7 | T-3 | store unchanged after each refusal |
| PROP-ST53-1, 2, 5 | T-3 | `SimPullForge` scenarios |
| PROP-ST53-3 | T-3 | two merges, one record |
| PROP-ST53-4 | T-3 | three threads, one sim call |

## Estimate
Human-scale: T-1 90 min, T-2 180, T-3 150, T-4 40, T-5 30, T-6 90, T-7 120, T-8 40 = 740 min. Divided as agents work (at least 3): about 4 h of session, matching the frame's 4 h; the spikes of T-2 and the conformance run of T-3 are the likely overrun.
