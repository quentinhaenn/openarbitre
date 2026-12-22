# ST-224: what to do about a session that drops its identity

**Status: recommendation accepted by the pilot on 2026-12-22, in two steps.** The refusal is in ST-224. The enrolment is ST-241, whose contract the pilot signs before any code. This document is kept as it was put to him, with these corrections found by a later reading:

- `local` can also reopen a result the pilot closed, by delivering another content.
- "Start any session" is too wide: story draft and inbox triage starts are `pilot_only`. `stopped_by: pilot` is written for the command line and HTTP; a nameless MCP server writes `system`.
- After the refusal alone, **nobody** can record a result, not only agents: the page lists and closes, and your terminal is refused.
- An enrolled session limited to three actions is refused every other Anvil action it uses today as `local`. ST-241 deals with it.

Read in code on branch `story/st-224-awaited-results` (eeaa57d0). Nothing was run. *(inferred)* marks what I deduced rather than read. Short paths: `wiring/`, `serve/`, `mcp/` are under `crates/cli/src/`.

## 1. What a dropped identity can do today

**How identity works.** A session Anvil starts gets `ANVIL_SESSION` (its name) and `ANVIL_SESSION_TOKEN` (its proof) in two private files (`wiring/agents_session.rs:911-942`, mode 0600 at `:854`). The store keeps only the token's digest (`:1466`).

- Name and right token: **proven**. Name with a wrong or missing token: refused, `identity_mismatch` (`crates/agents/src/session.rs:237-242`).
- No name on the command line: `LocalCli`, the same as your terminal (`crates/cli/src/call.rs:25-33`). A made-up name is accepted as "not started" and is not checked against any card (`session.rs:239`, `dispatch.rs:173-186`).
- So the drop is one variable: `env -u ANVIL_SESSION anvil ...`. Removing only the token does not work.
- A stopped session's token still works while its record exists (`agents_session.rs:728-732`).
- The HTTP server never reads these variables (`call.rs:60`). A request carrying the page's headers, which any program can forge, is `LocalCli`; without them it can only read (`serve/expose.rs:50-63`).

| Action | Proven session (started by Anvil) | Dropped: command line, or HTTP with forged headers | Dropped: MCP server without a name | You, presence open |
|---|---|---|---|---|
| `result.await`, `result.deliver` | **Refused** by its role card (`dispatch.rs:201`); if a card allowed it, own project only (`agents_result.rs:180-187`) | **Allowed, any project**, author `local` (`:241-245`) | Same as command line | Allowed, author `pilot` |
| `result.list` | Refused by its card | Every project | Every project | Every project |
| `result.close`, other `pilot_only` | Refused | Refused (`crates/core/src/module.rs:227`, `serve/routes.rs:344`) | Refused (`mcp/call.rs:148`) | Allowed |
| Start, resume or stop a session | Card; stop and resume only in its own work item (`agents_session.rs:1822`, `agents_wake.rs:319`) | **Any**; a launch also passes the "only the pilot launches" quota stop (`agents_session.rs:1174-1184`) | Any, but the quota stop holds | Any |
| Shared memory | Own project; "My agent" reads all (`crates/memory/src/kg/reach.rs:24,45`, `agents_session.rs:757`) | **All projects, read and write** (`reach.rs:23,44`) | None (`reach.rs:25,48`) | All |
| `law.verify` (runs tests) | Own copy (`wiring/repo.rs:131`) | **Any directory** on the command line (`repo.rs:115`); over HTTP, declared repositories (`routes.rs:368`) | Declared repositories | Declared repositories |

**Dropping identity gains rights.** The role card is a rule for a session that says who it is, not a barrier. A session stopped by a dropped caller is even recorded `stopped_by: pilot` (`agents_session.rs:1852`).

**On results, `local` can also overwrite.** A `deliver` replaces another author's result, and an `await` replaces the wording and author of an open request. Neither checks who wrote the first one (`crates/agents/src/result.rs:94-98, 102-121`).

**What presence proves.** Someone used Touch ID in Anvil's page, and the call holds that window's secret (`serve/routes.rs:470`). It does not prove you read the text: one touch opens a window, 15 minutes by default, that later pilot actions share (`crates/core/src/presence.rs:8`); closing a result asks for nothing more.

## 2. The threat

- **A careless or mistaken agent** runs the command without its variables, uses the wrong project, or announces too early. Option B stops the first two; none of them stops the third.
- **A hostile process under your Unix user** can read the token files and edit the SQLite file directly, including `asked_by`, token digests and the enrolled Touch ID keys *(the edits are inferred: these are ordinary records, `serve/presence.rs:277`, and I found no signature on them)*. **No option below stops it.** That needs another Unix user or a sandbox that also blocks reads. The project already accepts this limit (`.ctdd/stories/ST-38a/01_story.md:63`).

A false result wastes your attention but approves nothing (contract, "declaration of availability").

## 3. Options

**A. Change nothing; the store says "not verified".**
- Prevents: a `local` entry passing for yours or a proven session's; the page already says so (`crates/web/ui/src/results.ts:23`).
- Does not prevent: the write, the overwrite, or filling a project's 20 places.
- Main flaw: Anvil's own sessions are refused by their cards and external ones have no token, so **every agent entry would read "not verified"**. The label cannot separate a normal session from one that dropped its identity.
- Cost: none. Your day: no gesture, but you judge every entry yourself.

**B. A token per project for external sessions; no proof, no write.** You enrol a project once, with Touch ID. Anvil writes a private settings file holding a name and a token, and external sessions start with `claude --settings <file>`, as Anvil's own do (`crates/agents/src/adapters/claude_code.rs:118`). `await` and `deliver` refuse any caller that is neither proven nor you.
- Prevents: a dropped identity writing a result, through any of the three entrances, since all reach one function (`agents_result.rs:169`). Also a write in the wrong project. A card limited to await, deliver and list holds the enrolled session to those three.
- Does not prevent: an agent deliberately reading the token file; a false result from an enrolled session; one session of a project overwriting another's. The author reads `external:<project>`, not which session.
- Cost: **M**, full cycle (authorization). `agents_session.rs`, `agents_result.rs`, `card.rs`, `refusal.rs`, one new file for enrol and revoke, a Settings control, `results.ts`, the signed contract and scenario S-8. The refusal alone is **S**.
- Your day: one gesture per project, then none. Your own terminal is refused too, and the page has no form to record a request today.
- One token per session instead would name the session, at one gesture each time, and is no stronger against a drop.

**C. You confirm each `await` with Touch ID.**
- Prevents: a request you never made. It is the only option that shows *you* asked.
- Does not prevent: a false or overwriting `deliver` on a confirmed request.
- Cost: **M**. A pending state, a page control, the contract. Confirming only a session's first `await` needs B first, to know the session.
- Your day: one more gesture per request, while you are at the Mac. A forgotten one means the result is not announced, the failure ST-224 exists to fix.

**D. Unproven writes wait apart until you accept them.**
- Prevents: an unproven write changing a real result or using its places.
- Does not prevent: noise in the waiting area, which needs its own limit.
- Cost: **M to L**. A second record, accept and reject actions, a second list, the contract.
- Your day: without B, every external result lands there, so you sort all of them and the notice comes late.

## 4. Recommendation: B, one token per project

It is the only option where dropping identity **loses** the right to write instead of gaining it, and it asks nothing of you after enrolment. A cannot tell good from bad, C leaves deliveries open, and D turns each notice into a task.

Order: put the refusal in ST-224 before it merges, which is safe but leaves the feature unused by agents; then deliver enrolment, which opens it.

**Decision asked.** Do you accept that `agents.result.await` and `agents.result.deliver` refuse every caller that is neither you (presence open) nor proven, and that you enrol each project once with Touch ID so its external sessions can write there? This changes the signed contract row that lets `local` write.

**What stays unprotected**
- A hostile process under your Unix user (section 2).
- A false or premature result from an enrolled session.
- **Every other right of `local`** in the table: starting or stopping sessions, all shared memory, `law.verify` anywhere. Your condition "no other right" for external agents is an instruction today, not a check. B enforces it only while the session keeps its token. Closing this is a separate, larger decision, because your own terminal uses the same rights.
