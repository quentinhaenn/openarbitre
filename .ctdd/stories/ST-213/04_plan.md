# Implementation plan — ST-213: `law.check`, `law.save` wiring and the S1 demonstration

Inputs: `01_story.md`, `02_specs.md` (moved LW-90..LW-94, new LW-95..LW-97), `03_archi.md`, `zones.toml` (all `Gen`), and ST-205's specs, archi, fixtures and `05_da_review.md` (I-3, I-4, I-13, I-22, L-7, L-19, Q-7..Q-9). Language: English. No Rust, no `docs/contract/`, no `scripts/` or `.github/` (no `ci-change` label). No new dependency. **An independent devil's-advocate pass follows this plan** (a fresh agent; none is written here).

## Honest estimate (the pilot's check of "about 3 sessions")

ST-205's first plan gave PR 5 about 1 and PR 6 about 2 sessions. That counted only the green coding step. Read against T-23..T-25 and the DA's I-3, I-4, I-13, I-22, it leaves out: the contract diff and the real-server measurements, the red tests and golden samples (the test-first split applies here too), the two independent border reviews, the unknown-outcome consumer, the S1 demonstration on a scratch repository with real engines and the pilot, and the rework the answers to Q-7, Q-8, Q-9 can force. **Honest: about 15 agent-sessions (S 1, M 2), up to 16 with the 1 reserve session left; plus about half a pilot day (T-8 and the go on the pilot write).** Sessions are partly sequential (PR 2 waits S-A5 PR 2); calendar time is dominated by S-A5 landing and by the pilot's availability, not by code volume.

## Decisions of the pilot, 2026-12-21 (not to be reopened)

- **Full scope validated:** this story is 15 sessions plus 1 reserve session (the 3 initial reserve sessions minus the 2 taken by ST-205's T-14b); with ST-205's 46 the two stories are **61 sessions, envelope 62 with 1 reserve**. None of the reductions of `../ST-205/session_breakdown.md` (R2, R13, R15 here) is taken.
- **Phase 8 review is mandatory** on both PRs (`AGENTS.md` prevails over the 2026-12-08 memory note), on top of the independent border reviews: nothing here drops it.
- **Draft owner above the route switch** (ST-205 T-14b, `LawStoreProvider` in `App.tsx`). Consequence for this story: the engine port (`lawEnginePort.ts`) writes the save outcome into that store, never into Laws component state, so a place change during `saving` loses no result and the draft stays `outcome-unknown` until re-read (LW-35, ST-214). T-8's demonstration includes one Laws to Knowledge round trip with an unsaved draft on the real engines (text and undo history kept; a reload loses selection, scroll and undo history, ST-205 LW-99). No size changes.

## Two PRs

| PR | Branch | Starts after | Waits for (engine unit) | Sessions |
|---|---|---|---|---|
| 1 | `story/st-213-wire-check` | ST-205 PR 4 merged | **S-A5 PR 1** | about 7 |
| 2 | `story/st-213-wire-save` | PR 1 merged; ST-205 PR 4 merged | **S-A5 PR 2** (and ST-214 for the full LW-95, not blocking) | about 8 (T-5..T-7 6, T-8 2) |

Total about 15, reserve 1 (full scope validated 2026-12-21; both stories together 61, envelope 62 with 1 reserve). If S-A5 is late: stop 5 of `01_story.md`.

## Test-first split

As in ST-205 (`docs/decisions/tests-first-coder.md`): the story session writes red tests, samples and input cases; a fresh Sonnet coder (judgment: protocol, presence) makes them green **without touching a test file or `inputs.cases.ts`**; the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any test or out-of-list file. Wrong case tried per task: LW-91 send `worktree: null` instead of omitting it; LW-92 send `base` from the draft's text hash; LW-95 map a lost response to "Nothing was sent"; LW-96 send a text one byte over the measured bound.

## Tasks

State mirrors in `state.json`. Moved tasks keep ST-205's id in the note (T-1 was part of T-23, T-5..T-6 was T-24, T-8 was T-25).

### PR 1: check and status v2 (about 7 sessions)

**T-1 Contract diff and measurements** — size S, lead. **Waits: S-A5 PR 1.** Start after: ST-205 PR 4 merged; S-A5 PR 1 merged and its golden sample captured from its own tests.
- Diff the sample against `cycle/03-requirements.md` RA-G7, RA-G10, RA-G11 and `08-contracts.md`; any difference is stop 3. Record: is `end` present and inclusive on `unresolved link.grace_ends` (line 12, columns 55 to 69); what a `resolves[].ids` item is; does a row carry the worktree; Q-7 (does a status or read take the copy), Q-8 (source of the proposed text), Q-4 (`explored` and the draft's facts in a `law.check` answer). **Measure** the largest `law.check` URL the real server and Chrome accept (LW-96; Q-9). Output: a short note in `.ctdd/stories/ST-213/` and, if an ST-205 model module must change, a report to the pilot.

**T-2 Red tests, samples, input case (check)** — size M, story session. Start after: T-1.
- Rules: LW-90, LW-91, LW-93 (check), LW-96, LW-10 and LW-12 re-run on the S1 sample.
- Files: `lawFacts.test.ts`, `lawChecks.test.ts` (samples as literals), `inputs.cases.ts` (`checkInput`), `ui-inputs.json` (regenerated), skeleton `lawEnginePort.ts`.

**T-3 Green: status v2, check, port choice** — size M, fresh coder (Sonnet). Start after: T-2.
- Files: `lawFacts.ts`, `lawEnginePort.ts` (`check` through `read`, availability through `useStore().can`), `lawChecks.ts` (`CHECK_URL_MAX`), `lawSource.tsx` (engine port when the action is in the catalogue, fixture on `fx`).
- Reuse: `useRead`, `list`, `str`, `num`, `can`. Brief: no `post`, `pilot` import outside `lawEnginePort.ts`.

**T-4 PR 1 checks and independent border review** — size M, lead plus a fresh reviewer. Start after: T-3.
- `npm test`, `npm run budget`, `npx tsc --noEmit`, `npm run build`, `npm run render` (the fixture rules stay green), `cargo nextest run -p anvil --all-features ui_inputs`, `git diff --name-only origin/main..HEAD` against `zones.toml`. The reviewer reads the contract row and S1 step 3, not the summary; report in `07_review.md` "PR 1".

### PR 2: save, demonstration, close-out (about 8 sessions)

**T-5 Red tests, samples, input case (save)** — size M, story session. **Waits: S-A5 PR 2.** Start after: PR 1 merged; S-A5 PR 2 merged with its golden samples (`moved`, `unchanged`, `conflict`, `copy_busy` per state, `save_to_main`, `path_invalid`, `law_save_unbound`).
- **First step:** diff the samples against `08-contracts.md` A-C5b and RA-G12, RA-G13 (field names, the `conflict` and `copy_busy` shapes, `next_base`, where `law_save_unbound` sits, whether `hash` is the saved file's, which file `base` is compared with); a difference is stop 3.
- Rules: LW-92, LW-93 (save), LW-95 (one case per ST-214 outcome on a literal wrapper answer), LW-34 and LW-36 re-run on the samples.
- Files: `lawChecks.test.ts`, `inputs.cases.ts` (`saveInput`), `ui-inputs.json`, skeleton of `save` in `lawEnginePort.ts`.

**T-6 Green: `law.save` through the window, unknown-outcome adapter** — size M, fresh coder (Sonnet). Start after: T-5.
- Files: `lawEnginePort.ts` (the outcome goes to ST-205's `lawStore` through `useLawStore()`, above the route switch; `save` through `store.runInWindow`, `why` = `Open the Touch ID window to save this law`; the outcome adapter of LW-95, `null` is unknown until ST-214 lands, then its three outcomes), `lawSource.tsx` (the worktree source from the work items, Q-1).
- Reuse: `isPresenceLost`, `lawChecks.saveOutcome`. Not touched: `store.tsx`, `Panel.tsx`'s `Bar`, `api.ts`, `presence.ts`.

**T-7 PR 2 checks and independent border review of `law.save`** — size M, lead plus a fresh reviewer. Start after: T-6.
- Same local checks as T-4. The reviewer reads RA-G12, RA-G13 and S1-V2, V3, V13, V14, and hunts a second send, a lost response shown as a failure, a path to `main`. **Mandatory stop:** `law.save` is a pilot write; the pilot's go before merge.

**T-8 S1 demonstration with the pilot and close-out** — size M, lead with the pilot. **Waits: S-A5 PR 1 and PR 2 merged, PR 1 merged.** Start after: T-6.
- LW-94: the pilot runs S1 steps 3 and 7 and V2, V3, V13, V14 on a scratch repository (F-ATLAS or a copy) with the real engines (the C part of the integrated rehearsal): what they understood and what they had to reopen is recorded, not scored; one Laws to Knowledge and back round trip with an unsaved draft is part of it (text, selection and undo history kept). Close ST-205's phases 6 to 8 evidence that needs the engines; hand-off notes (`lastSaved` for C.5, the rule link target for C.6). The known-limits section of ST-205's `01_story.md` stays for #506.

## Order

```
PR 1: [ST-205 PR 4] + [S-A5 PR 1] T-1 -> T-2 -> T-3 -> T-4 -> merge
PR 2: [PR 1] + [S-A5 PR 2] T-5 -> T-6 -> T-7 -> (pilot go) -> merge ; T-8 after T-6, with the pilot
ST-214: consumed when on main (LW-95); not a blocker
```

## Local checks (each PR, on `crates/web/ui`)

`npm test`, `npm run budget`, `npx tsc --noEmit`, `npm run build`, `npm run render`, `make ui`, `make ui-render`, plus `cargo nextest run -p anvil --all-features ui_inputs`. No other crate is touched. `anvil diff summarize` before every push.

## Pilot stops

Stop 1: `law.save` pilot write, border review then the pilot's go (T-7). Stop 3: any contract difference at T-1 or T-5, or an answer to Q-7, Q-8, Q-9 that changes an ST-205 model module. The demonstration (T-8) is a stop by nature. If ST-214 changes the wrapper's outcomes after T-6, LW-95's adapter is the only place that moves.

## Open items (owned here, moved from ST-205)

Q-7, Q-8, Q-9, L-7 (A, asked by ST-205's lead now); L-19 is superseded by ST-214 (the pilot decided: separate story, no automatic replay). Hand-off from ST-205: the engine port seam in `lawSource.tsx` and `lawPort.ts`.
