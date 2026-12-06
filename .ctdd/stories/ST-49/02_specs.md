# Functional specifications: ST-49, Project as a server notion

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/04_plan.md` v4.2 (ST-49 row; rows ST-50, ST-54, ST-55); `.ctdd/stories/ST-41/` (the `project` record, `Scope`), `.ctdd/stories/ST-42/` (RG-ST42-4.1 repository identity, D-5 live bind, A-6 entries are clone paths).
- Code read at `ae8c29c`: `crates/memory/src/{record,ops}.rs` (`Project`, `projects`, `set_project`), `crates/agents/src/{gesture,session}.rs`, `crates/cli/src/wiring/{agents,agents_session,agents_reply,arbitre_memory}.rs`, `crates/core/src/module.rs` (`ModuleStore`), `crates/web/ui/src/`.
- Date: 2026-12-06. Status: DRAFT v2 (folds DA iteration 1, `05_da_review.md`: F-1 to F-5). Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and classification rule were followed. The specs assume ST-42 PR 3 (session binding, canonical repository match) is merged; see A-6.

## Glossary

| Term | Definition |
|---|---|
| project | The declared record `arbitre/project/<name>` (`environment`, `repos`) of ST-41. Unchanged by this story. |
| repository text | The string a request or a session carries for its repository: the `repo` field of a request (as deposited), the `repo` field of a session record (the path it was launched on). |
| same repository | Two repository texts are the same when both are existing directories with the same canonical path (symlinks resolved, trailing slash and relative forms removed), otherwise only when equal as text. No folder-name matching (ST-42 RG-ST42-4.1). |
| owner of a repository text | The one project having a `repos` entry that is the same repository as the text; none when no project does, none when more than one does (ambiguous, never guessed). |
| waiting request | A request (a gesture) whose item is `active` and whose recipient is the pilot. The set "Needs you" shows. |
| basis | How a request got its project: `proven` (its depositor is a launched session proven by token: the project comes from that session's repository) or `declared` (anything weaker: the depositor named a session that exists but is not proven, or wrote a `repo`). |
| bucket | A project, or "no project" (`unassigned`). |
| bound session | A launched, verified session (ST-42): its reads are limited to its own project. |
| critical request | A waiting request for which `is_critical(settings, target, command)` holds: the same rule as `critical` in `agents.gesture.show`. |

## SPEC-US-1: Attribution

#### RG-ST49-1.1 : Owner of a repository text `@Invariant`
- **Ref:** US-1/AC-1.1, 1.3, 1.4, 1.6
- **Formal:** `owner(P, t) = p` iff exactly one `p in P` has an entry `e` with `same(e, t)`; otherwise none. `same` is the identity rule of ST-42 RG-ST42-4.1, injected (the pure rule does no I/O). Empty `t` has no owner.
- **Invariants:** symmetric in the spelling of `t` and of `e` (`/w/r`, `/w/r/` give the same owner); independent of the order of `P`; never uses a folder name; stateless.
- **Errors:** none (a function). An entry or a text that is not a directory matches by exact text only.

#### RG-ST49-1.2 : Project of a session `@Property`
- **Ref:** US-1/AC-1.1
- **Formal:** `project(session) = owner(P, session.repo)` at the time of reading (live bind, ST-42 D-5). The session record is not rewritten.
- **External state:** the declared projects and the session records. **Simulator:** the in-memory store and `SimRepo` (a directory resolver that treats named strings as directories).

#### RG-ST49-1.3 : Project of a request `@Property`
- **Ref:** US-1/AC-1.2, 1.3
- **Formal:** let `g` be a waiting request, `s` the session record named by `g.session` when it exists. First match wins: (a) `g.verified` and `s` exists: `owner(P, s.repo)`, basis `proven`; (b) `s` exists (the depositor claims that session, not proven; this is the case of every report point, which carries a `session` and `chantier` but no `repo` and is never `verified`): `owner(P, s.repo)`, basis `declared`; (c) `g.repo` not empty: `owner(P, g.repo)`, basis `declared`; (d) none. The basis is stated whenever a project is stated. A rule that matches but finds no owner stops there (none), it does not fall through to the next.
- **Notes:** attribution never reads or changes the authorization, the stale flag or the fingerprint of the request; a depositor that claims a session or a repository changes only where its request is listed (INV-ST49-4). The `copy` and the `chantier` are never used.
- **Errors:** a verified request whose session record no longer exists falls to (c), basis `declared`.

#### RG-ST49-1.4 : Partition `@Invariant`
- **Ref:** US-1/AC-1.5; US-2/AC-2.4
- **Formal:** every waiting request and every session record is in exactly one bucket; `sum over buckets of |requests| = |waiting requests|` and the same for sessions.

## SPEC-US-2: The reading `arbitre.project.list`

#### RG-ST49-2.1 : Action and result `@Property`
- **Ref:** US-2/AC-2.1 to 2.5
- **Formal:** foundation action `arbitre.project.list`, read-only, no input, open to every caller (not `pilot_only`), command `arbitre project list`. Result (an `Output` object, fields added later only by add-only amendments):
  - `projects`: list sorted by name of `{name, environment, repos: [text], waiting: int, critical: int, sessions_live: int, requests: [{id, basis, critical}], sessions: [{id}]}`; `requests` sorted by id, `sessions` sorted by id; `waiting = |requests|`, `critical = |{r in requests: r.critical}|`; `sessions_live = |{s: state_now(s).live()}|`, the same state as `agents.session.list`.
  - `unassigned`: the same object without `name`, `environment`, `repos`, present only when it has a request or a session.
  - `reason`: present only when `projects` is empty: `no_project_declared` (the pilot declared none) or `no_project_for_this_repository` (a bound session, RG-ST49-4.1).
- **State required:** projects, gesture items and records, session records, the `critical_targets` setting, the session settings (report age for `state_now`), the clock. **Simulator:** in-memory store with sessions in each state, `SimRepo`, `SimClock`.
- **Cost:** a constant number of store reads (projects, items, gesture records, session records, settings), independent of the number of requests (as RG-ST06-G.2): no read per request.
- **Errors:** `agents` not in the build or disabled: `requests` and `sessions` empty, `projects` still listed; a gesture or session record that does not decode is skipped (never fatal, as `gesture list`); store unreadable: `store_unavailable` (existing id).

#### RG-ST49-2.2 : Counts equal lists `@Invariant`
- **Ref:** US-2/AC-2.3
- **Formal:** for every bucket `waiting = |requests|` and `critical = |critical requests|`; no counter is stored or computed apart from the lists.

#### RG-ST49-2.3 : Read only `@Invariant`
- **Ref:** story business rules
- **Formal:** the action writes nothing (`mutating = false`), whatever the caller.

## SPEC-US-3: The interface

#### RG-ST49-3.1 : The client states nothing `@Invariant`
- **Ref:** US-3/AC-3.1, 3.2, 3.5
- **Formal:** the interface obtains buckets, counts, ids and basis from `arbitre.project.list`; it orders requests by the order of `plan.list` (unchanged) and sessions as `agents.session.list` does, and keeps only the ids the bucket lists. It never reads a path, a repository or a copy name to choose a project. A request in the pilot's list that no bucket lists is shown under no project; an id a bucket lists that the pilot's list does not hold is ignored (the lists are read at slightly different times).
- **Greyed parts:** orchestrator line, "my agent", story progress, "projects that need you now" ranked by high risk stay greyed with their story; a project "needs you now" when `critical > 0` (the only urgency the server states).

## SPEC-US-4: Bound session

#### RG-ST49-4.1 : Reading by a bound session `@Property`
- **Ref:** US-4/AC-4.1 to 4.3
- **Formal:** when the caller is a bound session (ST-42 `proven`): `projects` holds at most its own project (`owner(P, session.repo)`), `unassigned` is absent, `reason = no_project_for_this_repository` when it has none. The row of its own project is the same as the pilot sees. Any other caller (the pilot, an unlaunched session, the CLI) sees everything. The bound project is computed here as `owner(P, proven.repo)` from the `proven` accessor of ST-42; the filter is this action's own, in the same shape as the one ST-42 gives `memory project list`, not a call into it.
- **Exposure (DA F-3):** an unlaunched caller reads all buckets. This adds no new fact: `agents gesture list`, `item list` and `memory project list` are already open to every caller (`CONTRIBUTING.md`: "delivery, not secrecy", accepted risk); the reading adds only counts and the grouping of ids already visible there.

## Matrix of cases

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Session on a project repository | Nominal | session repo `/w/a` | project A has `/w/a` | session listed under A | 1.2 |
| 2 | Proven request | Nominal | verified request, session repo in A | | under A, basis `proven` | 1.3 |
| 3 | Unproven request | Nominal | request `repo=/w/a`, unverified | A has `/w/a` | under A, basis `declared` | 1.3 |
| 4 | Verified but its session is gone | Edge | verified, session record absent, `repo=/w/a` | | under A, basis `declared` | 1.3 |
| 25 | Report point of a launched session | Nominal | `agents.report` point: `session=s1`, no `repo`, `verified=0` | s1 exists on `/w/a`, A has it | under A, basis `declared` | 1.3 (b) |
| 26 | Claimed session that does not exist | Edge | `session=s9` absent, no `repo` | | `unassigned` | 1.3 (d) |
| 27 | Claimed session of another project than the declared `repo` | Edge | `session=s1` (in A), `repo=/w/b` (in B), unverified | | A (the session wins over the declared text) | 1.3 (b) |
| 5 | Repository of no project | Edge | `repo=/w/zzz` | | under `unassigned` | 1.1, 1.4 |
| 6 | Empty repository | Edge | `repo=""` | | under `unassigned` | 1.1 |
| 7 | Two spellings | Edge | `/w/a/` and symlink to `/w/a` | A has `/w/a` | same project | 1.1 |
| 8 | A plain name | Edge | `repo=a`, entry `a` | | matches by exact text; entry `/w/a` does not match `a` (no folder-name matching) | 1.1 |
| 9 | Two projects match | Edge | entries `/w/a` (A) and `/w/a/` (B), request `/w/a` | declared through two spellings | no owner, `unassigned` | 1.1 |
| 10 | Repository moved A to B | Edge | project record edited | open request and session | listed under B at the next reading | 1.2, 1.3 (PROP-1) |
| 11 | Partition | Invariant | any mix | | counts sum to the totals | 1.4 |
| 12 | Critical request | Nominal | target in `critical_targets` | waiting | counted in `critical`, `critical: true` | 2.1 |
| 13 | Done or agent-addressed request | Edge | item `done`, or recipient agent | | not listed, not counted | 2.1 |
| 14 | No project declared | Edge | none declared | requests and sessions exist | `projects: []`, `reason`, all under `unassigned` | 2.1 |
| 15 | Empty project | Edge | project, nothing waiting | | zeros, empty lists, row present | 2.1 |
| 16 | Agents disabled | Error | module off | | projects listed, empty lists | 2.1 |
| 17 | Undecodable record | Error | corrupt gesture record | | skipped, other rows intact | 2.1 |
| 18 | Bound session | Nominal | caller proven, repo in A | A and B declared | only A's row, no `unassigned` | 4.1 |
| 19 | Bound session, no project | Edge | repo of no project | | `projects: []`, `reason` | 4.1 |
| 20 | Unlaunched session | Edge | `ARBITRE_SESSION` unproven | | sees everything, as the pilot (accepted: see RG-ST49-4.1 exposure) | 4.1 |
| 21 | Attribution is display only | Property | unverified request declares A's repo | A | listed under A; `authorize` of it behaves as before | 1.3 (INV-ST49-4) |
| 22 | Read only | Invariant | any call | | no write in the log | 2.3 |
| 23 | Interface filter | Nominal | bucket ids vs `plan.list` | | requests in the pilot's order, count = server count | 3.1 |
| 24 | Id missing from `plan.list` | Edge | bucket lists an id not in `plan.list` | | ignored in the list, still in the server count | 3.1 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-42 PR 3 (`proven`, canonical repository match, bound `project list`) | Internal, code | the identity rule and the bound-session filter are written there and reused, not repeated | Blocking for implementation (A-6) |
| ST-41 `projects` | Internal | declared projects | Met |
| ST-38a session records and `state_now` | Internal | session states, live | Met |
| ST-44 `critical_targets` and `is_critical` | Internal | critical count | Met |
| ST-46 React interface | Internal | screens to wire | Met (merged) |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| CONFLICT-1 | RG-ST49-1.1 vs ST-41 `set_project` | `set_project` compares entries as exact text, so `/w/a` (A) and `/w/a/` (B) can both be declared; they are the same repository | Ambiguity gives no owner (never guessed). Making `project set` compare by canonical path is a follow-up on the ST-41 code (A-8 minor), not this story. |
| CONFLICT-2 | Story AC-1.3 vs "attribution never authorizes" | A depositor can choose where its request is listed by naming a repository | Accepted and visible: `basis: declared` is shown; nothing else depends on the project (INV-ST49-4). |

## Contract changes (foundation amendment, to list in `CONTRIBUTING.md` at implementation)

- Reserved command word `project` (foundation); action `arbitre.project.list` (read only); no new error id; no change to `Item`, `Edge`, `Module`, `Context`, `ModuleStore` or any frozen type; no new record or stored field.
- Glossary entries: owner of a repository, basis, bucket, `unassigned`.
- `arbitre.memory.project.list` and `.set` are unchanged.

## Candidate invariants (C-TDD synthesis)

### @Invariant (stateless, blocking)
- `INV-ST49-1` : `owner` is the same for any spelling of the same repository, any order of the projects, and none when two projects match or none does. Source RG-ST49-1.1.
- `INV-ST49-2` : the buckets partition the waiting requests and the sessions. Source RG-ST49-1.4.
- `INV-ST49-3` : counts equal the lengths and filters of the lists; `arbitre.project.list` writes nothing. Source RG-ST49-2.2, 2.3.
- `INV-ST49-4` : the attribution of a request is never an input of authorization, refusal, answer, stale or fingerprint. Source RG-ST49-1.3.
- `INV-ST49-5` : a bound session's reading contains no other project's name, repository or id. Source RG-ST49-4.1.

### @Property (stateful, needs a simulator)
- `PROP-ST49-1` : moving a repository between projects moves its open requests and sessions at the next reading, with no record rewritten. Simulator: in-memory store, `SimRepo`. Source RG-ST49-1.2, 1.3.
- `PROP-ST49-2` : a verified request follows its session's repository, an unverified one its declared `repo`; both are listed once. Simulator: in-memory store with session records and tokens. Source RG-ST49-1.3.
- `PROP-ST49-3` : the reading costs a constant number of store reads whatever the number of requests. Simulator: counting store. Source RG-ST49-2.1.
