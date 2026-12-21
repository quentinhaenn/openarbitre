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

# Abandon gesture (PR for `agents.chantier.abandon`, C.5 follow-up)

Verified in the code before writing the confirmation: abandon runs `pilot_apply(Abandon)` then one release pass (`agents_end.rs` `end_run`, `pass`). The copy kind calls `git worktree remove` without force (a copy with changes is refused) and then `git branch -d` on the local branch (`crates/sources/src/git.rs`); `copy_verdict` keeps an unmerged copy (`NotProven`). Sessions: the private directory of a stopped session is removed. Compose: `docker compose down`, never volumes or images. No push, no forge write: the remote branch and the pull request are untouched.

Independent reviewer (one pass): the warning text was inexact in three places, all fixed: "private files" of stopped sessions (not "records"); the local branch is deleted with the copy only if fully merged; what is kept opens an end question that can later release a clean copy not proven merged; compose goes down even if a session still uses it. The `null` result wording said "window closed" although a busy guard also returns null: now "closed or another action is running". Risk noted and handled: the row can leave the list once ended, so the result line is also sent to the status line (`setSay`).

Wrong case tried: dropping `!s.end` from `canAbandon` failed `abandon is offered only on an open work item...`. Checks: `npm test` 795, `tsc`, vite build; the `ui_inputs_conform_to_the_catalogue` Rust test (feature `test-actions`) passes with the new case; no Rust change. Captures: `captures/abandon-confirm-*` and `abandon-result-*` (fixture: nothing is sent).
