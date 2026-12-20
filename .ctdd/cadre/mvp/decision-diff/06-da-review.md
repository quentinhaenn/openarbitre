# B · Framing 6 — Devil's advocate and responses

Review of PR #486 at `d2155d57` (base `225e5c23`), by a different model, 2026-12-19. Verdict: revise before approval, keep the direction. This file records each objection, whether it was verified, and where revision 2 answers it. A targeted re-review on the closed objections follows.

## Verification of the reviewer's facts

| Claim | Checked | Result |
|---|---|---|
| #478 has two identical hunks at l.794 and l.804 of `agents_setup_tests.rs` | `git diff -U0 3d25983b^1 3d25983b` | Confirmed, plus several more identical `f.mark(&["k1"])` pairs |
| The v1 fixture cited the wrong spec line | `git show 2ee6b939:.ctdd/stories/ST-04/02_specs.md` | Confirmed: l.204 is item 4 (isolation), item 5 is l.205 |
| No AI adapter, `ai: None` | `crates/cli/src/call.rs` l.129 | Confirmed |
| Diff actions declare no network | `wiring/diff.rs` l.455 | Confirmed |
| C-TDD verdict kinds | `crates/ctdd/src/verdict.rs` l.29–35 | Confirmed: Pass, Fail, Vacuous, Missing, Drift |
| Gate recomputes at merge | `serve/gate.rs` l.405–423 | Confirmed |
| #476 has 6 or 8 blocks depending on context | `git diff -U3` / `-U0` | Confirmed; 8 under the pinned policy (histogram, renames 50 %) |

## Blocking objections

| Id | Objection | Response | Where |
|---|---|---|---|
| DA-B01 | Identical hunks share an id | Occurrence id, content hash, correspondence separated; ambiguous → re-review; #478 is a regression case | RB-B1, RB-V5, 04 identity |
| DA-B02 | A block holding two decisions counts as covered | Coverage per changed line; `partial` blocks; observations must be addressed; coverage never presented as completeness | RB-B3, RB-B7, AR-8, 04 example 6 |
| DA-B03 | A real excerpt can be a bad proof | Support levels per claim–evidence link; model-only evidence stays `inferred`; identifier check on cited excerpts (would have caught the l.204 error) | RB-E5, RB-E6 |
| DA-B04 | Approval survives a change of interpretation, importance, guarantee scope or context | Evidence revision includes impact set and guarantee scope and revision; review revision includes the presented content; snapshot stored with each verdict; carried decisions are never reworded | RB-V1, RB-V3, RB-V6, AR-9 |
| DA-B05 | Gate proposal drops invariants and ctdd verdicts | Independent dimensions, engine states kept, exhaustive table with override per reason; acceptance never changes a result | RB-G1, 04 gate, AR-2 |
| DA-B06 | AI optional in design, mandatory in practice; adapter absent | Profiles `deterministic`/`enriched` declared by the project; no silent downgrade; explicit trigger or prior authorization; adapter and data policy specified; adapter work counted in B.2 | RB-R8, AR-7, AR-10, 05 |

## Major objections

| Id | Objection | Response | Where |
|---|---|---|---|
| DA-B07 | Block count depends on diff options | Pinned, versioned segmentation policy | RB-B6 |
| DA-B08 | Mechanical class too permissive | Decided last, closed list narrowed; lockfiles and generated files are observations; comments with rule ids or directives are not mechanical; in doubt, unexplained | RB-B4 |
| DA-B09 | Rationale sources are not Git objects; agent vs pilot intent | Typed references with their own verifiers (coordination with ST-197 for cycle documents); basis `declared` vs `confirmed` | RB-E1, RB-D2 |
| DA-B10 | Clarification answers not correlated | Request id, event id, responder, idempotency, late-answer rule, no-session rule | RB-L3, RB-L4, 04 events |
| DA-B11 | Report key inconsistent and too narrow | Comparison (reusable) vs report (PR context); late results checked on both keys | RB-R6, RB-R9 |

## Other points

| Point | Response | Where |
|---|---|---|
| Recompute at merge | Merge recomputes the comparison only, compares keys, never reinterprets | RB-R10 |
| Vanished decisions | `withdrawn` (all fragments gone, ambiguous); a withdrawn rejection needs acknowledgement | RB-L6 |
| Thresholds reward over-production | Precision threshold and zero-tolerance rows added; automated counterexamples | AR-5, RB-M2 |
| #476 overused | Development and regression only, never held out | RB-M1 |
| ST-26 | Close only labelling; keep cases, harness, scorer | AR-4 |
| Single PR | Three stories, three PRs, one epic recommended; pilot decides | AR-11 |

## The fundamental question

> If a model gives a convincing explanation, cites real code, attaches every change to a decision and the report is complete, what still lets the human notice that it missed the most important decision?

No mechanism guarantees semantic completeness, and the product must not claim it: `complete` only means the required analyzers finished. What remains, in order of strength:

1. **Facts that do not depend on the model.** Deterministic observations (rule ids removed, tests removed or weakened, public API, dependencies, migrations, lockfiles, Full-zone fragments) are shown on their own; one the model did not address is listed as unaddressed. The model cannot absorb them silently.
2. **Line-level accounting.** A fragment no decision cites stays visible, even inside a block that another decision explains. This catches DA-B02's example when the model cites only the lock lines.
3. **Honest support levels.** A claim the model supports alone reads as interpretation, never as established, whatever its excerpts.
4. **The raw change stays one step away**, and Full-zone residuals stop the merge unless overridden with a reason.
5. **The measured miss rate is shown.** The corpus recall and the known misses are a stated limit of the analysis, not a footnote.

What still escapes: a model that cites the authorization lines under a wrong claim, in a non-Full zone, with no deterministic observation on them. Two candidates to reduce it, to evaluate in B.2 and keep only if they move the scores: an independent omission pass (a second call that only sees the fragments and the claims and lists changes the claims do not describe), and deterministic markers for sensitive constructs (authorization predicates, locks, `unsafe`, network, time) that turn a fragment into an observation that must be addressed.

## Second pass (revision 2 at `50340734`)

Verdict: favourable to the breakdown and to starting the framing of A and C; two blocking points and five corrections before B freezes its contracts. All closed in revision 2.1.

| Id | Objection | Checked | Response | Where |
|---|---|---|---|---|
| DA-B12 | The shared comparison held report data (`cited_by`, block `state`) | Read in 04 | Comparison holds facts only; attributions, block states, residuals in the report; test with two reports in both orders; fixture pair for C | RB-R9, 04 contract, examples 1–2 |
| DA-B13 | Keeping a decision contradicted the staleness rules (zone raised, PR body edited, `1000`→`5000`→`50000` read as withdrawn) | Read in 04 | Three questions: same decision (`same` or `moved` on old or new text), changed (evidence revision now includes importance floor and rationale source revisions, recomputed each time), still applicable; table of outcomes; keeping is a checked result | RB-V1, RB-V5, RB-V7, 04 identity |
| DA-B14 | The identifier check rejects l.205, which states item 5 without the rule id | `sed -n 199p` ST-04 specs: rule heading at l.199 | Range from rule heading to item; fixture cites l.199–205 | RB-E6, 04 example 1 |
| DA-B15 | Segmentation still depends on `diff.interHunkContext` | `git -c diff.interHunkContext=4 diff …` → 6 hunks; with `--inter-hunk-context=0` → 8 | Flag added, prefixes, colour and heuristic pinned, system and global config ignored; test with hostile repository config | RB-B6 |
| DA-B16 | Merge freshness ignored the report context | Read in 03 | Gate compares comparison key and context revision; refresh, never reinterpret | RB-R10, 04 gate |
| DA-B17 | One support rank misleads (confirmed intent ≠ measured effect) | — | List of qualifications with scope, never collapsed | RB-E5, 04 `Qualification` |
| DA-B18 | The adapter carries more than a call | — | Confinement written as RB-D7, prerequisite in B.2's specs before adapter code; injection fixture | RB-D7, 04 adapter, 05 |

Accepted limit: one changed line can hold two decisions (`admin && amount <= 1000` → `authenticated && amount <= 5000`). Not solved by expression-level granularity in the MVP; covered by the five defences above, measured by a synthetic case (RB-M2); the omission pass and sensitive-construct markers are evaluated in B.2.

## Third pass (revision 2.1 at `d6d627a7`)

Verdict: favourable to B.1/B.2/B.3 and to framing A and C; no new full iteration; three targeted corrections, closed in revision 2.2. Implementation waits for the cross-workstream review.

| Id | Objection | Response | Where |
|---|---|---|---|
| DA-B19 | Two equal-content blocks (#478) can swap identity when one is edited | Matching accepted only one to one; an equal-content group whose size changes is unmatched as a whole, so verdicts go stale rather than move | RB-V5, 04 step 1 |
| DA-B20 | Sorting excerpt texts hides a reordering (`validate; persist` → `persist; validate`) | Excerpts hashed in file order; reordering → `stale` | RB-V1, 04 step 2 |
| DA-B21 | A rejection can vanish through rejected → stale → withdrawn | Rejection held by the lineage, inherited by ambiguous successors, cleared only by a later human verdict; gate row "Rejections" | RB-L6, 04 review state and gate |

Pilot precision (2026-12-19, at validation): a rejected decision split into two successors, one accepted, keeps the rejection on the other; `rejected` is never overridable at the gate.

DA-B21 is the point to confront with A (rework and agent revisions) and C (how an outstanding rejection is shown) in the cross-workstream review.

## Cross-workstream review A × B

Review of A at `68760df7` (revision 3.2, PR #488) and B at `f9129cfa` (revision 2.2), same base `225e5c23`, 2026-12-19, by the devil's advocate. Verdict: compatible architecture, breakdowns kept, integration contract to consolidate before development; the common document belongs to the general orchestrator. Revision 2.3 applies the B side; A's documents are A's.

### Verification of the reviewer's facts

| Claim | Checked | Result |
|---|---|---|
| A's normalised patch is identical when an edit moves between the two identical assertions of `agents_setup_tests.rs` (l.794, l.804) | Scratch repository from the real file, two heads on one base, A's command | Confirmed: `f7a87e41…` for both heads (the reviewer's hash differs, same equality) |
| B matches them as the same block | Pinned segmentation of both heads | Confirmed: one block each side, same text, same symbol, so `same` without ordinal or neighbours; no line number in the evidence revision |
| A's RA-Q5 folds `rejection(d)` over the current report; an `unavailable` report has no decision list | A 03 RA-Q5; B RB-R3, 04 example 4 | Confirmed |
| `prs.merge` has its own decision path; gesture merges go through `merge_gate_in` | `prs.rs` l.540–575; `agents_pilot.rs` l.320; `agents_exec.rs` l.228; `agents_chantier.rs` l.2010 | Confirmed; `merge_gate_in` checks A's cycle only. Found besides: B's verdict is injected by `serve/gate.rs` l.472 only, and `decide` merges when it gets none (`rules.rs` l.137) |
| A's contract says `report.published` does nothing in the MVP | A 04 §5.2 | Confirmed |

### Responses

| Id | Objection | Response (B side) | Where |
|---|---|---|---|
| DA-AB01 🔴 | A validation or verdict can stay on the wrong occurrence | Correspondence anchored in the base: base line range carried across base moves by a pure `line_map`; an edit moved to another identical occurrence no longer matches; a merge of main that shifts lines still does; anchored lines touched by main → ambiguous. Proposed to A for its validated change: the same anchors next to its patch. Fixture AB-04 shared, kept as a permanent counterexample | RB-V5, RB-M2, 04 step 1 and table |
| DA-AB02 🔴 | A rejection can vanish from A's view | `outstanding_rejections(pr)` from the log and a stored lineage, never from the current report; `unknown` refuses the merge; A and the gate call the same function | RB-L6, RB-L7, 04 review state, gate |
| DA-AB03 🔴 | Change validity and guarantee validity are merged | Three identities (correspondence, review revision, execution revision); a result tied to another head counts `not_run`; a re-run with the same result keeps the review revision | RB-G1, RB-V1, 04 three identities, `Guarantee` |
| DA-AB04 🟠 | Merge paths apply different rules | One `merge_verdict(pr, head)` in the wiring, called by `prs.merge` and by gesture merges on a tracked PR; composition with A's cycle gate; row matrix run on each path | RB-L8, 04 gate, 05 B.3 |
| DA-AB05 🟠 | Clarification may reach the wrong attempt | A checks session → attempt → work item → PR; B's answer function refuses a request of another PR; an outdated revision is history only; two-story test | RB-L3, 04 events |
| DA-AB06 🟠 | A new report must refresh blockings | B's functions are computed at each read, nothing cached; `report.published` needs no consumer | 04 events |
| DA-AB07 🟠 | Exit criteria misaligned | B.3: log, verdicts and gate on the common fixtures; Q-B1 delivered with B.3 using S-A1's function; integrated rehearsal joint with A; unchecked `prs.merge` = incomplete MVP exit | 05 B.3 and epic exit |

The arbitrations Q-B1..Q-B6 and the gate extension were validated by the pilot on 2026-12-19 ([05](05-breakdown.md#a--b-cross-review-arbitrations)).

## A × B × C requests (2026-12-19)

Requests XR-04, XR-06, XR-07 and XR-08 of the A × B × C cross-review (`cross-review-abc.md` §2) and C's contract asks (C 03, "Contracts needed from B"), applied in revision 2.4, pending the A × B × C conclusion. Arbitrations AR-1..AR-11 and the A × B section are untouched.

| Id | Request | Response | Where |
|---|---|---|---|
| XR-04 🔴 | The pilot cannot ask about an unexplained line (S2 step 5): requests target a decision only | Request target = decision (with review revision) or fragment set (report key, block occurrence, lines). Applicable while one fragment still corresponds (RB-V5) to a changed fragment; then history only. A's delivery unchanged. Event names kept (`decision.*`): A's wiring does not change; payload gains `target` | RB-L3, RB-M2, 04 events and "Request target and applicability" |
| XR-06 🟠 | Nobody produces the review needs of PRs without work item | `review_summary(pr)`: decisions `to_review`/`stale` with importance, unexplained and partial lines by zone, outstanding rejections, open requests, report status; read time, uncached, unordered | RB-L9, 04 functions and `ReviewSummary`, B.3 |
| XR-07 🟠 | B serves no allowed actions; C builds verdicts itself | `allowed_actions(pr, head, target)` with input schemas: no accept or reject on a line (ask only), accept also on `stale` and `rejected` (a later human verdict clears, RB-L6), acknowledge only on a withdrawn decision with an outstanding rejection, nothing when head or review revision is not current | RB-L10, 04 "Allowed actions", B.3 |
| XR-08 / B-C2 | Excerpt text with context | `diff.excerpt {repo, ref, path, side, range, context}` | RB-X1, 04 reads, B.1 |
| XR-08 / B-C6 | Snapshot of a past verdict | `diff.snapshot {pr, decision, review}` with `Changed` | RB-X2, B.3 |
| XR-08 / B-C7 | Refresh | `diff.version {pr}` polled like `prs.version`; no event infrastructure | RB-X3, B.3 |
| XR-08 / B-C8 | Gate table read | `merge_verdict` rows per dimension (A's Cycle first), state, override allowed per reason | RB-X4, 04 reads, B.3 |
| B-C1 | Fixtures early | Already answered: six examples, two reports on one comparison, first task of B.1 | 05 "C gets data early" |
| B-C3, B-C5 | Display order; behaviour rows | Open, not answered here: no stable order is defined by B (ordering stays C's, as for XR-06); `situations` is outside B's MVP scope | to settle at the A × B × C conclusion |
| B-C4 | `questions` as `Stmt` | Open: `questions` are strings in the contract v1 (`Stmt` for before, after, rationale, risks only) | to settle at the A × B × C conclusion |

Verification: B-C1 and the `Stmt` shape of `before`, `after`, `rationale`, `risks` checked in 04 (report contract v1) and 05; the version-poll pattern (`prs.version`, polled every 15 s while visible) checked in `.ctdd/cadre/refonte-6b-epics.md` D1 and ST-182; S2 step 5 and acceptance 3 checked on `origin/docs/mvp-cross-review`.

## Repository read (XR-17, 2026-12-20)

Pilot decision of 2026-12-20: B owns the repository read, in B.1 (revision 2.5). Consumer: C's K-3 (Knowledge, scenario S5 steps 3 and 5).

| Id | Request | Response | Where |
|---|---|---|---|
| XR-17 🔴 | No action reads a repository file at a revision | `repo.files` (via `tree_files`) and `repo.file` (via `blob_at`, plus one sibling for committed images, size cap); read-only, not `pilot_only`, no presence; declared repository (`needs_declared_repo`), `rev` a commit, git objects only; `diff.excerpt` is a range over the same read | RB-X5, RB-X1, 04 reads, 05 B.1 |

Verification (code at `76a66ab5`): `tree_files` and `blob_at` exist in `crates/diff/src/checkout.rs` (l.151, l.162) and are already called by the CLI (`wiring/agents_pack.rs` l.146–147, `agents_chantier.rs`); `tree_files` lists the whole tree (no `under`); `blob_at` returns `Option<String>` and fails on non-UTF-8, so images need a sibling; `rev_ok` is private and rejects only an empty revision or one starting with `-`, the commit check is `has_commit` (l.239); `needs_declared_repo` (`serve/gate.rs` l.257) lists two actions today and `with_declared_repo` is applied before the call (l.469); `pilot_only` requires `mutating` (`crates/core/src/catalog.rs` l.223), so a read-only action cannot be `pilot_only`. The cap value is not fixed by the sources; B.1's specs fix it.

## Independent review CX-03 (2026-12-20)

| Id | Objection | Response | Where |
|---|---|---|---|
| CX-03 | `rejection(d)` was "the latest human verdict", and `clarification_requested` is a verdict (RB-L1): reject then ask would erase the rejection, against RB-L6 | `rejection(d)` takes the latest of `accepted`, `rejected`, `acknowledged` only; a request never enters it; review state, request and rejection obligation are three coexisting facts | 04 review state, RB-L6 and its test |
