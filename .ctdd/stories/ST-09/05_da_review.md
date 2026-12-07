# Devil's Advocate review: ST-09, Load and capacity per day, simulated calendar

Phase 5 applied by hand. Read: `01_story`, `02_specs`, `03_archi`, `04_plan`, `arbitrations`; code `crates/plan/src/{day,dayplan,lib}.rs`, the untracked skeleton `crates/plan/src/agenda.rs`, `crates/core/src/{module,clock,catalog,value}.rs`, `CONTRIBUTING.md` (frozen contract), `AGENTS.md`.

## Iteration 1 (plan v1): PASSES WITH RESERVATIONS

The frozen contract holds (`Context`, `Module`, `Clock` untouched; no new dependency; `jiff` already in `arbitre-plan`). The plan has five coarse tasks and no sketch of the pure function's edge handling: most findings below are rules the specs leave open.

### [MAJOR] F-1 : The window `[00:00, 24:00)` is wrong in zones where midnight does not exist
- **Axis**: Edge cases. **Source**: Specs glossary "day window", case 12; `day::` `today()` in `lib.rs` uses `clock.timezone()`. **Tasks**: T-2.
- **Description**: the specs define the window as local 00:00 to 24:00 and test only the 23 h case. In some zones (Havana, Beirut, Santiago, Asuncion, Sao Paulo historically) a DST change skips 00:00: `date.at(0,0,0,0).to_zoned(tz)` shifts to 01:00 or errors depending on the API used, and the previous window then overlaps the next one by an hour or leaves a hole. The CLI clock is the system zone (`crates/cli/src/clock.rs`), so this is reachable.
- **Proof**: windows of two consecutive dates must tile the time line exactly (AC-1.4 counts a midnight-crossing event "on each day for its part": the parts must sum to the event). Nothing in the plan states `window(d).end == window(d+1).start`, nor that the bounds come from the zone's start-of-day rather than a naive midnight. Case 12 does not cover it, and the 25 h case (fall back) is absent from the matrix.

### [MAJOR] F-2 : All-day events are epoch milliseconds, but an all-day event is a date
- **Axis**: Edge cases / Cohérence. **Source**: Specs glossary `Event` (`start`, `end` epoch ms, `all_day`), absence, case 6, case 7; AC-1.2. **Tasks**: T-1, T-2.
- **Description**: the port gives no rule for how an all-day event maps to instants. If an adapter writes it as UTC midnight to UTC midnight, then in a zone west of UTC it overlaps the evening of the previous local day: an all-day Tuesday absence zeroes Monday. East of UTC it starts after local 00:00 of its day and leaves the early hours uncovered, though "overlapping its window" still fires. The rule "absence = all-day event overlapping the window" hides the zone dependence.
- **Proof**: the spec itself says the window is in the clock's zone; the event is in no zone. Only the sim exists in this story, so the tests (cases 6, 7) will pass with whatever convention the author picks, and the real adapter story inherits an undocumented contract. A multi-day all-day event (holiday week) and an all-day event ending exactly at a window start (end exclusive) are not in the matrix either.

### [MAJOR] F-3 : `Plan` stops being a unit struct and the plan does not say how a test keeps the simulator
- **Axis**: Régressions / Cohérence. **Source**: `03_archi` decision 1, T-3, T-4, case 17; `lib.rs` `pub struct Plan;`; call sites `crates/plan/tests/{plan,props}.rs` (about 10 `&Plan`), `crates/cli/src/modules.rs:41` `Box::new(arbitre_plan::Plan)`. **Tasks**: T-3, T-4.
- **Description**: (a) the archi lists `modules.rs` and "tests using `&Plan`" as Gen, but the plan names them only as "callers" in a Risk line, with no task owning the mechanical edit; a unit struct used as a value expression does not compile once it has a field. (b) Case 17 (add then remove an event in the sim, capacity follows) needs the test to keep a handle on the `SimAgenda` after giving it to `Plan`. The port methods take `&self`, but if `Plan` owns a `Box<dyn Agenda>` the test cannot reach it; sharing needs `Rc` or a borrowed `&dyn Agenda` with a lifetime that `Box<dyn Module>` (`'static`) in `modules.rs` rejects. The archi gives neither shape.
- **Proof**: `Agents::new(repo, forge)` is the cited precedent, but its tests pass a cloneable `Shared(forge.clone())` (`agents_end_real_tests.rs:59`): the same trick is required here and is not planned.

### [MAJOR] F-4 : A new integration test target needs `required-features`, the plan does not touch it
- **Axis**: Régressions (CI). **Source**: `crates/plan/Cargo.toml` (`[[test]] name = "plan" required-features = ["arbitre-core/sim"]`), T-1 ("feature `sim`"), T-4 (`tests/agenda.rs`). **Tasks**: T-1, T-4.
- **Description**: `SimAgenda` is behind the new `sim` feature of `arbitre-plan`, and `tests/agenda.rs` uses it plus `SimClock`/`SimStore` (`arbitre-core/sim`). Without a `[[test]]` entry with both features, `cargo test -p arbitre-plan` (no `--all-features`) fails to compile the target; the existing two tests are explicitly gated. Also, the feature `sim` of the plan must forward `arbitre-core/sim` only if `SimAgenda` needs it; `agenda.rs` as skeletoned does not.
- **Proof**: AGENTS.md asks for `cargo test -p <crate> --all-features`, which hides the defect locally while a plain build of the workspace member breaks.

### [MAJOR] F-5 : Capacity date and `today` may diverge across midnight
- **Axis**: Edge cases (midnight). **Source**: `dayplan.rs` `summary`: `(today(ctx.clock), capacity(ctx).await?)`; specs RG-ST09-4 "`capacity(today)`". **Tasks**: T-3.
- **Description**: the current code reads the clock once for `today`, and `capacity` does not read it. The new effective capacity needs a date to window the events. If it reads `clock.now()` itself (natural for a function `capacity(ctx)`), `today` and the window can fall on two different days when the call straddles midnight, and `overflow`/`push` compute the proposal on one day and the load list (`later` filter) on another. A second subtle point: the agenda read is an `await` taken after `first_sight`, a real network call for a later adapter, widening the window.
- **Proof**: `proposal(pile, &today(..), capacity(ctx)..)` evaluates `today` and `capacity` as two separate expressions; the plan does not require passing the already computed `today` to the capacity function.

### [MAJOR] F-6 : `plan.push` and `plan.overflow` push onto a closed or full tomorrow
- **Axis**: Cohérence / Régressions. **Source**: RG-ST09-4, A-5 (weekend = 0 only with a calendar), `dayplan.rs` `proposal` (`to = tomorrow(today)`). **Tasks**: T-3.
- **Description**: with a calendar, capacity of Saturday and Sunday is 0 and absence days are 0, yet the overflow of Friday is proposed and pushed to Saturday (`to` is the civil next day), and the overflow of Saturday goes to Sunday. Without a calendar this is the ST-59 behaviour, with one it is a new inconsistency: the tool computes "this day is closed" and then plans work on it. On a closed today `fits` keeps the first task (A-5) and pushes all the others; the next day, if also closed, repeats.
- **Proof**: no case in the matrix covers push or overflow on a day before a closed day, or from a closed day. The specs only test overflow against today's capacity (cases 15, 16).

### [MAJOR] F-7 : Interval union rules left implicit (zero-length, inverted, touching, unsorted, huge events)
- **Axis**: Edge cases. **Source**: RG-ST09-2/3, cases 3, 4, 11. **Tasks**: T-2.
- **Description**: the matrix covers overlap and equality but not: `end <= start` (zero-length, or inverted by a bad adapter) counted or skipped; touching events (10-11 and 11-12 must give one interval, or two, and `free` must not then contain an empty or zero-width gap: RG-ST09-3 says "non-empty" intervals); events not sorted by start; an event that starts before the window and ends after it (clipping on both sides); an event crossing several days (case 9 covers two); `i64` arithmetic on `end - start` overflowing with `i64::MIN/MAX` timestamps from a port that is untrusted at this boundary; ceiling of the minutes: `⌈|busy|⌉` of total busy, not per interval, changes the result (two 30 s events: 1 min vs 2) and the specs never say which.
- **Proof**: a union bug lives exactly at these boundaries; AGENTS.md demands "at least one invalid or boundary case per behaviour". Cases 3 and 4 alone are satisfied by a naive implementation that double counts touching or nested events (10-14 containing 11-12).

### [MINOR] F-8 : Port error fallback drops the weekend rule
- **Axis**: Cohérence. **Source**: RG-ST09-4 "On a port error the setting is used", A-5, AC-1.2. **Tasks**: T-3.
- **Description**: a connected calendar that is down shows Saturday at 360 minutes, the same day with the calendar up shows 0. The two are both "with a calendar". Which is intended is not stated.
- **Proof**: AC-2.2 asks "falls back to the setting"; A-5 ties the weekend rule to "a calendar connected", not "a calendar read".

### [MINOR] F-9 : Only `plan.day` names the fallback reason
- **Axis**: Complétude. **Source**: AC-2.2 ("the summary says why; never a silent failure"), RG-ST09-4. **Tasks**: T-3.
- **Description**: `plan.overflow` and `plan.push` use the same effective capacity and silently fall back; a push computed on the setting while the calendar is down moves different tasks than the proposal the pilot saw (`proposal_changed` protects the data, so this is a UX gap, not a data one). `plan.capacity.show` stays the setting (specs): `plan.day.capacity` and `plan.capacity.show` can now disagree with no field explaining it.
- **Proof**: only `summary_props` gets `agenda`; `overflow_props` and `push_props` are unchanged in the archi.

### [MINOR] F-10 : Conformance and descriptor details to pin
- **Axis**: Régressions. **Source**: ST-59 review F-5; `lib.rs` descriptors; `catalog.rs` `Schema::Boolean`, `Value::Bool`. **Tasks**: T-3.
- **Description**: `plan.day` output gains `agenda` and `overflow`. Both must be declared in `summary_props` (`agenda` as `Schema::Enum` of the four ids, `overflow` as `Schema::Boolean`) and emitted as `Value::Bool`, else every surface fails the output check. The existing `("over", ...)` stays an integer. Conformance replays on `Plan::default()` (no agenda wired in the CLI), so the agenda branch is never exercised by it: only T-4 covers it, and no task checks that the `agenda` field is `none` there. The `over` text in human output is unspecified (AC-2.1 "human and JSON output") though the human line comes from the generic renderer.
- **Proof**: ST-59 F-5 already hit this class of error.

### [MINOR] F-11 : Cases 1 and 2 need a base of 450 while the default is 360
- **Axis**: Complétude. **Source**: Cases 1, 2; A-1; `capacity_set` accepts 1 to 1440. **Tasks**: T-2, T-3.
- **Description**: case 1 says "base 450 -> 270": with the default 360 the result is 180. The matrix must set the capacity (`calendar_day` takes `base`, fine in T-2; T-4 through the store must call `plan.capacity.set`). Also, an event covering more than 24 h worth of base (base 1440, busy 1440 min on a 25 h day) is fine, but `base - busy` must be saturating `u32` subtraction.
- **Proof**: literal expected values in the matrix are inconsistent with the default the story chose.

### [MINOR] F-12 : `SimAgenda::create` always accepts a block outside any sane range
- **Axis**: Cas d'erreur. **Source**: RG-ST09-1 (`create` writes one block `{title, start, end}`). **Tasks**: T-1.
- **Description**: no case covers `end <= start`, an empty title, or an overlap with an existing event on create; the port contract is silent on which are `Refused`. The simulator is the only oracle the next story will test against.
- **Proof**: AC-4.1 says the simulator "fails on demand with each port error"; it does not say what a malformed block does.

## Axes without a fault found
- **Frozen contract**: RAS. The port lives in `arbitre-plan`, `Context`/`Module`/`Clock` unchanged, no new core type, no stored record, no new error id in the contract list (the `agenda_*` ids are values of an output field, not `ActionError` ids; if they ever surface as errors they are add-only anyway).
- **No agenda = ST-59**: RAS beyond F-5, F-10. With `Plan::default()` capacity is the setting, no weekend rule, and the only change is two add-only output fields; ST-59 tests keep passing as long as they do not assert the exact key set of `plan.day`. Worth one grep for such an assertion during T-3.
- **Over/under-engineering**: RAS. One pure function and one read per range is the lazy path; no placement, no cache.

## Recommendation
Return to the Planner for F-1 to F-7 (state the window rule from the zone's start of day, the all-day convention in the port contract, the shape of the `Plan` field and test sharing, the `[[test]]` entry, one `today` threaded through, the push onto a closed day, and the interval-union boundary cases in the matrix) before the Skeleton. F-8 to F-12 can be folded in as one-line decisions in the specs or the arbitrations.
