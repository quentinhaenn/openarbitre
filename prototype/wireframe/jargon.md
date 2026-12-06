# Plain words (AC-9.3)

One word per concept on screen. Left: the internal or ambiguous term (code, specs, earlier prototypes). Right: what the screen says.

| Internal or ambiguous term | On screen | Notes |
|---|---|---|
| gesture, pile entry, arbitration, item to decide | **request** | Every entry of the list that needs the pilot. |
| the pile, the stack, current gestures | **Needs you** | The list itself (project home, sidebar). |
| waiting (on a gesture) | **waiting for you** | |
| authorize / go | **Authorize** | Button. A merge request says what and into what: "Authorize: the agent merges #212 into main". |
| revoke | **Refuse** | With an optional reason the agent reads. |
| decide, choose, reply, arbitrate | **Answer** | One verb for every reply to an agent or an orchestrator. |
| by_hand form | **By hand** | Not a risk level; the badge says what kind of action it is. |
| decision form | **Your choice** | |
| defer | **Remind me** (in 1 hour, this afternoon, tomorrow) | Moves it down your list; the agent keeps waiting. |
| presence window, presence | **Touch ID window** | Opened only by Touch ID; closes after its time or on "Close". |
| critical target (`critical_targets`) | **critical target** | Always shown with its name and a link to Settings › Safety. |
| scope production / preprod / merge / draft | **live product / test environment / main branch / draft** | Shown as "Where" and "Effect". |
| stale, not reconciled | **Source changed** | Struck through; cannot be authorized as is. |
| outcome unknown | **Outcome unknown** | No retry offered: check the live state first. |
| lease, executor | (not shown) | The screen says "the executor reports the outcome". |
| session (Claude Code / Codex process) | **session** | |
| orchestrator | **orchestrator** | Explained once on screen: "runs this project's stories step by step and asks you the decisions". |
| chantier | **story** | |
| story (C-TDD) vs task | **story** = a piece of work run through the steps; **task** = one implementation task of its plan | "New story" starts one. |
| C-TDD phases 1 to 8 | **Story, Specs, Architecture, Plan, Challenge, Test scaffold, Build, Review** | Architecture stays (system design, not interface design); Devil's advocate → Challenge; Skeleton → Test scaffold. |
| zone Full / Std / Gen | **Critical / Normal / Generic** (kind of code) | Settings section "Steps by kind of code". |
| phase not required by the zone | **not required for this kind of code** | Differs from **skipped** (decided during the story). |
| invariants | **Rules that must hold** | In the PR panel. |
| decision diff | **What it decides** | |
| held by (a session holds a PR) | **worked on by** / column **Session** | |
| item (own) | **your task** | Your own entries in Today. |
| TBox, kinds, attestation | **kind**, **last confirmed by** | In knowledge cards. |
| memory, shared memory | **Knowledge** / "What <project> knows" | |
| global scope | **Global** | Notes that belong to no project. |
| friction, need | **Friction**, **Need** | Inbox. |
| idle / silent | **Idle** (nothing to do) / **Silent** (no sign of life for 30 min) | |
| waiting for permission | **Waiting for your permission** | Session state, distinct from "Waiting for your answer". |
