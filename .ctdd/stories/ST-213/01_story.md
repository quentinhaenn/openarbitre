# ST-213 — MVP C.4 wiring: `law.check`, `law.save` and the S1 demonstration (full cycle)

Phase 1 (story). Split out of [ST-205](../ST-205/01_story.md) on the pilot's decision of 2026-12-21: ST-205 keeps PR F and PR 1 to PR 4 (wave 2, fixtures); the wave 3 wiring (its former PR 5, PR 6 and T-23..T-25) is this story. Unit C.4b of stream C. Size L (honest estimate in `04_plan.md`: about 15 agent-sessions, up to 18, against the 3 the first plan gave). Zone `Gen` (UI only). **Full cycle**, wave 3. Branches: `story/st-213-wire-check`, `story/st-213-wire-save`. Specs, archi and the fixtures of ST-205 are the source: this story does not copy them.

## Need

ST-205 proves the whole law reader, editor and draft lifecycle on a **port** with a fixture implementation. Nothing reaches the engine yet. This story writes the engine implementation of that port, one verb at a time, and proves S1 with the pilot on real engines:

- `law.status` v2 facts and `law.check` (S-A5 PR 1): the pilot's draft is checked by the real compiler, the diagnostic lands on its exact range.
- `law.save` (S-A5 PR 2): a **pilot write with presence**: one commit in a named copy, never `main`, a three-way view on conflict, no replay.
- The S1 demonstration (steps 3 and 7, V2, V3, V13, V14) with the pilot on a scratch repository.

## Cycle decision: full

A pilot write (`law.save`, Touch ID window at the button) is a full cycle by the pilot's rule and fails the light cycle (`docs/decisions/light-cycle.md`: presence). Size L. Everything C owns here is `Gen`; the engine side is Full and A's.

## Mandatory stops

1. **Pilot write:** `law.save` is a pilot-write surface. Merging PR 2 needs the pilot's go after the independent border review; the first real save is made by the pilot (T-8), not by an agent.
2. **Contract difference (stop 3):** at the first step of T-1 and T-5, any difference between a merged engine's golden sample and `08-contracts.md`, `cycle/03-requirements.md` RA-G7, RA-G10..RA-G13 or the scenario S1 is reported, never fixed.
3. **Independent border review** of both PRs: a fresh reviewer who reads the contract rows and S1 (steps 3, 7; V2, V3, V13, V14), not the implementer's summary; `law.save` is on the border list of `execution.md`.
4. **The pilot demonstration (T-8).**
5. **Late dependency:** if S-A5 PR 1 or PR 2 is late, ST-205 closes without this story; Check reads `unavailable`, Save reads "saving arrives with A's S-A5 PR 2" (RC-L12, the breakdown's cut line).
6. Push refused, or checks red after two rounds: as written. No `store.tsx`, `presence.ts`, `serve/*`, `.rs`, `docs/contract/`, `scripts/` or `.github/` change; a task that needs one stops.

## Scope in

1. `law.status` v2 facts (`toFacts`, v1 rows still read as point diagnostics), `law.check`, `law.save` through `lawEnginePort.ts`; the engine port chosen when the action is in the catalogue, the fixture only on `fx`.
2. Input builders `checkInput` and `saveInput` as cases of `inputs.cases.ts`, `ui-inputs.json` regenerated, validated by the existing `ui_inputs_tests.rs`.
3. The measured `CHECK_URL_MAX` (replacing ST-205's provisional value) or A's POST (Q-9).
4. The unknown-outcome path of `law.save`, as the **consumer of ST-214** (presence fix: the `store.runInWindow` outcome of a lost response: cancelled before send, explicit refusal, unknown after a lost response; no automatic replay). Until ST-214 lands, every `null` reads `Not confirmed` (ST-205 LW-34, LW-35, LW-80, unchanged).
5. The golden samples captured from S-A5's own tests, as literals in `lawFacts.test.ts` and `lawChecks.test.ts`.
6. The S1 demonstration and the close-out of ST-205's phases 6 to 8 evidence that depends on the engines (the C part of the integrated rehearsal).

## Not in scope

Any engine change, any Rust, `store.tsx` (ST-214), the work-item frame and the refusal of a stale validation (C.5), documents (C.6), a new UI screen (ST-205), a retry of any kind.

## Dependencies

- **Start after:** ST-205 PR 4 merged (the draft lifecycle, the port and the fixture port, `lawEnginePort.ts` seam); **S-A5 PR 1** merged for PR 1 (T-1..T-4); **S-A5 PR 2** merged for PR 2 (T-5..T-7); both for T-8.
- **Consumes:** ST-214 (see scope 4) once it lands; not a blocker for either PR.
- **Answers needed:** Q-7, Q-8, Q-9 and L-7 (asked of A by ST-205, now owned here, see `02_specs.md`); L-19 is superseded by ST-214.
- **Hand-offs:** `lastSaved` for ST-211 (C.5) and the rule link target for ST-204 (C.6) are ST-205's; this story verifies them against the real engine.

## Acceptance

AC-11 of ST-205 (wiring), moved here: the screens of ST-205 show the engine's own answers on S1 (exact range on `link.grace_ends`, a `moved` save with its commit, a `conflict` read as a three-way view, `copy_busy` with the session named, `save_to_main` in words); no source holds a retry; the independent border review and the pilot demonstration are recorded.
