# ST-211 / ST-210 — phase 8 review (PR #561, first increment)

Reviewer: one independent Sonnet pass over the diff against the pilot's note (honesty rules, normal wait vs urgency, no model call, inert fixtures). Plus one ponytail-review.

## Independent reviewer: 8 findings, all fixed except as noted

1. "New since your visit" wrong on first load (visit 0) and overwritten by Cockpit. Fixed: only Work writes the visit; a first visit marks nothing new. Tests: `on a first visit nothing is new`.
2. A finished session read as an urgency (stopped on purpose, helper beside a working agent, no work item). Fixed: it is an intervention only when its story exists, is not closed and no sibling works; rows with no story and only finished sessions are dropped. Test: `a finished helper beside a working agent...`.
3. `observedAt` may be older than shown (cached read). Not fixed: the store exposes no read timestamp; noted as a gap in the PR body.
4. Project filter ignored by rows. Fixed: `useWorkRows(save, proj)` filters sessions and stories.
5. "Waiting for pull request to be merged" claimed an unobserved fact. Fixed: "Declared complete with pull request #n; its merge is not observed."
6. `live` counted `you`/`trouble` as live. Fixed: `working` only.
7. Unobservable sessions in Needs you with the error colour: intended (not a normal wait).
8. Stray class on `<details>`. Fixed.

Wrong case tried: `every` to `some` on the merge-wait rule, caught by `a story with a task still open is not waiting for a merge`.

## ponytail-review

`SESSION_FILTERS` and `inFilter` unused after the Work rewrite: deleted with their two tests (boy-scout). Nothing else to cut (about 15 lines).

## Checks

`npm test`, `npx tsc --noEmit`, `vite build`. `npm run render` not run.
