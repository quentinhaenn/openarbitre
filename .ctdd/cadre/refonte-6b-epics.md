# Refonte, chantier 6b: source snapshots (PRs, calendar), PR triage, unified counters

Follows chantier 6 (`refonte-6-epics.md`, ST-165 to ST-177). Ids ST-178 to ST-185. Rules: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`, `docs/decisions/light-cycle.md`. Same method as chantier 6: light cycle (one sheet `01_story.md` + `04_plan.md`, red tests by the owner, one fresh coder, `git diff --name-only` guard), one Sonnet devil's advocate on this file, no new dependency.

## Why (what the code does today)
- `prs.list` (`wiring/prs.rs::list_prs`) calls `PullForge::list` = `GhPulls` (`wiring/pulls.rs`, one GraphQL query, three searches `first: 50`) **on every read**. In the UI, `usePrLists` (`store.tsx`) is a `useRead` re-run on every `gen` bump, i.e. on every store write seen by the watcher (`serve/watch.rs`), so one GitHub round trip per environment per write, and `Review.tsx` adds its own `read('prs.list')`. A failed or slow read replaces the last good answer (`setR(x)` keeps a non-ok result), so `prsWaiting` drops to 0 and the sidebar badge disappears, then reappears.
- `plan.day.timeline` (`crates/plan/src/dayplan.rs::timeline`) calls `Agenda::events`, whose `GoogleAgenda` (`wiring/calendar.rs`, `(self.read)(from, to)`) reads Google live per environment account on every read: the ~23 s Agenda load.
- The rule exists for sources already (README "Sources and reconciliation", `docs/decisions/ST-34-sources.md` D-5): a read never calls the forge, only `source refresh` does, with a budget and `sources.max_age` (120 s). Readings live in `arbitre/source` records (`env.store.records`), settings in `arbitre/settings/pilot` (`Settings::from_pilot`), the single-flight guard in `serve/refresh.rs` (`Flight`). This chantier applies that rule to PRs and the calendar.
- Four counts disagree (Review badge 12 vs Cockpit "0 open"; project page 19 waiting vs list 0; Inbox 26 vs 27; badge flicker): each screen derives its own number from a different read (`prsWaiting` in `prs.ts`, `prKpis` in `cockpit.ts`, `Bucket.waiting` from the engine's project reading in `projects.ts`, `waitingCount` in `inbox.ts`).

## Pilot decisions (2026-12-12)
- **D1 Refresh model: stored snapshot + explicit refresh + version.** Reads (UI, CLI, agents) read a snapshot from the store carrying `fetched_at` and a monotonically increasing `version`; they never call GitHub or Google. `prs.refresh {environment?}` and `calendar.refresh` fetch and rewrite the snapshot, skipped when younger than a max age (setting). Triggered by the page on open, by a refresh button, and after a merge done by arbitre (the merge updates the snapshot). A cheap "version changed?" read lets the page poll without touching GitHub. No timer, no resident thread now.
- **D2 PR default sort.** Groups in order: (1) review requested from me and not draft, (2) mine not draft, red CI first, (3) mine draft, (4) the rest. Inside a group, secondary triage by impact then difficulty. Impact = most critical zone touched (rank `Full` > `Std` > `unknown` > `Gen`), then the number of decisions of the decision diff when computed; an uncovered path or a repo without a registered clone is `unknown` (the strict "uncovered = Full" of `zones.rs` stays for C-TDD gates only, not for the sort). Difficulty = size (lines, files) and the number of crates (or repos) touched. Each row shows the score ("impact high · L"). A menu switches the sort: updated, age, repo, size, impact.
- **D3 Unified counters.** One module computes every count from the same snapshots and reads. The Review badge shows both numbers: "waiting for my review" in the action colour (amber, R-UI-3) and "open non-draft" in grey, both after the environment filter.
- **D4** The calendar gets the same snapshot + refresh treatment.
- **D1 strict (pilot answer):** no loop tick; refresh happens on open, on the refresh button, after a merge and after a calendar write. No auto-clone. Defaults accepted: `snapshot.max_age` 120 s, version poll 15 s while the tab is visible, calendar window yesterday to +14 days, difficulty buckets fixed in ST-181's sheet.

## Design
**Storage (no new dependency).** Records through `ModuleStore`, as `prs/account/<environment>` and `arbitre/source` do: `prs/snapshot/<environment>` = `{body: JSON text of the listing + per-PR files, fetched_at (ms), version (u64), status}`; `calendar/snapshot/<environment>` likewise with the events of a window (yesterday to +14 days). `version` is derived from the body hash (no read-modify-write, so two processes cannot race; compare-and-set instead if `ModuleStore` has it); the UI compares `(version, fetched_at)`. An unchanged refresh writes nothing when `fetched_at` is younger than `max_age / 2`, so it does not bump the UI `gen` (R-SNAP-7). The record also stores the `account` login: a mismatch with the environment's bound login reads as never fetched, and `prs.account.connect`/set and calendar connect/disconnect drop that environment's snapshot (R-SNAP-8). `status` text goes through `clean()` (`pulls.rs:130`) and is capped; the calendar snapshot keeps only the `Event` fields of `agenda.rs:40-54`; no token ever reaches a body (R-SNAP-9). The max age is a pilot setting beside `sources.max_age` (`snapshot.max_age`, default 120 s, same `Settings::from_pilot` pattern). A failed fetch keeps the old body, stores `status: failed:<words>` and `fetched_at` of the attempt in a separate field, so a reader shows "last good 5 min ago, refresh failed" instead of nothing (the cause of the vanishing badge).
**Actions** (all add-only on the module catalogue; a story that finds it needs a frozen-contract amendment stops and goes full cycle): `prs.list` keeps its shape but reads the snapshot and adds `fetched_at`, `version`, `status`; `prs.refresh {environment?, force?}` (the only fetcher). Single-flight is one flight per (action, environment): `serve/refresh.rs` `Flight` is a single result slot and `SOURCE` is global, so the helper keys flights by (action, environment). The CLI process has no flight; its safety across processes comes from the idempotent hash-versioned write; `prs.version` and `calendar.version` (cheap: versions + fetched_at only); `calendar.refresh`; `plan.day.timeline` reads the calendar snapshot. `prs.merge` writes the merged PR through into the snapshot (state `merged`, version up) before returning.
**Sandbox:** `prs.refresh` and `calendar.refresh` join the cut list of `call.rs` (`sandbox_no_write`, beside `prs.merge`); a sandbox only reads its copied or empty snapshot.
**Not snapshotted:** `prs.get` for one PR (a Decision-Diff open), `plan.blocks.preview` / apply and every calendar write (apply forces a refresh of the touched window, R-SNAP-6): explicit pilot gestures that need the live state (ST-15b "changed since the preview" check).
**Per-PR paths.** The GraphQL fragment gains `changedFiles` and `files(first: 100) { nodes { path } }` (`additions`, `deletions` are already there). A separate list-only fragment carries it (`get_argv` keeps the light fragment); the fragment also gains `baseRefOid` (zone lookup key). On a timeout the list retries once with `files(first: 20)`. One round trip, no per-PR call; cost is about 100 nodes x 150 PRs worst case, inside GitHub's node budget (the coder measures response bytes and duration of one real call and records them in the PR body). Above 100 files the PR is flagged `paths_truncated` and its impact is computed from the first 100 (a lower bound).
**Impact is computed by the engine** (the paths live in the snapshot; the zone rules live in Rust: `crates/diff/src/zones.rs` `zone_of`/`covered_zone`, loaded by `checkout::zone_files(root, sha)` (cached per (repo, `baseRefOid`); a list read may run local git `ls-tree` but never clones or fetches) from `.ctdd/stories/*/zones.toml` and `scripts/full-paths.toml` on the base). Pure scoring in `crates/prs/src/triage.rs` (no dependency on `arbitre-diff`, modules do not depend on each other); `wiring/prs.rs` maps each path to a zone through the registered clone of the repo (`diff.rs` `clone_of`/`register`) and passes zone words in. A repo with no registered clone: `unknown`. Decision count: read from the stored `diff.summary` of that head when one exists (`diff.rs` `stored`), never computed on a list read. UI only sorts and displays.
**Evolution (not built).** Real time later swaps two parts only. Producer: `prs.refresh` polls GitHub's notifications API with `If-Modified-Since` (304 = nothing changed) and Google calendar sync tokens instead of the full fetch. Notifier: the `serve` long-poll (`terminal_route.rs`, `Term::park`) pushes the version instead of the page polling `*.version`. Snapshot format, readers, counters, sorting and UI do not change. Webhooks are impossible without exposing the machine.

## Rules
| Rule | Requirement |
|---|---|
| R-SNAP-1 | A read of `prs.list`, `prs.version`, `plan.day.timeline`, `calendar.version` never calls GitHub or Google (test with a forge/agenda double that panics on call). |
| R-SNAP-2 | Only `prs.refresh` and `calendar.refresh` fetch; each skips an environment younger than `snapshot.max_age` unless `force`; two concurrent calls make one fetch. |
| R-SNAP-3 | A failed fetch keeps the last good body, never empties it; the failure is readable (`status`, attempt time). |
| R-SNAP-4 | `version` is monotonic per snapshot and rises only when the body changes. |
| R-SNAP-5 | A merge made by arbitre updates the snapshot before it answers. |
| R-SNAP-6 | `plan.blocks.apply` and calendar connect/disconnect force a refresh of the touched window before answering (read-your-writes). |
| R-SNAP-7 | An unchanged refresh does not bump the UI `gen`. |
| R-SNAP-8 | A snapshot of another account reads as never fetched; account changes drop it. |
| R-SNAP-9 | No snapshot body or status contains `ghp_`, `Bearer` or a token. |
| R-SNAP-10 | Single-flight per (action, environment); sandbox cannot refresh. |
| R-TRI-1 | Group order and the within-group order of D2 are total and deterministic (ties: `updated_at` desc, then locator). |
| R-TRI-2 | Zone rank `Full` > `Std` > `unknown` > `Gen`; a PR takes the strictest zone among its paths. |
| R-TRI-3 | Difficulty buckets S/M/L/XL from lines + files + crates, boundaries pinned by tests. |
| R-CNT-1 | Every count shown in the UI comes from `counters.ts`; guard test: no import of `prsWaiting`, `prKpis` or `waitingCount` outside `counters.ts`. |
| R-CNT-2 | R-UI-1 to R-UI-8 of chantier 6 still hold; amber only for "waiting for my review", never for the grey total. |

## Counters (R-CNT-1; the source of truth table)
| Counter | Source | Filter | Shown in |
|---|---|---|---|
| `reviewWaiting` | `prs.list` snapshot, both environments | open, not draft, `review_requested`, after the environment (and project) filter | Review badge (amber), Cockpit KPI "waiting for your review" |
| `reviewOpen` (labelled "open non-draft, mine included") | same | open, not draft (my own PRs count), same filter | Review badge (grey), Cockpit KPI "open" |
| `reviewDrafts` | same | draft, same filter | Cockpit KPI subtitle |
| `projectWaiting(p)` | engine project reading (`Bucket.waiting`) | requests of project `p`; one definition for list and page | Projects list, project page, sidebar project badge |
| `inboxNew` | `arbitre.inbox` rows | status `new`, scope filter (`waitingCount`) | Inbox header, sidebar Inbox badge |
| `sessionsRunning` | `agents.session.list` | live sessions, scope filter | Cockpit, Agents header |
Known disagreements to explain in ST-184's sheet and kill with a test each: Review badge 12 vs Cockpit "0 open" (badge counts the `usePrLists` result, the KPI `prKpis` filters by project repos through `prsOfProject` and a separate read, and either read can be a failed answer); project page 19 vs list 0 (`Bucket.waiting`, `projects.ts:9`, counts agent reports and requests, not PRs: ST-185's first test names which side is wrong before any code change); Inbox 26 vs 27 (fixed in #446, verify with a test: header and badge both call `inboxNew`); badge vanishing (a failed read replaced the last good list; fixed by R-SNAP-3 and by `counters.ts` keeping the snapshot).

## Stories
| Id | Track | Story | Size | Zone |
|---|---|---|---|---|
| ST-178 | R | Snapshot helper: record, version, max age, per-(action, env) flight, sandbox cut, account binding | M | `Gen` (`crates/cli/**`) |
| ST-179 | R | PR snapshot: `prs.refresh`/`prs.version`/`prs.list` from store, files query, merge write-through | M | `Gen` + `Std` (`crates/prs/**`) |
| ST-180 | R | Calendar snapshot: every live calendar read moves to it, `calendar.refresh`/`version`, read-your-writes | M | `Gen`; `crates/plan/**` `Std`, no `Full` file |
| ST-181 | R | PR triage engine: groups, zone, impact, difficulty on rows | M | `Std` (`crates/prs/src/triage.rs`) + `Gen` |
| ST-182 | U | Snapshot reads in the UI (store hooks, open refresh, button, version poll) | M | `Gen` (UI) |
| ST-183 | U | Review: triage sort, sort menu, score on rows | M | `Gen` (UI) |
| ST-184 | U | Agenda from the snapshot: refresh button, stale label | S | `Gen` (UI) |
| ST-185 | U | Unified counters and two-number badge | M | `Gen` (UI) |
Order and lanes. R lane: ST-178 -> ST-179 -> ST-181, ST-178 -> ST-180 (ST-179 and ST-180 can run in parallel after ST-178). U lane: ST-182 (after ST-179 fixture) -> ST-183 (after ST-181) -> ST-185; ST-184 after ST-180 and ST-182. ST-182 merges before ST-183 and ST-185 (all touch `Review.tsx`/`App.tsx`). A U story codes against its R story's fixture and is wired once that story is on `main`. Light cycle only if the sheet confirms no frozen-contract, authorization, presence or executor file is touched; otherwise full.

### ST-178 Snapshot helper (Rust)
- **Files:** `crates/cli/src/wiring/snapshot.rs` (new, generic), `crates/cli/src/call.rs` (sandbox cut), the settings reader beside `Settings::from_pilot`, `crates/cli/src/serve/refresh.rs` (flights keyed by (action, env), `SOURCE` kept).
- **Rules:** R-SNAP-2, 3, 4, 7, 8, 10.
- **Red tests:** (1) refresh skips under `max_age`, runs after it, `force` overrides. (2) same body: version unchanged and no write when younger than `max_age/2` (store write counter, R-SNAP-7); changed body: version changes. (3) failed fetch keeps the old body and stores `failed:<cleaned, capped>`. (4) two environments refreshed in parallel with a sleeping double make two fetches that overlap (like `refresh.rs:235-250`); two calls on the same environment make one. Wrong case: global guard, the two environments serialize. (5) `call.rs`: `prs.refresh` and `calendar.refresh` in a sandbox answer `sandbox_no_write`, one test each. (6) a record whose `account` differs from the bound login reads as never fetched; dropping on connect/disconnect. (7) two writers on one store (two connections) never produce a version going backwards.
- **Brief:** copy `Facts`/`records` from `sources.rs`; the CLI has no flight, its safety is the hash-derived version and the idempotent write.

### ST-179 PR snapshot (Rust)
- **Files:** `wiring/prs.rs` (`list_prs` reads, `refresh`, `version`, merge write-through), `wiring/pulls.rs` (list-only fragment with `files(first: 100)`, `changedFiles`, `baseRefOid`; retry with `first: 20` on timeout), `crates/prs/src/model.rs` and `sim.rs` (`files`, `changed_files`, `paths_truncated`, `base_oid`).
- **Rules:** R-SNAP-1, 5, 9.
- **Red tests:** (1) `list`, `version` and `get`: the forge double panics on `list` during `prs.list`/`prs.version`; `prs.get` still calls the forge (stays live). Empty store: `prs: []`, `fetched_at: 0`, `status: never`. (2) refresh then list shows the PRs; forge failure after a good refresh keeps them. (3) `prs.merge` success: list shows `merged`, no `list` call. (4) `parse_listing` of a fixture with 130 files gives 100 paths and `paths_truncated`; a timeout double makes the second call use `first: 20`. (5) a forge answer containing `ghp_x` and `Bearer y` in an error leaves neither string in any snapshot body or status (R-SNAP-9).
- **Brief:** keep `pr_value` the single row encoder; add `arbitre prs refresh` to the CLI. PR body records bytes and duration of one real call.

### ST-180 Calendar snapshot (Rust)
- **Why not a wrapper:** `calendar::agenda()` is built before the DB is open (`modules.rs:73-76`), `calendar::store()` is the keychain, and `Agenda::events` has no store handle.
- **Files:** `crates/plan/src/agenda.rs` (new port method `events_cached(&self, ...)` with a default that is the live read, so other implementers compile; or the snapshot passed at the call sites), call sites `dayplan.rs` (`timeline` :513 and the capacity, week, arbitrate and cockpit reads at :186/198/254/262/475/656/712), `day.rs:239`, `wiring/calendar.rs` (`refresh` and the store-aware reader), `modules.rs` (register `calendar.refresh`, `calendar.version`).
- **Rules:** R-SNAP-1 to 4, 6, 9.
- **Red tests:** (1) with a live agenda that panics on `events`, `plan.day.timeline`, `plan.day`, `plan.week`, the arbitrate read and the cockpit read all answer from the snapshot (one test per call site). (2) ONE merged record holds both environments, so an event read through both still belongs to neither (`calendar.rs:70-80`). (3) `agenda: "none"` unchanged when unbound, `"empty"` when bound and never refreshed. (4) `calendar.refresh` skip, failure keeps old events, body holds only `Event` fields. (5) `plan.blocks.apply` and calendar connect/disconnect refresh the touched window before answering (R-SNAP-6): a double records the live read happening before the answer. (6) `plan.blocks.preview` still reads live `own_blocks`.
- **Brief:** window yesterday to +14 days, filtered at read; reuse `error()`/`event()` in `calendar.rs`.

### ST-181 PR triage engine (Rust)
- **Files:** `crates/prs/src/triage.rs` (pure), `wiring/prs.rs` (row fields `group`, `zone`, `impact`, `decisions`, `difficulty`, `crates_touched`; path -> zone via `arbitre_diff::zones::zone_of` on the registered clone, cached per (repo, `baseRefOid`)), `wiring/diff.rs` (helper: decision count of a stored summary for a head).
- **Rules:** R-TRI-1 to 3.
- **Red tests:** (1) the four groups and precedence (a draft with review requested is group 4; red CI first in group 2). (2) rank `Full` > `Std` > `unknown` > `Gen`, strictest path wins. (3) difficulty boundaries pinned as literals in the sheet; crates from `crates/<name>/`. (4) ties by `updated_at` then locator. (5) zones fixture: a clone whose `zones.toml` marks `crates/core/src/hlc.rs` `Full` and `crates/cli/src/x.rs` `Gen` gives `full` and `gen` rows, so impact discriminates; an uncovered path and a repo with no clone give `unknown`. (6) a list read runs local git `ls-tree` at most and never clones or fetches (git double records calls); a stored summary with 7 decisions gives `decisions: 7`.
- **Brief:** no dependency from `arbitre-prs` to `arbitre-diff`; zone words are passed in.

### ST-182 Snapshot reads in the UI
- **Files:** `src/store.tsx` (`usePrLists` reads `prs.list` only; `useSnapshot` polls `prs.version` every 15 s while visible, re-reads when `(version, fetched_at)` moves), `src/snapshot.ts` (labels, `shouldRefresh`), `src/screens/Review.tsx` (drop its own `read('prs.list')` and its 60 s timer, :20-37; refresh button), `src/review.ts` (drop `cache`/`remember`/`recall`, :20-22).
- **Red tests:** labels and `shouldRefresh` at boundaries; last good list kept on a non-ok answer; no `prs.refresh` except on open when `shouldRefresh`; poll without a version change makes no re-read; grep: no `read('prs.list'` or `setInterval` outside the hook.

### ST-183 Review triage sort
- **Files:** `src/review.ts` (`sortRows`: `triage|updated|age|repo|size|impact`), `src/screens/Review.tsx` (menu, group headings, "impact high · L"), tests.
- **Red tests:** default follows engine `group`, impact, difficulty, ties on an 8-row fixture; each menu mode on literals; `unknown` reads "impact unknown · M"; empty groups show no heading. The UI never recomputes zone or difficulty.

### ST-184 Agenda from the snapshot
- **Files:** `src/screens/Agenda.tsx`, `src/timeline.ts` (`toTimeline` must accept `agenda: "empty"`: checked against the current mapper, which today knows `none|read` and error ids), `src/snapshot.ts`.
- **Red tests:** `toTimeline` on `"empty"` shows the refresh line, not an error; stale label at 0/90/3600 s; no open-time refresh when fresh; the drawer stays live.

### ST-185 Unified counters
- **Files:** `src/counters.ts` and test (new), `src/App.tsx`, `src/screens/Cockpit.tsx`, `src/cockpit.ts`, `src/projects.ts`, `src/inbox.ts`, `src/prs.ts` (`prsWaiting` removed).
- **Red tests:** first, a test that names which side of "19 vs 0" is wrong (`Bucket.waiting` counts reports and requests, `projects.ts:9`) before any change; literal numbers for each counter under scope all/employer/personal/one project on a two-environment fixture; Review badge and Cockpit KPI from one object; inbox header and badge equal on the 26/27 fixtures; a failed read keeps previous counts; guard: no import of `prsWaiting`, `prKpis`, `waitingCount` outside `counters.ts`.
- **Brief:** zero waiting shows only the grey number; amber token only for waiting (R-CNT-2).

## Out of scope / later
- Real-time producer (GitHub notifications with `If-Modified-Since`/304, Google sync tokens) and notifier (serve long-poll pushing the version): written above, not built.
- Webhooks: impossible locally without exposing the machine.
- A timer or resident refresh thread; paging past 50 per search (the `truncated` flag stays); per-PR decision-diff computation from the list; zones for repos with no registered clone.

## Done when
`cargo fmt --check`, clippy and `cargo test -p <crate> --all-features` for each touched crate, `cd crates/web/ui && npm test && npm run build`; R-SNAP and R-TRI tests fail on their wrong cases; opening Review and Agenda makes no GitHub or Google call (checked once by hand with the network off: both screens render from the snapshot); counters agree on every screen; the pilot validates the Review sort and the badge once.
