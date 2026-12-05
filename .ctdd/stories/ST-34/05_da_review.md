# Devil's Advocate review — ST-34 (plan v1, then v2)

## Iteration 1 on plan v1

### Verdict: BLOCKED
One blocking flaw (authority of a closure attributed to the pilot), four major ones, three minor. The core design (pure reconciliation, bounded reads, no resident loop) holds.

### [BLOCKING] F-1: the answer to the grouped question is applied by a System run, so a pilot decision is forged
- **Axis**: Security and integrity.
- **Source**: `02_specs.md` RG-ST34-3.2 (answer is `pilot_only`, author `UiUser`), RG-20.7 (done only by a pilot action, an executor success or a third-party source reading the main object), `03_archi.md` D-6; `item.rs` `may_set_status`.
- **Tasks**: T-2, T-5.
- **Description**: D-6 has the pilot call the generic `Choose` op and a later reconciliation run close the listed gestures. That run is `Author::System`. To close a pilot-addressed gesture without a source reading, it needs `Actor::Pilot` or `Actor::Module("agents")`; either way a closure the pilot chose is written by the machine, in a separate transaction, at a time the pilot did not act.
- **Proof**: INV-ST34-1 and INV-156 say the only non-source closers are pilot actions; the trace (author of each action) is the project's stated safety net (specs "risque résiduel"). A crash, a second run or a stale `chosen` between the click and the run changes which gestures close.

### [MAJOR] F-2: a `GET` that starts a write
- **Axis**: Regressions / Security.
- **Source**: ST-35 criterion "aucune écriture par `GET`" (`04_plan.md` § ST-35), plan v1 R-2 and T-6.
- **Tasks**: T-6.
- **Description**: the stale check after a list read spawns a run that writes status and facts. "After the reply" does not make the `GET` side-effect free; ST-35's exposure tests assert the store unchanged around a `GET`, and the test is timing dependent.
- **Proof**: `crates/cli/tests/serve.rs` exposure tests of ST-35; AC-5.1 of the story says the run starts "on a display request", which T-6 cannot satisfy without the above.

### [MAJOR] F-3: the change trigger has no information to filter on
- **Axis**: Cohérence / Edge cases.
- **Source**: `crates/cli/src/serve/watch.rs` (the watcher only compares the store write position and bumps a counter), plan v1 R-3 and T-6 ("changed records include gestures ... author not System").
- **Tasks**: T-6.
- **Description**: the change signal carries neither records nor authors. The storm guard cannot be built as written; without it a run (which writes facts) signals a change that starts a run.
- **Proof**: `watch.rs` `newer()` returns a bool from the write position only.

### [MAJOR] F-4: candidates include decisions and authorisations
- **Axis**: Edge cases / Métier.
- **Source**: RG-ST34-3.1 and glossary "Candidate" (every unverifiable active pilot-addressed gesture), RG-20.7 ("répondu / décidé" never inferred), RG-23.4 (hand gestures only).
- **Tasks**: T-2.
- **Description**: "all done" would close an unanswered decision or an unexecuted authorisation without option chosen or execution. Matrix has no row for it.
- **Proof**: story edge case on RG-20.7; pain point 6 examples (PR merged, secret set) are all by-hand actions.

### [MAJOR] F-5: AC-2.2 (flagged gesture never current) has no owner
- **Axis**: Complétude / cross-lane.
- **Source**: story AC-2.2, RG-ST34-2.2, CONFLICT-ST34-4; `arbitre-plan` (lane P, ST-06 merged) computes the current gesture and calls nothing from `source.rs`.
- **Tasks**: T-2, T-7.
- **Description**: ST-34 delivers a predicate that no code calls. The completion criterion would pass while pain point 7 (stale action on top) can still happen.
- **Proof**: `crates/plan/src` has no reference to flags; plan v4.1 lists the "within a minute" and pile view in ST-36 only.

### [MINOR] F-6: "taken by the executor" fact does not exist yet
- Source: RG-ST34-1.5. T-5 does not say where the fact is read. Until ST-37 the alert fires for every authorised gesture closed at the forge; needs a stated stub and a test of the stub.

### [MINOR] F-7: child timeout
- Source: D-8, T-3. `std::process::Command` has no timeout; the kill-after-timeout loop must be specified (poll `try_wait` only during the call) and tested with a hanging fake `gh`.

### [MINOR] F-8: facts written on every run
- Source: RG-ST34-6.1. `last_ok` changes at each run, so each run signals a change to open pages. Write only when a value changes at the granularity that matters, or accept it and say so.

### Axes without a flaw
- Edge cases of the forge (not found, malformed, rate limit, idempotence): covered by T-1, T-3, T-4.
- Injection through locators: T-3 validates before building the path and tests `..` and spaces. Fine.
- Dependencies: no new crate; frozen files untouched. Fine.

### Recommendation
Back to the Planner for F-1 to F-5. F-5 is a cross-lane matter: say who owns it and amend the criterion accordingly.

## Resolution (plan v2, specs v2, story v2)

- **F-1**: the question is answered by a new foundation action `source answer` (`pilot_only`, no CLI nor MCP exposure), which in one `apply_items` applies the chosen effect with `Actor::Pilot` and the caller's author (`UiUser` enforced by `check_pilot`), closes the question and writes the facts. The generic `Choose` is not used. `reconcile_source` never closes anything on behalf of the pilot. Architecture D-6 amended.
- **F-2**: the display trigger leaves `GET`. A read of the pile exposes `due` and the reading age (`source status`); the page (ST-36) calls the action `source refresh` (a `POST`) when `due`. `serve/routes.rs` is not touched. CLI display prints the age and a hint; no network call from a CLI read. AC-5.1 of the story reworded.
- **F-3**: the change trigger (b) is dropped. Triggers are now: the explicit action `source refresh` (CLI, MCP, GUI), and the page's call when `due`. A new gesture is read at the next such call. No storm is possible by construction; R-3 closed.
- **F-4**: candidates are `by_hand` gestures only; decisions and authorisations are never offered "all done". Specs RG-ST34-3.1 and glossary amended, matrix rows 23, 24 added.
- **F-5**: AC-2.2 is **verified in ST-36** (the view calls `flagged`; ST-36's completion criterion gains "a flagged gesture is never current"). ST-34's criterion is the predicate and the facts. Reported to the caller as a cross-lane note for ST-06/ST-36. Story AC-2.2 amended.
- **F-6**: stub stated: `taken` is read from the agents record field `taken_at`, absent until ST-37; T-5 tests the absent case. **F-7**: T-3 specifies the `try_wait` loop and a hanging fake. **F-8**: facts are written only when `last_ok` moves by more than `A_source / 2` or a flag, failure or closure changes (ceiling noted).

## Iteration 2 on plan v2

### Verdict: PASSE AVEC RÉSERVES
F-1 to F-5 resolved in the documents; remaining points do not touch the core.

- [MINOR] F-9: `source answer` is a new `pilot_only` action in `wiring/arbitre.rs`; the parity test and the "no `pilot_only` visible in CLI or MCP" check must list it (T-5 completion). Added to T-5.
- [MINOR] F-10: ST-36 handoff: the page must call `source refresh` when `due`; stated in `pr_body.md` (T-7) as a requirement for ST-36, not code here.
- Axes without flaw: security of the pilot path (single atomic apply, author checked), idle guard (no resident thread, no `GET` write, no change trigger), completeness against matrix rows 1 to 24.

No third iteration needed.
