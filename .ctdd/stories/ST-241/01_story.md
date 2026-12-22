# ST-241: let a project's external sessions record results, and nothing else

**Status: contract to sign by the pilot. No code before.** Zone Full (authorization, presence). Rows: `docs/contract/ST-241.md`.

## Need

I ask an agent for something in a chat Anvil did not start. When it is ready, Anvil should tell me. Since ST-224 only I or a session proven by its token may record a result, so today nobody can. I want to give that right to the sessions of one project, take it back when I want, and know who wrote what.

The pilot's requirements (2026-12-22):

- P1 the right covers one project and the actions explicitly granted;
- P2 tokens can be revoked, and a write can be traced to who made it;
- P3 dropping the identity gains no right;
- P4 the right extends to none of the terminal's other rights.

Vocabulary: an **external session** is an agent session Anvil did not start. An **enrolment** is the right the pilot gives it: a name, a project, the actions granted and a token.

## What exists and is reused

| Mechanism | Today | Here |
|---|---|---|
| `ANVIL_SESSION`, `ANVIL_SESSION_TOKEN` | the name and proof of a session Anvil starts | the same two variables, naming an enrolment |
| `random_hex`, `token_digest`, `identify` | the store keeps the digest only, never the token | same |
| private settings file (`private_write`, mode 0600) | passed with `claude --settings <file>` | same, holding the identity only |
| the check at dispatch (`confined`) | a proven session meets its role card, on the command line and over MCP | the same place checks the enrolment's list |
| `pilot_only` and the presence window | every pilot gesture | enrol and revoke |

**Not reused: the role cards.** A card is compiled in, holds for every project, and has a digest that makes a session stale at each change. An enrolment holds the list the pilot granted, so a later release cannot widen it.

**Not reused: the session record.** An enrolment is not a process: as a session it would count in the caps, show on Work and be reconciled.

## How it goes

1. In Settings > Agents, I choose a project, give a name ("chat"), see the three actions granted, and confirm with the presence window open.
2. Anvil writes a private file and shows the command to copy: `claude --settings <file>`. The token is never displayed.
3. A session started with that file, on the command line or over MCP, records and delivers results of that project. Needs you says "chat, project bulq".
4. "Revoke": from the next call on, every session that keeps this identity is refused everything. One that drops it is a terminal again, as today.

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

A correction does not erase the first author from the store file, which only adds writes. But no action shows that history: today it is read by opening the file. So a result is corrected only by who delivered it, who asked for it, or you (RG-241-8), and the page shows both the asker and the last deliverer.

## Dropping the identity (P3), and the limit

- **On the granted actions, P3 holds.** Without the token, `await` and `deliver` are refused (ST-224).
- **On the rest, P3 and P4 pull apart.** Any program under your Unix user is `local` today: it may start or stop sessions, read and write the shared memory, run `law.verify`. An enrolled session is refused all that (P4). If it drops its identity, it is `local` again and has it back. It gains nothing it did not have before being enrolled, but it does have more than with its name.

| Choice for an enrolled session, outside its list | P3 | P4 |
|---|---|---|
| **A. Refused** | not met outside the list, as today | met |
| B. Treated as the terminal | met | not met: the enrolled session keeps every right of the terminal |
| C. A, and `local` loses its writes | met | met, but your own terminal loses them too |

**Recommendation: A now, C as its own item.** B makes the enrolment meaningless. C is what closes the gap for good; ST-240 does it for one action (`agents.chantier.end`). It touches dozens of write actions, some of them already yours alone, so it needs its own list and your choices.

What A costs: a session that also uses memory or `law.*` through Anvil cannot do so with this identity. The refusal says which actions it holds, not how to drop the identity.

## Rules

- **RG-241-1 Enrol.** The pilot only, presence window open. `project` registered; `name` `[a-z0-9-]`, 1 to 32, unique among the project's enrolments not revoked. It grants exactly three actions, shown before the confirmation and stored with the enrolment: `agents.result.await`, `agents.result.deliver`, `agents.result.list`. A later release that offers more does not widen an existing enrolment.
- **RG-241-2 Identity.** Id `ext-<16 hex>`, token `ext-<64 hex>`, both random. The store keeps the digest. The answer gives the path of the file, never the token.
- **RG-241-3 File.** `<data>/external/<id>/settings.json`, mode 0600 in a 0700 directory: `ANVIL_SESSION`, `ANVIL_SESSION_TOKEN`, and `ANVIL_STORE` when Anvil does not use its default store. Nothing else: no permission, no tool server. When it cannot be written, no enrolment is recorded.
- **RG-241-4 Check.** On the command line and over MCP, a caller whose **name or token** begins with `ext-` must match an enrolment, not revoked, of the store that is open; else `identity_mismatch` on every action. **It is never taken for a terminal**: not with another store, a backup, an unreadable record, nor a token under another name. Then the action must be in its list, else `external_forbidden`. Both checks come before the input is read and before anything is shown or marked as read.
- **RG-241-5 Revoke.** The pilot only, no confirmation beyond the window. The record stays, with `revoked_at`. The file is deleted; if it cannot be, the enrolment is revoked all the same and the answer says so. No undo: enrol again.
- **RG-241-6 Project.** Every call works in the enrolment's project; another one named is `result_invalid`. The project removed: `project_required`, on every call.
- **RG-241-7 Author.** `asked_by`, `ready_by` = `external:<id>`. `asked_from`, `ready_from` = the declared conversation, read from the environment by Anvil, `[A-Za-z0-9-]` up to 64, else empty. The page writes "chat (project bulq), enrolled" and "says it is conversation 1a2b…".
- **RG-241-8 Correction.** A request is reworded by who recorded it. A result already delivered is replaced by who delivered it or who asked for it. The pilot may do both, but no page offers it yet. When both are gone, the way out is to close the result and use a new key. What changes nothing today still changes nothing, whoever sends it.
- **RG-241-9 List.** Like every read: open to the pilot, a terminal and the page, refused to an enrolled or started session. It gives no digest and no token. Over MCP, an enrolled session sees its three actions; a wrong or revoked one sees none.
- **RG-241-10 HTTP.** The server uses neither variable, even when it is started from an enrolled shell.
- **RG-241-11 Other commands.** A command that is not an action (`calendar`, `sandbox`, `serve`) refuses a caller whose name or token begins with `ext-`.

## Acceptance

| | Given | When | Then |
|---|---|---|---|
| AC-1 | `chat` enrolled for `p` | await, then deliver on the command line with its file | ready, `ready_by` `external:<id>`; nothing else in the store changed |
| AC-2 | the same | each other action of the catalogue, on the command line and over MCP, with an empty input; each command of RG-241-11 | refused with `external_forbidden`, or `pilot_only` for the pilot's; nothing written, no signal shown nor marked |
| AC-3 | the same | name dropped; token dropped; wrong token; made-up name; page headers over HTTP; MCP without a name | await and deliver refused, nothing written |
| AC-4 | `chat` of `p` | names project `q`; `p` removed | `result_invalid`; `project_required` |
| AC-5 | `chat` revoked; or another store (new, or a backup of before); or its record unreadable | its name and token; its name alone; its token alone; its token under another name | `identity_mismatch` on every action, one open to a terminal included; MCP lists nothing |
| AC-6 | the directory cannot be written | enrol | an error, no enrolment |
| AC-7 | a session, a terminal, an enrolled session | enrol, revoke | `pilot_only` |
| AC-8 | the server started from an enrolled shell; `agents` turned off | a read by the page; any action by `chat` | as without the variables; still refused |
| AC-9 | `a` asked, `b` delivered, `c` of the same project | `c` rewords or replaces; `a` replaces | `result_not_yours`; accepted |
| AC-10 | the conversation variable absent, too long, or with a line break | await | recorded with an empty conversation |
| AC-11 | enrol, list, revoke | read every answer, log line and stored field | the token is in none of them |

## What stays unprotected

- A program under your Unix user can read the file, or edit the store directly. Only another Unix user or a sandbox that blocks reads stops it.
- An enrolled session can announce a false result. The page still says "neither checked nor approved".
- A token has no end date: it holds until you revoke it.
- **HTTP.** A program that sends the page's headers has the rights of a terminal there, whatever its identity. The server does not look at it.
- **Commands that are not actions**: `anvil calendar connect` and `disconnect`, `anvil sandbox init`, `anvil serve` do not pass the check at dispatch. Refusing them to an enrolled session is easy (RG-241-11) but stops only one that keeps its identity.
- The token is in the environment of every process the session starts: `env` prints it in the conversation.
- Restoring a backup made before a revocation revives the token. Removing a project then creating one of the same name revives its enrolments. Revoke again.

## To check on a real session before the code is declared done

Not tried: that `claude --settings` adds these variables to your usual settings without replacing them, passes them to subagents and tool servers, and keeps them when a conversation is resumed; that a tool server started earlier gives the right conversation. The README tells people to set `ANVIL_SESSION` on the tool server: that name would replace the enrolment's. RG-241-4 then refuses the call (the token says it is an enrolment) and the README entry is corrected. If tool servers do not work, the enrolment serves the command line only, and the page says so.

## Decisions asked

- **D-1** Several named enrolments per project, the conversation recorded as declared (recommended), or one token per session only?
- **D-2** Outside its list, an enrolled session is refused (A, recommended), with "`local` loses its writes" as a separate item?
- **D-3** A result is corrected only by who delivered it, who asked for it, or you (recommended)? Without it, any enrolment of the project can replace another's result.
- **D-4** The rows of `docs/contract/ST-241.md`.

## Tasks, once signed

- T-1 rules and record (pure): the enrolment, its checks, RG-241-8. Red tests first.
- T-2 enrol, revoke, list, the file, the check at dispatch. Red tests: AC-1 to AC-11 through the real binary.
- T-3 Settings > Agents and the words of Needs you (with the UX stream).
- T-4 the live check above, then the user guide.
