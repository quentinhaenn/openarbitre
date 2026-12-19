# C · Framing 2 — References

[Audit](01-audit.md) · Every URL was consulted on 2026-12-19. **Verified** means read in the source; the pages were read through a fetch tool that summarises them, so quoted phrases are as relayed. **Interpretation** is our inference. A reference that could not be read is marked and is not cited as evidence. We borrow principles only: Anvil keeps its own look.

## T3 Code — attention across many agents

- Sources: [t3.codes](https://t3.codes/), [docs](https://t3.codes/docs/), [thread sidebar](https://t3.codes/docs/thread-sidebar), [activity log](https://t3.codes/docs/activity-log), [notifications](https://t3.codes/docs/mobile-notifications), [repository](https://github.com/pingdotgg/t3code).
- **Verified: the sidebar.** It has sections Pinned, Active, Settled and Snoozed. Settle moves a finished thread out of the way, automatically after 7 idle days or on merge or close. A snoozed thread keeps working and "wakes early for approvals, questions, errors, or new messages".
- **Verified: chat detail levels.** Tool calls in the chat have four levels, from Show all to Zen. "Approvals, questions, and errors always appear in every mode."
- **Verified: notifications** fire when agents "finish, fail, or need your approval or input".
- **Verified: per thread** there is a worktree and branch, and diff review happens before push.
- **Interpretation.** Attention is organised by *interrupt class*, not by object type. The interrupts are fixed and everything else is dial-able.
- **Take:** interrupt classes that can never be hidden, and snooze that wakes on an event, never on time alone.
- **Adapt:** T3's unit is the thread. Anvil's queue unit is the *ask* (see 04): a decision, a review, a blocker or a stale verdict, each linked to its work item.
- **Reject:** diff-first review. T3 reviews code, and Anvil must review decisions first.

## Conductor — fluidity of parallel workspaces

- Sources: [conductor.build](https://www.conductor.build/) and [docs](https://www.conductor.build/docs/). The diff viewer and checkpoint pages were listed but not read, so we make no claim about them.
- **Verified.** Each task gets its "own workspace, branch, files, terminal, diff, and review path". The flow is review diff → PR → merge → archive.
- **Take:** a unit of work carries its own review path to an explicit end state.
- **Adapt:** in Anvil the end of a review writes reviews and memory, not just "archived".
- **Reject:** nothing on this evidence. Checkpoint features are unverified.

## Zed Delta — conversation and code

- Source: [Introducing Delta](https://zed.dev/blog/introducing-delta) (blog of 2026-08-12, private beta).
- **Verified.** Delta "keeps code and conversations connected". Comments stay "anchored to the code as it evolves". Edits and conversations between commits are kept with the code, so an agent can explain them later.
- **Interpretation.** It is the closest sibling of "decision as unit of memory": provenance below the commit.
- **Take:** anchors that survive line movement. B already defines this with `same`/`moved` correspondence.
- **Adapt:** Anvil's record is a curated decision with typed evidence in the user's own store. It is not a replicated conversation.
- **Reject:** the transcript as the record. Transcripts are also out of B's MVP (AR-3).

## Stately — simulate mode

- Source: [Simulate mode](https://stately.ai/docs/simulate-mode).
- **Verified.** "Any possible events that can be triggered are highlighted". The event log lists each event and its target state, and selecting an entry "returns you to that point". Simulation is unavailable while the machine has errors.
- **Take:** show only the legal next moves, an ordered log and click-to-rewind. No simulation of a law that does not compile.
- **Adapt:** Anvil compares two versions on the same inputs, current rule versus proposed rule. Stately does not do this, as far as the page shows.
- **Reject for the MVP:** a general simulator. The Bench is limited to explicit examples (see 04).

## Kiro — specs

- Sources: [Specs](https://kiro.dev/docs/specs/). The EARS details come from search results, not a page read in full.
- **Verified.** Three documents: requirements (user stories, acceptance criteria), design, and tasks with status. Parent tasks complete with their sub-tasks. "Run all" runs independent tasks in waves. A review mode comments on passages of the spec documents.
- **Take:** comments anchored to a passage of a cycle document, and requirement → task navigation.
- **Adapt:** the chain becomes story → rule (`.law`) → tests → code, because the compiled law is the source of truth and prose is a view of it.
- **Reject:** documents as the sole truth.

## Linear — triage and restraint

- Sources: [Triage](https://linear.app/docs/triage), [Why is quality so rare](https://linear.app/now/why-is-quality-so-rare). Claims about density and speed are from memory, unverified, and are not used.
- **Verified: triage.** Triage is an intake reviewed before the workflow. It has accept, decline, duplicate and snooze, each with a shortcut. Snooze lasts "until a time you choose or until new activity occurs".
- **Verified: the essay.** "Technology makes it faster to build, but harder to care."
- **Take:** a small closed set of verbs, one key each, and a snooze that wakes on activity.
- **Adapt:** a rejection or a clarification always carries a reason (B: RB-L1).
- **Reject:** pre-filled verdicts suggested by a model. They would hollow out the ownership the study measures.

## Lovable — non-technical users

- Sources: [docs](https://docs.lovable.dev/). The Build, Chat and Plan modes and the preview toolbar come from search results.
- **Verified (landing page).** It targets PMs, designers and founders. A project holds "its project chat, preview, code, and version history".
- **Verified (via search).** Plan mode "writes a structured plan… You edit and approve it" and never edits code. The preview toolbar lets you "point at what you want to change".
- **Take:** an explicit mode that cannot write, and an approval gate on a plan.
- **Adapt:** "point at the result" becomes "point at a behaviour (a row of the Bench) and ask why".
- **Reject:** hiding the source. The pilot must always be able to reach the rule text and the code.

## Rattle — guarantees and assumptions

- Source: [anthropics/rattle](https://github.com/anthropics/rattle), public, Apache-2.0, research preview.
- **Verified.** Contracts (`requires`/`ensures`) become proof obligations. It has an explicit trusted base: the frontend is trusted, the checker is unverified, FFI is taken as axioms, and unproved code has no guarantee. The open questions include "contract legibility".
- **Interpretation.** It is not a UX model. It is a *rhetoric of guarantees*: what is proved, on what it rests, what is not covered.
- **Take:** every guarantee shows what it rests on and its scope. "Not covered" is a visible state, never green.
- **Reject:** proof-assistant syntax as a pilot-facing language.

## Outside developer tools

| Reference | Verified | Take for Anvil |
|---|---|---|
| [Bret Victor, Explorable Explanations](https://worrydream.com/ExplorableExplanations/) | "A written argument whose assertions are backed by explorable computational models"; "the author holds up their end of the conversation" | The Bench is a guided argument with a live model inside the prose, not an open sandbox |
| [Ink & Switch, Local-first software](https://www.inkandswitch.com/essay/local-first/) | Ideals including "No spinners", "The Long Now", user ownership | Instant local reads. The record must stay readable for years, as text in the user's store. |
| [Hypothes.is](https://web.hypothes.is/about/) | Highlight and comment over the content itself | Questions and clarifications are anchored on the excerpt they concern |
| [Butterick, line length](https://practicaltypography.com/line-length.html) | 45 to 90 characters per line | Prose measure ~66 characters. Code panes are exempt. |
| **Hallmarking** (assay offices: maker's mark, standard mark, assay office mark, date letter), from memory, unverified as a citation | — | The **hallmark** as Anvil's guarantee glyph: who made it, which engine checked it, on which revision, with what result (see 05) |
| **Clinical and aviation handover** (I-PASS, ATC position relief briefings). The pages did not load: unverified, not cited. | — | Candidate for the Relève's structure, to verify in C2 if adopted |

[Apple HIG Motion](https://developer.apple.com/design/human-interface-guidelines/motion) did not load, so the motion rules in 05 rest on WCAG 2.2 SC 2.3.3 and `prefers-reduced-motion` only. Graphite and Reviewable were not read.

## Cross-cutting lessons

1. Interrupt classes are fixed and never hidden. Everything else is dial-able (T3).
2. Reading depth is chosen by the reader, from gist to full trace (T3 levels, Lovable modes, Explorable Explanations).
3. Snooze and settle wake on events, not on time alone (T3, Linear).
4. A small closed verb set with one key each, and a reason for every refusal (Linear).
5. Behaviour is understood through legal moves, a log and two versions compared on the same inputs (Stately, adapted).
6. Anchors survive change, and the record stays in the user's hands (Delta, Ink & Switch).
7. Every guarantee states its base and its scope, and "not covered" is visible (Rattle).
8. No surveyed tool checks that the human understood what they approved. That gap is Anvil's reason to exist, and the study measures it.
