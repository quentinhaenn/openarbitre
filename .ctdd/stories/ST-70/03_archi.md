# Architectural framing: ST-70, Session states as the wireframe lists them

Sources: `02_specs.md` (RG-ST70-*), frame `.ctdd/cadre/03_archi.md`, `docs/decisions/ST-45-interface-stack.md`. Code read at `8b3341d`. Descriptive: the plan decides the how.

## Cycle

**Full cycle, chosen in doubt** (`docs/decisions/light-cycle.md`). The design can stay in Std and Gen files and edits no frozen type, so the story is close to the light rule. Two things keep it full (DA F-12: the add-only fields go in the agents table of CONTRIBUTING, as ST-50 did for `orchestrates`, not in the "Frozen contract (ST-04)" section, so they alone would not forbid the light cycle): (1) it adds a method to the `Launcher` port (`launcher.rs`, Full by omission, A-6); (2) the derivation reads the gesture records and items, the objects of authorization, and the rule "what counts as pending" must match the gate's own reading; (3) it carries six product questions for Quentin (`arbitrations.md`). If the answers shrink it to a pure UI story, it drops to the light cycle.

## Facts that shape the design

| Fact | Where | Consequence |
|---|---|---|
| `State` has six values and drives the cap (`live`), alerts, `session refresh` and the orchestrator line | `session.rs`, `agents_session.rs`, `agents_orchestrator.rs` | Do not change `State`: a new variant touches every `match` and the cap. `shown` is a second, derived word beside it. |
| `session list` computes `state_now` at list time from the stored state and the time of the last good read | `agents_session.rs` `recs_now` | The same place computes `shown`: no storage, no migration, no poll change. |
| A gesture deposit stores `session = ctx.caller` (empty for an unproven caller), `form`, `authorized`; the item holds `recipient` and the stored status; send back is `SetRecipient Agent` | `agents.rs` `deposit`, `gestures`; `agents_pilot.rs` `send_back_gesture` | The ask is derived from records the `agents` module already owns: no new bridge. "Pending" = active, recipient pilot, `authorized` empty. |
| The session record stores `tool_session` (the tool's conversation id, from `claude agents --json` `sessionId`, written by the poll) and `tool`; `effective_model_in` finds `<home>/projects/<slug>/<id>.jsonl` and guards the id; sub-agent work lands in `<id>/subagents/agent-*.jsonl` (checked on a real home) | `agents_session.rs` `model_pass`, `adapters/claude_code.rs` | The last sign is the latest mtime over the main transcript and the sub-agent transcripts, behind a new `Launcher::last_sign`, as `effective_model` is (DA F-6, F-7). |
| The `Observation` of the tool (`status`, `state`, `waiting_for`) has no time of activity | `launcher.rs` | Nothing to read from the poll. The transcript read follows the `effective_model` precedent: a port method with a scripted `SimLauncher` answer, so tests need no env var or real home and a Sim session never reads the disk (A-6; the earlier "not built" rested on #212 holding the file, but PR 1 opens after #212 anyway). |
| No stored time says "since when a state"; the poll writes the state only on change and keeps no time | `plan_poll` | "Silent since the state changed" is not derivable without a record change (a frozen layout): rejected. |
| #212 is the first of a **three-PR stack** (ST-43). PR 1 holds `launcher.rs`, `lib.rs`, `limit.rs`, `refusal.rs`, `session.rs`, `agents.rs`, `agents_session.rs`, `main.rs`, `CONTRIBUTING.md`; PR 3 (hit events, needs ST-38b) adds `Launcher::limit_event` in `launcher.rs`, edits `adapters/claude_code.rs` over the transcript tail helper, and adds a `limit` column to `session list` (`ST-43/04_plan.md` T-6, T-7) | `gh pr view 212`, `ST-43/04_plan.md` | Every Rust file of this story's PR 1 is also touched by some ST-43 PR (DA F-9). PR 1 opens after #212 PR 1 merges and re-reads `launcher.rs`, `claude_code.rs`, `session_list` first; ST-43 PR 3 and this PR 1 both need a transcript path lookup: whichever merges first defines one `transcript_file(home, id)` helper, the other reuses it. |
| The UI maps server words with `STATE` in `model.ts`, filters with `FILTERS` in `Sessions.tsx`, and the project chips and the orchestrator line also use `STATE` | `model.ts`, `Sessions.tsx`, `Project.tsx`, `orchestrator.ts` | Add a `SHOWN` map and use it for the list rows, chips and filters; `STATE` stays for the orchestrator line. |

## Design

- **Pure rule, thin wiring.** `shown(state, ask, age_ms) -> Shown` and `Ask` live in a new Std file `crates/cli/src/wiring/agents_shown.rs` (not in `crates/agents`: it needs no port, and `session.rs` stays untouched). The asks are a fold of the existing `waiting()` (`agents.rs`, Std) whose `RequestFact` gains `form` and `authorized` (DA F-8); no second reader of the gesture records.
- **One extra read.** `session_list` folds `waiting()` once, and calls `Launcher::last_sign` once per `active` session with a stored id. `ponytail:` per call, a `read_dir` of `projects/` plus one `is_file` per project folder (135 folders on a real home) plus one `read_dir` of `subagents/` where it exists; the screen re-reads every 10 s; fine for a handful of sessions; cache the folder list per list call if it ever shows in a timing.
- **Fail-soft.** A failed read of the transcript is "no sign": the session is not silent. A failed read of the gesture records fails the list as every other store read does (existing error).
- **Contract.** Add-only fields `shown` and `silent_secs` on `session list` rows; one line in the CONTRIBUTING agents table (next to `orchestrates`); the port method `Launcher::last_sign`; glossary entries `shown state`, `ask`, `last sign`. No error id, no record, no type.
- **UI.** `model.ts` `toSession` reads `shown` and `silent_secs`; `SHOWN` words; `Sessions.tsx` five filters with counts; no `Project.tsx` edit (its list reuses `SessionRow`; the chip strip of 01b does not exist, DA F-11); fallback from `state` when `shown` is absent (the interface may ship before the server).

## Zones
Std: `agents_shown.rs` (new), `agents_session.rs`, `agents.rs` (edits, already Std). Gen: `adapters/claude_code.rs`. **Full (by omission): `crates/agents/src/launcher.rs`** (the port method and the `SimLauncher` answer). UI: not Rust. See `zones.toml`.

## Rejected
- A new `State` variant (cap and alerts re-reasoned for a display need).
- A stored `silent` flag or "state since" field (frozen record layout, stale by construction).
- A setting for the 30 minutes (A-3).
- Calling the `claude` adapter's function from the wiring (hard-coded tool name, env-var tests, Sim sessions reading the disk): replaced by the port method (A-6).
