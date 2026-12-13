# ST-195 — Review

Read of `9393ab4b..4c6c097f` (fresh coder; `git diff --name-only` lists inbox.ts, Inbox.tsx, state.json: no test file).

- AC-1: `handOffered` is `new`, or `story` with no `ref`. Wrong case tried: dropping `!f.ref` fails the hand-off test.
- AC-2: To refine rows get the same `hand` (HandBox, `agents.story.draft`, `handWhy`); the menu item shows when `hand && handOffered(f)`.
- AC-3: To triage unchanged; Backlog/dropped and Done rows get no `hand`.
- Known gap (Out of scope): no link between a note and the session it was handed to, so a note can be handed twice; a `ref` hides the action.

Checks: `npm test` 528 pass, `npm run build` ok.
