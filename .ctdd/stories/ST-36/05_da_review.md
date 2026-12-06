# Devil's Advocate review: ST-36 (iteration 2, plan v2 and specs v2)

Iteration 1 (`history/05_da_review_v1.md`): BLOQUÉ, F-1 blocking, F-2 to F-5 major, F-6 and F-7 minor. Re-read: `02_specs.md` v2, `04_plan.md` v2, the diffs against v1.

## Verdict
**PASSE AVEC RÉSERVES.** F-1 to F-7 are folded; no blocking finding remains. The reservations are two contracts held by other lanes, none touching the core of this story.

## Resolution check

| # | Status | Where |
|---|---|---|
| F-1 | closed | RG-ST36-4.5 (purpose `open` needs no window; `enrol` only when one is enrolled; `go` needs one); matrix rows 28, 29 |
| F-2 | closed | T-4, T-5: in-crate tests with injected clock, lock and forge; spawned smoke tests only for what needs no injection |
| F-3 | closed | step 6b of RG-ST36-4.1; matrix row 27; T-5 |
| F-4 | closed | RG-ST36-1.2 (deadline honoured by `refresh`, never detached, stuck run logged); T-6; RISK-2 |
| F-5 | closed on this side | D-9 defines `modified_at`; the field itself is lane A's (R-9, Q1) |
| F-6 | closed | RISK-1 |
| F-7 | closed | RG-ST36-4.3 last bullet |

## New findings

### [MINEUR] F-8 : Two contracts of other lanes are only simulated
- **Axe** : Cohérence
- **Source** : D-9 (`agents.gesture.show`, `modified_at`), RISK-2 (`refresh` deadline); R-1, R-9.
- **Description** : the gate and the loop are tested against simulators of contracts that lanes A and U have not written. A mismatch shows only at merge. Mitigation exists (fake module with the exact fields, contract tests listed in the architecture); not touching the core.

### [MINEUR] F-9 : Total effort
- **Axe** : Over/Under-engineering
- **Source** : plan § Pull requests: 120 + 140 + 86 = 346 min equals plan v4.1; T-4 and T-5 are L tasks with a security surface.
- **Description** : no slack; the real Touch ID run (Quentin) may send work back to PR 3. Not blocking; recalibrate per the early-recalibration rule if PR 2 overruns.

## Axes sans faille détectée
- Complétude, Edge cases, Cas d'erreur : RAS beyond F-8.
- Sécurité : RAS; the order of the gate, the re-read of the window, the one-time challenge bound to `(g, fingerprint)`, strict origin and the accepted local-process risk are all stated.
- Régressions : RAS; the frozen contract is untouched (one new core file and a `mod` line), the generic seam keeps its error id.

## Recommandation
Go to the skeleton (phase 6) after Quentin's answers to Q1 to Q3 of the story and once ST-44 and ST-34 are merged or their contracts confirmed. No third iteration needed.
