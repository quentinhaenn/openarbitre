# Devil's advocate review: ST-14, Block plan and privacy preview

Applied adversarially with the `devil-advocate` skill's axes and format (the skill returns instructions only). Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md` v1, SPEC-US-10 and SPEC-US-11, and the code read for this pass (`crates/plan/src/{agenda,day,dayplan,week,weekplan,block,lib,item}.rs`, `crates/calendar/src/events.rs`, `crates/core/src/item.rs` `item_id`). **Not an independent read**: a second, independent pass is advisable before PR 1's code (ST-12 and ST-13 each found a blocking issue that way).

## Iteration 1

### Verdict
PASSES WITH RESERVATIONS. The shape holds (a pure drawing over the port's existing `Block`, privacy by type, one preview action). Four findings were blocking-grade and are fixed in v2; the rest are fixed or accepted.

### Findings

#### [BLOCKING] F-1: a preview that mixes the colleague's view and the pilot's data in one object
- **Axis**: Security. **Source**: AC-11.2, RG-11.2 (INV-46); v1 output had `title`, `start`, `end`, `item_title` as siblings.
- **Description**: an interface or an agent renders what it finds; with the item's title next to the visible title there is no line between "what a colleague sees" and "what only you see", and a test on the answer's top-level keys proves nothing about the visible set.
- **Proof**: INV-46 is stated on the *visible content*; the preview is the only place it can be checked before ST-15b.
- **Resolution (v2)**: `view {title, start, end, status}` is the only colleague-visible object; `key`, `items`, `subject` sit beside it (RG-ST14-7); `view()` is the single constructor ST-15b reuses (arch decision 4, interfaces); P-4 and case 16 test the real answer.

#### [BLOCKING] F-2: a stored subject that no longer validates would fall back to the title
- **Axis**: Error cases, Security. **Source**: RG-11.5, AC-11.3; items and records merge between devices (ST-13 known consequences).
- **Description**: v1 validated the subject only in `plan.edit`. A record written by another version or device, or edited by hand, can hold a newline, a bidi override or 500 characters; a naive draw would write it or, on a decode error, default to the item title.
- **Proof**: `Pile::planned` already treats an undecodable stored value as absent; the same exposure exists for the subject, with a worse failure.
- **Resolution (v2)**: re-validation at draw time with the same predicate; invalid means absent means neutral `Focus` (RG-ST14-5, AC-3.3, case 12, wrong case "fall back to the title").

#### [BLOCKING] F-3: blocks drawn in the past on today
- **Axis**: Edge cases. **Source**: RG-10.1 (a block per planned item), ST-09 A-2 (capacity is the whole local day whatever the hour).
- **Description**: with free intervals from `calendar_day` (midnight to midnight) clipped only by work hours, arbitrating at 14:00 puts today's blocks at 09:00, and ST-15b would write events that already happened.
- **Resolution (v2)**: today's free time starts at `ceil(now)` (RG-ST14-2, cases 23 to 25, A-4); the cost (answers vary with the clock, A-4) is named.

#### [BLOCKING] F-4: the key embeds the item id, which can embed a source seed
- **Axis**: Security. **Source**: CONFLIT-11 (marker opaque, no information about the item); `core::item_id` (`<hash>-<seed>-<n>`, seed chosen by the creator).
- **Description**: v1 planned the marker to be the key. A seed may name a source object; stored in an event property that Google may expose to invitees (unverified until S3-V), it is information about the item.
- **Resolution (v2)**: the key is internal and never in `view` (RG-ST14-6); the marker's opacity is ST-15b's decision with the S3-V test, and a hashed marker needs no change here; stated in the boundary table and the DA-visible limits.

#### [MAJOR] F-5: a second block model by the back door
- **Axis**: Coherence. **Source**: `block.rs` (`Recurring`, "block" in ST-12), `agenda::Block`; the instruction to reuse existing types.
- **Description**: three things now called block (recurring, written, drawn); a new `Block`-like struct with a title and times would duplicate `agenda::Block`.
- **Resolution (v2)**: `Drawn` wraps `agenda::Block` (arch decision 1); module `draw`, not `blocks`; recurring blocks explicitly not drawn (A-9).

#### [MAJOR] F-6: calendar failure drawn silently as if real
- **Axis**: Error cases. **Source**: RG-10.6 (injoignable), ST-09 (`bare_days` fallback), ST-12 RG-ST12-2.
- **Description**: on a port error the capacities fall back to the setting with no meetings; drawn blocks may sit on real meetings, and ST-15b could write them.
- **Resolution (v2)**: `agenda` carries the reason and `writable` is false unless the calendar was read (RG-ST14-7, A-12, case 35); ST-15b's rule "writes only when writable" is in the boundary.

#### [MAJOR] F-7: reconciliation churn
- **Axis**: Coherence with ST-15a. **Source**: RG-10.4, AMB-22, ST-16 (the calendar is truth for "when").
- **Description**: placement from scratch shifts every later block when a new item enters above them; a hand-moved block is put back by the next draw. Not a defect of this story but a defect of the pair if nothing is planned for it.
- **Resolution (v2)**: the extension point is explicit (pins, additive argument), case 19 pins the property that makes it additive, A-8 names the cost; ST-15a must take it.

#### [MAJOR] F-8: DST and the work window
- **Axis**: Edge cases. **Source**: `day_bounds` (23 or 25 hour days).
- **Description**: work hours built as `start + 9 h` are wrong on a change day; hours in UTC are wrong everywhere.
- **Resolution (v2)**: instants built from the local date in the zone (RG-ST14-2), case 28, wrong case "compute the work hours in UTC".

#### [MAJOR] F-9: `plan.edit --public` is open to any caller
- **Axis**: Security. **Source**: ST-12 A-8 (planning mutators open), RG-11.3.
- **Description**: the subject is the first plan field whose value leaves the machine (once ST-15b writes). An agent session could set it.
- **Resolution (v2)**: arbitration A-2 (open now, because nothing leaves before ST-15b; ST-15b's confirmation shows every title). Left for Quentin.

#### [MAJOR] F-10: boundary values of the small/large split and the daily floor
- **Axis**: Edge cases. **Source**: AC-10.2, 10.3; matrix US-10 rows 3 to 5, 7.
- **Resolution (v2)**: cases 4 to 8 (30, 29 + 29, 75, one of 10); wrong cases "`<=` for `<`", "sum without the floor".

#### [MAJOR] F-11: free time depends on the clock and the calendar only if the own events are ignored
- **Axis**: Cohérence. **Source**: `day::available` (own events not counted).
- **Description**: counting the tool's own previous blocks as busy would make each draw depend on what was written before (a feedback loop with ST-15b).
- **Resolution (v2)**: RG-ST14-1, case 19, wrong case "count own events as busy".

#### [MINOR] F-12: unicode in the subject
- **Resolution (v2)**: allowlist, not denylist (`char::is_control` does not cover bidi or zero-width characters); length in characters; em dash excluded so the title is unambiguous.

#### [MINOR] F-13: the subject can echo the title
- **Resolution**: accepted and documented (A-2 option c rejected: bypassed by one letter, polices a legitimate choice).

#### [MINOR] F-14: a meeting outside work hours still lowers capacity
- **Resolution**: accepted, listed in Known consequences (ST-09 capacity is not changed here).

#### [MINOR] F-15: block length leaks item size
- **Resolution**: accepted; AC-11.2 allows start and end; listed.

## Axes without a finding
- Régressions: RAS. No existing action changes except `plan.edit` gaining two optional inputs in PR 2; the `Agenda` port and `Event` are untouched (RG-ST14-8). Conformance must declare the new output fields (plan risk).
- Over-engineering: RAS beyond the arbitrations. No stored plan, no setting, no new action for the subject, no pins; the grid is the one debatable nicety (A-10, one constant).

## Recommendation
Return to the Planner done (v2 applied). Run an independent devil's advocate pass before PR 1's code; Quentin to answer A-1 to A-3 (A-2 in particular) before PR 2.

## Iteration 2: independent devil's advocate

Run by a session that did not write these files, with the `devil-advocate` skill, against `01_story` to `04_plan`, `arbitrations`, the sister story ST-15a (written in parallel) and the code at `a41086b`: `crates/plan/src/{agenda,day,week,weekplan,dayplan,lib,item}.rs`, `crates/calendar/src/events.rs`, `crates/cli/src/wiring/calendar.rs`, `crates/core/src/item.rs` (`item_id`). Cross-checked with `.ctdd/stories/ST-15a/` and with `.ctdd/cadre/` (CONFLIT-11, RG-12.1, R-4).

### Verdict
PASSES WITH RESERVATIONS. The pure drawing, the allowlisted subject and the fail-closed re-validation hold. Two findings were blocking for the pair (one interface, the owner of pins) and are settled in both folders; the rest are fixed in text.

### Findings

#### [BLOCKING] I-1: two incompatible interfaces with ST-15a
- **Axis**: Coherence. **Source**: `03_archi.md` "Interfaces" and `01_story.md` boundary table (this folder, v2) versus ST-15a `arbitrations.md` A-1 and `03_architecture.md`; `crates/plan/src/agenda.rs` (`Block` has no key, `Event` has no title).
- **Description**: ST-14 kept a `Drawn.key` beside an unchanged `Block` and said ST-15a adds the key to `Event` and `Agenda::create`; ST-15a assumed `Block.key`, a `Vec<Block>` handed over, and adds `own_blocks`/`OwnBlock` instead of touching `Event`. Neither would compile against the other, and the claimed change to `Event` is not what ST-15a does.
- **Fix**: one interface (arbitrations A-14): `agenda::Block {key, title, start, end}`, field added by ST-15a PR 1 (merged first), `Drawn {date, kind, items, block}` with no key of its own, `Event` and the `Agenda` trait untouched. Specs, archi, plan and story text aligned; merge order written.

#### [BLOCKING] I-2: nobody owns the pins, so drawing and reconciliation fight
- **Axis**: Coherence, Edge cases. **Source**: `02_specs.md` RG-ST14-1 and case 19 (own events ignored, drawn from scratch), A-8 (ST-15a adds pins); ST-15a specs and plan (no pin anywhere); `crates/plan/src/day.rs` `available` (`!e.own`).
- **Description**: from scratch means each call places blocks after `ceil(now)` on today and after higher items; reconcile sees every untouched own block as movable, so it rewrites today's blocks at each grid step and on every upstream change (AC-1.3 of ST-15a, "no write if as wanted", fails), and a wanted block can overlap a hand-placed own block that the draw cannot see.
- **Fix**: ST-15a takes pins as its PR 3 (`pins: &[(key, start)]`, additive, empty slice = this story's output); stated in this folder's boundary table, archi and A-14 order. ST-14 itself stays without pins (A-8 unchanged, YAGNI).

#### [MAJOR] I-3: the key held the clear item id
- **Axis**: Security. **Source**: CONFLIT-11 (opaque marker), R-4; `crates/core/src/item.rs` `item_id` (`<8 hex>-<seed>-<n>`); ST-15a A-8 (event id derived from the key).
- **Description**: the key becomes the marker and the calendar event id. The previous fallback ("ST-15b hashes the key if S3-V finds the marker visible") breaks the join (`own_blocks` returns the hash, the wanted list the clear key) and never covered the event id, which any reader of the event sees.
- **Fix**: opaque key by construction, `<date>/<16 hex FNV-1a 64 of the item id>` (A-15, RG-ST14-6, case 34, P-4, wrong case).

#### [MAJOR] I-4: `writable` cannot be enforced by a note
- **Axis**: Error cases. **Source**: RG-ST14-7 (`writable`), ST-15a `blocksync::sync(agenda, window, wanted)` takes a `Vec<Block>`.
- **Description**: a drawing made on a bare calendar (port failed) is a valid-looking `Vec<Block>`; reconciling it moves or deletes real blocks around meetings the draw never saw.
- **Fix**: the check is the caller's (ST-15b's wiring, recorded as a condition in the boundary table and RG-ST14-7); ST-15a's `sync` documents the precondition.

#### [MAJOR] I-5: claims that the code does not support
- **Axis**: Cohérence. **Source**: `crates/plan/src/agenda.rs`, `lib.rs` (`is_plan_question` is a free function on `&Item`, not `Pile::`).
- **Description**: "`Block` is exactly the visible set, privacy by the type" stops being true once `Block` has a key; "`Event` gains the key" was wrong; `Pile::is_plan_question` does not exist.
- **Fix**: privacy now stated as "no field for a title or id, plus `view()` drops the key, tested on the real output"; `Event` claim removed; name corrected.

#### [MINOR] I-6: an item that becomes `no_slot` loses its calendar block
- **Source**: RG-ST14-3 versus ST-15a RG-ST15-3 (no wanted, delete). **Fix**: stated in Known consequences; the pilot sees it in `unplaced`.

#### [MINOR] I-7: two reads, two moments
- **Source**: `day::read_days` (events) versus ST-15a `own_blocks`. **Fix**: none needed; a block that changed between the reads makes an operation `Refused` and skipped (ST-15a RG-ST15-6).

#### [MINOR] I-8: hash helper is a second copy
- **Source**: AGENTS.md DRY (duplicate twice before abstracting). **Fix**: `ponytail:` line in RG-ST14-6; a core helper at the third copy.

### Axes with no finding
- Privacy of `view`: RAS. Four keys, the title is `Focus`, `Focus — <valid subject>` or the daily constant; an invalid stored subject is neutral (AC-3.3, case 12); no item title, id or description has a path into `view`; the pilot-side fields (`items`, `key`, `subject`) are outside it.
- Sizing: two PRs, about 2 to 2.5 h, holds; pins are not in this story.
- Testability on the simulator: every case 1 to 40 and P-1 to P-6 runs on `SimAgenda` and `SimStore`; the key literals of case 34 are new.
- Scope: no finding beyond A-9 to A-11 already declined.

### Recommendation
Planner: nothing further. Quentin: A-1 to A-3 as before; A-14 and A-15 are technical defaults, reversible before the first PR merges.
