# Quentin's feedback on throwaway prototype v2 (2026-12-06)

Overall: "much better, much friendlier, much clearer". Direction kept.

Missing:
- **Terminals.** Open one or several terminals to run the gestures expected of me (by-hand gestures).
- **C-TDD progress per project.** C-TDD sends a specification and planning phase that produces a list of gestures and actions; a quick view per project of what is waiting, done, not done (stories, phases, plan tasks), so Quentin knows where things stand without asking "where are we" each time.
- **Global knowledge.** Access to knowledge that belongs to no specific project (cross-project conventions, personal know-how), reachable outside any project. Backend gap: ST-41 requires a project scope on every knowledge; a global scope is new (to place, ST-42 or its own story).
- **Themes (nice to have).** A theme picker. Quentin likes nerd-like themes: terminal / IDE colour schemes and monospace fonts (JetBrains Mono as an option).
- **Orchestrator session per project (missing).** Each project has one orchestrator session (drives the C-TDD cycle, launches the phase subagents, asks the arbitrations). It must be first-class: pinned on the project home with its state and a chat, the project's sessions shown as its children. "My agent" on Overview is the global one, above the project orchestrators.
- **Adjustable cycle per zone (missing, core of C-TDD).** Zones by criticality (`Full > Std > Gen`, `zones.toml`, CONTRIBUTING "Zones") decide which phases a task goes through: a CRUD does not run the whole cycle, only quick spec, plan, maybe devil's advocate, build, review. The interface must show the zone of each story and its phase profile (skipped phases shown as "not required in this zone"), let Quentin pick or change the zone when a task starts, and edit the phase profile of each zone in Settings.
