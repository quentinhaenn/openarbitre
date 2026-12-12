# ST-177: agent panel (contextual chat from every screen)

Light cycle (`docs/decisions/light-cycle.md`), zone Gen, UI only (`crates/web/ui`, no Rust).

## Need
The pilot talks to an agent from any screen, without leaving it: a drawer opened from the top bar, closed by `Esc`. The conversation views of `MyAgent.tsx`, `Orchestrator.tsx` (chat) and `Sessions.tsx` (per-row messages) are replaced by it.

## Acceptance criteria
- AC-1 Target by scope: global gives my agent (`my:agent` orchestrator record); a project gives that project's orchestrator; a story view open gives the story's live session. A chip names the target.
- AC-2 A story without a live session: the thread shows the project's orchestrator thread and, inside the chat, "Launch the story" (`agents.session.launch`; a `story_blocked` refusal is shown as the server worded it). Writing a message discusses the story with the project's orchestrator, the story id as reference.
- AC-3 Every message carries a REFERENCE line (view plus selected KG node, or PR locator/head/decision id, or story id/phase): never content. Text sent is `reference + newline + text`, at most 1000 characters in all; longer is refused before sending.
- AC-4 The thread is the server's, oldest first, merged without duplicates, last 200.
- AC-5 Pilot-only calls need the presence window: closed, the panel offers the Touch ID prompt the app already has; nothing is sent without it.
- AC-6 `Esc` closes. Talking authorizes nothing.
- AC-7 A small "Agents" supervision list (who runs, state, stop) stays on the Agents screen; the conversation views are gone.

## Tasks
T-1 pure logic `agentPanel.ts` (target, reference, compose, merge, launch state); T-2 shared selection state `selection.ts` fed by Review, Knowledge, Story; T-3 `AgentPanel.tsx` + top-bar button; T-4 Agents screen reduced to supervision; Orchestrator/MyAgent chat removed; T-5 input cases for `agents.session.send` and `agents.session.launch`.
