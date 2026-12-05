# Requirements — ST-A1: Foundation amendment — item, edges, pilot, caller identity, shared ports

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-A1, § "Amendements du socle : placement", § "Points de collision", § "Règles partagées entre stories", "Arbitrages de Quentin sur le plan v4" and "… sur la revue du plan v4"; `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05" (data model, ports, A-1 to A-8, CONFLIT-32, K-12, AMB-23 to 25) and its arbitrations Q-A1, Q-A2; `.ctdd/cadre/02_specs.md` SPEC-US-19 (RG-19.1 to 19.10), RG-6.1, RG-6.2, RG-20.7, RG-21.1, RG-21.10, RG-25.12, threat model, INV-85 to 90, 154, 159, INV-10, PROP-48, 49, and every "Arbitrages de Quentin" section; `.ctdd/cadre/01_story.md` arbitrations of 2026-12-05; `.ctdd/cadre/05c_da_plan_v4.md` (F-4, F-5, F-6, F-7) and its arbitrations; `CONTRIBUTING.md` "Frozen contract (ST-04)", "Adding a module", "Adding a surface", "Dependencies".

Names follow the `CONTRIBUTING.md` glossary. New terms (proposed code names, confirmed by the specs):

| Spec term (French) | Code name |
|---|---|
| élément | item, `Item` |
| type d'élément (geste, décision en attente, engagement daté, connaissance) | `ItemType` (`Gesture`, `PendingDecision`, `DatedCommitment`, `Knowledge`) |
| statut stocké (actif, fait, supprimé) | `StoredStatus` (`Active`, `Done`, `Deleted`) |
| statut (avec inconnu, dérivé) | `Status` (`Unknown` derived) |
| destinataire (pilote, agent) | `Recipient` (`Pilot`, `Agent`) |
| créateur, objet d'origine | `Origin` (`creator`, `object`) |
| arête, `bloque`, arête retirée | `Edge`, name `blocks`, `retired` |
| opération d'élément | `ItemOp` |
| jouable, débloque, débloque direct, boucles | `playable`, `unblocks`, `unblocks_direct`, `cycles` |
| élément de travail | `Item::is_work()` (false for `Knowledge`) |
| appelant (identité de session) | `Context.caller` (from `ARBITRE_SESSION`) |
| action réservée au pilote | `pilot_only` action |
| port dépôt git, port forge | `Repo`, `Forge` |
| réglages | settings (`arbitre/settings`) |

## Context
The v4.1 plan opens five lanes at once. Planning (ST-05), agents (ST-33, ST-44), the pilot's interface (ST-35, ST-36) and MCP (ST-07) all need the same few things that only the frozen foundation may hold: one item with its "blocks" edges that every module sees, a way to keep the pilot's actions away from agents, the identity of the session that calls, and the git and forge ports with simulators. ST-A1 adds them once, as a planned foundation amendment, and freezes only what more than one lane consumes or what milestone J1 needs (F-4). It ships as two code PRs and one CI PR, merged in this order: PR 1 unblocks ST-05 and ST-33, PR 2 unblocks ST-07, ST-34, ST-35 and ST-44, CI-1 closes the story.

## Target users
- **Pilot (solo user)**: sees one pile whatever module or agent produced an item, trusts what is playable, and is the only one who can declare done, choose an option or change settings.
- **Agent sessions**: deposit and read items through the CLI and the MCP, identified by their session; never see a pilot action.
- **Development agents of lanes P, A, U, D, F**: build their story on a frozen contract without touching shared files beyond one line.

## User Stories

### US-1: One item shape for every module, with its origin visible (PR 1)
**As a** pilot, **I want** every item (from planning, agents, a source or myself) to have the same shape and to show who created it, **so that** one pile can hold everything and I always know where an item comes from (RG-19.1, RG-19.2, RG-6.1, RG-6.2, RG-21.1, CONFLIT-18, CONFLIT-22, CONFLIT-28, K-12; INV-85, INV-86).

**Acceptance Criteria:**
- [ ] AC-1.1: An item has a non-empty title, a type among gesture, pending decision, dated commitment, knowledge, a stored status among active, done, deleted, a creator, an optional origin object, a recipient (pilot by default), an optional parent and an optional due date.
- [ ] AC-1.2: The creator is a module id, `user`, `arbitre` (the foundation, K-12) or a source (`source:<id>`). An item without a creator, or with a creator the build does not know, is refused with an explicit error.
- [ ] AC-1.3: A module creates items in its own name only: it cannot write an item whose creator is another module. It may create an item on behalf of the user (creator `user`) `[HYPOTHESIS]`.
- [ ] AC-1.4: Empty title, unknown type, a dated commitment without due date, removing the due date of a dated commitment, or changing the type to dated commitment without a due date: each is refused (RG-6.1).
- [ ] AC-1.5: Every listing or display of an item, structured output included, shows its creator.
- [ ] AC-1.6: Knowledge items exist as a type but never count as work: one predicate says "is work", and it is false for knowledge.
- [ ] AC-1.7: A module keeps its own extension of an item in its own namespace, under the same id; the item record itself is the foundation's (RG-5.3 holds).

**Nominal cases:**
- The agents module creates a gesture; `arbitre item list` shows it with creator `agents`.

**Identified edge cases:**
- An item created by a module now disabled keeps its creator and stays readable (US-3).
- Operation on an unknown item id: explicit refusal (RG-6.2).

### US-2: I know what is playable, what it unblocks, and loops never hide work (PR 1)
**As a** pilot, **I want** playability and "what it unblocks" computed, never typed, **so that** my pile never offers something blocked and shows what unblocks the most (RG-19.3, RG-19.4, RG-19.5, AMB-23; INV-87, 88, 89).

**Acceptance Criteria:**
- [ ] AC-2.1: An item is playable if and only if it is active, none of its blockers is active, and it is not in a loop of "blocks".
- [ ] AC-2.2: A blocker done or deleted stops blocking; the edge is kept.
- [ ] AC-2.3: "Unblocks" counts every active item reachable through active items, each once (diamond A→B, A→C, B→D, C→D: 3); "unblocks directly" counts the active items it blocks (chain A→B→C: 2 and 1).
- [ ] AC-2.4: Adding locally an edge that closes a loop is refused. A loop that arrives otherwise (merge, source) is accepted, every item in it is not playable, the loop is reported, nothing is deleted.
- [ ] AC-2.5: An edge to an unknown item is refused at creation; an edge received toward an item not yet known is kept and ignored for playability until the item arrives.
- [ ] AC-2.6: Results do not depend on the order in which items and edges arrived.
- [ ] AC-2.7: No "blocks" edge may point to or from a knowledge item.

**Nominal cases:**
- A blocks B, A is done: B is playable.

**Identified edge cases:**
- Two blockers, one done: still blocked.
- A self-loop (A blocks A) is a loop.

### US-3: Parents and disabled modules never change playability (PR 1)
**As a** pilot, **I want** "part of" to group items without blocking them, and a disabled module's items and edges kept, **so that** grouping and toggling never lose or hide work by accident (RG-19.6, RG-19.7, AMB-24; INV-90, INV-154).

**Acceptance Criteria:**
- [ ] AC-3.1: An item has at most one parent; an item that has a parent cannot be a parent (depth 1). Setting a parent to an item that has a parent is refused.
- [ ] AC-3.2: A parent has no effect on playability nor on "unblocks".
- [ ] AC-3.3: A parent never becomes done on its own. When all of a parent's non-deleted children are done, the foundation reports "this parent may be done" so that one question per parent can be asked.
- [ ] AC-3.4: Disabling a module deletes none of its items or edges; an active blocker of a disabled module keeps blocking; enabling it shows them again. The item graph ignores the enabled state; only surfaces filter what they display.

**Identified edge cases:**
- Last child done: one "parent done?" report, the parent stays active.

### US-4: An item whose source is not read in time shows as unknown, never as fine (PR 1)
**As a** pilot, **I want** an item read from a source that failed or is too old to show as unknown, **so that** I never take a stale state for a reassuring one (RG-19.10, AMB-25; PROP-49).

**Acceptance Criteria:**
- [ ] AC-4.1: The status of an active item read from a source is unknown when the last read of that source failed, when its age exceeds the source's maximum age, or when the source was removed; otherwise the status is the stored one.
- [ ] AC-4.2: Unknown is never stored; it is derived at each read from the item and from what is known of its source at that moment.
- [ ] AC-4.3: An unknown item stays in the pile, marked, and keeps blocking what it blocks; it is never shown as done.
- [ ] AC-4.4: Items not read from a source are never unknown.

**Identified edge cases:**
- Source back after a failure: status returns to the stored one at the next read, no write needed.

### US-5: An edge I retired stays retired (PR 1)
**As a** pilot or a session, **I want** to retire a "blocks" edge, and restore it, through the CLI and the MCP, **so that** I can break a loop or a wrong dependency, and a source that keeps asserting it does not bring it back (RG-19.9, RG-25.12 "retirer une arête" is not a pilot action; PROP-48).

**Acceptance Criteria:**
- [ ] AC-5.1: `arbitre item` lists items (with derived status, playable, unblocks, creator) and shows one item with its edges.
- [ ] AC-5.2: Retiring an edge marks it retired, with its author; it no longer blocks.
- [ ] AC-5.3: A source that asserts a retired edge again does not restore it; only an author who is not a source restores it.
- [ ] AC-5.4: The same two sources asserting the same edge make one edge.

### US-6: Only the right party closes an item (PR 1, pilot part in PR 2)
**As a** pilot, **I want** an item's stored status to change only by its creator module, by any module if I created it, by its source, by the executor, or by me through the interface, **so that** no agent closes my decision and `plan done` cannot close an agent's gesture (CONFLIT-32, RG-20.7, RG-25.12).

**Acceptance Criteria:**
- [ ] AC-6.1: A status change by its creator module, by any module when the creator is `user`, or by the item's source, is accepted.
- [ ] AC-6.2: A status change by a module that did not create the item (creator not `user`) is refused with an explicit error.
- [ ] AC-6.3: The pilot can declare done any active item, unknown ones included, through a pilot action (US-9).
- [ ] AC-6.4: A done item may return to active, and a deleted item be recovered: see Questions (answer decides who may).

**Identified edge cases:**
- `plan done` on a gesture created by `agents`: refused.

### US-7: An item change and the module's own data succeed or fail together (PR 1)
**As a** development agent, **I want** one call that applies item operations and writes of my module's namespace in one transaction, **so that** a crash never leaves an item without its extension or the reverse.

**Acceptance Criteria:**
- [ ] AC-7.1: A module's store view reads items and edges (by id, by filter) and applies item operations together with writes of its own namespace in one atomic apply.
- [ ] AC-7.2: A simulated abrupt stop in the middle leaves either both or neither.
- [ ] AC-7.3: A refused item operation in the batch refuses the whole batch; nothing is written.

### US-8: An action knows which session calls it (PR 1)
**As a** development agent of lane A, **I want** the CLI and MCP to give each action the session identity found in `ARBITRE_SESSION`, **so that** ST-33 can mark a deposit "verified" or "unverified depositor" (A-4, RG-21.10).

**Acceptance Criteria:**
- [ ] AC-8.1: When `ARBITRE_SESSION` is set and not empty, the action's context carries its value as the caller; otherwise the caller is absent.
- [ ] AC-8.2: The author of writes is unchanged by the caller.
- [ ] AC-8.3: The conformance environment sets it, so every surface is compared with the same caller.
- [ ] AC-8.4: ST-A1 does not check the identity against launched sessions (ST-38a does).

### US-9: Pilot actions exist only in the interface (PR 2)
**As a** pilot, **I want** some actions marked as mine only, never offered nor accepted through the CLI or the MCP, **so that** no agent can authorise, close or settle on my behalf (A-1, RG-25.12, CONFLIT-26, CONFLIT-27; INV-159).

**Acceptance Criteria:**
- [ ] AC-9.1: An action can be marked pilot only; a pilot-only action that does not change data is refused when the catalogue is built.
- [ ] AC-9.2: Pilot-only actions do not appear in the CLI help, in the CLI's module list, nor in the MCP's list of tools (from ST-07, through the surface registry).
- [ ] AC-9.3: An explicit call of a pilot-only action from the CLI is refused with the new error id `pilot_only` (category refusal, exit 1), and changes nothing.
- [ ] AC-9.4: A pilot-only action whose author is not the interface user is refused before the module runs (defence in depth).
- [ ] AC-9.5: The foundation offers three pilot-only actions: declare an item done, choose an option on an item, set a setting.
- [ ] AC-9.6: Settings are key → value; each story declares its own keys and default values in its own crate; a key is namespaced by its owner `[HYPOTHESIS]`.

**Identified edge cases:**
- Declare done an item already done: no effect, success.
- Choose an option not offered by the item: refused.

### US-10: Surfaces stay in parity, pilot actions excepted (PR 2)
**As a** development agent of lanes F and U, **I want** the conformance test to check "interface minus pilot actions ⊆ CLI ⊆ MCP, same result on the intersection" and "no pilot action on CLI or MCP", **so that** the MCP (ST-07) and the interface (ST-35) plug in without amending the test (A-2, INV-10 amended).

**Acceptance Criteria:**
- [ ] AC-10.1: The fake module has one pilot-only action; the conformance test is green for it.
- [ ] AC-10.2: Breaking parity on purpose (a pilot-only action shown on the CLI, or a non-pilot action missing) makes the test fail (wrong case tried).
- [ ] AC-10.3: A later surface (MCP, interface) is added with one file and one registry line, as today.

### US-11: Shared ports for git and the forge, with simulators (Repo in PR 1, Forge in PR 2)
**As a** development agent of lanes A, U, D, **I want** one git port and one forge port in the foundation, each with a simulator, **so that** agents, sources and decision diff test against the same contract (A-6).

**Acceptance Criteria:**
- [ ] AC-11.1: The git port answers: head of a copy, tracked files clean, ancestry, protected branch, fingerprints of paths in a copy or on the default branch (absent when missing), worktree add, remove, list, default branch.
- [ ] AC-11.2: The forge port reads an object (a review or a CI run) by kind and locator: open, closed or merged, its version, its head when known.
- [ ] AC-11.3: Each simulator is commandable (state set by the test, failure on demand) and ships only in test builds.
- [ ] AC-11.4: No real adapter in ST-A1 (ST-33 writes git, ST-34 the forge).

### US-12: New dependencies declared once (PR 2)
**As a** maintainer, **I want** every V1 shared dependency declared once, with its reason, after the spike S6 confirms the list, **so that** no lane adds one on its own (A-7).

**Acceptance Criteria:**
- [ ] AC-12.1: The dependency list of the plan (A-7, F-5) is declared in the workspace and in the dependency decision record, with versions confirmed by S6 (5).
- [ ] AC-12.2: PR 2 is not opened for review before the S6 verdict on (5).

### US-13: Crate boundaries are checked by CI (CI-1)
**As a** maintainer, **I want** CI to fail when a module depends on another module, on the SQLite adapter, on the sources adapters or on the memory crate, and to build the browser crates for the browser, **so that** the foundation boundaries hold for every lane (A-8).

**Acceptance Criteria:**
- [ ] AC-13.1: A forbidden edge added on purpose makes `scripts/ci.sh` fail (wrong case tried on the CI-1 branch).
- [ ] AC-13.2: The browser build check covers the memory crate and the web crate when they exist, and does not fail while they do not.
- [ ] AC-13.3: CI-1 touches no `*-st01-*` file and no path under `crates/`; it carries the `ci-change` label, set by Quentin.

## Global business rules
- **Freeze rule (F-4)**: ST-A1 freezes only what more than one lane consumes or what J1 requires. Single-consumer layouts (`source`, `authenticator`, `attestation`, `tbox-*`, `compatible`, `project`) and the `TextIndex` port are born in their own story, in new files.
- **After ST-A1**, `arbitre-core` changes only by new declared files plus one `mod` line at the end of `lib.rs`.
- **Reserved command words**: `memory`, `item`, `serve`, `mcp` join `arbitre`, `module`, `test`.
- **Nothing changes on failure**: a refused operation writes nothing.
- **Offline**: every ST-A1 action works without network.
- **Merge order**: PR 1 → PR 2 → CI-1; merge commits only.

## Out of scope
- The `arbitre/source` layout, the source read loop and reconciliation (ST-34); ST-A1's unknown status takes source freshness as an input.
- Real git and forge adapters (ST-33, ST-34).
- The interface and the GUI surface (ST-35, ST-36); the MCP surface (ST-07).
- Pilot actions on gestures: authorise, withdraw, send back (ST-44); execution (ST-37); sessions and roles (ST-38a, ST-38b); TBox and projects (ST-41, ST-42).
- Checking the session identity (ST-38a); "where were we" (RG-27.3, ST-38b).
- Creating the "parent done?" question item (the question mechanism is planning's, RG-13.7).
- `replaces`, `duplicate_of` edges (after V1); synchronisation.
- Memory, full-text index (ST-41).

## Hypotheses
- [HYPOTHESIS] A module may create an item on behalf of the user (creator `user`), never in another module's name.
- [HYPOTHESIS] Settings keys are namespaced `<owner>.<name>` and validated by their reader, which falls back to its default; the foundation stores any well-formed key.
- [HYPOTHESIS] An empty `ARBITRE_SESSION` means no caller.
- [HYPOTHESIS] The executor of RG-25.4 writes as the agents module, the creator of every gesture: "executor" needs no separate case in V1.
- [HYPOTHESIS] Zones: `item`, `graph` and the closing rule are Core / Full (mutation ≥ 85 %); ports, catalogue flag and conformance are Supporting / Std; CI-1 is Gen.

## Open questions
Questions for Quentin are at the end of `02_specs.md`.
