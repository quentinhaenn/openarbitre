# Refonte, chantier 6b: source snapshots (PRs, calendar), PR triage, unified counters

Follows chantier 6 (`refonte-6-epics.md`, ST-165 to ST-177). Ids ST-178 to ST-184. Rules: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`, `docs/decisions/light-cycle.md`. Same method as chantier 6: light cycle (one sheet `01_story.md` + `04_plan.md`, red tests by the owner, one fresh coder, `git diff --name-only` guard), one Sonnet devil's advocate on this file, no new dependency.

## Why (what the code does today)
- `prs.list` (`wiring/prs.rs::list_prs`) calls `PullForge::list` = `GhPulls` (`wiring/pulls.rs`, one GraphQL query, three searches `first: 50`) **on every read**. In the UI, `usePrLists` (`store.tsx`) is a `useRead` re-run on every `gen` bump, i.e. on every store write seen by the watcher (`serve/watch.rs`), so one GitHub round trip per environment per write, and `Review.tsx` adds its own `read('prs.list')`. A failed or slow read replaces the last good answer (`setR(x)` keeps a non-ok result), so `prsWaiting` drops to 0 and the sidebar badge disappears, then reappears.
- `plan.day.timeline` (`crates/plan/src/dayplan.rs::timeline`) calls `Agenda::events`, whose `GoogleAgenda` (`wiring/calendar.rs`, `(self.read)(from, to)`) reads Google live per environment account on every read: the ~23 s Agenda load.
- The rule exists for sources already (README "Sources and reconciliation", `docs/decisions/ST-34-sources.md` D-5): a read never calls the forge, only `source refresh` does, with a budget and `sources.max_age` (120 s). Readings live in `arbitre/source` records (`env.store.records`), settings in `arbitre/settings/pilot` (`Settings::from_pilot`), the single-flight guard in `serve/refresh.rs` (`Flight`). This chantier applies that rule to PRs and the calendar.
- Four counts disagree (Review badge 12 vs Cockpit "0 open"; project page 19 waiting vs list 0; Inbox 26 vs 27; badge flicker): each screen derives its own number from a different read (`prsWaiting` in `prs.ts`, `prKpis` in `cockpit.ts`, `Bucket.waiting` from the engine's project reading in `projects.ts`, `waitingCount` in `inbox.ts`).

## Pilot decisions (2026-12-12)
- **D1 Refresh model: stored snapshot + explicit refresh + version.** Reads (UI, CLI, agents) read a snapshot from the store carrying `fetched_at` and a monotonically increasing `version`; they never call GitHub or Google. `prs.refresh {environment?}` and `calendar.refresh` fetch and rewrite the snapshot, skipped when younger than a max age (setting). Triggered by the page on open, by a refresh button, and after a merge done by arbitre (the merge updates the snapshot). A cheap "version changed?" read lets the page poll without touching GitHub. No timer, no resident thread now.
- **D2 PR default sort.** Groups in order: (1) review requested from me and not draft, (2) mine not draft, red CI first, (3) mine draft, (4) the rest. Inside a group, secondary triage by impact then difficulty. Impact = most critical zone touched (frozen contract / `Full` > `Std` > `Gen`), then the number of decisions of the decision diff when computed; a PR of a repo with no known zones is zone `unknown`, ranked between `Std` and `Gen`. Difficulty = size (lines, files) and the number of crates (or repos) touched. Each row shows the score ("impact high · L"). A menu switches the sort: updated, age, repo, size, impact.
- **D3 Unified counters.** One module computes every count from the same snapshots and reads. The Review badge shows both numbers: "waiting for my review" in the action colour (amber, R-UI-3) and "open non-draft" in grey, both after the environment filter.
- **D4** The calendar gets the same snapshot + refresh treatment.

## Design
**Storage (no new dependency).** Records through `ModuleStore`, as `prs/account/<environment>` and `arbitre/source` do: `prs/snapshot/<environment>` = `{body: JSON text of the listing + per-PR files, fetched_at (ms), version (u64), status}`; `calendar/snapshot/<environment>` likewise with the events of a window (yesterday to +14 days). `version` rises by one on each rewrite that changes `body`; an unchanged refresh only rewrites `fetched_at`. The max age is a pilot setting beside `sources.max_age` (`snapshot.max_age`, default 120 s, same `Settings::from_pilot` pattern). A failed fetch keeps the old body, stores `status: failed:<words>` and `fetched_at` of the attempt in a separate field, so a reader shows "last good 5 min ago, refresh failed" instead of nothing (the cause of the vanishing badge).
**Actions** (all add-only on the module catalogue; a story that finds it needs a frozen-contract amendment stops and goes full cycle): `prs.list` keeps its shape but reads the snapshot and adds `fetched_at`, `version`, `status`; `prs.refresh {environment?, force?}` (the only fetcher, single-flight with the `Flight` pattern of `serve/refresh.rs`); `prs.version` and `calendar.version` (cheap: versions + fetched_at only); `calendar.refresh`; `plan.day.timeline` reads the calendar snapshot. `prs.merge` writes the merged PR through into the snapshot (state `merged`, version up) before returning.
**Not snapshotted:** `prs.get` for one PR (a Decision-Diff open), `plan.blocks.preview` / apply and every calendar write: explicit pilot gestures that need the live state (ST-15b "changed since the preview" check).
**Per-PR paths.** The GraphQL fragment gains `changedFiles` and `files(first: 100) { nodes { path } }` (`additions`, `deletions` are already there). One round trip, no per-PR call; cost is about 100 nodes x 150 PRs worst case, inside GitHub's node budget (the coder measures one real call and records the number in the PR body). Above 100 files the PR is flagged `paths_truncated` and its impact is computed from the first 100 (a lower bound).
**Impact is computed by the engine** (the paths live in the snapshot; the zone rules live in Rust: `crates/diff/src/zones.rs` `zone_of`/`covered_zone`, loaded by `checkout::zone_files(root, sha)` from `.ctdd/stories/*/zones.toml` and `scripts/full-paths.toml` on the base). Pure scoring in `crates/prs/src/triage.rs` (no dependency on `arbitre-diff`, modules do not depend on each other); `wiring/prs.rs` maps each path to a zone through the registered clone of the repo (`diff.rs` `clone_of`/`register`) and passes zone words in. A repo with no registered clone: `unknown`. Decision count: read from the stored `diff.summary` of that head when one exists (`diff.rs` `stored`), never computed on a list read. UI only sorts and displays.
**Evolution (not built).** Real time later swaps two parts only. Producer: `prs.refresh` polls GitHub's notifications API with `If-Modified-Since` (304 = nothing changed) and Google calendar sync tokens instead of the full fetch. Notifier: the `serve` long-poll (`terminal_route.rs`, `Term::park`) pushes the version instead of the page polling `*.version`. Snapshot format, readers, counters, sorting and UI do not change. Webhooks are impossible without exposing the machine.

## Rules
| Rule | Requirement |
|---|---|
| R-SNAP-1 | A read of `prs.list`, `prs.version`, `plan.day.timeline`, `calendar.version` never calls GitHub or Google (test with a forge/agenda double that panics on call). |
| R-SNAP-2 | Only `prs.refresh` and `calendar.refresh` fetch; each skips an environment younger than `snapshot.max_age` unless `force`; two concurrent calls make one fetch. |
| R-SNAP-3 | A failed fetch keeps the last good body, never empties it; the failure is readable (`status`, attempt time). |
| R-SNAP-4 | `version` is monotonic per snapshot and rises only when the body changes. |
| R-SNAP-5 | A merge made by arbitre updates the snapshot before it answers. |
| R-TRI-1 | Group order and the within-group order of D2 are total and deterministic (ties: `updated_at` desc, then locator). |
| R-TRI-2 | Zone rank: frozen/`Full` > `Std` > `unknown` > `Gen`; a PR takes the strictest zone among its paths. |
| R-TRI-3 | Difficulty buckets S/M/L/XL from lines + files + crates, boundaries pinned by tests. |
| R-CNT-1 | Every count shown in the UI comes from `counters.ts`; no screen filters PR, request or inbox lists by itself (grep guard in a test). |
| R-CNT-2 | R-UI-1 to R-UI-8 of chantier 6 still hold; amber only for "waiting for my review", never for the grey total. |

## Counters (R-CNT-1; the source of truth table)
| Counter | Source | Filter | Shown in |
|---|---|---|---|
| `reviewWaiting` | `prs.list` snapshot, both environments | open, not draft, `review_requested`, after the environment (and project) filter | Review badge (amber), Cockpit KPI "waiting for your review" |
| `reviewOpen` | same | open, not draft, same filter | Review badge (grey), Cockpit KPI "open" |
| `reviewDrafts` | same | draft, same filter | Cockpit KPI subtitle |
| `projectWaiting(p)` | engine project reading (`Bucket.waiting`) | requests of project `p`; one definition for list and page | Projects list, project page, sidebar project badge |
| `inboxNew` | `arbitre.inbox` rows | status `new`, scope filter (`waitingCount`) | Inbox header, sidebar Inbox badge |
| `sessionsRunning` | `agents.session.list` | live sessions, scope filter | Cockpit, Agents header |
Known disagreements to explain in ST-184's sheet and kill with a test each: Review badge 12 vs Cockpit "0 open" (badge counts the `usePrLists` result, the KPI `prKpis` filters by project repos through `prsOfProject` and a separate read, and either read can be a failed answer); project page 19 vs list 0 (the page and the list must use the same bucket, T-2 of ST-184 reproduces both from one fixture and finds which differs: scope filter or bucket source); Inbox 26 vs 27 (fixed in #446, verify with a test: header and badge both call `inboxNew`); badge vanishing (a failed read replaced the last good list; fixed by R-SNAP-3 and by `counters.ts` keeping the snapshot).

## Stories
| Id | Track | Story | Size | Zone |
|---|---|---|---|---|
| ST-178 | R | PR snapshot: store, `prs.refresh`, `prs.version`, merge write-through | M | `Gen` (`crates/cli/**`) + `Std` (`crates/prs/**`) |
| ST-179 | R | Calendar snapshot: `calendar.refresh`, `calendar.version`, timeline from the snapshot | M | `Gen` (`crates/cli/**`); `crates/plan/**` is `Std`, no `Full` file touched |
| ST-180 | R | PR triage engine: groups, impact, difficulty on `prs.list` rows | M | `Std` (`crates/prs/src/triage.rs`) + `Gen` wiring |
| ST-181 | U | Snapshot reads in the UI: store hooks, refresh on open, button, version poll, freshness | M | `Gen` (UI) |
| ST-182 | U | Review: default triage sort, sort menu, score on rows | M | `Gen` (UI) |
| ST-183 | U | Agenda: timeline from the snapshot, refresh button, stale label | S | `Gen` (UI) |
| ST-184 | U | Unified counters: `counters.ts`, two-number Review badge, Cockpit, projects, Inbox | M | `Gen` (UI) |
Order: R: ST-178 -> ST-179 (reuses the snapshot helper of ST-178) and ST-178 -> ST-180 (needs the paths in the snapshot). U: ST-181 (after ST-178, codes against its fixture before) -> ST-182 (after ST-180) -> ST-183 (after ST-179) -> ST-184. R and U run in parallel on separate worktrees; a U story is wired for real once its R story is on `main`. All are light cycle if the sheet confirms no frozen-contract, authorization, presence or executor file is touched; otherwise full, and the story says so in its sheet.

### ST-178 PR snapshot (Rust)
- **Files:** `crates/cli/src/wiring/snapshot.rs` (new, generic: read/write the record, single-flight, max age, version; reused by ST-179), `crates/cli/src/wiring/prs.rs` (`list_prs` reads, new `refresh`, `version`, merge write-through), `crates/cli/src/wiring/pulls.rs` (query: `changedFiles`, `files(first: 100)`; `parse_node` fills `files`), `crates/prs/src/model.rs` (`Pr.files`, `changed_files`, `paths_truncated`), `crates/prs/src/sim.rs`, the settings reader beside `Settings::from_pilot`.
- **Rules:** R-SNAP-1 to R-SNAP-5.
- **Red tests (first):** (1) `list` with a forge double whose `list` panics returns the stored snapshot (R-SNAP-1); empty store returns `prs: []`, `fetched_at: 0`, `status: never`. (2) `refresh` on an empty store calls the forge once and `list` then shows the PRs, `version` 1; a second `refresh` at +60 s with `max_age` 120 s makes no call; at +121 s one call. (3) same body twice: version stays, `fetched_at` moves; changed body: version +1. (4) forge fails after a good refresh: `list` still returns the old PRs, `status` starts with `failed:`. (5) two threads call `refresh`: the sim counts one `list` call (the `Flight` pattern; wrong case tried: guard removed, two calls). (6) `prs.merge` success: `list` shows the PR `merged` and the version moved, with the forge's `list` never called. (7) `parse_listing` on a fixture body with `files.nodes` and `changedFiles: 130` gives 100 paths and `paths_truncated`.
- **Brief:** read `sources.rs` (`Facts`, `records`, `Settings`) and `serve/refresh.rs` (`Flight`) and copy their shape; `prs/account/<env>` and `prs/merge/...` show the `ModuleStore` record style. The CLI `arbitre prs list` gets the snapshot for free; add `arbitre prs refresh`. Keep `pr_value` as the one row encoder.

### ST-179 Calendar snapshot (Rust)
- **Files:** `crates/cli/src/wiring/calendar.rs` (a snapshot-backed `Agenda` wrapper whose `events` reads the record; `refresh` runs the live `(self.read)(from, to)` once per account for the window and stores the merged events with their environment; `own_blocks`, `create`, `update`, `delete` stay live), `crates/cli/src/wiring/snapshot.rs` (reuse), `crates/cli/src/modules.rs` (register `calendar.refresh` and `calendar.version`), `crates/plan/src/dayplan.rs` only if the `agenda` field needs the new value `stale`.
- **Rules:** R-SNAP-1 to R-SNAP-4 for the calendar.
- **Red tests:** (1) `plan.day.timeline` with an agenda double whose live read panics returns the snapshot's events of today (kind, minutes) and `agenda: "read"`. (2) No snapshot: `agenda: "none"` unchanged when no calendar is bound, `agenda: "empty"` (new, add-only word) when bound but never refreshed. (3) `calendar.refresh` fetches once, skips under `max_age`, keeps the old events when the account fails. (4) an event read by both environments belongs to neither (existing rule of `events`, now through the snapshot). (5) `plan.blocks.preview` still calls the live `own_blocks` (guard against over-snapshotting).
- **Brief:** window yesterday to +14 days covers day, week and timeline; filter by `from..to` at read. Reuse `error()` and `event()` conversions in `calendar.rs`.

### ST-180 PR triage engine (Rust)
- **Files:** `crates/prs/src/triage.rs` (new, pure; `pub mod` in `lib.rs`), `crates/cli/src/wiring/prs.rs` (adds to each row `group` 1..4, `zone` (`full|std|unknown|gen`), `impact` (`high|medium|low`), `decisions` (int or absent), `difficulty` (`S|M|L|XL`), `crates_touched`; paths -> zone through `arbitre_diff::zones::zone_of` with the repo's registered clone), `crates/cli/src/wiring/diff.rs` (a small pub helper to read the stored summary's decision count for a head).
- **Rules:** R-TRI-1 to R-TRI-3.
- **Red tests:** (1) group assignment on the four cases plus precedence (a draft with review requested goes to group 4, not 1; red-CI first inside group 2). (2) zone rank: paths `{gen, std, full}` give `full`; no zone info gives `unknown`; `unknown` ranks above `gen`, below `std`. (3) literal difficulty boundaries (49/50/199/200 lines, etc., chosen in the sheet) and crates counted from `crates/<name>/` path prefixes, other repos by path root. (4) tie-break by `updated_at` then locator. (5) wiring: a snapshot row with `crates/core/src/hlc.rs` under a clone whose `zones.toml` says `Full` gets `zone: full`; with no registered clone, `unknown`. (6) a stored `diff.summary` with 7 decisions fills `decisions: 7`; a list read launches no clone, fetch or analysis.
- **Brief:** `zones.rs` `zone_of` already applies "strictest wins, uncovered = Full": for a repo with zones keep that; `unknown` is only "no zone table". Do not add a dependency from `arbitre-prs` to `arbitre-diff`.

### ST-181 Snapshot reads in the UI
- **Files:** `crates/web/ui/src/store.tsx` (`usePrLists` reads only `prs.list`; `useSnapshot(name)` = read + version poll via `prs.version` every 15 s while the tab is visible, re-read only when the version moves), `src/snapshot.ts` (new, pure: staleness label "fetched 2 min ago", `shouldRefresh(fetchedAt, maxAge, now)`), `src/screens/Review.tsx` (drop its own `read('prs.list')`, use the hook; refresh button), `src/review.ts` (the module-level `cache`/`remember`/`recall` goes: the snapshot is the last known list).
- **Red tests (Vitest):** `snapshot.ts` labels and `shouldRefresh` at the boundaries; the hook keeps the last good list when a read returns a non-ok answer and exposes `status`; `usePrLists` never issues `prs.refresh` by itself except on first open when `shouldRefresh` is true (call-recorder double); the poll does not re-read when the version is unchanged. Grep guard: no `read('prs.list'` outside `store.tsx`.
- **Brief:** the refresh call is `prs.refresh {}` (pilot gesture only for the button; the open-time call is fire-and-forget and never blocks rendering). `gen` bumps from the watcher still re-read, now cheap.

### ST-182 Review triage sort
- **Files:** `src/review.ts` (`sortRows(rows, mode)`, modes `triage|updated|age|repo|size|impact`), `src/screens/Review.tsx` (sort menu, group headings, score text), `src/review.test.ts`.
- **Red tests:** default `triage` follows the engine's `group` then `impact` then `difficulty` then ties of R-TRI-1 on a fixture of 8 rows; each menu mode on a literal fixture (`age` = oldest `updated_at` first, `size` = additions+deletions desc, `repo` = locator asc, `impact` = zone rank then `decisions`); the row text for `zone: full`, `difficulty: L` reads "impact high · L" and for `unknown` reads "impact unknown · M"; groups with no rows show no heading.
- **Brief:** the UI never recomputes zone or difficulty, only orders by the engine's fields. Colour only through tokens (R-UI-1); amber stays reserved (R-CNT-2).

### ST-183 Agenda from the snapshot
- **Files:** `src/screens/Agenda.tsx` (timeline reads `plan.day.timeline` as today; a "calendar fetched N min ago" line and a refresh button calling `calendar.refresh`; refresh on open when `shouldRefresh`), `src/timeline.ts`, `src/snapshot.ts` (reuse).
- **Red tests:** `toTimeline` accepts `agenda: "empty"` (never refreshed) and shows the connect-or-refresh line, not an error; the stale label at 0/90/3600 s; the open-time refresh is not called when the snapshot is fresh.
- **Brief:** the sync drawer (`plan.blocks.preview`) stays live and untouched.

### ST-184 Unified counters
- **Files:** `src/counters.ts` (new, pure: `counters(reads, scope, repos, envOf)` returns every row of the table above), `src/counters.test.ts`, `src/App.tsx` (sidebar badges: Review shows `reviewWaiting` amber + `reviewOpen` grey, Inbox, project badges), `src/screens/Cockpit.tsx` + `src/cockpit.ts` (`prKpis` replaced), `src/projects.ts` / the project page (one `projectWaiting`), `src/inbox.ts` (`waitingCount` called only by `counters.ts`), `src/prs.ts` (`prsWaiting` removed).
- **Red tests:** one fixture of two environments (employer 12 non-draft PRs with 5 review-requested and 3 drafts; personal 2) gives, under scope all / employer / personal / one project, the literal numbers of each counter; the Review badge and the Cockpit KPI read the same object (the "12 vs 0" case is a single call); `projectWaiting` for list and page equals on a fixture where the old code gave 19 and 0 (reproduce first, record which side differed in the PR body); inbox header and badge equal on 26 and 27 row fixtures; a failed read keeps the previous counts; a grep test rejects `.filter(` over `prs`, `requests` or inbox rows in `App.tsx` and `screens/*.tsx`.
- **Brief:** counters take the already-filtered scope from `scope.ts`; the badge component shows two numbers with tokens (amber token for waiting, grey for open); zero waiting shows only the grey one.

## Out of scope / later
- Real-time producer (GitHub notifications with `If-Modified-Since`/304, Google sync tokens) and notifier (serve long-poll pushing the version): written above, not built.
- Webhooks: impossible locally without exposing the machine.
- A timer or resident refresh thread; paging past 50 per search (the `truncated` flag stays); per-PR decision-diff computation from the list; zones for repos with no registered clone.

## Done when
`cargo fmt --check`, clippy and `cargo test -p <crate> --all-features` for each touched crate, `cd crates/web/ui && npm test && npm run build`; R-SNAP and R-TRI tests fail on their wrong cases; opening Review and Agenda makes no GitHub or Google call (checked once by hand with the network off: both screens render from the snapshot); counters agree on every screen; the pilot validates the Review sort and the badge once.
