# Cross-workstream review A × B × C

[General orchestrator](README.md) · [Contracts](contracts.md) · [Scenarios](scenarios/README.md) · 19 December 2026 · Owner: general orchestrator

**Status: concluded, favourable. Pilot decisions taken on 2026-12-20; the independent Codex review (§2b) adds corrections due in B 2.5, A 3.6 and C before the freeze (§5).** Read on A 3.4 `a14819f2` and B 2.4 `cb9acab5` (both on `main`, `76a66ab5`), A × B (validated) and C `f2fb768f` (#489, consolidated; the last independent Codex review of C at that commit is favourable to its six stories) and C's contract sync `03ea9aeb` (A 3.4, B 2.4, DA-C22..C26 answered in its 09), checked by the orchestrator. Nothing here reopens a validated arbitration.

A capability counts as delivered only when a story names it and a test can fail. A prototype screen, a brief line or a fixture is not a delivery.

## 1. Shared information and actions

For each, the producer is the authority unless stated. "Absent" says what the pilot sees when it is missing or unreadable.

| Item | Producer / authority | Consumers | Identity and revision | Provenance | Invalidated by | Absent or unavailable | Who acts | Story | Integration proof |
|---|---|---|---|---|---|---|---|---|---|
| `law.status` | A | B, C | domain; execution revision (head, law hash, spec hash) | `law verify` records | new head, law or spec | "not verified at this head", never success | — | S-A5 PR 1 | S1 step 2 |
| `law.check` | A (RA-G11) | C | draft text against a base law hash | compiler | draft edit | editor shows "check unavailable" | pilot, read-only, no presence | S-A5 PR 1 | S1-V1 |
| `law.save` | A (RA-G12) | C, A (RA-G5) | worktree, path, base hash → new law hash | pilot write, law file committed alone, author the pilot (2026-12-20) | base changed → `conflict {theirs}`; live session in the copy → `copy_busy` | not offered | pilot, presence | S-A5 PR 1 | S1-V2, V3 |
| Diagnostics | A | C | file, range; law hash | compiler stages | new text | listed "outside the text" when no range | — | S-A5 PR 1 | S1 step 3 |
| Rule ↔ test ↔ guarantee | A (`\checks`, verdict rows per rule), B (guarantee per decision, Q-B4) | C | rule id; `law_verdict` ref per domain run | `.spec`, verdict records | execution revision change | guarantee `none` or `not_run`, never success | — | S-A5, B.2 | S1 step 11 |
| Rule ↔ document | A (`cycle_doc_revision`) | B, C | story, kind, n, digest | store documents | new document revision | link reads "not in the store" | — | S-A4 | S5 step 3 |
| Question on a decision | B (request), A (delivery) | C | request id; decision review revision | pilot or authorised human | review revision change → history only | waits, owner pilot | pilot asks; current session or pilot answers | B.3, S-A6 | AB-08–11 |
| Question on an unexplained line | B (RB-L3, fragment set) | A, C | request id; block occurrence and lines at a report | pilot | line no longer changed | — | as above | B.3 | S2 step 5 |
| Correction request, return to a phase | A (RA-T8, `cites`) | C, agent | `rev`, attempt | pilot | new attempt | `cite_invalid` | pilot only | S-A1, S-A6 | S2-V3, V4 |
| Rejection | B | A, C, gate | decision lineage | human verdict | only a later human verdict on its carrier | `rejection_unknown`, merge refused | pilot | B.3 | AB-05–07, S4 |
| Rejections independent of the report | B `outstanding_rejections(pr)` | A, gate, C | PR | review log + lineage | — | `unknown` | — | B.3 | S4-V3, V4 |
| Validated change | A | B (Cycle row), C | patch + anchors at a base | submission | patch or anchor change → `pr_patch_changed` | — | pilot `rebind` | S-A1 | AB-04 |
| Execution revision | A (records), B (guarantees) | gate, C | head; law and spec hash | runs | any head change (MVP) | `not_run` | system runs checks | S-A5 | S1-V8 |
| Review revision | B | A, C | evidence revision + presented content | report | evidence or content change → `stale` | — | pilot | B.3 | S2-V8 |
| Revision arriving while the pilot reads | A (`rev`), B (head and review revision on verdicts) | C | `rev`; head; review revision | — | — | action refused with the current state | pilot re-reads | S-A1, B.3, C.2–C.4 | S2-V6, S4-V12 |
| Merge verdict | B (`merge_verdict`), A (Cycle row) | C, every merge path | PR, head | engines | any input change | refused when unreadable | pilot; override only on overridable rows | B.3 + Q-B1 | AB-12, AB-13 |
| Allowed actions | A (W actions by dry run), B (RB-L10) | C | the facts read | engines | facts change | none listed → none offered | per action | S-A3, B.3 | A 04 §6; S2 acceptance 3 |
| Sessions, attempts, lost | A | C | work item, attempt, session | observation + records | reconciler | `observation_unavailable` | pilot declares | S-A2 | S4 |
| Unrouted requests | A | C | request id, PR | B requests | attached later | listed in Work | pilot answers | S-A6 | S3-V4, S4-V8 |
| Needs you list | A conditions ∪ B `review_summary` (RB-L9); C composes | C | work item `rev`; PR head | engines | any input change | the source's own words | per row | S-A3, B.3, C.2 | S4 acceptance 1 |
| Knowledge entries | existing `anvil.kg.*`, unchanged; C reads them | C | node id; store revision | memory store | `supersede`, `withdraw` | "no knowledge entry" | pilot reads | C.6 | S5 |
| Specs, cycle documents, decision records | A (store, S-A4); repository files through `repo.file` (**proposed B.1, XR-17**) | C | store revision, or commit and path | store or git | new revision | "not readable in Anvil yet" with the path | pilot reads | S-A4, B.1*, C.6 | S5 steps 3, 5 |
| Diagrams | repository (20 PlantUML sources, 3 with a committed PNG; Mermaid blocks in A's documents) | C | commit and path | git | new revision | labelled source (XR-10, XR-18) | — | C.6 | S5 step 4 |
| Bench rows | `executed`: A verdict records; `generated`: `.spec` `\example` via RA-G10; `declared`: sheet or B; `evaluated`: none in the MVP | C | rule id; execution revision or law hash | as listed | law or head change | "not evaluable" | pilot reads; `entered` rows are local | C.4 | S1 step 4, S1-V9 |
| Study measures | C (local events), orchestrator (protocol) | protocol | event with decision, review revision, PR, head | local log | — | descriptive only | — | C.3 | XR-15 |

## 2. Objections

Severity is the one at opening; the last column is the state on the final revisions.

| Id | Severity | Proof | Counterexample | Correction recommended | Owner | Resolved when | State |
|---|---|---|---|---|---|---|---|
| **XR-01** | 🔴 | No `law.check`, `law.save` or file-write action in the code (only `law.status`, `law.compile`, `law.verify`; checked on `225e5c23`); A 04 §6 says saving is "C's flow through existing file writes"; no A story lists them (DA-C04) | S1 step 7 cannot happen; C.4's exit is unreachable | A owns both in S-A5 (engine and pilot write): `law.check {domain, text}` read-only, `law.save {repo, worktree, path, base, text}` pilot-only with presence, never `main`, `conflict {theirs}`; RA-G5 reacts to the save | A (C consumes) | A's 03/04/05 name the actions, schema, refusals and story; C's A-C5 points to them | **Resolved**: A 3.4 RA-G11, RA-G12, S-A5 PR 1; C A-C5a/b |
| **XR-02** | 🟠 | C A-C4 asks `\example` rows, `\resolve`, `\checks`, lock holder and the source with its base; A's `law.status` contract gives verdicts, diagnostics and revisions only | Bench `generated` rows and go-to-definition have no source | A adds to `law.status` (or one read action) the `.spec` facts per rule: `resolve`, `checks`, `examples` with mark, and the source with its law hash; no new engine logic | A | A 04 lists the fields; C's fixture uses them | **Resolved**: A 3.4 RA-G10 |
| **XR-03** | 🟠 | C RC-L10 says "test coverage (activations)"; A RA-G9: "rule exercised … test breadth as declared, **not domain coverage**" | The pilot reads "coverage 14/10" as covered | C adopts RA-G9's four words (test passed, rule exercised, model checked, proof) | C | RC-L4/L10 reworded; grep guard on "coverage" in law views | **Resolved**: C RC-L10 uses RA-G9's words |
| **XR-04** | 🔴 | B requests carry a decision id only (RB-L3); C's #33 offers "ask the coder to explain" on line 43, which has no decision (G prototype, RC-R9) | S2 step 5 has no engine action; the unexplained authorization change is the case Anvil exists for | B: request target = decision **or** fragment set (block occurrence and lines) at a report; applicability by correspondence of those lines; A's delivery unchanged | B | RB-L3 extended; S2 step 5 test | **Resolved**: B 2.4 RB-L3; C B-X4 |
| **XR-05** | 🟠 | C offers "Ask for a revert of this line" and "ask to explain"; A offers `resume`/`back-<phase>` with a note; B offers questions and verdicts. Nothing says which is which | A correction sent as a question changes no phase; a return to a phase sent as a note cites nothing machine-readable | Three moves, three engines: **question** = B request, no state change; **correction request** = A pilot event (`resume` or `back-code`) whose note carries structured citations `{pr, decision \| lines}`; **rejection** = B verdict. C labels each by its effect | A (citation field), C (labels) | contracts.md row "Correction" defined; S2-V3/V4 pass | **Resolved**: A 3.4 RA-T8 |
| **XR-06** | 🟠 | C A-C1 asks A for an ask list with kinds `review`, `recheck`, `decide`; A serves conditions per work item; review needs of PRs without work item (#37) come from B; nobody produces the union | Needs you misses #37's unexplained line, or counts it twice | No new engine: Needs you = A's pilot-owned conditions (`chantier.list`) ∪ B's `review_summary(pr)` for open PRs (decisions to review or stale, unexplained Full lines, outstanding rejections, open requests); ordering stays C's pure rule (RC-W3); one count source | B (summary), C (composition), A (unchanged) | S4 acceptance 1; counts equal across places (RC-W6) | **Resolved**: B 2.4 RB-L9; C RC-W9 |
| **XR-07** | 🟠 | A serves allowed W actions; B serves no allowed actions; C RC-R7 builds verdict payloads itself | C offers Accept on a withdrawn decision, or Acknowledge where none is due | B serves per decision and per unexplained line the allowed review actions and their input schema, computed from its state | B | C shows only served actions; S2 acceptance 3 | **Resolved**: B 2.4 RB-L10; C B-X6 |
| **XR-08** | 🟠 | C B-C2 (excerpt text), B-C6 (snapshot read), B-C7 (events by version poll), B-C8 (gate table read) are not answered in B 2.3, which defines the functions but not these reads | "What changed since you accepted" has no data | B answers each in B.1 (excerpt read) and B.3 (snapshot read, `merge_verdict` read with per-row override eligibility, refresh by version poll) | B | B 04 lists the four reads; C fixtures use them | **Resolved**: B 2.4 RB-X1..X4; C B-C2, C6, C7 |
| **XR-09** | 🔴 | Pilot decision: Knowledge, specs, cycle documents, existing diagrams, rationales and relations are back in the MVP. C still defers RC-K and C.6 (C-AR-15) and has three places plus More | S5 has no story | C brings Knowledge into the MVP as a read place reusing `anvil.kg.search`, `read`, `context-for`, `lineage`, `Knowledge.tsx`, the document reader and links to rules, decisions and code; no new engine search; Ask Anvil, enrichment, graph map stay after the study | C (place), existing memory module (actions) | C 07 has a Knowledge story or task with S5's exit | **Resolved**: C.6; document read is XR-17 |
| **XR-10** | 🟡 | No diagram on `main`; A's framing has Mermaid blocks; C's reader renders none | S5 step 4 | Pilot arbitration: labelled Mermaid source in the MVP (no dependency) **recommended**, rendering later with a dependency amendment if the rehearsal shows the need | C | decided 2026-12-19: labelled source | **Resolved** (pilot); inventory corrected in XR-18 |
| **XR-11** | 🟠 | Pilot: G only, G3 reference, G1/G2 variants, four places Needs you · Work · Laws · Knowledge. C 07 still lists E, F, G (C-AR-7), "More" (C-AR-6), round-2 modules deferred | C.1 builds the wrong shell | C closes C-AR-6, 7, 16, 18 accordingly; old screens reachable without a fifth place (settings or command menu) | C | C 07 updated | **Resolved**: C 07 four places, G only (More holds settings, not a place) |
| **XR-12** | 🟡 | Bench `evaluated` rows exist in the prototype; A-C7 is optional and in no story | The pilot sees computed outcomes that no engine computes | MVP Bench: `declared`, `generated`, `executed`, `entered` only; `evaluated` always "not evaluable"; Bench rows never feed the gate. Specialised visualisations optional (pilot) | C | C 07 C.4 scope says so; S1-V9 | **Resolved**: RC-B1, RC-B2 (`evaluated` only from A-C7, else "not evaluable") |
| **XR-13** | 🟠 | C A-C2 session states (`working`, `waiting_peer`, `silent`, `exited`, `failed`) differ from A's (`lost`, fenced, attempts, `observation_unavailable`) (DA-C09) | "silent" shown while A says `lost` | C consumes A §6 conditions and session words; A-C2 replaced | C | C 03 points to A 04 §6 | **Resolved**: C A-C2 on A's words |
| **XR-14** | 🟡 | C's grounds-opened gate on verdicts (C-AR-3) is an ergonomic hypothesis; payload carries head and review revision (good); behaviour on `rev_stale` and B's refusal not specified | Auto-retry records a verdict on unseen content | On refusal, show what changed and require a new action; never retry. Grounds-opened stays a hypothesis measured in the pilot session | C | S2-V6 test | **Resolved**: C B-X2 (refusal shows what changed and offers a refresh) |
| **XR-15** | 🟠 | C RC-M logs events with no control counterpart; the new comparison protocol does not exist yet; DA-C10 asks visible versus active time | Treatment-only measures read as gains | Orchestrator writes the comparable measures (active pilot time, interruptions, waiting, review time, validity, defects caught) in the protocol; C's events stay descriptive; define "visible" and "active" time there | orchestrator, C | protocol draft lists each measure with its source in both arms | Open, orchestrator: written with the new protocol, before scoring; not a launch condition |
| **XR-16** | 🟡 | C RC-R10 lists "B's dimensions"; the gate is now the composed matrix with A's Cycle row | Gate panel shows an override on a non-overridable row | C shows the composed matrix as served (XR-08), override controls only where served | C | C 03 RC-R10 updated | **Resolved**: C RC-R10 on `merge_verdict` |
| **XR-17** | 🔴 | S5 steps 3 and 5 read `docs/decisions/ST-37-executor.md`, `.ctdd/stories/ST-37/` specs and `crates/agents/src/exec.rs`; no action reads a repository file at a revision (`anvil.kg.*` reads the graph, `agents.story.documents` reads phase documents only, A-X2 covers store documents after S-A4); C K-3 has no owner | C.6 shows phase documents and the graph only; S5 fails at step 3 | Two read-only actions over a declared repository, reusing `anvil_diff::checkout::tree_files` and `blob_at` (already called by the CLI in `wiring/agents_pack.rs`): `repo.files {repo, rev, under}` and `repo.file {repo, rev, path}` → text, or `{mime, bytes}` for a committed image under a size cap (one sibling of `blob_at` that skips UTF-8 decoding). A revision is accepted when it is a commit of a declared repository (`rev_ok`, `has_commit`, gate `declared_repo` in `serve/gate.rs`); paths are read from git objects, never the file system; no presence. `diff.excerpt` (RB-X1) becomes a range over the same read | **B, in B.1 (proposed)**: `checkout.rs` is B's crate and B.1 already builds the excerpt read. Rejected: A's S-A4 (XL, after S-A1, store documents, not git files); the contract task (would delay S-A1 and B.1) | Pilot decides the owner; B 05 lists the actions in B.1; C K-3 points to them (done, `03ea9aeb`) | **Resolved**: pilot 2026-12-20, owner B; B 2.5 RB-X5 (`7f5aca96`, #490) |
| **XR-18** | 🟡 | `git ls-tree` on `main`: 20 `.puml` files, PNG beside 3 of them (`.ctdd/cadre/ctdd-lang/`); C K-6 says "20 `.puml` with committed PNGs", RC-K6 "the committed image next to its source", C.6 exit opens "the session state diagram with its source" (`formal/session.puml` has no PNG); Mermaid blocks in A's cycle documents are not in K-6 | The Diagrams view promises images that do not exist | Keep XR-10: a diagram is its source shown labelled (PlantUML file, or Mermaid block in a document), with the committed image beside it only when one exists at the same path; no renderer, no generated image | C | C K-6, RC-K6 and the C.6 exit reworded | **Resolved** in C `03ea9aeb` |
| **XR-19** | 🟠 | A 04 §6: `rejection_outstanding` is owned by the pilot, "send back?", with actions only when the phase is `to_validate`; RA-W2 ranks it above `working`. After the pilot resumes with a note citing the rejection (S4 step 4), the rejection stays outstanding until a human verdict (RB-L6) while attempt a3 runs | S4 step 4: AT-10 stays under *Yours* as "1 decision rejected: send back?" with no action allowed, while the coder works on that very correction; C cannot move it (RC-W9: the band is the engine's) | While an attempt runs on a phase started by a pilot event that cites the rejected decision (RA-T8), the leading condition is `working` (owner the session) and the rejection is listed as a fact of the item, still blocking the merge through the gate; `rejection_outstanding` leads again, owned by the pilot, when the phase returns to `to_validate` or the session ends. No change to B | A (`cycle/04` §6, RA-W2) | A's table and RA-W2 state the rule; S4 step 4 and step 7 tests | **Resolved**: A 3.5 `43781002` (#491): a cited rejection under correction yields to `working`, leads again at `to_validate` or when no session is live |

## 2b. Independent Codex review (2026-12-20)

Read on A 3.4, B 2.4, C `f2fb768f`, before this review's conclusion. Each point rechecked by the orchestrator in code or text; none reopens a validated decision.

| Id | Finding | Check | Correction | Owner | State |
|---|---|---|---|---|---|
| CX-01 | S1 cannot follow the Full cycle: `back-sheet` from the sheet, `da`, `skeleton` and `review` missing | Confirmed: `back-<q>` needs an earlier phase (`crates/agents/src/chantier.rs` l.551), `builtin_full` has five phases (l.89) | S1 rewritten: `resume`, five phases, review phase and B decisions as two acts; S1-V12 | orchestrator | **Resolved** (`3aae97c5`) |
| CX-02 | S2 keeps `d-lock`'s verdict when its hunk shrinks from 42–43 to 42 | Confirmed: neither `same` nor `moved` under RB-V5 (`decision-diff/04` l.83–101) | Conservative correspondence (B's validated rule): `d-lock` `withdrawn(ambiguous)`, successor re-accepted; finer matching by cited fragment after the study, S2 kept as its reference test | orchestrator | **Resolved** (`3aae97c5`) |
| CX-03 | Ask after a rejection clears it | Confirmed: `rejection(d)` takes the latest human verdict (`decision-diff/04` l.160), `clarification_requested` is one (RB-L1), contrary to RB-L6 | Only `accepted`, `rejected`, `acknowledged` enter `rejection(d)`; test reject → ask → answer → merge refused → accept → cleared | B | **Resolved**: B 2.5 `0747071c` (#490) |
| CX-04 | A late answer to a request that became historical never reaches B | Confirmed: RA-Q4 requires an *open* request, RB-L3 keeps such answers as history | A checks the request's PR and the session's authority; B decides open, answered or historical | A | **Resolved**: A 3.6 `f3d7298a` |
| CX-05 | Correction citations not bound to the head read | Confirmed: RA-T8 lines are "of the PR's head" | Citation carries head and side, or decision and review revision; `cite_stale` refusal | A, C | **Resolved**: A 3.6 `f3d7298a` (`cite_stale`); C `db3f72b7` |
| CX-06 | No continuity between `law.save` (no commit) and the next phase | Confirmed: RA-G5 does not say where it reads the hashes | RA-G5 reads the worktree; the launch message names uncommitted law files; gate compares the law at head; S1 step 10, S1-V11 | A, orchestrator | **Resolved**: A 3.6 `f3d7298a` (RA-G5 reads the commit the next copy starts from); pilot 2026-12-20: `law.save` commits the law file alone (each phase gets a fresh copy, `agents_session.rs` l.943); S1 steps 7, 10, S1-V11, V13 |
| CX-07 | S4 step 3 mixes `lost` with "not observed" and hides the leading rejection | Confirmed: `lost` needs an uncertain launch or a declaration (RA-S2, RA-S5) | Step 3 via `observation_unavailable` then declared `lost`; rejection leads, `session_lost` beside it; S4-V9 for `ended (not_found)`, S4-V13 | orchestrator | **Resolved** (`3aae97c5`) |
| CX-08 | Knowledge cannot claim "not recorded" from a title search | Confirmed: RC-K2 scope | Four wordings: found, not stated in this document, none found in the sources searched (scope named), search unavailable | C, orchestrator | **Resolved**: S5; C RC-K2, RC-K8 `db3f72b7` |
| CX-09 | Document read needed | = XR-17 | — | B | **Resolved** (B 2.5) |
| CX-10 | Bench provenance | = XR-12, DA-C25 | — | C | **Resolved** |

Also taken: #476 replayed as an open synthetic PR in `F-476` (S3); S-A5 PR 2 on the integrated path (README).

## 3. Risks

| Risk | After A × B × C |
|---|---|
| **A — theoretical machine disconnected from real work** | 🟡 Recovery, attempts, fencing, Needs you facts and correction citations are specified and testable. Proven only by S4 on the real launcher (R3). |
| **B — a persuasive explanation hides an important decision** | 🟡 Residuals, anchors, persistent rejections and requests on unexplained lines hold on paper. Proven by S2 and S3 (R1, R2). |
| **C — an interface giving an illusion of understanding and control** | 🟡 Actions come from the engines (W actions, `allowed_actions`, `merge_verdict` rows); `evaluated` never shown without an engine; guarantee words are A's; Knowledge shows gaps as gaps. Residual: diagrams promised as images (XR-18), and C's contract table until its sync lands. |
| **Composition** (two subsystems right locally, wrong together) | 🟡 Every seam has an owner except the repository read (XR-17). Each seam has a scenario that fails if it breaks (S1–S5). |

## C-X cases

Defined in C's [answers to the review](workshop/09-review-answers.md#scenarios-of-the-first-pass) (`f2fb768f`), prototype URLs included. All kept as variants:

| Case | What the pilot must understand | Scenario |
|---|---|---|
| C-X01 | #33: lock accepted, permission unexplained: what is accepted and why the merge stays blocked | S2-V1 |
| C-X02 | Rejected then withdrawn decision: why the rejection still needs a human | S2-V4, S4-V1 |
| C-X03 | Report unavailable after a rejection: what is unknown and what is still known | S4-V3 |
| C-X04 | Rejection carried to two successors | S4-V2 |
| C-X05 | Lost session, new attempt: which session holds authority | S4-V10, S4 steps 3–5 |
| C-X06 | Main merged, same patch: why checks rerun despite the validation | S1-V8 |
| C-X07 | Proposed rule with an unresolved symbol: intention versus evaluation versus execution | S1-V1 |
| C-X08 | Concurrent save of a law | S1-V2 |
| C-X09 | PR without work item, open clarification | S3-V4, S4-V8 |
| C-X10 | Stale decision on a 390 px screen | S2-V10 |

## 4. Correction requests (to transmit)

**To A** (on #488): XR-01 (`law.check`, `law.save` in S-A5, with schema and refusals; correct 04 §6 "existing file writes"); XR-02 (`.spec` facts in `law.status`); XR-05 (structured citations in pilot-event notes). Nothing else changes in A's breakdown. **Applied in A 3.4 (`a14819f2`), checked by the orchestrator:** `law.check` (RA-G11, read-only, no presence: the catalog refuses `pilot_only` on a non-mutating action, `crates/core/tests/catalog.rs` l.748), `law.save` (RA-G12, pilot-only, `save_to_main`, `path_invalid`, `conflict {theirs}`, no commit), both in S-A5 PR 1; `law.status` facts per rule (RA-G10; the compiler already builds them, `crates/ctdd/src/spec.rs` l.80–110); citations on `resume`, `back-<q>`, `reopen` (RA-T8, `cite_invalid`).

**To B** (on #486): XR-04 (requests on a fragment set); XR-06 (`review_summary(pr)`); XR-07 (allowed review actions); XR-08 (excerpt, snapshot, gate and refresh reads). All within B.1 and B.3. **Applied in B 2.4 (`cb9acab5`), checked by the orchestrator:** fragment-set requests (RB-L3), `review_summary` (RB-L9), `allowed_actions` (RB-L10; a first version denied accept on stale and rejected decisions, corrected), reads `diff.excerpt`, `diff.snapshot`, `diff.version`, gate rows (RB-X1..X4). Left open for C: B-C3 (ordering is C's), B-C4 (`questions` stay strings), B-C5 (behaviour rows outside B's MVP).

**To C** (on #489): XR-03, 09, 11, 12, 13, 14, 16 found resolved in `f2fb768f`. Still due, in its current sync: (1) 08 rows on A 3.4 and B 2.4: A-C4 → RA-G10; A-C5a/b → RA-G11, RA-G12 in S-A5 PR 1 (C-AR-10 answered: no presence); A-C1 → A's conditions ∪ RB-L9; B-C2, C6, C7 → RB-X1..X3; B-X4 → RB-L3; AB-X1 → RB-X4; B-X2 → RB-L10; B-C3, C4, C5 as answered by B; (2) close P-2, P-3; P-4 per the pilot's XR-17 decision; drop C.4's cut line and the "no owner" rows of the feasibility table; (3) XR-18; (4) K-2 as deferred; (5) name S1–S5 as the journeys of the epic exit (09 already maps them).

**Orchestrator:** XR-15 (comparable measures in the new protocol); the contract task (fixtures `F-*`, `line_map`).

**Pilot.** Decided 2026-12-20: XR-17 owner B (B.1); XR-19 sent to A; C's breakdown approved (`03ea9aeb`) with P-1 runes and P-5 palette. Decided 2026-12-19: XR-01 owner A, in S-A5; XR-09 Knowledge is a read place in C reusing the existing actions, no new search engine; XR-10 Mermaid shown as labelled source in the MVP, rendering after the experiment if the rehearsals show the need. Requests sent to A and B the same day; C's after its consolidation.

## 5. Conclusion

**Verdict: favourable.** The three framings compose: every shared fact has one producer, every action C offers comes from an engine, every validated arbitration holds, and S1–S5 exercise every seam with a test that fails when it breaks. No objection reopens a validated decision.

**Before the launch gate opens:**

1. B 2.5 (#490, `0747071c`): XR-17 and CX-03 done.
2. A 3.5 and 3.6 (#491, `f3d7298a`): XR-19, CX-04, CX-05, CX-06 done; RA-G12 updated for the pilot's commit decision.
3. C on #489: validation recorded (`876f5941`); CX-05 and CX-08 done (`db3f72b7`).
4. Orchestrator: check each; record the MVP freeze and the contract task's brief; pilot merges #490, #491, #489, #487 and decides the launch.

XR-15 is due before scoring, not before launch.
