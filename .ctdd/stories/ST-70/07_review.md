# Review: ST-70

## PR 2, interface (T-5, T-6)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-70/pr2`. Both returned instructions only; their axes and formats were applied by hand. PR 1 (server, T-1 to T-4) is not written yet and gets its own section.

### Verdict: APPROVED, with the gaps below named

### Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST70-4.1 labels (eight words) | covered | `SHOWN` in `model.ts`; frame 03a words, "Finished" replaces the server's "Stopped" in the panel |
| RG-ST70-4.1 five filters, order, counts | covered | row 13: `All 5, Waiting for you 3, Working 1, Silent 1, Idle or finished 0` |
| RG-ST70-4.1 fallback from `state` | covered | row 14 and the six-state table; `shown` wins over `state` |
| RG-ST70-4.1 unknown word reads `unknown`, in Idle or finished | covered | tests "shown wins over state" and "Idle or finished holds" |
| AC-4.3 old server | covered by tests, not by eye | against today's server, Waiting-for-answer and Silent tabs read 0 until PR 1 |
| "No sign of activity for N min" | covered | floored minutes; absent without `silent_secs` or when not silent |
| A-5 orchestrator line keeps server words | held | `STATE` and `orchestrator.ts` untouched; `Project.tsx` untouched (shared `SessionRow`) |

### Gaps (not hidden)
- No visual check against a scratch store: the UI is verified by pure-function tests and a clean build only. A server returning `shown` does not exist yet.
- The row badge stays the neutral `Badge` (as before); the frame colours it by state. Dot colour carries the state beside the word.
- `silent_secs` is trusted as sent; a negative value would print a negative minute count (the server floors from a non-negative age).

### Findings applied
- Ponytail: `silentLine(s)` was called twice in the row; computed once.
- Ponytail: the filter list reuses `Object.keys(SHOWN)` for All and one `inFilter` helper for rows and counts; no new module, no dependency. net: 0 lines worth cutting beyond the above.
- Reviewer: the `model.ts` comment on server states now says the orchestrator line keeps them (A-5).

### Wrong cases tried
Each broken once in `model.ts`, the named test fails:
1. `waiting_answer` left out of Waiting for you: "frame 03a" fails.
2. Silent filter also holds `working`: "frame 03a" fails.
3. Idle or finished loses `unknown`: "Idle or finished holds" fails.
4. Fallback `inactive` to `working`: "without shown takes the word of its state" fails.
5. Fallback `stopped` to `idle`: same test fails.
6. `state` read before `shown`: "frame 03a", "shown wins over state" and the silent line test fail.
7. Word outside the list kept as is: "shown wins over state" fails.
8. Silent minutes rounded instead of floored: silent line test fails.
9. Silent line shown for a non-silent row: silent line test fails.
10. `silent_secs` not read by `toSession`: silent line test fails.
Survivors: none.

### Mutation catch-up (suspended this sprint)
`crates/web/ui` is TypeScript; no mutation tool applies.
