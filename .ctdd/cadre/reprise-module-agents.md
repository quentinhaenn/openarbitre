# Resume: "agents" module (scoping of 2026-12-05)

Prompt to give as-is to the working session on this repository.

---

We resume the scoping of OpenArbitre's "agents" module. The source is
`.ctdd/cadre/bande-agents-2026-12-05.md`; read it in full before anything
else, then `CADRAGE.md`, `.ctdd/cadre/04_plan.md` (v3) and
`.ctdd/cadre/backlog.md`.

**Settled (do not reopen):**
- OpenArbitre is the agentic management app; the harness's strip ("bande")
  is its first draft.
- The "no new module before 10 interviews" guard is withdrawn.
- A separate "agents" module. The foundation carries the generic item
  (action, decision, commitment), the "blocks" relation and the source
  adapters; the agents module carries execution (work items and their C-TDD
  cycle, session state, model per role, resources, LLM consumption); the
  planning module sorts and asks the questions.
- Order within the agents module: first the adapter that feeds the agents'
  tasks into the planning stack (the strip, rebuilt), then resources,
  consumption, enforced C-TDD cycle.
- Needs B1 to B11 and the 20 pain points of the sheet are requirements, not
  suggestions. B11 (context isolation) is V2.

**To do, in this order, each step validated before the next:**
1. Carry the decisions into the repository: `CADRAGE.md` (guard withdrawn,
   agents module in the architecture table and the development order),
   `backlog.md` (a BL-2 "agents module" entry in BL-1's format, raw needs
   only). One PR, nothing else in it.
2. Place the agents module in `04_plan.md` at the next recalibration: lane,
   dependencies on the foundation (generic item and "blocks" relation shared
   with BL-1), first story.
3. Run the full C-TDD cycle of the first story in `.ctdd/stories/ST-xx/`:
   story → specs → architecture → plan → devil's advocate → skeleton →
   implementation → review. Measurements in `state.json` like the other
   stories.

**How to work with me:**
- Needs first, then options, then devil's advocate, then decision. No
  pre-chosen solution inside a question.
- One question per message, in plain words, no codes (no "B4" or "L1-L5" in
  messages, only in files).
- Nothing coded before I approve the story's plan.
- What is done is not shown to me along the way; only what remains and what
  is waiting on me.
- A good-enough PR ships as-is; the rest goes into a follow-up PR opened
  right away.
