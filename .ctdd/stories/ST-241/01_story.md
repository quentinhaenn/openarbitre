# ST-241: let a project's external sessions record results, and nothing else

**Status: agreed in principle by the pilot on 2026-12-22 (D-1, D-3; D-2 for now, the terminal's rights go to ST-243). Signature suspended on two points: "A restored backup" and "Each way in", below. No code before.** Zone Full (authorization, presence). Rows: `docs/contract/ST-241.md`.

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
4. If I put an old backup back, no revoked access comes back to life, and the page tells me which ones stopped.
5. "Revoke": from the next call on, every session that keeps this identity is refused everything. One that drops it is a terminal again, as today.

## Who made a write (P2)

**The author is the registered access, never a person nor one conversation. Several conversations can share one access, and Anvil cannot tell them apart with certainty.** Two facts, never mixed:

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

## A restored backup

**Today.** `anvil serve` writes one dated copy of the store a day beside it (`<store>.<date>.bak`), and `anvil.store.backup` makes one on demand. There is no restore command: restoring is copying a file by hand. Nothing in the store can tell that it is an old copy, so an access revoked since would live again.

**The mark outside the store exists already: the access's own private file.** Revoking deletes it. So the file has to be there, and be the same one, for the access to hold:

- at enrolment the store records the file's number given by the disk (its inode);
- at every call Anvil checks that the file is there with that number, else it refuses.

| What is put back | A revoked access | An access not revoked |
|---|---|---|
| the store file alone, by hand | refused: its file is gone | still holds |
| the whole Anvil folder (Time Machine, `cp`, archive) | refused: a copied file has another number | **refused too**: every external access is invalidated |
| the backup opened where it lies, or copied elsewhere | refused | in the same folder: still holds; elsewhere: refused |
| the whole disk, from a snapshot | **lives again**: nothing changed for Anvil to see | still holds |

Measured on this Mac (APFS): `cp -Rp`, a clone copy, `ditto`, `tar` and `rsync` each give the copy another number; `mv` keeps it; three files created after a deletion did not reuse it. **A real Time Machine restore was not tried**, nor another disk format. If it kept the numbers, a revoked access would live again: to try before the code is declared done.

**Nothing silent.** Settings > Agents shows each access as active, revoked, or "refused: its file is missing or was replaced. This happens after a restore. Register it again." The refused session gets the same reason.

**What I see and do after a restore that stops every access.** One line at the top of Settings > Agents: "Your Anvil folder was put back from a copy: 3 accesses are refused. Register again the ones you still use." Each has a "Register again" button, which revokes the old one and gives a new file under the same name, with the presence window open. The sessions still running with the old file have to be started again with the new one. What they wrote before stays, under the old access.

**The same idea as ST-243, step 0** (`session_not_here`, #649, waiting for the pilot's go): what belongs to a store lies in its own data folder, looked for there and nowhere else. An access asks one thing more, that its file was not replaced, because an access can be revoked and a session cannot.

| What is put back or opened | Sessions (ST-243, step 0) | Accesses (here) |
|---|---|---|
| a store copied to another folder | not here: neither stopped nor resumed | `external_stale` |
| the store file put back in its folder | still here: Anvil acts on them | hold, the revoked ones excepted |
| a backup opened in the same folder | **still here**: a limit of both; never serve one | the same: what they write goes to the backup |
| the whole folder put back by copy, at the same path | still here | all `external_stale` |
| the whole folder moved to another path | not here | hold: the files moved with it |

ST-243 then adds a review after a restore (its step 5). This check stays: it comes first and is finer.

Rejected: a counter outside the store that invalidates every access when it does not match. It protects no better (a folder put back brings the counter back with it), adds a file to keep in step, and cuts accesses that were never revoked.

## Each way in

What a caller can do with `agents.result.await` and `.deliver`:

| Way in | Without proof | Access registered for the project | Started session | Pilot |
|---|---|---|---|---|
| Command line | `identity_mismatch` | allowed, in its project | refused by its role card | has no proof there: `identity_mismatch` |
| MCP | the same | allowed, in its project | the same | the same |
| HTTP, no `Origin`, or one that is not the page's | 403 | 403 | 403 | 403 |
| HTTP, the page's `Origin` only | `principal_forbidden` | the same | the same | the same |
| HTTP, all the page's headers, no secret or a wrong one | `identity_mismatch` | the same: HTTP does not look at the identity | the same | the same |
| HTTP, the page's headers and the secret of the open window | cannot have it without Touch ID, or without reading the page's memory | the same | the same | **allowed** |
| HTTP, `/api/pilot/` | `not_pilot_action` | the same | the same | the same |

So no write of a result passes over HTTP without the secret. The six refused HTTP cases have a test on a real throwaway server in #634 (`no_entrance_lets_an_unproven_caller_write_a_result`), which passes on `55a4cb5e` (2026-12-22). With the refusal removed, the same test fails: the page's headers alone then write. That the secret lets you write is read in the code, not tried.

**What HTTP does not isolate**, for an access as for any program of your Unix user:

- **reading**: every read of the page, the results included, needs no proof;
- **the terminal's other writes**: with the page's headers, everything not reserved to you. That is ST-243.

## Rules

- **RG-241-1 Enrol.** The pilot only, presence window open. `project` registered; `name` `[a-z0-9-]`, 1 to 32, unique among the project's enrolments not revoked. It grants exactly three actions, shown before the confirmation and stored with the enrolment: `agents.result.await`, `agents.result.deliver`, `agents.result.list`. A later release that offers more does not widen an existing enrolment.
- **RG-241-2 Identity.** Id `ext-<16 hex>`, token `ext-<64 hex>`, both random. The store keeps the digest and the file's number. The answer gives the path of the file, never the token.
- **RG-241-3 File.** `<data>/external/<id>/settings.json`, mode 0600 in a 0700 directory: `ANVIL_SESSION`, `ANVIL_SESSION_TOKEN`, and `ANVIL_STORE` when Anvil does not use its default store. Nothing else: no permission, no tool server. When it cannot be written, no enrolment is recorded.
- **RG-241-4 Check.** On the command line and over MCP, a caller whose **name or token** begins with `ext-` must match an enrolment, not revoked, of the store that is open; else `identity_mismatch` on every action. **It is never taken for a terminal**: not with another store, a backup, an unreadable record, nor a token under another name. The access's file must be there with the recorded number, else `external_stale`. Then the action must be in its list, else `external_forbidden`. These checks come before the input is read and before anything is shown or marked as read.
- **RG-241-5 Revoke.** The pilot only, no confirmation beyond the window. The file is deleted first, then `revoked_at` is written; the record stays. If the file cannot be deleted, the enrolment is revoked all the same, and the answer and the page say to delete it by hand: until then a restored store would accept it. No undo: enrol again.
- **RG-241-6 Project.** Every call works in the enrolment's project; another one named is `result_invalid`. The project removed: `project_required`, on every call.
- **RG-241-7 Author.** `asked_by`, `ready_by` = `external:<id>`. `asked_from`, `ready_from` = the declared conversation, read from the environment by Anvil, `[A-Za-z0-9-]` up to 64, else empty. The page writes "by the access chat (project bulq)", "several conversations may share it", and "says it is conversation 1a2b…".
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
| AC-12 | `chat` revoked, then the store file of before put back; the whole folder put back by copy | any action with its token; the list | `external_stale`; state `stale`, with the reason |
| AC-13 | not revoked, the store file of before put back | await | accepted |
| AC-11 | enrol, list, revoke | read every answer, log line and stored field | the token is in none of them |

## What stays unprotected

- A program under your Unix user can read the file, or edit the store directly. Only another Unix user or a sandbox that blocks reads stops it.
- An enrolled session can announce a false result. The page still says "neither checked nor approved".
- A token has no end date: it holds until you revoke it.
- **HTTP.** A program that sends the page's headers has the rights of a terminal there, whatever its identity. The server does not look at it.
- **Commands that are not actions**: `anvil calendar connect` and `disconnect`, `anvil sandbox init`, `anvil serve` do not pass the check at dispatch. Refusing them to an enrolled session is easy (RG-241-11) but stops only one that keeps its identity.
- The token is in the environment of every process the session starts: `env` prints it in the conversation.
- A whole disk put back as it was (a volume snapshot) revives an access revoked since: see "A restored backup". Removing a project then creating one of the same name gives it back its accesses.

## To check on a real session before the code is declared done

Not tried: that `claude --settings` adds these variables to your usual settings without replacing them, passes them to subagents and tool servers, and keeps them when a conversation is resumed; that a tool server started earlier gives the right conversation. The README tells people to set `ANVIL_SESSION` on the tool server: that name would replace the enrolment's. RG-241-4 then refuses the call (the token says it is an enrolment) and the README entry is corrected. If tool servers do not work, the enrolment serves the command line only, and the page says so.

## Decisions

- **D-1 yes**: several named accesses per project, each revoked on its own.
- **D-2 for now**: outside its list an access is refused; the terminal's historical rights stay. ST-243 (one authorisation model for the command line, MCP and HTTP) takes them.
- **D-3 yes**, with the author stated as the registered access.
- **D-4, to sign**: `docs/contract/ST-241.md`, with "A restored backup" and "Each way in".

## Tasks, once signed

- T-1 rules and record (pure): the enrolment, its checks, RG-241-8. Red tests first.
- T-2 enrol, revoke, list, the file, the check at dispatch. Red tests: AC-1 to AC-13 through the real binary.
- T-3 Settings > Agents and the words of Needs you (with the UX stream).
- T-4 the live check above, then the user guide.
