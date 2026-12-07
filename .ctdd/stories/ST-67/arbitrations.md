# ST-67 arbitrations

Each item has a reversible default, taken unless Quentin says otherwise.

## A-1: which repository does the agent work in?
- Options: (a) **the page offers the repositories of the friction's project (`arbitre.memory.project.list`), the first preselected; no project: the pilot types the path**; (b) one setting.
- Default: (a). Nothing is guessed on the server.

## A-2: closing marker in the text
- Options: (a) **refuse the text (`friction_invalid`)**; (b) strip the marker.
- Default: (a): the pilot sees why and rewords; nothing is altered silently.

## A-3: does `story.rs` stay Std?
- The prompt frame is a prompt-injection guard. Default: Std, with literal-prompt tests. If it should be Full, ST-67 runs the full cycle.

## A-4: triage order
- Default: launch first, then `inbox.triage story`; if the triage fails after a launch, the session runs and the item stays `new` (the page says so).
