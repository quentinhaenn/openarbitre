# Cross-workstream review A × B × C

[General orchestrator](README.md) · [Contracts](contracts.md) · [Scenarios](scenarios/README.md) · 19 December 2026 · Owner: general orchestrator

**Status: provisional.** Written from A `c3a773aa` (#488, validated, A × B applied), B `ace8d53a` (#486, validated, A × B applied), A × B `766f543f` (#487) and C `00c61900` (#489, round 5, direction G; **consolidated revision pending**). The A × B part is settled. Objections on C are stated against `00c61900` and are rechecked on C's consolidated revision before this review concludes. Nothing here reopens a validated arbitration; each objection rests on a contradiction or a fact checked in the code.

A capability counts as delivered only when a story names it and a test can fail. A prototype screen, a brief line or a fixture is not a delivery.

## 1. Shared information and actions

For each, the producer is the authority unless stated. "Absent" says what the pilot sees when it is missing or unreadable.

| Item | Producer / authority | Consumers | Identity and revision | Provenance | Invalidated by | Absent or unavailable | Who acts | Story | Integration proof |
|---|---|---|---|---|---|---|---|---|---|
| `law.status` | A | B, C | domain; execution revision (head, law hash, spec hash) | `law verify` records | new head, law or spec | "not verified at this head", never success | — | S-A5 PR 1 | S1 step 2 |
| `law.check` | **none (XR-01)** | C | draft text against a base law hash | compiler | draft edit | editor shows "check unavailable" | pilot, read-only | none | S1-V1 |
| `law.save` | **none (XR-01)** | C, A (RA-G5) | worktree, path, base law hash → new law hash | pilot write | base changed → `conflict` | not offered | pilot, presence | none | S1-V2, V3 |
| Diagnostics | A | C | file, range; law hash | compiler stages | new text | listed "outside the text" when no range | — | S-A5 PR 1 | S1 step 3 |
| Rule ↔ test ↔ guarantee | A (`\checks`, verdict rows per rule), B (guarantee per decision, Q-B4) | C | rule id; `law_verdict` ref per domain run | `.spec`, verdict records | execution revision change | guarantee `none` or `not_run`, never success | — | S-A5, B.2 | S1 step 11 |
| Rule ↔ document | A (`cycle_doc_revision`) | B, C | story, kind, n, digest | store documents | new document revision | link reads "not in the store" | — | S-A4 | S5 step 3 |
| Question on a decision | B (request), A (delivery) | C | request id; decision review revision | pilot or authorised human | review revision change → history only | waits, owner pilot | pilot asks; current session or pilot answers | B.3, S-A6 | AB-08–11 |
| Question on an unexplained line | **B, to define (XR-04)** | A, C | request id; block occurrence and lines at a report | pilot | line no longer changed | — | as above | B.3 | S2 step 5 |
| Correction request, return to a phase | A (pilot events with a note citing B ids) | C, agent | `rev`, attempt | pilot | new attempt | — | pilot only | S-A1, S-A6 | S2-V3, V4 (XR-05) |
| Rejection | B | A, C, gate | decision lineage | human verdict | only a later human verdict on its carrier | `rejection_unknown`, merge refused | pilot | B.3 | AB-05–07, S4 |
| Rejections independent of the report | B `outstanding_rejections(pr)` | A, gate, C | PR | review log + lineage | — | `unknown` | — | B.3 | S4-V3, V4 |
| Validated change | A | B (Cycle row), C | patch + anchors at a base | submission | patch or anchor change → `pr_patch_changed` | — | pilot `rebind` | S-A1 | AB-04 |
| Execution revision | A (records), B (guarantees) | gate, C | head; law and spec hash | runs | any head change (MVP) | `not_run` | system runs checks | S-A5 | S1-V8 |
| Review revision | B | A, C | evidence revision + presented content | report | evidence or content change → `stale` | — | pilot | B.3 | S2-V8 |
| Revision arriving while the pilot reads | A (`rev`), B (head and review revision on verdicts) | C | `rev`; head; review revision | — | — | action refused with the current state | pilot re-reads | S-A1, B.3, C.2–C.4 | S2-V6, S4-V12 |
| Merge verdict | B (`merge_verdict`), A (Cycle row) | C, every merge path | PR, head | engines | any input change | refused when unreadable | pilot; override only on overridable rows | B.3 + Q-B1 | AB-12, AB-13 |
| Allowed actions | A (W actions by dry run), **B (review actions, XR-07)** | C | the facts read | engines | facts change | none listed → none offered | per action | S-A3, B.3 | A 04 §6; S2 acceptance 3 |
| Sessions, attempts, lost | A | C | work item, attempt, session | observation + records | reconciler | `observation_unavailable` | pilot declares | S-A2 | S4 |
| Unrouted requests | A | C | request id, PR | B requests | attached later | listed in Work | pilot answers | S-A6 | S3-V4, S4-V8 |
| Needs you list | **disputed (XR-06)** | C | — | A conditions + B review states | — | — | — | — | S4 acceptance 1 |
| Knowledge entries | existing `anvil.kg.*`; **MVP owner to designate (XR-09)** | C | node id; store revision | memory store | `supersede`, `withdraw` | "no knowledge entry" | pilot reads | — | S5 |
| Specs, cycle documents | A (store, S-A4); repository files | C | document revision or commit | store or git | new revision | "not in the store" | pilot reads | S-A4, C.1 | S5 step 3 |
| Diagrams | documents (Mermaid source) | C | document revision | cycle documents | new revision | labelled source (XR-10) | — | C.1 | S5 step 4 |
| Bench rows | `executed`: A verdict records; `generated`: `.spec` `\example`; `declared`: sheet or B `situations`; `evaluated`: none in the MVP | C | rule id; execution revision or law hash | as listed | law or head change | "not evaluable" | pilot reads; `entered` rows are local | C.4 (+ XR-02) | S1 step 4, S1-V9 |
| Study measures | C (local events), orchestrator (protocol) | protocol | event with decision, review revision, PR, head | local log | — | descriptive only | — | C.3 | XR-15 |

## 2. Objections

| Id | Severity | Proof | Counterexample | Correction recommended | Owner | Resolved when |
|---|---|---|---|---|---|---|
| **XR-01** | 🔴 | No `law.check`, `law.save` or file-write action in the code (only `law.status`, `law.compile`, `law.verify`; checked on `225e5c23`); A 04 §6 says saving is "C's flow through existing file writes"; no A story lists them (DA-C04) | S1 step 7 cannot happen; C.4's exit is unreachable | A owns both in S-A5 (engine and pilot write): `law.check {domain, text}` read-only, `law.save {repo, worktree, path, base, text}` pilot-only with presence, never `main`, `conflict {theirs}`; RA-G5 reacts to the save | A (C consumes) | A's 03/04/05 name the actions, schema, refusals and story; C's A-C5 points to them |
| **XR-02** | 🟠 | C A-C4 asks `\example` rows, `\resolve`, `\checks`, lock holder and the source with its base; A's `law.status` contract gives verdicts, diagnostics and revisions only | Bench `generated` rows and go-to-definition have no source | A adds to `law.status` (or one read action) the `.spec` facts per rule: `resolve`, `checks`, `examples` with mark, and the source with its law hash; no new engine logic | A | A 04 lists the fields; C's fixture uses them |
| **XR-03** | 🟠 | C RC-L10 says "test coverage (activations)"; A RA-G9: "rule exercised … test breadth as declared, **not domain coverage**" | The pilot reads "coverage 14/10" as covered | C adopts RA-G9's four words (test passed, rule exercised, model checked, proof) | C | RC-L4/L10 reworded; grep guard on "coverage" in law views |
| **XR-04** | 🔴 | B requests carry a decision id only (RB-L3); C's #33 offers "ask the coder to explain" on line 43, which has no decision (G prototype, RC-R9) | S2 step 5 has no engine action; the unexplained authorization change is the case Anvil exists for | B: request target = decision **or** fragment set (block occurrence and lines) at a report; applicability by correspondence of those lines; A's delivery unchanged | B | RB-L3 extended; S2 step 5 test |
| **XR-05** | 🟠 | C offers "Ask for a revert of this line" and "ask to explain"; A offers `resume`/`back-<phase>` with a note; B offers questions and verdicts. Nothing says which is which | A correction sent as a question changes no phase; a return to a phase sent as a note cites nothing machine-readable | Three moves, three engines: **question** = B request, no state change; **correction request** = A pilot event (`resume` or `back-code`) whose note carries structured citations `{pr, decision \| lines}`; **rejection** = B verdict. C labels each by its effect | A (citation field), C (labels) | contracts.md row "Correction" defined; S2-V3/V4 pass |
| **XR-06** | 🟠 | C A-C1 asks A for an ask list with kinds `review`, `recheck`, `decide`; A serves conditions per work item; review needs of PRs without work item (#37) come from B; nobody produces the union | Needs you misses #37's unexplained line, or counts it twice | No new engine: Needs you = A's pilot-owned conditions (`chantier.list`) ∪ B's `review_summary(pr)` for open PRs (decisions to review or stale, unexplained Full lines, outstanding rejections, open requests); ordering stays C's pure rule (RC-W3); one count source | B (summary), C (composition), A (unchanged) | S4 acceptance 1; counts equal across places (RC-W6) |
| **XR-07** | 🟠 | A serves allowed W actions; B serves no allowed actions; C RC-R7 builds verdict payloads itself | C offers Accept on a withdrawn decision, or Acknowledge where none is due | B serves per decision and per unexplained line the allowed review actions and their input schema, computed from its state | B | C shows only served actions; S2 acceptance 3 |
| **XR-08** | 🟠 | C B-C2 (excerpt text), B-C6 (snapshot read), B-C7 (events by version poll), B-C8 (gate table read) are not answered in B 2.3, which defines the functions but not these reads | "What changed since you accepted" has no data | B answers each in B.1 (excerpt read) and B.3 (snapshot read, `merge_verdict` read with per-row override eligibility, refresh by version poll) | B | B 04 lists the four reads; C fixtures use them |
| **XR-09** | 🔴 | Pilot decision: Knowledge, specs, cycle documents, existing diagrams, rationales and relations are back in the MVP. C still defers RC-K and C.6 (C-AR-15) and has three places plus More | S5 has no story | C brings Knowledge into the MVP as a read place reusing `anvil.kg.search`, `read`, `context-for`, `lineage`, `Knowledge.tsx`, the document reader and links to rules, decisions and code; no new engine search; Ask Anvil, enrichment, graph map stay after the study | C (place), existing memory module (actions) | C 07 has a Knowledge story or task with S5's exit |
| **XR-10** | 🟡 | No diagram on `main`; A's framing has Mermaid blocks; C's reader renders none | S5 step 4 | Pilot arbitration: labelled Mermaid source in the MVP (no dependency) **recommended**, rendering later with a dependency amendment if the rehearsal shows the need | C | decided 2026-12-19: labelled source |
| **XR-11** | 🟠 | Pilot: G only, G3 reference, G1/G2 variants, four places Needs you · Work · Laws · Knowledge. C 07 still lists E, F, G (C-AR-7), "More" (C-AR-6), round-2 modules deferred | C.1 builds the wrong shell | C closes C-AR-6, 7, 16, 18 accordingly; old screens reachable without a fifth place (settings or command menu) | C | C 07 updated |
| **XR-12** | 🟡 | Bench `evaluated` rows exist in the prototype; A-C7 is optional and in no story | The pilot sees computed outcomes that no engine computes | MVP Bench: `declared`, `generated`, `executed`, `entered` only; `evaluated` always "not evaluable"; Bench rows never feed the gate. Specialised visualisations optional (pilot) | C | C 07 C.4 scope says so; S1-V9 |
| **XR-13** | 🟠 | C A-C2 session states (`working`, `waiting_peer`, `silent`, `exited`, `failed`) differ from A's (`lost`, fenced, attempts, `observation_unavailable`) (DA-C09) | "silent" shown while A says `lost` | C consumes A §6 conditions and session words; A-C2 replaced | C | C 03 points to A 04 §6 |
| **XR-14** | 🟡 | C's grounds-opened gate on verdicts (C-AR-3) is an ergonomic hypothesis; payload carries head and review revision (good); behaviour on `rev_stale` and B's refusal not specified | Auto-retry records a verdict on unseen content | On refusal, show what changed and require a new action; never retry. Grounds-opened stays a hypothesis measured in the pilot session | C | S2-V6 test |
| **XR-15** | 🟠 | C RC-M logs events with no control counterpart; the new comparison protocol does not exist yet; DA-C10 asks visible versus active time | Treatment-only measures read as gains | Orchestrator writes the comparable measures (active pilot time, interruptions, waiting, review time, validity, defects caught) in the protocol; C's events stay descriptive; define "visible" and "active" time there | orchestrator, C | protocol draft lists each measure with its source in both arms |
| **XR-16** | 🟡 | C RC-R10 lists "B's dimensions"; the gate is now the composed matrix with A's Cycle row | Gate panel shows an override on a non-overridable row | C shows the composed matrix as served (XR-08), override controls only where served | C | C 03 RC-R10 updated |

## 3. Risks

| Risk | After A × B × C (provisional) |
|---|---|
| **A — theoretical machine disconnected from real work** | 🟠 Recovery, attempts and fencing are specified and testable (S4). Open: who produces Needs you (XR-06) and the correction path (XR-05). Proven only by S4 on the real launcher. |
| **B — a persuasive explanation hides an important decision** | 🟠 Residuals, anchors and persistent rejections hold on paper. Open: the pilot cannot ask about an unexplained line (XR-04), the case S2 exists for. |
| **C — an interface giving an illusion of understanding and control** | 🔴 until C's consolidation: simulated `evaluated` Bench rows (XR-12), "coverage" wording (XR-03), actions computed in the client (XR-07), gate panel of B only (XR-16). The G prototype fixed the #33 verdict object (DA-C01, C02), which is the right direction. |
| **Composition** (two subsystems right locally, wrong together) | 🟠 Needs you counts from three sources (XR-06); law save with no owner between A and C (XR-01); Knowledge with no owner (XR-09). Each now has a scenario that fails if the seam breaks. |

## C-X cases

From the devil's-advocate review of C at `728b6ad8` (cases defined in that review, not yet in C's documents). All kept as variants:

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

**To C** (on #489, after its consolidation lands, against it): XR-03, XR-09, XR-11, XR-12, XR-13, XR-14, XR-16; adopt S1–S5 as the journeys of the epic exit; add the C-X cases to C's documents by reference to the scenarios.

**Orchestrator:** XR-15 (comparable measures in the new protocol); the contract task (fixtures `F-*`, `line_map`).

**Pilot (decided 2026-12-19):** XR-01 owner A, in S-A5; XR-09 Knowledge is a read place in C reusing the existing actions, no new search engine; XR-10 Mermaid shown as labelled source in the MVP, rendering after the experiment if the rehearsals show the need. Requests sent to A and B the same day; C's after its consolidation.

## 5. To conclude

On C's consolidated revision: recheck XR-03, 06, 07 (consumer side), 09, 11, 12, 13, 14, 16 and the C-X cases; then mark each objection resolved or open, give the review's verdict, and update the README board.
