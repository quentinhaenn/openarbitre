# ST-169: Inbox

Chantier 6, track U (UI only). Light cycle (size S, zone Gen, nothing of authorization). Spec: `.ctdd/cadre/refonte-6-epics.md`.

## Need
The inbox ignores the global scope, its keys miss accept, Accept all is a two-step tick, and a running triage agent is invisible.

## Acceptance criteria
- AC-1 Rows follow the global scope through the environment of their project (`inScopeRows`).
- AC-2 `j/k` move, `a` accepts the proposals of the selection or current row, `d` dismisses a proposal or drops a bare row (`inboxStep`).
- AC-3 One Accept per proposal, and Accept all sends one id and stamp per proposal, never a `story` one (`acceptAllInput`).
- AC-4 `F` capture defaults to the scope's environment and project, else the open page's (`captureDefault`).
- AC-5 Live `inbox-triager` sessions are shown as background tasks (`backgroundTasks`).

## Tasks
T-1 `inbox.ts` pure logic. T-2 `screens/Inbox.tsx` wiring. T-3 delete `Needs.tsx`/`Questions.tsx` if their importers allow.

## Out of scope
Engine changes: `inbox.add` has no environment input, the capture carries the project only.
