# ST-70: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. None blocks phases 1 to 5. A-1, A-2 and A-6 change code; A-3 to A-5 change a default.

## Decisions

### A-1 : Where "no sign of life" comes from
- **Question**: the wireframe says "silent: no sign of life for 30 min". The tool's list (`status`, `state`, `waiting_for`) has no time of activity, and the store keeps no "state since".
- **Options**: (a) the last write time of the tool's conversation transcripts (the file ST-38b already reads for the model, plus the session's sub-agent transcripts in `<id>/subagents/`), a few `stat` per active session, fail-soft (unreadable means never silent); (b) the session's own writes in OpenArbitre (its last deposit, `say`, push delivery): no file read, but a session thinking or running a long tool for 30 minutes without depositing is called silent all the time; (c) record the time the poll last saw the state change (a new stored field on `agents/session/<id>`, frozen layout, a full-zone change in `session.rs`/`launcher.rs` held by #212); (d) a `Launcher` method `last_sign` (touches `launcher.rs`; taken for (a), see A-6).
- **Recommendation**: (a).
- **Why**: it measures what the tool actually did, needs no cooperation from the session and no stored field. Cost: it relies on an undocumented path and file (the same ceiling as the model read, in `adapters/claude_code.rs`, one function to change if it moves) and covers the tool `claude` only. It is also wrong for a session that runs one long command (nothing written to any transcript for 40 minutes: shown silent while working). **Wording deviation from the frame:** frame 03a, `jargon.md` and `notifications.md` say "No sign of life for N min"; the screen says "No sign of activity" because a transcript is not proof of life. Say if you want the frame's words back (one string); for another tool, or a moved file, the session is simply never called silent, and the doc says so. (b) gives false alarms, which kill the signal. (c) is a stored field in a held Full crate for a display need.

### A-2 : What counts as "waiting for your answer", and what as "permission"
- **Question**: the frame draws a session that "asks to merge" and one that "wants to deploy" as *waiting for your permission*, and "needs a key only you can create" as *waiting for your answer*. The server's `waiting_permission` is only the tool's own prompt.
- **Options**: (a) a pending request deposited by the session decides: decision or by-hand step gives *answer*, authorize gives *permission* (the frame's two examples); both while the session is live, whatever its tool state; (b) every pending request gives *answer*, *permission* stays the tool's prompt only; (c) a pending request counts only while the tool state is `inactive` (the session stopped to wait), a `active` session with a pending request stays *working*.
- **Recommendation**: (a).
- **Why**: it reproduces the frame's five rows and makes "Waiting for you" a reliable filter: a pending request is exactly what needs you, even if the session keeps polling. Cost: an active session with an old pending request shows as waiting although it also works; the row still says what it asks, one click away. (b) loses the frame's merge and deploy rows. (c) hides asks of sessions that loop while waiting.

### A-3 : Is the 30 minutes a setting?
- **Question**: `SILENT_MS` is a constant (1 800 000, thirty minutes); the pilot may want 10 minutes for a short job or 2 hours for a build.
- **Options**: (a) constant, as the wireframe and notifications write it; (b) a pilot setting `silent_minutes` in `agents/settings/pilot` (frozen record layout, a Settings control, a Full-zone settings file).
- **Recommendation**: (a).
- **Why**: the wireframe fixes 30 minutes in two files and nobody has asked for another value; (b) touches the settings record and screen for a number that never changed. Upgrade path named in the decision file: (b) the first time a real run shows the wrong threshold.

### A-4 : The two server states the closed list cannot name
- **Question**: the frame's list is working, permission, answer, silent, idle, finished. A session whose conversation is gone (`not_found`) is not finished; one whose last read is stale (`unknown`) is neither working nor idle.
- **Options**: (a) keep both as their own words ("Not found", "Unknown: no recent report"), inside the "Idle or finished" filter, outside the closed list of the frame (the list stays closed for everything else); (b) fold `not_found` into *finished* and `unknown` into *idle* (a closed list of exactly six, the alert text kept on the row); (c) a seventh and eighth filter tab.
- **Recommendation**: (a).
- **Why**: a lost or unreadable session must not look finished or idle: that is the failure the alert exists for (INV-ST38a-5, a failed read changes nothing). (b) matches the frame to the letter and hides it; (c) adds tabs the frame does not draw. Cost of (a): the list has two words beyond the wireframe's six; they count in "Idle or finished".

### A-5 : Does the orchestrator line get the new words?
- **Question**: the orchestrator is a session; the project card and home show its state (`agents.orchestrator.list`, `state`). The frame 01a/01b says "Orchestrator working".
- **Options**: (a) not in this story: its line keeps the server words (`STATE` map); (b) add `shown` to `agents.orchestrator.list` (an edit in `agents_orchestrator.rs`, Full by omission, ST-50 zones) and map it in `orchestrator.ts`.
- **Recommendation**: (a).
- **Why**: the line is a separate read (`agents.orchestrator.list`, `agents_orchestrator.rs`, Full by omission) and the story otherwise has no Full file in that area. **Correction (DA F-10): the earlier reason "the orchestrator rarely deposits requests" was wrong**: it is the main depositor of decisions and plan reviews (notification kind 3). Consequence of (a): the orchestrator is also a row of the Sessions panel (frame 03a draws it there, counted under Working), which uses `shown`; so on the project home its line can read "working" while its panel row reads "Waiting for your answer". The helper is reusable, (b) is a one-hour follow-up; take it now if that mismatch is not acceptable.

### A-6 : Port method or direct adapter call for the last sign (new, DA F-7)
- **Question**: how does the wiring read the transcript times?
- **Options**: (a) `Launcher::last_sign` next to `effective_model` (edits `launcher.rs`, Full by omission, and the `SimLauncher`); (b) the wiring calls a `claude_code` function directly (no Full edit; the wiring then names the tool `claude` and the env var `ARBITRE_CLAUDE_HOME`; tests write a real home and set an environment variable; a Sim session would read the real disk).
- **Recommendation**: (a).
- **Why**: it is the shape ST-38b gave the model read and ST-43 gives `limit_event`; the tests script the answer; the cost is a small Full-zone edit (full cycle already chosen) in a file ST-43 PR 3 also edits, handled by order (plan, "Slicing"). (b) is shorter by about 20 lines and is the fallback if you would rather not touch `launcher.rs`.

## Minor points (defaults taken)
- **M1** A pending request answered by sending it back (recipient `agent`) stops counting at once; the session shows its tool state again.
- **M2** A stale request ("source changed") still counts: the agent still waits.
- **M3** If both an answer and a permission request are pending, *answer* wins. The tool's own permission prompt (row 4) still comes first: it blocks the process, and all three land in one filter, so only the label differs (DA F-18).
- **M4** The notification story (kinds 2, 6, 7) is not created here; audit 1.5 owns it, and it will read `shown`.
