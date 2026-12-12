# ST-169: plan

Red tests: `crates/web/ui/src/inbox.test.ts` (end of file).

## T-1 pure logic (`inbox.ts`)
Rules AC-1..5. Add `inboxStep`, `acceptAllInput`, `inScopeRows`, `captureDefault`, `backgroundTasks`; reuse `triageKey`, `moveCur`, `targetsOf`, `acceptInput`, `inScope` (`scope.ts`), `shownOf`/`STATE` (`model.ts`).

## T-2 screen
`screens/Inbox.tsx`: scope filter, key handler on `inboxStep`, Accept per row and Accept all, background tasks card from `agents.session.list`, capture defaults.

## T-3 cleanup
Delete `Needs.tsx` and `Questions.tsx` when `Project.tsx` and `Knowledge.tsx` no longer need them.
