# ST-38b: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5. A-1, A-3, A-4, A-8 change code; A-6 gates the **merge of PR 2** (the push), not its writing; the rest change a default.

## Decisions

### A-1 : Who may send text to a session (amends the closed list RG-25.12)
- **Question**: the push of a gesture answer is the module's own act. A free message ("tell session s-… to …"), which the orchestrator chat (ST-50) needs, is a new action. The frame's list of pilot actions (RG-25.12) is closed and does not contain it.
- **Options**: (a) `agents.session.send` is `pilot_only`: a one-line amendment of the closed list; (b) open to every caller; (c) no free text now, only the automatic answer push, ST-50 adds it.
- **Recommendation**: (a).
- **Why**: a session steering another session is the shortest prompt-injection route there is, and the pilot is the only sender ST-50 needs. (c) saves nothing: the record and the delivery are the same code, only the action differs, and ST-50 would reopen this story's files.

### A-2 : Stop then resume as the way to push to an idle session
- **Question**: Claude Code has no command to inject text into a running session (S7, and `claude --help` today). The only way to deliver is to stop an idle session and start the same conversation again with the text. A human attached to that session in a terminal looks idle to the tool and would be disconnected.
- **Options**: (a) push to idle or stopped sessions only; busy, waiting for a permission or unknown ones wait, the read route serves them at once; (b) never push, the read route only (ST-44 as today); (c) also push to a busy session by starting a copy.
- **Recommendation**: (a).
- **Why**: (c) forks the conversation (pain point 18). (b) is what exists and leaves a finished session unaware of the go you gave. The attached-terminal case is a stated ceiling; answer (b) if you often keep a terminal attached to idle sessions.

### A-3 : The launch loses its `model` input
- **Question**: RG-30.2 says no setting per session. Today `agents.session.launch` takes `model`.
- **Options**: (a) remove the property (callers passing it get a schema error); (b) keep it but refuse a value different from the role's; (c) keep it as an override.
- **Recommendation**: (a).
- **Why**: (b) and (c) keep a way around the declaration that the frame removed on purpose. The effort stays adjustable per launch (RG-30.4). Cost: the repository's own callers and docs are updated in T-4; nothing outside the repository launches sessions yet.

### A-4 : Where the effective model comes from
- **Question**: `claude agents --json` carries no model. The only source is the conversation's transcript (`message.model`), an undocumented file.
- **Options**: (a) read the transcript tail, fail-soft to `unknown`, adapter-only; (b) keep `model_effective` always `unknown` and the rule watched (ST-38a M6), so RG-30.3 cannot be enforced.
- **Recommendation**: (a).
- **Why**: a gap you cannot see makes "one model per role" a wish. If the format changes the adapter returns `unknown` and the watched row stays; it is replaced when the tool exposes the model in `agents --json`.

### A-5 : Linking a resume the tool did by itself
- **Question**: when you resume a conversation outside OpenArbitre, the tool gives a new reference and documents no link to the old one.
- **Options**: (a) the pilot attaches (`agents.session.attach`, candidates found by working directory); (b) link automatically by name (`oa-<id>`) when exactly one new session carries it; (c) both.
- **Recommendation**: (a).
- **Why**: S7 did not show whether a copy keeps its `--name`; a wrong automatic link silently moves your gestures to the wrong conversation. (b) can be added later in the adapter if the live run (A-6) shows the name is kept.

### A-6 : One live contract run (also settles the ST-38a one)
- **Question**: ST-38a never ran against the real tool (no scratch repository trusted by it; accepting trust is interactive). This story adds behaviours known from S7's pasted output only: the exact stdout of a wake and of a copy, the positional message form, whether a copy keeps `--settings` (so its deposits stay verified), the sandbox with `--bg`, the transcript model, and a stop on an idle session.
- **Options**: (a) yes: you open a scratch repository once with `claude` and accept the trust prompt, then one `#[ignore]` run starts two sessions on the cheapest model, low effort, `--max-budget-usd 0.10` each, stops and purges them (S7 spent about $0.30 for ten); (b) no, fixtures only (the adapter stays unproven, PR 2 merges on S7's text alone).
- **Recommendation**: (a), before PR 2 merges.
- **Why**: the resume wording and the identity of a copy are the two things the push depends on. If the run contradicts S7, only the adapter and its fixtures change, plus the "identity after a resume" rule if a copy loses its settings.

### A-7 : Which answers wake a session on their own
- **Question**: the scan queues a push for three answer states of a gesture: a go (`authorized`), a chosen option (`answered`), a note sent back (`sent_back`). Not for "declared done" or withdrawn gestures.
- **Options**: (a) those three; (b) also `done`/`withdrawn`; (c) only on a pilot click ("send now").
- **Recommendation**: (a).
- **Why**: those three are what a waiting session acts on (RG-25.6 "réponse"); (b) wakes sessions for news that needs no action; (c) puts back the manual step the story removes. History before this story is never replayed (baseline).

### A-8 : Size and slicing
- **Question**: the plan sums to 600 min (human scale) against 296 in the frame (+100%): the frame counted roles, resume and push as one line each; the answer scan, the delivery tick, attach, the transcript read, `where` and the restart test were not itemised.
- **Options**: (a) one story, three PRs (T-1 to T-4 roles and port; T-5, T-6 resume and push; T-7, T-8 `where`, restart, live cases, documents); (b) split into ST-38b (roles, models, sandbox: T-1 to T-4, T-7) and ST-38c (resume, attach, push: T-5, T-6, T-8).
- **Recommendation**: (a).
- **Why**: ST-43 needs the roles half, ST-50 needs the push half; one story keeps one decision file and one contract run, and the three PRs are the review guard. Estimates divide by at least 3 for agents (about 3.3 h against 2.5 h in v4.2). If you want ST-43 earlier, (b) costs one extra story sheet and nothing else.

### A-9 : The role must be a word
- **Question**: ST-38a took a role as free text; ST-39's phases use words (`[a-z0-9-]{1,32}`), and a role outside that pattern could never match a phase.
- **Options**: (a) `launch` refuses a role that is not a word (`role_invalid`); (b) keep free text, declarations accept only words.
- **Recommendation**: (a).
- **Why**: one pattern for phases, declarations and launches; the only cost is a refusal for a role like `Plan Writer`, which the phase gate would have refused anyway on a work item with a record.

## Minor points (defaults taken; answer only to change)
- **M1** `D_PUSH` = 600 s, `K_TRIES` = 5, `MSG_MAX` = 1000, `NOTE_MAX` = 500, `resuming` skip = 120 s; code constants like ST-38a's, not settings.
- **M2** One push is delivered per tick, oldest first; two answers for one session arrive one tick apart, the second after the session is idle again.
- **M3** A push is at least once: a crash after the wake and before the record is written delivers the notice again; its key ends the text.
- **M4** The push of an answer needs `serve` (or a manual `agents session refresh`) running; with it stopped the read route is the only one (same property as ST-38a's alerts).
- **M5** `where` lists items only (RG-27.3); sessions and pending pushes are in `session list` and `push list`.
- **M6** A role declaration cannot be deleted in this story; an undeclared role launches with the tool default and a warning.
- **M7** Old answers are never pushed: the first scan writes a baseline and marks what exists `skipped`.
- **M8** For ST-50: the orchestrator's pseudo-chantier should have no stored record (no phase gate) and the cap exemption is ST-50's (`03_archi.md`, "For the next readers").
- **M9** Interface, no screen here. For the interface story: a role table (set), a session card with links, `gap`, pending replies and the watched "identity after a resume" row, an "attach" picker fed by `unlinked`, a "resume" button, a "send message" box feeding `send` with `push list` as the delivery state.

## Quentin's answers

Pending.

## Quentin's answers (2026-12-06)

- **A-1, A-3 to A-9**: recommendations accepted. Minor points M1 to M9: defaults accepted.
- **A-2, amended**: push by stop then resume to idle or stopped sessions, as recommended, **plus a check at the head of PR 3**. Quentin asked why a running session cannot be messaged, since Claude Code sessions message each other (`SendMessage`). Checked on 2026-12-06 with Claude Code 2.1.337: that tool is internal to Claude Code and callable only from inside a Claude session; `claude --help` and `claude agents --help` offer no command to send text to a running session, and no channel option. Relaying through a helper Claude session or depending on the internal mechanism is rejected (token cost, undocumented, may change). PR 3 starts by searching the Claude Code documentation for a supported way to push a message into a running session; if one exists, it replaces stop-then-resume and also reaches busy sessions.

## A-2 documentation check (2026-12-06, Claude Code 2.1.337, code.claude.com docs)

Result: **no supported way to push a message into a running session from outside Claude Code. Stop then resume stays.** Sources read: agent view, cross-session messaging, channels and channels reference.

| Route | What the docs say | Why it does not replace stop-then-resume |
|---|---|---|
| Agent view peek panel | a reply typed there joins the session's queue, `/stop` stops it | interactive terminal UI, no command or API |
| Channels (`notifications/claude/channel`) | an MCP server pushes events into a running session, queued while it is busy | research preview; a custom channel needs `--dangerously-load-development-channels` and a confirmation dialog; "if you pass it in non-interactive mode with `-p` or through the Agent SDK, Claude Code ignores the flag"; org policy `channelsEnabled`; nothing says `--bg` honours it |
| Cross-session messaging (`SendMessage`) | a Claude session messages another by name over its inbox socket | the sender is a Claude session (helper session: rejected, token cost); delivery to a session that bypasses permission prompts can be held for approval |
| Inbox socket | each session binds a Unix socket, path in `CLAUDE_CODE_MESSAGING_SOCKET` (exported to the session's own hooks and Bash), first line `{"type":"auth","token":...}` optional on macOS and Linux | the docs give the socket and the auth line, **not the message format after it**, nor a way for an outside process to learn the path (`/status`, in-session only; `/tmp/cc-socks-<uid>` is an implementation detail); relying on it is the undocumented route rejected on 2026-12-06 |
| `claude --resume <id> --bg "<prompt>"` | continues the conversation in the background, same id or a copy with a `note:` | what this story already uses |

To watch: the inbox socket becomes a supported route the day its message format is documented. The adapter is the only place that would change (`Launcher::resume` stays the fallback). Reversible: A-2 stands.

## A-2 re-check at the head of PR 3 (2026-12-07, code.claude.com docs)

Result unchanged: **no supported way for an outside program to push into a running session; stop then resume stays.** What moved since 2026-12-06:
- Cross-session messaging is now a documented page (`cross-session-messaging`): "Claude discovers the target with `ListAgents` and sends with `SendMessage`". The sender is still a Claude session.
- Inbox socket: a script may send `{"type":"auth","token":"<token>"}` as its first line, the path is in `/status` ("Peer address") or `CLAUDE_CODE_MESSAGING_SOCKET` (exported to the session's own hooks and Bash). The message format after the auth line is still not documented; an outside process still cannot learn the path or token.
- Channels: still research preview. Allowlisted plugins (telegram, discord, imessage, fakechat) need only `--channels plugin:<name>@claude-plugins-official` and work with `-p`; a custom channel still needs `--dangerously-load-development-channels` (ignored with `-p` or the Agent SDK). `--bg` is not documented for either.
- Agent view / `--bg`: start, attach and stop only; `claude --resume <id> --bg "..."` is what this story uses.
