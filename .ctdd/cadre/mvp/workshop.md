# C — Anvil's workshop

[General orchestrator](README.md) · Proposed breakdown for pilot review · Baseline `cbe0c9e7`

**Framing, 2026-12-19:** [workshop/](workshop/README.md) holds the audit, references, requirements, information architecture, design system, three interactive prototypes and the proposed breakdown.

**Outcome.** A domain expert can find where judgment is needed, explore a consequence and inspect the evidence behind it. An engineer can follow the same object down to the actual law, test and source range. Preserve the user's place while changing depth.

## Starting point and design direction

Read [interface rebuild](../refonte-6-epics.md), [snapshot and triage plan](../refonte-6b-epics.md), [earlier design brief](../ui-v2/brief-2026-12-12.md) and [palette rules](../../../docs/brand/palette.md). Reuse [the current UI](../../../crates/web/ui/src/screens), especially ST-168 Cockpit, ST-171/172 Review, ST-174 Laws and ST-177 agent panel. Inspect actual behavior before reusing the old wireframe. Laws.tsx currently renders a preformatted source listing with diagnostics and offers compile/check and verify. The [UI manifest](../../../crates/web/ui/package.json) already has React, TypeScript, Tailwind, Lucide and xterm.

**A forge and a library.** Keep Anvil's mark, blue actions, material bronze or gold, warm paper and deep blue metal. In Forge, use restrained dwarven geometry, engraved dividers and a precise metalwork rhythm. In Parchment, use fine elven linework, generous margins and editorial typography. Keep glyphs and text readable at workday density. Preserve other supported themes through semantic tokens. Gold never denotes a button. No unlabelled color-only states.

Use a short glint for a new revision, a seal with text for a verified result and an illuminated connection for a newly available dependency. Every cue must still work without movement. Respect reduced motion, keyboard navigation, focus visibility, contrast and small screens. Avoid constant animation, ornamental noise and generic grids of interchangeable cards. Never invent evidence to decorate the UI.

## Three complementary journeys to prototype

Use one fictional case in all three. A link expires at noon. A reader opens it at 11:58 and requests another page at 12:01. Compare immediate refusal with a grace period ending at 12:15. Distinguish access to a new page from content already downloaded.

1. **La relève — pilot queue.** Put decisions, review requests and blockers ahead of autonomous work. Show the reason, affected work, owner and allowed actions. Expand the responsible session or phase in place. A blocked agent and an agent waiting for a peer need different treatment.
2. **Le banc d’essai — behavior.** Let the pilot move across the boundary and compare outcomes at 11:59, 12:00, 12:01 and 12:15. Identify the rule and assumptions. Clearly label simulated examples and unsupported cases. Limit the MVP to a demonstrable scenario backed by explicit inputs. A general simulator is optional later.
3. **Le registre — memory and evidence.** Compare current and proposed rules, reasons, history, tests and uncovered cases. Follow a decision into its exact excerpts and back. Keep the full PR accessible. Use these as design hypotheses to test before committing to navigation.

## Proposed packages

| ID | Depends on | Work and review evidence |
|---|---|---|
| C1 | All three approvals | Audit the current interface, tokens and journeys. Present the same screen in Forge and Parchment, with motion and reduced-motion states. Pilot selects the direction. |
| C2 | C1 | Prototype the three journeys. Test whether a domain expert can explain the change, consequence and remaining uncertainty. Return missing fields to A and B. |
| C3 | C2 | Establish common navigation and components for decisions, excerpts, laws, verdicts, transitions and provenance. Preserve project, revision and scroll position. |
| C4 | C1, A4 for integration | Build the law editor and rendered documents described below. Prototype against fixtures while diagnostics and revision contracts settle. |
| C5 | C3, A3 | Connect the pilot queue, agent and phase views to real states and allowed transitions. Demonstrate restart and recovery. |
| C6 | B1 and C2 for prototype, C3 and B5 for integration | Follow PR to decision to explanation, scenario where supported, evidence and history. Handle unresolved blocks, stale reviews, rejection and clarification. |
| C7 | C4–C6, A5 and B5 | Run the three journeys with real data, keyboard and narrow screens, both signature themes and reduced motion. Record what the pilot understood and had to reopen. |

## Native C-TDD reading and editing

Provide readable Markdown with heading navigation, tables, links and highlighted code, plus access to source. For .law offer synchronized domain reading, highlighted source and verification views. Identify authored text separately from generated interpretation. Keep .spec generated and inspectable. Show diagnostics at the exact expression, links to symbols and tests, rule-by-rule activations, verdict revision and pending edits.

Prototype editing with unsaved drafts, discard, conflict handling and explicit save to the intended worktree. Respect existing authority, presence and locks. Never overwrite an external edit or silently apply a change to main. Show what became stale after an edit. Rust owns semantics. Verify on the selected revision and label older results. Distinguish compilation, test coverage and formal proof.

## References and design decisions

- [T3 Code](https://t3.codes/docs/thread-sidebar) for attention and autonomous work, [Conductor](https://www.conductor.build/docs/reference/diff-viewer) for continuous review, [Linear](https://linear.app/docs/triage) for triage.
- [Delta](https://zed.dev/blog/introducing-delta) for conversational provenance, [Stately](https://stately.ai/docs/simulate-mode) for behavior exploration, [Lovable](https://docs.lovable.dev/features/preview-toolbar) for interaction with the product itself.
- [Kiro](https://kiro.dev/docs/specs/) for spec navigation and [Rattle](https://github.com/anthropics/rattle) for explicit guarantees and assumptions. Borrow interaction principles. Keep Anvil's own visual language.
- Evaluate [Base UI](https://base-ui.com/react/overview/about) for unstyled accessible controls, [Pierre Diffs](https://diffs.com/) for annotated excerpts and [CodeMirror 6](https://codemirror.net/examples/lint/) for editor diagnostics. Compare with existing primitives on accessibility, bundle cost, licensing and maintenance. No dependency is approved here. Follow the foundation amendment process.

## Exit evidence

- [ ] The pilot identifies what needs attention and why, without opening a terminal. Autonomous work remains inspectable.
- [ ] A reviewer understands a decision, checks an excerpt and finds the unexplained remainder. Full diff and permission boundaries remain intact.
- [ ] A law can be read, edited, checked and verified safely. Rendered documents remain faithful to source.
- [ ] The pilot recognizes one Anvil identity across the journeys. Record visual and interaction checks on desktop and narrow screens. Label every remaining fixture. Study-critical paths must use the real engines.

Approve the three journeys, the editor scope and the visual direction separately from any future library choice. Detailed art and navigation are still open for pilot review.
