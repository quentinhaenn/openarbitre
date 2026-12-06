ST-46 PR 2 of 3, on top of `st-46/story`. Draft.

## What

Today (`plan.list`, move, done, add), Sessions (`agents.session.list/stop/launch`), Knowledge (declare a project, search, read: `arbitre.memory.*`), Overview with the numbers the API states, and the greyed screens (Pull requests ST-53, Progress ST-52, Inbox ST-54, project home ST-49/ST-50). Plus: one pilot action at a time in the store, and a plain message when the service is down.

## Real vs greyed

Greyed with story: capacity and push overflow, slipped from yesterday (no story yet), calendar (after the V1), message box and terminal (ST-50, ST-51), global notes and notes linked to a request (ST-55). Not guessed: sessions show the server's own states (working, waiting for your permission, idle, stopped, not found, unknown); "waiting for your answer" and "silent" are not server states yet, so they are absent. Needs you and Sessions are not grouped by project (ST-49) and say so.

## Trade-offs

- Reordering is up/down buttons (`plan.move`), keyboard native, instead of dnd-kit (a dependency dropped).
- "Declare a project" is a small form in Knowledge: `arbitre.memory.project.set` is pilot-only and has no CLI, so without it no knowledge can be seen. ST-49 will own projects.
- Pure mappers live in `model.ts` and are tested (`model.test.ts`); wrong case tried: unknown session state falling back to `active` fails the test.

## Checked

Today, Knowledge (declared a project through the page with Touch ID, asserted notes from the CLI, searched and read them), Overview, greyed screens, service down, in headless Chrome against a temporary store. Session stop/start were not run against a live agent.
