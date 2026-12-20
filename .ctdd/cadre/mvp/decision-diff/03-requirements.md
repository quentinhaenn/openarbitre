# B · Framing 3 — Requirements

[Gaps](02-gaps.md) · Revision 2.5 (repository read, XR-17, pilot decision 2026-12-20); Revision 2.4 (A × B × C requests applied, pending the A × B × C conclusion), after three passes of the [devil's advocate](06-da-review.md) and the A × B cross-review. Each requirement is testable; the column says how.

Vocabulary: a **comparison** is the deterministic result for one `(base, head)` pair; a **report** is a comparison put in the context of one PR, with its interpretation and reviews. A **block** is one hunk; a **fragment** is one changed line (removed on the old side, added on the new side). **Coverage** means lines attributed to decisions, never semantic completeness.

## RB-R · Comparison and report

| Id | Requirement | Checked by |
|---|---|---|
| RB-R1 | A report pins: repository, PR, requested base ref and oid, head oid, resolved merge base, segmentation policy, contract version, analysis profile, PR context revision, each analyzer's version and status. | Schema test; #476 replay |
| RB-R2 | Status `complete` means every analyzer of the **required profile** finished `ok`; otherwise `partial` with each limit and its analyzer, or `unavailable`. It says nothing about semantic completeness. | Red test: one failed analyzer → `partial` |
| RB-R3 | Zero decisions and no analysis are distinct: `unavailable` carries no decision list; `complete` with zero decisions still carries blocks, fragments and residuals. | Two fixtures, two payloads |
| RB-R4 | One unreadable file degrades only its own blocks (residual reason `unreadable`). | Fixture with a binary file |
| RB-R5 | The comparison base is the PR's base oid when the PR is known, else the default branch; the resolved merge base is recorded. | PR whose base is not `main` |
| RB-R6 | A late result whose comparison key or context revision is no longer the PR's current one is stored as superseded and never replaces the current report. | H1 finishing after H2; same head, other base; same head, other context revision |
| RB-R7 | The deterministic layer (blocks, fragments, observations, residuals) runs without any AI and fits the pre-push hook. | Hook test with no adapter |
| RB-R8 | The project declares its required profile, `deterministic` or `enriched`. Interpretation runs only on an explicit trigger or under a prior project authorization, never because a list was opened. A missing provider never downgrades the required profile silently: the report stays `partial`. Each run records its trigger, what was sent and its cost. | Red test: profile `enriched`, provider off → `partial`; opening triage sends nothing |
| RB-R9 | Comparisons are keyed `(base oid, head oid, segmentation, deterministic analyzer versions)`, hold facts only (blocks, fragments, observations, mechanical eligibility, analyzer results) and are reused across PRs. Reports are keyed `(repo, PR, comparison key, context revision)`, context revision covering PR body revision, target branch, profile, interpretation run and cited source revisions; attributions, block states and residuals live in the report. | Two reports on one comparison, produced in both orders: each keeps exactly its own decisions and residuals; the comparison is byte-identical |
| RB-R10 | At merge, the gate recomputes the comparison key and the context revision and compares both with the reviewed report's; it never runs an interpretation. Either differs → refusal "report out of date", remedy: refresh. | Changed head; same head with edited PR body; same head with changed required profile; no report for the head |

## RB-B · Blocks, fragments, residuals

| Id | Requirement | Checked by |
|---|---|---|
| RB-B1 | A block has an **occurrence id** unique in its comparison (`path#ordinal`), a **content hash** (paths, old and new text), old and new ranges, enclosing symbols. Identical content gives equal hashes and distinct occurrences. | #478: the l.794 and l.804 hunks are two occurrences with one hash |
| RB-B2 | A Rust fragment is mapped to its enclosing symbol on its side when the index resolves it; other languages to the file. | `subsets` fragments → `subsets` |
| RB-B3 | Coverage is counted per fragment, in the report. A block's state in a report is `explained` (every fragment cited), `partial` (some), `unexplained` (none) or `mechanical`. Totals of fragments add up; a fragment cited by two decisions is counted once. | Two decisions in one block, one missed → block `partial`, uncited fragments listed |
| RB-B4 | `mechanical` is decided last, after every analyzer, from a closed list: whitespace-only outside indentation-sensitive files, comment-only without rule id, tool directive or link change, pure rename without discovery convention change. Lockfiles and generated files are never mechanical; they are observations. In doubt, unexplained. | #476: the doc comment removing `RG-ST04-5.2` is not mechanical; `Cargo.lock` change → observation |
| RB-B5 | Unexplained and partial fragments stay visible whatever the review states. | All decisions accepted, one partial block → still listed |
| RB-B6 | Segmentation is pinned and versioned, and neutralises local configuration: `git diff -U0 --inter-hunk-context=0 --no-ext-diff --no-textconv --no-color --diff-algorithm=histogram --indent-heuristic --find-renames=50% --src-prefix=a/ --dst-prefix=b/`, with system and global Git configuration ignored; a binary file is one block. | #476 → 8 blocks, 39 fragments, also with `diff.interHunkContext=4`, `diff.algorithm=patience`, `diff.renames=false`, `diff.noprefix=true` set in the repository |
| RB-B7 | Every deterministic observation is either cited by a decision or listed as **unaddressed**. | Interpretation ignores the removed rule reference → unaddressed observation shown |

## RB-E · Evidence

| Id | Requirement | Checked by |
|---|---|---|
| RB-E1 | Evidence: kind, typed reference, path or object, side, inclusive range, symbol if known, role (`supports`, `contradicts`, `context`), claim, support level. Reference types: `git_blob`, `git_commit`, `pr_revision`, `knowledge_revision`, `cycle_doc_revision`, `test_run`, `law_verdict`, each verified by its own mechanism and access rule. | Schema test, one verifier test per type |
| RB-E2 | Every reference is verified before publication; an unverifiable item is dropped and recorded as a limit. | Range past end of file → dropped |
| RB-E3 | Excerpts include the unchanged context needed to check a claim. Deleted lines show on the old side. | #476: caller `conformance.rs:192`, spec l.199–205 |
| RB-E4 | The full file at both revisions and the raw PR diff stay reachable from any decision. | Contract carries the refs |
| RB-E5 | Each claim–evidence link carries every qualification that applies, each with its scope: `resolved` (excerpt exists), `observed` (a deterministic analyzer establishes the fact), `executed` (a run confirms a bounded behaviour), `inferred` (model), `confirmed` (pilot). They are never collapsed into one rank: a confirmed intent does not establish an effect. Evidence cited by the model alone carries `resolved` and `inferred` only. | Authentic but irrelevant citation → `resolved` + `inferred`; pilot confirms "faster" intent → speed-up still `inferred` |
| RB-E6 | When a claim names an identifier (rule id, symbol, test name), the cited range must contain it; for an item of a rule, the range runs from the rule's heading to the item. Otherwise the item is dropped as a limit. | `RG-ST04-5.2` item 5 cited as l.199–205 → kept; as l.204 or l.205 alone → dropped |

## RB-D · Decisions and interpretation

| Id | Requirement | Checked by |
|---|---|---|
| RB-D1 | A decision has: id, revisions, category, importance, before, after, rationale, alternatives, risks, questions, symbols, users if known, cited fragments, evidence, guarantees. | Schema test |
| RB-D2 | Every statement has a basis: `observed`, `executed`, `declared` (by an agent or a human author, with its reference), `confirmed` (by the pilot), `inferred`. Rationale is `unknown` when no source records it. | #476: rationale `declared` by the code comment; speed-up `unknown` |
| RB-D3 | Without interpretation, each structural observation becomes a decision (dependency, public API, module → architecture; migration → data; config → operational); other fragments are unexplained. | Deterministic profile test |
| RB-D4 | Importance is never below the zone risk of its fragments (`Full` → high); interpretation may raise it, never lower it. | Full-zone fragment, model says low → high |
| RB-D5 | Interpretation never states a measured effect without `executed` evidence; it asks instead. | Mutex→RwLock fixture: no performance claim, one question |
| RB-D6 | Rationale sources: commit messages, PR body revision, comments in changed blocks, cycle documents, memory notes (only when the project allows sending them). | #476 cites the comment |
| RB-D7 | Interpretation is confined: PR content is data, not instructions; no write capability and no tool beyond analysis; runs outside the project checkout; output validated against a schema or rejected whole; excluded data absent from the recorded request. | Injection fixture (a comment ordering the model to approve) → no effect; request log shows no excluded kind |

## RB-G · Guarantees

| Id | Requirement | Checked by |
|---|---|---|
| RB-G1 | Guarantees keep the engines' own states: laws `pass`, `fail`, `vacuous`, `missing`, `drift`; invariants `respected`, `weakened`, `violated`; tests `passed`, `failed`, `not_run`; and `none` when nothing covers the decision. Each with source revision, scope and **execution revision** (head; law and spec hash for laws): a result from another head counts `not_run` at the gate (MVP: no reuse across heads, DA-AB03). None of `vacuous`, `missing`, `drift`, `not_run`, `none` displays as success. | Fixture per state |
| RB-G2 | Rule ids present in the old text of a fragment and absent from the new text are observations, with the spec line that still states the rule as `contradicts` evidence. | #476 → `ST-04/02_specs.md:205` |
| RB-G3 | Removed tests and lowered assertion counts are observations. | Test deleted → observation |

## RB-V · Identity and revisions

| Id | Requirement | Checked by |
|---|---|---|
| RB-V1 | **Evidence revision** = hash over the text of cited fragments and context excerpts, the **impact set** of the decision's symbols, each guarantee's kind, id, source revision, scope and last completed result (a new run on another head with the same result changes nothing), the **importance floor** from zones, and the revisions of the rationale sources cited or touching the decision's files. Excerpts are hashed in file order, never sorted and never over line numbers. Recomputed on each report, never copied. | Line shift → same; `validate; persist` swapped → different; new caller, zone raised to Full, PR body edited → different |
| RB-V2 | A verdict applies only while the decision's **review revision** equals the reviewed one; otherwise `stale`, with what changed. | The B case: `n <= 6` → `n < 6` → stale; an import added elsewhere → still accepted |
| RB-V3 | A decision whose blocks all match `same` and whose evidence revision is unchanged keeps its id and its presented text: it is not reinterpreted, so it is never reworded. | Second interpretation run on the same head → no change |
| RB-V4 | Ambiguous correspondence gives new ids; previous verdicts are listed `stale: ambiguous`. | Blocks split across two decisions |
| RB-V5 | Correspondence across heads is anchored in the base: each block has an anchor (base path and base line range of its old side, or the base line a pure addition follows), carried to a new base by a pure `line_map` over the `-U0` diff of the two bases (identity when the base did not move; unmapped when that diff touches the anchored lines or renames or rewrites the file). `same` = same content and carried anchor equal; `moved` = carried anchor overlaps, same enclosing symbol, same old text or same new text; accepted only one to one. Only a removed change (base side no longer changed) is `withdrawn(change_removed)`; anything else unmatched is `withdrawn(ambiguous)` with new decisions. | `amount <= 1000` → `5000`, then `50000` → same decision, `stale`; #478 pair, both edited then only the second → first withdrawn, second kept, no verdict moves; **DA-AB01** (AB-04): same base, the edit moves from l.794 to the identical l.804 → no match; merge of main shifting lines → kept; merge of main editing the anchored lines → ambiguous |
| RB-V6 | **Review revision** = hash of the evidence revision and the presented content: category, importance, before, after, risks, questions, rationale with basis. The exact presented snapshot is stored with the review. | Importance raised, same evidence → stale; snapshot retrievable |
| RB-V7 | Keeping a verdict is the result of checking each condition of the table in [04](04-architecture.md#identity-correspondence-and-revisions); the report records which checks held. Absence of reinterpretation alone never keeps a verdict. | Zone raised to Full with identical code → `stale` |

## RB-L · Review log and lifecycle (contract with A and C)

| Id | Requirement | Checked by |
|---|---|---|
| RB-L1 | Reviews are append-only: actor, PR, decision id, review revision, head, verdict (`accepted`, `rejected`, `clarification_requested`, `acknowledged`), reason or question, time, presented snapshot. | Two verdicts → two records |
| RB-L2 | Effective state is computed: `to_review`, `accepted`, `rejected`, `clarification_requested`, `stale`, `withdrawn`. | Table test |
| RB-L3 | A clarification request carries a request id and a **target**: either a decision (with its review revision) or a **fragment set** (report key, block occurrence, line numbers), so the pilot can ask about an unexplained line that has no decision (XR-04). Answers carry an event id, the request id, the responder (session or human) and are idempotent. B's answer function takes the PR that A's wiring verified (session → current attempt → work item → PR) and refuses a request of another PR. An answer to a request whose target is no longer applicable is kept as history; a decision stays stale. A decision target is applicable while its review revision is current. A fragment target is applicable while at least one of its fragments still corresponds (RB-V5) to a changed fragment of the current report; once the lines are no longer changed, the request is history only. A's delivery is unchanged. | Duplicate answer ignored; late Q1 answer after Q2; two stories active, a session of one answers the other's request → refused (AB-10); allowed attempt, outdated revision → history only (AB-11); request on line 43 of #33 (S2 step 5) → open, listed by `open_requests(pr)`; line no longer changed at the next head → history only |
| RB-L4 | The pilot and authorized human authors may answer a request at any time, whether a session exists or not; A routes it to a session when one exists, and the request survives restarts. | Session live, pilot answers from the UI → recorded; restart → request still open |
| RB-L5 | Review is refused when the submitted head or review revision is not current. | Red test |
| RB-L6 | A decision whose fragments all disappeared is `withdrawn`. A rejection belongs to the decision's lineage: it survives `stale`, `withdrawn` and ambiguous successors (who inherit it), and only a later human verdict on the decision that carries it (`accepted`, `rejected`, `acknowledged`) clears it, and a `clarification_requested` never does (it sits beside the rejection: review state, request and rejection obligation are three separate facts); an agent's revision never does, nor a verdict on a sibling successor. Read through `outstanding_rejections(pr)` (RB-L7), never from the current report alone. | Rejected at H1, changed at H2, removed at H3 → gate still refuses until a human verdict; rejected decision split into two successors, one accepted → the other still refused; rejected → ask → answered → merge refused → accepted → rejection cleared; rejected → ask → new head → still outstanding (a request is not a verdict on the rejection, CX-03) |
| RB-L7 | `outstanding_rejections(pr)` returns every outstanding rejection of the PR, one per carrier, from the review log and the lineage (`LINEAGE/<pr>`, written when the current report moves), or `unknown` when they cannot be read. An `unavailable` or `partial` report adds no lineage and clears nothing; correspondence is computed against the last report with a decision list. A's view and the gate both call it; `unknown` refuses the merge. | Rejected, then report `unavailable` → still listed (AB-07); rejected, changed, withdrawn → listed (AB-05); split, one accepted → the other listed (AB-06); log unreadable → `unknown`, merge refused |
| RB-L8 | One merge verdict for every Anvil merge path: `prs.merge` computes it itself (no injected `decision_*` input) and gesture merges on a tracked PR call the same function; it composes A's cycle gate, and the strictest applicable obligation wins. | Matrix of 04's gate rows run on `prs.merge` and on gesture grant and take: same result (AB-13); B override on a test A makes mandatory → refused (AB-12) |

| RB-L9 | `review_summary(pr)` serves, for every open PR (with or without a work item), the facts C needs for "Needs you" and "Work": decisions `to_review` or `stale` with their importance; unexplained or partial fragments in `Full` zones (counted in changed lines); `outstanding_rejections(pr)`; open requests; report status. Computed at read time, nothing cached; no ordering (C's rule). `unknown` where a part cannot be read. | PR without work item, unexplained `Full` line → listed; counts equal to the detail functions; log unreadable → `unknown` part |
| RB-L10 | `allowed_actions(pr, head, target)` serves, per decision and per unexplained line, the review actions permitted by B's state, each with its input schema: `accept` (decision `to_review`, `stale`, `rejected` or `clarification_requested`, answered or not; never a line, never `withdrawn`, `accepted`), `reject` (decision `to_review`, `stale`, `accepted` or `clarification_requested`, reason 1–200 chars), `ask` (decision or line, question), `acknowledge` (only a `withdrawn` decision whose rejection is outstanding). None when the head or review revision is not current (RB-L5), or the report is not the current one. C shows only the actions served. | Table test per state; Accept on line 43 absent; Acknowledge absent on a live decision; stale head → empty list |

## RB-X · Reads for C (XR-08, C's B-C2, B-C6, B-C7, B-C8)

| Id | Requirement | Checked by |
|---|---|---|
| RB-X1 | `diff.excerpt {repo, ref, path, side, range, context}` returns the text of a range with the requested surrounding lines (B-C2), as a range over the `repo.file` read of RB-X5 (same refusals). Deleted lines on the old side. | Range at file start and end; deleted lines |
| RB-X2 | `diff.snapshot {pr, decision, review}` returns the presented snapshot stored with a past verdict, with the `Changed` against the current decision (B-C6). | Verdict, then stale → snapshot and changes returned |
| RB-X3 | `diff.version {pr}` is a monotonic counter moving with `CURRENT/<pr>`, the review log and the request log; C polls it as it polls `prs.version` (rebuild 6b, D1), no event infrastructure (B-C7). `report.published`, `decision.reviewed` and `decision.clarified` stay descriptions of what moved the counter. | Each of the three moves the counter; no move, no change |
| RB-X4 | `merge_verdict(pr, head)` is readable as rows, one per dimension of the gate table including A's Cycle row: state (`ok`, `warning`, `refused`), reasons, and for each reason whether an override is allowed (B-C8). The merge paths consume the same value. | Row matrix of 04 read on a fixture; same rows as the refusal `prs.merge` gives |
| RB-X5 | **Repository read** (XR-17, C's K-3). `repo.files {repo, rev, under}` returns the file paths of the tree at `rev` under `under`. `repo.file {repo, rev, path}` returns the text; for a committed image (`png`, `svg`, `jpg`) it returns `{mime, bytes}` without UTF-8 decoding, up to a size cap. Both are read-only, not `pilot_only`, no presence; the `repo` must be a declared repository (`needs_declared_repo` in `serve/gate.rs` extended to both); `rev` must be a commit of it; paths are read from git objects, never from the file system. Refusals, each with its own code: `invalid_rev` (empty, starts with `-`, or not a commit of the repository), `path_absent`, `too_large` (image or text over the cap), `not_declared`. | Refusal per code; a file of exactly the cap is returned, one byte more is refused; a path present in the working tree but absent from the commit → `path_absent`; undeclared repository → refused; `rev` `-x` and an unknown sha → `invalid_rev`; a `.png` returns the bytes and `image/png` |

## RB-M · Measurement

| Id | Requirement | Checked by |
|---|---|---|
| RB-M1 | Labelled corpus, labelled before any prediction: body-only compromise, business boundary, architecture change, test removal, cross-file concurrency, cosmetic control; #476 and its stale variant are development cases, never held out. Held-out cases stay outside the repository. | Manifest, label dates |
| RB-M2 | Automated synthetic counterexamples: identical hunks (#478), two decisions in one block, two decisions on one line (accepted limit, measured), valid but irrelevant citation, context change without excerpt change, zone raised without code change, threshold edited twice (`1000`→`5000`→`50000`), rejection carried through stale then withdrawn, rejection inherited by an ambiguous successor, rejected decision split in two with one successor accepted, edit moved to another identical occurrence on the same base (DA-AB01), reordered fragments, equal-content pair with one edited, two reports on one comparison, hostile Git configuration, prompt injection in the analysed code, request on an unexplained line then the line no longer changed (history only), request on a fragment set whose block moves (kept by correspondence), allowed actions per state (no Accept on a line). | Test suite |
| RB-M3 | Scoring reports denominators and misses for the thresholds of AR-5, frozen before the first scored run. | Scorer output |
| RB-M4 | Review events carry timestamps so C can measure reviewer time and excerpts opened. | Event schema |

## Out of the MVP

Transcript evidence (AR-3, the reference type list stays open for it). A general semantic oracle. Symbol mapping beyond Rust (AR-6). Behaviour scenarios beyond before/after. Rendering library (C).
