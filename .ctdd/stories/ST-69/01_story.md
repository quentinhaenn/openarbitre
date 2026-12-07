# ST-69: Answer memory questions in the interface

See `.ctdd/stories/ST-60/01_story.md` (one light-cycle sheet for ST-60, ST-56, ST-67, ST-69), section ST-69.

## T-4 resumed 2026-12-07

- A-1 settled with option (b), no server change: the memory rule is that `question.show` takes an explicit `environment` and never mixes them. The page asks the pilot (buttons `employer` / `personal`) and passes the choice as typed; nothing is defaulted.
- Server side, the side of each statement is not exposed: a pair is unordered (`a <= b`, ids), `examples` returns a union by project. Telling them apart needs a change in `crates/memory` / `arbitre_memory_vocab.rs` (Full zone): left out.
- UI rule (`sidesOf`): Keep first / Keep second are offered only for an explicit pair whose two statements show in one project (listed first id first); otherwise only Both (non destructive) is offered, with the reason shown.
- The CLI is not a fallback: `memory.answer` is pilot-only (interface). The greyed text was wrong; the `contradiction` entry is removed from `greyed.ts`.
- Launch message: `MEMORY_LINE` (`crates/agents/src/session.rs`) names the tools but does not tell a session to write findings to memory. Not changed here (Full zone launcher); noted in the PR.
