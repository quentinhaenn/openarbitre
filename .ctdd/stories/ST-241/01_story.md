# ST-241: let a project's external sessions record results, and nothing else

**Status: contract to sign by the pilot. No code before.** Zone Full (authorization, presence). Rows: `docs/contract/ST-241.md`.

## Need

I ask an agent for something in a chat Anvil did not start. When it is ready, Anvil should tell me. Since ST-224 only I or a session proven by its token may record a result, so today nobody can. I want to give that right to the sessions of one project, take it back when I want, and know who wrote what.

The pilot's requirements (2026-12-22):

- P1 the right covers one project and the actions explicitly granted;
- P2 tokens can be revoked, and a write can be traced to who made it;
- P3 dropping the identity gains no right;
- P4 the right extends to none of the terminal's other rights.

Vocabulary: an **external session** is an agent session Anvil did not start. An **enrolment** is the right the pilot gives it: a name, a project, a list of actions and a token.

## What exists and is reused

| Mechanism | Today | Here |
|---|---|---|
| `ANVIL_SESSION`, `ANVIL_SESSION_TOKEN` | the name and proof of a session Anvil starts | the same two variables, naming an enrolment |
| `random_hex`, `token_digest`, `identify` | the store keeps the digest only, never the token | same |
| private settings file (`write_files`, `private_write`, mode 0600) | passed with `claude --settings <file>` | same, with these two variables only |
| the check at dispatch (`confined`) | a proven session meets its role card, on the command line and over MCP | the same place checks the enrolment's list |
| `pilot_only` and the presence window | every pilot gesture | enrol and revoke |

**Not reused: the role cards.** A card is compiled in, holds for every project, and has a digest that makes a session stale at each change. An enrolment holds the list the pilot granted, so a later release cannot widen it.

**Not reused: the session record.** An enrolment is not a process: as a session it would count in the caps, show on Work and be reconciled.

## How it goes

1. In Settings > Agents, I choose a project, give a name ("chat"), see the three actions granted, and confirm with the presence window open.
2. Anvil writes a private file and shows the command to copy: `claude --settings <file>`. The token is never displayed.
3. A session started with that file records and delivers results of that project. Needs you says "chat, project bulq".
4. "Revoke": from the next call on, every session that holds the file is refused.

## Who made a write (P2)

Two facts, never mixed:

- **Proven: the enrolment.** The caller held the token of `chat`. Recorded in `asked_by` and `ready_by` as `external:<id>`.
- **Declared: the conversation.** The tool gives each session an identifier (`CLAUDE_CODE_SESSION_ID`, seen in the environment of a session of 2026-12-22). Anvil records it by itself next to the author. It finds the chat again. It is **not** proof: a program can change it.

| | One token per project | One token per session |
|---|---|---|
| Proves | a holder of this project's file wrote | a holder of this session's file wrote |
| Does not prove | which session | that it is still that session: a child process, a subagent or a copy of the file writes under its name |
| Your gestures | one per project | one per session, before it starts; a chat already open must be started again |
| Revoking | cuts every session of the project | cuts one |
| Against a program of your own Unix user | nothing: it can read the file | nothing, the same |

**Recommendation: neither is imposed.** An enrolment has a name, and a project may have several. One per project is enough day to day; a session you want to tell apart or cut off alone gets its own. The code is the same. The declared conversation tells apart the sessions that share a file.

The first author is not lost by a correction: the store only adds writes, it erases none. But the page shows the last one only. So a result is corrected by its author or by you, nobody else (RG-241-8).

## Dropping the identity (P3), and the limit

- **On the granted actions, P3 holds.** Without the token, `await` and `deliver` are refused (ST-224).
- **On the rest, P3 and P4 pull apart.** Any program under your Unix user is `local` today: it may start or stop sessions, read and write the shared memory, run `law.verify`. An enrolled session is refused all that (P4). If it drops its name, it is `local` again and has it back. It gains nothing it did not have before being enrolled, but it does have more than with its name.

| Choice for an enrolled session, outside its list | P3 | P4 |
|---|---|---|
| **A. Refused** | not met outside the list, as today | met |
| B. Treated as the terminal | met | not met: the enrolled session keeps every right of the terminal |
| C. A, and `local` loses its writes | met | met, but your own terminal loses them too |

**Recommendation: A now, C as its own item.** B makes the enrolment meaningless. C is what closes the gap for good; ST-240 does it for one action (`agents.chantier.end`). It touches the 67 write actions declared today, some of them already yours alone, so it needs its own list and your choices.

What A costs: a session that also uses memory or `law.*` must call them without its name (`env -u ANVIL_SESSION`). The refusal says which actions it holds, not how to drop the name.

## Rules

- **RG-241-1 Enrol.** The pilot only, presence window open. `project` registered, `name` `[a-z0-9-]` 1 to 32, unique among the enrolments of the project that are not revoked; `actions` not empty, each in the closed list `agents.result.await`, `agents.result.deliver`, `agents.result.list`. At most 10 not revoked per project.
- **RG-241-2 Identity.** Id `ext-<16 hex>`, token 64 hex characters, both random. The store keeps the digest. The answer gives the path of the file, never the token.
- **RG-241-3 File.** `<data>/external/<id>/settings.json`, mode 0600 in a 0700 directory, holding the two variables and nothing else: no permission, no tool server. When it cannot be written, no enrolment is recorded.
- **RG-241-4 Check.** At dispatch, a caller whose name is an enrolment: right token and action in its list, else a refusal. A name that is an enrolment never falls back to "a session Anvil did not start".
- **RG-241-5 Revoke.** The pilot only, no confirmation beyond the window. The record stays, with `revoked_at`: **deleting it would make its name unknown, and an unknown name passes as the terminal.** The file is deleted; if it cannot be, the enrolment is revoked all the same and the answer says so. No undo: enrol again.
- **RG-241-6 Project.** Every call works in the enrolment's project; another one named is `result_invalid`. The project removed: `project_required`, on every call.
- **RG-241-7 Author.** `asked_by`, `ready_by` = `external:<id>`. `asked_from`, `ready_from` = the declared conversation, read from the environment by Anvil, `[A-Za-z0-9-]` up to 64, else empty. The page writes "chat (project bulq), enrolled" and "says it is conversation 1a2b…".
- **RG-241-8 Correction.** A request is reworded by who recorded it; a result already delivered is replaced by who delivered it; the pilot may do both. This holds for started sessions too. Delivering a request someone else recorded stays the normal case.
- **RG-241-9 List.** The pilot and `local` read the enrolments, revoked ones included, without digest nor token. An enrolled session does not.
- **RG-241-10 HTTP.** The server never reads the two variables: an enrolled session has no right there beyond any other program.

## Acceptance

| | Given | When | Then |
|---|---|---|---|
| AC-1 | `chat` enrolled for `p` | await, then deliver on the command line with its file | ready, `ready_by` `external:<id>`; nothing else in the store changed |
| AC-2 | the same | each other action of the catalogue, by the command line and MCP | refused before its input is read; nothing written |
| AC-3 | the same | name dropped; token dropped; wrong token; made-up name; page headers over HTTP; MCP without a name | await and deliver refused, nothing written |
| AC-4 | `chat` of `p` | names project `q`; `p` removed | `result_invalid`; `project_required` |
| AC-5 | `chat` revoked | the old token; no token; another project's token | refused each time; **never treated as the terminal** (an action open to `local` is refused too) |
| AC-6 | the directory cannot be written | enrol | an error, no enrolment |
| AC-7 | a session, a terminal, an enrolled session | enrol, revoke | `pilot_only` |
| AC-8 | enrolment granted `await` only | deliver | refused |
| AC-9 | two enrolments of `p` | the second replaces the first one's result, or rewords its request | `result_not_yours`; the pilot may |
| AC-10 | the conversation variable absent, too long, or with a line break | await | recorded with an empty conversation |
| AC-11 | enrol, list, revoke | read every answer, log line and stored field | the token is in the file only |

## What stays unprotected

- A program under your Unix user can read the file, or edit the store directly. Only another Unix user or a sandbox that blocks reads stops it.
- An enrolled session can announce a false result. The page still says "neither checked nor approved".
- A token has no end date: it holds until you revoke it.
- With the module `agents` off, no check runs at dispatch, for enrolments as for sessions; the result actions are off too.

## To check on a real session before the code is declared done

Read in documentation or code, not tried: that `claude --settings` adds these variables to your usual settings without replacing them, passes them to subagents and to tool servers, and keeps them when a conversation is resumed. If tool servers do not receive them, the enrolment serves the command line only, and the page says so.

## Decisions asked

- **D-1** Several named enrolments per project, the conversation recorded as declared (recommended), or one token per session only?
- **D-2** Outside its list, an enrolled session is refused (A, recommended), with "`local` loses its writes" as a separate item?
- **D-3** A result is corrected only by its author or by you (recommended)? Without it, one enrolment can replace another's result.
- **D-4** The rows of `docs/contract/ST-241.md`.

## Tasks, once signed

- T-1 rules and record (pure): the enrolment, its checks, RG-241-8. Red tests first.
- T-2 enrol, revoke, list, the file, the check at dispatch. Red tests: AC-1 to AC-11 through the real binary.
- T-3 Settings > Agents and the words of Needs you (with the UX stream).
- T-4 the live check above, then the user guide.
