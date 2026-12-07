# Devil's Advocate review: ST-15a, Block reconciliation

Phase 5. The `devil-advocate` skill returned its instructions only (no independent agent was run); they were applied by hand, critically, by the session that wrote the documents, so this is **not** an independent read: the review phase (or Quentin) should treat it as a first pass. Read: `01_story` to `04_plan`, `arbitrations`; `crates/plan/src/agenda.rs` (port, `SimAgenda`), `crates/plan/tests/{agenda,recompute}.rs`, `crates/cli/src/wiring/calendar.rs`, `crates/calendar/src/events.rs`; `.ctdd/cadre/02_specs.md` SPEC-US-10, SPEC-US-12, PROP-14 to 18; `04_plan_v3.md` ST-15a, ST-15b, ST-16; `CONTRIBUTING.md` (zones, frozen contract), `AGENTS.md`.

## Verdict: PASSES WITH RESERVATIONS (all folded in, see "Changes applied")

The pure/IO split, ownership by type and the key as identity are sound, and the frozen contract is untouched. The reservations were one missing defense in the simulator, three under-specified edges of the touched rule and the shared-port blast radius.

## Findings

### [BLOCKING] F-1: The simulator's `delete` removes any event, so PROP-14 has no second line
- **Axis**: Security and integrity. **Source**: `crates/plan/src/agenda.rs` `SimAgenda::delete` (calls `remove(id)` on any event); RG-10.5; v3 ST-15a ("no operation on an event without a marker"). **Tasks**: T-1, T-3.
- **Description**: the rule is safe by construction, but a test that proves "no operation touches a foreign event" through the simulator proves nothing if the simulator would accept one. ST-15b's criterion is that the adapter refuses; the simulator is its model.
- **Proof**: `delete("a meeting id")` is `Ok(())` today (`tests/agenda.rs` line 224-225 only tests unknown ids).

### [MAJOR] F-2: A marker with no readable `written` stamp is undefined
- **Axis**: Edge cases. **Source**: RG-ST15-3 (touched), `events.rs` `OWN_MARK` (a marker may exist without the stamp: events of an earlier format, a hand-edited property). **Tasks**: T-2.
- **Description**: touched is defined by comparing with `written`; with no `written` the comparison has no answer, and either choice has a cost (moving a block someone placed, or never moving a block the plan owns).
- **Proof**: the first draft of RG-ST15-3 had `written: Span` and no case for its absence.

### [MAJOR] F-3: Spans that do not round-trip make every block look touched
- **Axis**: Edge cases. **Source**: `events.rs` reads `dateTime` strings (second precision); the port carries epoch ms. **Tasks**: T-2, T-3.
- **Description**: a wanted span with milliseconds, written to Google and read back truncated, differs from `written` or from the wanted span on every run: a write loop, or a permanent "touched".
- **Proof**: no input check on `start` and `end` granularity in the first draft.

### [MAJOR] F-4: A block moved outside the read window makes `create` loop on `Refused`
- **Axis**: Cas d'erreur. **Source**: RG-ST15-6 (create refuses an existing key), RG-ST15-2 (own blocks outside the window are left alone). **Tasks**: T-3.
- **Description**: the pilot drags `k1` two weeks later; the run reads this week, sees no `k1`, proposes `Create`, the port refuses (key exists beyond the window), every run. Without a statement it reads as a bug.
- **Proof**: the two rules together produce it; no case covered it.

### [MAJOR] F-5: The port gains two methods; four implementors and six literals break
- **Axis**: Regressions. **Source**: `agenda.rs` (`SimAgenda`, `Rc` impl), `wiring/calendar.rs` (`GoogleAgenda`), `tests/recompute.rs` (`Counting`), `Block {` literals in `tests/agenda.rs` (3) and `wiring/calendar.rs`. **Tasks**: T-1.
- **Description**: a parallel branch that implements `Agenda` or builds a `Block` (ST-14 tests, ST-16) stops compiling after the merge. The plan lists the sites, not the ordering risk.
- **Proof**: grep `Agenda for` and `Block {` on `ba02ff2`.

### [MAJOR] F-6: The sim's `delete` change can break ST-09 tests
- **Axis**: Regressions. **Source**: `crates/plan/tests/agenda.rs`, `tests/blocks.rs`, `tests/week.rs` (use `SimAgenda::add` with `own: false` events). **Tasks**: T-1.
- **Description**: any test that deletes an event it added as foreign relies on the permissive behaviour; "refuse foreign ids" changes it. Unknown count until T-1 greps.
- **Proof**: `tests/recompute.rs` forwards `delete` through `Counting`.

### [MINOR] F-7: A touched block stays touched for ever
- **Axis**: Cohérence. **Source**: RG-ST15-3 ("a title-only update does not re-arm"). **Tasks**: T-2.
- **Description**: once touched, plan-side resize and move never apply again, even after ST-16 has absorbed the move. Known and stated as a ceiling; the way out (an operation that re-arms) belongs to ST-16 and should be said in the code and arbitrations.
- **Proof**: no operation in the type re-writes `written` without a span.

### [MINOR] F-8: The v3 sheet says "wired into `recalcul`"; the plan does not
- **Axis**: Complétude. **Source**: `04_plan_v3.md` ST-15a ("`reconcile`, branché dans `recalcul`"); `.ctdd/cadre/04_plan.md` epic 5 row 8 ("pure rule, on the simulator"). **Tasks**: all.
- **Description**: the divergence is deliberate but written only in the architecture; it is an arbitration, not a silent drop.
- **Proof**: `01_story.md` "Out of scope" and `03_architecture.md` decision 6 only.

### [MINOR] F-9: Hand-edited title is reverted without notice
- **Axis**: Edge cases. **Source**: AC-1.4, RG-11.3. **Tasks**: T-2.
- **Description**: a pilot who renames a block in the calendar sees it reset on the next run; defensible (a viewer sees the plan's title) but the pilot's own rename is lost.
- **Proof**: case 11 and 12.

## Axes with no finding
- Completeness against PROP-14, 15, 16, RG-10.4 to 10.7, RG-6.5: covered by RG-ST15-2 to 6 and P-1 to P-6; PROP-10 (declarative convergence) by P-3.
- Over/under-engineering: three small files, no trait, no action; the `apply` loop is kept (about 40 lines) because "outage then resume" has to run on the simulator.

## Changes applied
F-1: sim `update` and `delete` refuse foreign ids (RG-ST15-2, T-1, case 32, wrong case). F-2: `written: Option`, `None` is touched (RG-ST15-3, case 17). F-3: whole-minute check (`BadSpan`, RG-ST15-1, case 23). F-4: ceiling written (RG-ST15-6), case 35. F-5: sites listed, PR 1 small and first, said in its body (plan, Risks). F-6: T-1 greps and adapts (plan, Risks). F-7: `ponytail:` comment and the upgrade path in plan Risks and A-2. F-8: A-3. F-9: A-4.
