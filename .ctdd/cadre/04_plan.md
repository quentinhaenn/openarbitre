# Plan d'implémentation — OpenArbitre, cadre global (découpe en stories) — v4.3

## Plan v4.3: by epics (2026-12-07)

**Supersedes the order of the v4.2 section below** (lanes, "Priority when lanes compete", "Lanes and order", "Milestones"). v4.2 and older sections stay as history; sheets of stories (sizes, dependencies) still hold unless this section says otherwise. Written in English (`CONTRIBUTING.md`, "Language"). Sources: Quentin's decisions of 2026-12-07, `recalibration_j1.md` (hours of active session), `backlog.md` (BL-1 to BL-6), `docs/positioning.md`, the light-cycle rule (`docs/decisions/light-cycle.md`, PR #158), `history/04_plan_v3.md` (sheets of lanes P, M, D).

### Reading rules

- **Every story is named in plain words, the id only in parentheses.**
- **Hours** = active session (G-5 unit), re-sized from the v4.2 sheets (S ≈ 1 to 1.5, M ≈ 2.5 to 3, L ≈ 4). Epics 5 to 11 are rough (± 50 %), no specs behind them.
- **Cycle**: *full* = the eight phases; *light* = story → implementation → review in one session (`AGENTS.md`, "Light cycle for small stories"). Light needs size S or M, zones `Gen` or `Std` only, and no touch on the frozen contract, authorization, the presence window or the executor. **In doubt, full**; a light story that hits a Full zone switches to full.
- Ownership rules are unchanged: one owner at a time per shared directory. `arbitre-agents` has one writer, so stories of epics 2 and 4 that live there run in series between their two sessions, never together.

### Session rule (new)

A single session runs out of context on one large story (ST-42 stopped after one of three PRs), and the account has one shared usage limit (5-hour window). So:

1. **Each epic is carried by a real background Claude Code session** (`claude --bg`, or launched by OpenArbitre itself with `arbitre agents session launch`), **in its own worktree**. It orchestrates its epic and **spawns its own subagents per story**, each story getting a fresh context. These are not subagents of the main session.
2. **The main session is the global orchestrator**: it launches the epic sessions, reads their state (ETAT files, PRs, the roadmap once ST-63 ships) and arbitrates between them.
3. **The shared usage limit caps how many epic sessions run at once.** Default: the V1 session alone first, then at most three epic sessions in parallel (epics 2, 3, 4); the gauges of ST-43 say when to start or hold one.
4. One epic session may chain several small light-cycle stories itself; a full-cycle L story or a multi-PR story gets its own subagent.

### Epic overview

| # | Epic | Milestone | Hours | Carried by |
|---|---|---|---|---|
| 1 | Finish the V1 | **V1** | ≈ 4 | Epic session, now, alone |
| 2 | Orchestration across projects (critical path) | **Cockpit** | ≈ 12.5 | Epic session, parallel with 3 and 4 |
| 3 | Decision diff, complete | **Decisions shown on the PR** | ≈ 27 (summary slice ≈ 7 first, rest rough) | Epic session, parallel with 2 and 4 |
| 4 | Small stories | **Small things done** | ≈ 16.5 | Epic session, parallel with everything |
| 5 | Agenda | **Agenda in use** | ≈ 27 (rough) | Epic session |
| 6 | Phone | **Phone** | ≈ 18.5 (rough) | Epic session |
| 7 | Several providers and models, wake at lift, fallback | **Work goes on at a limit** | ≈ 9.5 (rough) | Epic session |
| 8 | Formal C-TDD compiler and Spec-NL `.law` (new) | **Code checked against business rules** | ≈ 11.5 (rough) | Epic session |
| 9 | Formal, queryable knowledge base (new) | **Knowledge you can query** | ≈ 9 (rough) | Epic session |
| 10 | Agent pipelines as graphs (new) | **Agents cannot drift** | ≈ 14 (rough) | Epic session |
| 11 | Deliverables in the app (new) | **Deliverables readable live** | ≈ 9 (rough) | Epic session |

**Order**: finish the V1 now (epic 1). Then **epics 2, 3 and 4 in parallel** (different crates, except the `arbitre-agents` series noted in epic 4), as far as the shared usage limit allows. Then agenda (5), phone (6), and the other epics (7 to 11, not yet ordered among themselves: PL-19). Epic 10 depends on neither epic 8 nor the C-TDD compiler.

Already merged and out of scope here: shared memory (ST-41, ST-42, ST-62), enforced cycle and cleanup (ST-39), React interface (ST-46), project as a server notion (ST-49), pilot actions on gestures (ST-44), slipped tasks and capacity (ST-59), sessions launch (ST-38a), executor (ST-37).

### Epic 1: Finish the V1

**Goal**: sessions that resume, a model per role, replies pushed to the session, and usage gauges with an 80 % alert, so a limit never surprises.

| Order | Story | What it brings | Cycle | Hours |
|---|---|---|---|---|
| 1 | Resume, model per role and pushed reply (ST-38b) | A stopped session resumes; each role has its model; a pilot reply reaches the session. In progress. | Full | ≈ 2.5 |
| 2 | Usage gauges and 80 % alert (ST-43) | The 5-hour and 7-day usage seen in the interface, an alert at 80 %. Reduced scope (wake and fallback moved to epic 7); phases 1 to 5 done. | Light for the rest if every file is `Gen` or `Std`, else full | ≈ 1.5 |

Milestone **V1**: both merged.

### Epic 2: Orchestration across projects (critical path)

**Goal**: one orchestrator per project that Quentin talks to, with terminals, live progress of every story, and the roadmap, all fed by the agents.

| Order | Story | What it brings | Cycle | Hours |
|---|---|---|---|---|
| 1 | Orchestrator per project and its chat (ST-50) | One orchestrator session per project, its state in one line, a chat thread with it. Needs ST-38b. | Full | ≈ 4 |
| 2 | Terminals (ST-51) | A terminal on a session's copy from the interface (short transport spike first). May fold into the story above if the cycle shows the terminal is the chat's transport. | Full | ≈ 3 |
| 3 | C-TDD progress and task status (ST-52) | Phases and tasks per work item; "waiting for plan review"; approve or request changes. | Full | ≈ 2.5 |
| 4 | **Epics and roadmap in the tool (ST-63, new)** | An epic is a parent item grouping stories, with a milestone. A roadmap view project → epic → story → phases and tasks, fed by the agents (work items of ST-39, progress of ST-52). **No manual entry**: the orchestrating session declares an epic and its stories when it opens it. | Full (new item type, so frozen contract) | ≈ 3 |

Milestone **Cockpit**: overview, orchestrator chat, progress and roadmap on real data. Pull requests for me (ST-53, epic 4) completes it.

### Epic 3: Decision diff, complete (parallel with epics 2 and 4)

**Goal**: the whole decision diff of lane D: what a pull request breaks and touches, the structural decisions it makes, accept or reject each, what changed between iterations, shown on the PR. Other crates than epic 2 (`arbitre-diff`, `action.yml`). Sheets in `history/04_plan_v3.md`; BL-3 aligns with epic 9.

No minimal slice: the epic runs in order. The first four stories already give the **decision summary** that "Pull requests for me" (ST-53, epic 4) waits for, and that ≈ 7 h is the first checkpoint.

| Order | Story | What it brings | Cycle | Hours |
|---|---|---|---|---|
| 1 | Check import boundaries (ST-22) | Reports an import that crosses a boundary, exact file and line. Phase 8 reached; to merge. | Full (done) | ≈ 0.5 |
| 2 | Domain-type and forbidden-call rules (ST-23) | Two more rule families, same exactness. | Full | ≈ 2.5 |
| 3 | PR check in CI (ST-24) | A PR that removes an invariant it violates fails, with a distinct alert. | Full | ≈ 2.5 |
| 4 | **Decision summary of a pull request (new)** | One read: verdict, rules broken or weakened, zones touched. Feeds ST-53 and the zone factor of BL-1. | Light if it stays a read over ST-24's output | ≈ 1.5 |
| 5 | Extractor eval harness (ST-25) | The labelled set that measures the extractor. | Full | ≈ 3 |
| 6 | Structural decisions of a PR, with coverage (ST-26) | The decisions a PR makes, with what covers them. | Full | ≈ 4 |
| 7 | Accept or reject each decision (ST-27) | Pilot verdict per decision. | Full | ≈ 2.5 |
| 8 | What changed between two iterations (ST-28) | Delta, lost acceptances after a forced push. | Full | ≈ 2.5 |
| 9 | Decisions shown on the PR (ST-29) | Published on the PR. | Light (Gen) | ≈ 1 |
| 10 | Multi-provider AI adapter (ST-30) | The AI port. | Full | ≈ 2.5 |
| 11 | AI-proposed decisions (ST-31) | On explicit local command only. | Light if zones allow | ≈ 1.5 |
| 12 | Candidate invariants with evidence (ST-32) | Invariants proposed from the code. | Full | ≈ 3 |

Milestone **Decisions shown on the PR**: stories 1 to 9; 10 to 12 follow. Hours ≈ 27 in total.

### Epic 4: Small stories

**Goal**: close the greyed spots of the interface with small, self-contained stories, one pass each.

| Order | Story | What it brings | Cycle | Hours |
|---|---|---|---|---|
| 1 | Defer a request (ST-58) | "Remind me": a request moves down the list until a time. | Light | ≈ 1 |
| 2 | Why it asks (ST-60) | An optional reason on the deposit, shown in the request panel. | Light | ≈ 1 |
| 3 | Friction inbox (ST-54) | Capture a friction with its context, list, triage. | Light | ≈ 1.5 |
| 4 | Sub-steps on a request (ST-56) | A checklist on a request, ticked by the pilot, seen by the session. | Light if the deposit contract is unchanged, else full | ≈ 2.5 |
| 5 | Global memory (ST-55) | A global scope beside project scopes, with the cross-project read rule. | Light, unless the read rule touches authorization (then full) | ≈ 3 |
| 6 | Execution outcome in the request (ST-61) | Running, done, failed, unknown shown in the request. | **Full**: reads the executor's result | ≈ 1 |
| 7 | Two requests on the same object (ST-57) | Authorizing one request marks the others stale. | **Full**: authorization | ≈ 2.5 |
| 8 | Pull requests for me, with the decision summary (ST-53) | PRs assigned to Quentin, checks, the session holding each, a pilot-only merge behind presence; decision summary from epic 3 lands second. | **Full**: size L and a merge route behind presence | ≈ 4 |

Inside the epic session: stories 1 to 3 chained, 4 and 5 chained, 6, 7 and 8 one subagent each. Stories 1, 2, 4, 6, 7 are in `arbitre-agents` (series with epic 2). Epic 4 can run in parallel with everything else, including epics 2 and 3. Milestone **Small things done**.

### Epic 5: Agenda

**Goal**: the stack of gestures placed on real calendars, recalculated each morning. Sheets in `history/04_plan_v3.md`; BL-2 is checked at the cycle of the two Google stories.

| Order | Story | What it brings | Cycle | Hours |
|---|---|---|---|---|
| 1 | Correct durations, the tool learns (ST-08) | Fix an estimate; the tool learns the gap. | Per rule at story start | ≈ 2.5 |
| 2 | Load and capacity per day (ST-09) | Capacity on a simulated calendar. | Per rule | ≈ 2.5 |
| 3 | Keychain outside the session (spike S8) | Where calendar secrets live, so a session cannot read them. | Spike | ≈ 1 |
| 4 | Recalculate each morning, tool closed (ST-11) | A morning job rebuilds the plan. | Full (launchd, secrets) | ≈ 2.5 |
| 5 | Plan the week (ST-12) | A weekly plan from the stack. | Per rule | ≈ 2.5 |
| 6 | Questions: urgency, overflow, invalid item (ST-13) | The tool asks instead of guessing. | Per rule | ≈ 2.5 |
| 7 | Block plan and privacy preview (ST-14) | Blocks drawn, with what a calendar will show. | Per rule | ≈ 2 |
| 8 | Block reconciliation (ST-15a) | Pure rule, on the simulator. | Per rule | ≈ 2.5 |
| 9 | Hand-moved block, the stack follows (ST-16) | Move a block by hand; the stack adapts. | Per rule | ≈ 2 |
| 10 | Google calendar read (ST-10) | Real events read. | Full (credentials) | ≈ 2.5 |
| 11 | Google calendar write of blocks (ST-15b) | Blocks written to Google. | Full | ≈ 2.5 |
| 12 | Several calendars and accounts (BL-2) | More than one calendar or account; credentials per account. | Full | ≈ 2 |

CalDAV calendars (ST-17) stay a deferrable fallback. Milestone **Agenda in use**.

### Epic 6: Phone

**Goal**: consult and act from the phone, offline, with an encrypted sync between two computers. Sheets in `history/04_plan_v3.md`; all full cycle (crypto, frozen contract).

| Order | Story | What it brings | Hours |
|---|---|---|---|
| 1 | Export and import (ST-04b) | Move data between machines by file. | ≈ 1.5 |
| 2 | Encrypted envelope and secret model (ST-18) | Hybrid X25519 + ML-KEM-768 exchange. | ≈ 3 |
| 3 | Relay and sync between two computers (ST-19) | Sync through a relay. | ≈ 4 |
| 4 | Spikes S1-B and S2 | Phone transport and install. | ≈ 2 |
| 5 | Phone reads offline (ST-20) | Replica mode of the interface. | ≈ 4 |
| 6 | Phone acts (ST-21) | Gestures from the phone, `[after sync]` rules. | ≈ 4 |

Milestone **Phone**.

### Epic 7: Several providers and models, wake at lift, fallback (BL-6)

**Goal**: work goes on when a usage limit hits: a session wakes when the limit lifts, falls back to a model declared for its role, and the launcher is not tied to one provider. Needs epic 1 (gauges, limit events).

| Order | Story | What it brings | Cycle | Hours |
|---|---|---|---|---|
| 1 | Wake at lift | A stopped session resumes when its limit lifts. | Full (launcher) | ≈ 2 |
| 2 | Fallback model per role | Switch only to a model declared in advance for the role; otherwise wait. | Full | ≈ 2.5 |
| 3 | Provider spike | What each provider exposes (state, resume, usage), and whether the Agent Client Protocol can carry them all (`backlog.md` BL-6), challenged by an independent reviewer. | Spike | ≈ 1, to size again with ACP |
| 4 | Several providers and models in the launcher | One adapter per agent tool; the multi-provider AI adapter (ST-30) is a related, separate port. | Full | ≈ 4 |

Milestone **Work goes on at a limit**.

### Epic 8: Formal C-TDD compiler and Spec-NL `.law` (new)

**Goal**: the rules of a specification become executable constraints that check the produced code does not drift or break business rules, instead of instructions an agent may ignore. **The compiler does not orchestrate agents**; it only checks code. Until now out of plan (US-33: no repository for the compiler). Feeds the preprint (`docs/positioning.md`).

| Order | Story (sized roughly) | What it brings | Hours |
|---|---|---|---|
| 1 | Bring the C-TDD compiler in as an external source | Its verdict is consumed like any source (QD-5), not rewritten. | ≈ 3 |
| 2 | A failing rule blocks the code phase | The pilot sees the failing rule; an unverifiable rule is listed, not blocking (AC-33.2, 33.3). | ≈ 2.5 |
| 3 | Spec-NL `.law` spike | Turn `~/Inbox/spec-nl-gemini.md` into an actionable document, reservations noted. | ≈ 2 |
| 4 | Compile `.law` to executable constraints | First end-to-end compile of a small `.law`. | ≈ 4 |

### Epic 9: Formal, queryable knowledge base (new)

**Goal**: ask the knowledge base real questions (over its graph and the vocabulary of ST-42), beyond full-text search. Related: BL-3 (rule language over code facts) and BL-5 (finer fingerprints).

| Order | Story (sized roughly) | What it brings | Hours |
|---|---|---|---|
| 1 | Spike: which questions, which language | Real questions from use; decide whether BL-3 and this share one query core. | ≈ 1.5 |
| 2 | Query core over the knowledge graph | Deterministic, read-only queries over pieces, relations, vocabulary. | ≈ 3 |
| 3 | Queries on CLI, MCP and interface | One source for all three surfaces. | ≈ 2 |
| 4 | Align with the BL-3 rule language | One fact model for code facts and knowledge, or a documented split. | ≈ 2.5 |

### Epic 10: Agent pipelines as graphs (new)

**Goal**: an agentic pipeline or action loop is a graph (not code, not a plain state machine), so an agent cannot drift or choose the path. **The pilot can override the graph at any point**, as an explicit, traced pilot action. Relates to the ordered phases of the work item cycle (ST-39). **It does not depend on the C-TDD compiler** (epic 8), which checks code and does not drive agents.

| Order | Story (sized roughly) | What it brings | Hours |
|---|---|---|---|
| 1 | Graph model, written with Quentin | Nodes, allowed edges, guards; formal spec with UML before code. Strong arbitration. | ≈ 2 |
| 2 | Graph engine | Runs a graph; an agent proposes, the graph decides the next step. | ≈ 4 |
| 3 | The work item cycle on the graph | Replaces the ordered phases of ST-39. | ≈ 3 |
| 4 | Pilot override | Skip, redo or reroute from any node: `pilot_only`, behind presence, recorded with the reason. | ≈ 2.5 |
| 5 | Action loops as graphs | Review loop, resume loop. | ≈ 2.5 |

### Epic 11: Deliverables in the app (new)

**Goal**: formal specs, UML diagrams and other deliverables are readable live in the interface and stored as pieces of the knowledge base, so Quentin does not open PDFs to follow a story.

| Order | Story (sized roughly) | What it brings | Hours |
|---|---|---|---|
| 1 | A deliverable as a knowledge piece | A typed piece pointing at its source file, with its fingerprint. | ≈ 2.5 |
| 2 | Live rendering in the interface | Specs and UML diagrams drawn in the page (a rendering dependency to justify). | ≈ 2.5 |
| 3 | Deliverables of a story in one view | Per story and per work item. | ≈ 2.5 |
| 4 | Stale marking | A changed source marks its deliverable "to recheck". | ≈ 1.5 |

### Points to decide (v4.3)

| # | Question | Recommendation (kept by default) |
|---|---|---|
| PL-19 | Order of epics 7 to 11 | After 6, in the order 7, 8, 10, 9, 11; 9 or 10 may move up once epic 2 ships. Independent epics run in parallel, within the usage limit. |
| PL-20 | Id of "Epics and roadmap in the tool" | ST-63 (next free). |
| PL-21 | Number of epic sessions at once | At most three beyond the main session (epics 2, 3, 4), lowered when the usage gauge (ST-43) nears 80 %; the V1 session runs alone first. |
| PL-22 | How epic sessions are launched | **Decided by Quentin (2026-12-07)**: `claude --bg`, each in its own worktree, until the OpenArbitre interface is reliable; then `arbitre agents session launch`. |

## Traçabilité
- Sources qui font foi : `01_story.md` (dont « Arbitrages de Quentin (2026-12-05) » et suivants), `02_specs.md` (SPEC-US-19 à 35), `03_archi.md` (« Extension du 2026-12-05 » et « Arbitrages de Quentin sur l'architecture (2026-12-05) »), `05b_da_specs_v4.md` (toutes les sections d'arbitrage), **`05c_da_plan_v4.md` (revue du plan v4 et « Arbitrages de Quentin (2026-12-05) » : mode berserk, garde de performance, ST-37 dans J1)**, `recalibration_measures.md` (coefficients mesurés), `backlog.md`, `CADRAGE.md`, `CONTRIBUTING.md` (règles de CI), état des stories dans `.ctdd/stories/`.
- Version précédente : v4 du 2026-12-05 (historique git), elle-même issue de `history/04_plan_v3.md` (validée le 2026-11-03, recalibrée le 2026-11-06) et de sa revue `history/05_da_review_v3.md`.
- Date : 2026-12-05 · Statut : **v4.1 validée**. **v4.2 du 2026-12-06** (§ « What changes from v4.1 to v4.2 ») : **approuvée par Quentin**. **v4.3 du 2026-12-07** (§ « Plan v4.3: by epics ») : réorganisation en epics, remplace l'ordre de la v4.2 · Cycle sans code.
- **Objet de la v4** : le recalibrage qui place le module agents et la mémoire partagée. **Objet de la v4.1** : résoudre F-1 à F-14 de `05c_da_plan_v4.md` et appliquer le mode berserk. Ce qui reste valide de la v3 est gardé : identifiants des stories, règles de collision et d'intégration, amendement du socle, fiches des stories hors V1. **Une fiche v3 non reprise ici fait foi telle quelle dans `history/04_plan_v3.md`**, avec les seuls écarts listés au § « Après la V1 ».
- Identifiants stables. Nouveaux en v4 : `ST-A1` (amendement du socle), `ST-33` à `ST-43`, spike `S7`. Le spike « trousseau hors session » de la v3, appelé S6, devient **S8** : le nom S6 est pris par l'archi du 2026-12-05 (WebAuthn, verrouillage, performance de `serve`). **Nouveaux en v4.1** : `ST-44` (actions du pilote sur les gestes, retour à la session), `ST-38a` et `ST-38b` (ST-38 scindée, comme ST-15a/15b en v3), PR `CI-1` et `CI-35` (`ci-change`), gestes `G-4b`, `G-6`, `G-7`.
- Déjà fait, sans story : ST-01 à ST-04 (socle), spikes S1-A, S4 (S4-R), S5, et le **réglage des agents** (`AGENTS.md`, fusionné : `e42a07e`).

## Ce qui change depuis la v3

| Sujet | v3 | v4 |
|---|---|---|
| Périmètre V1 | planning complet sur agenda réel, puis decision diff, puis téléphone | **V1 = US-19 à 30 (US-29 réduite à RG-29.1), US-32, US-34, US-35** ; le planning de la V1 se limite à la pile, au score et au geste courant ; agenda et téléphone après la V1 ; US-31 juste après ; US-33 hors plan |
| Élément | créé par `arbitre-plan` (ST-05) | au socle (`ST-A1`, CONFLIT-18) ; ST-05 ne crée plus que l'extension du planning |
| MCP (ST-07) | voie P | voie F, après `ST-A1` (A-1 et A-4 touchent ses surfaces) ; prérequis des sessions et de la mémoire |
| Interface | PWA née avec le téléphone (ST-20) | `arbitre serve` et PWA locale avancés en V1 (`ST-35`, ARB-DA 3, Q-A1) ; le téléphone ajoute le mode réplique |
| Garde-fou des 10 entretiens | fin de plan | **retiré** (`CADRAGE.md`, arbitrage du 2026-12-05) |
| Voies | Socle, P, D, M | **F, P, A, U, D** en V1 ; M (téléphone) et la suite de P (agenda) après la V1 |

## Ce qui change de la v4 à la v4.1

| Sujet | v4 | v4.1 (faille) |
|---|---|---|
| Retour à la session (RG-25.6) | ST-38, hors J1 | **ST-44, dans J1** : la session lit réponse, issue et « révision dépassée » par la CLI (et le MCP) ; `send_reply` reste en ST-38b (F-1) |
| Capacité | N = 2 ou 3, budget 4,8, un seul cycle fort | **5 voies, budget 6,0 points par soirée réparti sur la durée des cycles, plusieurs cycles forts à la fois** ; contention de la machine modélisée (`c` = 1,3) ; recalibrage précoce après 3 soirées (F-2, F-3) |
| `ST-A1` | 3 PR, A-3 en dernier, gèle 10 dispositions et 3 ports | **A-3 dans la PR 1** ; ne gèle que ce que plusieurs voies partagent ou ce que J1 exige ; les formats à consommateur unique naissent avec leur story (F-4) |
| A-7 | 7 crates | **liste complète** : veille de fichiers, verrouillage de l'écran, `web-sys`, JSON côté serveur, base64url (F-5) |
| CI | `30-st01-graph.sh` modifié, banc dans la PR de code, CPU mesuré en CI | **aucun fichier `*-st01-*` modifié** ; tout ajout de CI en PR `ci-change` dédiée (`CI-1`, `CI-35`, PR 0 de ST-22) ; réveils au repos en CI, CPU et mémoire en local sur le Mac (F-6) |
| Propriétaires | `serve/` et `arbitre-agents` écrits par deux voies | **un propriétaire à la fois par répertoire partagé** ; ST-34 passe en voie U ; les actions du pilote sur les gestes passent en ST-44 (voie A) (F-7) |
| ST-33 | RG-21.1 à 21.10 | RG-21.8 et la branche « vérifiée » de RG-21.10 passent en ST-38a (F-8) |
| ST-38 | une L forte | **ST-38a** (M forte) et **ST-38b** (M moyenne) (F-9) |
| J1 / V1 | soirées 13 / 18 (N = 3) | **soirées 10 / 17** (§ Calendrier) |

## What changes from v4.1 to v4.2 (2026-12-06)

Written in English (`CONTRIBUTING.md`, "Language"); the v4.1 sections stay in French until they are next amended. Sources: `recalibration_j1.md` (G-5), the ST-45 wireframe (`.ctdd/stories/ST-45/wireframe/README.md`), its adversarial review (`review_proto_v5.md`, section 5, screens ranked by "could be real soonest") and `docs/decisions/ST-45-interface-stack.md` (React).

| Topic | v4.1 | v4.2 |
|---|---|---|
| J1 | planned at evening 10 | merged on 2026-12-06 (G-5) |
| Unit | evenings and lane minutes | **hours of active session** (lane minutes / 2.0 / 60, G-5); the usage budget, not the calendar, is the constraint |
| Interface | Leptos PWA (`arbitre-web`), lane U ends with ST-36 | **React rebuild of the whole ST-45 wireframe in one story** (ST-46), lane U; missing backend greyed as "Not implemented yet"; the Leptos code is removed at its end |
| New server needs | none | **nine stories** (ST-49 to ST-57) taken from the stubs of the wireframe |
| V1 | ST-42, ST-39, ST-38b; ST-43 right after | same stories, still first; **ST-43 is part of the V1** (Q-G5-2) |
| Lane D | ST-23 onwards after the V1 | unchanged order; ST-23 → ST-24 now also feed the decision summary of ST-53 |

### Priority when lanes compete for the usage budget

1. **Rest of the V1**: ST-42 (F); ST-39 → ST-38b → ST-43 (A). Sheets above, unchanged.
2. **Interface rebuild** (U, ST-46): needs no new backend, so it runs in parallel with the V1 from now on.
3. **New server stories**, each with the screens that wait for it.
4. **Lane D** when budget is left.

The sprint v4.1 ends with the V1 and the mutation catch-up (§ Mutation). ST-46 starts before the catch-up and runs under the same suspension.

### Lane U: the React rebuild

**One story, one session (Quentin, 2026-12-06).** The throwaway prototype (`proto/st-45`, `prototype/ui/`, about 2,800 lines of React) already holds every screen; the rebuild is mostly mechanical, so it is not split per screen.

#### ST-46: React interface, every wireframe screen
- **Frames**: all of `wireframe/` (01a to 10b), plus Settings.
- **Real where the API exists today** (`review_proto_v5.md`, section 5): Needs you and the request panel (`agents.gesture.*`), presence and Touch ID (`/api/presence`, pilot routes), Settings › Safety (`agents.settings.set`, `arbitre.settings.set`), Today (`plan.*`), Sessions (`agents.session.*`), Knowledge (`arbitre.memory.*`).
- **Everything else is shown greyed, marked "Not implemented yet"** with the story that makes it real (ST-49 to ST-57, lane D, calendar after the V1). No fake data reaches the build: the prototype's `data.ts` and simulated store are not carried over.
- **Completion**: frames reproduced on real data where it exists; every row and action reachable by keyboard; empty, loading and "service down" states (07b); AA contrast on the light theme; the client derives nothing the server can state (a field the API lacks is shown absent, not guessed); plain words from `wireframe/jargon.md`. At the end, the Leptos code and its build step are removed.
- **Build**: Vite, React and TypeScript under `crates/web`, lockfile committed, exact versions, `ignore-scripts`, each dependency justified in the PR (start from the prototype's list, drop what is unused); the built files committed and served by `arbitre serve` as today. A `ci-change` PR adds the check "committed build = sources". The Node/npm foundation amendment (decision ST-45) is declared here.
- **Dependencies**: none left (ST-36, ST-37, ST-38a, ST-41, ST-44 merged). **Size** L, arbitration medium, **≈ 4 h**.

#### Greyed parts, each made real by its server story

| Frames | Server story |
|---|---|
| 01a overview, 01b sections 1 and 2 (project home) | ST-49, ST-50 |
| 03a Sessions (message box, terminal) | ST-50, ST-51 |
| 09 progress, 06 plan review | ST-52 |
| 05a to 05c pull requests | ST-53 |
| 08 friction capture and Inbox | ST-54 |
| Knowledge screen, "what the project knows" in 01c | ST-55 (after ST-42) |
| 10a, 10b sub-steps | ST-56 |
| 01c section 2, "also requested on the same object" | ST-57 |

### New server stories

| Story | Lane | Content | Dependencies | Size, arbitration, hours |
|---|---|---|---|---|
| **ST-49: project as a server notion** | F | A project groups repositories; gestures, sessions, work items and knowledge carry it. Seeded by the `project` record of ST-41. Makes the project parts of ST-46 real. | ST-41, ST-38a | M, strong (foundation contract), ≈ 3 h. **Done 2026-12-06** (server PR 1, interface PR 2; decision `docs/decisions/ST-49-project.md`) |
| **ST-50: orchestrator per project and its chat** | A | One orchestrator session per project (a role, outside the `N_sessions` limit), its state in one line, a chat thread with it (send through `send_reply`, read from the session report). The cross-project "my agent" chat (01a section 2) waits for ST-55. | ST-38b, ST-49 | L, strong, ≈ 4 h |
| **ST-51: terminals** | A, U | A terminal on a session's copy, from the interface. `tiny_http` has no WebSocket: a short spike at the head of the story picks the transport without a new server framework. Local only, pilot route. May fold into ST-50 (Q-G5-1). | ST-50 | M, strong, ≈ 3 h |
| **ST-52: C-TDD progress and task status** | A | Phases and the `tasks` map read per work item (ST-39 store; `state.json` of the repository for work not launched by OpenArbitre); the "waiting for plan review" state; approve and request changes as pilot actions (not a go, no presence). | ST-39 | M, medium, ≈ 2.5 h |
| **ST-53: pull requests for me, with the decision summary** | U, then D | PRs assigned to the pilot read through `Forge` (ST-34), checks, the session holding the PR, a pilot-only merge route behind presence. The decision summary (05a section 2) comes from lane D and lands second. Part of BL-1. | ST-34, ST-36; summary: ST-24 | L, strong, ≈ 4 h |
| **ST-54: friction inbox in the base** | F | Capture with its context (project, screen, request or story), list, triage (story, backlog, drop); a screenshot stays a local file. Stored on entry, never only in the page. | ST-49 for the project context | S, weak, ≈ 1.5 h |
| **ST-55: global memory** | F | A global scope beside project scopes, the cross-project read rule (RG-26.7, AC-10.5), links from a gesture to the knowledge it concerns. | ST-42, ST-49 | M, medium, ≈ 3 h |
| **ST-56: sub-steps on a request** | A | A checklist field on the deposit, tick and add by the pilot, seen by the session that asked, close confirmation while steps are open (frames 10a, 10b). | ST-46 | M, medium, ≈ 2.5 h |
| **ST-57: two active requests on the same object** | A | A key per target object (PR, branch, deploy, migration); authorizing one request marks the others stale; a pilot merge marks an agent merge request stale and the reverse. | core: none; pilot merge side: ST-53 | M, strong (authorization, Full), ≈ 2.5 h |

**Small stories for greyed parts without one** (Quentin, 2026-12-06, ST-46 arbitrations A-3 and A-5):

| Story | Lane | Content | Dependencies | Size, arbitration, hours |
|---|---|---|---|---|
| **ST-58: defer a request ("Remind me")** | A | A `pilot_only` action that moves a request down the pilot's list until a time; the request itself is unchanged. | none | S, weak, ≈ 1 h |
| **ST-59: slipped from yesterday and capacity** | P | Pure rule in `arbitre-plan` marking items planned for an earlier day and not done; a capacity setting; the push-overflow proposal (frame 04b). | none | S, medium, ≈ 1.5 h |
| **ST-60: "why it asks" on the deposit** | A | An optional reason field on the gesture deposit (CLI, MCP), shown in the request panel. | none | S, weak, ≈ 1 h |
| **ST-61: execution outcome in the request** | A | The executor's result (running, done, failed, unknown) exposed in `agents.gesture.show`, so frame 02b becomes real; no retry offered on unknown. | none | S, medium, ≈ 1 h |

### Lanes and order (v4.2)

| Lane | Order | Hours |
|---|---|---|
| P | ST-59 | 1.5 |
| F | ST-42 → ST-49 → ST-55 → ST-54 | 3.5 + 3 + 3 + 1.5 |
| A | ST-39 → ST-38b → ST-43 → ST-61 → ST-58 → ST-60 → ST-57 → ST-52 → ST-56 → ST-50 → ST-51 | 3.5 + 2.5 + 2.5 + 1 + 1 + 1 + 2.5 + 2.5 + 2.5 + 4 + 3 |
| U | ST-46 → ST-53 (list and merge) | 4 + 4 |
| D | ST-23 → ST-24 → … (v3 sheets) | when budget is left |

Ownership is unchanged except lane U, which owns `crates/web` (React) and the pilot routes of `serve/` it adds. Lane A keeps `arbitre-agents` alone, so its stories stay in series: it is the critical path again.

### Milestones (v4.2)

| Milestone | End of | Projected |
|---|---|---|
| **V1** (shared memory complete, enforced cycle and cleanup, resumed sessions, model per role, limits seen) | ST-42, ST-39, ST-38b, ST-43 | ≈ 8.5 h of active session (lane A) |
| End of sprint v4.1 | V1 + mutation catch-up | V1 + ≈ half a day |
| **J2, the interface used daily** (every screen in React, real where the API exists; Leptos gone) | ST-46 | ≈ 4 h, in parallel with the V1; G-6 likely here |
| **J3, the cockpit** (overview and project home on real data, orchestrator chat, progress, PRs) | ST-49, ST-50, ST-52, ST-53 | after the V1, ≈ 14 h on lane A |

### Points to decide (plan level, v4.2)

| # | Question | Recommendation (kept by default) |
|---|---|---|
| PL-16 | Where ST-52 reads the phases | The ST-39 store for work launched by OpenArbitre; `state.json` only for repositories it does not run (this one, today). One reader, two sources. |
| PL-17 | ST-51 as its own story or inside ST-50 | Its own story, after ST-50; fold it in only if the ST-50 cycle shows the terminal is the chat's transport. |
| PL-18 | Rebuild before the V1 ends, in one story | **Decided by Quentin (2026-12-06)**: yes, one session for the whole interface, missing backend greyed. |

## Contexte technique
- **Codebase au 2026-12-05** : `arbitre-core` (no_std : hlc, write, merge, port `Store` asynchrone, catalog, module, signal, port `Ai`, `sim`), `arbitre-sqlite` (journal, projection reconstruite à la lecture, WAL), `arbitre` (CLI dérivée du catalogue, `modules.rs`, `tests/support/` : `Surface`, `conformance.rs`, `Observer`). Pas encore là : `arbitre-plan`, `arbitre-diff` (ST-22 à la phase 4), MCP, `arbitre-web`.
- **Stack ajoutée** : liste A-7 complète au § Amendements. Le reste passe par la bibliothèque standard ou des outils en sous-processus (`git`, `gh`, `claude`, `docker`, `kill`).
- **Patterns à respecter** (en place, `03_archi.md`) : espace de noms par module et `ModuleStore` ; catalogue source unique des surfaces et conformance générique ; signaux comme alertes du pilote ; ports en `LocalBoxFuture` avec simulateur sous `sim` ; identifiants déterministes par condensé ; JSON canonique. Aucun RPC entre processus d'`arbitre` : ils partagent le fichier SQLite.
- **CI** (`CONTRIBUTING.md`) : `scripts/ci.sh` exécute `scripts/ci.d/*.sh` ; les fichiers `*-st01-*` et `ci.sh` ne changent pas ; un ajout est un fichier `NN-stxx-….sh` (`NN ≥ 60`), son code d'aide dans `scripts/lib/`, livré par une PR dédiée étiquetée `ci-change` (posée par Quentin seul), sans chemin sous `crates/`. La CI tourne sur `ubuntu-latest`.
- **Machine** : un seul Mac (M4 Pro, 12 cœurs, 24 Go) porte les cinq voies.

## Analyse pré-plan

### Over-engineering détecté
- **Une story par US** donnerait 17 stories V1. Regroupées par livrable vérifiable, il en faut **15 plus 2 spikes** : US-9 et US-34 (même pile, même vue : ST-06), US-21, 22 et 24 (même dépôt : ST-33), US-20 et US-23 (même rapprochement : ST-34), US-26 et RG-29.1 (même lancement : ST-38a), US-27 et US-30 (même reprise : ST-38b), US-28 et US-32 (même fin de chantier : ST-39).
- **A-7 réparti story par story** ferait quatre amendements, chacun à arbitrage fort. Les dépendances sont déclarées une fois dans `ST-A1` (arbitrage du plan v4).
- **Geler dans `ST-A1` les formats d'une seule story** (attestation, TBox, projet, authentificateur, port `TextIndex`) : gel prématuré, chaque retouche deviendrait un amendement qui arrête cinq voies (F-4). Ils naissent avec leur story, en fichiers neufs.
- **Dépendance `notify` pour la veille** : un arbre de plus pour deux appels système. `libc` (déjà dans `Cargo.lock`) suffit : kqueue sous macOS, inotify sous Linux.
- **Embarquer la PWA dans le binaire** (`include_bytes`) imposerait `trunk build` avant tout `cargo build`, donc avant le fichier gelé `10-st01-tests.sh`. `serve` lit la PWA dans un répertoire de données, installé par `arbitre serve install` (`ponytail:` `cargo install` seul ne donne pas la PWA ; embarquer quand une distribution le demandera).
- **TBox `bloque` et `partie_de`** : constantes décrites, sans aucun code de détection (CONFLIT-28/29, réserve DA). Aucune tâche ne leur est donnée.
- **Spike S2** : réduit par l'archi au service local, que `ST-35` couvre ; il ne reste que S1-B + S2 pour le téléphone, après la V1.

### Under-engineering détecté
- **Relecture de toute la catégorie à chaque `records()`** (`arbitre-sqlite`) : la pile, le graphe et la mémoire relisent `arbitre/item` à chaque affichage. Contourné en V1 (lectures par voisinage pour la mémoire) ; `ST-06` et `ST-41` mesurent le temps d'affichage sur 1 000 éléments et fixent le seuil au-delà duquel une projection dérivée est ajoutée (amendement de l'adaptateur seul).
- **Check 7 de la conformance** (« mêmes actions partout ») contredit RG-25.12 : `ST-A1` (A-2), bloquant pour toute action du pilote.
- **Mesures G-4 jamais écrites** (F-40 non tenue) : sans horodatages, ni le recalibrage précoce (G-4b) ni celui de J1 (G-5) ne sont possibles. L'orchestrateur écrit `debut`, `fin` et `portes` dans le `state.json` de chaque story dès la soirée 1. **Sans mesures à la fin de la soirée 3, le repli s'applique par défaut** (§ Capacité).
- **`k_m` mesuré sur un ou deux flux** : cinq cycles sur un Mac se disputent CPU, mémoire et disque (cinq `target/`). Modélisé par `c` (hypothèse H-1), mesuré dès la soirée 3.
- **Banc de repos sur `ubuntu-latest`** : ni kqueue ni launchd, CPU partagé et bruité. Un seuil de CPU y serait instable ou sans rapport avec le Mac. La CI compte les réveils, le Mac mesure CPU et mémoire (arbitrage Q-2).

### Risques identifiés

Les risques R-1 à R-13 de la v3 restent valables pour leurs stories (toutes après la V1 sauf R-5, R-10). R-6 (troisième module) est clos par le retrait du garde-fou.

| # | Risque | Probabilité | Impact | Mitigation |
|---|--------|-------------|--------|------------|
| R-5 | Saturation d'arbitrage : cinq voies, deux cycles forts à la fois (soirées 8 à 10) | Haute | Arbitrages bâclés, surtout sur ST-36 et ST-37 (modèle de menace) | Budget 6,0 points relevé et assumé ; questions en bloc ; charge mesurée dès G-4b, repli écrit d'avance ; revue adverse propre à chaque story forte |
| R-10 | Conflits de fusion entre voies | Haute | Intégration lente | Un propriétaire à la fois par répertoire (§ Collisions), une fusion à la fois, fichiers neufs plutôt qu'éditions |
| R-14 | Claude Code ne fournit pas une capacité du lanceur (état, réponse, bac à sable, reprise) | Haute | US-26, 30, 32 dégradées | S7 en soirée 1, **rejoué brièvement à l'ouverture de ST-38a** (l'outil change vite) ; capacité absente ⇒ règle « surveillée », affichée (RG-26.5) ; **`launch` absent ⇒ re-plan** de ST-38a, ST-38b, ST-39 et de RG-26.7 (ST-42), J1 non touché |
| R-15 | WebAuthn sur `http://localhost` (Touch ID, `getPublicKey()`) ou lecture du verrouillage indisponible | Moyenne | Aucune action du pilote (US-25) | S6 en soirée 1 ; repli clé de sécurité externe (G-7, achat conditionnel), fenêtre réduite à `W` ; J1 glisse du délai de livraison |
| R-16 | `arbitre serve` pèse sur l'ordinateur au repos | Moyenne | Le pilote l'arrête, la pile vieillit | Garde de performance : réveils comptés en CI (`70-st35-serve-idle.sh`), CPU et mémoire mesurés sur le Mac (`scripts/local/serve-footprint.sh`) avant toute fusion qui touche `serve/` |
| R-17 | `ST-A1` (L forte) sur tous les chemins critiques | Moyenne | Toutes les voies V1 attendent | Gel réduit (F-4) ; **A-3 dans la PR 1**, qui débloque ST-05 et ST-33 seule ; PR 2 débloque ST-07, ST-34, ST-35, ST-44 |
| R-18 | Le bail par `flock` libéré par une commande qui ferme sa sortie | Basse | Double exécution | Plafond `ponytail:` documenté (archi) ; test de l'enveloppe sur vrais processus en `ST-37` |
| R-19 | Quota `gh` ou panne GitHub | Moyenne | Pile `inconnu` | Budget d'appels, `A_source`, `inconnu` jamais rassurant (RG-19.10), en `ST-34` |
| R-20 | Contention de la machine sous cinq cycles (`c` réel > 1,3) | Moyenne | Dates qui glissent : `c` = 1,6 ⇒ J1 soirée 12, V1 soirée 20 | `cargo mutants --jobs 1` par agent ; G-4b à la fin de la soirée 3, repli à 3 cycles écrit d'avance |
| R-21 | Label `ci-change` attendu (seul Quentin le pose) | Moyenne | `ST-A1` ou `ST-35` non close | Attente externe hors place (règle 5) ; les PR `CI-1` et `CI-35` ne bloquent aucune story de code ; gestes listés au § Gestes réservés à Quentin |

## Unités et capacité (mode berserk)

- **Taille** (temps machine du cycle, mutation comprise) : S = 50, M = 100, L = 150 min. **Arbitrage** : faible = 1 point, moyenne = 2, forte = 4 ; 1 point = 15 min.
- **Coefficients mesurés, gardés** : `k_m = 1,89`, `k_a = 1,67` (`recalibration_measures.md`, T = 30), mesurés sur un ou deux flux parallèles.
- **Hypothèse H-1 — contention de cinq cycles sur un Mac** : environ 40 % du temps machine d'un cycle est du calcul local (`cargo build`, `test`, `mutants`, `trunk`), le reste attend le modèle ou la CI distante. Sous cinq cycles, ce calcul local est supposé ralenti × 1,75 (12 cœurs, `--jobs 1` par mutation, mais cinq compilations et cinq `target/`). D'où `c = 0,6 + 0,4 × 1,75 = 1,3` et **`k_m` effectif = 1,89 × 1,3 = 2,46**, appliqué à tous les cycles de la V1.
- **Hypothèse H-2** : les questions des sessions partent en bloc ; cela ne rallonge pas les portes au-delà de `k_a` mesuré.
- **Durée** = `k_m × c × taille + k_a × 15 × points`. S faible 148 · S moyenne 173 · M moyenne 296 · M forte 346 · L moyenne 419 · L forte 469 min.
- **Budget relevé** : `B` = 150 min d'arbitrage par soirée (était 120 ; arbitrage Q-1 b, Quentin assume la charge), soit **6,0 points par soirée** (`B / (15 × k_a)`).
- **Charge d'une soirée** = Σ, sur les cycles ouverts, de leurs points × part de leur durée qui tombe dans la soirée. Les points se répartissent sur la durée du cycle au lieu d'être comptés à l'ouverture : c'est ce que produisent des questions en bloc. Pic prévu : 5,8 points (≈ 145 min), soirées 8 à 10.
- Un rythme d'une soirée par jour, week-end compris (arbitrage du 2026-11-06).

### Règles d'ouverture (v4.1, remplacent les règles 1 à 9 de la v4)
1. **Une voie = un cycle à la fois**, ses éléments dans l'ordre du tableau des voies. Un spike faible n'occupe pas de voie mais compte ses points.
2. **Les cinq voies F, P, A, U, D sont ouvertes en même temps.** Il n'y a plus de plafond N distinct du nombre de voies.
3. **Plusieurs stories à charge forte peuvent être ouvertes en même temps** (la règle « une seule forte » est levée) : ST-36 et ST-37 le sont, soirées 8 à 10.
4. **Budget** : un élément s'ouvre si la charge prévue de chaque soirée qu'il couvre reste ≤ 6,0 points ; sinon il attend la soirée suivante. Un élément peut toujours s'ouvrir dans une soirée vide.
5. Attente purement externe (label `ci-change`, livraison d'une clé) : hors place, inchangée.
6. **Priorité au budget** : chemin de J1, puis le reste de la V1, puis D, puis les voies après la V1 (P poursuit avec ST-08 si le budget le permet). D a sa propre voie : plus de place réservée à garder, mais elle cède le budget aux voies V1.
7. Une voie qui attend un arbitrage n'en prend pas un autre (inchangée).
8. Amendement planifié (`ST-A1`) : s'ouvre comme une story, sans geler les autres voies. Le gel de la v3 ne vaut que pour un amendement demandé en cours de route (inchangée).
9. **Recalibrage précoce G-4b à la fin de la soirée 3**, puis G-5 au jalon J1 (même formule, § Recalibrage de la v3).
10. **Mutation en local : `cargo mutants --jobs 1` par agent** (`AGENTS.md`) ; la CI garde `--jobs 3`.

### Repli écrit d'avance (appliqué à G-4b, revu à G-5)
- Mesure : `c` = `k_m` mesuré / 1,89 sur les éléments clos ou fusionnés sous concurrence (S6, S7, ST-22, PR 1 de `ST-A1`), à partir des horodatages G-4 ; charge d'arbitrage réelle par soirée.
- `c` ≤ 1,45 : cinq voies gardées, calendrier recalculé.
- `c` > 1,45, ou deux échecs de construction ou de mutation dus à la machine (mémoire, délai) : **au plus 3 cycles à la fois**, dans l'ordre A, U, F, puis P et D à la frontière de leur élément suivant.
- Arbitrage réel > 150 min sur 2 des 3 soirées : budget gardé, **une seule story forte à la fois** de nouveau.
- Pas d'horodatages G-4 à la fin de la soirée 3 : repli à 3 cycles par défaut.

## Gestes hors story

| # | Geste | Quand | Charge |
|---|---|---|---|
| G-2 | Entretiens design partners | En continu ; la démo ST-22 sert dès sa fusion | hors plan |
| G-3 | Annotation du harnais (30 à 50 cas) | Voie D, entre ST-25 et ST-26 (v3), étalée sur deux soirées | forte + : 6 points |
| G-4 | Horodatages par story dans `state.json` | À chaque passage de main, dès la soirée 1 | faible |
| **G-4b** | Recalibrage précoce : `c` et charge réelle sous cinq voies ; repli appliqué ou non | Fin de la soirée 3 | faible : 1 point |
| G-5 | Recalibrage au jalon J1 | Fin de `ST-37` | moyenne : 2 points |
| **G-6** | **Bascule de la bande** : consignes de l'orchestrateur et des sessions → `arbitre` (dépôt, lecture de la réponse) au lieu des listes de tâches ; retrait de `kanban.py` et du mod. Critère (G-5, 2026-12-06) : aucun critère de durée ; la bande n'est retirée que quand Quentin dit « c'est bon », c'est-à-dire quand il juge son usage d'`arbitre` fluide (`recalibration_j1.md`) | Juste après J1 | moyenne : 2 points |
| **G-7** | Achat d'une clé de sécurité externe, **seulement si S6 (1) échoue** | Soirée 2 | faible ; J1 glisse du délai de livraison |

## Gestes réservés à Quentin

Aucun agent ne pose un label `ci-change` (`CONTRIBUTING.md`). Ces gestes sont hors place (règle 5) mais datés.

| Geste | PR ou élément | Contenu | Quand |
|---|---|---|---|
| Label `ci-change` | **CI-1** (`ST-A1`) | `scripts/ci.d/61-sta1-crate-edges.sh` (règles d'arêtes de crates dans `scripts/lib/graph.py`), `scripts/ci.d/62-sta1-wasm.sh` (wasm32 pour `arbitre-memory` et `arbitre-web`, sans échec si absentes), `scripts/tools.env` (`TRUNK_VERSION`), `.github/workflows/ci.yml` (installation de `trunk`) | soirées 3-4 |
| Label `ci-change` | **CI-35** (`ST-35`) | `scripts/ci.d/70-st35-serve-idle.sh` (réveils au repos), `scripts/ci.d/71-st35-pwa-build.sh` (`trunk build` d'`arbitre-web`), `scripts/local/serve-footprint.sh` (mesure locale, jamais lancée par `ci.sh`) | soirée 5 |
| Label `ci-change` | **PR 0 de ST-22** | `copy_vcs = true` dans `.cargo/mutants.toml` (clé lue par cargo-mutants 27.1.0) **au lieu de modifier `50-st01-mutation.sh`** (gelé) | soirée 1 |
| Essais Touch ID à la main | S6 (1) | Safari et Chrome, enrôlement et assertion | soirées 1-2 |
| Achat conditionnel | G-7 | clé de sécurité si S6 (1) échoue | soirée 2 |
| Essai réel Touch ID | critère de ST-36 | Safari et Chrome | soirée 10 |
| Accord d'exécution sur son compte | S7 rejoué et contrat de l'adaptateur Claude Code (ST-38a) | lancés sur le Mac, avec son authentification Claude Code ; jamais en CI | soirée 11 |
| Arbitrages de jalon | G-4b, G-5, G-6 | repli ou non ; recalibrage ; bascule | soirées 3, 10, 11+ |

## Spikes

Verdict écrit dans `.ctdd/spikes/Sn.md`, aucun code en production, un worktree chacun.

| Spike | Question (critères dans `03_archi.md`) | Place | Bloque | Taille | Arbitrage |
|---|---|---|---|---|---|
| **S6** | (1) WebAuthn plateforme sur `http://localhost` : enrôlement et assertion Touch ID dans Safari et Chrome, `rp.id = localhost`, UV vrai ; (2) `getPublicKey()` rend un SPKI P-256 vérifiable par `p256` (sinon appel par `js_sys::Reflect`) ; (3) état « écran verrouillé » lu depuis un processus utilisateur, ≤ 2 s, par `CGSessionCopyCurrentDictionary` (FFI, clé `CGSSessionScreenIsLocked`), repli sous-processus `ioreg` ; (4) **seuils de repos d'`arbitre serve`, mesurés sur le Mac** : CPU et mémoire résidente d'une boucle `tiny_http` plus une veille kqueue au repos sur 10 min (proposés : < 0,5 % CPU, < 50 Mo), et nombre de réveils au repos sous Linux (seuil du banc de CI) ; **(5) liste exacte des dépendances de `serve` et de la PWA** (A-7 ci-dessous confirmée ou corrigée, versions) | **Tête de la voie U**, soirée 1 | PR 2 de `ST-A1` (A-7), ST-35, ST-36 | S | moyenne (2) : essais Touch ID à la main. Repli de (1) : G-7 |
| **S7** | Ce que l'adaptateur lanceur Claude Code peut faire, capacité par capacité : `launch` (modèle, réflexion, cwd, config MCP, variable d'environnement), `read_state` (`claude agents --json --all` ou équivalent, fraîcheur), `send_reply`, `restrict` (bac à sable), `stop`, `resume` avec lien vers l'ancienne session. Pour chacune : supportée ou non, comment, format. Budget court. **Rejoué en 30 min à l'ouverture de ST-38a** | **Tête de la voie A**, soirée 1 | ST-38a, ST-38b (capacités tenues ou surveillées) | S | faible (1) |
| S8 (ex-S6 v3) | Trousseau lisible depuis launchd et systemd sans session ; repli fichier `0600` | Voie P après la V1, avant ST-11 | ST-11, ST-19 | S | faible (1) |
| S3-L, S3-V | Google Calendar (v3 inchangé ; Quentin est admin du Workspace) | Voie P après la V1 | ST-10, ST-15b | S | v3 |
| S1-B + S2 | SQLite-WASM sur appareils ; PWA installable et hors ligne servie par le relais | Voie M après la V1 | ST-20 | M | forte (4) |

## Stories de la V1

**Légende** (v3) : Zone Full / Std / Gen ; Taille S / M / L ; Arbitrage faible / moyenne / forte ; Durée en minutes (`k_m` effectif 2,46) ; **J1** = fait partie du premier jalon utilisable ; « Sans valeur seule » = aucun jalon posé sur elle seule.

**Règles partagées entre stories** (F-14), chaque partie placée une fois :
- RG-21.7 et RG-23.5 : règle, lecture bornée et fonction `arbitre_sources::refresh` en **ST-34** ; appel périodique depuis `serve` et critère « moins d'une minute » en **ST-36**.
- RG-21.10 : chemin « déposant non vérifié » en **ST-33** ; identité remise au lancement et « dépôt au nom d'une autre session lancée → refus » en **ST-38a**.
- RG-25.2 : contrôles au dépôt en **ST-33** ; au go (par RG-25.13) en **ST-36** ; à la prise et après l'issue en **ST-37**.
- RG-25.6 : lecture par la session via la CLI et le MCP (réponse, autorisation, caducité, issue), règle du déposant non vérifié comprise, en **ST-44** ; livraison par `send_reply` en **ST-38b**.
- RG-25.12 (liste fermée) : chaque story marque `pilot_only` ses propres actions (éléments : `ST-A1` ; gestes : ST-44 ; exécution : ST-37 ; chantier : ST-39 ; sessions et rôles : ST-38a, ST-38b ; TBox et projets : ST-41, ST-42) ; « seule l'interface produit une action du pilote » en **ST-36**.
- RG-27.3 : entièrement en **ST-38b**.

---

### Voie F — socle étendu

#### ST-A1 : Amendement du socle — élément, arêtes, pilote, identité, ports partagés · **J1**
- **Objectif** : le contrat que plusieurs voies partagent, gelé une fois : l'élément et ses arêtes au socle, les actions réservées au pilote, l'identité de l'appelant, les ports `Repo` et `Forge`, les dépendances.
- **Règle de gel (F-4)** : `ST-A1` ne gèle que ce que **plus d'une voie consomme ou ce que J1 exige**. Un format à consommateur unique est déclaré dans la story qui le consomme, en fichier neuf : `source` (ST-34, `core/source.rs`), `authenticator` (ST-36, `core/presence.rs`), `attestation`, `tbox-entry`, `tbox-version`, `compatible`, `project` et le port `TextIndex` (ST-41, `arbitre-memory` et `core/text_index.rs`).
- **Zone** : Core / Full (élément, graphe, `inconnu`, règle de clôture) ; Supporting / Std (catalogue, conformance) ; Gen (CI). **Taille** : L. **Arbitrage** : forte (contrat gelé pour toutes les voies). **Durée** : 469. **Sans valeur seule.**
- **Couvre** : US-19 (RG-19.1 à 19.7, 19.9, 19.10 ; INV-85 à 90, 154 ; PROP-48, 49) · CONFLIT-18, 22, 27, 28, 29, 32 · AMB-23, 24, 25 · K-12 · amendements **A-1 à A-8** (§ Amendements) · RG-25.12 pour les actions du socle sur les éléments.
- **Crates** : `arbitre-core` (`item`, `graph`, ports `Repo`, `Forge` et leurs simulateurs sous `sim`, `Context.caller`, `ActionDescriptor.pilot_only`), `arbitre` (`tests/support/conformance.rs` check 7, `wiring/arbitre.rs` : actions `arbitre item …` et `arbitre settings set`), `docs/decisions/ST-01-dependencies.md`, `Cargo.toml` racine. Les scripts de CI passent par `CI-1`, jamais par la PR de code.
- **Dépendances** : ST-04 ; **S6** pour la PR 2 (A-7).
- **Livrable, en deux PR de code puis une PR `ci-change`, fusionnées dans cet ordre** :
  1. **PR 1 — A-3 + A-4 + `Repo` + dispositions partagées** : types `Item`, `ItemType`, `StoredStatus`, `Status` (`Unknown` dérivé), `Recipient`, `Origin`, `Edge`, `ItemOp` ; `ModuleStore` lit éléments et arêtes et applique opérations d'élément et écritures de l'espace **en une transaction** ; fonctions pures `status`, `playable`, `unblocks`, `unblocks_direct`, `cycles`, `Item::is_work()` ; dispositions gelées `arbitre/item` et `arbitre/edge` ; mots réservés `memory`, `item`, `serve`, `mcp` ; `Context.caller` rempli depuis `ARBITRE_SESSION` ; port `Repo` + simulateur. **Débloque ST-05 et ST-33.**
  2. **PR 2 — A-1 + A-2 + `Forge` + réglages + A-7** : `pilot_only` validé (`pilot_only ⇒ mutating`), non dérivé en CLI ni en MCP, refus explicite `pilot_only` (catégorie `Refusal`) ; check 7 devenu `GUI \ pilot_only ⊆ CLI ⊆ MCP` et check « aucune action `pilot_only` visible en CLI ni en MCP » ; port `Forge` + simulateur ; disposition `arbitre/settings` (clé → valeur ; chaque story déclare ses clés et leurs valeurs par défaut dans son crate) et action `pilot_only` `settings set` ; actions `pilot_only` du socle « déclarer fait » et « choisir une option » sur un élément (un geste est un élément, RG-21.1) ; dépendances A-7 déclarées dans `[workspace.dependencies]` et le document de décision, **après le verdict de S6 (5)**. **Débloque ST-07, ST-34, ST-35, ST-44.**
  3. **CI-1 (`ci-change`, label posé par Quentin)** — A-8 : arêtes interdites (module ↛ module, ↛ `arbitre-sqlite`, ↛ `arbitre-sources`, ↛ `arbitre-memory`) dans un nouveau `61-sta1-crate-edges.sh` (règles dans `scripts/lib/graph.py`) ; contrôle wasm32 étendu dans un nouveau `62-sta1-wasm.sh` ; `TRUNK_VERSION` dans `scripts/tools.env` et installation dans `.github/workflows/ci.yml`. Aucun fichier `*-st01-*` touché, aucun chemin sous `crates/`. Ne bloque aucune story ; `ST-A1` est close à sa fusion.
- **Critère de complétion** :
  - propriétés vertes : jouable et débloque sur diamants et chaînes, boucle locale refusée, boucle reçue signalée par `cycles()`, ordre d'arrivée indifférent ; `inconnu` dérivé, jamais stocké, un bloqueur `inconnu` bloque ;
  - règle de clôture de CONFLIT-32 tenue dans `ItemOp::SetStatus` (créateur, `user`, source, exécuteur) ;
  - une opération d'élément et une écriture de l'espace du module échouent ou réussissent ensemble (arrêt brutal simulé) ;
  - module factice : une action `pilot_only` absente de l'aide CLI, de la liste MCP (dès ST-07), refusée en appel explicite avec le code de la table ; conformance verte pour le module factice ;
  - CI de frontières : une arête interdite ajoutée exprès fait échouer `scripts/ci.sh` (cas faux essayé, sur la branche de CI-1) ;
  - mutation ≥ 85 % sur `item` et `graph`.

#### ST-07 : L'assistant agit par MCP (v3, modifiée)
- **Objectif, couverture, critères** : fiche v3. **Écarts** : voie **F** (était P) ; `pilot_only` jamais dérivé dans la liste d'outils (A-1) ; `Context.caller` rempli depuis `ARBITRE_SESSION` (A-4) ; la parité MCP entre dans le check 7 amendé.
- **Zone** : Supporting / Std ; Gen pour le transport. **Taille** : M. **Arbitrage** : moyenne. **Durée** : 296.
- **Dépendances** : **PR 2 de ST-A1** (A-1, A-7 : `rmcp`, `tokio`), S5 (fait).

#### ST-41 : Mémoire partagée — affirmer, lire, chercher
- **Objectif** : chaque session et le pilote affirment, lisent et cherchent des connaissances de projet, avec provenance et portée, par la CLI et le MCP.
- **Zone** : Core / Full (validation, attestation, individus à clé, portée) ; Gen (index FTS5). **Taille** : L. **Arbitrage** : moyenne. **Durée** : 419.
- **Couvre** : US-35, RG-35.1 à 35.7, 35.15 (INV-167 à 173, 177) · AC-35.1 à 35.5 · CONFLIT-30, MANQUE-11 · réserves DA mémoire (tokeniseur `trigram remove_diacritics 1`, BM25, limite 20 paginée, préfixe de `concerne`, trois voisins à l'affirmation) · **formats déclarés ici** (F-4) : `attestation`, `project`, les enregistrements `knowledge` et `knowledge-edge` (retrait et arêtes typées hors du socle, A-5), port `TextIndex` (partition filtrée dans la requête, sans simulateur). `tbox-entry`, `tbox-version`, `compatible`, `confirmer` et `corriger` passent à ST-42 (arbitrages A-1 et A-3 de ST-41, acceptés le 2026-12-06).
- **Crates** : **`arbitre-memory` (naît, no_std)**, `arbitre-core` (**fichier neuf** `text_index.rs` : port `TextIndex` + simulateur), `arbitre-sqlite` (table FTS5 dans la transaction d'écriture, implémente `TextIndex`), `arbitre` (`wiring/arbitre.rs` : `arbitre memory …`).
- **Dépendances** : ST-A1, **ST-07** (accès MCP).
- **Critère de complétion** : cas 1 de la matrice US-35 (« authentification » trouve « authentifier ») ; une recherche ne rend jamais rien d'une autre portée ; affirmer écrit tout ou rien et n'est jamais refusé pour un motif de typage ; projet écrit par une action `pilot_only` ; `Item::is_work()` exclut les connaissances de toute pile et de tout compte ; temps d'affichage mesuré sur 1 000 connaissances, seuil de projection dérivée fixé.

#### ST-42 : Mémoire partagée — TBox, contradictions, fraîcheur
- **Objectif** : la mémoire s'améliore au fil des passages : contradiction → question au pilote, fraîcheur liée au contenu des fichiers, promotion des sortes récurrentes, session lancée qui reçoit la mémoire de son projet.
- **Zone** : Core / Full. **Taille** : L. **Arbitrage** : moyenne. **Durée** : 419.
- **Couvre** : RG-35.8 à 35.14 (INV-174 à 176 ; PROP-59 à 62), **RG-26.7** (INV-178, AC-26.6) · AC-35.6 à 35.9 · Q-M1, Q-M3, Q-M4, K-2.
- **Crates** : `arbitre-memory`, `arbitre` (actions `pilot_only` de TBox et de réponse dans `wiring/arbitre.rs`).
- **Dépendances** : ST-41, **ST-33** (adaptateur git de `Repo` : empreintes), **ST-36** (actions du pilote offertes par l'interface), **ST-38a** (sessions lancées).
- **Amendements de la livraison (2026-12-06)** : pas de `tbox-entry` (entrées et noms refusés se déduisent de `tbox-version`) ; une question par paire, sans parent (ligne 12 : 7 questions) ; les questions sont des enregistrements, un seul élément groupé « Knowledge to arbitrate (N) » ; noms du code (`kind_of`, `finding`) ; capacité `Capability::Memory` et une ligne dans le message de lancement ; action `seen` du pilote sur les alertes. Détail : `docs/decisions/ST-42-memory-vocabulary.md`.
- **Formats et actions déclarés ici** (reçus de ST-41) : `tbox-entry`, `tbox-version`, `compatible`, et les actions `confirmer` / `corriger` (RG-35.14, avec l'alerte « connaissance du pilote corrigée ») ; la fraîcheur compare les empreintes **par fichier** déjà écrites par ST-41 (grain plus fin : BL-5).
- **Critère de complétion** : `contradictions` testée par permutation de l'ordre d'arrivée ; réconciliation des questions dans la transaction de l'écriture (« levée par … ») ; fraîcheur inchangée après un squash ou une branche supprimée (empreinte de contenu) ; exemples de promotion calculés à l'affichage, jamais stockés ; une session qui corrige une connaissance du pilote ⇒ alerte ; session lancée sur un dépôt d'un projet ⇒ mémoire disponible, dépôt sans projet ⇒ signalé.

---

### Voie P — planning

#### ST-05 : Extension planning de l'élément (v3, réduite) · **J1**
- **Objectif** : l'utilisateur crée, modifie, fait et supprime ses éléments, avec priorité, durée proposée et marque d'urgence ; le planning étend l'élément du socle sans le recréer.
- **Zone** : Core / Full. **Taille** : M. **Arbitrage** : moyenne. **Durée** : 296.
- **Couvre** : US-6 (AC-6.1 à 6.4 ; RG-6.1 à 6.4), US-7 (RG-7.1, 7.2, 7.4 ; AC-7.1, 7.4, 7.5) · `marqué_urgent` de RG-13.3 (la part « échéance avant d* » attend le placement, après la V1) · CONFLIT-32 (`plan done` sur les éléments de l'utilisateur seulement).
- **Crates** : **`arbitre-plan` (naît)**, `arbitre` (`modules.rs` : une ligne ; `wiring/plan.rs`).
- **Dépendances** : **PR 1 de ST-A1**.
- **Critère de complétion** : fiche v3 (conformance, engagement daté sans échéance refusé, `en_retard`, `supprimer` journalisée), plus : `plan done` refusé sur un élément créé par un autre module (geste des agents) ; extension stockée dans `plan/item/<id>` sous l'identifiant de l'élément.

#### ST-06 : Pile ordonnée, score et un geste à la fois (v3, étendue) · **J1**
- **Objectif** : une seule pile triée, un ordre proposé explicable qui ne bouscule rien hors insertion et « appliquer », et une vue qui ne présente qu'un geste courant et une question épinglée.
- **Zone** : Core / Full. **Taille** : L. **Arbitrage** : moyenne (poids par défaut, RENVOI-6). **Durée** : 419.
- **Couvre** : US-9 (AC-9.1 à 9.6 ; RG-9.1 à 9.3, 9.5 à 9.7 ; INV-38 à 41, 153 ; PROP-47), US-34 (RG-34.1 à 34.5 ; INV-149 à 152 ; PROP-46) · CONFLIT-2, 10, 19 · N-10, N-16 (`f_tient` = 0, « capacité inconnue »).
- **Crates** : `arbitre-plan` (`item`, `score`, `current`), `arbitre` (`wiring/plan.rs`).
- **Dépendances** : ST-05.
- **Critère de complétion** : fiche v3 de ST-06 (rang fractionnaire, deux réordonnancements fusionnés, pile vide), plus : propriété « aucune variation des entrées du score ne change un rang hors insertion, déplacement et appliquer » ; insertion jamais au-dessus du geste courant sauf urgence annoncée ; question épinglée qui ne masque jamais un urgent ; matrice US-34 cas 1 à 6 ; détail du score identique en humain et en JSON ; temps d'affichage mesuré sur 1 000 éléments.

---

### Voie A — agents

#### S7 (spike, tête de voie) — voir § Spikes.

#### ST-33 : Dépôt de gestes — formes, catégories, objets typés · **J1**
- **Objectif** : n'importe quel agent dépose un geste par la ligne de commande (puis le MCP, sans code de plus) ; seuls des gestes bien formés, adressés à qui peut les faire, entrent dans la pile.
- **Zone** : Core / Full (formes, empreinte, refus à l'entrée, identité) ; Gen (adaptateur git). **Taille** : L. **Arbitrage** : moyenne (critère décidable de RG-21.3, catégories). **Durée** : 419.
- **Couvre** : US-21 (RG-21.1 à 21.7, 21.9 ; **RG-21.10, chemin « déposant non vérifié » seulement** ; INV-94 à 100, 157 ; PROP-28, 29), US-22 (RG-22.1 à 22.7 ; INV-101 à 106, 158), US-24 (RG-24.1 à 24.5 ; INV-111 à 115) · partie « Dépôt » de RG-25.2 (copie absente, fichiers suivis modifiés, révision ≠ tête ⇒ refus à l'entrée ; INV-117 côté dépôt) · N3-3, N3-7 · QD-2. **RG-21.8 et la branche « vérifiée » de RG-21.10 : ST-38a** (F-8).
- **Crates** : **`arbitre-agents` (naît)** (`gesture`), **`arbitre-sources` (naît)** (`git` : adaptateur de `Repo`), `arbitre` (`modules.rs` : une ligne ; `wiring/agents.rs`).
- **Dépendances** : **PR 1 de ST-A1**.
- **Critère de complétion** : refus à l'entrée en signal, jamais en silence ; déposant non vérifié accepté et marqué, avec son dépôt et sa copie de travail nommés ; compte rendu sans bruit et lot de cadrage (`parent`) ; dépôt d'une même clé `(chantier, point)` deux fois ⇒ un seul élément ; le geste apparaît dans la pile de ST-06 si ST-06 est fusionnée, sinon dans `arbitre item list` ; contrat de l'adaptateur git sur un vrai dépôt temporaire.

#### ST-44 : Actions du pilote sur les gestes et retour à la session · **J1** (nouvelle, F-1, F-7)
- **Objectif** : le pilote autorise, retire une autorisation ou renvoie un geste à un agent ; la session qui l'a déposé lit, par la CLI ou le MCP, la réponse à son geste, son autorisation, sa caducité (« révision dépassée, redépose ») et l'issue de son exécution, sans recopie par Quentin.
- **Zone** : Core / Full (réponse livrée à la seule session porteuse, PROP-33 ; machine Jouable/Autorisé). **Taille** : M. **Arbitrage** : moyenne. **Durée** : 296.
- **Couvre** : RG-25.6, **voie « lisible par la session »** (PROP-33 ; `send_reply` en ST-38b) · RG-25.12 pour les gestes (autoriser, retirer une autorisation, renvoyer à un agent ; « déclarer fait » et « choisir une option » viennent du socle, PR 2 de `ST-A1`) · RG-24.4 (action du pilote) · AC-25.6, douleur 12.
- **Règle de lecture du déposant non vérifié** (défaut retenu, PL-14, à confirmer dans `02_specs.md` à la phase 2 de cette story) : la lecture est accordée à l'appelant qui présente la même identité déclarée `(outil, identifiant)` et la même copie de travail que le dépôt (RG-21.10) ; sinon refus. Réponse marquée « déposant non vérifié ». Un agent malveillant du même compte peut l'imiter : risque accepté par le modèle de menace (itération 2).
- **Crates** : `arbitre-agents` (fichiers neufs `pilot.rs` : actions `pilot_only` des gestes ; `reply.rs` : lecture `arbitre agents reply <geste>` → réponse | autorisé | caduc | issue), `arbitre` (`wiring/agents.rs`).
- **Dépendances** : ST-33, **PR 2 de ST-A1** (A-1).
- **Critère de complétion** : sur plusieurs sessions simulées, une réponse n'est lisible que par la session porteuse, jamais par une autre ; déposant non vérifié : même identité déclarée et même copie ⇒ lue, autre copie ⇒ refus ; caducité lue avec la consigne « redépose » ; champ d'issue vide puis rempli (écrit par ST-37) ; actions `pilot_only` absentes de la CLI et du MCP, acceptées en contexte `UiUser` dans la conformance ; MCP sans code de plus (dès ST-07).

#### ST-37 : Exécuteur et bail · **J1**
- **Objectif** : une commande autorisée est exécutée par OpenArbitre seul, une seule fois, dans la copie de la session, avec une issue toujours écrite et lisible par la session, y compris après un redémarrage.
- **Zone** : Core / Full (sécurité, dans le modèle de menace). **Taille** : M. **Arbitrage** : forte. **Durée** : 346.
- **Couvre** : RG-25.2 (contrôles à la prise et après l'issue), RG-25.4 (PROP-50), RG-25.8 (INV-122), RG-27.1 (PROP-37, reprise des baux), « interrompre une exécution » (action `pilot_only`, Q3 itération 3) · N3-2, N3-4, N3-5 · AMB-29.
- **Crates** : `arbitre-agents` (`executor` ; l'action « interrompre » signale le processus inscrit dans le bail, **jamais par `serve`**), `arbitre` (sous-commande cachée `agents exec` dans `main.rs` : une ligne).
- **Dépendances** : **ST-44** (état Autorisé, lecture de l'issue), **ST-34** (lecture de source appliquée après l'issue), ST-33. Ne dépend plus de ST-36 : les tests créent l'autorisation en contexte `UiUser` ; le go réel par Touch ID est vérifié à la recette de J1.
- **Critère de complétion** : vrais processus `sh` : réussite, échec, blocage borné par `D_exec`, arrêt brutal de l'enveloppe ; deux demandes simultanées ⇒ une seule prise ; geste redevenu non jouable ⇒ prise refusée, autorisation gardée ; révision dépassée ⇒ caduc, lu par la session (ST-44), qui redépose ; issue lue par la session ; lecture de source reçue pendant l'exécution appliquée après l'issue ; redémarrage ⇒ verrou occupé gardé, verrou libre sans issue ⇒ `unknown` puis règle d'issue (relançable sur cible non critique, le pilote tranche sur cible critique).

#### ST-38a : Sessions — lancer, voir l'état réel, une copie par session (F-9)
- **Objectif** : OpenArbitre lance les sessions d'agents dans leur propre copie de travail, leur remet une identité, et montre leur état réel, dont « attend une permission » en moins d'une minute.
- **Zone** : Core / Full (état = fonction du rapport, copie par session, identité) ; Gen (adaptateur Claude Code). **Taille** : M. **Arbitrage** : forte (dépendance externe la plus risquée). **Durée** : 346.
- **Couvre** : US-26 (RG-26.1 à 26.6 ; INV-124, 125, 161, 162 ; PROP-35, 36), **RG-29.1** (INV-133), **RG-21.8** (session introuvable), **RG-21.10, branche vérifiée** (identité remise au lancement ; dépôt au nom d'une autre session lancée → refus) · AMB-35, N-19.
- **Crates** : `arbitre-agents` (`session`, port `Launcher` + simulateur, `adapters/claude_code.rs` : `launch`, `read_state`, `stop`), `arbitre-sources` (`worktree_add`/`remove`/`list` de `Repo`), `arbitre` (`serve/refresh.rs` : **une ligne** d'enregistrement du relevé des sessions ; propriété de `serve/` passée à A après ST-36).
- **Dépendances** : **S7** (rejoué à l'ouverture), **ST-07** (config MCP de la session), **ST-36** (boucle de relevé de `serve`), ST-37 (ordre de la voie).
- **Critère de complétion** : chaque règle tenue ou « surveillée » selon les capacités relevées par S7, affichée avec la session ; copie `<données>/worktrees/<chantier>/<session>` sur `oa/<chantier>/<session>`, jamais partagée ; `N_sessions` refusé au-delà ; état `inconnu` au-delà de `A_session` ; alerte « attente de permission » < 60 s sur le simulateur ; session disparue ⇒ gestes gardés, alerte « session introuvable » ; dépôt au nom d'une autre session lancée ⇒ refus. **Contrat de l'adaptateur Claude Code : local seulement** (authentification), `#[ignore = "ST-38a: local, needs Claude Code login"]` en CI, lancé sur le Mac avec l'accord de Quentin.

#### ST-39 : Fin de chantier — cycle C-TDD imposé et ménage
- **Objectif** : chaque chantier suit ses phases, stockées dans OpenArbitre ; la fusion n'est acceptée que phases validées ; à la fin, ce qui est prouvé récupérable est rendu d'office et le reste groupé en une question.
- **Zone** : Supporting / Std (phases, récupérabilité par sorte) ; Core / Full pour « jamais de travail non sauvegardé rendu » (RG-28.3, bloquant). **Taille** : L. **Arbitrage** : moyenne. **Durée** : 419.
- **Couvre** : US-32 (RG-32.1 à 32.3, 32.5 à 32.7 ; INV-145 à 148, 164 ; PROP-57 ; RG-32.4 hors V1), US-28 (RG-28.0 à 28.6 ; INV-128 à 132, 163 ; PROP-38, 54 ; sortes V1 : copie, session, projet Docker Compose ; RG-28.7 hors V1) · N-6, N-8, N-9, Q4 et Q2 de l'itération 3.
- **Crates** : `arbitre-agents` (`chantier`, `resource`), `arbitre` (`wiring/agents.rs`).
- **Dépendances** : **ST-38a**, ST-34 (revue fusionnée lue à la forge, squash compris), ST-44 (go de fusion = autorisation), ST-36 (actions du pilote offertes par l'interface : valider, amender).
- **Critère de complétion** : go de fusion refusé tant qu'une phase n'est pas validée ; amender remplace les phases non validées, l'historique reste ; copie référencée par un geste `Autorisé` ou `En exécution` jamais rendue ; `docker compose -p <nom> down` sans `-v` ni `--rmi` ; une nouvelle sorte de ressource s'ajoute sans toucher au cœur (sorte factice en test).

#### ST-38b : Sessions — reprendre, un modèle par rôle, bac à sable, réponse poussée (F-9)
- **Objectif** : une session reprise est rattachée à l'ancienne, chaque rôle lance son modèle, le bac à sable se choisit par session, et la réponse du pilote est poussée à la session quand l'outil le permet.
- **Zone** : Core / Full (rôle → modèle, rattachement). **Taille** : M. **Arbitrage** : moyenne. **Durée** : 296.
- **Couvre** : US-27 (RG-27.2, **RG-27.3** ; INV-126, 127), US-30 (RG-30.1 à 30.4, 30.6 ; INV-136 à 139, 141 ; RG-30.5 BYOK hors V1), RG-25.14 (INV-165, bac à sable au choix), RG-25.6 **livraison par `send_reply`** si S7 la confirme · AMB-31.
- **Crates** : `arbitre-agents` (`role`, `adapters/claude_code.rs` : `resume`, `restrict`, `send_reply`).
- **Dépendances** : ST-38a, ST-39 (phases : rôle hors de la phase courante refusé).
- **Critère de complétion** : rôle hors de la phase courante refusé ; modèle effectif ≠ modèle du rôle ⇒ écart signalé ; « où en étions-nous » après redémarrage simulé ; réponses non délivrées livrées au rattachement ; `send_reply` absent ⇒ la voie de lecture de ST-44 reste seule, sans régression.

---

### Voie U — interface du pilote et sources

#### S6 (spike, tête de voie) — voir § Spikes.

#### ST-35 : `arbitre serve` et PWA locale — serveur, exposition, garde de performance · **J1**
- **Objectif** : un serveur local permanent et léger sert la PWA, qui affiche les lectures du catalogue (dont `arbitre item list`).
- **Zone** : Gen (serveur HTTP, PWA, launchd) ; Supporting / Std (exposition, RG-25.15). **Taille** : M. **Arbitrage** : moyenne. **Durée** : 296. **Sans valeur seule** (la valeur vient de la pile et des actions du pilote, ST-36).
- **Couvre** : RG-25.15 (INV-166), AC-3.1 (surface GUI), Q-A1 (client léger), Q-A2 (permanent), **garde de performance**. La vue de la pile et la boucle de lecture des sources passent en ST-36 (F-13, F-7).
- **Crates** : `arbitre` (`serve/` sur `tiny_http`, `serve/refresh.rs` vide à la naissance, `main.rs` : une ligne `serve` ; `tests/support/surfaces/gui.rs` : une ligne d'enregistrement), **`arbitre-web` (naît)** (Leptos CSR, client de `GET /api/…`) ; installation launchd (`arbitre serve install`, qui copie la sortie de `trunk build` dans `<données>/web/`).
- **Ordre de construction (F-10)** : `cargo build` ne dépend jamais de `dist/` ; `serve` lit la PWA dans `<données>/web/` ; `trunk build` tourne dans `71-st35-pwa-build.sh` et avant `arbitre serve install`.
- **PR** : la PR de code, puis **CI-35** (`ci-change`, label posé par Quentin) : `70-st35-serve-idle.sh`, `71-st35-pwa-build.sh`, `scripts/local/serve-footprint.sh`.
- **Dépendances** : **S6** (seuils, dépendances), **PR 2 de ST-A1** (A-2, A-7).
- **Garde de performance** (Q-A2, arbitrage Q-2) :
  - **en CI** (`70-st35-serve-idle.sh`, Linux) : `arbitre serve` sur une base temporaire, 60 s au repos ; réveils comptés par les changements de contexte volontaires de tous ses fils (`/proc/<pid>/task/*/status`), sous le seuil rendu par S6 (4) ; aucun temporisateur plus court que `A_source` ;
  - **en local sur le Mac** (`scripts/local/serve-footprint.sh`, jamais lancé par `ci.sh`) : 10 min au repos, CPU moyen et mémoire résidente (`ps`), sous les seuils de S6 (proposés : < 0,5 %, < 50 Mo) ; lancé par l'agent avant toute fusion qui touche `serve/` ou la veille, résultat collé dans le corps de la PR ;
  - au repos, veille par événements (kqueue sur le fichier SQLite et le WAL, inotify sous Linux), aucun relevé périodique inutile ;
  - `ProcessType = Background` dans le plist launchd ;
  - travail lourd (plein texte, score, contradictions) borné en durée, à la demande ou sur événement.
- **Critère de complétion** : `Host` ou `Origin` étranger refusé, aucune écriture par `GET`, `frame-ancestors 'none'`, écoute sur 127.0.0.1 seulement ; parité `GUI \ pilot_only ⊆ CLI ⊆ MCP` verte avec `gui.rs` ; le banc de CI échoue si une boucle de 100 ms est ajoutée exprès (cas faux essayé) ; mesure locale sous les seuils, jointe à la PR ; la PWA affiche `arbitre item list`.

#### ST-34 : Sources et rapprochement — une pile juste · **J1** (passée de A à U, F-7)
- **Objectif** : la pile est rapprochée de la forge : un geste fait ailleurs disparaît, une source injoignable rend `inconnu`, jamais « à jour ».
- **Zone** : Core / Full (rapprochement pur) ; Gen (adaptateur `gh`). **Taille** : L. **Arbitrage** : moyenne. **Durée** : 419.
- **Couvre** : US-20 (RG-20.1 à 20.7 ; INV-91 à 93, 156 ; PROP-25 à 27), US-23 (RG-23.1 à 23.7 ; INV-107 à 110 ; PROP-30 à 32) · RG-21.7 et RG-23.5 (règle et fonction `refresh` ; l'appel périodique est en ST-36) · N-3, N-20, AMB-25, RENVOI-10 · format `source` déclaré ici (F-4).
- **Crates** : `arbitre-core` (**fichier neuf** `source.rs` : `reconcile_source`, pur, disposition `arbitre/source`), `arbitre-sources` (fichier neuf `forge.rs` : `Forge` par `gh`, trafic vu par l'`Observer` ; `refresh`). **Aucun fichier d'`arbitre-agents`** : la question « déjà fait ? » est un élément de décision du socle, dont les options mènent à « déclarer fait » (socle) ou à sa clôture.
- **Dépendances** : **ST-33** (`arbitre-sources`, gestes), **PR 2 de ST-A1** (`Forge`), ST-35 (ordre de la voie).
- **Critère de complétion** : source simulée : objet clos ⇒ geste purgé, une source écrite par un agent qui clôt un geste du pilote ⇒ « retiré par l'agent », jamais « répondu » ; une seule question « déjà fait ? » ; budget d'appels et `A_source` respectés ; `gh` injoignable ⇒ `inconnu` affiché avec l'âge de lecture ; observateur PROP-2 : seule sortie vers la forge.

#### ST-36 : Pile à l'écran, fenêtre de présence et go · **J1**
- **Objectif** : la PWA montre la pile, le geste courant et la question épinglée, rafraîchis depuis les sources ; le pilote ouvre une fenêtre de présence par Touch ID, puis répond, autorise, déclare fait ou renvoie d'un clic ; la machine exécutante vérifie chaque action.
- **Zone** : Core / Full (fenêtre de présence, vérification du go) ; Supporting (sécurité) / Full malgré la zone (WebAuthn). **Taille** : M. **Arbitrage** : forte. **Durée** : 346.
- **Couvre** : US-25 : RG-25.1, 25.3, 25.5, 25.10, 25.11, 25.13 (INV-116, 118, 120, 159 ; PROP-51, 52, 58) ; RG-25.12 côté interface (seule l'interface produit une action du pilote) ; RG-25.2 au go ; écran du go (révision sur branche protégée, déposant non vérifié) ; **vue de la pile, du geste courant et de la question épinglée** (F-13) ; **appel périodique de `refresh` (RG-21.7, RG-23.5)** · format `authenticator` déclaré ici · AC-25.9, AC-25.10 · N-14, N3-10. RG-25.7 et 25.9 `[après synchro]`.
- **Crates** : `arbitre-core` (**fichier neuf** `presence.rs` : `PresenceWindow`, pur, disposition `arbitre/authenticator`), `arbitre` (`serve/` : défi, vérification ECDSA P-256 sur `authenticatorData ‖ SHA-256(clientDataJSON)`, enrôlement, `refresh.rs` : appel de `arbitre_sources::refresh` ; verrouillage lu seulement fenêtre ouverte), `arbitre-web` (vue de la pile, écrans du go, enrôlement). Les actions sont appelées par le catalogue générique (`ActionDescriptor.pilot_only` + `execute`) : **aucun fichier d'`arbitre-agents` touché**.
- **Dépendances** : ST-35, **ST-34** (`Forge::read` à l'acceptation, RG-25.10 ; `refresh`), **ST-06** (pile et geste courant), S6.
- **Critère de complétion** : vecteurs de test WebAuthn, toute altération rejetée ; fenêtre fermée au verrouillage et après `W` ; go critique ⇒ preuve redemandée ; go en double appliqué une fois ; production ⇒ 30 s depuis la dernière modification, sur l'horloge de la machine ; action `pilot_only` d'un auteur autre que `UiUser` refusée (défense en profondeur) ; un geste fait à la forge disparaît de la PWA en moins d'une minute ; aucun réveil au repos ajouté (banc de ST-35 vert) ; essai réel Touch ID dans Safari et Chrome (Quentin).

---

### Voie D — decision diff

#### ST-22 : `arbitre diff check` — reprise à la phase 4
- Fiche v3 et arbitrage « Rust en premier » ; phases 1 à 3 arbitrées dans `.ctdd/stories/ST-22/` (deux PR, essais sur 2 ou 3 dépôts Rust). **Reste** : phases 4 à 8. **Taille** : L. **Arbitrage** : moyenne. **Durée restante** : 374 (≈ 88 % du temps machine d'un L, plus 2 points).
- **Écarts v4.1** : la **PR 0** ne modifie plus `50-st01-mutation.sh` (gelé, F-6) : `copy_vcs = true` dans `.cargo/mutants.toml`, en PR dédiée étiquetée `ci-change` (PL-13 ; l'archi de ST-22 est amendée en ce sens à sa reprise). La migration des règles de source de `graph.py` (ST-22) et les arêtes de crates (CI-1) touchent le même fichier : voir § Collisions.

Le reste de la voie D est inchangé (fiches v3) : ST-23 → ST-24 → ST-25 → G-3 → ST-26 → ST-27 → ST-28 → ST-29 → ST-30 → ST-31 → ST-32. Le port `Dépôt` de ST-24 réutilise `Repo` (`ST-A1`) si son cycle le confirme (archi). La place de l'extracteur Python après S4 se découpe au cycle de ST-23 (arbitrage du 2026-11-03).

---

## Après la V1

| Story | Voie | Taille, arbitrage, durée | Écart par rapport à la fiche v3 |
|---|---|---|---|
| **ST-43 : Voir venir les limites (US-31)** | A, **juste après la V1** | M, moyenne, 296 | nouvelle ; RG-31.x (PROP-42 à 44, 56) ; dépend de **ST-38b** ; repli déclaré par rôle, sinon attendre et reprendre (QD-4) ; consommation peut-être non exposée (RG-31.6) |
| ST-08, ST-09, S8, ST-11 à ST-16, S3-V, ST-10, ST-15b (ST-17 en repli) | P | v3 | ST-08 peut s'ouvrir avant la V1 si le budget le permet (règle 6) ; ST-09 : `f_tient` devient réel (fin de « capacité inconnue ») ; ST-11 dépend de **S8** (ex-S6) et réutilise l'installation launchd de ST-35 ; ST-13 : la question vit dans la pile du socle (élément de type décision, clé déterministe RG-13.7) |
| ST-04b, ST-18, ST-19, S1-B + S2, ST-20, ST-21 | M | v3 | ST-19 dépend de **S8** ; ST-20 ajoute le **mode réplique** à `arbitre-web`, né en ST-35 (Q-A1) ; ST-21 : la surface GUI existe déjà, il reste la parité du mode réplique et les règles `[après synchro]` (RG-25.7, 25.9, 23.2, 26.6 multi-appareils) ; chiffrement de la synchronisation en échange hybride X25519 + ML-KEM-768 (arbitrage du plan v4) |
| Reste d'US-29 (ébauche), RG-35.16, RG-28.7, RG-32.4, RG-30.5, `remplace` | — | — | non placés : hors V1 par arbitrage ; à placer quand l'usage les demande |
| US-33 (compilateur C-TDD) | — | — | hors plan (pas encore de dépôt, QD-5) |

## Voies

| Voie | Contenu V1, dans l'ordre | Propriétaire exclusif de |
|---|---|---|
| **F — socle étendu** | ST-A1 → ST-07 → ST-41 → ST-42 | `arbitre-core` (contrat), `arbitre-memory`, `arbitre-sqlite`, `arbitre/{mcp/, wiring/arbitre.rs}`, `tests/support/{conformance.rs, surfaces/mcp.rs}`, `docs/decisions/ST-01-dependencies.md`, `Cargo.toml` racine, `core/text_index.rs` |
| **P — planning** | ST-05 → ST-06 (puis ST-08 si le budget le permet ; après la V1 : ST-09 → S8 → ST-11 … ST-15b) | `arbitre-plan`, `arbitre-calendar`, `arbitre/{wiring/plan.rs, scheduler/}` |
| **A — agents** | S7 → ST-33 → ST-44 → ST-37 → ST-38a → ST-39 → ST-38b (puis ST-43) | `arbitre-agents` (toute la V1), `arbitre/wiring/agents.rs` ; `arbitre-sources` sauf pendant ST-34 ; `serve/refresh.rs` pendant ST-38a |
| **U — interface du pilote et sources** | S6 → ST-35 → ST-34 → ST-36 | `arbitre/serve/` jusqu'à la fin de ST-36, `arbitre-web` (jusqu'à ST-20), `tests/support/surfaces/gui.rs`, `core/presence.rs`, `core/source.rs`, `arbitre-sources` pendant ST-34, scripts de CI-35 |
| **D — decision diff** | ST-22 (phase 4) → ST-23 → … → ST-32 (v3) | `arbitre-diff`, `arbitre-ai`, `arbitre/{wiring/diff.rs, wiring/ai.rs}`, `action.yml`, `.cargo/mutants.toml` |
| M — téléphone (après la V1) | ST-04b → ST-18 → ST-19 → S1-B + S2 → ST-20 → ST-21 | `arbitre/relay/`, `sync`, mode réplique d'`arbitre-web`, `serve/` après la V1 |

**Arêtes entre voies** (toutes déclarées dans les fiches) :
- PR 1 de ST-A1 (F) → ST-05 (P), ST-33 (A) ; PR 2 de ST-A1 (F) → ST-35, ST-34 (U), ST-44 (A) ; S6 (U) → PR 2 de ST-A1 (F) ;
- ST-33 (A) → ST-34 (U) ; ST-06 (P) → ST-36 (U) ; ST-34 (U) → ST-37, ST-39 (A) ; ST-36 (U) → ST-38a, ST-39 (A), ST-42 (F) ;
- ST-07 (F) → ST-38a (A), ST-27, ST-32 (D) ; ST-33, ST-38a (A) → ST-42 (F) ;
- après la V1 : arêtes v3 (ST-11 → ST-19 ; ST-08, ST-16 → ST-20 ; ST-06, ST-08, ST-13 → ST-21), S8 → ST-11, ST-19.

Graphe : `formal/plan-v4.puml` (section « Plan » de `formal/spec-formelle.md`).

## Amendements du socle : placement

Tous dans **`ST-A1`**, voie F, propriétaire unique. Ordre de fusion : **PR 1 (A-3, A-4, `Repo`, A-5)** → **PR 2 (A-1, A-2, `Forge`, réglages, A-7)** → **CI-1 (A-8)**.

| # | Amendement | PR de ST-A1 | Première story qui s'en sert |
|---|---|---|---|
| A-3 | Élément, arêtes, `ModuleStore` étendu, une transaction | **1** | ST-05, ST-33 |
| A-4 | `Context.caller` depuis `ARBITRE_SESSION` | 1 | ST-33 (identité du déposant) |
| A-5 | Dispositions partagées `item`, `edge` (PR 1), `settings` (PR 2) ; mots réservés. **Retirés de `ST-A1`** : `source` (ST-34), `authenticator` (ST-36), `attestation`, `tbox-entry`, `tbox-version`, `compatible`, `project` (ST-41) | 1, 2 | ST-05, ST-33 ; `settings` : ST-36, ST-37, ST-38a, ST-39 |
| A-6 | Ports `Repo` (PR 1), `Forge` (PR 2) + simulateurs. **`TextIndex` retiré** : ST-41 | 1, 2 | ST-33, ST-38a, ST-42 (`Repo`) ; ST-34, ST-36 (`Forge`) |
| A-1 | `pilot_only` au catalogue, refus en CLI ; actions du socle « déclarer fait », « choisir une option », `settings set` | 2 | ST-44, ST-36 ; ST-07 (non dérivé en MCP) |
| A-2 | Check 7 `GUI \ pilot_only ⊆ CLI ⊆ MCP` ; `gui.rs` ajouté plus tard au registre, sans amendement | 2 | ST-35 (`gui.rs`) |
| A-7 | Dépendances déclarées une fois (liste ci-dessous), après le verdict de S6 (5) | 2 | ST-07, ST-35, ST-36, ST-41 |
| A-8 | CI de frontières étendue, en `ci-change` | CI-1 | toutes |

**A-7, liste complète (F-5)**. Ordre suivi : bibliothèque standard, puis ce qui est déjà dans l'arbre, puis une crate.

| Besoin | Choix | Pourquoi pas plus |
|---|---|---|
| Serveur HTTP local | `tiny_http` (`serve`) | synchrone, sans exécuteur asynchrone |
| Signatures WebAuthn | `p256` (feature `ecdsa`), `sha2` (no_std, aussi pour les empreintes du socle) | même famille RustCrypto, `p256` dépend déjà de `sha2` |
| base64url (`clientDataJSON`, identifiants) | `base64ct` (RustCrypto, sans dépendance, temps constant) | même famille que `p256` |
| JSON côté serveur (`clientDataJSON`, corps de l'API) | `serde_json`, **déjà en `[workspace.dependencies]`**, passe de dépendance de test à dépendance normale d'`arbitre` ; `serde_json::Value`, sans `serde` derive | rien de neuf |
| Défis aléatoires | `getrandom`, déjà déclaré | rien de neuf |
| Veille du fichier SQLite et du WAL | `libc`, **déjà dans `Cargo.lock`** (transitif) : kqueue `EVFILT_VNODE` sous macOS, inotify sous Linux (CI) | ni `notify` ni FSEvents (granularité dossier, latence regroupée) ; `ponytail:` deux implémentations d'une fonction, `notify` si un troisième système s'ajoute |
| Verrouillage de l'écran (macOS) | aucune crate : `extern "C"` vers CoreGraphics `CGSessionCopyCurrentDictionary` et CoreFoundation, lu seulement fenêtre de présence ouverte (aucun réveil au repos) ; repli sous-processus `ioreg` selon S6 (3) | pas d'`objc2` pour un seul appel |
| PWA | `leptos` (CSR), `trunk` (outil, `scripts/tools.env` via CI-1), et explicitement `web-sys` (features `Window`, `Navigator`, `CredentialsContainer`, `PublicKeyCredential`, `CredentialCreationOptions`, `CredentialRequestOptions`, `AuthenticatorAttestationResponse`, `AuthenticatorAssertionResponse`), `js-sys`, `wasm-bindgen-futures`, aux versions déjà tirées par `leptos` | même arbre que `leptos` |
| MCP | `rmcp` + `tokio` (S5) | inchangé |

Après `ST-A1`, `arbitre-core` ne change plus que par **nouveaux fichiers déclarés** (`source.rs` en ST-34, `presence.rs` en ST-36, `text_index.rs` en ST-41) et une ligne `mod` en fin de `lib.rs`. Tout autre changement est un amendement non planifié (règle de gel de la v3).

## Points de collision et règles

Tableau v3 conservé ; lignes changées ou ajoutées. **Règle générale (F-7) : un seul propriétaire à la fois par répertoire partagé** ; quand la propriété passe d'une voie à l'autre, une arête déclarée garantit que les deux stories ne sont jamais ouvertes ensemble.

| Point de collision | Voies | Règle |
|---|---|---|
| `arbitre-core` | F (`ST-A1`, `text_index.rs` ST-41) ; U (`source.rs` ST-34, `presence.rs` ST-36) | Contrat gelé après `ST-A1` ; ajouts en fichiers neufs, `mod` en fin de `lib.rs` |
| `arbitre/serve/` | **U** (ST-35, ST-36) → **A** (ST-38a : une ligne dans `serve/refresh.rs`) → M après la V1 | Un propriétaire à la fois, garanti par l'arête ST-36 → ST-38a. Chaque boucle de relevé = une fonction du crate qui la possède + une ligne dans `serve/refresh.rs`. ST-37 n'y touche pas (l'interruption passe par le bail) |
| `arbitre-agents` | **A seule** (ST-33, ST-44, ST-37, ST-38a, ST-39, ST-38b) | Séquentiel dans la voie. Point d'extension utilisé par ST-36 et ST-42 : le catalogue générique (`ActionDescriptor.pilot_only` + `execute` via `serve`) ; aucun fichier d'`arbitre-agents` écrit hors de A |
| `arbitre-sources` | **A** (ST-33 : crate, `git.rs`) → **U** (ST-34 : `forge.rs`, `refresh`) → **A** (ST-38a : worktrees) | Propriété unique garantie par les arêtes ST-33 → ST-34 → ST-37 → ST-38a |
| `tests/support/conformance.rs` | F seule (`ST-A1`, A-2) | Gelé ensuite ; seul point d'extension : `tests/support/surfaces/` (`mcp.rs` ST-07, `gui.rs` ST-35) |
| `arbitre` : `modules.rs` | P (ST-05), A (ST-33), D (ST-22) | Une ligne chacune, ajout en fin |
| `arbitre` : `main.rs` | F (`mcp`), U (`serve`), A (`agents exec`), P et M après la V1 | Une ligne par sous-commande hors catalogue, ajout en fin |
| `crates/cli/Cargo.toml` (F-10) | P (ST-05), A (ST-33), U (ST-35, ST-36), F (ST-07, ST-41), D (ST-22) | Une ligne par crate, dans l'ordre alphabétique ; la seconde fusionnée se rebase |
| `Cargo.lock` | toutes | Règle de `CONTRIBUTING.md` : jamais fusionné à la main, prendre celui de `main` puis `cargo check --workspace` |
| `arbitre/wiring/arbitre.rs` (actions du socle) | F seule (`ST-A1` éléments et réglages ; ST-41, ST-42 mémoire) | Séquentiel dans la voie |
| `arbitre-web` | U (ST-35, ST-36), puis M (ST-20, ST-21) | Séquentiel ; M commence après la V1 |
| `scripts/lib/graph.py` | F (CI-1 : arêtes de crates) ; D (ST-22 : règles de source migrées vers le fichier d'invariants) | La seconde fusionnée se rebase ; `30-st01-graph.sh` n'est jamais modifié |
| `scripts/`, `.github/`, `.cargo/mutants.toml` | F (CI-1), U (CI-35), D (PR 0 de ST-22) | **Fichiers neufs seulement** (`NN ≥ 60`, préfixe de la story) ; aucun `*-st01-*` ni `ci.sh` modifié ; chaque PR est dédiée, étiquetée `ci-change` par Quentin, sans chemin sous `crates/` |
| Installation launchd | U (ST-35, `serve`) ; P (ST-11, après la V1) | ST-35 crée l'aide d'installation, ST-11 la réutilise |
| `Cargo.toml` racine | F seule (`ST-A1`, A-7) | Plus aucune dépendance partagée ajoutée en V1 hors amendement |

**Protocole d'intégration** (v3, précisé) : un worktree et une branche par story ; rebase sur `main` juste avant de fusionner ; **une fusion à la fois**, dans l'ordre du chemin de J1 quand deux PR sont prêtes ; **commits de fusion seulement** (merge commits only : ni squash, ni rebase à la fusion) ; les autres voies se rebasent au début de leur story suivante ; avant toute fusion qui touche `serve/`, la mesure locale de `serve-footprint.sh` est jointe à la PR.

## Calendrier

Déroulé des règles d'ouverture v4.1 élément par élément (script gardé hors du dépôt, mêmes conventions que le recalibrage du 2026-11-06, sauf la charge répartie sur la durée) : `k_m` effectif 2,46 (H-1), budget 6,0 points par soirée, cinq voies, plusieurs cycles forts. La PR 1 de `ST-A1` est comptée à 45 % de sa durée, la PR 2 à 70 %. La soirée 1 est la première soirée après le verdict VALIDÉ de cette v4.1 ; les dates supposent une soirée par jour et une soirée 1 au **07/12**, et glissent d'autant si le verdict arrive plus tard.

| Élément | Voie | Durée | Début (min) | Fin (soirée) |
|---|---|---|---|---|
| S7 | A | 148 | 0 | 1 |
| S6 | U | 173 | 0 | 2 |
| ST-A1, PR 1 | F | — | 0 | 2 |
| ST-22 (reprise) | D | 374 | 0 | 3 |
| ST-A1, PR 2 | F | — | — | 3 |
| ST-A1 (CI-1) | F | 469 | 0 | 4 |
| ST-05 | P | 296 | 211 | 4 |
| ST-33 | A | 419 | 211 | 5 |
| ST-35 | U | 296 | 328 | 5 |
| ST-07 | F | 296 | 469 | 6 |
| ST-06 | P | 419 | 507 | 7 |
| ST-44 | A | 296 | 630 | 7 |
| ST-34 | U | 419 | 630 | 7 |
| ST-41 | F | 419 | 765 | 8 |
| **ST-36** | U | 346 | 1 049 | **10** |
| **ST-37** | A | 346 | 1 049 | **10** |
| ST-38a | A | 346 | 1 395 | 12 |
| ST-39 | A | 419 | 1 741 | 15 |
| ST-42 | F | 419 | 1 741 | 15 |
| **ST-38b** | A | 296 | 2 160 | **17** |
| ST-43 (US-31) | A | 296 | 2 456 | 19 |
| ST-24 / ST-32 | D | — | — | 7 / 25 |

Charge d'arbitrage par soirée, en points : 4,8 · 3,4 · 4,7 · 4,6 · 4,4 · 4,2 · 3,2 · 5,8 · 5,5 · 5,3 · 4,2, puis ≤ 2,3. L'ancien budget de 4,8 serait dépassé aux soirées 8 à 10 (ST-36 et ST-37 fortes en même temps, plus G-3) : c'est ce que le budget relevé achète. La voie A (sept éléments en série sur `arbitre-agents`) porte le chemin critique de la V1.

### Jalons

| Jalon | Fin de | Soirée (date) |
|---|---|---|
| Démo decision diff (« 3 violations », dépôts Rust) | ST-22 | 3 (09/12) |
| Decision diff en CI | ST-24 | 7 (13/12) |
| **J0 — piloter sa journée** (pile triée et scorée, geste courant, en CLI ; gestes des agents visibles, sans action du pilote) | ST-A1, ST-05, ST-06, ST-33 | **7 (13/12)** |
| **J1 — premier jalon utilisable : sa journée et les gestes de ses agents** (bande refaite : dépôt, pile juste à l'écran, fenêtre Touch ID, go, exécuteur, **réponse et issue lues par la session**) | **ST-A1, ST-05, ST-06, ST-33, ST-44, S6, ST-35, ST-34, ST-36, ST-37** | **10 (16/12)** |
| Bascule de la bande (G-6) | G-6 | quand Quentin juge son usage fluide (G-5) |
| État réel des sessions, lancement | ST-38a | 12 (18/12) |
| Ménage et cycle imposé | ST-39 | 15 (21/12) |
| **V1** (mémoire complète, sessions reprises, modèle par rôle) | ST-42, ST-39, ST-38b | **17 (23/12)** |
| Voir venir les limites | ST-43 | 19 (25/12) |
| Decision diff complet | ST-32 | 25 (31/12) |

**Sensibilité à `c`** (même déroulé) : `c` = 1,0 (pas de contention) ⇒ J0 soirée 5, J1 soirée 8, V1 soirée 14 ; `c` = 1,6 ⇒ J0 soirée 8, J1 soirée 12, V1 soirée 20. G-4b tranche dès la soirée 3.

Charge de J1 : 3 479 min, 26 points d'arbitrage. Charge de la V1 : 5 822 min, 41 points. Les mesures étant reconstruites (fiabilité : `recalibration_measures.md`) et `c` supposé, ces soirées sont un ordre de grandeur jusqu'à G-4b.

## Invariants C-TDD à vérifier post-implémentation

Table v3 inchangée pour les stories v3. Ajouts :

| Invariant / Property | Story | Vérification |
|---|---|---|
| INV-85 à 90, 154 · PROP-48, 49 | ST-A1 | Propriétés sur le graphe (diamants, boucles, ordre d'arrivée), `inconnu` dérivé |
| INV-10 (amendé), INV-159 | ST-A1 (check 7), ST-35 (`gui.rs`), ST-36 | Parité `GUI \ pilot_only ⊆ CLI ⊆ MCP` ; `pilot_only` invisible en CLI et MCP |
| INV-38 à 41, 153 · PROP-47 · INV-149 à 152 · PROP-46 | ST-06 | Flux d'éléments simulé et horloge ; matrice US-34 |
| INV-94 à 106, 111 à 115, 157, 158 · PROP-28, 29 · INV-117 (dépôt) | ST-33 | Formes, refus en signal, déposant non vérifié ; vrai dépôt git temporaire |
| PROP-33 (voie lecture) | ST-44 | Sessions simulées multiples ; lecture par la seule session porteuse ; déposant non vérifié |
| INV-91 à 93, 107 à 110, 156 · PROP-25 à 27, 30 à 32 | ST-34 | Source simulée ; observateur PROP-2 sur `gh` |
| INV-166 | ST-35 | `Host`, `Origin`, `GET`, encadrement ; réveils au repos en CI, CPU et mémoire en local |
| INV-116, 118, 120 · PROP-51, 52, 58 | ST-36 | Vecteurs WebAuthn, horloge simulée, verrouillage simulé |
| INV-117 (prise), INV-122 · PROP-37, 50 | ST-37 | Vrais processus ; arrêt brutal de l'enveloppe ; redémarrage |
| INV-124, 125, 133, 161, 162 · PROP-35, 36 | ST-38a | Lanceur simulé ; contrat local de l'adaptateur Claude Code selon S7 |
| INV-126, 127, 136 à 139, 141, 165 · PROP-33 (`send_reply`) | ST-38b | Lanceur simulé avec et sans canal retour |
| INV-128 à 132, 145 à 148, 163, 164 · PROP-38, 54, 57 | ST-39 | Inventaire simulé ; vrai dépôt (worktrees) ; projet Compose factice |
| INV-167 à 173, 177 | ST-41 | Cas 1 de la matrice ; portées disjointes |
| INV-174 à 176, 178 · PROP-59 à 62 | ST-42 | Permutation de l'ordre d'arrivée ; empreintes après squash |
| PROP-1, PROP-2 | rejoués par la conformance pour chaque action nouvelle ; PROP-2 sur `gh` (ST-34) et le lanceur (ST-38a) | Mode réseau coupé ; observateur |
| Seuils de mutation | chaque story, zone lue dans `zones.toml` (Full par défaut) | `cargo mutants --in-diff`, `--jobs 1` par agent sur le Mac |

## Points à trancher (niveau plan)

PL-1 à PL-9 de la v3 restent pour leurs stories (PL-1 : la voie M passe après la V1 ; PL-3 : le relais reste un module de la CLI ; PL-9 : ST-22 reprend en premier). PL-10 à PL-12 (v4) sont tranchés par les arbitrages du plan v4. Ajouts, retenus par défaut :

| # | Question | Recommandation (retenue par défaut) |
|---|---|---|
| PL-13 | PR 0 de ST-22 : modifier `50-st01-mutation.sh` (arbitrage Q1 de ST-22) ou passer par la configuration | `copy_vcs = true` dans `.cargo/mutants.toml`, même effet, aucun fichier gelé touché ; PR dédiée `ci-change` |
| PL-14 | Lecture de la réponse par un déposant non vérifié (question laissée au Spécificateur par F-1) | Même identité déclarée et même copie de travail que le dépôt ; risque d'usurpation par le même compte accepté (modèle de menace) ; à porter dans RG-25.6 à la phase 2 de ST-44 |
| PL-15 | ST-34 en voie U plutôt qu'en voie A | Oui : `arbitre-agents` reste à A seule, `arbitre-sources` change de main par arêtes ; J1 gagne deux soirées (ST-37 et ST-36 en parallèle) |

## Questions pour Quentin

Aucune question bloquante. Q1 à Q3 de la v4 sont closes par les « Arbitrages de Quentin sur le plan v4 » et ceux de `05c_da_plan_v4.md` ; PL-13 à PL-15 sont retenus par défaut et peuvent être renversés.

## Arbitrages de Quentin sur le plan v4 (2026-12-05)

- **Parallélisme : les 5 voies (F, P, A, U, D) actives en même temps.** Précisé par l'arbitrage Q-1 de `05c_da_plan_v4.md` (mode berserk) : budget relevé, plusieurs stories fortes à la fois ; reporté au § Capacité.
- **Dépendances nouvelles (A-7) déclarées une seule fois dans ST-A1.** `sha2` (no_std, empreintes de contenu dans le socle, fraîcheur de la mémoire) et `p256` (vérification des signatures WebAuthn, natif seulement) sont de la même famille RustCrypto et `p256` dépend déjà de `sha2` : un seul arbre de dépendances.
- **J1 attend la réconciliation avec la forge (ST-34)** : oui.
- **Cryptographie post-quantique.** En V1, P-256 ne sert qu'à vérifier en temps réel une preuve de présence WebAuthn sur un défi à usage unique : rien à « récolter maintenant pour casser plus tard », et l'algorithme est imposé par l'authentificateur (Secure Enclave / passkeys : ES256). SHA-256 reste sûr face au quantique (marge 128 bits). **Le chiffrement de la synchronisation (enveloppe ST-18, relais ST-19, après V1) utilisera un échange de clés hybride post-quantique** (X25519 + ML-KEM-768) : c'est là que des données pourraient être interceptées puis déchiffrées plus tard. Crates à choisir au cycle de ST-18.

## Arbitrages de Quentin sur la revue du plan v4 (2026-12-05, `05c_da_plan_v4.md`)

- **Q-1 (b), mode berserk** : les 5 voies avancent pour de vrai ; budget du soir relevé (150 min, 6,0 points) ; règle « une seule story forte » levée.
- **Q-2** : réveils au repos vérifiés en CI ; CPU et mémoire mesurés en local sur le Mac (script local, pas en CI).
- **Q-3** : l'exécuteur ST-37 reste dans J1.

## Mutation (arbitrage de Quentin, 2026-12-05)

Mutation suspendue pendant le sprint v4.1, en CI et en local, pour ne pas freiner les cinq voies. Les gardes des canaux d'exclusion (A-7) restent actives. **Rattrapage en fin de sprint** : une session dédiée mute tout le code fusionné pendant le sprint (zone `Full` d'abord : moteur, empreinte, fenêtre d'autorisation, exécuteur), tue les survivants non équivalents, puis réactive le contrôle en retirant la ligne `exit` de `50-st01-mutation.sh` (PR `ci-change`).
