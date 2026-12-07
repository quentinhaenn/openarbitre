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
- **Proof**: `01_story.md` "Out of scope" and `03_archi.md` decision 6 only.

### [MINOR] F-9: Hand-edited title is reverted without notice
- **Axis**: Edge cases. **Source**: AC-1.4, RG-11.3. **Tasks**: T-2.
- **Description**: a pilot who renames a block in the calendar sees it reset on the next run; defensible (a viewer sees the plan's title) but the pilot's own rename is lost.
- **Proof**: case 11 and 12.

## Axes with no finding
- Completeness against PROP-14, 15, 16, RG-10.4 to 10.7, RG-6.5: covered by RG-ST15-2 to 6 and P-1 to P-6; PROP-10 (declarative convergence) by P-3.
- Over/under-engineering: three small files, no trait, no action; the `apply` loop is kept (about 40 lines) because "outage then resume" has to run on the simulator.

## Changes applied
F-1: sim `update` and `delete` refuse foreign ids (RG-ST15-2, T-1, case 32, wrong case). F-2: `written: Option`, `None` is touched (RG-ST15-3, case 17). F-3: whole-minute check (`BadSpan`, RG-ST15-1, case 23). F-4: ceiling written (RG-ST15-6), case 35. F-5: sites listed, PR 1 small and first, said in its body (plan, Risks). F-6: T-1 greps and adapts (plan, Risks). F-7: `ponytail:` comment and the upgrade path in plan Risks and A-2. F-8: A-3. F-9: A-4.

## Iteration 2: independent devil's advocate

Run by a session that did not write these files, with the `devil-advocate` skill, against `01_story` to `04_plan`, `arbitrations`, the sister story ST-14 (written in parallel) and the code at `a41086b`: `crates/plan/src/{agenda,day,recompute,weekplan}.rs`, `crates/plan/tests/{agenda,recompute}.rs`, `crates/calendar/src/events.rs`, `crates/cli/src/wiring/calendar.rs`, `crates/core/src/item.rs`; `.ctdd/cadre/` (CONFLIT-11, RG-12.1, PROP-14 to 16, R-4, v3 ST-15a/15b/16). Facts checked against the code: `Block {` literals are 3 in `tests/agenda.rs` and 1 in `wiring/calendar.rs`; `Agenda` is implemented by `SimAgenda`, the `Rc` impl, `GoogleAgenda` and `Counting` (`crates/plan/tests/recompute.rs`; there is no `crates/cli/tests/recompute.rs`); `Event` has no title, no attendee and `own` is "any value under `openarbitre.block`".

### Verdict
PASSES WITH RESERVATIONS. The pure rule, ownership by type and the key-as-identity are sound. Two findings were blocking for the pair and are settled in both folders; the rest are fixed in text. The size grows (A-10).

### Findings

#### [BLOCKING] I-1: two incompatible interfaces with ST-14
- **Axis**: Coherence. **Source**: A-1 and `03_archi.md` (here, v2) versus ST-14 `03_archi.md`/`01_story.md` (`Drawn.key`, `Event` and `Agenda::create` "gain the key", `<date>/<item id>` keys versus `daily/<date>` here).
- **Description**: this story assumed a `Vec<Block>` with a unique key and `Block.key`; ST-14 said it does not change `Block`, wraps it in a `Drawn` with a separate key, and that this story adds the key to `Event`. Key formats also differed.
- **Fix**: one interface (A-1, ST-14 A-14): the port's `Block {key, title, start, end}`, `key` added by this story's PR 1, which merges first; opaque keys `<date>/<hex>` and `<date>/daily` from ST-14; `Event` untouched. Both folders say the same; merge order written (plan, archi, A-1).

#### [BLOCKING] I-2: nobody owns the pins
- **Axis**: Coherence, Edge cases. **Source**: ST-14 A-8 and case 19 ("ST-15a adds pins", own events ignored by the draw) versus this folder (no pin anywhere); `day.rs` `available` (`!e.own`); AC-1.3, AC-4.1.
- **Description**: the draw is from scratch, with today cut at `ceil(now)`. Each recompute moves every untouched block of today (the clock) and of the days after a new top item, so AC-1.3 ("a block as wanted costs no write") holds only by luck; and a wanted block can overlap a hand-placed (touched) own block that the draw cannot see, so the calendar ends with overlapping blocks (AC-1.3 of ST-14 at the calendar level). RG-ST15-7 ("wanted day equals the block's day, the rule finds nothing to do") hides it: the rule does nothing, but the wanted list is wrong.
- **Fix**: pins are this story's PR 3 / T-4 (US-5, RG-ST15-8, cases 36 to 43, P-7, A-10); valid pins are checked before the now cut so a block in progress does not drift; empty pins equal ST-14's output. Size grows to M-L (about 3.5 h).

#### [MAJOR] I-3: ownership by "well-formed key" is undefined, and an own block can gain a guest
- **Axis**: Security. **Source**: RG-ST15-2; `events.rs` (`own` is any non-null `openarbitre.block`); PROP-14.
- **Description**: "well-formed" has no definition, so a malformed or copied marker is an own block or not by accident of the adapter. And an own block to which the pilot adds an attendee stays marked: `Delete` when the item is done cancels an event with a guest.
- **Fix**: well-formed = non-empty `<YYYY-MM-DD>/<token>`; an own-marked event with an attendee other than the pilot is foreign (A-12, case 36, wrong case); case 20 covers a malformed key. Google reads of title, key, stamp and attendees are ST-15b's work (listed in Risks).

#### [MAJOR] I-4: the event id derived from the key would leak the item
- **Axis**: Security. **Source**: A-8 (client-chosen event id from the key), CONFLIT-11, R-4; `core::item_id` embeds a seed.
- **Description**: an event id is readable by whoever can read the event; with a clear key it carries the item id. A later hash in the adapter cannot repair it without breaking the key join.
- **Fix**: opaque key from ST-14 (its A-15); A-1 states it; ST-15b encodes the key to the id alphabet (base32hex, no `/`).

#### [MAJOR] I-5: `sync` cannot know that the wanted list is trustworthy
- **Axis**: Error cases. **Source**: ST-14 RG-ST14-7 (`writable`); RG-ST15-1 (an empty wanted list deletes every own block of the window).
- **Description**: a wanted list drawn on a bare calendar (read failed), or an empty one from a failed draw, is a valid input; the rule deletes or moves real blocks.
- **Fix**: RG-ST15-6 states the precondition (drawn on a calendar really read, whole-day window); the guard is ST-15b's wiring and a condition of its story.

#### [MAJOR] I-6: the touched stamp is now mostly redundant, and its Google support is unverified
- **Axis**: Over-engineering. **Source**: A-2 (c), RG-ST15-3, plan Risks (`written` is a Google feature assumed).
- **Description**: with pins, a hand drag that still fits is kept by the draw itself; the stamp only decides a hand resize and a drop onto a meeting, at the price of a two-field marker, `Option`, cases 8 to 10, 12, 17 and P-3's touched branch, before ST-15b has shown Google stores it.
- **Fix**: not removed (it is an arbitrated default and AC-4.1 promises it); the question is reopened as A-11 with the cheaper option.

#### [MINOR] I-7: hand-move boundary with ST-16
- **Source**: RG-ST15-7. **Description**: "ST-16 absorbs moves before the draw, so this rule finds nothing to do" holds only through the touched guard; with pins it holds through the wanted list as well. **Fix**: RG-ST15-8 states it; "touched for ever" stays the known ceiling (F-7 above).

#### [MINOR] I-8: file names
- **Fix**: `03_architecture.md` and `05_devil_advocate.md` renamed `03_archi.md` and `05_da_review.md` with `git mv` (repo convention of ST-10, 12, 13, 14); references fixed in `04_plan.md`, `state.json` and this file.

### Axes with no finding
- Idempotence and duplicates: RAS beyond I-4. A second pass after an outage or on a second device converges (stale read, `create` of an existing key `Refused` and skipped, extra copies deleted by the same deterministic survivor rule); P-2 and P-6 test it on `SimAgenda`.
- Testability: every case, new ones included, runs on `SimAgenda` (flags for attendee and marker, `touch`, `remove`, `set_failure`); the lost-answer case 28 is a re-read, not a lost reply, which the simulator cannot produce.
- Regressions: the four implementors and four literals are the real count; PR 1 first is the right order.
- Sizing: M-L with pins; PR 1 is review-sized, PR 3 small.
- Scope: no further YAGNI cut before ST-15b; the apply loop stays (outage resume is a stated property).

### Recommendation
Quentin: A-2, A-4, A-5 as before; **A-10 (pins, size) needs your eye**; A-11 is a question to keep open until ST-15b.
