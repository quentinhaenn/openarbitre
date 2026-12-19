# C · Framing 8 — Contracts C needs from A, B and the engine

[Breakdown](07-breakdown.md) · [Review answers](09-review-answers.md) · Read on 2026-12-19 against A `c3a773aa` (revision 3.3 plus the pilot's A × B arbitrations), B `ace8d53a` (revision 2.3) and the A × B review `766f543f`, after `git fetch`: no newer commit on any of the three branches. Code facts are from `main` at `225e5c23`. C presents; A owns work, sessions and laws; B owns reports, decisions and evidence; the existing engine owns knowledge. This table replaces the round-1 lists "Contracts needed from A / from B" of [03](03-requirements.md).

**Availability.** *code*: exists in `crates/`. *A:id*, *B:id*: in a validated framing, not built. *asked by C only*: in neither A, B nor the A × B review. *contradicted*: A or B says something else.

## From A

| Id | Data or action C consumes | Consumer | Availability | Degraded behaviour C shows | Open question |
|---|---|---|---|---|---|
| A-C1 Attention | Per work item: `blocking {condition, owner, since, detail}`, `last_transition`, `attempt`, `actions [{action, label, expects {rev, digest?}}]`, `other_actions`; the global `unrouted` list. C **derives** asks from them (pure `needs.ts`); no ask entity, no `critical` from A. | Needs you | A:RA-C1, RA-W2, RA-Q2. C's round-1 ask list is **contradicted** in shape. | An ask whose condition has no detail reads "no reason given". C never invents a kind or a criticality it cannot derive. | Does A accept that C derives asks, with the derivation rules written in C.2's specs and reviewed by A? Agent questions and permission prompts stay on the existing gestures (`agents.reply`): C shows them as asks from that source. |
| A-C2 Session lifecycle | Stored `reserved`, `running`, `ended` (`stopped`, `not_found`), `lost`, `released`; observed `active`, `waiting_permission`, `inactive`, `unknown`; `attempt`, fencing; conditions `observation_unavailable`, `launch_refused` (transient or terminal), `no_live_session`, `limit_until`; the age of the last sign. | Work, work item, Needs you | A:RA-S1–S5 (S-A2). C's round-1 words `waiting_peer`, `silent`, `failed` are **contradicted**: A has none and no silence threshold (INV-A5: silence changes nothing). | C shows A's words only. Silence is an age ("last sign 14 min ago"), never a state. | Should a long silence raise an ask? A says silence changes nothing; C proposes none in the MVP. |
| A-C3 Transitions and refusals | `last_transition {rev, kind, phase, by, at}`; stable refusal ids with a message | Frame status, refused actions | A:RA-C1, §2 "Refusal" | Kind and phase without "from → to". A refusal shows its id and message and the current state. | None: C drops "from → to". |
| A-C4 Law status v2 | Diagnostics `{file, range {start, end?}, code, severity, source, message}`; verdicts keyed by `head, law_hash, spec_hash, stale`; `gates`; `explored` / `not_explored`; A's four guarantee words (test passed, rule exercised, model checked, proof) | Laws (reader, editor, Bench) | A:RA-G3, G6–G9 (S-A5 PR 1). Today: line and column only, verdict as a string. `\resolve`, `\checks`, `\example` are read by C from the `.spec` text (pure `specRead.ts`). | Diagnostics on a line without a range; verdict as text with its age. | Who serves the base revision of the source text (git blob id)? Needed by A-C5b. |
| A-C5a `law.check` | Diagnostics for proposed text, nothing written | Law editor | **Nobody**: not in code, not in A or B. `law.compile --check` compiles files on disk only. | No live diagnostics: the editor marks them "stale until checked" and Check is disabled with that reason. | **Owner.** Recommendation: A (the compiler is A's), a read-only action, no presence needed (C-AR-10). |
| A-C5b `law.save` | `{repo, worktree, path, base_revision, text}` → saved revision or `conflict {theirs}`; refuses `main`; pilot-only; checks the story lock (RA-G5) | Law editor | **Contradicted**: A04 §6 says saving is "C's flow through existing file writes"; no such write action exists in the registry. | The editor stays read-only: "Saving needs an engine action that does not exist yet". | **Owner, story and zone.** A pilot-only write is an authorization change, so a full cycle. Recommendation: A owns the action (writes, base revision, conflict, lock, `main` protection) in S-A5 or a dedicated integration task; C owns the draft, the three-way view and the interaction. Also: relation to `law_locked` and `law_changed_since_plan`. |
| A-C5c Law lock | Lock holder of a story's skeleton | Law editor | Code reads `state.json` (`law.rs:385-395`); S-A4 moves it to the store (`story_lock`) | Holder "unknown" and the editor read-only. | None, if S-A4 serves it in the read. |
| A-C6 Clarification routing | `delivery {work item, delivered_to, attempt, tries, last_error, at}`; conditions `request_open`, `delivery_failed`; `unrouted` | Review, Needs you | A:RA-Q1–Q2 (S-A6); state and answer come from B | "No agent to answer: answer yourself" when unrouted. | Read through `chantier.show` only, or a read per request? |
| A-C7 Rule evaluation (optional) | Evaluate one rule on explicit inputs, current and proposed | Bench | Asked by C only | "Not evaluable" with the declared examples only (RC-B2). | None: stays optional. |
| A-C9 PR status | State, conflicts, checks (each with its head), review state | Work › Pull requests | Code: `prs.list`, `prs.refresh`, `prs.version`; no queue position | No queue column. A check without its head reads "head unknown", never "pass". | None. |
| A-C10 Session streams | Terminal stream, thread messages, send | Work item tabs | Code: `agents.session.*`, xterm | Terminal "not attached" with the reason. | None. |
| A-X1 Work-item actions | `actions` and `other_actions` (stop, declare lost, declare ended, reconcile, resume with `rev`) | Every action button | A:RA-C1–C2 (S-A1 to S-A3) | A disabled action gives its reason; `rev_stale` shows the current state. C keeps no client-side action list. | None. |
| A-X2 Cycle documents | Sheet, devil's advocate, review documents as store revisions (`cycle_doc_revision`, digest, author, time) | Knowledge, work item, Grounds | A:RA-K2, RA-B4 (S-A4); code today: `agents.story.documents` (ST-88, repo stories, plain text) | Git file text labelled "from the repository, not the store"; history "not readable yet". | Names and shape of the read action after S-A4 (ST-197 is moving the same files). |
| A-X3 Patch changed | `pr_patch_changed`, commits since the validated head with their session, `rebind(rev, head)` | Work item frame | A:RA-T7 (S-A1) | "PR changed since you validated it" without the patch difference. | None: A serves data, C lays it out. |
| A-X4 Guarantees and gates | `gates [{phase, check, kind enforced / warning / convention, result, revision}]` | Frame, merge line | A:RA-G6, RA-G9 (S-A5) | "Convention" and "enforced by Anvil" kept apart; a result from another head reads "not run on this head". | None. |

## From B and from A × B

| Id | Data or action C consumes | Consumer | Availability | Degraded behaviour C shows | Open question |
|---|---|---|---|---|---|
| B-C1 Fixtures | Six JSON report examples, two on one comparison | All review work before B.3 | B04 "Outputs for C", promised in B.1's first PR; not on a branch yet | C's own labelled copies. | They must land before C.3 starts its tests. |
| B-C2 Excerpt text | Text of each evidence range with context, both sides; full file and raw diff by ref | Excerpts at three depths | B:RB-E3–E4 (refs); no `diff.excerpt` action | "Excerpt unavailable: open the file" with the ref. | Does the report carry the text, or does C read git by ref? |
| B-C3 Display order | Stable order of decisions | Report body | Not in B | C sorts by importance then first fragment, documented as C's rule. | None if B agrees. |
| B-C4 Statements | `before`, `after`, `rationale`, `risks` with basis (`observed, executed, declared, confirmed, inferred`, `unknown`); `questions` | Registers, generic renderer | B:RB-D2; `questions` are plain strings | Questions shown in the unknown register. | Make `questions` statements with basis `unknown`? |
| B-C5 Behaviour rows (optional) | `situations [{inputs, before, after, basis}]` | Bench of a decision | Asked by C only | "No behaviour example" (RC-B4). | None: optional. |
| B-C6 Presented snapshot | What was shown at a verdict | "What changed since your …" | B:RB-V6, RB-L1 | "Previous version not kept". | None. |
| B-C7 Freshness | A version or change signal C can poll | Refresh, snooze wake | B04 events have no consumer (DA-AB06): "C refreshes" | Manual refresh, the age of the report shown. Snooze wakes on a changed version found at refresh. | Is there a version read for reports, like `prs.version`? |
| B-X1 Outstanding rejections | `outstanding_rejections(pr)` → `known([{carrier, rejected, state current/stale/withdrawn/inherited, review {actor, at, reason, revision}}])` or `unknown(reason)` | Review header, work item, Needs you | B:RB-L6–L7; A consumes it at read time (RA-Q5, RA-B1) | `unknown`: "Cannot read your refusals: merge blocked", never "no refusal". | None. |
| B-X2 Verdict payload | Decision id, review revision, PR head shown; refused when stale | Verdict controls | B:RB-L1, RB-L5 | Refusal shows what changed and offers a refresh. | None. |
| B-X3 Acknowledge | `acknowledged` on a withdrawn decision's rejection | Review | B:RB-L1, RB-L6 | — | None. |
| B-X4 Request on an unexplained fragment | Ask for an explanation or a revert on lines attached to no decision; its target and routing | Review (unexplained changes) | **Nobody**: B's clarification carries a decision (RB-L3); A routes B's open requests (RA-Q1) | Lines listed with "Examine" only; the ask buttons say "not available yet". | **A × B × C review**: does B accept a fragment-level request, and how is "revert this line" expressed when a rejection never relaunches an agent (Q-B5)? |
| AB-X1 Merge verdict | `merge_verdict(pr, head)`: A's cycle gate plus B's dimensions, strictest wins, with which refusals allow an override | Merge line, gate panel | A:RA-T7, RA-B5; B:RB-L8; matrix in the A × B review. Not a read action yet (only inside `prs.merge`) | "Merge state unreadable": merge controls off. | Is `merge_verdict` a pilot-readable action? |
| AB-X2 Execution revision | Each guarantee with its head, law hash, spec hash; a result from another head counts `not_run` | Checks line, hallmarks | A:RA-G2–G3; B:RB-G1 | "Not run on head <h>". | None. After a main merge with an identical patch, B keeps the verdict and A requires the checks to run again: C shows both at once (C-X06). |

## From the existing engine (Knowledge)

| Id | Data or action C consumes | Consumer | Availability | Degraded behaviour C shows | Open question |
|---|---|---|---|---|---|
| K-1 Graph read | `anvil.kg.search` (node statements, paged), `kg.read` (hops 1–3), `kg.lineage`, `kg.question.*` | Knowledge › Graph | Code, shipped in the UI (ST-175, #437, #440) | — | None. |
| K-2 Graph provenance | `at` and `revision` per node in `kg.read` (stored, not exposed); the relation name on each neighbour | Knowledge Inspect | Stored in the model (`kg-model.md` §5); not in `kg.read`'s output | "Time and revision: stored, not exposed yet"; neighbours by hop without the relation word. | Small read change in the engine: who owns it (no stream owns `kg`)? |
| K-3 Documents list and read | List and read product documents, decision records and diagram files (text and committed images) at a revision | Knowledge › Documents, Decisions, Diagrams | **Absent** as an action. `anvil_diff::checkout::blob_at` exists as a library function. Cycle documents only via A-X2 / ST-88. | Knowledge shows cycle documents and the graph only; other documents "not readable in Anvil yet". | **Owner and action.** Recommendation: one read-only engine action over a declared repository and a path list, owned with A's S-A4 document reads so documents have one reader. |
| K-4 Document full-text search | Search the text of documents, laws and decision records | Knowledge search | Absent: `TextIndex` serves the graph only | Search covers graph statements and document titles and headings (client side), and says so. | After the MVP unless K-3's owner adds it cheaply. |
| K-5 Story, document and decision references | `story:`, `doc:` reference kinds in the graph | Relations | Absent (`refs.rs` has `sym:`, `file:`, `repo:`, `slot:`, `spec:`, `project:`) | Relations come from links written in documents, rule ids and `\checks`, each labelled with its source. | Out of the MVP (no relation reconstruction). |
| K-6 Diagrams | Committed pre-rendered images with their PlantUML source | Knowledge › Diagrams | Repository: 20 `.puml` with committed PNGs; no renderer in Anvil, no Mermaid | Image and source side by side; no generation. | None for the MVP. |

## Owned by C (no producer)

| Id | Item | Note |
|---|---|---|
| C-O1 | Snooze | C-local state. Wakes when a refresh finds a new version of its object (B-C7, `prs.version`); never hides (RC-W4). |
| C-O2 | Local measures (RC-M) | Descriptive only: the study's comparable time is the external pilot clock of the protocol. See [09](09-review-answers.md), DA-C10. |
| C-O3 | `.spec` reading, `.law` tokenizer, draft reducer, three-way view | Pure modules of C.4. |
| C-O4 | Ask derivation from A's conditions | Pure `needs.ts`, rules reviewed by A (A-C1). |
| C-O5 | Markdown tables, links, images (as data) | Extend `markdown.ts` (C-AR-5b), no dependency. |

## What must be agreed before launch

1. **A-C5a and A-C5b**: the owner, story and zone of `law.check` and `law.save` (A × C). Without them, C.4 ships the reader, the Bench and the editing surface on fixtures, and no save.
2. **B-X4**: whether a request on an unexplained fragment exists, and its target (A × B × C).
3. **K-3**: who serves documents and diagrams at a revision (engine owner; recommended with S-A4).
4. **A-C1**: C derives asks from A's conditions (A reviews the rules).
5. **AB-X1**: `merge_verdict` readable by the UI.
