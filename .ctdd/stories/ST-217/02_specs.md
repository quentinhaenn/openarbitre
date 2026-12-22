# Functional specifications: ST-217 (S-A3) The blocking view

## Traceability

- Source: `01_story.md` (AC-1..AC-11, Q1..Q4, open questions 1..4); framing `cycle/03-requirements.md` (RA-C1, RA-C2, RA-W2, RA-W5, RA-W7, RA-T8, XR-19, INV-A1, INV-A6, scenario 15) and `cycle/04-architecture.md` §6 (normative, "usual case" table), `05-breakdown.md` S-A3, `workshop/08-contracts.md` A-C1 and A-X1, `contracts.md` row "Blocking view", `cross-review-abc.md` (rows "Allowed actions", "Needs you list").
- Rule ids: `RG-217-n`. Status: DRAFT v2: the devil's advocate review (`05_da_review.md`, DA-F01..F25) is folded; an amended rule carries `[DA-Fnn]`; new rules are RG-217-35..39, new pilot decisions PD-12..PD-14, new notes CN-12 and CN-13 (table 'Folding' at the end of `05_da_review.md`). A choice the framing does not make is a **pilot decision** `PD-n` (index in "Pilot decisions"), each with its recommendation; a rule that depends on one states the recommended reading and names it. Gaps against the other stories of the MVP are **cross-story notes** `CN-n` (index at the end); none is fixed silently here.
- Code read (S-A1 head, PR #505, worktree `st-208`): `crates/agents/src/{chantier,transition}.rs` (`Chantier::apply`, `PilotEvent`, `Call`, `end_for`, `decision()` labels, `transition::{cell, all, at_of}`), `crates/cli/src/wiring/agents_chantier.rs` (`show_of` l.692, `list_chantiers` l.2636, `show_out`/`descriptors`, `decide_write` l.1816, `digest_of`, `docs_of`), `agents_end.rs` (`ended_state`, `settle`), `crates/core/src/{catalog,value,clock}.rs`, `crates/cli/tests/support/mvp_store_snapshot.rs`, `fixtures/mvp/store/snapshot.json`. Read as written, not merged: ST-216 `02_specs.md` (RG-216-1, 5, 6, 23..27), ST-211 and ST-210 `02_specs.md` (branches `docs/st-211-plan`, `docs/st-210-plan`).
- Vocabulary: "pure" = `crates/agents`, no store, no clock (`now` is an argument); "wiring" = `crates/cli` with `SimStore`, sim launcher, sim forge, pinned clock. `W` = the work item machine (`transition.rs`, `Chantier::apply`).

## What the code fixes (checked, not assumed)

| Fact | Where | Consequence |
|---|---|---|
| `anvil_core::Value` has `Bool, Int, Str, List, Object(BTreeMap)`: **no null**. An optional property is an absent key. | `value.rs` | `null` cannot be served. Every "int or null" is an absent key (RG-217-4, CN-2). |
| An output conforms iff it has exactly the declared keys and the required ones (`conforms`, checked at settle). | `catalog.rs` l.374 | Every new field is declared; `blocking`, `last_transition`, `actions`, `other_actions` are **optional** properties (a `no cycle` or `unreadable` row has none). |
| Lists of objects are legal in **outputs**; only inputs are restricted ("input list items must be string, integer, enum or date", "nested object in an input"). `show.phases`, `show.history`, `list.chantiers` already are. | `catalog.rs` `check_schema` | `actions` and `other_actions` are lists of objects; no JSON-line encoding (PD-1). |
| An `Enum` value must be dashed-lowercase (`dashed(v, '-', false)`): `merged_outside`, `declare_lost` are **not** legal enum values. | `catalog.rs` l.166 | `condition`, `action`, `owner` are `String` properties with a closed list in the contract, not enums. |
| `Value::Object` is a `BTreeMap`; canonical JSON sorts keys. | `value.rs` | Field order is not part of the wire; **list order is** (RG-217-3, 7, 19). Golden files are canonical JSON. |
| Times are UTC **milliseconds** everywhere (`Clock::now`, `history[].at`, ST-216 `lost_at`, `observation_since`). | `clock.rs`, `show_of` | `since`, `last_transition.at` are ms (PD-2, CN-3: ST-211 reads seconds). |
| `show` serves `rev`, `attempt`, `digest`, `review`, `phases`, `history`; `list` rows serve `rev`, `attempt`, `digest`, `review`. `list` computes `digest_of(&c, "")` and `show` computes `digest_of(&rec, docs_of(..))`: equal for every entry that stores a digest, different only for an old `sheet` entry with an empty stored digest. | `agents_chantier.rs` | `expects.digest` must be the same in both (RG-217-24). |
| `decide` refuses a note on `validate` (`a note goes with resume or back-<phase> only`); `reopen` has no `note` input. | `decide_in`, `descriptors` | `takes_note` is true for `resume` and `back-<q>` only (the story text said `validate`: corrected, RG-217-3). |
| `end_for(merged: Option<bool>)`: `None` (no review) or `Some(true)` with all phases validated gives `Ended`; `Some(true)` with a phase left gives `OutsideCycle`; anything else `None`. An unreadable review is refused by the wiring (`unreadable`). | `chantier.rs` l.749, `agents_end.rs` l.581 | The view needs four PR states (RG-217-15). |
| The F-STORE loader plants every history entry at `at = 1` and writes no `review` (`pr` stays in `unmapped`). | `mvp_store_snapshot.rs` | Golden samples set times and `review` through a test helper, not through `snapshot.json` (RG-217-32). |

## Glossary

| Term | Definition |
|---|---|
| condition | One id of the closed list `CONDITIONS` (RG-217-6): the 19 ids of RA-W2 plus `waiting_external` (D-4, plan head). |
| raised | The predicate of a condition (RG-217-7) holds on the facts. **Every** condition is evaluated on every call. |
| leading | The first raised, non-skipped condition in the order of `CONDITIONS`: it is `blocking.condition`. |
| owner | The closed string of RG-217-11. A label A serves; C never derives a band from it except for the pilot's (RC-W9). |
| holder | The session record that holds the current attempt (`(item, attempt)`, INV-A1): at most one. |
| fact | A field of `view::Facts` (RG-217-6). A fact a later story supplies reads **not raised** when absent. |
| row | One `VerbRow` (RG-217-3), an element of `actions` or `other_actions`. |
| dry run | `Chantier::apply(&PilotEvent, &Call)` on `&self` with a payload that cannot match a recorded event key (RG-217-19). |
| pinned timeline | Test convention: `T(i) = 1_768_480_000_000 + 60_000 * i` ms is the time of history entry `i` (1-based); `NOW = 1_768_485_900_000` (the loader's constant). |

## Decisions the specs rest on

| Id | Decision used below |
|---|---|
| SD-1 | `view.rs` is one pure function `view(&Facts) -> View` plus `raised(&Facts) -> Vec<&'static str>`; no store, no clock, no forge. The wiring collects the facts once per item and calls it from `show` and `list` (RG-217-26). |
| SD-2 | Wire shape: `blocking {condition, owner, since?, until?, detail}`, `last_transition {rev, kind, phase, by, at}`, `attempt`, `actions`/`other_actions` of `VerbRow` (RG-217-1..5). PD-1, PD-2, PD-5, PD-6. |
| SD-3 | The served `actions` are the dry-run set (RA-C1). Where 04 §6 lists fewer verbs ("usual case"), the dry run wins (PD-7). |
| SD-4 | A live item with no condition raised has **no** `blocking` (never an invented "unblocked"). |

---

## A. Wire shape

**RG-217-1 `blocking`** (AC-1, AC-8, RA-C1, Q4; PD-2, PD-5, PD-6, PD-9)
- Optional property of `show` and of each `list` row. An object with exactly:

| Property | Type | Required | Rule |
|---|---|---|---|
| `condition` | string | yes | one id of `CONDITIONS` (RG-217-6) |
| `owner` | string | yes | RG-217-11 |
| `since` | integer, ms | no | RG-217-12; **absent** when no fact holds a time (never `0`, never a guess) |
| `until` | integer, ms | no | only on `limit_until`: the provider's lift time (RG-217-13); absent otherwise |
| `detail` | list of string | yes | the other raised conditions, **bare ids** only, in the order of `CONDITIONS`, no duplicate, without the leading one; `[]` when none |

- `blocking` is absent when no condition is raised (SD-4).
- Given at-10 `code` in progress, `s-7` live, nothing else / `blocking = {"condition":"working","detail":[],"owner":"session s-7","since":1768480425000}`. Given nothing raised (all phases validated, PR open) / the key `blocking` is not in the object.
- Invalid: `detail: ["rejection_outstanding:d-subsets"]` (an id with a parameter) is a violation (the consumers match bare ids, CN-4); `detail` containing the leading id is a violation; `since: 0` is a violation.
- Wrong case: serving `since` `0` when no time is known fails the golden row `merged_outside` (RG-217-31).

**RG-217-2 `last_transition` and `attempt`** (AC-7, RA-C1, Q4)
- `last_transition`: optional object `{rev: integer, kind: string, phase: string, by: string, at: integer ms}`, all five required inside it: the **last history entry** (`kind`, `phase`, `by`, `at` as stored; `rev` = `history.len()`, the `rev` a pilot write must send, RG-208-3, so it always equals `expects.rev` of a W row). Absent when the history is empty (a pre-S-A1 record; no null).
- `attempt`: the integer `show` already serves (`Chantier::attempt()`, `0` when no phase is current), identical on `list` rows. No new computation.
- Given F-STORE `s4` at-10 at pinned times (history `created, submitted, validated, submitted, validated, submitted, validated`, rev 7) / `last_transition = {"at":1768480420000,"by":"pilot","kind":"validated","phase":"skeleton","rev":7}`, `attempt 7`. Given the item then `resume`d at rev 7 / `last_transition.kind "resumed"`, `rev 8`, `attempt 8`. Given an item ended through `finish(OutsideCycle)` / the last entry is `ended` (after `cycle_bypassed`), `rev` grew by 2. Given an empty history / `last_transition` absent, `attempt 0`.
- Wrong case: `last_transition.rev` read from the entry's `attempt` field instead of the history length fails the resume row (`rev 8`, attempt 8 are equal there, so the test also checks a `submitted` entry: rev 6, attempt 5).

**RG-217-3 `VerbRow`: one row type for `actions` and `other_actions`** (AC-8, A-X1, Q2; PD-1, PD-10)
- Defined once in `view.rs` and in one catalogue schema helper; the same type is the row of `session.list`'s `other_actions` (ST-216 RG-216-25) once S-A2 adopts it (PD-10). An object with exactly these properties, all required except `expects` members:

| Property | Type | Rule |
|---|---|---|
| `action` | string | stable verb id (RG-217-19, 23): W: `validate`, `resume`, `resume_extend_cap`, `back-<q>`, `reopen-<q>`, `amend`, `rebind`, `end`, `abandon`; other: `stop`, `declare_lost`, `declare_ended`, `reconcile_now`, `resume`, `settle_release`, `settle_keep` |
| `label` | string | plain text. W `validate`, `resume`, `back-<q>`: the labels `Chantier::decision()` already builds (`Validate`, `Resume`, `Send back to <q>`), reused through the one `option_label` (RG-217-38), not re-typed. Others: `Resume with a higher cap`, `Reopen <q>`, `Amend the phases`, `Rebind to the current PR`, `End`, `Abandon`, `Reconcile now`, `Stop <id>`, `Declare <id> lost`, `Declare <id> ended` (`Stop`, `Declare lost`, `Declare ended` with no named session, RG-217-23), `Settle: release`, `Settle: keep` |
| `name` | string | the engine action to call: `agents.chantier.decide` (validate, resume, resume_extend_cap, back-<q>), `.reopen`, `.amend`, `.rebind`, `.end`, `.abandon`, `.settle` (both settle rows), `agents.reconcile`, `agents.session.stop`, `agents.session.declare-lost`, `agents.session.declare-ended` |
| `option` | string | the `option` input of `agents.chantier.decide` when `name` is `decide`, else `""` |
| `enabled` | bool | always `true` in `actions`; per RG-217-23 in `other_actions` |
| `reason` | string | `""` when enabled; a closed id when not (RG-217-23) |
| `takes_note` | bool | `true` for `resume`, `resume_extend_cap`, `back-<q>` only (`decide` refuses a note on `validate`; `reopen` has no `note` input) |
| `confirm` | bool | the pilot must confirm before C sends: `true` for `abandon`, `end`, `declare_lost`, `declare_ended`, `settle_release`, `settle_keep`; else `false` |
| `expects` | object | the values the call must carry that only A knows; members, all **optional**, none else: `chantier` (string), `id` (string, a session), `phase` (string), `rev` (integer), `digest` (string), `confirm` (bool, the literal input `confirm: true` of the `declare-*` actions), `extend_cap` (string `"true"`, mirroring the text input of `decide`), `answer` (string `release` or `keep`, the `answer` input of `settle`, DA-F10): eight members |

- **Call recipe.** The call is `name` with input = every member of `expects` as given, plus `option` when non-empty, plus what only C holds: `project` (scope) and the note of a verb with `takes_note`, `cites`, `cycle`, `size`, `head`, the phases of `amend`, and `sheet_digest` (the `show.sheet_digest` the pilot read: **required** by `decide` with `validate` of the `sheet` phase, a different one is refused `gesture_changed`; the conformance property lists it in the caller-supplied set of `validate`, DA-F25). The other inputs of each action are typed by the catalogue descriptor of `name`; the row does not repeat them (no free-form `input` object: not expressible in the catalogue).
- Rows: `validate` at at-12 / `{"action":"validate","confirm":false,"enabled":true,"expects":{"chantier":"at-12","digest":"<64 hex>","rev":2},"label":"Validate","name":"agents.chantier.decide","option":"validate","reason":"","takes_note":false}`. `reopen-code` / `name agents.chantier.reopen`, `option ""`, `expects {"chantier":"at-10","phase":"code","rev":7}`. `declare_lost` of `s-7` / `name agents.session.declare-lost`, `confirm true`, `expects {"confirm":true,"id":"s-7"}`.
- Property (generic): for every row of every golden situation and every generated situation, the input built by the call recipe from `option` + `expects` (plus a fixed `project`) **conforms** to the input schema of the descriptor named by `name` (`anvil_core::conforms`, missing required inputs listed as the caller-supplied set of that verb). A member typed differently from the input it mirrors (`extend_cap` as a bool) fails it.
- Wrong case: `extend_cap` served as `true` (bool) fails the property for `resume_extend_cap`; `takes_note: true` on `validate` fails the `takes_note` table.

**RG-217-4 Catalogue conformance and absence** (AC-8, `catalog.rs`; PD-6)
- The descriptors of `show` and `list` declare `blocking`, `last_transition`, `actions`, `other_actions` as **optional** properties, with the nested objects of RG-217-1, 2, 3 and a description per property (`check_props`: snake-case names, non-empty descriptions, no duplicates). `anvil_core::check_catalog` accepts them (a test builds the catalogue and calls the checker); the outputs of every golden sample `conforms` to the declared output schema.
- Served as **absent**, never `null`: `blocking` (nothing raised), `last_transition` (empty history), `since`, `until`, `expects` members that do not apply, and on `list` every view field of a row that is `unreadable`, and of a `no cycle` `show`. `detail`, `actions`, `other_actions` are present lists (possibly `[]`) whenever the item has a view.
- Given a `list` row whose record does not decode (`current: "unreadable"`) / no `blocking`, `actions`, `last_transition` keys. Given a `no cycle` show / the same.
- Wrong case: a `Value` carrying `"since": null` cannot be built (no `Null`); a test that plants an empty string for an unknown time (`since: ""`) fails the type check (integer).

**RG-217-5 Order of lists** (AC-8)
- `actions`: the fixed order of RG-217-19. `other_actions`: the fixed order of RG-217-23. `detail`: the order of `CONDITIONS`. Two calls on the same facts return byte-identical canonical JSON.
- Wrong case: building `actions` from a `HashSet` fails the literal-order assertions of T-4; two calls in one process can agree by chance, so the byte-identity of two calls is a regression check, never the detector [DA-F22].

---

## B. The pure function: facts, conditions, priority

**RG-217-6 `Facts`, the condition list and "absent = not raised"** (AC-2, Q4, 05 S-A3)
- `CONDITIONS: [&str; 20]` is **one constant**, in the order of RA-W2: `ended`, `merged_outside`, `rejection_outstanding`, `rejection_unknown`, `pr_patch_changed`, `waiting_pilot`, `session_lost`, `launch_refused`, `launch_pending`, `no_live_session`, `observation_unavailable`, `limit_until`, `request_open`, `delivery_failed`, `prerequisite_open`, `prerequisite_abandoned`, `prerequisite_not_started`, `law_changed_since_plan`, `working` (PD-3: the three end variants are one id).
- `Facts` (a plain struct, built by the wiring, no I/O inside `view`):

| Field | Type | Absent value (not raised) | Supplied by |
|---|---|---|---|
| `now` | u64 ms | (required) | clock |
| `rec` | `&Chantier` | (required) | store |
| `records` | `&[RecordFact]`, **every** record of the item and of its project scope (RG-217-36), `Released` included, any attempt: `{id, attempt: Option<u32>, life: Reserved \| Running \| Ended \| Lost \| Released, started_at, lost_since, observation_since: Option<u64>, has_ref: bool, adopted: bool}`; no `ended_at` (S-A2 stores none, DA-F09); `has_ref` and `adopted` feed S-A2's per-record guard (RG-217-37 A1, DA-F02) | `[]` | S-A2 (RG-216-1, 3, 17, 24) |
| `refusal` | `Option<RefusalFact {id, transient: bool, at, not_before: Option<u64>}>`, already valid for the current attempt (RG-216-6) | `None` | S-A2 |
| `pr` | `PrState = NoReview \| Open \| Merged \| Unreadable` | `NoReview` | S-A2 snapshot (RG-216-27) |
| `patch_changed` | `Option<{since: Option<u64>}>` | `None` | S-A1 head compare (later wiring) |
| `rejections` | `Rejections = Absent \| Unknown{since} \| Known{ids: Vec<String>, since}` | `Absent` | B.3 / S-A6 |
| `limit` | `Option<{until: u64, since: Option<u64>}>` | `None` | stored limit fact |
| `request_open`, `delivery_failed` | `Option<{since: Option<u64>}>` | `None` | S-A6 |
| `prerequisites` | `Vec<{story: String, kind: Open \| Abandoned \| NotStarted}>` | `[]` | the **stored** `story_blocked` refusal: its `cause` (`prerequisite_*`) and dependency id (RG-217-37 A2); never an epic read per row (DA-F06) |
| `law_changed_since_plan` | `bool` | `false` | S-A5 PR 2 |
| `question_open` | `bool` | `false` | the stored `question` item is `Active`, read as `settle` reads it (DA-F10) |
| `digest` | `&str`, the digest `show` serves | `""` | RG-217-24 |

- `Facts::later_absent(rec, records, now, ..)` builds a `Facts` with every "later story" field at its absent value; the production wiring of this PR uses it for the fields marked later (RG-217-16), so a fact nobody supplies cannot be raised by accident.
- Completeness (generic): a pure test holds a table `ROWS: [(condition id, facts builder, leading id)]` and asserts `ROWS` ids == `CONDITIONS` as sets, and that the builder of each row raises **its id** in `raised()`. Adding an id to `CONDITIONS` without a row is red; a row for an id not in `CONDITIONS` is red.
- Absent-fact test: base situation `S0` = at-10 `code` in progress with a live holder (`working`). For each of the six later facts (`rejections` Known, `rejections` Unknown, `patch_changed`, `request_open`, `delivery_failed`, `law_changed_since_plan`), `raised(S0 + fact) \ raised(S0)` is exactly the one id of that fact, and `raised(S0)` is unchanged by leaving every later field absent. Given `S0` / `raised = ["working"]`.
- Wrong case: a fact modelled as `bool` defaulting to `true`, or a `Facts` with no default for a later field (a compile error that forces each story to edit every call), fails the absent-fact test or the constructor.

**RG-217-7 The conditions table: raised when, owner, since** (AC-1, RA-W2, 04 §6)
- A condition is evaluated on every call. Priority is the row order. On a **final** item (`rec.end != None`) only `ended` is raised and `detail` is `[]` (reading of RA-W2: every other condition is defined for a live item, INV-A6; XR-19's "or when the item ends" is then moot; PD-3). "Live" below = `rec.end == None`. `cur` = current phase (first not validated), `att` = `rec.attempt()`, `holder` = the record whose `attempt == att`, any lifecycle **including `Released`** (at most one, INV-A1; S-A2's `owed` counts released records, RG-216-3, DA-F07), `owed` = `cur` is `in_progress` and no `holder`.

| # | Condition | Raised when (live item unless stated) | Owner | `since` |
|---|---|---|---|---|
| 1 | `ended` | `rec.end != None` (variants `ended`, `outside_cycle`, `abandoned`: `show.end`) | `""` | `at` of the last entry |
| 2 | `merged_outside` | `pr == Merged` | `pilot` | absent (the snapshot holds no time) |
| 3 | `rejection_outstanding` | `rejections` is `Known` with at least one id | `pilot` | `since` of the fact |
| 4 | `rejection_unknown` | `rejections` is `Unknown` | `system` | `since` of the fact |
| 5 | `pr_patch_changed` | `patch_changed` is `Some` | `pilot` | `since` of the fact |
| 6 | `waiting_pilot` | `cur` is `to_validate` | `pilot` | `at` of the latest `submitted` entry of `cur`, else of the last entry |
| 7 | `session_lost` | any record is `Lost` (any attempt: it counts toward the cap, RG-216-1) | `pilot` | smallest `lost_since` among the `Lost` records |
| 8 | `launch_refused` | `refusal` is `Some` and `cur` is `in_progress` | by class (RG-217-14) | `refusal.at` |
| 9 | `launch_pending` | `owed` and `refusal` is `None` | `system` | `at` of entry number `att` (the one that opened the attempt) |
| 10 | `no_live_session` | `cur` in progress, `holder` exists and is `Ended` or `Released` | `pilot` | **absent** (S-A2 stores no `ended_at`; DA-F09) |
| 11 | `observation_unavailable` | some record is `Running` with `observation_since` `Some` | `system` | smallest `observation_since` among them |
| 12 | `limit_until` | `limit` is `Some(until)` and `now < until` | `provider` | `since` of the fact (RG-217-13) |
| 13 | `request_open` | `request_open` is `Some` | `pilot` | `since` of the fact |
| 14 | `delivery_failed` | `delivery_failed` is `Some` | `pilot` | `since` of the fact |
| 15 | `prerequisite_open` | a prerequisite of kind `Open` | `story <id>` (smallest id) | absent |
| 16 | `prerequisite_abandoned` | a prerequisite of kind `Abandoned` | `pilot` | absent |
| 17 | `prerequisite_not_started` | a prerequisite of kind `NotStarted` | `pilot` | absent |
| 18 | `law_changed_since_plan` | `law_changed_since_plan` | `pilot` | absent |
| 19 | `working` | `cur` in progress, `holder` exists and is `Reserved` or `Running` | `session <holder id>` | `started_at` of the holder if known, else `at` of entry `att` |

- A `Released` holder is not live and not owed: `owed` is `None` (no launch), so the item reads `no_live_session` (row 10) and the pilot can `resume`; it never reads `launch_pending` for an attempt nothing will launch [DA-F07].
- `Reserved` counts as live (`working`): INV-A6 leaves no gap and a reserved record holds the attempt (RG-216-1, `live` = Reserved and Running). A `Lost` record never makes `working`; a `Lost` holder raises 7 and not 10.
- Table of one row per condition (pure, each its own assertion, facts injected for later stories). Given the situation of the row / the condition is in `raised()`; with the rows above it in the table, it leads. Examples: `cur to_validate` / `waiting_pilot`, owner `pilot`; `limit {until: NOW+1}` / raised, `limit {until: NOW}` / **not** raised (boundary); `refusal` with `cur to_validate` / not raised (a refusal is valid only while `cur` is in progress); `records [Ended@7]`, `att 7` / `no_live_session`; `records [Ended@3]`, `att 7` / not 10 (an older attempt holds nothing: `launch_pending`).
- Counterexamples: raising `no_live_session` when a `Lost` holder exists (it is `session_lost`); raising `working` for an `Ended` holder; raising `launch_pending` while a stored refusal is valid (it is `launch_refused`).

**RG-217-8 Leading condition and `detail`** (AC-1, RA-W2)
- `view` computes `raised(facts)` in the order of `CONDITIONS`, removes the **skipped** ones (RG-217-9), and the first remaining id leads. `detail` = every other raised id (skipped ones included), in the order of `CONDITIONS`. The function never short-circuits: `raised()` is the full list.
- Tie table (pure, literal): (a) `rejection_outstanding` + `session_lost` / leads `rejection_outstanding`, `detail ["session_lost"]`. (b) `merged_outside` + `waiting_pilot` + `observation_unavailable` / leads `merged_outside`, `detail ["waiting_pilot","observation_unavailable"]`. (c) `session_lost` (an older attempt's record) + owed launch with `refusal None` / leads `session_lost`, `detail ["launch_pending"]`; the same with a stored terminal `session_lost` refusal (RG-216-16) / leads `session_lost`, `detail ["launch_refused"]` (`launch_pending` needs `refusal == None`). (d) `no_live_session` + `limit_until` / leads `no_live_session`, `detail ["limit_until"]` (RA-W2 order). (e) `limit_until` + `working` / leads `limit_until`, `detail ["working"]`. (f) `launch_refused` (stored `story_blocked`) + `prerequisite_open` / leads `launch_refused`, `detail ["prerequisite_open"]`. (g) final item with `merged_outside`, `session_lost` facts / `ended`, `detail []`.
- Property: for generated facts, `detail` is sorted by `CONDITIONS` index, has no duplicate, does not contain `blocking.condition`, and `{condition} ∪ detail == raised(facts)`.
- Wrong case: sorting `detail` alphabetically fails tie (b).

**RG-217-9 XR-19: a rejection under correction does not lead** (AC-3, RA-W2, RA-T8, S4 steps 4 and 7)
- `cited(rec)`: the set of decision ids `d` over the `cites` of **entry number `att`** (the history entry that opened the current attempt) whose target is a decision citation `{pr, decision: d, review_revision}`. Line citations name no decision and add nothing.
- `rejection_outstanding` is **skipped** (stays in `detail`, does not lead) iff all hold: it is raised; every id of `Known.ids` is in `cited(rec)`; `cur` is `in_progress`; and the attempt has a live holder (`working` raised) or an owed launch (`launch_pending` or `launch_refused` raised). It leads again when: `cur` is `to_validate`; or the holder is `Lost` or `Ended` (`session_lost`, `no_live_session` raised); or any outstanding id is **not** cited (the match is on the id as `outstanding_rejections(pr)` reports it, so a decision gone stale still matches); or the item is final (it is then `ended`, RG-217-7).
- Rows (pure, literal): (a) attempt 8 opened by `resumed` citing `d-subsets`; `Known [d-subsets]`; `s-11` Running holder / leads `working`, owner `session s-11`, `detail ["rejection_outstanding"]` (S4 step 4). (b) same, `H2` pushed, still `Known [d-subsets]`, `s-11` still Running / unchanged (S4 step 7). (c) same, then `s-11` submits (`cur to_validate`) / leads `rejection_outstanding`, owner `pilot` (S4 step 7). (d) same as (a) with `s-11` `Lost` / the skip no longer applies: leads `rejection_outstanding` (rank 3), owner `pilot`, `detail ["session_lost"]`. (e) same as (a) with the holder `Ended` / leads `rejection_outstanding`, `detail ["no_live_session"]`. (f) (a) plus a second outstanding id `d-other` not cited / leads `rejection_outstanding`. (g) attempt opened by `resumed` with a **line** citation only / leads `rejection_outstanding` (nothing cited). (h) the entry `att` is `validated`, no citation / not skipped. (i) owed launch, `refusal None`, cited / leads `launch_pending`, `detail ["rejection_outstanding"]`.
- Boundary: `Known.ids == []` is not raised (no rejection); `Known [d-a, d-b]` with only `d-a` cited is not skipped.
- Wrong case: skipping when **any** id is cited fails row (f); matching on `review_revision` fails row (b).

**RG-217-10 Final items** (AC-1, RA-W2, 04 §6 last row; PD-3)
- A final item: `blocking = {condition: "ended", owner: "", since: <at of the last entry>, detail: []}`; `show.end` (already served) carries the variant (`ended`, `outside_cycle`, `abandoned`). `actions` is `[]` (every W event is refused `chantier_ended`, `transition::cell(Final, _)`); `other_actions` is the always-five set (all disabled but `reconcile_now`, `resume` reason `work_item_final`) plus `settle_release` and `settle_keep` when `question_open` (RG-217-23, PD-12).
- Given at-10 ended at rev 12 / `blocking {"condition":"ended","detail":[],"owner":"","since":1768480720000}`, `actions []`. Given the item `abandoned` / same condition, `end "abandoned"`. Given `outside_cycle` / same, `end "outside_cycle"`, last entry `ended`.
- Wrong case: serving condition `outside_cycle` (instead of `ended` + `end`) fails the golden rows 21a..21c and would make ST-210's "ended asks nothing" rule raise an unknown-condition ask (CN-4).

**RG-217-11 Owner values** (AC-1, open question 3; PD-4)
- Closed set of owner strings: `pilot`, `system`, `provider`, `session <id>` (one space, the session id), `story <id>` (one space, the story id), and `""` for `ended` only. The `<id>` never contains a space (session and story ids are `[a-z0-9-]+`). No other value is served.
- Property: for generated facts, `blocking.owner` matches `^(pilot|system|provider|session [a-z0-9-]+|story [a-z0-9-]+)$` or is `""` with `condition == "ended"`.
- Wrong case: `session s-7` served as `Session s-7` or `session  s-7` fails the consumers' exact parse (ST-210 N-03) and the golden rows.

**RG-217-12 `since`** (AC-7, Q4 ii; PD-6)
- `since` is the time the condition began, taken only from the source of RG-217-7's last column, in ms. No source: the key is absent. Never `now`, never `0`.
- Given `merged_outside` (the snapshot holds no time) / no `since`. Given `waiting_pilot` with `submitted` at T(2) / `since 1768480120000`. Given `session_lost` with two `Lost` records `lost_since 500` and `300` / `since 300`. Given `working` with a holder that has no `started_at` and `att 7` / `since` = `at` of entry 7.
- Wrong case: `since: now` for a condition with no time fails the `merged_outside` row (the value would change from call to call, breaking the byte-equality of RG-217-5).

**RG-217-13 `limit_until`** (RA-W5, 04 §6 "Limit hit"; PD-7, PD-9)
- Raised while `now < until` (strict); `blocking.until = until` is served on this condition only. Owner `provider`. After `until` it is not raised and the item reads from its other conditions.
- Given `limit {until: 1768492800000}`, `now = NOW`, holder `Running` / leads `limit_until`, `until 1768492800000`, `detail ["working"]`. Given `now = until` / not raised, `working` leads, no `until` key.
- RA-W5 says `limit_until` is pilot-owned with `resume` among the actions; 04 §6 says provider-owned, "none before 14:00". This story follows 04 §6 for the owner and the dry run (RG-217-19) for the verbs: `resume` is listed whenever W accepts it, so a limit window with no live holder lists `resume` (PD-7, CN-9).
- Wrong case: `now <= until` (non-strict) fails the boundary row.

**RG-217-14 `launch_refused`: owner by class** (AC-1; 04 §6 rows 7..9; ST-216 RG-216-5)
- `owner = pilot` when `refusal.transient == false` (terminal ids: `escalation_exhausted`, `cycle_cap_reached`, `story_blocked`, `repo_not_trusted`, `permissions_not_accepted`, `quota_reserved`, `session_lost`, any other); `provider` when transient and `refusal.id == "quota_economy"`; `system` for every other transient id (`session_cap_reached`, `copy_failed`, `launch_failed`, `launcher_cannot_launch`, `launch_refused`). The id and class stay on `show.launch_refused` (ST-216 RG-216-6); `blocking` repeats neither.
- Rows (literal): `{copy_failed, transient}` / owner `system`; `{quota_economy, transient}` / `provider`; `{escalation_exhausted, terminal}` / `pilot`; `{repo_not_trusted, terminal}` / `pilot`; `{does_not_exist, terminal}` / `pilot`.
- Wrong case: owner `system` for a terminal refusal fails the `repo_not_trusted` row (C would show "retries automatically").

**RG-217-15 `merged_outside` from the PR snapshot** (AC-6, RA-W7, scenario 15, RG-216-27)
- The view reads `facts.pr`, never the forge. `PrState` has four values because `end_for` and the end flow distinguish them: `NoReview` (no locator), `Open` (open or closed unmerged), `Merged`, `Unreadable` (the read failed).
- `merged_outside` raised iff live and `pr == Merged`. `Unreadable` and `Open` and `NoReview` never raise it (RG-216-27: unreadable is never reported). `end` is listed iff `rec.end_for(snapshot)` is `Some`, where the snapshot maps `NoReview` to `None`, `Open` to `Some(false)`, `Merged` to `Some(true)`, and `Unreadable` to "not listed" (RG-217-22).
- Given at-10 with all phases validated, `pr Merged` / leads `merged_outside`, owner `pilot`, `actions` contains `end`. Given `pr Merged` with `code` in progress and `s-7` live / leads `merged_outside`, `detail ["working"]`, `actions` contains `end` (it would give `outside_cycle`). Given `pr Unreadable`, all validated / no `merged_outside`, no `end`. Given `pr Open`, all validated / no `end`.
- Wiring (scenario 15, sim PR snapshot, F-ATLAS patch identities): snapshot merged at the validated patch, item all validated / `show` leads `merged_outside`; the pilot's `end` sent with the row's `expects` gives `ended`. Merged at another patch / same condition; `end` gives `outside_cycle` (ST-208 RG-208-27, AB-14; the patch verdict is S-A1's, this story only lists `end`). Review `acme/app#33` with no PR snapshot readable / no condition, no `end`.
- One forge read per `show`; the cost of `list` is RG-217-29.
- Wrong case: raising `merged_outside` on `Unreadable` fails the row; listing `end` on `Open` with all phases validated fails the row.

**RG-217-16 Conditions whose facts arrive later** (AC-2; Q4 table)
- Each of these has its row (RG-217-7), its owner, its `since` rule and its tie test with the fact **injected by the test**; in production the field is at its absent value until the owner story supplies it (RG-217-6):

| Condition | Fact | Live in production after this PR? |
|---|---|---|
| `ended`, `merged_outside`, `waiting_pilot`, `session_lost`, `launch_refused`, `launch_pending`, `no_live_session`, `observation_unavailable`, `working` | S-A1 record, S-A2 records, refusal, snapshot | **yes** |
| `prerequisite_open`, `_abandoned`, `_not_started` | stored `story_blocked` refusal with `cause` and the dependency id (S-A2 amendment A2, RG-217-37) | yes, but only while that refusal is stored: they ride with `launch_refused` (tie (f)), never on a running item |
| `limit_until` | stored limit fact | yes if the wiring reads the stored `LimitFact`; else injected (plan) |
| `rejection_outstanding`, `rejection_unknown` | B.3 `outstanding_rejections(pr)` | no (S-A6 wires it; B.3 fixtures first) |
| `pr_patch_changed` | S-A1 patch identity vs the PR head | no (wired where the head is read) |
| `request_open`, `delivery_failed` | S-A6 delivery records | no |
| `law_changed_since_plan` | S-A5 PR 2 hashes | no |

- Given a production `show` after this PR with a B rejection on the forge / no `rejection_*` (not supplied); the contract says so (RG-217-33).
- Wrong case: a production wiring that fills `rejections` with `Known([])` as a placeholder passes silently; the test `later_facts_are_absent_in_production_wiring` plants a rejection in the sim and asserts it is not read.

**RG-217-17 INV-A6** (AC-5, `@Invariant`)
- For a live item whose current phase is `in_progress`, exactly one of the four cases holds, each with its condition raised; none is "nothing":

| Case (records of the **current attempt**) | Condition raised |
|---|---|
| no record holds it | `launch_pending` (no stored refusal) or `launch_refused` (valid refusal) |
| the holder is `Reserved` or `Running` | `working` |
| the holder is `Lost` | `session_lost` |
| the holder is `Ended` or `Released` | `no_live_session` |

- Property (generic, over `transition::all()` and the record shapes): generate a work item by applying generated pilot events through `Chantier::apply` (including `amend`, non-pilot phases, `launch_exists`, `resume`, `back-<q>`, `reopen-<q>`), then generate records (0 or 1 holder in each of the four lifecycles, plus records of other attempts) and a refusal or none. When `at_of(rec) == InProgress`: `blocking` is `Some`; exactly one of `{launch_pending or launch_refused, working, no_live_session}` plus the holder's `session_lost` case is the one the oracle (a direct `match` on the generated holder, written in the test, not calling `raised`) names; the conditions of the other cases are **not** raised (except `session_lost`, which an older `Lost` record may also raise: the oracle adds it).
- **Generator [DA-F14]** (stated here, not left to the coder): records are drawn with 0 or 1 holder of the current attempt in each of the five lifecycles plus records of other attempts; a `refusal` is drawn only when **no** record holds the current attempt (S-A2's `valid_for` returns `None` otherwise, RG-216-6), and the stored `session_lost` refusal only when a `Lost` record exists. Cross-check (property): `launch_pending` or `launch_refused` is raised iff `reconcile::owed(rec, holders)` is `Some` (DA-F07).
- Boundary: `rec.attempt() == 0` cannot occur with an in-progress phase; a record with `attempt None` (pre-S-A1) holds nothing, so the item reads `launch_pending` (RG-216-24, `fenced true`).
- Wrong case: mapping a `Reserved` holder to `launch_pending` fails the property; so does dropping the `Ended` case.

**RG-217-18 Final-item and all-validated corners** (AC-1, SD-4)
- A live item with every phase validated and no condition raised (PR open, nothing else) has no `blocking`; its `actions` are what the dry run accepts (reopen of each phase, `amend`, `abandon`; `end` only per RG-217-22). A live item whose phase is `to_validate` always has `waiting_pilot` at least.
- Given at-10 all validated, `pr Open`, no facts / no `blocking` key, `actions` `["reopen-sheet","reopen-da","reopen-skeleton","reopen-code","reopen-review","amend","abandon"]`.

---

## C. The allowed actions

**RG-217-19 `actions` = the W events the dry run accepts** (AC-4, RA-C1, SD-3; PD-1, PD-7)
- Candidate events, in this order, each tried with `Chantier::apply(&PilotEvent, &Call)` on `&rec` (pure, no copy of the table): `validate`; `resume`; `resume_extend_cap`; `back-<q>` for each phase `q` in phase order; `reopen-<q>` for each phase in phase order; `amend`; `rebind`; `end`; `abandon`. A row is listed iff the dry run returns `Ok(Applied::Step(_))` **and** the verb's wiring-level fact allows it (below); `amend` is the one candidate decided by the table cell alone (below).
- `Call`: `actor Pilot`, `rev = rec.rev()`, `now = facts.now`, `lazy_digest = facts.digest`, and a `payload` that is not 64-hex (`"dry-run"`), so no event key in the history can match and a `Replay` is never returned. `Applied::Replay` is treated as "not listed" (one `continue` arm and a one-line comment in `view.rs`; not a property, it holds by construction, DA-F22).
- Verb guards beyond `apply`, all from `Facts`, none invented:
  - `validate`: `facts.digest` is 64 lowercase hex (S-A1 requires it); the row's `expects.digest` = `facts.digest` (no `sheet_ready` field: it had no producer, DA-F19).
  - `resume`, `resume_extend_cap`, `back-<q>`: `resume`'s `idle` comes from S-A2's pure `resume_sessions(records)` (RG-216-23), the same function `decide` uses; `back-<q>` is `PilotEvent::Reopen {back: true}`. `resume_extend_cap` is listed iff `resume` is listed and `refusal.id` is `escalation_exhausted` or `cycle_cap_reached` (RA-W5), with `expects.extend_cap "true"`.
  - `amend`: listed iff `transition::cell(at_of(rec), Amend)` is `Ok`: its remaining guard depends on the phases the pilot sends, not on state. It is the one candidate that does **not** go through `apply`: `Chantier::amend(&[])` refuses with `invalid` when no phase is validated (`kept == 0`), so a dry run would never list it on a fresh sheet [DA-F04]. Tests: `at-12` sheet `to_validate` (kept 0) lists `amend`; `at-10` `code` (kept 3) lists it.
  - `rebind`: listed iff `cell(.., Rebind)` is `Ok` and `patch_changed` is `Some` (S-A1 RG-208-42: the PR patch differs from the validated one).
  - `end`: RG-217-22. `abandon`: the dry run only.
- `expects` of a W row: `{chantier: <name>, rev: rec.rev()}`; `phase` on `reopen-<q>`; `digest` on `validate`; `extend_cap` on `resume_extend_cap`. `option` per RG-217-3.
- Per-situation lists (literal, pure): at-10 `code` `in_progress`, holder `Running` / `["reopen-sheet","reopen-da","reopen-skeleton","reopen-code","amend","abandon"]`. Same, no record / `["resume", ...those]`. Same, holder `Lost` / without `resume`. at-12 `sheet` `to_validate` / `["validate","resume","reopen-sheet","amend","abandon"]` (no `back-q`: no phase before the sheet). at-10 `code` `to_validate` / `["validate","resume","back-sheet","back-da","back-skeleton","reopen-sheet","reopen-da","reopen-skeleton","reopen-code","amend","abandon"]`. Final item / `[]`.
- Boundary and invalid: `reopen-review` on at-10 with `review` never reached (`closed`) is **not** listed; `validate` with `facts.digest == ""` is not listed; `back-code` on the `code` phase itself is not listed.
- Wrong case: a hand-written list of verbs per `State` (the thing RA-C1 forbids) passes the literal rows above but fails RG-217-20, which compares with the table.

**RG-217-20 RA-C1/RA-C2 property: listed = accepted, unlisted = refused** (AC-4, `@Invariant`)
- Generic, over the whole W table and the condition list: the test iterates `transition::all()` (4 rows x 10 kinds) and a `KIND_TO_ROWS` map from `Kind` to the `action` ids of RG-217-19 (`Submit` and `Launch` are `NOT_OFFERED`: session and system events). **Completeness:** every `Kind` of `transition::all()` is in `KIND_TO_ROWS` or `NOT_OFFERED`; a new `Kind` or a new row id with neither is red, so the property holds for rows added later with no edit.
- **Two layers, one refusal id per layer [DA-F03].** `Chantier::apply` knows the table cell, `rev` and the digest it is given, nothing else: `End` is accepted on any PR (the forge check is `ended_state`, wiring), `validate` is refused only by `check_digest`, `rebind` has no `patch_changed` check. So:
  - *Pure (T-6)*: for generated records, records, refusals and facts, and for **every** candidate `(kind, phase)`: `listed == (cell(at_of(rec), kind) == Ok) && guard(kind, facts)`, where `guard` is RG-217-19 restated **in the test** as literals (an independent oracle, not a call to `view`) and `listed` is membership in `view(facts).actions`. A listed row is accepted by `Chantier::apply` with the generated `rev`. A candidate unlisted by the **cell** is refused by `apply` with the cell's id. A candidate unlisted by a **guard** (empty digest, `end` on `Open`, `rebind` without `patch_changed`) is asserted only as unlisted: `apply` accepting it is expected and not asserted.
  - *Wiring (T-8b)*: guard-layer refusals through the real actions, id as a literal in each test: `agents.chantier.end` with `pr Open` is refused `chantier_not_ended`; `decide` validate with an empty or a wrong digest is refused (`input_invalid` / `gesture_changed`, the id read from `decide` at skeleton time); `rebind` without a patch change is refused by S-A1 PR 2's action (id read there).
- Given `(InProgress, Validate)` / unlisted and refused `phase_transition_refused`. Given `(Final, Reopen)` / unlisted, refused `chantier_ended`. Given `(AllValidated, Rebind)` with `patch_changed None` / unlisted although the cell is `Ok` (the guard fact explains it; the refusal is the wiring layer's, S-A1 PR 2).
- Wrong case: dropping `Rebind` from `KIND_TO_ROWS` fails the completeness test; listing `end` on `pr Open` fails the oracle.

**RG-217-21 RA-C2 wiring: one test per named external fact** (AC-4)
- A listed row, sent with its `expects` and its call recipe, is accepted when nothing changed (negative control, one per fact). When the named fact changes **after the read** it is refused or its launch is refused **with that fact's id**, never accepted silently:

| Fact | Setup after the `show` read | Listed verb | Expected |
|---|---|---|---|
| presence | the pilot route has no presence | any `pilot` verb | refused with the route's presence refusal (the refusal `routes::presence_refusal` returns, `crates/cli/src/serve/routes.rs` l.440 with the window gate in `presence.rs` where the id is `presence_required`; the test literal is that id, checked against the route at skeleton time, DA-F25); nothing written |
| session cap | another session fills the cap | `resume` | transition accepted, `show` then leads `launch_refused` with `session_cap_reached` |
| quota | the router turns `quota_economy` / `quota_reserved` | `resume` | accepted, `launch_refused` with that id |
| limit time | a limit window opens | `resume` | accepted, `launch_refused` with the limit gate's id (named from the gate at planning) |
| liveness | a launch lands and a holder is `Running` | `resume` | refused `phase_transition_refused`; `rev` and history unchanged |
| `rev` | a second tab grew `rev` | any W row | refused `rev_stale` (ST-208 RG-208-7) |

- Wrong case: a wiring that answers "accepted" to the cap case without storing the refusal fails the second row.

**RG-217-22 `end`** (AC-6, RA-W7, RG-216-27)
- `end` is listed iff `rec.end_for(snapshot)` is `Some` for the snapshot of RG-217-15 and the dry run `PilotEvent::End {end}` is accepted. `Unreadable`: not listed. Its row: `name agents.chantier.end`, `confirm true`, `expects {chantier, rev}`.
- Given all validated, `pr NoReview` / listed (ends as `ended`). Given all validated, `Open` / not listed. Given a phase left, `Merged` / listed. Given a phase left, `NoReview` / not listed. Given final / not listed.
- Wrong case: listing `end` whenever `merged_outside` is raised but not for `NoReview` with all validated fails row 1.

**RG-217-23 `other_actions`: the five entries of the named session, always** (AC-8, RA-C1; PD-10, PD-11, PD-12; amended DA-F01, F02, F10)
- **Always five, in S-A2's order (PD-12, DA-F01).** Every item that has a view (live or final, `actions` empty or not) serves `other_actions` = `stop`, `declare_lost`, `declare_ended`, `reconcile_now`, `resume`, the set and order of ST-216 RG-216-25 and ST-211 WK-23 / F-03 (`verbsOf` = `actions` then `other_actions`; ST-210 N-69 reads the same five). The **named session** `ns` is the holder of the current attempt (any lifecycle but `Released`); else the highest-id record in `Reserved | Running | Lost`; else none. `stop`, `declare_lost`, `declare_ended` are **S-A2's pure per-record function `session_verbs`** (RG-217-37 A1) applied to `ns`, never re-derived here: `enabled`, `reason` and the rules are ST-216's table (`stop` needs a session reference; `declare_ended` is also enabled for a `Running` record with no reference, ST-216 DA-8), labels `Stop <id>`, `Declare <id> lost`, `Declare <id> ended`. With `ns` none: `stop` and `declare_lost` disabled `not_running`, `declare_ended` disabled `not_lost`, labels `Stop`, `Declare lost`, `Declare ended`, `expects` without `id`. `reconcile_now`: always enabled, `name agents.reconcile`, `expects {chantier}`. `resume` mirrors `actions` (RG-217-25): enabled iff `resume` is in `actions`, else disabled with S-A2's `resume_guard` reason (`no_work_item`, `work_item_final`, `session_live`, `session_lost`, `phase_not_resumable`); `name agents.chantier.decide`, `option resume`, `takes_note true`, `expects {chantier, rev}`. An enabled `resume` is in both lists; consumers keep the first (ST-211 WK-23 dedup).
- **Two extra rows, final item with an open question only [DA-F10].** A final item whose stored `question` item is `Active` appends `settle_release` then `settle_keep` after the five: `name agents.chantier.settle`, `confirm true`, `expects {chantier, answer}` (`answer` `release` / `keep`, the question's two options as `settle` takes them), enabled. This is the one departure from "always five" (PD-12 asks the pilot to confirm it). `question_open` is read as `settle` reads it, so a stale `question` id gives no row.
- Rows (`ns` shown): `s-7` `Running` holder, readable / `[stop s-7✓, declare_lost s-7✗ observation_available, declare_ended s-7✗ not_lost, reconcile_now✓, resume✗ session_live]`. `s-7` `Lost` holder / `[stop✗ not_running, declare_lost✗ not_running, declare_ended✓, reconcile_now✓, resume✗ session_lost]`. `Running`, `observation_since` set / `declare_lost✓`. `s-7` `Ended` holder, `code` in progress / `[stop✗ not_running, declare_lost✗ not_running, declare_ended✗ not_lost, reconcile_now✓, resume✓]`. No record / `ns` none: `[stop✗ not_running, declare_lost✗ not_running, declare_ended✗ not_lost, reconcile_now✓, resume✓]` (`resume` per `actions`). Final item / the five, `resume✗ work_item_final`. Final item with an open question / the five, then `[settle_release✓, settle_keep✓]`.
- Not served (closed): B's re-review and "answer yourself", "open ST-12", "open transcript": they are B's and C's links, not engine actions (ST-216 DA-20); the contract says so.
- Property (T-5, T-8b): for generated records, each per-record row of the item equals the row `session.list` serves for `ns` (the same function, so a drift is red). Wrong case: a guard written in `view.rs` that differs from `session_verbs` fails it; dropping `resume` or `reconcile_now` on a final item fails the always-five test.

**RG-217-24 `expects.digest` and `list`/`show` agreement** (AC-10, RG-208-8)
- `facts.digest` is the digest `show` serves, from **one** helper `digest_for` (`digest_of(&rec, docs_of(&rec, &sheet))`) used by `show` and `list`. For an entry that stores a digest, or when there is no sheet view (no matching session record, no copy: `SheetView::default()`), `digest_of` does not need the sheet, so both actions agree at no cost. Only an old `sheet` entry with an **empty** stored digest depends on the sheet view. For exactly those rows (live, current phase `sheet`, last submitted entry `sheet`, empty stored digest), `list` builds the sheet view as `show` does, **from the records slice it already read** (no second `recs()` read) plus one `repo.head` and one blob read, no forge read; `list_chantiers` therefore becomes a method of `Agents` (it needs `self.repo`) and `sheet_view` takes the records slice [DA-F13].
- Given an entry with a stored digest / equal with and without the sheet read. Given F-STORE `s1` at-12 (the loader's entry has no digest and no matching record) / equal, no git read. Given an old `sheet` entry with an empty stored digest, a session record whose `id` is the submitter with `copy` set, and a real git copy holding `.ctdd/stories/<story>/01_story.md` / `list` and `show` give the same `expects.digest` (fails on today's `list`); the fixture (a temp git repo with one commit and that record) is built in `support/view_samples.rs`, reusing the S-A1 sheet-view test helper the plan names at T-1.
- Wrong case: `list` keeping `digest_of(&c, "")` fails the old-entry row; reading the sheet for every row (not only the old entries) fails the `repo.head` count of the counting wrapper (T-8a).

**RG-217-25 `resume` mirrors the session row** (AC-4; ST-216 RG-216-25)
- For generated records, `resume ∈ view.actions` iff the `resume` entry of S-A2's session-row `other_actions` is `enabled` for a session of that item. Both call the same pure guard (`resume_sessions`); a row that differs is red.
- Given a `Lost` record / both say no (`session_lost`). Given an `Ended` holder / both say yes.
- Wrong case: the view re-deriving "idle" from `Running` only fails the `Lost` row.

---

## D. `show` and `list`

**RG-217-26 One function, one fact collection per item** (AC-10, SD-1)
- `show` and each `list` row call `view(&facts)` with `facts` collected once per item. `blocking`, `last_transition`, `attempt`, `actions`, `other_actions` of a row are **equal** (as canonical JSON) to those of `show` for the same item and instant.
- `list` reads the session records **once per call** (not per item), grouped by `(project, name)` (RG-217-36), and the store once; it reads the forge only as RG-217-29 says. Test (wiring, counting sim): `list` over N items issues one `session` read, one items read, and at most one forge read per live item with a review.
- Given F-STORE `s4` (three items) / each `list` row's view fields equal `show <item>`'s. Given an item whose record does not decode / the row has `current "unreadable"` and no view fields (RG-217-4).
- Wrong case: a `list` that computes `blocking` without `merged_outside` (to save the read) fails the equality on a merged item (PD-8).

**RG-217-27 `pr` (Q1)** (AC-11; ST-216 RG-216-26)
- `list` rows and `show` already carry `review` (the locator text) and, from S-A2, `pr`: an integer, the whole number after the last `#` of `review`; **absent** when `review` is empty or has no `#<digits>` suffix (ST-216 says `null`; there is no null, CN-2). S-A3 adds nothing and reads `pr`; the view's `PrState` is read for the same locator.
- Golden: one situation with `review "acme/app#33"` / `pr 33`; one with `review ""` / no `pr` key. If S-A2 lands without `pr`, this story adds it with ST-216's rule and rows (`acme/app#7` gives 7, `acme/app#07` 7, `x#12#34` 34, `acme/app#` and `acme/app` absent): one conditional task, no new design.
- Wrong case: `pr` as the text `"33"` fails the integer type check.

**RG-217-28 Unreadable and legacy rows** (RG-217-4)
- A `list` row with an undecodable record: no view fields. A `show` of a record with an empty history: `last_transition` absent; `blocking` computed from the facts that exist (a `launch_pending` is not invented: `att` is 0 and `cur` can be `in_progress` only through history, so no condition is raised).
- Given an empty history / no `last_transition`, `attempt 0`, no `blocking`, `actions` per the dry run (`[]` when `cur` is none and the row is Final, else the table).
- Wrong case: indexing `history[att - 1]` with `att == 0` panics; the test passes an empty history.

**RG-217-29 `list` and the forge** (AC-10, risk "list cost"; PD-8)
- `list` obtains `PrState` for each **live** item with a non-empty `review`, once, with the same read as `show` (`ForgeKind::Review`), **sequentially** (O-1: no concurrency primitive without a new dependency); an item with no review or a final item makes no read; a failed read is `Unreadable` (nothing raised). **Bounds [DA-F12]:** (1) the forge is read for a **pilot** principal only: `list` and `show` are also called by session principals, for whom every row reads `PrState::Unreadable` with no read (no `merged_outside`, no `end`; the contract says both are offered to the pilot only); (2) a per-`list` budget `LIST_FORGE_BUDGET_MS = 10_000` on the injected `Clock`, checked before each read: once spent, every remaining row reads `Unreadable` without a read; (3) a per-read deadline belongs to the forge adapter: T-1 checks that the real `Forge::read` adapter has a timeout, and if it has none that is a stop (a hung forge would block `show` and `list`), never a local timer. `show` makes one read under the same bounds, budget excepted.
- Test (counting sim forge, and a sim forge whose reads advance the pinned clock): 3 live items with a review, 1 final with a review, 1 live with none / exactly 3 reads per `list`, a second `list` 3 more (no cache here). A session principal / 0 reads, no row has `merged_outside`. Reads that advance the clock by 6 s: reads at 0 s and 6 s are made, the third (12 s, budget spent) is not, rows 3.. read `Unreadable`, reads == 2. One read failing / that row has no `merged_outside`, the others do.
- Risk and alternative: C polling `list` makes N forge reads per poll (CN-6); PD-8 recommends this reading (a `list` that equals `show`) with the bounds above, and a short-lived snapshot cache as a later `ponytail:` option, not built here.
- Wrong case: reading the forge for final items, or twice per item, fails the count.

---

## E. Golden samples

**RG-217-30 Format, location, ownership** (AC-9, Q3)
- Owner: **this story**. One file per row of 04 §6 and per tie, under `crates/cli/tests/golden/chantier_view/<nn>_<name>.json` (the plan fixes the exact path; listed one by one in `zones.toml`, never a glob). Each file is the canonical JSON (sorted keys, no whitespace, one trailing newline) of `{"list": <the list row fields: attempt, blocking, last_transition, actions, other_actions, pr?>, "show": <the same fields as show serves them>}`. A wiring test builds each situation with the helpers of RG-217-32 and asserts **byte equality** with the committed file; no test writes to that directory (there is no regenerate mode: a changed byte is a reviewed diff).
- The test also asserts each file's `show` and `list` halves are equal (RG-217-26) and conform to the declared output schemas (RG-217-4). ST-211 and ST-210 are told the directory when the contract is signed (their wiring PRs read these files: ST-211 WK-90 style, ST-210 N-67).
- Wrong case: changing one `label` string changes a file and fails exactly the tests that show it.

**RG-217-31 The samples** (AC-9; one per blocking row of 04 §6)
- Convention: pinned timeline (glossary); items from F-STORE `s1`/`s4` (at-10, at-11, at-12) or built through the public transitions like `chantier_of`; `NOW = 1_768_485_900_000`; `W-IP-IDLE = [resume, reopen-sheet, reopen-da, reopen-skeleton, reopen-code, amend, abandon]`, `W-IP-BUSY = W-IP-IDLE` without `resume`, `W-TV-CODE = [validate, resume, back-sheet, back-da, back-skeleton, reopen-sheet, reopen-da, reopen-skeleton, reopen-code, amend, abandon]`, `W-TV-SHEET = [validate, resume, reopen-sheet, amend, abandon]`. `other_actions` is always the five entries of RG-217-23 (PD-12), so the column names the named session's state: `RC` = no named session (`stop✗ not_running`, `declare_lost✗ not_running`, `declare_ended✗ not_lost`, `reconcile_now✓`, `resume` per the row's `actions`); `S7` = `s-7` `Running`, readable (`stop✓`, `declare_lost✗ observation_available`, `declare_ended✗ not_lost`, `reconcile_now✓`, `resume✗ session_live`); other rows spell their differences. `resume` is `✓` iff it is in the row's `actions`, else `✗` with S-A2's reason. A golden whose `other_actions` disagrees with RG-217-23 is a finding for the plan [DA-F01].

| File | Situation (fixture, injected facts) | `blocking` | `actions` | `other_actions` |
|---|---|---|---|---|
| `01_working` | s4 at-10 `code` in progress, rev 7, `s-7` `Running` holder, started T(7)+5s | `working`, `session s-7`, since 1768480425000, `[]` | `W-IP-BUSY` | `RC, S7` |
| `02_working_correcting` | at-10, entry 8 `resumed` citing `d-subsets`, `Known [d-subsets]`, `s-11` `Running` holder | `working`, `session s-11`, `[rejection_outstanding]` | `W-IP-BUSY` | `RC`, `stop s-11✓`, `declare_lost s-11✗`, `declare_ended s-11✗` |
| `03_waiting_pilot_sheet` | s1 at-12 sheet `to_validate`, rev 2, `s-9` `Running` (inactive) | `waiting_pilot`, `pilot`, since 1768480120000, `[]` | `W-TV-SHEET` | `RC`, `stop s-9✓`, `declare_lost s-9✗`, `declare_ended s-9✗` |
| `04_rejection_unknown` | at-10 `code` `to_validate` rev 8, `Unknown` | `rejection_unknown`, `system`, `[waiting_pilot]` | `W-TV-CODE` | `RC` |
| `05_rejection_outstanding` | same, `Known [d-subsets]`, not cited | `rejection_outstanding`, `pilot`, `[waiting_pilot]` | `W-TV-CODE` | `RC` |
| `06_launch_pending` | at-10 `code` rev 7, no record | `launch_pending`, `system`, since 1768480420000, `[]` | `W-IP-IDLE` | `RC` |
| `07_launch_refused_transient` | at-10 rev 7, `{copy_failed, transient, at 1768480450000, not_before 1768480460000}` | `launch_refused`, `system`, since 1768480450000, `[]` | `W-IP-IDLE` | `RC` |
| `07b_launch_refused_quota` | same with `quota_economy` | `launch_refused`, `provider` | `W-IP-IDLE` | `RC` |
| `08_launch_refused_escalation` | at-10 rev 7, `{escalation_exhausted, terminal}` | `launch_refused`, `pilot` | `[resume, resume_extend_cap, reopen-sheet, reopen-da, reopen-skeleton, reopen-code, amend, abandon]` | `RC` |
| `09_launch_refused_terminal` | at-10 rev 7, `{repo_not_trusted, terminal}` | `launch_refused`, `pilot` | `W-IP-IDLE` | `RC` |
| `10_no_live_session` | at-10 rev 7, `s-7` `Ended` holder (no `ended_at`: none exists) | `no_live_session`, `pilot`, no `since`, `[]` | `W-IP-IDLE` | `RC` with `ns` = `s-7` (`stop✗ not_running`, `declare_lost✗ not_running`, `declare_ended✗ not_lost`) |
| `11_session_lost` | at-10 rev 7, `s-7` `Lost`, `lost_since 1768480800000` | `session_lost`, `pilot`, since 1768480800000, `[]` | `W-IP-BUSY` | `RC`, `stop s-7✗ not_running`, `declare_lost s-7✗ not_running`, `declare_ended s-7✓` |
| `12_limit_until` | at-10 rev 7, `s-7` `Running`, `limit {until 1768492800000, since 1768480500000}` | `limit_until`, `provider`, since 1768480500000, until 1768492800000, `[working]` | `W-IP-BUSY` | `RC, S7` |
| `13_observation_unavailable` | at-10 rev 7, `s-7` `Running`, `observation_since 1768485500000` | `observation_unavailable`, `system`, since 1768485500000, `[working]` | `W-IP-BUSY` | `RC`, `stop s-7✓`, `declare_lost s-7✓`, `declare_ended s-7✗ not_lost` |
| (14) | global `unrouted` list | not a work item row: S-A6's; no sample | | |
| `15_request_open` | at-10 all validated, `pr Open`, `request_open since 1768485000000` | `request_open`, `pilot` | `[reopen-sheet, reopen-da, reopen-skeleton, reopen-code, reopen-review, amend, abandon]` | `RC` |
| `16_delivery_failed` | at-10 rev 7, `s-7` `Running`, `delivery_failed` | `delivery_failed`, `pilot`, `[working]` | `W-IP-BUSY` | `RC, S7` |
| `17a_prerequisite_open` | at-10 rev 7, no record, stored refusal `{story_blocked, terminal, cause prerequisite_open, after st-12, at 1768480450000}` | `launch_refused`, `pilot`, since 1768480450000, `[prerequisite_open]` | `W-IP-IDLE` | `RC` |
| `17b_prerequisite_abandoned` | same, cause `prerequisite_abandoned` | `launch_refused`, `pilot`, `[prerequisite_abandoned]` | `W-IP-IDLE` | `RC` |
| `17c_prerequisite_not_started` | same, cause `prerequisite_not_started` | `launch_refused`, `pilot`, `[prerequisite_not_started]` | `W-IP-IDLE` | `RC` |
| `18_law_changed_since_plan` | at-10 rev 7, `s-7` `Running`, `law_changed_since_plan` | `law_changed_since_plan`, `pilot`, `[working]` | `W-IP-BUSY` | `RC, S7` |
| `19_pr_patch_changed` | at-10 all validated, `pr Open`, `patch_changed` | `pr_patch_changed`, `pilot` | `[reopen-sheet, reopen-da, reopen-skeleton, reopen-code, reopen-review, amend, rebind, abandon]` | `RC` |
| `20_merged_outside` | at-10 all validated, `pr Merged`, `review acme/app#33` | `merged_outside`, `pilot`, no `since`, `[]`, `pr 33` | `[reopen-sheet, reopen-da, reopen-skeleton, reopen-code, reopen-review, amend, end, abandon]` | `RC` |
| `20b_merged_outside_code` | at-10 rev 7, `s-7` `Running`, `pr Merged` (scenario 15, another patch) | `merged_outside`, `pilot`, `[working]` | `W-IP-BUSY` + `end` before `abandon` | `RC, S7` |
| `21a_ended` | at-10 all validated, ended, rev 12 | `ended`, `""`, since 1768480720000, `[]`; `end ended` | `[]` | the five, `resume✗ work_item_final` (`21a2`, open question: the five then `settle_release✓`, `settle_keep✓`) |
| `21b_outside_cycle` | ended `outside_cycle`, `cycle_bypassed` + `ended` entries | `ended`, `""`; `end outside_cycle` | `[]` | the five |
| `21c_abandoned` | `abandoned` | `ended`, `""`; `end abandoned` | `[]` | the five |
| `22_nothing_raised` | at-10 all validated, `pr Open` | no `blocking` | as `15` | `RC` |
| `23_unreadable_row` | a record that does not decode (list only) | no view fields | | |
| `24_pr_present_absent` | `review "acme/app#33"` and `review ""` (two rows) | per the situation | | |
| `t1..t5` | ties of RG-217-8 (a), (b), (c), (e), (f) | as the tie | | |

- Full literal of `01_working` (the file is the canonical one-line form; broken here for reading). `show` half:

```json
{
  "actions": [
    {"action":"reopen-sheet","confirm":false,"enabled":true,"expects":{"chantier":"at-10","phase":"sheet","rev":7},"label":"Reopen sheet","name":"agents.chantier.reopen","option":"","reason":"","takes_note":false},
    {"action":"reopen-da","confirm":false,"enabled":true,"expects":{"chantier":"at-10","phase":"da","rev":7},"label":"Reopen da","name":"agents.chantier.reopen","option":"","reason":"","takes_note":false},
    {"action":"reopen-skeleton","confirm":false,"enabled":true,"expects":{"chantier":"at-10","phase":"skeleton","rev":7},"label":"Reopen skeleton","name":"agents.chantier.reopen","option":"","reason":"","takes_note":false},
    {"action":"reopen-code","confirm":false,"enabled":true,"expects":{"chantier":"at-10","phase":"code","rev":7},"label":"Reopen code","name":"agents.chantier.reopen","option":"","reason":"","takes_note":false},
    {"action":"amend","confirm":false,"enabled":true,"expects":{"chantier":"at-10","rev":7},"label":"Amend the phases","name":"agents.chantier.amend","option":"","reason":"","takes_note":false},
    {"action":"abandon","confirm":true,"enabled":true,"expects":{"chantier":"at-10","rev":7},"label":"Abandon","name":"agents.chantier.abandon","option":"","reason":"","takes_note":false}
  ],
  "attempt": 7,
  "blocking": {"condition":"working","detail":[],"owner":"session s-7","since":1768480425000},
  "last_transition": {"at":1768480420000,"by":"pilot","kind":"validated","phase":"skeleton","rev":7},
  "other_actions": [
    {"action":"stop","confirm":false,"enabled":true,"expects":{"id":"s-7"},"label":"Stop s-7","name":"agents.session.stop","option":"","reason":"","takes_note":false},
    {"action":"declare_lost","confirm":true,"enabled":false,"expects":{"confirm":true,"id":"s-7"},"label":"Declare s-7 lost","name":"agents.session.declare-lost","option":"","reason":"observation_available","takes_note":false},
    {"action":"declare_ended","confirm":true,"enabled":false,"expects":{"confirm":true,"id":"s-7"},"label":"Declare s-7 ended","name":"agents.session.declare-ended","option":"","reason":"not_lost","takes_note":false},
    {"action":"reconcile_now","confirm":false,"enabled":true,"expects":{"chantier":"at-10"},"label":"Reconcile now","name":"agents.reconcile","option":"","reason":"","takes_note":false},
    {"action":"resume","confirm":false,"enabled":false,"expects":{"chantier":"at-10","rev":7},"label":"Resume","name":"agents.chantier.decide","option":"resume","reason":"session_live","takes_note":true}
  ]
}
```

- Full literal of `21a_ended` `show` half: `{"actions":[],"attempt":0,"blocking":{"condition":"ended","detail":[],"owner":"","since":1768480720000},"last_transition":{"at":1768480720000,"by":"pilot","kind":"ended","phase":"","rev":12},"other_actions":[{"action":"stop","confirm":false,"enabled":false,"expects":{},"label":"Stop","name":"agents.session.stop","option":"","reason":"not_running","takes_note":false},{"action":"declare_lost","confirm":true,"enabled":false,"expects":{"confirm":true},"label":"Declare lost","name":"agents.session.declare-lost","option":"","reason":"not_running","takes_note":false},{"action":"declare_ended","confirm":true,"enabled":false,"expects":{"confirm":true},"label":"Declare ended","name":"agents.session.declare-ended","option":"","reason":"not_lost","takes_note":false},{"action":"reconcile_now","confirm":false,"enabled":true,"expects":{"chantier":"at-10"},"label":"Reconcile now","name":"agents.reconcile","option":"","reason":"","takes_note":false},{"action":"resume","confirm":false,"enabled":false,"expects":{"chantier":"at-10","rev":12},"label":"Resume","name":"agents.chantier.decide","option":"resume","reason":"work_item_final","takes_note":true}]}` (the five entries are always there on a final item, RG-217-23, PD-12) (plus the already served `end "ended"`, outside the view fields).
- Literal values (`kind`, `phase`, `by` of each entry, the `Reopen <q>` labels, the `expects` of each row) are what the current entry writers and `decision()` produce; the red tests pin them and a mismatch with the code is a finding for the plan, not an edit of the sample to match a wrong code.
- Wrong case: dropping `resume_extend_cap` from `08` fails that file only; adding `rebind` to `20` (patch unchanged) fails it.

**RG-217-32 Fixtures extended, none changed** (Q3)
- **F-STORE** (`crates/cli/tests/support/mvp_store_snapshot.rs`, `fixtures/mvp/store/snapshot.json`, profiles `s1`, `s2`, `s4`, items at-10/at-11/at-12, the fault-injecting `crates/agents/tests/mvp_fault_launcher.rs`) is extended **by a test-support helper only**: `with_times(item, T)` rewriting `Entry.at` to the pinned timeline (the loader plants `at = 1`), `with_review(item, locator)`, and the record shapes `Ended`, `Lost`, `Reserved` for a holder through the store fields S-A2 defines. `snapshot.json` and `expected.json` are not edited. New facts that no fixture has (`request_open`, `law_changed_since_plan`, a rejection, `patch_changed`, a limit, a prerequisite) are **injected into `Facts`** by the sample builder, never planted in the store.
- Golden items are built in `view_samples.rs` through the **public transitions** (`Chantier::create`, `submit`, `decide`), as the loader does, and pinned there; an `s4` item is used only where the golden records the dependency (the loader comment says ST-202 T-21 adds the history entry that makes `s4` read `a2`: a later F-STORE change shifts every `s4` golden, a reviewed diff). `with_times` reads the planted record back from the store, rewrites `Entry.at` and writes it again (the loader's `chantier_of` is private and sets `at = 1`); `with_review` does the same for `review` (the loader writes none; `20_merged_outside`'s `acme/app#33` comes from it). [DA-F23]
- **F-ATLAS** (`crates/agents/tests/fixture_atlas.rs`): only for the PR identities of scenario 15 (the validated patch versus another patch), used by the `end` wiring assertion of RG-217-15.
- Wrong case: editing `snapshot.json` to add a rejection fails `expected.json`'s pinned digest test of the fixture.

---

## F. Contract and order

**RG-217-33 Contract, glossary, mandatory stop** (AC-11; stops 1 and 3 of `execution.md` §2)
- `docs/contract/ST-217.md`, add-only, **proposed, signature pending**: the outputs `blocking`, `last_transition`, `actions`, `other_actions` (properties, types, absence rules: RG-217-1..5), the closed list `CONDITIONS` (20 ids) and its priority, the owner set, `detail` as bare ids, times in ms, `VerbRow`, the `expects` members, the call recipe, the closed `action` ids and labels' source, the closed `reason` ids (`not_running`, `observation_available`, `not_lost`, and `resume`'s `no_work_item`, `work_item_final`, `session_live`, `session_lost`, `phase_not_resumable`), the policy "a condition whose owning story has not supplied its fact is not raised" with the table of RG-217-16, "Amends": none to an existing signature (new optional outputs only; `pr` is S-A2's, confirmed). Glossary (`docs/glossary.md`): blocking condition, owner, last transition.
- **Stop (brought forward by DA-F17):** the pilot signs the contract file at stop 0, before the skeleton (the plan's T-0), not at the end; a PR is a draft until its checks pass; the fresh coder neither writes nor edits the contract; a difference between the signed shape and `descriptors()` is an amendment to the pilot, never a local choice. Until signed, ST-211 and ST-210 treat `name`, `option`, `takes_note`, `confirm` as optional (F-03).
- Test: the golden files and the catalogue conformance test (RG-217-4) are the machine-checked half of the contract.

**RG-217-34 Order, dependencies, tests-first** (AC-11)
- S-A3 code starts after S-A2 merges (`agents_chantier.rs` order S-A1, S-A2, S-A3). **Two PRs [DA-F15]:** PR A (pure `view.rs`, its tests, one `option_label` edit) after S-A2 PR 1; PR B (`other_actions`, wiring, sims, goldens, contract) after S-A2 PR 2 and PR A; see `04_plan.md` 'PR plan'. S-A4 and S-A5 PR 2 edit `show_of` and `Stored` too: whoever merges second rebases and reruns the golden and equality tests (rebase rule, as for S-A2). S-A1 PR 2 (`rebind`, `end` patch verdict) must be merged first; if the plan finds `PilotEvent::Rebind` absent, `rebind` stays in `KIND_TO_ROWS` as `NOT_YET` and its row test is added with S-A1 PR 2 (an `#[ignore = "S-A1 PR 2, ST-217"]` is a violation: the plan decides). Any difference from ST-216 at the specs freeze is an amendment (CN-1..CN-11), not a local bend.
- Tests first (`docs/decisions/tests-first-coder.md`): the story session writes the skeleton and the red tests (rows, ties, properties, golden files, wiring); a fresh coder makes them green without touching a test file or a golden file; the dispatcher checks `git diff --name-only <start>..HEAD`. Mutation testing is suspended (sprint v4.1): each task names its wrong case.

---

## Traceability

| Rule | Framing | Story AC | Test |
|---|---|---|---|
| RG-217-1, 2, 3, 4, 5 | RA-C1, A-X1, A-C1 | AC-7, AC-8 | pure + catalogue + golden |
| RG-217-6, 7 | RA-W2, 04 §6 | AC-1, AC-2 | pure (rows, completeness, absent facts) |
| RG-217-8 | RA-W2 | AC-1 | pure (ties) + property |
| RG-217-9 | XR-19, RA-T8, S4 | AC-3 | pure |
| RG-217-10, 18 | RA-W2, 04 §6 | AC-1 | pure + golden |
| RG-217-11, 12, 14 | 04 §6 owner column | AC-1 | pure + property |
| RG-217-13 | RA-W5, 04 §6 | AC-1 | pure (boundary) |
| RG-217-15, 22 | RA-W7, scenario 15, AB-14 | AC-6 | pure + wiring (sim snapshot, F-ATLAS) |
| RG-217-16 | 05 S-A3 | AC-2 | pure + wiring |
| RG-217-17 | INV-A6 | AC-5 | property |
| RG-217-19, 20 | RA-C1, RA-C2 | AC-4 | pure + property |
| RG-217-21 | RA-C2 | AC-4 | wiring, one test per fact |
| RG-217-23, 24, 25 | RA-C1, ST-216 RG-216-25 | AC-8, AC-10 | pure + wiring |
| RG-217-26, 28, 29 | RA-C1 | AC-10 | wiring (counting sims) |
| RG-217-27 | Q1, RG-216-26 | AC-11 | wiring + golden |
| RG-217-30, 31, 32 | Q3 | AC-9 | wiring (byte equality) |
| RG-217-33, 34 | `execution.md` §2 | AC-11 | review |
| RG-217-35, 36 | RA-C1, RG-208-7 | AC-10 | wiring (rev_stale state, two projects) |
| RG-217-37, 38 | ST-216 RG-216-25, RG-217-3 | AC-8 | plan stops, pure + `chantier.rs` unit test |
| RG-217-39 | Q3 | AC-9 | review of the generation diff |

Every AC of `01_story.md` is covered: AC-1 (6, 7, 8, 10, 11, 12, 13, 14), AC-2 (6, 16), AC-3 (9), AC-4 (19, 20, 21, 25), AC-5 (17), AC-6 (15, 22), AC-7 (2, 12), AC-8 (1, 3, 4, 5, 23), AC-9 (30, 31, 32), AC-10 (24, 26, 29), AC-11 (27, 33, 34). The four questions: Q1 RG-217-27; Q2 RG-217-3, 19, 23 (PD-1); Q3 RG-217-30..32; Q4 RG-217-6..9, 12, 15, 17.

## G. Rules added by the devil's advocate fold (DA-F01..F25)

**RG-217-35 View fields: where they are added, and the `rev_stale` state** (AC-10, RG-208-7; DA-F11)
- `show_of` is **not** edited to carry the view fields. One helper `with_view(output, &View)` adds them, called by the SHOW arm of `chantier_action`, by `restate` (the `state` of a `rev_stale` refusal equals `show`, sheet view included, RG-208-7; one extra forge read on that refusal path only, same bounds as RG-217-29) and by each `list` row. The other `state` (the one `agents_chantier.rs` builds for a non-`rev_stale` error with `SheetView::default()`) carries **no** view fields: the contract says so.
- Given a `rev_stale` refusal on at-10 / `data.state` equals `show` field for field, view fields included. Given any other refusal that carries `state` / no `blocking`, no `actions`.
- Wrong case: adding the fields inside `show_of` makes the second `state` carry a `blocking` computed without the sheet view or the forge: the `rev_stale` equality test fails.

**RG-217-36 Records are grouped by `(project, name)`** (AC-10; DA-F08)
- Items are keyed `key::scoped(project, name)`. `list` reads the `session` records once and groups them by `(project, chantier)` with the same `scope::is_of(&reg, &r.repo, &st.project)` rule as `sheet_view`; `show` filters the same way. Two projects each holding `at-10`, a record in one of them: the other reads `launch_pending`, never `working`.
- Wrong case: grouping by name alone makes the other project read `working` (the two-project test, T-8b).

**RG-217-37 The S-A2 surface this story reads, and the amendments it asks of ST-216** (CN-12, PD-13; DA-F02, F06, F09, F18)
- S-A2 is a plan at this writing; these are required of its author **before the skeleton** (stop 0). None is a local bend:

| # | Amendment to ST-216 | Why |
|---|---|---|
| A1 | T-16 exports in `reconcile.rs` a pure `session_verbs(rec: &SessionVerbFacts, item) -> [(action, enabled, reason); 3]` for `stop`, `declare_lost`, `declare_ended` (inputs `lifecycle`, `has_ref`, `adopted`, `observation_since`); `session_list` and `view.rs` both call it. Today T-16 exports only `resume_guard`; the five rows are built in `agents_session.rs`, which `anvil-agents` cannot call | one guard, no second copy (RG-216-25); `stop` needs a reference and `declare_ended` accepts a ref-less `Running` record (ST-216 DA-8) |
| A2 | `launch_refused` serves `cause` and `after` (the dependency id) for `story_blocked` | prerequisites come from the stored refusal, not from an epic read per row; `prerequisite_open` needs the id |
| A3 | the PR reader returns `PrState` (`Merged`, `Open`, `Unreadable`, `NoReview`); `show.merged_outside` is derived from it | one reader; the view needs `Unreadable` (RG-217-15) |
| A4 | `pr` is an **absent key**, not `null` (`Value` has no null) in RG-216-26 and T-17 | golden `24b` |
| A5 | correction here, not there: `StoredRefusal::valid_for(current, holders, any_lost)` takes three arguments | ST-216 RG-216-6 (DA-1) |

- `ended_at` is **not** asked: `since` of `no_live_session` is absent (RG-217-7 row 10).
- Prerequisite conditions: raised iff a stored, valid `story_blocked` refusal has `cause` in the three and `after` names the dependency; `owner` of `prerequisite_open` is `story <after>`, of the other two `pilot`. They are read from the refusal only, so they appear with `launch_refused` (the leading one, tie (f)) and not on a running item.
- If S-A2 merges without A1..A4, that is a stop: an amendment PR to S-A2's file (one function for A1), never a copy in `view.rs`.

**RG-217-38 One label source: `option_label` in `chantier.rs`** (RG-217-3; PD-14; DA-F05)
- `Chantier::decision()` is private and builds labels per phase index. This story adds one `pub fn option_label(option: &str) -> Option<String>` in `crates/agents/src/chantier.rs` (`validate` -> `Validate`, `resume` -> `Resume`, `back-<q>` -> `Send back to <q>`, anything else `None`) and `decision()` calls it. `chantier.rs` is Full (`scripts/full-paths.toml`): a named mandatory stop, a note to the S-A1 author and to S-A5 (same file, rebase rule). Tests: `view.rs` labels equal `option_label` for the three options; a `#[cfg(test)]` test in `chantier.rs` asserts every option of `decision(i)` has `label == option_label(option)` for each phase index.
- Wrong case: re-typing `"Resume"` in `view.rs` passes today and fails the `decision()` consistency test the day the label changes.

**RG-217-39 Goldens: one reviewed generation, no switch** (AC-9; DA-F16)
- The 36 files are generated **once** by a throwaway script kept outside the repository (`$CLAUDE_JOB_DIR/tmp`), run by the story session after the pure code (PR A) and the wiring (T-7a, T-7b) are green, then reviewed **line by line against the RG-217-31 table** (a diff of expected versus produced, one finding per disagreement); the digest literals (sha256 of `"{base}\n{docs}"` for loader entries without a digest) are computed by that run, not by hand. The script is not committed and the repository keeps no regenerate switch (AD-10): a later changed byte is a reviewed diff. A golden found wrong afterwards is a test-is-wrong report that the story session fixes with a reviewed diff, never the coder. This is the one departure from "every test before the coder": the pure tests and properties are still written first; only the goldens follow the code, because a hand-typed canonical line of 1 to 4 kB is the likelier defect.

## Pilot decisions (recommendation each)

| Id | Decision | Recommendation | Rules |
|---|---|---|---|
| PD-1 | **Q2 wire shape** (stop 3): flat `VerbRow {action, label, name, option, enabled, reason, takes_note, confirm, expects}`, `actions` = accepted set only (always `enabled`), `other_actions` = closed set with reasons, `expects` one union object with optional members, no free-form `input`. Corrects the story on `takes_note` (not `validate`) and on `expects.digest` (absent, not `""`). | Accept. | 3, 19, 23 |
| PD-2 | **Time unit.** Engine times are ms; ST-211 reads epoch seconds or ISO and treats ms as "unknown" (WK-22, F-04). | Serve ms (equal to `history[].at`); ST-211 and ST-210 amend their parsers (CN-3). Alternative: seconds on the new fields only, then `last_transition.at` differs from `history[].at` for the same entry. | 1, 2, 12 |
| PD-3 | **`ended` variants.** Condition id `ended` for the three; the variant is `show.end` (already served); `detail []` on a final item. Alternative: conditions `outside_cycle`, `abandoned` (21 ids, ST-211's table). | `ended` + `end`: ST-210 gives "ended asks nothing" only for `ended`; ST-211 accepts both. | 6, 7, 10 |
| PD-4 | **Owner of `ended`** is `""` (04 §6: "—"). | Accept. | 10, 11 |
| PD-5 | **`detail`** = bare condition ids (ST-210 N-04 and ST-211 WK-22 match bare ids); the story's `<condition>:<id>` form is dropped. Parameters (session, refusal id, request) are on the item already (`launch_refused`, sessions). | Accept. | 1, 8 |
| PD-6 | **Absence.** No null in `Value`: `blocking` absent when nothing is raised; `since` absent when unknown (the story proposed `0`; ST-211 reads absent as `since unknown`, `0` would read 1970). | Accept. | 1, 4, 12 |
| PD-7 | **Dry run versus the 04 §6 table and RA-W5.** 04 §6's own preamble says the served list is the dry run; the table is the "usual case". So `resume` and `reopen` are listed in `launch_pending`, `launch_refused` (transient), `limit_until` and `working` rows when W accepts them; `limit_until` and a transient `launch_refused` are **not** pilot-owned (04 §6), contradicting RA-W5. | Follow the dry run and 04 §6's owners; record RA-W5's wording as superseded (amendment note to the framing). | 13, 14, 19 |
| PD-8 | **`list` and the forge.** `list` equals `show`, so `list` reads one forge snapshot per live item with a review, sequentially, bounded (RG-217-29): pilot principal only, `LIST_FORGE_BUDGET_MS = 10_000` per `list`, a per-read deadline owned by the forge adapter (a stop if it has none). Alternative: `list` omits `merged_outside` and `end` and differs from `show` on that one fact, breaking AC-10 and the Needs-you list for merged items. | Accept the reads and the bounds; a snapshot cache later (CN-6). | 26, 29 |
| PD-9 | **`blocking.until`**, one optional integer on `limit_until` (04 §6 "until 14:00"). RA-C1 has four fields and nothing else serves the time. | Accept. | 1, 13 |
| PD-10 | **S-A2's `session.list` rows adopt `VerbRow`** (add `name`, `option`, `takes_note`, `confirm`; `expects` as the union object), S-A2's nulls become absent keys, and S-A2 exports the pure `session_verbs` and the `PrState` reader (RG-217-37 A1..A4). | Accept; ST-216 amended before its code or in its PR; signed before stop 0. | 3, 23, 27, 37 |
| PD-11 | **`settle`** is served on a final item with an open end question (04 §6 last row lists "settle"), as two rows `settle_release` and `settle_keep` (`expects {chantier, answer}`, `confirm true`): the pilot's choice is the question's two options, never one button. | Accept. | 23 |
| PD-12 | **Item-level `other_actions` is always the five entries of S-A2's session row** (`stop`, `declare_lost`, `declare_ended`, `reconcile_now`, `resume`), for the named session (holder, else the highest-id live or lost record, else none), so ST-211 WK-23 / F-03 and ST-210 N-69 need no amendment; `settle_release` and `settle_keep` are appended on a final item with an open question (the one departure from "always five"). Alternative: a variable closed set without `resume` (the v1 plan), which needs ST-211 WK-23 and ST-210 N-69 amended. | Accept the five. | 3, 23, 25 |
| PD-13 | **Amendments to ST-216** A1..A4 of RG-217-37 (per-record `session_verbs`, `cause` plus `after` on the refusal, `PrState` reader, `pr` absent) and the prerequisite source (stored refusal, no epic read per row). Alternative: read the epic per row in `list` and keep a copy of the guard in `view.rs`. | Accept; the S-A2 author applies them before the skeleton. | 6, 16, 23, 37 |
| PD-14 | **One Full edit in `chantier.rs`**: `option_label` and `decision()` calling it (RG-217-38). Alternative: three label constants duplicated in `view.rs` with a drift test and no Full edit. | Accept the edit: one source for the labels. | 3, 38 |

## Cross-story notes (misalignments found; none fixed silently)

- **CN-1 ST-216 (S-A2):** `expects` appears as `{id}`, `{id, confirm: true}`, `{chantier}`, `{chantier, rev}`: four shapes. The catalogue needs one object schema with fixed optional members (RG-217-3).
- **CN-2 ST-216:** `pr`, `launch_refused`, `observation_since`, `lost_since`, `attempt` are "int or null / object or null"; `Value` has no null: they must be absent keys (RG-217-4, 27).
- **CN-3 ST-211/ST-210:** ST-211 reads `since`/`at` as epoch seconds or ISO and rejects ms (WK-22, F-04, Am-7); the engine serves ms (PD-2). ST-211 F-01 names `observation_unavailable_since`, `end_reason`, `last_sign_secs`; ST-216 serves `observation_since`, `ended_as` and no `last_sign_secs`. ST-211 F-05 expects `refused` history entries; ST-208 RG-208-1 appends nothing on a refusal. ST-211 WK-24 maps `stop_session`; ST-216 serves `stop`.
- **CN-4 ST-210:** `parseOwner` exact strings (matches RG-217-11); N-04 matches `detail` ids bare (matches PD-5); "ended asks nothing" needs condition `ended` (PD-3).
- **CN-5 ST-211:** F-03 `disabled`/`input`: served as `enabled`/`reason` and `name` + `option` + `expects` (C maps `disabled = !enabled`). `takes_note` is true for `resume` and `back-<q>` only (ST-211 WK-67 matches for `resume`). The verbs served for a `working` item include `reopen-*`, `amend`, `abandon` (the dry run): ST-211's per-row expectations (WK-93, WK-94) were written from the 04 §6 usual case and must be re-read against the golden files (PD-7).
- **CN-6 ST-211/ST-210:** `list` now costs one forge read per live item with a review per call (PD-8): the polling period is theirs to bound.
- **CN-7 ST-208 (S-A1):** `list` computes `digest_of(&c, "")`, `show` computes it with the sheet docs (RG-217-24, boy-scout fix here). `PilotEvent::Rebind` is S-A1 PR 2 (RG-217-34). `attempt()` returns `0` only when no phase is current, so an `abandoned` item with a phase left keeps its attempt, while RG-208-2's table says `0`: the samples `21c` assert equality with `show.attempt` only.
- **CN-8 ST-216 (F-STORE):** the loader plants `at = 1` and no `review` (RG-217-32).
- **CN-9 Framing:** RA-W5 (limit and launch refusals pilot-owned with `resume`) versus 04 §6 (provider/system owner, no W action): PD-7.
- **CN-10 ST-216:** S-A2's resume `idle` becomes `resume_sessions(records)`; the view calls it (RG-217-19, 25). S-A3 needs it public in `crates/agents`.
- **CN-12 ST-216:** the five amendments A1..A5 of RG-217-37 (per-record guard exported, `cause` plus `after`, `PrState` reader, `pr` absent, three-argument `valid_for`); ST-216 RG-216-25 and the item-level `other_actions` are one set (PD-12).
- **CN-13 ST-211/ST-210:** precondition of the contract signature: their parsers read milliseconds (CN-3, PD-2), their F-01 names are the ones the contract fixes, `other_actions` needs no change (PD-12), `settle_release` and `settle_keep` are two extra served verbs on a final item with an open question.
- **CN-11 Story text corrected:** `takes_note` for `validate` (the engine refuses it); `expects.digest` `""` when none (absent); `detail` with `:<id>` (bare ids); `since` `0` (absent).
