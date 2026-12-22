# Pilot arbitrations

One list of what the pilot decided, what waits for his answer, and what is not ready to be asked. Kept by the general orchestrator (pilot, 2026-12-22: "keep a consolidated and persistent list of the pending arbitrations, including those whose wording evolves").

**How it is kept.** An entry keeps its id for life and moves between the three tables. A wording that changes adds a line in "History of the wording"; the old one is not erased. A question enters "Open" only when it can be answered as written. The exact contract text stays in `docs/contract/`; the course of events stays in the [log](README.md).

Last update: 2026-12-22, late evening.

## Open: waits for the pilot

| Id | Question | Recommended | Blocks |
|---|---|---|---|
| A-10 | **Not urgent; he hesitates** ("I do not know"): he asked whether encryption would not be the answer; it settles who reads the file, not which of two copies acts. A copy of the store only reads until he takes it over with Touch ID (ST-243 step 0). Rows to sign: "Contract, to sign" in `step-0.md` on #649 at `bcff6467`. **Cost:** one touch right after the deployment, and until it running agents are refused when they write. **Evidence:** what a copy does today was tried; the new rule was tried on a model only, no product code yet; the last corrections were not read again | yes | trials on copies of the store; A-11 may depend on it |
| A-03 | #654, the sealed run builds in its own folder: full cycle, or go on its short sheet (two lines, one test, no contract row)? Not urgent: the service is not affected | go on the sheet | #654 |
| A-04 | #588, scoring: the pilot's blank labelling model | | #588 |
| A-05 | Delete the backups of the ST-197 cutover, when he judges the new version proven | not yet | nothing |

## Under investigation: not to be answered yet

| Id | Subject | What is missing | Who |
|---|---|---|---|
| A-06 | Verify can say PASS on old code. **Signature suspended by the pilot:** he recognises the defect and "the absolute need to correct it", but 45 s at each Verify is disproportionate. Study asked: fingerprint of contents, fingerprints Anvil already has, last verified state, rebuild only when freshness cannot be shown, Cargo's own mechanisms. "In case of uncertainty, rebuild or refuse." #659 stays a draft | Measures on four cases (nothing changed; a file changed; a file replaced by an older one; a local dependency changed). If nothing better is reliable, the 45 s are reconsidered | orchestrator, study under way |
| A-11 | ST-241, registered accesses for external sessions. **Paused with D-24.** Ready to sign: the HTTP test with a Touch ID window open passes; no row depends on A-10. To try before it is declared done: a real restore of a backup | His word to resume | orchestrator |
| A-12 | Authorisation model, step by step (ST-243, #647) | The three conditions of D-20 turned into steps, then one signature per step | auth-architecture |
| A-13 | A merge asked by an agent never meets the decision check, module `diff` on or off | Cost of calling the check when the pilot gives his go | auth-architecture, b-diff-2212b |
| A-15 | ST-240: end of a work item reserved to the pilot, with a "Clean up" on closed ones | Exact contract rows | c-work-2212b |
| A-16 | Policies D and E of `AGENTS.md`: one build folder per worktree, limits, lock of the heavy suites (ST-229, #650) | The measured size of a whole build; the final line of the lock | c3-review-2212, verify-st238 |
| A-17 | Delete `target-a`, `target-b` (not `git245`) and `target-c` | The streams must have left them | orchestrator |
| A-18 | Release of worktrees made outside Anvil, by the one pass of #601 and #603 | How their owner and their end are proven | c3-review-2212 |
| A-20 | Verify runs only the tests the laws name: contract row | The comparison of guarantees, and the 7 tests not measured | verify-st238 |
| A-21 | Background Verify (P-1): is it still worth building? His two reservations stay open (orphan `cargo`; a verdict that matches the files verified). Cancel may be proposed alone | The new duration, after A-06 and A-20 | verify-st238 |
| A-22 | Four texts to sign before the merges of the Review speed stream: a rejection outlives a change of the analyser (`ST-118.md`); the repository rule of `law.compile` and `law.verify`, and `repository_unreadable` (`ST-209.md`); one line in the frozen conformance tests for `law.compile` | The code compiled, tested and reviewed; then the four texts quoted whole, once | next Review speed session |
| A-23 | Encrypt the store file: it is plain SQLite today, readable by any program of his account | What it would protect against, where the key lives, the cost, a new dependency | not assigned, after the MVP unless he says otherwise |

## Decided on 2026-12-22

| Id | Decision | His conditions or limits | State |
|---|---|---|---|
| D-01 | Merge asked by an agent through one fixed GitHub call (ST-208) | "with all the identity guarantees proposed" | code written, not merged |
| D-02 | `prs.merge` checks the target branch, Review shows it | | code written, not merged |
| D-03 | Nothing is accepted without evidence consulted; a rejection stays active until he decides | "A change of the analyser must never silently lift a human decision" | first part merged; second under A-22 |
| D-04 | The limit of #605 | provisional: "no automatic release of resources may rest on it" | merged (#605) |
| D-05 | Session attached to its project, shown in Work (#632) | goes are invalidated when the owner changes | merged (#632) |
| D-06 | Awaited results: unproven callers refused (#634) | | merged (#634) |
| D-07 | Two modes of conformance (#628) | "Only the complete mode is proof of complete conformance" | waits for its run |
| D-08 | One Verify at a time from the page (ST-238 P-0) | Light cycle for this one | merged (#651) |
| D-09 | Background Verify started by the pilot only, checked on the server | row signed; the rest under A-21 | paused |
| D-10 | Trace file of the laws kept open (#643) | Light cycle for this change only; independent review; identical verdicts before and after | review done, runs to come |
| D-11 | Every phase approved on the page after its evidence was shown (ST-239); `repo.files` compares two commits | contract signed; module `repo` proposed, never turned on by itself | in correction, then tests |
| D-12 | One build folder per worktree, explicit disk budget (ST-229) | exact text under A-16 | draft |
| D-13 | Automatic release at the end of the work, one mechanism only (#601, #603) | final state, exclusive owner, inactivity shown, lock held, kept in doubt; a deployment or an hour of inactivity is no proof | simulation done, nothing removed |
| D-14 | No generic scheduler (#645) | check a dead session and targeted tests | lock line being corrected |
| D-15 | A merge with the `diff` module off needs a reason (#653) | "mandatory, explicit, recorded in the history and visible before the confirmation. Reserved to the pilot" | go on the code |
| D-16 | Refusals of a merge asked by an agent: not open, draft, conflict, not computed, behind, blocked (ST-208) | signed; checked at the go and just before the run; "behind" blocks when the rules of the target branch require it | code written, tests to run |
| D-17 | Review in three levels (ST-242), second mock-up accepted (was A-02): "much better, everything in one place, in the right order" | his remark on the right panel and icons was a question, not a request. Orchestrator's review: keep the column (code is read there), remove what repeats the centre, no icon alone; in the UX pass, once the features are settled. **Delivery 2 is the mock-up, nothing added:** ranking the risks is planned after the MVP, with a classical classifier (pilot, 2026-12-22) | delivery 1 merged (#662) and served; delivery 2 started |
| D-18 | Quotes: changed passages first (rows W-1, W-3, X-4 signed) | old assumptions stay reachable; the interface says that changed lines are sent in the diff whatever `allow_cycle_docs` says | delivery 4 |
| D-19 | Description of a pull request: display only, and only once Touch ID is open; before that, the title and a link to GitHub (was A-14) | never sent to a model or to agents by Anvil. Row of `prs.description` signed, "ok pour Touch ID" | to be written with ST-242 |
| D-20 | Sensitive commands go to the page with Touch ID (ST-243, option A): **agreement in principle** | no command leaves the terminal before its equivalent exists in the interface; a documented recovery when Touch ID is unavailable; a robust distinction between a new store and one whose presence data is absent or unreadable. Each step is signed | A-12 |
| D-21 | ST-241: named accesses, several per project, revoked one by one; correction rules; limit on the terminal's historical rights accepted provisionally | agreement in principle on the contract | A-11 |
| D-22 | Stream leads go back to Sonnet, each in a fresh session started from a short handoff | asked by the pilot because of the tokens: since 17:00 UTC, the leads on Opus account for 77 % of the cached tokens read. The orchestrator kept authorisations (ST-243) and critical reviews on Opus, and told him | line of `AGENTS.md` changed, with his yes; five handoffs written |
| D-23 | `ci-change` label on #652 | set by the pilot | merged (#652) |
| D-24 | **Refocus on the critical path** (2026-12-23). Finish: #634, the merge asked by an agent (ST-208), the approval of phases on evidence (ST-239), delivery 2 of Review (ST-242), the false PASS of Verify (A-06). Then the pilot's decisions of Review (ST-223, B.3) and the delivery of his requests to the right agent (S-A6) | paused: external accesses (ST-241), the authorisation model (ST-243), build folders (ST-229), background Verify (P-1), Review speed (ST-225) | under way |
| D-25 | The next units are launched from Anvil, so that he follows them in Work | the difficulty router (ST-137, ST-138) then chooses the model; noted per task: model, passes, corrections asked by the review, tokens. No measured trial of the router was found | to start with ST-239 or ST-223 |
| D-26 | **Never split for the sake of splitting** (2026-12-23). Stories that follow each other naturally go in one PR; a PR is cut only when the cut is of use to him | ST-223 (what remains, T-5 to T-11) and ST-244: one PR, from his decision in Review to the agent that receives it | under way |
| D-27 | **One visual pass over the whole interface, after the features** (2026-12-23): he finds Agents, the work item page and Review ugly. Until then only false or missing facts are corrected | seen: Review's right panel is empty until a source is opened; Agents rows are a stack of grey lines, technical ids first; the work item page does not say what the agent wants; rows of stale rule badges | after the critical path |

Earlier decisions are in the [log](README.md), the [scope decision](scope-reduction-2026-12-21.md) and the [decision records](../../../docs/decisions/).

## History of the wording

| Subject | What changed |
|---|---|
| A-06 | 1: the dates replace the clean of an outside folder. 2: both, after the review reproduced a false PASS between two checkouts. 3: suspended, a way without a rebuild each time is studied |
| A-10 | 1: a sandbox made from a copy stops real sessions. 2: serving any copy does, with no click. 3: any command on a daily backup does too. 4: signature withdrawn after the review, simpler rule under study. 5: a store acts only at its own place; rows complete |
| A-16 | 1: automatic purge, 10 GB per worktree. 2: purge dropped, tests refuse to start above 8 GB, six worktrees at most. 3: cleaning at each deployment dropped, one mechanism only (D-13) |
| A-06 (was A-19), A-20, A-21 | The background run came first; Verify is now made fast before it is made asynchronous |
| D-14 | The line written in #645 must not be used: targeted tests could block it. `lockf` without that fault can pass one waiter over for hours; a one-line form held by the suite is in review |
| D-16 | 1: two states, blocked and behind. 2: five. 3: six, with "not open" |
| D-19 | Description of a pull request: display only, and only once Touch ID is open; before that, the title and a link to GitHub (was A-14) | never sent to a model or to agents by Anvil. Row of `prs.description` signed, "ok pour Touch ID" | to be written with ST-242 |
