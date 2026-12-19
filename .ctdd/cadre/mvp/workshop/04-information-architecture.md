# C · Framing 4 — Information architecture

[Requirements](03-requirements.md) · Starts from the pilot's questions, not from the engine modules. Vocabulary is set at the end. The three working names stay in French here (*la relève*, *le banc d'essai*, *le registre*). The proposed English UI words are **Watch**, **Bench** and **Register** (arbitration C-AR-6).

## The questions and where they are answered

| Pilot question | Today | Proposed answer | Depth |
|---|---|---|---|
| What waits for a decision from me? | Cockpit rows without reason | **Watch**, band "Yours": one row per ask, with verb, reason, what it blocks and allowed actions | Gist in the row |
| What works on its own? | "0 working" card; Agents page | **Watch**, band "Under way": role, story, phase, last event, time since | Row, then the session |
| What is blocked and why? | Not shown | **Watch**: blocked asks carry the blocker and its owner. *Waiting for a peer* and *blocked* are two different states (A). | Row → story |
| What did this agent really change? | File names | **Review**: decisions first, then residuals (changed lines no decision explains), then the full diff | Decision → excerpt → diff |
| Which important decisions were made? | Decision cards with a summary | **Review** (per PR) and **Register** (across PRs, accepted and rejected, with reasons) | Gist → grounds |
| What is guaranteed? | Verdict badges | **Hallmarks** on rules and decisions, each with its scope, revision and what it rests on | Hallmark → proof layer |
| What remains uncertain? | Not shown | The *Unknown* register (see below), residuals, `partial` reports, rules not covered | Always visible at gist level |
| Why does my product work this way? | Knowledge list | **Register**: rule → decisions that shaped it → reasons → tests | Rule → history |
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
| **Ask** | A (owed action, transitions) and B (review states) | Unit of **attention**: the row of the Watch. Always says *what kind* of ask it is. |
| **Decision** | B | Unit of **understanding and memory**: what review and the Register are made of |
| **Rule** | laws (A4 for the engine) | Unit of **guarantee**: what the Bench and hallmarks are about |

A work item (story, PR) is the container. Each object opens in **the same reading frame** with the same depth ladder. The pilot learns one way of reading.

## Organisations considered

| Option | Shape | Verdict |
|---|---|---|
| 0. Today: by module | Cockpit, Agenda, Review, Roadmap, Knowledge, Inbox, Agents… | Answers "what exists". Duplicated navigation and contradicting counts. **Rejected.** |
| 1. Five verbs: *Piloter, Construire, Examiner, Comprendre, Organiser* | Five top sections | Verbs overlap: agents *build* while the pilot *steers*, and examining is a way of understanding. The pilot does not navigate by verb but by "what needs me" and "this thing". It would rebuild the module split under new names. **Rejected as navigation.** The verbs are kept as the *actions* available on an object. |
| 2. Three journeys as three places (Codex prototype) | Relève, Banc, Registre as tabs | Clear and teachable. But the Bench as a separate place separates behaviour from the decision it explains, so the pilot has to carry context across tabs. **Partly kept.** |
| 3. **Recommended: one queue, one frame, one index** | **Watch** (home, attention) · **Object frame** (any story, PR, decision, rule) with depth layers, the *Bench* being the Behaviour layer · **Register** (the index of laws, decisions and knowledge) | Two places and a frame. The Bench is reachable from every ask and decision, without a context switch. Review is the PR object frame. |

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

## The Watch (*la relève*)

A handover sheet more than a dashboard: what you take over now, in order.

**Bands, top to bottom.**

1. **Yours** — asks owed by the pilot, ordered by consequence: critical targets first, then asks that block others (with count), then age. Kinds: *decide* (product or phase decision), *review* (PR decisions to judge), *unblock* (an agent is blocked on the pilot: credential, permission, clarification), *recheck* (stale verdict, partial report, failed verify). The kind is a word and a glyph, never a colour.
2. **Waiting on others** — blocked on a peer, an agent or the outside, with who and since when. Not the pilot's to act on. It answers "what is blocked and why" without alarming.
3. **Under way** — autonomous sessions, one compact line each: role · story · phase · last event · time. A silent session past its threshold moves to *Yours* as *recheck* (A owns the threshold).
4. **Settled today** — collapsed by default. What closed, so the pilot can verify the handover.

**Row anatomy.** Verb and object ("Decide: grace period after link expiry") · reason in one line ("REF-01 v2 proposed by spec-writer; blocks 2 tasks of AT-12") · owner and age · allowed actions as the verbs A permits (*accept · reject · ask · open*). Expanding a row in place shows layer 1 and 2 of the object, so the pilot can decide without leaving the queue. Keys: `j/k` to move, `Enter` to expand, `o` to open the frame, letters for the verbs, which match the review verbs.

**What it does not do:** KPI cards, calendar, PR counts as headline numbers. Counts are band headers ("Yours · 4"), all from `counters.ts`.

## Review by decision

A PR opens in the object frame. The list and triage stay as today (ST-183 groups), moved to a narrow column on the left.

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

**Verbs.** **Accept** (`a`). **Reject** (`r`, reason required, one line). **Ask** (`c`, a clarification question routed by A to the work item's session, or open to any human author when no session exists). **Acknowledge** (a withdrawn rejected decision, `k`). Each verdict records the presented snapshot (B: RB-V6). The verdict buttons sit **below the grounds**, not on the gist row, so accepting from a summary alone takes a deliberate scroll or key. This is arbitration C-AR-3, to test in C2.

**History.** Each decision keeps its judgment log: verdict, revision, reason, the answer to a clarification. A stale decision opens on **"What changed since you accepted"**, from B's `Changed`: fragments added or removed, evidence changed, impact changed, wording changed. Old and new are shown side by side. A withdrawn decision shows its last state and why it vanished (`change_removed` or `ambiguous`).

**Merge.** A gate panel at the end of the PR frame lists B's dimensions with their state in words: freshness, invariants, laws, tests, analysis, human review, withdrawn, residuals. Each refusal shows its own "override with a reason" when B allows it. The merge button names what it will do.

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
  4. Pilot-entered values ("what if 12:14?"), evaluated only if the engine can evaluate the rule (A4). Otherwise the input is refused and labelled "not evaluable".
- **Layout.** A time or value axis with the boundary marked. Rows of situations; two columns, *current* and *proposed*. The provenance mark sits on every row. A "not covered" row lists the cases no example reaches (for the expiry case: a page streamed across 12:00; content already downloaded).
- **MVP limit.** One demonstrable scenario backed by explicit inputs. No general simulator (brief). If the engine cannot evaluate, the Bench shows examples and says it cannot evaluate new values.

## The Register (*le registre*)

The index of what the product holds to be true and why: laws, decisions (accepted, rejected, withdrawn), knowledge notes and their links.

- **Entry points:** search, a domain list (from `laws/*.law`), recent changes ("revised this week").
- **A rule entry** opens in the frame: gist (the rule in words) · Behaviour (Bench) · Grounds (hallmarks, tests, activations, decisions that shaped it, the knowledge notes) · Source (the law editor).
- **History:** revisions of the rule (law hash), with the decision and the PR that changed it, and the verdict at each revision.
- **MVP scope:** laws and decisions. Knowledge nodes stay in today's Knowledge screen, linked from the frame. Merging them into the Register comes after the study.

## The law reader and editor

Three synchronised panes of one rule or domain, inside the frame:

1. **Reading** — each rule as a sentence (its title), its kind (invariant, refusal, temporal), its scope in words, its examples (Bench). Generated reading is marked as *generated*. Authored text (title, comments) is marked as *authored*.
2. **Source** — the `.law` in a real editor: highlighting, diagnostics on the exact range, symbols. Go to the definition of a name resolves through the `.spec` `\resolve` lines to the Rust item. Hover shows the resolution and the tests (`\checks`).
3. **Proof** — per rule: verdict hallmark, activations versus minimum, tests run, revision and age, lock state, generated `.spec` text (read-only).

**Editing lifecycle.** The pilot opens a draft, which is a buffer tied to a base revision of the file in the intended worktree, shown in the frame header. Edits mark the rule *unsaved*, and the compiler checks the buffer as you type (check mode, nothing written). Save is explicit and writes to the worktree named in the header, with the expected base revision. If the file changed outside, the editor refuses and opens a three-way view (base, theirs, mine). Nothing is ever applied to `main`. After a save, verdicts of the touched rules show as *stale: law changed* until the next verify. Compile, test coverage and formal proof are three different words and hallmarks (A: "keep passing tests, activation counts, model checks and formal proofs distinct").

**Locks and presence.** A locked skeleton shows who holds it, and the editor opens read-only with that reason. A save is a pilot write: it asks for the presence window at the save button, not before.

## Cycle documents

The Markdown reader for `.ctdd` documents (story, specs, plan, review) needs:

- Typography for reading: a serif text face, measure ~66 characters, real headings, tables with aligned columns and horizontal scroll when wide, links (relative links open the target document in the frame), inline code, code blocks with highlighting, blockquotes.
- An outline (headings) on the side, and a "source" toggle that shows the raw text with the same scroll position.
- Anchors per heading, so a decision or a clarification can cite a passage (B's reference type `cycle_doc_revision`).
- R-UI-8 stays: rendered as data, never as HTML.

## Measurement for the study (local only)

C records, **in the local store, never sent anywhere**: excerpt opened, context expanded, full diff opened, layer changed, time with a decision open (visible tab only), verdict given and its snapshot, clarification asked. Each event carries decision id, review revision, PR, head and time (B: RB-M4). It is read only by the study tooling. The pilot can see and export it, and can turn it off. No third-party telemetry.

## Navigation map

```
Watch (home)
 ├─ ask row ── expand in place (Gist, Behaviour) ── open ─┐
Review (PR triage)                                        │
 └─ PR ───────────────────────────────────────────────────┼─► Object frame
Register (laws · decisions)                               │    [title · status · actions]
 └─ rule / decision ──────────────────────────────────────┘    Gist | Behaviour | Grounds | Source
More: Agenda · Inbox · Agents · Settings                       (+ agent panel anchored to the object)
```

The agent panel opens **inside** the frame, attached to the object on screen. It is no longer a floating bubble.

### Round 2: the full map (superseded by round 4)

Round 2 turned every new module into a place: Watch, Review, Pull requests, Laws, Knowledge, Agenda, plus Talk and Terminals on every screen. The review against the inspirations (round 4) showed that this rebuilt option 0, navigation by engine module: eight places, counts repeated across them, and one agent's work spread over six regions (an under-way row, an ember, a dock tab, a thread, a PR row, a report).

### Round 4: three places and the work item

Option 3 is restored and given its missing object, the **work item** (T3 Code, Conductor):

```
Places                                   Frames (opened from a place, never places)
 Needs you ─ asks, snoozed, arrivals     Work item ─ phase and tasks, branch, sessions (Stop, Redirect, Archive),
 Work ─ every story or session,                       tabs Asks · Pull request · Terminal · Thread
        grouped by state                 Decision ─ Gist · Behaviour · Grounds · Source (the Bench is Behaviour
 Laws ─ rules, source, the Bench                     for a rule decision; tried values pinned as rows)
 More ─ Settings, Inbox                   Plan ─ tasks table, outline, risks; Approve or Ask for changes
                                          Unblock ─ the question and the answer field, nothing else
```

- **One entry point each.** Pull requests, terminals and talk live in the work item. The global PR list, the dock, the hearth and the Talk place are gone. Agents are shown once, in Work.
- **One count**, on Needs you.
- **Interruptions are designed.** An ask can be snoozed until its object changes, and an ask that arrives while the pilot is elsewhere is announced quietly and never takes the focus (RC-W4).
- **The verdict comes after the grounds** (C-AR-3), one verdict per decision, then the next ask opens.
- After the study: Knowledge returns as a part of Laws (the Register), Agenda and the load line as a part of Needs you, and Ask Anvil as a panel.

Information hierarchy, the same on every screen: **one hero** (the object in focus, 30 px), then the **lead** sentence that says why it is here, then the evidence; lists below in 15 px; metadata in 13.5 px secondary ink. A place never shows two heroes.

## Vocabulary (proposed, English UI)

| Concept | UI word | Never |
|---|---|---|
| *La relève* | Needs you | Dashboard, Cockpit, Watch |
| A story or session with everything it produced | Work, work item | Session list, Agents |
| *Le banc d'essai* | Bench / Behaviour | Simulator (unless it really simulates) |
| *Le registre* | Laws (Register once knowledge joins it) | Knowledge base |
| Report status `complete` | "All analyzers ran" | "Complete review", "fully covered" |
| `vacuous` | "Unstruck: never exercised (0 of 10)" | "Passed" |
| `not_run` | "Not run" | "Pending" (implies it will run) |
| `inferred` | "Anvil reads" | "Anvil found" |
| Agent that answers about the screen | Ask Anvil | Copilot, assistant |
| Thread with one agent session | Talk | Chat bubble |
| Review time left against time asked | Load | Capacity score |
