# Requirements: ST-28, what changed between two iterations

Epic 3, story 8 (`.ctdd/cadre/04_plan.md`, "Plan v4.3: by epics"). Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-28; `.ctdd/cadre/02_specs.md` SPEC-US-17 (RG-17.1 to 17.5, INV-76 to 80, CONFLIT-13, AMB-17, AMB-20) and RG-16.4, RG-16.5; `.ctdd/cadre/03_archi.md` (`ecart`, D-5); `.ctdd/stories/ST-26/` (decision ids, `extract`), `ST-64/` (summaries stored by head sha), `ST-27/` (in specification in parallel: the verdict record, see "Assumptions on ST-27").

Names follow the `CONTRIBUTING.md` glossary. New terms: **iteration** (one head of a PR: a stored summary), **delta** (the difference between two iterations), **substance** (the canonical text of the facts a decision rests on, hashed into `digest`), **review** (the pilot's verdict on a decision as written in the decisions file at a head: `accepted`, `rejected`, `to_review`), **lost verdict** (a verdict present at the previous iteration, still live, absent now), **line** (the ordered heads summarized for one branch or PR).

## Context

A PR is rarely read once. The agent pushes, the pilot reviews, the agent pushes again, sometimes with a forced push. Reading 5 decisions again at every push, including the 4 already accepted and unchanged, is the cost this story removes: the pilot sees **what is new, what is gone, what was altered, and what still needs a verdict**. The same comparison catches the quiet failure of D-5: acceptances live in the branch's decisions file, and a forced push can erase it without a sound (CONFLIT-13). The delta says it out loud: "N acceptances lost".

Size **M**, zone Core / Full for the comparison (it decides what the pilot is told is already settled: a wrong "settled" hides a change from review), Gen for the wiring (the sheet).

## Users

The **pilot** reading a PR iteration in the PR panel (ST-53) or with `arbitre diff delta`; the **agent** that pushed, reading the same delta to see what the pilot will have to re-read.

## User Stories

### US-1: the delta between two iterations (AC-17.1)
**As** a pilot, **I want** the decisions added, removed and modified since the previous iteration, **so that** I read only what moved.
- [ ] AC-1.1: given the stored summaries of two heads of one PR, the delta lists `added` (id in the new head only), `removed` (previous only), `modified` (same id, different substance).
- [ ] AC-1.2: a shift of lines alone modifies nothing: same id, same substance, only `locations` differ (INV-76, AMB-17).
- [ ] AC-1.3: a change that keeps the sentence but alters the facts (`regex = "1"` to `"2"` to `"3"`, both `changes dependency "regex"`; one signature edited in a pub fn) is `modified`: the comparison is on substance, not on the summary text.
- [ ] AC-1.4: first iteration (no previous head on the line): every decision is `added`, `first` is true; verdicts valid in the head's file still settle.
- [ ] AC-1.5: same result whatever the history that led there: rebase, squash, forced push (INV-80). Only the two stored summaries count, never the git graph between them.

### US-2: what is settled is not shown again (AC-17.2)
**As** a pilot, **I want** an accepted, unchanged decision not to come back as "to read", **so that** the second push costs me the second push, not the whole PR.
- [ ] AC-2.1: accepted at the previous iteration and unchanged (same digest): in `settled`, not in `to_review`.
- [ ] AC-2.2: accepted then modified: in `to_review` and in `reopened`, whatever the decisions file at the new head still says (INV-78). A verdict binds the substance it judged.
- [ ] AC-2.3: added, or modified, or never judged: in `to_review`.
- [ ] AC-2.4: rejected and unchanged, still present: stays `rejected`, in `settled` (AMB-20: a rejection that never left keeps its state).

### US-3: a rejection that comes back is flagged (AC-17.3)
**As** a pilot, **I want** a decision I rejected earlier and that reappears after an absence flagged explicitly, **so that** it does not slip through as new.
- [ ] AC-3.1: id absent at the previous iteration, present now, with a `rejected` verdict in the new head's decisions file: listed in `reappeared` (and in `added`); its state stays rejected (RG-17.4, INV-79, AMB-20).
- [ ] AC-3.2: it needs the rejection to be remembered: the decisions file keeps the block of a decision that disappears (requirement on ST-27).

### US-4: lost verdicts are said aloud (CONFLIT-13)
**As** a pilot, **I want** to be told when verdicts I gave are gone from the new head, **so that** a forced push cannot erase my review silently.
- [ ] AC-4.1: a verdict (`accepted` or `rejected`) present at the previous iteration for an id still live now, that still applied (same substance) and has no block for that id in the new head's file: in `lost`, with what it was. The text says `N acceptances lost` (and `M rejections lost` when there are some), naming the previous head.
- [ ] AC-4.2: lost decisions are in `to_review` (they go back to review; no reconstitution, CONFLIT-13 as arbitrated).
- [ ] AC-4.3: an explicit revoke (a block set back to `to_review` by the pilot) is not a loss; a decision removed by the new head is not a loss.
- [ ] AC-4.4: the decisions file entirely absent at the new head while the previous had verdicts: every live verdict is lost, counted.

### US-5: which iteration is "the previous one"
**As** a pilot, **I want** the previous iteration found for me, forced push included, **so that** I do not have to dig a sha out of the PR timeline.
- [ ] AC-5.1: `arbitre diff delta` of a head compares with the head summarized just before it on the same line (the branch of the working copy, or the PR for `--pr`), even when that head is no longer an ancestor.
- [ ] AC-5.2: `--since <sha>` overrides.
- [ ] AC-5.3: no head before it on the line: first iteration (AC-1.4). A `--since` with no usable summary: an explicit refusal, never a silent "first".
- [ ] AC-5.4: it is a pure read: nothing stored, nothing fetched.

## Business rules (global)
- The delta never changes a verdict, a decision, or the summary's verdict. It informs; the merge gate does not read it (INV-72's spirit).
- Decisions are compared by id, substance by digest. Ids are opaque (ST-26).
- A summary without decisions (change too large, or stored before ST-26) cannot be an iteration: refusal naming which one.

## Assumptions on ST-27 (in specification in parallel on `st-27/story`, no sheet at the time of writing)
- [HYPOTHESIS] A verdict is `{state: accepted|rejected|to_review, id, digest?, by, at, note}`, keyed by repository, branch (or PR) and decision id, **written in `.arbitre/decisions/<branch>.toml`** (D-5, ratified), versioned with the branch, one block per decision.
- [HYPOTHESIS] ST-27 exposes a pure reader `reviews(file text) -> map id -> state`, and the writer never deletes a block: a revoke sets `to_review`; the block of a decision that vanished stays.
- If ST-27 stores verdicts elsewhere (the store, keyed by repo, PR and id), ST-28 changes in one place: where the snapshot of reviews is read at `summarize` time (T-5). The delta kernel does not change.
Listed as requirements in `02_specs.md` "Requirements placed on other stories"; re-read when ST-27's PR lands.

## Out of scope
- Writing verdicts, revoking, reconstituting lost ones (ST-27; CONFLIT-13 says no reconstitution).
- Rendering on the PR (ST-29), the AI decisions (ST-31).
- A diff between non-adjacent iterations beyond a given `--since`; a history list of all iterations.
- Comparing across different bases (a moved target branch): not reported.

## Questions for Quentin (defaults taken, `arbitrations.md`)
- A-1: what counts as modified: a digest of the facts (default) or the summary text only.
- A-2: how the previous iteration is found: a stored line per branch or PR (default) or an explicit `--since` only.
- A-3: does a changed decision lose a rejection too (default: yes) or only an acceptance.
- A-4: lost rejections counted with lost acceptances (default: yes).
