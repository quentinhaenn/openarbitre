# C · Framing 3 — Requirements and contracts

[References](02-references.md) · Each requirement is testable. The "Checked by" column says how: **unit** is a pure `.ts` test (`node --test`), **render** a component test or a browser check on fixtures, **journey** a pilot session in C7. C presents; it never decides what is true. Semantics belong to A (work, transitions, laws engine) and B (reports, decisions, evidence).

## RC-W · Watch (attention)

| Id | Requirement | Checked by |
|---|---|---|
| RC-W1 | Every ask row shows kind (word and glyph), verb and object, a one-line reason, owner, age and the actions A allows for it. An ask with no reason from the engine shows "no reason given" rather than nothing. | unit on fixtures |
| RC-W2 | The bands are *Yours*, *Waiting on others*, *Under way* and *Settled today*. A blocked ask and an ask waiting for a peer are never in the same band. | unit |
| RC-W3 | Order inside *Yours*: critical targets (an ask whose object is in a Full zone, or that blocks a merge), then the number of items blocked (descending), then age. The order is total and deterministic. | unit with ties |
| RC-W4 | A snooze defers, never hides (Codex DA-C05): a snoozed ask stays counted in Needs you and listed under "Snoozed" with what will wake it; a mandatory kind (approval, question, error, recheck) also shows what it blocks. A snoozed ask wakes on a new event on its object. | unit |
| RC-W5 | Expanding a row shows layers 1–2 of its object in place. Acting from the expansion uses the same verbs and presence rules as the object frame. | render |
| RC-W6 | Every count comes from `counters.ts`, and a count shown in two places is the same number (extends R-CNT-1 to sessions and stories). | unit guard |
| RC-W7 | An autonomous session shows role, story, phase, last event and the time since it. A session past A's silence threshold appears in *Yours* as recheck. | unit |

## RC-F · Object frame and depth

| Id | Requirement | Checked by |
|---|---|---|
| RC-F1 | Every object (story, PR, decision, rule) opens in one frame with a title, status, actions and the layer bar Gist · Behaviour · Grounds · Source. | render |
| RC-F2 | The layer, the selected item and the scroll position are in the URL or the history state. Back returns to the same place. | unit on route state; render |
| RC-F3 | Every statement carries its register (fact, intent, reading, unknown) as a glyph and a word. It is never shown by colour or italics alone. | unit mapping B bases → register |
| RC-F4 | Unknowns and open questions appear at layer 1. | render |
| RC-F5 | "Show in source" from any statement opens layer 4 at the exact range, and returning restores the previous layer and scroll. | render |
| RC-F6 | Every engine output shown carries its age and revision. A stale or superseded output says so in words and offers the action that refreshes it. | unit |

## RC-R · Review by decision

| Id | Requirement | Checked by |
|---|---|---|
| RC-R1 | The report header shows status in words (`complete` → "All analyzers ran", `partial` → "Partial: <limits>", `unavailable` → "Unavailable: <reason>"), the profile, the comparison and the line accounting. The words "complete review", "fully covered" and "safe" never appear. | unit on the wording function; grep guard |
| RC-R2 | `unavailable` shows no decision list and no residuals, and implies nothing. `complete` with zero decisions still lists blocks and residuals. | unit, two fixtures |
| RC-R3 | The body order is: decisions by importance, unaddressed observations, unexplained and partial lines, mechanical changes (collapsed), with the full diff one key away. | render |
| RC-R4 | Evidence with role `contradicts` is shown before `supports` and is counted on the decision's row. | unit |
| RC-R5 | Each evidence item shows all its qualifications with their scope. A `resolved` excerpt is never labelled as fact. Model-only evidence reads as "Anvil reads". | unit |
| RC-R6 | Excerpts show old and new sides with gutter signs, unchanged context in a lighter tone, and expanders of context in both directions. The full file at both revisions and the raw PR diff are reachable from every decision. Three depths: a preview in the side panel, the excerpt with context **at full width in the main column** (MVP, Codex DA-C11), the full file or raw diff. | render on #476 fixture |
| RC-R7 | Accept, Reject (one-line reason, ≤ 200 characters, no control character), Ask (question) and Acknowledge (withdrawn rejection) send the decision id, the **review revision shown** and the **PR head shown** (B refuses a verdict on a stale head). Every verdict control names its object in its own label, in the fixed bar and at 390 px too ("Accept this decision · read lock"), so the pilot can always answer "what did I just authorise?" (Codex DA-C01). The verdict controls sit after the grounds (C-AR-3); the grounds-opened state is keyed by PR × decision × review revision × head and resets with a new head (DA-C06). | unit on payload; render |
| RC-R8 | A `stale` decision opens on "What changed since you accepted", built from B's `Changed`, with the previous presented snapshot. A `withdrawn` decision shows its last state and reason. | unit on fixtures 5 |
| RC-R9 | Partial and unexplained lines stay listed when every decision is accepted. Accepting a decision is never blocked by an unexplained line elsewhere: an unexplained change has its own actions (examine, ask the coder to explain, ask for a revert) and no Accept, and the merge state is a separate line that comes from the common A × B verdict, never from a decision verdict (Codex DA-C02). Counts are in changed lines, not fragments. After a verdict, a one-line receipt names the object, the head, and what still blocks the merge. | unit |
| RC-R10 | The gate panel lists each of B's dimensions with its state and, where B allows it, an override with a reason per refusal. Merge is off while freshness fails. | unit on the gate table fixture |
| RC-R11 | A clarification shows its question, its request id, its state (open, answered, answered for an older revision) and the answer. It survives a reload. | unit; journey with A5 |
| RC-R12 | The PR list keeps the triage groups and sort modes of ST-183. A column whose value is the same for every visible row is hidden (for example "impact unknown"). | unit |

## RC-B · Bench (behaviour)

| Id | Requirement | Checked by |
|---|---|---|
| RC-B1 | Each row of the Bench carries its provenance: `executed` (run, revision), `generated` (compiler boundary example), `declared` or `inferred` (from B), or `entered` (pilot). | unit |
| RC-B2 | Current and proposed outcomes are shown side by side for the same inputs. A row whose outcome cannot be computed says "not evaluable" and shows no value. Three provenances never look alike (Codex DA-C07): *declared* (an example someone wrote), *evaluated* (computed from the rule), *executed* (a test ran on the product); each has its mark and word. When the engine cannot evaluate a proposed rule, the Bench shows the degraded state with its reason and the declared examples only. | unit |
| RC-B3 | A list of situations **not covered** is shown with the examples. It is empty only if the engine states so. | render |
| RC-B4 | No row is invented by the UI. Without a source, the layer says "No behaviour example". | unit on an empty fixture |

## RC-L · Laws: reader and editor

| Id | Requirement | Checked by |
|---|---|---|
| RC-L1 | `.law` source is highlighted by token class (keyword, rule id, title, term, operator, literal, comment) with a tokenizer whose keyword list is checked against the compiler's (45 keywords today, `crates/ctdd/src/lex.rs`). | unit comparing lists |
| RC-L2 | Diagnostics are shown on their range (start and end) with code, kind and message, and listed in a panel that moves the cursor. Diagnostics outside the text are listed separately. | render |
| RC-L3 | Names resolve through the `.spec` (`\resolve`) to their Rust item, and rules list their tests (`\checks`). Go to definition and hover work by keyboard. | unit on the `.spec` parser |
| RC-L4 | Each rule shows its verdict as a hallmark: result, activations versus minimum, tests run, revision and age. `vacuous`, `missing`, `drift`, `not_run` and `none` never look like success. | unit |
| RC-L5 | A draft is tied to a base revision of the file in a named worktree. Unsaved changes are marked. Discard needs one confirmation. Leaving with unsaved changes asks. | unit on the draft reducer |
| RC-L6 | Save is explicit, writes only to the named worktree, sends the expected base revision, and is refused on conflict. On refusal a three-way view (base, theirs, mine) opens. Nothing is written to `main`. | unit; integration with A4 |
| RC-L7 | After a save, verdicts of the rules whose hash changed read "stale: law changed" until the next verify. | unit |
| RC-L8 | Locked skeletons open read-only with the holder named. A save asks for the presence window at the save button. | render |
| RC-L9 | The generated `.spec` is viewable, read-only, and labelled generated. Authored text and generated reading are labelled differently. | render |
| RC-L10 | Compile (check), test coverage (activations) and formal proof are distinct words and hallmarks. | unit on labels |

## RC-D · Documents

| Id | Requirement | Checked by |
|---|---|---|
| RC-D1 | The Markdown reader renders headings, paragraphs, lists, **tables**, links, emphasis, inline code, code blocks and blockquotes as data, never as HTML (R-UI-8 kept). | unit on real `.ctdd` files |
| RC-D2 | It has an outline, anchors per heading, and a source toggle that keeps the position. | render |
| RC-D3 | Relative links to other cycle documents open in the frame. External links open outside, marked as such. | unit |

## RC-V · Identity and accessibility

| Id | Requirement | Checked by |
|---|---|---|
| RC-V1 | Parchment and Forge meet 4.5:1 for text and 3:1 for hallmark rims and focus rings. The test extends `theme.test.ts` to the new roles. | unit |
| RC-V2 | Every moment of the motion catalogue has a still equivalent, and nothing moves with reduced motion or `no-anim`. Nothing loops. | render with emulated preference |
| RC-V3 | Every action is reachable by keyboard, focus is visible, and new asks and finished verifications are announced politely. A setting turns single-key shortcuts off (WCAG 2.1.4). | journey (keyboard only) |
| RC-V4 | At 390 px wide, the Watch, a decision and a rule are usable: one column, no horizontal scroll except inside code. | render at 390 px |
| RC-V5 | No component uses a palette name (zinc, amber…) or a hex value (R-UI-1 kept); a grep guard covers the new folders. | grep guard |

## Round 2 · Modules the pilot found missing (2026-12-19)

**Scope after the devil's-advocate review (pilot decision, 2026-12-19).** The MVP keeps **RC-PR (pull requests), RC-T (terminals) and RC-C (talk)**: they rest on what exists (`prs`, the xterm terminal, agent sessions). **RC-P (agenda and load), RC-K (knowledge) and RC-G (Ask Anvil) move after the study**: A's brief plans none of their sources, and Ask Anvil would add a second AI to the treatment arm only, so a gain could not be credited to decision review. They stay specified here for later.

### RC-P · Agenda and load — after the study

| Id | Requirement | Checked by |
|---|---|---|
| RC-P1 | Every screen shows today's load in one line: minutes asked of the pilot against review time left, and the word "over" or "fits". | render |
| RC-P2 | The Agenda shows the day (meetings, focus, off), the demand list with minutes and why each is due today, and Anvil's proposals to close the gap, each with its consequence as a reading. Apply and Dismiss are pilot actions; nothing moves on its own. | journey |
| RC-P3 | The week shows each work item's phases by day, with blocked lanes in attention and their blocker named. | render |
| RC-P4 | Agent slots in use and the quota used are shown with their reset time, in words. | render |

### RC-PR · Pull requests

| Id | Requirement | Checked by |
|---|---|---|
| RC-PR1 | Every PR of the project shows one state among draft, open, queued, merged, closed, with conflicts as a separate mark. | unit on the state mapping |
| RC-PR2 | Each check is named with its state (pass, fail, running with progress, skipped, suspended, not run). A suspended check says why. | unit; render |
| RC-PR3 | The merge queue position (only if A exposes it: `prs` has none today), the review state and the gate sentence (from B-C8) are on the row. | render |
| RC-PR4 | A PR with a decision report opens its review in one action. | journey |

### RC-K · Knowledge — after the study

| Id | Requirement | Checked by |
|---|---|---|
| RC-K1 | Knowledge is searchable from every screen; results are grouped by type (term, rule, decision, note, story, person). | journey |
| RC-K2 | An entry shows its source and its recorded links; a link opens the linked rule, decision or story in its place. | render |
| RC-K3 | A map of links, when shown, has a text equivalent listing the same entries and links. | a11y check |

### RC-T · Terminals

| Id | Requirement | Checked by |
|---|---|---|
| RC-T1 | Each agent session's terminal is one key away from every screen, read-only, with the session's state as a rune and a word. | journey |
| RC-T2 | The pilot has their own shell in the same dock. Agent output is never written into it. | render |

### RC-C · Talk with agents

| Id | Requirement | Checked by |
|---|---|---|
| RC-C1 | A thread per agent session, tied to its work item, reachable from the object in focus and from the session. Blocked threads come first. | journey |
| RC-C2 | Talking authorises nothing: an answer that unblocks a session is a pilot action with presence, and a decision is still a button. | unit on the action mapping |
| RC-C3 | A message may cite a knowledge entry, a rule or a decision; the citation opens it. | render |

### RC-G · Ask Anvil (general agent) — after the study

Ask Anvil sends the screen's context and project content to a model: it is the one place where content leaves the machine, against RC-M2's spirit, and it must say so where it is opened. Its read-only limit is enforced on the server by the tools the agent may call (an authorization change, so a full cycle), not by a UI test.

| Id | Requirement | Checked by |
|---|---|---|
| RC-G1 | One key (`/`; `?` shows the key hints) from every screen opens Ask Anvil with the screen in focus as context: place, object, layer, selection. | journey |
| RC-G2 | Each answer is a reading: it is labelled "Anvil reads", cites what it read, and offers no action that writes. | unit; render |
| RC-G3 | Each screen offers one or two suggested questions about what it shows. | render |
| RC-G4 | The question, the context sent and the answer are recorded locally with RC-M's events. | unit |

## RC-M · Measurement (local, for the study)

| Id | Requirement | Checked by |
|---|---|---|
| RC-M1 | C records locally: layer changed, excerpt opened, context expanded, full diff opened, time with a decision visible, verdict and snapshot, clarification asked. Each event carries decision id, review revision, PR, head and time. | unit on the event builder |
| RC-M2 | Nothing leaves the machine. The pilot can see, export and turn off the log. | review of network calls; render |

## Contracts needed from A

| Contract | Content C needs | For |
|---|---|---|
| **A-C1 Ask list** | Per ask: id, kind (`decide`, `review`, `unblock`, `recheck`, `validate_phase`), object ref, reason text, owner (pilot, agent, human), blocking (ids of blocked tasks or work items), waiting-on (who, since), critical flag, created and updated times, and **allowed actions** with their input schema. One read, versioned like the snapshots (`version`, `fetched_at`). | Watch (C5) |
| **A-C2 Session summary** | Role, work item, phase, state (`working`, `waiting_pilot`, `waiting_peer`, `blocked`, `silent`, `exited`, `failed`), last event (kind, time), silence threshold | Watch band *Under way* |
| **A-C3 Transitions** | For a work item or phase: last transition (actor, time, from → to), refusal reasons when an action is refused (machine id plus a human sentence) | Frame status, refusals |
| **A-C4 Law status v2** | Per domain: source with base revision, diagnostics with **start and end** (line, col), structured verdicts (`id`, `result`, `activations`, `min_activations`, `tests_run`, `revision`, `at`), `\resolve` and `\checks` as fields, boundary examples per rule (`\example`) with their mark (in, out, probe), lock holder | Law reader, Bench (C4) |
| **A-C5 Law save** | `law.save {repo, worktree, path, base_revision, text}` → saved revision or `conflict {theirs}`; refuses `main`; pilot-only. `law.check {text}` → diagnostics without writing. | Law editor (C4) |
| **A-C6 Clarification routing** | Where a clarification went (session id or "open to any author"), its state, and the answer event | Review (C6), with B's events |
| **A-C7 Rule evaluation** (optional for the MVP) | Evaluate one rule on explicit inputs, current and proposed text, returning outcome or "not evaluable" | Bench, pilot-entered values |
| **A-C8 Agenda and load** (round 2, after the study) | Today's events (from, to, kind, title), review time left, the demand: per ask its minutes estimate and whether it must be done today, agent slots in use, quota used and reset time. Proposals, if A makes them: action, minutes freed, consequence as a reading. | Load line, Agenda |
| **A-C9 PR status** (round 2, MVP: fields `prs` already has; queue position only if A adds it) | Per PR: number, title, branch, author, state, conflicts, queue position, review state, and its checks (name, state, detail, progress) | Pull requests |
| **A-C10 Session streams** (round 2, MVP: the existing terminal stream and session messages) | A session's terminal output (read-only stream) and its conversation thread (messages, author, time, citations), with send for the pilot | Terminals, Talk |
| **A-C11 Ask Anvil** (round 2, after the study) | `assistant.ask {question, context}` where context names place, object, layer and selection; returns answer text, citations and the register `reading`. Read-only tools only. | Ask Anvil |
| **A-C12 Knowledge read** (round 2, after the study) | Search with type filter, an entry with source, and its links | Knowledge |

## Contracts needed from B

B's report contract v1 (its architecture document in PR #486 (`.ctdd/cadre/mvp/decision-diff/04-architecture.md` on B's branch, not on this one)) covers most of C's needs. C asks for these additions or confirmations:

| Contract | Ask | Why |
|---|---|---|
| **B-C1 Fixtures early** | The six JSON examples as files on B.1's branch, including two reports on one comparison (already promised) | C2 and C6 prototype on them |
| **B-C2 Excerpt text** | Either the report carries the text of each evidence range (old and new), or a read action `diff.excerpt {repo, ref, path, side, range, context}` returns it with surrounding lines on demand | Excerpts and context expanders without a full checkout in the UI |
| **B-C3 Display order** | A stable order of decisions (importance, then first fragment position) or permission for C to sort with a documented rule | Deterministic display |
| **B-C4 Statement level** | `before`, `after`, `rationale` and `risks` as `Stmt` with basis and support (present). Confirm that `questions` become `Stmt` with basis `unknown`, or stay strings. | Register marks |
| **B-C5 Behaviour rows** | Optional `situations: [{inputs, before, after, basis}]` on a decision when the model or a test states one | Bench layer of a decision |
| **B-C6 Review snapshot read** | Read the presented snapshot of a past verdict | "What changed since you accepted" |
| **B-C7 Event stream** | `report.published`, `decision.reviewed`, `decision.clarified` readable through the version-poll pattern of chantier 6b | Live refresh, motion moments |
| **B-C8 Gate table read** | The gate's dimensions and states for a PR and head, as computed by the server, with override eligibility per reason | Gate panel, so the UI never recomputes the gate |

**Study comparability.** Terminals and talk exist in the control arm too (orchestre). Only measures both arms can produce are compared; RC-M's events that have no control counterpart are descriptive only.

## Phenomena that must be measurable

Time to the first verdict per decision; number of excerpts opened and context expansions per decision; full-diff openings; layer changes; verdicts reversed later; clarifications asked and their round-trip time; asks handled from the Watch without opening the frame; stale decisions re-reviewed versus overridden. All are local (RC-M).

## Out of the MVP

A general behaviour simulator; knowledge graph merge into the Register; the four generic themes' visual polish; notifications outside the browser; ornament level 3 as a default (C-AR-14); Anvil's own load proposals (RC-P2 proposals) and the knowledge map (RC-K3) if C-AR-15 keeps them after the study; autocompletion in the law editor beyond names from the `.spec` (see 07, C4 optional task).
