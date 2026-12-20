# ST-213 — Architecture (phase 3, short)

Reads [`ST-205/03_archi.md`](../ST-205/03_archi.md) sections 5 (the port), 9 (shared files) and 11 (risks); nothing there changes.

- **One seam.** `LawPort` (`lawPort.ts`, ST-205) has a fixture implementation. This story adds the engine one, `lawEnginePort.ts`: `check` through `read` (GET, text in the query, availability through `useStore().can`), `save` through `store.runInWindow` with the `why` string `Open the Touch ID window to save this law`. `lawSource.tsx` picks the engine port when the action is in the catalogue and the fixture only on `fx`; the screen never knows.
- **Adapters are pure.** `toFacts` (v1 and v2), `checkAnswer`, `saveAnswer` take a literal JSON document and return the model's types; tests run on golden samples captured from S-A5's own tests. The component calls nothing else.
- **Outcome adapter (LW-95).** One function maps the wrapper's result to `{sent: false} | {refusal} | {unknown} | {answer}`. Before ST-214 it maps `null` to `unknown`; after, it reads the three outcomes. The reducer is unchanged (it never retries, ST-205 LW-35).
- **Input builders** are cases in `inputs.cases.ts`; `ui-inputs.json` is regenerated (`UPDATE_UI_INPUTS=1`) and checked by the Rust test `ui_inputs_tests.rs` (run, not edited).
- **Files (all `Gen`)**: `lawEnginePort.ts`, `lawFacts.ts` and its test, `lawChecks.test.ts` (samples), `lawSource.tsx` (port choice, worktree source), `inputs.cases.ts`, `ui-inputs.json`, `guards.test.ts` (the importer guard keeps `lawEnginePort.ts` exempt). Not touched: `store.tsx`, `presence.ts`, `Panel.tsx`'s `Bar`, `api.ts`, any `.rs`.
- **Risks.** A wire contract that differs (range end, `resolves.ids`, the copy, `copy_busy` fields, where `law_save_unbound` sits): isolated in the adapters, first step of T-1 and T-5 is the diff (stop 3). A pilot write: nothing retried, unknown outcome is not a failure, the border review reads the contract.
- **PRs.** PR 1 `story/st-213-wire-check` (check and status v2), PR 2 `story/st-213-wire-save` (save, demonstration, close-out). Merge commit, never squash; `main` merged first; `anvil diff summarize` before push.
