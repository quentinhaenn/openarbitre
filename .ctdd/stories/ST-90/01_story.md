# ST-90: frictions from the pilot's first test of the night build

Light cycle (`docs/decisions/light-cycle.md`). Size M, zone Std. No review agent (pilot decision 2026-12-08): CI green = merge.

## Need

The pilot's first run of the night build (2026-12-08, 00:44-01:57) hit frictions, read from `~/Library/Logs/arbitre-serve.log` and the inbox. Root cause of each, from the code:

| # | Symptom | Root cause | Fix |
|---|---------|-----------|-----|
| 1 | a project cannot be removed, so setup cannot be retested | no action | `arbitre.memory.project.remove` (pilot_only) + button on the project page |
| 2, c | terminal keys refused `presence_required`, UI silent | each key posted, a refusal only set a note | after a presence refusal keys are dropped, one sentence + "Reopen the Touch ID window" |
| 3, d | after reload `agents.settings.get` refused `presence_secret`; top chip still says open | the secret lives in JS memory only (ST-85): a reload keeps `presence.open` but loses it; `ensureWindow` and the chip trusted `open` alone | `ensureWindow` and the chip also check the page holds a secret; one hook in `api.pilot` asks to reopen on any presence refusal |
| 4, a | `arbitre.settings.set` -> `setting_invalid` x3 | the UI sends `arbitre.presence_minutes` (the key `gate.rs` and `presence.rs` read) but the foundation name grammar is kebab (`is_segment`) and refused the underscore | the setter also takes a snake name; UI input pinned by a test |
| 5, e | `prs.account.connect` -> `login_gh_missing` | launchd starts the service with `PATH=/usr/bin:/bin:/usr/sbin:/sbin`; `gh` is in `/opt/homebrew/bin` | `serve install` writes `PATH` (install shell's, plus `/opt/homebrew/bin`, `/usr/local/bin`) into the plist; UI sentence says what to do |
| 6 | inbox slow to show | not reproducible (reads answer in ms) | finding below |
| b | terminal cannot be resized | fixed `h-80`, fixed 24 rows | drag handle on the top edge, rows follow the height |
| f | Google client file | message named the path only | message gives path, mode 0600 and the JSON shape; shown on the Environments card where Connect is refused |
| g | `global:employer` shown raw | raw scope id | `scopeLabel`: "Employer (all projects)" |
| h | project page "2 waiting" vs Needs you empty | the project page counted requests + plan reviews of its stories; Needs you listed requests only | Needs you lists plan reviews too (same `PlanRow`), Overview card counts them |
| i | capacity gauge shows the 12 h sum | **not done**, see below | |
| j | "Validate the review" opens a story page with nothing to do | the What's left chip linked every gesture to the plan-review page, which only acts on a plan | linked only when the story's plan review is actionable; plain chip otherwise |

## Decisions

- **Remove project** (1): deletes the project record only. Files on disk are never touched. Notes (scoped by name), epics and setup/trust records stay and reappear if the same name is declared again; requests and sessions of its repos become "unassigned" (membership is derived from repos). Repos are free again. UI: two clicks (button, then "Confirm removal"), then Touch ID. To retest setup: remove, then create the project under another name (setup and trust are keyed by project + repo, so the same name finds the old state). A separate "reset setup" is not added.
- `agents.settings.get` stays `pilot_only` (item 3): reading the critical-target list is a pilot action by design (`pilot_only/base.txt`); relaxing it is a security decision, not a friction fix. What changed is that the page no longer calls it without a secret.
- **Item 6** (inbox slow): not reproduced. First load = `actions`, `arbitre.module.list`, `agents.gesture.list` + one `agents.gesture.show` per request (N+1, already a `ponytail:` in `store.tsx`), `plan.list`, `presence`, then per-screen reads; the inbox screen waits behind that chain. No cheap single cause found; the N+1 is the first thing to batch if it recurs.
- **Item i not done**: the gauge the pilot sees is `plan.day` on Today, which sums the environments' capacities on purpose (ST-84 A-6) and has no project or environment input; the items it loads carry no environment. A per-project gauge needs an `environment` input on `plan.day`, an environment on the load (via the item's project) and Today reading the route's project: a story of its own (with ST-86 PR 3, the forecast per environment, not landed).

## Acceptance criteria

1. Removing a project: record gone, repos free, notes kept, unknown name refused `memory_project_unknown`, `pilot_only` (`memory/tests/ops.rs`, descriptor test).
2. `arbitre.settings.set` takes `arbitre.presence_minutes`; `arbitre.x__y` still refused (`arbitre_pilot.rs`); UI input pinned (`settings.test.ts`).
3. The agent plist carries `PATH` (`agent.rs` exact-text test, `launch_path` test).
4. A pilot call refused `presence_secret`/`presence_required` triggers the reopen hook once per refusal (`api.test.ts`).
5. The terminal drops keys after a presence refusal and offers the reopen button; rows follow the height (`terminal.test.ts`; the React glue is not unit tested).
6. Sentences: `login_gh_missing`, terminal `presence_secret`, `scopeLabel` (tests); the Google message carries path, `0600`, `client_id` (test).

## Tasks

- T-1 foundation: `project.remove`, snake setting names, plist PATH, Google message.
- T-2 UI: presence (api hook, store, chip, terminal, settings), project remove, labels, Needs plan rows, gesture chips, terminal resize, Environments note.
