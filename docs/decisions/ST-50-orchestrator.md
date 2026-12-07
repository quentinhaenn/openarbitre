# Decision ST-50: the orchestrator per project and its chat

- Date: 2026-12-07 · Story: ST-50 · Sources: `.ctdd/stories/ST-50/` (specs v3, archi, plan v3, arbitrations A-1 to A-7, DA review).
- Status: adopted for the server (PR 1). Code comments point here; this file holds the *why*.

## Shape

Pure rules in `arbitre-agents` `orchestrator.rs` (names, bounds, `say` validation, `pilot_text`, `thread` merge, prompt). The wiring is `agents_orchestrator.rs` (`start`, `retire`, `say`, `list`, `thread`); `agents_session.rs` gets the launch branch and the three session fields. Nothing in `crates/core` or `serve` changed: the screens read open actions and run the two `pilot_only` ones through the existing pilot route.

- **An orchestrator is a session with a field, not a new kind of record** (`orchestrates = <project>`). It reuses every launch guard (copy, private files, token, sandbox, memory, release) and every ST-38b delivery rule (stop, wake, push). The field is written by `agents.orchestrator.start` only; the plain launch refuses the role.
- **The project is a label** (A-3): the `agents` module cannot read project records (a module reads its own namespace), so the interface passes `{project, repo}`. Upgrade path: inject a resolver port when a second caller (ST-55's CLI) appears.
- **The pseudo work item has no record, on purpose.** A work item record would bring the phase gate (the role `orchestrator` is in no phase) and the cap. The start skips `launch_gate` and `check_cap`; the one-per-project check, under the same launch lock, replaces the cap. ST-38b's wake and resume gate by a stored record only, so a message to a stopped orchestrator is not refused either. **Re-check condition:** if a later story gives every work item a record at creation, this exemption must be revisited.
- **The name `orch-` is reserved.** `agents.session.launch` takes the work item name from its input whoever calls it, and the hash is public, so anyone could launch into the pseudo work item, create a record there and get the next push to the orchestrator refused. The plain launch therefore refuses any name starting `orch-` (`chantier_invalid`). A record that already exists under such a name is not touched (stated limit).
- **`chantier_of` uses the FNV-1a hash that `key::id` already provides**, 12 hex characters, not sha256 as the specs wrote: `arbitre-agents` has no hashing dependency and a new shared dependency is a foundation amendment. The hash only has to separate project labels; nothing authorizes on it.

## The exit: `retire` (A-6, answered (b))

`end`, `abandon`, `resources` and `settle` need a work item record, so none reaches an orchestrator. `agents.orchestrator.retire {project}` (`pilot_only`) stops a live session through the same core as `session.stop` (`copy_in_use` and `stop_failed` as there), then releases the record as `end` does for a session (private files removed, `released = 1`). It frees the project for a new start.

- **The copy is kept**, and ST-39's copy-return rules are not called: the copy may hold files the orchestrator wrote, a session's data is kept on release anyway, and there is no work item to judge a merge or a clean state against. `ponytail:` in code; upgrade path `Copies::release` and `copy_verdict` if copies pile up.
- **The thread is never touched**: it reads released sessions, so a restarted orchestrator continues the same conversation of the pilot.
- A stop that fails leaves the record untouched; a release that fails after the stop leaves a stopped, unreleased record that a second `retire` finishes (tool error `release_failed`).

## No merge from an orchestrator

ST-39 gates a merge go on every work item the gesture is tied to and trusts only the verified depositor's. The orchestrator's work item has no record, so a merge gesture it deposits is tied to nothing gated and the cycle would not hold. The deposit of scope `merge` by a proven orchestrator is refused (`orchestrator_no_merge`); other scopes are unchanged. The refusal is recorded as any refused deposit is (`agents.refusal.list`); no gesture or item is created.

## Words: `say`, not the transcript (A-2)

Nothing in OpenArbitre returns what a session says. The transcript is undocumented and `claude logs` is terminal text. The orchestrator reports through `agents.orchestrator.say {text?, doing?}`: structured, kept, testable with the simulator. Cost: an orchestrator that does not call it, or a resumed conversation that lost its token (ST-38b "identity after a resume"), is silent in the thread; the line still shows its state. The first instruction (`prompt`, a literal-tested text) is the only way it learns to call `say`. `doing` shows only while the session lives (a stopped session never shows a stale line) and the stored value is kept.

## The pilot's side is derived, the orchestrator's is stored

The pilot's message is already a push record (ST-38b `send`): `text`, `created_at`, `state`, `attempts`, `error`, `origin = pilot`. Storing it again would put one fact in two places, so `thread` derives the pilot's rows from the pushes of the sessions of the project (released ones included) and reads their text back out of the wrapped line (`pilot_text`, derived from `push_text` itself so a change of the wrapper cannot silently desynchronize; a line that does not match comes back whole). The orchestrator's words need their own record, `agents/chat` (a push is a delivery machine, `agents.report` carries items).

- **The thread belongs to the pilot**: refused to a proven session (`thread_forbidden`). It stops a mistake, like ST-38b's `push list`; it is no barrier against a hostile session (the model excludes one).
- **Waiting is stated, not hidden**: a pending pilot row carries `waiting_on` = the state of the session now; the interface turns it into words.
- `ponytail:` the thread reads every push and chat record and keeps the last 200. Measure (debug build, 1000 chat records, ignored test `timing_of_a_thread_of_1000_messages`): see below. Upgrade path: index by project.

## Transport (A-1, PL-17)

The chat is turn based: a message to a working orchestrator waits until its turn ends, and each delivery is a stop and a resume (ST-38b A-2: no supported way to put text in a running session). PL-17 asked whether this cycle shows the terminal to be the chat's transport. It does not: the thread has to be a **record** whatever the transport (it survives a stop, a restart and a new orchestrator; a scrollback does not). So **ST-51 stays its own story after ST-50**. If turns prove too long in use, ST-51 (or the day the tool documents a push to a running session) replaces the delivery only, not the thread.

## Window (A-7, answered: keep)

`start`, `retire` and `send` are `pilot_only`: they need the Touch ID window. A message after the window closed costs one touch; the screen says so in words and keeps the text. No window-free route was added. The interface never opens the prompt for these: the buttons are disabled with the sentence "Open the Touch ID window first" while it is closed (`store.run`, `orchestrator.ts` `needsWindow`).

## Interface fiche

Frames 01a.3, 01b.1, 01b.2 and 03a are real: `screens/Orchestrator.tsx` (line, chat, start, retire, message box), `Sessions.tsx` (Message per row, Terminal greyed with ST-51). The words are pure functions in `ui/src/orchestrator.ts`. Left out: the session chips of 01b.2 (the existing list keeps its rows, ordered), the live step lines of 03a.

## What the next stories read

- ST-52 (cockpit): `agents.orchestrator.list` rows (`state`, `doing`, `doing_age_secs`, `pending_messages`, `alert`, `role_gap`) and the session fields `orchestrates`, `doing`, `doing_at`.
- ST-55 (the cross-project agent): `agents.session.send` to the orchestrator's session and `agents.orchestrator.thread`; the project resolver port (A-3) if it needs the server to pick the repository.
- ST-51 (terminal): replaces the delivery of the pilot's side; the `agents/chat` and push records stay the thread.

## Measures and checks run by hand

- Thread of 1000 chat records, debug build (`cargo test -p arbitre --all-features --bin arbitre -- --ignored --nocapture timing_of_a_thread`): 58 ms for the `thread` read (200 rows returned).
