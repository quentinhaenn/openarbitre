# Architectural framing: ST-70, Session states as the wireframe lists them

Sources: `02_specs.md` (RG-ST70-*), frame `.ctdd/cadre/03_archi.md`, `docs/decisions/ST-45-interface-stack.md`. Code read at `8b3341d`. Descriptive: the plan decides the how.

## Cycle

**Full cycle, chosen in doubt** (`docs/decisions/light-cycle.md`). The design can stay in Std and Gen files and edits no frozen type, so the story is close to the light rule. Three things keep it full: (1) it adds output fields to `agents.session.list`, an action whose output and records the frozen-contract section lists (add-only, one CONTRIBUTING line, as ST-49 did); (2) the derivation reads the gesture records and items, the objects of authorization, and the rule "what counts as pending" must match the gate's own reading; (3) it carries four product questions for Quentin (`arbitrations.md`). If the answers shrink it to a pure UI story, it drops to the light cycle.

## Facts that shape the design

| Fact | Where | Consequence |
|---|---|---|
| `State` has six values and drives the cap (`live`), alerts, `session refresh` and the orchestrator line | `session.rs`, `agents_session.rs`, `agents_orchestrator.rs` | Do not change `State`: a new variant touches every `match` and the cap. `shown` is a second, derived word beside it. |
| `session list` computes `state_now` at list time from the stored state and the time of the last good read | `agents_session.rs` `recs_now` | The same place computes `shown`: no storage, no migration, no poll change. |
| A gesture deposit stores `session = ctx.caller` (empty for an unproven caller), `form`, `authorized`; the item holds `recipient` and the stored status; send back is `SetRecipient Agent` | `agents.rs` `deposit`, `gestures`; `agents_pilot.rs` `send_back_gesture` | The ask is derived from records the `agents` module already owns: no new bridge. "Pending" = active, recipient pilot, `authorized` empty. |
| The session record stores `tool_session` (the tool's conversation id) and `tool`; `effective_model_in` finds `<home>/projects/*/<id>.jsonl` and guards the id | `agents_session.rs` `Rec`, `adapters/claude_code.rs` | The last sign is the mtime of that same file: one new function next to `effective_model_in`, same home resolution (`ARBITRE_CLAUDE_HOME` in tests). |
| The `Observation` of the tool (`status`, `state`, `waiting_for`) has no time of activity | `launcher.rs` | Nothing to read from the poll. A new `Launcher` method would touch `launcher.rs` (Full, held by #212) for one caller: not built (A-1). |
| No stored time says "since when a state"; the poll writes the state only on change and keeps no time | `plan_poll` | "Silent since the state changed" is not derivable without a record change (a frozen layout): rejected. |
| `crates/agents/` is held by #212 (ST-43: `launcher.rs`, `lib.rs`, `limit.rs`, `refusal.rs`, `session.rs`, plus `agents_session.rs`, `agents.rs`, `CONTRIBUTING.md`) | `gh pr view 212` | This story's only `crates/agents/` edit is `adapters/claude_code.rs`, a file #212 does not touch; the wiring edits in `agents_session.rs` and `CONTRIBUTING.md` collide textually, so PR 1 opens after #212 merges. |
| The UI maps server words with `STATE` in `model.ts`, filters with `FILTERS` in `Sessions.tsx`, and the project chips and the orchestrator line also use `STATE` | `model.ts`, `Sessions.tsx`, `Project.tsx`, `orchestrator.ts` | Add a `SHOWN` map and use it for the list rows, chips and filters; `STATE` stays for the orchestrator line. |

## Design

- **Pure rule, thin wiring.** `shown(state, ask, age) -> Shown` and `Ask` live in a new Std file `crates/cli/src/wiring/agents_shown.rs` (not in `crates/agents`: it needs no port, and `session.rs` stays untouched). The same file holds `asks(view)` (one read of gesture records and items, returns the set of session ids per ask kind) and the two output fields.
- **One extra read.** `session_list` calls `asks` once, and `last_sign_in` once per `active` session of the tool `claude`. `ponytail:` one `read_dir` plus one `stat` per active session per list (the screen re-reads every 10 s; fine for a handful of sessions); cache on the transcript path if it ever shows in a timing.
- **Fail-soft.** A failed read of the transcript is "no sign": the session is not silent. A failed read of the gesture records fails the list as every other store read does (existing error).
- **Contract.** Add-only fields `shown` and `silent_secs` on `session list` rows; one line in the CONTRIBUTING frozen-contract list; glossary entries `shown state`, `ask`, `last sign`. No error id, no record, no type.
- **UI.** `model.ts` `toSession` reads `shown` and `silent_secs`; `SHOWN` words; `Sessions.tsx` five filters with counts; `Project.tsx` chips; fallback from `state` when `shown` is absent (the interface may ship before the server).

## Zones
Std: `agents_shown.rs` (new), `agents_session.rs` (edit, already Std). Gen: `adapters/claude_code.rs`. UI: not Rust. Nothing Full. See `zones.toml`.

## Rejected
- A new `State` variant (cap and alerts re-reasoned for a display need).
- A `Launcher::last_sign` method (Full file, held, one caller).
- A stored `silent` flag or "state since" field (frozen record layout, stale by construction).
- A setting for the 30 minutes (A-3).
