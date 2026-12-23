# Backlog — stories not yet placed in the plan

Placed into `04_plan.md` at the recalibration after ST-04. Each entry is a raw need, not a spec.

**Placement status at plan v4.1 (2026-12-05):** BL-4 placed; BL-1 partly placed; BL-2 and BL-3 left, with a reason under each entry.

## BL-1: PR dependency graph, sorted by measured priority

**Raised by Quentin, 2026-11-04.**

**Need.** A view of the PRs I have to handle (review, merge, follow up), shown as a graph: edges are merge dependencies, and nodes are ordered by a measured priority, not a hand-set one.

**Dependencies (edges).**
- Within one repository: stacked PRs (a PR based on another PR's branch), explicit references (`Depends on #12`). → **OSS**.
- Across repositories and services of an organisation: merge dependencies between PRs of different repos. → **Enterprise** (outside the public repository; `CADRAGE.md`: "multi-repository graph").

**Priority factors.**
1. Customer urgency — an external signal (ticket, label, named customer), fed by a source adapter, like the calendar for planning.
2. What it unblocks — number of PRs waiting behind it in the graph.
3. Age.
4. Criticality of the touched zone (`Full` > `Std` > `Gen`, from the `zones.toml` files; provided by the decision diff module).

**Constraint: the score stays explainable.** The tool arbitrates nothing alone (planning principle):
- weighted sum with user-adjustable weights;
- per-PR breakdown shown (e.g. "customer urgency +40, unblocks 3 PRs +25, 9 days +10, zone Full +15");
- when two PRs are too close to order, a question is raised to the user instead of an arbitrary order.

**Placement.** Mainly the planning module: PRs become items of the sorted stack, the graph is a third view next to the stack and the calendar, enabled by a generic "blocks" relation between items. Decision diff supplies zone criticality. Two modules, so the 10-interview guard does not apply.

**Open at placement time.** Source of customer urgency (which tracker first), default weights, the threshold for "too close", the forge API used to read PRs (GitHub first).

**Status (plan v4): partly placed.** Its foundations are in V1: generic item and "blocks" relation (ST-A1), explainable weighted score with "unblocks" and a per-item breakdown (ST-06), GitHub source read through `gh` (ST-34). Not placed yet: PRs as source items with stacked-PR edges, the graph view, customer urgency and zone criticality. Reason: wait until the V1 score is used on real gestures, so that weights and factors come from use, not guesses.

## BL-2: several calendars and several accounts

**Raised by Quentin, 2026-11-06.**

**Need.** Planning reads and writes more than one calendar, possibly from more than one account (e.g. a personal Google account and a Workspace account), and places items across them.

**Status (plan v4): not placed.** Calendars come after V1; this is checked at the cycle of ST-09 and ST-10.

**Placement.** Planning module, calendar adapters (ST-15b Google, ST-17 CalDAV). To check at placement time: what the specs assume today (one account per adapter?), where conflicts between calendars are resolved, how credentials are stored per account.

## BL-3: open rule language over code facts

**Raised by Quentin, 2026-11-06 (ST-22 cycle).**

**Need.** Beyond the closed rule families of v1 (import boundary, domain types, forbidden calls), a rule language that expresses arbitrary invariants as queries over the facts the extractor produces (imports, symbols, calls, type references; S4-R fact model).

**Constraint.** Verdict stays deterministic, without AI, and each rule stays readable by a non-specialist through its description (AC-14.4).

**Placement.** Decision diff, after ST-23 and the OSS trials show what the families cannot express.

**Status (plan v4): not placed.** Same reason: ST-23 has not run yet.

## BL-4: agents module

**Raised by Quentin, 2026-12-05.** Source: `.ctdd/cadre/bande-agents-2026-12-05.md` (needs B1 to B11, 20 pain points). Those needs and pain points are requirements, not suggestions.

**Need.** Manage the execution side of agentic work: work items and their C-TDD cycle, the real state of agent sessions (active, blocked on permission, stopped), the model assigned per role, the resources each work item creates (worktrees, containers, caches, sessions) returned at its end, LLM consumption and limits seen before they hit, with work resuming without the human.

**Boundaries.** The agents module produces actions, it does not order them: planning sorts. The generic item (action, decision, commitment), the "blocks" relation (shared with BL-1) and the source adapters live in the foundation, so no module depends on another. Independent of any one agent runtime: Claude Code is one source among others.

**Order inside the module.** 1) an adapter that reads the agents' tasks and feeds them into the planning stack (the harness strip, rebuilt); then one story each for resources, consumption, enforced C-TDD cycle. Context isolation (B11) is V2.

**Open at placement time.** Lane and position in `04_plan.md`, the foundation stories it needs (generic item, "blocks" relation), first sources supported by the adapter.

**Status (plan v4): placed.** Foundation in ST-A1 (lane F); lane A: S7 → ST-33 (gesture deposit) → ST-44 (pilot actions on gestures, answer read back by the session) → ST-37 (executor) → ST-38a (launch, real state) → ST-39 (enforced cycle, cleanup) → ST-38b (resume, model per role), then ST-43 (limits, right after V1); lane U: S6 → ST-35 (`arbitre serve`, local PWA) → ST-34 (sources, reconciliation) → ST-36 (stack on screen, presence window, go). Plan v4.1. Shared memory (B12) in ST-41 and ST-42. Context isolation (B11) is V2; US-33 is out of the plan.

## BL-5: finer fingerprint granularity for knowledge

**Need.** Knowledge fingerprints are per file (ST-41, A-4): one change anywhere in a large cited file marks every knowledge citing it "to recheck".

**Idea.** Fingerprint a narrower part (line range, symbol) robust to edits elsewhere in the file. Quentin wants to design it as an exercise.

**Open at placement time.** Trigger: ST-42 shows the noise is real. Mechanism and its stability under edits above the cited part.

## BL-6: work that goes on when a usage limit hits, and several providers

**Raised by Quentin, 2026-12-07 (ST-43 cycle).**

**Need.** When a usage limit is hit, sessions should carry on without the pilot: wake a waiting session when its limit lifts, and move a session to a fallback model declared for its role (QD-4, AC-31.3 of US-31, RG-31.3, PROP-56). Later, several providers and models (RG-30.5), where a fallback can really escape a limit.

**Why deferred.** One provider today, and the limits seen so far (`five_hour`, `seven_day`) are account-wide, so a same-provider fallback model does not escape them; waking at the lift is the only part with value now and it rests on unmeasured tool behaviour (resume of a background session). ST-43 delivers what makes the situation visible first: the 5-hour and 7-day gauges, the 80 % alert and the limit-hit event.

**Idea.** The v1 design is kept in `.ctdd/stories/ST-43/` at commit `a3f58ba` (specs RG-ST43-1.x to 3.x there): a wake push at `resets_at` plus a margin through the ST-38b push route, backoff and a stop after three tries, cancelled by the pilot's stop; fallbacks as an ordered list in the role declaration, used only for a model-scoped limit kind, behind a capability until a live run shows a resume on another model keeps the session's settings; the tool's own `--fallback-model` flag to test first.

**Open at placement time.** Trigger: a second provider, or a model-scoped limit kind seen in a transcript, or the pilot losing hours again to a limit that lifted unnoticed. Whether `--fallback-model` covers a usage limit and `--bg`; whether `claude --bg --resume <id>` after a lift works against the real tool (ST-38b live run).

**Lead to study: Agent Client Protocol (ACP) as the common protocol (Quentin, 2026-12-23).** Part of the provider spike (epic 7, story 3). Nothing is built before the study is concluded.

- *Hypothesis.* The existing `Launcher` port (`crates/agents/src/launcher.rs`) implemented by one generic ACP client, plus only what each provider makes unavoidable. First candidate for the experiment: Mistral Vibe through `vibe-acp`.
- *To verify, on the real tool:* creation, resume, notifications, permissions, passing on the pilot's decisions, cancellation, quotas, choice of the model, and living with our MCP server.
- *Before any decision:* the existing Rust SDKs, and how mature each implementation is. A dependency is a foundation amendment (`CONTRIBUTING.md`).
- *To challenge independently,* by a reviewer who did not write the study. Starting questions, none verified yet: `Launcher` starts detached sessions and lists them again after a restart of Anvil, does ACP allow that or does the agent live and die with its client? Who holds the permission: does an ACP permission request go through Anvil's presence check, or around it? What is lost for Claude Code against today's adapter (usage limits, effective model, last sign)? Does one common protocol cost less than two direct adapters?

## BL-7: the pilot can override "the work item is not finished" at the merge

**Raised by Quentin, 2026-12-23.**

**Need.** When Anvil knows that a pull request belongs to an unfinished work item, it refuses the merge (`cycle_refused`) and offers no override. The pilot may want to read a small pull request themselves and merge it; today they do it on GitHub.

**Idea.** The override that already exists for a failed test: a written reason and Touch ID, for the pilot only. Agents stay refused.

**Open at placement time.** Whether it also covers a pull request that changed since its validation (same code, answered today by `rebind`). It changes the merge gate and signed contract rows (`docs/contract/ST-208.md`): the pilot signs them.
