# C · Framing 8 — Contracts C needs from A, B and the engine

[Breakdown](07-breakdown.md) · Review answers · Read on 2026-12-19 against **A 3.4 `a14819f2` and B 2.4 `cb9acab5`, both merged on `main`**, and the orchestrator's PR #487 at `e3b80dce` (A × B × C review concluded favourable on C `f2fb768f`) ([contracts index](../contracts.md), [A × B × C review](../cross-review-abc.md), [scenarios S1–S5](../scenarios/README.md), the pilot's decisions XR-01, XR-09, XR-10). Code facts are from `main` at `225e5c23`. C presents; A owns work, sessions and laws; B owns reports, decisions, evidence and review actions; the existing memory module owns knowledge. Each contract is defined once, in the source named here; C quotes the signature and does not redefine it.

**Availability.** *code*: exists in `crates/`. *A:id*, *B:id*: in a merged framing, delivered by the story named, not built yet. *to arbitrate*: no source; the owner of the decision is named.

## From A (A 3.4)

| Id | Contract (source) | Consumer | Availability | Degraded behaviour C shows | Open |
|---|---|---|---|---|---|
| A-C1 Conditions | Needs you = A's conditions, banded by their owner (pilot-owned under Yours, RC-W9) ∪ B's `review_summary(pr)` (RB-L9, B-X5), composed and ordered by C (C-O4). Per work item `blocking {condition, owner, since, detail}`, `last_transition {rev, kind, phase, by, at}`, `attempt`; the global `unrouted` list (A 04 §6, RA-C1, RA-W2, RA-Q2) | Needs you, Work | A: S-A3 (view), S-A6 (`unrouted`, request facts) | A condition with no detail reads "no reason given"; C invents no kind | — |
| A-C2 Session lifecycle | Stored `reserved`, `running`, `ended`, `lost`, `released`; observed `active`, `waiting_permission`, `inactive`, `unknown`; `attempt`, fencing; `observation_unavailable`, `launch_refused`, `no_live_session`, `limit_until` (A 03 §5–§6, RA-S1–S5) | Work, Needs you | A: S-A2 | A's words only; silence is an age, never a state (XR-13) | — |
| A-C3 Refusals | Stable refusal ids with a message; `rev_stale` with the current state | Every action | A: S-A1 | The refusal and what changed; a new act is required, nothing retried (XR-14) | — |
| A-C4 `law.status` (RA-G10) | Per domain `law`, `spec`, `locked_by`, `law_hash`, `spec_hash`; per rule `{id, hash, range, resolves: [{term, ids, status: exact \| ambiguous \| missing}], checks, examples: [{mark: in \| out \| probe, subject, value}]}` (RA-G10); diagnostics `{file, range: {start: {line, col}, end?}, code, severity, source, message}` (RA-G7); verdict records `{head, clean, law_hash, spec_hash, stale}` (RA-G3); `gates` (RA-G6); four guarantee words (RA-G9). A draft's base revision is the `base` of `law.save` (RA-G12) | Laws, Bench | A: S-A5 PR 1 (T-1–T-4, T-10). Code today: texts, `locked_by`, line and column only | Diagnostics on a line; verdict as text with its age; lock holder "unknown" | — |
| A-C5a `law.check` | `law.check {domain, text, worktree?}`: read-only, no presence; compiles `text` in memory, returns RA-G7 diagnostics and RA-G10 facts of the draft; refusals `domain_unknown`, `worktree_unknown`; a draft with diagnostics is an answer (RA-G11) | Law editor | A: S-A5 PR 1, T-11 (owner A, pilot's decision XR-01) | Before it lands: "Check unavailable", diagnostics "stale until checked" | — |
| A-C5b `law.save` | `law.save {repo, worktree, path, base, text}`: pilot-only, presence; refusals in order `save_to_main`, `path_invalid`, `conflict {theirs: {hash, text}}` when the file's sha256 differs from `base` (`none` for a new file); atomic write under a lock **per copy** (A 3.7); **commits the file alone in the named copy, the pilot as author**; refused `copy_busy {session, state}` while a session holds that copy (`reserved`, `running` or `lost`), a new save first settles any interrupted one, no refusal for it; the fact `law_save_unbound {commit}` when the reconciler could not bind a commit because `rev` had moved (DA-F08); when the copy holds the latest submission the commit becomes the work item's next base (RA-G12, A 3.6, pilot's decision 2026-12-20); result `{hash, commit, next_base: moved \| unchanged, rev}` (A 3.7), C sends the returned `rev` on its next action on the work item; effects through RA-G3 (`stale`) and RA-G5; a validation opened before a moved base → `rev_stale` (A-C3) | Law editor, Work | A: **S-A5 PR 2** (owner A, XR-01; moved from PR 1 by A 3.7) | Before PR 2: Save unavailable, with its reason | — |
| A-C6 Requests delivery | `delivery {work item, delivered_to, attempt, tries, last_error, at}`; facts `request_open`, `delivery_failed`, `rejection_outstanding`, `rejection_unknown`; `unrouted` (RA-Q1–Q6) | Review, Needs you | A: S-A6 | "No agent to answer: answer yourself" when unrouted | — |
| A-C7 Rule evaluation | None in any story: no engine evaluates a rule on given inputs (XR-12) | Bench | none | "Not evaluable" (RC-B2) | Stays out of the MVP |
| A-C9 PR status | `prs.list`, `prs.refresh`, `prs.version` | Work › Pull requests | code | No queue position | — |
| A-C10 Session streams | `agents.session.*`, xterm | Work item tabs | code | "Not attached" with the reason | — |
| A-X1 Work-item actions | `actions [{action, label, expects {rev, digest?}}]` and `other_actions` (A 04 §6, RA-C1–C2) | Every action control | A: S-A1 to S-A3 | A disabled action gives its reason; C keeps no client-side action list | — |
| A-X2 Cycle documents | Sheet, devil's advocate, review documents as store revisions (`cycle_doc_revision`: story, kind, n, digest) (RA-K1–K3, RA-B4) | Knowledge, Grounds | A: S-A4 (ST-197). Code today: `agents.story.documents` (ST-88, repository stories) | "Not in the store" (S5) | Read action names after S-A4 |
| A-X3 Patch changed | `pr_patch_changed`, `rebind(rev, head)` (RA-T7) | Work item | A: S-A1 | "PR changed since you validated it" | — |
| A-X4 Guarantees and gates | `gates [{phase, check, kind: enforced \| warning \| convention, result, revision}]` (RA-G6, RA-G9) | Frame, merge line | A: S-A5 PR 2 | "Convention" and "enforced by Anvil" kept apart; another head's result reads "not run on this head" | — |
| A-X5 Correction requests | `resume`, `back-<q>`, `reopen` take `cites: [{pr, decision, review_revision} \| {pr, head, path, side, lines: {start, end}}]`, bound to what the pilot is reading (CX-05, A 3.6); refusals `cite_invalid`, `cite_stale`; citations stored and listed in the next launch message (RA-T8) | Review (unexplained lines, refused decisions), work item | A: S-A1 (stored, PR and range checked), S-A6 (decision ids checked against B's `state(d)`, delivery) | Before S-A6, a cited decision id is stored unchecked; on `cite_stale`, what changed and a new citation by the pilot, never a resend (XR-14) | — |

**Three moves, three engines (XR-05, A 04).** A **question** is B's request (no phase changes). A **correction request** is A's `resume`, `back-<q>` or `reopen` with `cites` (a new attempt). A **rejection** is B's verdict (`rejection_outstanding`). C labels each control by its effect; "ask for a revert of this line" is a correction request citing the lines, never a question.

## From B (B 2.4)

| Id | Contract (source) | Consumer | Availability | Degraded behaviour C shows | Open |
|---|---|---|---|---|---|
| B-C1 Fixtures | Six report examples, two on one comparison (B 05) | All review work | B: B.1, first task | C's labelled copies | — |
| B-C2 Excerpt | `diff.excerpt {repo, ref, path, side, range, context}`, deleted lines on the old side (RB-X1) | Excerpts at three depths | B: B.1 | "Excerpt unavailable: open the file" | — |
| B-C3 Order | None from B: ordering is C's documented rule (B 2.4) | Report body, Needs you | — | — | Closed: C's rule (RC-W3) |
| B-C4 Statements | `before`, `after`, `rationale`, `risks` as statements with basis; `questions` stay strings (B 2.4) | Registers | B: B.1 | Questions shown in the unknown register | Closed: strings kept |
| B-C5 Behaviour rows | Outside B's MVP (B 2.4) | Bench of a decision | — | "No behaviour example" | Closed |
| B-C6 Snapshot | `diff.snapshot {pr, decision, review}` with `Changed` (RB-X2) | "What changed since your …" | B: B.3 | "Previous version not kept" | — |
| B-C7 Refresh | `diff.version {pr}`, a monotonic counter polled like `prs.version` (RB-X3) | Refresh, snooze wake | B: B.3 | Manual refresh, age shown | — |
| B-X1 Outstanding rejections | `outstanding_rejections(pr)` → `known([{carrier, rejected, state current/stale/withdrawn/inherited, review {actor, at, reason, revision}}])` or `unknown(reason)`; cleared only by a later human verdict on the carrier (RB-L6, RB-L7) | Review, Needs you, Work | B: B.3 | `unknown`: "Cannot read your refusals: merge blocked" | — |
| B-X2 Verdicts | Sent only through the actions `allowed_actions` serves (RB-L10, B-X6); decision id, review revision, head; refused when not current (RB-L1, RB-L5) | Verdict controls | B: B.3 | The refusal, what changed, a new act required (XR-14) | — |
| B-X3 Acknowledge | `acknowledge {}` on a `withdrawn` decision whose rejection is outstanding, offered only through `allowed_actions` (RB-L6, RB-L10) | Review | B: B.3 | — | — |
| B-X4 Requests on a decision or on lines | Target `{decision, review_revision}` or a fragment set `{report, block, lines}`; a fragment target applies while one fragment still corresponds (RB-V5) to a changed fragment of the current report, then history only; an answer is never a decision (RB-L3) | Review (decisions and unexplained lines) | B: B.3; delivery A: S-A6 (owner B, XR-04) | — | — |
| B-X5 Review summary | `review_summary(pr)` → `ReviewSummary {pr, head, report {status, profile, fresh}, decisions {to_review: [{id, importance}], stale: [...]}, lines {full_zone {unexplained, partial}, other {…}}, outstanding_rejections: known([..]) \| unknown, open_requests: [request id + target]}`, for every open PR, at read time, unordered (RB-L9) | Needs you, Work | B: B.3 (XR-06) | An `unknown` part is shown as unknown, never as zero | — |
| B-X6 Allowed actions | `allowed_actions(pr, head, target)` → `[{kind: accept \| reject \| ask \| acknowledge, input}]`: decision `to_review`, `stale`, `clarification_requested` → accept, reject, ask; `accepted` → reject, ask; `rejected` → accept, ask; `withdrawn` with an outstanding rejection → acknowledge; an unexplained or partial line → ask only; nothing when head or review revision is not current (RB-L10) | Every review control | B: B.3 (XR-07) | No list → no control | — |
| AB-X1 Merge verdict | `merge_verdict(pr, head)` → `rows: [{dimension, state: ok \| warning \| refused, reasons: [{code, text, override_allowed}]}]`, A's Cycle row first, the value every merge path consumes (RB-X4, RB-L8, A × B matrix) | Merge line, gate panel | B: B.3 with S-A1's Cycle row | "Merge state unreadable": merge controls off | — |
| AB-X2 Execution revision | Guarantees with head, law hash, spec hash; another head's result counts `not_run` (RA-G2–G3, RB-G1) | Checks line, hallmarks | A: S-A5; B: B.2 | "Not run on head <h>"; after a main merge with an identical patch, B keeps the verdict and A requires the checks again: both shown (S1-V8) | — |

## Knowledge and documents

| Id | Contract (source) | Consumer | Availability | Degraded behaviour C shows | Open |
|---|---|---|---|---|---|
| K-1 Graph | `anvil.kg.search` (statements, paged), `kg.read` (hops 1–3), `kg.context-for`, `kg.lineage`, `kg.question.*` (`crates/cli/src/wiring/kg.rs`) | Knowledge | code, in the UI since ST-175; existing module, unchanged in the MVP | "No knowledge entry: showing documents that mention it" (S5-V1) | — |
| K-2 Graph provenance | `at` and `revision` per node and the relation word per neighbour in `kg.read` (stored, `kg-model.md` §5; not exposed) | Knowledge Inspect | **deferred** (after the study, C.7) | Neighbours by hop; "time, revision and relation: not exposed yet" | — |
| K-3 Repository files at a revision | `repo.files {repo, rev, under}` and `repo.file {repo, rev, path}` → text, or `{mime, bytes}` for a committed image under a size cap; read-only, from git objects of a declared repository, no presence; reusing `anvil_diff::checkout::tree_files` and `blob_at` (XR-17) | Knowledge (S5 steps 3, 5) | **B: B.1 (XR-17, B 2.5)** | Knowledge shows phase documents (A-X2 or ST-88) and the graph; other files "not readable in Anvil yet" with their path | — |
| K-4 Full-text search | Text of documents, laws, records | Knowledge search | absent | Search covers graph statements and document titles, and says so | After the MVP (no new search engine, XR-09) |
| K-5 Story, document and decision references | `story:`, `doc:` reference kinds in the graph | Relations | absent (`refs.rs` has `sym:`, `file:`, `repo:`, `slot:`, `spec:`, `project:`) | Relations come from links written in documents, rule ids and `checks`, each labelled with its source | After the MVP |
| K-6 Diagrams | A diagram is its source, shown labelled: a PlantUML file, or a Mermaid block in a document (A's `cycle/04-architecture.md`, `cycle/03-requirements.md`); the committed image beside it only when one exists at the same path. On `main`: **20 `.puml` sources, a PNG beside 3** (`.ctdd/cadre/ctdd-lang/ast`, `flow`, `verdict`); `formal/session.puml` has none. No renderer, no generated image (XR-10, XR-18) | Knowledge › Diagrams (S5 step 4) | through K-3 | The labelled source; the image only where it exists | Rendering after the study, by a dependency amendment if the rehearsals ask for it |

## Owned by C (no producer)

| Id | Item | Note |
|---|---|---|
| C-O1 | Snooze | C-local state; wakes when `diff.version` or A's `rev` moves for its object; never hides (RC-W4) |
| C-O2 | Local measures (RC-M) | Descriptive only; comparable measures are the orchestrator's protocol (XR-15) |
| C-O3 | `.law` tokenizer, draft reducer, three-way view, Bench rows | Pure modules of C.4, fed by RA-G10 and RA-G11 (no `.spec` parsing in C any more) |
| C-O4 | Needs you composition | A's pilot-owned conditions (A-C1) ∪ B's `review_summary(pr)` (B-X5), ordered by C's rule (XR-06); see RC-W9 |
| C-O5 | Markdown tables, links, images; labelled diagram source | Extend `markdown.ts` (C-AR-5b), no dependency |

## Still open before launch

Nothing. K-3 (S5, the repository read) is decided: `repo.files` and `repo.file`, owner B in B.1 (XR-17, B 2.5). Everything else C consumes is defined in A 3.4 and B 2.4 (on `main`) or deferred by name (K-2, K-4, K-5, A-C7, B-C5).
