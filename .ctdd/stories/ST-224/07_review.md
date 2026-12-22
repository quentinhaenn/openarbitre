# ST-224 review

Two independent Opus reviews, by reading; neither ran a test.

**Round 1**, on `9e7fe384`: merge after fixes. Folded in: a record that does not decode no longer hides the others; `asked_by` follows the last wording; words of the interface.

**Round 2**, on `5cb5b137` (`main` merged in): **merge after fixes**. The conditions of the signature hold, except that a delivery could wait.

| Finding | Answer |
|---|---|
| A delivery waited for the lock that ending a work item holds while its containers stop | fixed: its own lock; S-16, seen failing before |
| The `unreadable` output is not signed | to sign; the row now says what it counts for and that nothing frees it |
| "Nothing waits for you" under a ready result, or before the results were read | fixed, `quiet` in `results.ts` |
| Closed records that no longer decode counted as open, for good | fixed: a closed one is skipped; S-17. An open one still holds one place of 20: accepted, no action frees it |
| The bell was measured by no check; two dead style rules | rules deleted, `render/bar.mjs` serves results; it then found an overlap at 1024 px, offline, fixed by a narrower project menu |
| A green tick on a result nobody checked | neutral badge and count |
| Places the server accepts and the interface drops (`#007`, `..`) | refused by the server |
| Nothing tells a session to use the actions | T-4, waits for the pilot |
| Documents out of step, glossary | corrected |

**Round 3**, the answers to round 2, `5cb5b137..0874759d`, same reviewer: **merge** once the pilot has signed the contract changes; no code change. The lock, the skipped closed records, the page and the bell hold. Its findings were wording: a signed condition had been reworded without a mark (restored; the precision is a separate sentence, to sign), and small gaps in the texts (filled).

Not done: the tasks of `state.json` carry no `started` nor `at`; they were not recorded at the time and are not made up here.

Left as they are: the token-proven path of a session is tested by its refusal only (S-15); no test runs two calls at once; `await` said again keeps `rev`, so a close may end a request reworded meanwhile (as specified).

## 2026-12-22, evening: the pilot's decisions

- Signed: `unreadable` in the answer of `agents.result.list`.
- The card "Ready for you" sits below the list "Waiting for you" (RG-224-9). `captures/needs-*` still show it above; not taken again.
- Not accepted: writes of `agents.result.await` and `.deliver` by sessions Anvil did not start, and the `AGENTS.md` line. Then, on `08_identity_proposal.md`: both actions refuse every caller that is neither the pilot nor a proven session (RG-224-3). Enrolment is ST-241.

**Round 4** (Opus, by reading, `532001ee..c76ee3c1`: the card below the list, contract, proposal): **go**. Five claims of the proposal checked against the code; its corrections are at the top of that document. One finding left for the interface stream: the bell leads to the top of Needs you, so with a long list the pilot does not see the card.

**Round 5** (Opus, by reading, `c76ee3c1..5988be39`: the refusal of unproven writes): **go after fixes**, no way around it found. Fixed: `local` still an author in a fixture and in tests, and four sentences too absolute. These fixes were not reviewed again.
