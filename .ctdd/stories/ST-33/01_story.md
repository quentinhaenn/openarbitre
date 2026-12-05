# Requirements: ST-33, Gesture deposit (forms, categories, typed objects)

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-33; `01_story.md` US-21, US-22, US-24 (and "Arbitrages de Quentin" sections); `02_specs.md` SPEC-US-21/22/24 and every "Arbitrages" section; merged foundation ST-A1 PR 1 (item, edges, caller identity, `Repo` port). Spike S7 (trust and `/tmp` arbitrations) bears on later stories only. Written in English as of ST-02.

## Context

The pilot's agents (any tool, in any session) often need a human to do something only a human can do: authorize a command, act in a third-party console, decide between options. Today these requests are scattered across conversations, verbose, and sometimes impossible to act on. This story lets any agent deposit such a request ("a gesture") through the command line, and lets only well-formed, correctly addressed gestures into the pilot's stack. A gesture that is malformed, mis-addressed or doomed to fail is refused at the door, visibly, and handed back to the agent. Authorization, execution and answers back to the session are other stories (ST-44, ST-36, ST-37).

## Target users

- **The pilot** (Quentin, solo developer driving several agents): sees only gestures worth their attention, each in one clear line.
- **An agent session** (Claude Code or any other tool, launched by OpenArbitre or not): deposits gestures and progress reports, and is told plainly when a deposit is refused and why.

## User Stories

### US-1 : Deposit a gesture from any agent tool (US-21)
**As** an agent session, **I want** to deposit a gesture by the command line, **so that** the pilot sees it in their stack whatever tool runs me.

**Acceptance Criteria:**
- [ ] AC-1.1 : A deposited gesture appears as an item of the stack, with its creator "agents", its origin tool, session and work stream (chantier) named.
- [ ] AC-1.2 : Depositing works on a machine where Claude Code is not installed.
- [ ] AC-1.3 : Every gesture shows its subject on one plain line (repository and object); a title reduced to an identifier or number (e.g. "PR #33") is refused.
- [ ] AC-1.4 : Every displayed gesture shows what it unblocks and which session waits for it.
- [ ] AC-1.5 : A gesture that is not one of the three forms is refused; the refusal stays visible to the pilot in the alerts, outside the stack.
- [ ] AC-1.6 : Until the stack view of ST-06 is merged, the gesture can be listed with the foundation's item listing.

**Cases:**
- Nominal: two sessions each deposit one gesture; two lines appear, each stating subject and what it unblocks.
- Edge: the same gesture deposited twice by the same session leaves a single item.
- Edge: a session whose origin tool offers no way back still gets the refusal on the command line it used.

### US-2 : Report progress without noise, and frame questions as one batch (US-21)
**As** the pilot, **I want** a session's end-of-phase report to add one line per remaining point and nothing else, **so that** reports do not flood my stack.

**Acceptance Criteria:**
- [ ] AC-2.1 : A report with nothing left to do or blocking adds nothing; otherwise it adds exactly one item per remaining point.
- [ ] AC-2.2 : Replaying the same report, including after the session resumed under a new identifier, adds nothing: a point is identified by (work stream, point).
- [ ] AC-2.3 : Two sessions of the same work stream reporting the same point without a key are merged into one.
- [ ] AC-2.4 : The framing questions of one phase end arrive as a single batch (a parent item) and are presented as one unit; a question asked live by an agent stays on its own.

**Edge cases:** an empty report adds nothing and succeeds; a report with a point lacking both key and title is refused.

### US-3 : Three forms, nothing more (US-22)
**As** the pilot, **I want** each gesture to be one of "to authorize", "by hand" or "decision" and to carry only what helps me act, **so that** I understand it in seconds.

**Acceptance Criteria:**
- [ ] AC-3.1 : "To authorize": a non-empty exact command, a scope (draft, pre-production, merge, production; production when absent) and a target (the gesture's repository when absent). Refused when the command is empty, on several lines, longer than the limit, or contains a control character; refused when the scope is unknown (never downgraded). A draft or pre-production scope is accepted only for an operation the pilot declared engaging; a target the pilot declared critical must be of production scope; a merge scope requires a code review as main object. A command naming an executable by an explicit path outside the repository is refused.
- [ ] AC-3.2 : "By hand": 2 to 4 steps and a web address; a one-step or five-step gesture is refused and reported to the session; a non-https or malformed address is not kept: the gesture is shown without address and with an alert.
- [ ] AC-3.3 : "Decision": a question and at least two options with distinct consecutive letters from "a".
- [ ] AC-3.4 : No free justification or interpretation field exists on a gesture; control characters are stripped from every displayed text except an authorizable command, which is never altered.
- [ ] AC-3.5 : Typed objects: a gesture lists the objects it targets (kind, locator, version seen); the first is the main object. Required for a merge or production authorization and for any approval; a malformed locator is refused.

**Edge cases:** an escape character in a title is stripped at display; in a command it refuses the gesture.

### US-4 : Only what the pilot alone can do (US-24)
**As** the pilot, **I want** gestures addressed to me to be limited to what an agent cannot do, **so that** I stop being the bottleneck for agent-doable tasks.

**Acceptance Criteria:**
- [ ] AC-4.1 : A gesture addressed to the pilot has exactly one category among: third-party console, strong authentication, secret value, engaging approval, real decision. Absent or other: refused with the reason and returned to an agent session.
- [ ] AC-4.2 : Form and category must agree: "to authorize" implies engaging approval; "decision" implies real decision; "by hand" implies any category except real decision. Other combinations are refused.
- [ ] AC-4.3 : The category is shown with every gesture addressed to the pilot.
- [ ] AC-4.4 : A mixed gesture (part an agent can do, part only the pilot) is deposited as two gestures: only the pilot's part is addressed to the pilot, and it blocks the agent's part.
- [ ] AC-4.5 : Gestures not addressed to the pilot (addressed to an agent) are kept active and never appear in the pilot's stack.

**Edge case:** a session asks the pilot to close an obsolete change: refused, the action goes back to an agent.

### US-5 : Refuse at the door what cannot succeed (deposit side of RG-25.2)
**As** the pilot, **I want** a gesture that would fail at execution never to reach me, **so that** I never authorize something doomed.

**Acceptance Criteria:**
- [ ] AC-5.1 : A gesture whose working copy is absent, whose tracked files are modified, or whose declared revision differs from the copy's head is refused at deposit, with the reason, and returned to the session.
- [ ] AC-5.2 : The revision is frozen at deposit: the head of the working copy at that moment.
- [ ] AC-5.3 : Every refusal at the door is an alert visible to the pilot and is never silent.

### US-6 : Unverified depositor accepted and marked (RG-21.10, unverified path only)
**As** the pilot, **I want** gestures from sessions OpenArbitre did not launch to be accepted but clearly marked, **so that** I can still use them without mistaking them for verified ones.

**Acceptance Criteria:**
- [ ] AC-6.1 : A deposit not carrying a session identity issued by OpenArbitre is accepted for all three forms and marked "unverified depositor", shown as such.
- [ ] AC-6.2 : When no work stream is known, the depositor names its repository and its working copy (absolute path); the working copy goes through the same checks as AC-5.1.
- [ ] AC-6.3 : A deposit carrying an identity the system does not know is treated as unverified (verification of launched sessions is ST-38a).

## Global business rules

- No gesture ever enters the stack silently or leaves it silently; every refusal is visible.
- The tool checks presence and coherence of what is declared (scope, target, category), not its truth.
- Agents are semi-trusted (threat model): the aim is errors and traceability, not a malicious agent of the same account.
- Deposit is by command line now; the tool server reuses the same actions with no extra code (ST-07).
- Every deposit is atomic: the gesture and its links are written together or not at all.

## Out of scope

- Authorizing, withdrawing an authorization, sending back to an agent, reading answers or outcomes (ST-44, ST-36); executing commands (ST-37).
- Launching sessions, verified identity and "deposit in another launched session's name refused" (ST-38a); "session not found" alert (RG-21.8, ST-38a).
- Reading sources, reconciling "already done" (ST-34); the stack view and its ordering (ST-06).
- Declaring settings (critical targets, engaging operations): they are read here; their management is the foundation's settings action.
- Mutation testing (suspended this sprint; catch-up session at the end).

## Hypotheses

- [HYPOTHESIS] Critical targets and engaging operations are read from the foundation settings; with none declared, every target is non-critical and no draft/pre-production operation is engaging.
- [HYPOTHESIS] Command length limit 200 characters (RG-22.5), one line.
- [HYPOTHESIS] "Plain title" test: refused when, after removing digits, `#`, punctuation and known code-like tokens, nothing readable remains.
- [HYPOTHESIS] "Returned to the session" means: the command exits with a refusal and the reason, and a pilot-visible alert is written; no other return channel exists yet.

## Open questions

- Q1 : the exact plain-title criterion (RG-21.3) and command limit (RG-22.5): confirm the hypotheses above.
- Q2 : "by hand" with category "real decision": refused here (hand steps are not decisions); confirm.
- Q3 : behaviour when settings do not exist yet (no engaging operation declared): refuse every draft/pre-production gesture, as hypothesized, or accept?
