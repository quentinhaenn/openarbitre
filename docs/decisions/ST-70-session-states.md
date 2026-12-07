# Decision ST-70: the session states as the wireframe lists them

- Date: 2026-12-07 · Story: ST-70 (issue #197) · Sources: `.ctdd/stories/ST-70/` (specs v2, archi, plan v2, arbitrations A-1 to A-6, DA review).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

`shown(state, ask, age_ms)` is a pure function in `crates/cli/src/wiring/agents_shown.rs`, first match wins (nine rows, eight words). `session list` computes it per row and adds `shown` and, when silent, `silent_secs`. `State` (`session.rs`) is untouched: the cap, alerts, `session refresh` and the orchestrator line read it.

- **Derived, not stored.** A stored flag or a "state since" field is a record-layout change (frozen) and stale by construction; a new `State` variant would re-open every `match` and the cap for a display need.
- **Nine rows, eight words.** The wireframe lists six words. `not_found` and `unknown` keep their own words (A-4): a lost or unreadable session must not look finished or idle, which is the failure the alert exists for. They count in "Idle or finished".
- **Ended states come first** (rows 1 to 3): a stopped session with a pending request shows `finished`; the request stays in Needs you.
- **The tool's own prompt (row 4) before an ask**: it blocks the process. An answer outranks a permission (M3): the agent lacks something only the pilot has.

## Asks (A-2)

An ask is a fold of `waiting()` in `agents.rs` (`RequestFact` gained `form` and `authorized`): one reader of the gesture records, once per list. Item active, recipient pilot, `authorized` empty, depositor `verified`. `decision` and `by_hand` give *answer*, `authorize` gives *permission* (the wireframe's merge and deploy rows).

- A claimed session id without the token (`verified` 0) or an empty one counts for no session.
- A request sent back to the agent stops counting at once (M1); a stale one still counts (M2).
- A critical run that failed consumes `authorized` and leaves the item active (`settle`): it is an ask again, so it shows *permission* again; the outcome is read in the request.

## The last sign (A-1, A-6)

The latest modification time over `<claude home>/projects/<slug>/<id>.jsonl` and `<id>/subagents/*.jsonl`, behind `Launcher::last_sign` next to `effective_model` (the tests script the answer; a Sim session never reads the disk). The id guard and the file lookup are `transcript_file`, shared with `effective_model_in`. Read only for an `active` session with a stored conversation id; only the time is read.

- **Sub-agent folders count**: a session that delegates (the C-TDD orchestrator runs its phases as sub-agents) writes there while its own transcript stays still.
- **Ceiling, stated**: the format is not documented by the tool (same ceiling as the model read, one function to change if it moves); only the `claude` adapter answers, any other tool is never called silent; a session running one long command writes nothing until it returns and is shown silent while it works (the screen says "No sign of activity", not "of life"); a session can touch its own transcript to look active. `shown` authorizes nothing, so none of this is a security matter.
- **Cost** (`ponytail:` in the archi): per call one `read_dir` of `projects/` plus one `is_file` per project folder plus one `read_dir` of `subagents/`; the screen re-reads every 10 s. Cache the folder list per list call if a timing shows it.
- A time in the future is age 0 (`saturating_sub`); an unreadable file is no sign, never silence.

## Thirty minutes is a constant (A-3)

`SILENT_MS` = 1 800 000, strict `>`, in ms on both sides so that no rounding decides the boundary. Upgrade path: a pilot setting `silent_minutes` in `agents/settings/pilot` the first time a real run shows the wrong threshold.

## What this does not do

- The orchestrator line (`agents.orchestrator.list`) keeps the server words (A-5): it can read "working" on the project home while its row in the Sessions panel reads "Waiting for your answer". Adding `shown` there is a one-hour follow-up in `agents_orchestrator.rs`.
- No notification is sent. The notification story (kinds 2, 6, 7) reads `shown` (M4).
- Nothing is written: `shown` is not an input of `session stop`, the cap, the phase gate or any authorization.
