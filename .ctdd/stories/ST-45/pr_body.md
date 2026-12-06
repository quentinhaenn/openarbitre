## ST-45: pilot interface design — frozen wireframe

Design story: no production code. The deliverable is the wireframe the interface will be rebuilt from (in React, `docs/decisions/ST-45-interface-stack.md`).

**What is in this PR** (`.ctdd/stories/ST-45/`)
- `01_story.md`: needs US-1 to US-10, Quentin's answers.
- `feedback_proto_v1.md` … `v6.md`, `frictions_prototype.md`: Quentin's feedback on each prototype iteration, the frictions noted while using it, ideas for later.
- `review_proto_v5.md`: internal adversarial review; `roast_v8.md`, `roast_v9.md`: two external roasts and their triage.
- `wireframe/`: 19 annotated desktop frames (open `wireframe/index.html` for the gallery), `jargon.md` (plain words, AC-9.3), `notifications.md` (closed list, AC-8.1).
- `wireframe-roast.pdf`: the self-contained document given to the external reviewers.

**How it was made.** Ten iterations of a throwaway Vite + React prototype (branch `proto/st-45`, never merged) calling the real `arbitre serve` for agent requests and the pilot's tasks; everything else was sample data, marked "simulated".

**Requirements for the rebuild found on the way** (also in the frames' notes): every action shows pending / applied / error from the server; presence and critical-target prompts enforced by the server; the server flags two active requests on the same object; frictions stored in the arbitre store at capture; per-task status written by the implementing agent (`AGENTS.md`, #117); file edits carry a version check.

**Not decided here:** the order of the rebuild and the backend stories (orchestrator and chat, terminals, C-TDD progress reading, assigned PRs with decision-diff summary, Inbox, project as a server notion, global knowledge, sub-steps). They are placed in the plan next.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
