# C · Framing 4 — Information architecture

[Requirements](03-requirements.md) · Starts from the pilot's questions, not from the engine modules. Vocabulary is set at the end. The three working names stay in French here (*la relève*, *le banc d'essai*, *le registre*). The English UI words, after consolidation: **Needs you**, **Bench** and **Knowledge**, in four places (C-AR-6, see the map at the end).

## The questions and where they are answered

| Pilot question | Today | Proposed answer | Depth |
|---|---|---|---|
| What waits for a decision from me? | Cockpit rows without reason | **Needs you**, band "Yours": one row per ask, with verb, reason, what it blocks and allowed actions | Gist in the row |
| What works on its own? | "0 working" card; Agents page | **Work**: role, story, phase, A's lifecycle word, last sign and its age | Row, then the session |
| What is blocked and why? | Not shown | **Needs you** and **Work**: a blocked item carries its condition and its owner (A's `blocking`). What the pilot owns and what someone else owns are never mixed. | Row → story |
| What did this agent really change? | File names | **Review**: decisions first, then residuals (changed lines no decision explains), then the full diff | Decision → excerpt → diff |
| Which important decisions were made? | Decision cards with a summary | **Review** (per PR, the decision frame) and **Knowledge** › Decisions (records with their reasons) | Gist → grounds |
| What is guaranteed? | Verdict badges | **Hallmarks** on rules and decisions, each with its scope, revision and what it rests on | Hallmark → proof layer |
| What remains uncertain? | Not shown | The *Unknown* register (see below), residuals, `partial` reports, rules not covered | Always visible at gist level |
| Why does my product work this way? | Knowledge list | **Knowledge** and **Laws**: documents, diagrams, decision records, the graph; rule → "Explained in" → tests | Rule → history |
| What will my decision change? | Not shown | **Bench** layer of the ask or decision: the same inputs under current and proposed behaviour | Behaviour layer |
| How do I resume or redirect work? | Agent bubble, Launch | Ask actions (A's allowed transitions) and *Redirect* on the work item, with a reference attached | Row or object |
| *Round 2* · Can today's load fit, and what should move? | Agenda page, no load | **Agenda**: the day (meetings, focus), review time left against the minutes asked, Anvil's proposals to close the gap with their consequence, the week's lanes with blocked work | Load line in the header → Agenda |
| Where is each pull request, and is its CI green? | PR list without CI | **Pull requests**: one row per PR across draft, open, checks, queued, merged and closed, every check named with its state, the gate sentence, conflicts | Row → PR → its review |
| What does the project know about X? | Knowledge list, separate page | **Knowledge**: search, entries grouped by type, the links between them as a map and a list | Entry → linked rule, decision, story |
| What is this agent doing right now? | Agents page, xterm behind a click | **Terminals**: each session's terminal, read-only for agents, plus the pilot's own shell, one key away from every screen | Session → terminal |
| Can I talk to an agent without leaving the object? | Floating bubble | **Talk**: a thread per agent session, tied to the work item, with the blocked ones first. Talking authorises nothing: decisions stay buttons. | Object → thread |
| What is this screen telling me? | Not offered | **Ask Anvil**: a general agent that answers about the screen in focus, cites what it read and never decides | Any screen, one key (`/`) |

## Is the decision the central unit? A critical look

The hypothesis is that the decision becomes the unit of understanding, review and memory. It holds for review and memory and fails for attention and work.

- **For.** A decision is what the pilot must own: it survives the code that implemented it and it carries a reason. B gives it a stable identity, an evidence revision and a review history. The study measures ownership through decisions.
- **Against, as a unit of attention.** Many asks are not decisions. A blocked agent waiting for a credential, a stale verdict, a failed verify, a session that ended without returning, a plan to validate: all of these need the pilot, and none is a product decision. If everything were forced into "decision", the queue would lie about what each item is.
- **Against, as a unit of work.** Work is owned by A: work item, phase, task, session. A decision is born inside work and can be withdrawn when the code moves (B: `withdrawn`, `ambiguous`). A navigation built on decisions would lose its footing each time a decision dies.
- **Against, as a unit of volume.** Extraction proposes candidates. Low-importance decisions would flood a decision-first home.

**Proposal: three linked units, one frame.**

| Unit | Owner | Role in the UI |
|---|---|---|
| **Ask** | A (owed action, transitions) and B (review states) | Unit of **attention**: the row of Needs you. Always says *what kind* of ask it is. |
| **Decision** | B | Unit of **understanding and memory**: what review and Knowledge › Decisions are made of |
| **Rule** | laws (A4 for the engine) | Unit of **guarantee**: what the Bench and hallmarks are about |

A work item (story, PR) is the container. Each object opens in **the same reading frame** with the same depth ladder. The pilot learns one way of reading.

## Organisations considered

| Option | Shape | Verdict |
|---|---|---|
| 0. Today: by module | Cockpit, Agenda, Review, Roadmap, Knowledge, Inbox, Agents… | Answers "what exists". Duplicated navigation and contradicting counts. **Rejected.** |
| 1. Five verbs: *Piloter, Construire, Examiner, Comprendre, Organiser* | Five top sections | Verbs overlap: agents *build* while the pilot *steers*, and examining is a way of understanding. The pilot does not navigate by verb but by "what needs me" and "this thing". It would rebuild the module split under new names. **Rejected as navigation.** The verbs are kept as the *actions* available on an object. |
| 2. Three journeys as three places (Codex prototype) | Relève, Banc, Registre as tabs | Clear and teachable. But the Bench as a separate place separates behaviour from the decision it explains, so the pilot has to carry context across tabs. **Partly kept.** |
| 3. **Recommended: one queue, one frame, one index** | **Watch** (home, attention) · **Object frame** (any story, PR, decision, rule) with depth layers, the *Bench* being the Behaviour layer · **Register** (the index of laws, decisions and knowledge) | Two places and a frame. The Bench is reachable from every ask and decision, without a context switch. Review is the PR object frame. *Grew into four places: see the map at the end.* |

Secondary destinations stay reachable but leave the primary navigation: Agenda, Inbox, Agents (full session list), Settings. Each moves into a "More" group. The project filter becomes a single scope selector; the sidebar project subtree goes.

## The depth ladder

Every object frame offers the same four layers. Each layer is a state of the URL, so switching depth keeps the object, the selection and the scroll position (C3).

| Layer | Content | For whom | Example (link expiry) |
|---|---|---|---|
| **1 · Gist** | One sentence in domain words: what changes, for whom. The epistemic mark of each statement (below). | Everyone | "A reader who opened a shared document before noon keeps reading until 12:15." *(Intent, declared by the spec author agent)* |
| **2 · Behaviour** (*le banc d'essai*) | Concrete situations, current versus proposed, each row labelled by provenance | Domain expert | 11:58 open, 12:01 next page → *now:* refused · *proposed:* served |
| **3 · Grounds** | Evidence with role and support (supports, contradicts, context). Guarantees with hallmarks. Residuals and questions. | Reviewer | REF-01 PASS 14 activations at `f52a…`; TMP-01 *unstruck* (0 of 10); spec line contradicts the proposal |
| **4 · Source** | Excerpts with expandable context, both sides, the full file, the raw diff, the `.law`, the `.spec`, the test | Engineer | `sharing.law` l.14–19, `links.rs` l.88–104, old and new |

Rules: the layer bar is the same on every object. Layer 1 always shows the *Unknown* items, never only in layer 3. Moving down a layer never hides the object's title, status or actions. A link "show in source" from any statement opens layer 4 at the exact range and comes back to the same place.

## Facts, intents, readings, unknowns

The interface must let the reader tell apart what is established, what someone wants, what Anvil infers and what nobody knows. These are four **registers** of text, each with a shape and a word, never colour alone. They map one-to-one onto B's bases (RB-D2, RB-E5).

| Register | B basis | Typography and mark | Wording |
|---|---|---|---|
| **Fact** | `observed`, `executed` | Upright text, a small solid square ▪ with "observed" or "ran" | "observed in the code", "ran: 14 activations" |
| **Intent** | `declared`, `confirmed` | Quoted text with attribution, quill mark | "declared by the agent spec-writer, 18 Dec"; "confirmed by you" |
| **Reading** | `inferred` | Italic, open bracket mark ⟨ ⟩ with "Anvil reads" | "Anvil reads: interaction coverage is lost" |
| **Unknown** | `unknown`, open questions | Hollow diamond ◇ with "unknown", always listed at layer 1 | "Unknown: the measured speed-up. No run is attached." |

When qualifications combine (confirmed intent plus inferred effect), each claim shows its own mark. They are never merged into one level (RB-E5). A Git reference that resolves gives the excerpt a "resolved" mark, never a "fact" mark: a real excerpt can support a wrong claim. That is shown, and it is the reason the Fact mark is reserved for analyzers and runs.

## Needs you (*la relève*)

A handover sheet more than a dashboard: what you take over now, in order.

**Bands, top to bottom.**

1. **Yours** — asks owed by the pilot, ordered by consequence: critical targets first, then asks that block others (with count), then age. Kinds: *decide* (product or phase decision), *review* (PR decisions to judge), *unblock* (an agent is blocked on the pilot: credential, permission, clarification), *recheck* (stale verdict, partial report, failed verify). The kind is a word and a glyph, never a colour.
2. **Waiting on others** — a condition owned by an agent, a provider, another story or the outside (A's `owner`), with who and since when. Not the pilot's to act on. It answers "what is blocked and why" without alarming.
3. **Under way** — autonomous work, one compact line each: role · story · phase · A's lifecycle word · last sign and its age. Silence is an age, never an ask: A has no silence threshold and silence changes nothing (INV-A5). A lost session or an unavailable observation is an ask, because A offers the pilot an action on it.
4. **Settled today** — collapsed by default. What closed, so the pilot can verify the handover.

**Row anatomy.** Verb and object ("Decide: grace period after link expiry") · reason in one line ("REF-01 v2 proposed by spec-writer; blocks 2 tasks of AT-12") · owner and age · allowed actions as the verbs A permits (*accept · reject · ask · open*). Expanding a row in place shows layer 1 and 2 of the object, so the pilot can decide without leaving the queue. Keys: `j/k` to move, `Enter` to expand, `o` to open the frame, letters for the verbs, which match the review verbs.

**What it does not do:** KPI cards, calendar, PR counts as headline numbers. Counts are band headers ("Yours · 4"), all from `counters.ts`; snoozed asks stay counted and listed under "Snoozed" with what wakes them. Asks are derived by C from A's per-work-item conditions and actions, B's outstanding refusals and the existing gestures (08, A-C1); an unrouted clarification is an ask too.

## Review by decision

A PR opens in the object frame. The list and triage stay as today (ST-183 groups), in Work › Pull requests.

**Six notions, never mixed (consolidation, DA-C01, DA-C21).** Every review frame, whatever the PR, shows in this order: the **alert** (why it reached the pilot, with who raised it), the **decision under review** ("Decision n of N"), the **evidence**, the **unexplained changes** (counted in lines, each with its own actions), the **verdict on this decision** (buttons that name their object), and the **merge authorisation** (one line from the common A × B verdict, never a verdict). A part with no data is not drawn.

**Generic rendering.** We do not yet know the range of decisions B will extract from real work, so the frame does not fix a composition per kind of decision. A generic renderer draws what B gives: facts before and after, intent, interpretation, excerpts, evidence, contradictions, guarantees, consequences, unknowns, each in its register. Specialised views (a roles table like #33's permissions, a consequence matrix, a timeline, a diagram) are optional and drawn only from data whose provenance is explicit; C never invents content to fill a layout.

**Report header** (always visible): the status in words — "All analyzers ran", "Partial: interpretation offline", "Unavailable: change too large". The profile (deterministic or enriched). The comparison (base `87f4fefe` → head `2ee6b939`). Line accounting: "39 changed lines · 39 cited · 0 unexplained". It never says "complete review" or "fully covered". A visible note says that a complete report means the expected analyzers finished, not that every decision was found (RB-R2).

**Body order.**

1. **Decisions**, importance first, each a row: gist · category · importance · review state · counts of evidence that supports and contradicts. A decision with contradicting evidence shows it at gist level.
2. **Unaddressed observations**: deterministic facts no decision cites, such as "rule id RG-ST04-5.2 removed from code, still in the spec".
3. **Unexplained and partial lines**, grouped by block. They stay visible after every decision is accepted (RB-B5).
4. **Mechanical changes**, collapsed, each with its reason.
5. **Full diff**, one key away (`d`), at any time.

**A decision opened** (layers 1–4):

- **Gist:** before and after in domain words, each with its register mark. Rationale (declared, or "unknown"). Risks (reading). Questions (unknown).
- **Behaviour:** when B or the law provides before and after situations. Otherwise "No behaviour example: this decision is described, not exercised". The Bench is never faked.
- **Grounds:** evidence list grouped by role. *Contradicts* comes first when present. Guarantees with hallmarks and scope ("test `subsets_are_each_module_alone` · not run · scope: subset list only"). Impact: callers and tests.
- **Source:** the minimal excerpt for each piece of evidence, old and new sides aligned, unchanged context in a lighter tone. "+5 lines" expanders up and down. A link to the full file at both revisions and to the raw PR diff.

**Verbs on a decision**, exactly those B's `allowed_actions` serves (RB-L10). **Accept this decision** (`a`). **Refuse this decision** (`r`, reason required, one line). **Ask for an explanation** (`c`, routed by A to the work item's session, or unrouted when no session owns the PR). **Acknowledge** (a withdrawn refused decision, `k`). **Verbs on an unexplained change:** Examine; **Ask about these lines** (B's request on a fragment set, RB-L3); **Ask for a correction** (A's `back-code` or `resume` citing the lines, RA-T8, a new attempt); never Accept or Refuse. A PR whose every decision has a verdict stays in Needs you while a refusal is outstanding; it changes band only when A's owner says the responsibility moved (RC-W9). Each verdict records the presented snapshot (B: RB-V6). The verdict buttons sit **below the grounds**, not on the gist row, so accepting from a summary alone takes a deliberate scroll or key. This is arbitration C-AR-3, to test in C2.

**History.** Each decision keeps its judgment log: verdict, revision, reason, the answer to a clarification. A stale decision opens on what changed **since the pilot's last act**, named for it (since you accepted, refused, asked, last reviewed), from B's `Changed`: fragments added or removed, evidence changed, impact changed, wording changed. Old and new are shown side by side. A withdrawn decision shows its last state and why it vanished (`change_removed` or `ambiguous`). **Refusals persist**: an outstanding refusal (B's `outstanding_rejections`) is its own row across new heads, withdrawal, inheritance by successors and an unavailable report; unreadable refusals read as unknown and block the merge.

**Merge.** One line in iron, from `merge_verdict(pr, head)`, opens the gate panel: A's cycle gate and B's dimensions with their state in words. An override with a reason appears only where the A × B matrix allows one. Checks name their set and head; a result from another head reads "not run on this head". The merge button names what it will do.

**Worked cases** (fixtures in `06-prototypes/fixtures.js`, aligned on B's examples):

| Case | What the pilot must see |
|---|---|
| #476, enriched, complete | `d-subsets` *high*: 63 → 6 runs (fact). Rationale declared by a code comment. Speed-up unknown. The spec line `RG-ST04-5.2` **contradicts**. Test `not_run`. The question "Is losing interaction coverage acceptable?" |
| #476, deterministic only | One `config` decision. The rule-id observation listed as **unaddressed**. The `subsets` blocks **unexplained**. This is what the pilot sees without the model. |
| Mutex → RwLock | Declaration, read and write sites in three files as one decision. No performance claim: "Unknown: contention gain, no benchmark run". One question. |
| Authorization change | `is_admin` → `is_authenticated` and `lock()` → `read()` in one block. The model explains the lock only, so the block is **partial** and the authorization line is listed as unexplained in a `Full` zone. Merge refuses unless overridden with a reason. |
| Partial / unavailable | "Partial: interpretation offline (deterministic content shown)". "Unavailable: more than 300 files. No decisions and no residuals, nothing implied." |
| Evidence changed | Accepted `amount <= 1000` → head with `5000` → `stale`, "What changed since you accepted". Then `50000`: still the same decision, stale again. |

## The Bench (*le banc d'essai*)

The Bench is the **Behaviour layer** of an ask, a decision or a rule. It is not a separate screen.

- **Sources of situations, in order of trust:**
  1. Executed tests that exercise the rule (`executed`, with run and revision).
  2. **Boundary examples generated by the compiler** from the rule. They exist today (`crates/ctdd/src/examples.rs`, `\example` lines in the `.spec`). The expected result is *computed by the rule*, not observed.
  3. Before and after situations stated in B's decision (`declared` or `inferred`).
  4. Pilot-entered values ("what if 12:14?"): no evaluator exists in the MVP (XR-12), so the row reads "not evaluable". A row keeps two provenances, the origin of its situation and the origin of its result; *generated* and *entered* never become *evaluated* (DA-C25).
- **Layout.** A time or value axis with the boundary marked. Rows of situations; two columns, *current* and *proposed*. The provenance mark sits on every row. A "not covered" row lists the cases no example reaches (for the expiry case: a page streamed across 12:00; content already downloaded).
- **MVP limit.** One demonstrable scenario backed by explicit inputs. No general simulator (brief). If the engine cannot evaluate, the Bench shows examples and says it cannot evaluate new values.

## Knowledge (*le registre*), the fourth place

"How does the product work, and why?" It reuses what ships (ST-175's graph reads, ST-88's phase documents, `law.status`) and labels what does not.

- **One place, four projections:** Documents (framing, product specifications, C-TDD phase documents per story), Decisions (decision records with status; a superseded one says so and links its successor), Diagrams (existing ones: the committed image when one sits beside its source, otherwise the PlantUML source labelled; Mermaid blocks as labelled source, XR-10; nothing generated or rendered), Graph (nodes with class, provenance, freshness, neighbours by hop, lineage, questions; no drawn graph in the MVP).
- **Search:** graph statements and document titles and headings; the field says that document full text is not searched yet.
- **Reading:** a document is vellum (the editorial leaf of G) with an outline, anchors and a source toggle. Relative links open in the frame; a rule id opens Laws; a story id opens Work.
- **Relations:** only those that exist (links written in a document, rule ids and `\checks`, graph relations), each with its source. None reconstructed.
- **Provenance and history:** repository, path, revision read, `by`; history only where the engine serves it, otherwise "not readable in Anvil yet".
- **From the other places:** a decision shows "Related knowledge", a rule shows "Explained in", only where the data links them.

## The law reader and editor

**One surface for reading and editing (consolidation).** The coloured `.law` source the pilot reads is the one they edit: the same component, read-only or editable, with the same colouring, type, line numbers, rule ids, diagnostics and guarantee marks, and the reading position kept when switching. Three synchronised panes of one rule or domain, inside the frame:

1. **Reading** — each rule as a sentence (its title), its kind (invariant, refusal, temporal), its scope in words, its examples (Bench). Generated reading is marked as *generated*. Authored text (title, comments) is marked as *authored*.
2. **Source** — the `.law` in a real editor: highlighting, diagnostics on the exact range, symbols. Go to the definition of a name resolves through the `.spec` `\resolve` lines to the Rust item. Hover shows the resolution and the tests (`\checks`).
3. **Proof** — per rule: verdict hallmark, activations versus minimum, tests run, revision and age, lock state, generated `.spec` text (read-only).

**Editing lifecycle.** The pilot opens a draft, which is a buffer tied to a base revision of the file in the intended worktree, shown in the frame header. Edits mark the rule *unsaved*; **Check** sends the draft to `law.check` (RA-G11, nothing written, no presence). **Save** is explicit and calls `law.save` (RA-G12) on the copy named in the header, with the sha256 the draft was opened from. The control says beforehand that it **creates a commit in that copy, authored by the pilot**, touching only this file (RA-G12, A 3.6). After the save the header shows the commit id and A's outcome: **passed to the next phase** when the copy held the latest submission and the work item's next base moved, otherwise **saved in this copy only** (`next_base`, A 3.7). While a session works in that copy, A refuses `copy_busy`: the frame names the session and its state (`lost` included), says why, and offers **resolve that session in Work**. A validation of the work item opened before a save that moved its base is refused as stale and shows the new base (RC-L13). If the file changed outside, the editor refuses and opens a three-way view (base, theirs, mine). Nothing is ever applied to `main`. After a save, verdicts of the touched rules show as *stale: law changed* until the next verify. A's four guarantee words stay distinct words and hallmarks: test passed, rule exercised (N distinct cases, minimum M), model checked (bound), proof (RA-G9). Check and Save are A's `law.check` and `law.save`, delivered by S-A5 PR 1 (Check) and S-A5 PR 2 (Save) (A-C5a, A-C5b).

**Locks and presence.** A locked skeleton shows who holds it, and the editor opens read-only with that reason. A save is a pilot write: it asks for the presence window at the save button, not before.

## Cycle documents

Part of Knowledge (above) and of the work item: the Markdown reader renders tables, links, images and code as data (R-UI-8), with an outline, anchors per heading (citable by B's `cycle_doc_revision`) and a source toggle that keeps the position.

## Measurement for the study (local only)

C records, **in the local store, never sent anywhere**: excerpt opened, context expanded, full diff opened, layer changed, time with a decision open (visible tab only), verdict given and its snapshot, clarification asked. Each event carries decision id, review revision, PR, head and time (B: RB-M4). Calendar time, visibility, active time, reopenings and later changes are kept apart (RC-M3); time outside Anvil is only what the pilot marks (RC-M4). These measures are descriptive: the study compares arms with the protocol's external pilot clock. The pilot can see and export it, and can turn it off. No third-party telemetry.

## Navigation map (consolidated: four places)

```
Places                                   Frames (opened from a place, never places)
 Needs you ─ asks, snoozed, unrouted      Work item ─ phase and tasks, sessions (A's lifecycle), tabs
 Work ─ Stories · Pull requests ·                      Asks · Pull request · Terminal · Thread
        Sessions (same objects)          Decision ─ the six notions; Gist · Behaviour · Grounds · Source
 Laws ─ rules, one read/edit surface,    Plan ─ tasks table, outline, risks; Approve or Ask for changes
        the Bench                        Unblock ─ the question and the answer field
 Knowledge ─ Documents · Decisions ·     Document ─ vellum leaf, outline, source toggle, relations
        Diagrams · Graph
 More ─ Settings, Inbox, Scenarios
```

- **One entry point each.** Pull requests, terminals and talk live in the work item; a PR without a story is reachable from Work › Pull requests.
- **One count**, on Needs you, snoozed included.
- **Interruptions are designed.** A snooze defers and never hides; an arriving ask is announced quietly and never takes the focus.
- At 390 px: list or frame, a bottom bar Needs you · Work · Laws · Knowledge · More.
- After the study: Ask Anvil as a panel, Agenda and the load line inside Needs you.

History: round 1 proposed Watch, Review and Register; round 2 turned each module into a place (eight places, option 0 rebuilt); round 4 cut back to three places and the work item; consolidation adds Knowledge as the fourth.

Information hierarchy, the same on every screen: **one hero** (the object in focus), then the **lead** sentence that says why it is here, then the evidence; lists below; metadata in secondary ink. A place never shows two heroes.

## Vocabulary (proposed, English UI)

| Concept | UI word | Never |
|---|---|---|
| *La relève* | Needs you | Dashboard, Cockpit, Watch |
| A story or session with everything it produced | Work, work item | Session list, Agents |
| *Le banc d'essai* | Bench / Behaviour | Simulator (unless it really simulates) |
| *Le registre* | Knowledge (documents, decisions, diagrams, graph) | Register, Wiki |
| Report status `complete` | "All analyzers ran" | "Complete review", "fully covered" |
| `vacuous` | "Unstruck: never exercised (0 of 10)" | "Passed" |
| `not_run` | "Not run" | "Pending" (implies it will run) |
| `inferred` | "Anvil reads" | "Anvil found" |
| Agent that answers about the screen | Ask Anvil | Copilot, assistant |
| Thread with one agent session | Talk | Chat bubble |
| Review time left against time asked | Load | Capacity score |
