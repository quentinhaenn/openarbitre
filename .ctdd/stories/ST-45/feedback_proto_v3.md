# Quentin's feedback on throwaway prototype v3 (2026-12-06)

Overall: "really good, starting to become usable". Direction kept.

Design choices, all accepted:
- Orchestrators outside the session limit; a merged PR closes a story even if its state file lags (and the orchestrator must close phases in the state file at merge, so it does not lag); the terminal belongs to its request; the project home leads with the orchestrator chat; a story is 8 small squares, only the current story is detailed.
- Zones: Gen keeps a one-line story (it is the task's title); devil's advocate three-way; zone proposal is a guess confirmed by Start; changing a zone never undoes work; the badge is the edit button.

New:
- Clicking a story opens a screen of its planned implementation tasks: Quentin follows progress there, and the agent knows where it stands (same source of truth).
- Knowledge linked to a task or request opens in a hover/popover, not the full page, with a button to go to it and navigate the context if needed.
- Quick back navigation is missing (landed in Knowledge with no easy way back to the previous page): browser back must work (history entries per screen and drawer) plus a visible back affordance.
