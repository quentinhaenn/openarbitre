# Architecture: ST-217 (S-A3) The blocking view

Phase 3, documents only. Inputs: `01_story.md`, `02_specs.md` (RG-217-1..34, PD-1..11, CN-1..11), framing `cycle/04-architecture.md` §6 (normative), brief Q1..Q4. Code read: ST-208 worktree (S-A1 head): `crates/agents/src/{chantier,transition,lib}.rs` (`Chantier::apply`, `PilotEvent`, `Call`, `Applied`, `transition::{at_of, cell, all}`, `Kind`, `RecordRow`), `crates/cli/src/wiring/agents_chantier.rs` (`show_of` l.692, `list_chantiers` l.2636, `digest_of` l.800, `docs_of`), `scripts/lib/graph.py`, `scripts/full-paths.toml`; ST-216 `03_archi.md` read as written (`reconcile.rs`: `Held`, `resume_sessions`, `resume_guard`, `prerequisite`, `Prereq`, `StoredRefusal`, `Class`).

**Marker.** `[PILOT]` = a mandatory stop or an arbitration only the pilot can make. Everything else is adopted by the architect.

## 0. Findings that matter for the plan

1. **No concurrency primitive in `anvil-cli`.** No `tokio`, no `futures` in `crates/cli/Cargo.toml` (store futures are "ready"). RG-217-29 says "at most 8 in flight": the only way without a new dependency is **sequential reads**, which is also "at most 8". `list` reads the forge one live item with a review after the other. See Objection O-1.
2. **`Chantier::apply` is the dry run as is.** It takes `&self` and returns `Applied::Step(Step{next,..})`; building `Step.next` clones the record per candidate (about 20 candidates per item). Accepted: items are small and `list` is bounded by the item count; no second copy of the table, which RA-C1 forbids. `ponytail:` comment names the ceiling (N items x 20 clones) and the upgrade path (a `Chantier::admits(&PilotEvent,&Call) -> Result<(),Refusal>` split out of `apply`, an S-A1 file, so not here).
3. **`Value` has no null and no enum value with `_`** (`catalog.rs`): `condition`, `action`, `owner`, `reason` are `String` properties with a closed list in the contract (RG-217 "What the code fixes").
4. **`PilotEvent::Resume` carries `held: Held` after S-A2** (ST-216 §2.1), not `idle: bool` as on the S-A1 head. The view builds the event with the `Held` it computes from `facts.records` through `reconcile::resume_sessions`, the same call as `decide`. If S-A2 merges with another spelling, the plan follows the merged code (task T-1 reads it first).
5. **`PilotEvent::Rebind` does not exist on the S-A1 head** (PR 2). RG-217-34: `rebind` is `NOT_YET` in `KIND_TO_ROWS` if absent at code time; the plan states it from the merged head.

## 1. Layout

```
crates/agents/src (pure: no store, no clock, no forge, no I/O)
  view.rs     NEW  CONDITIONS, Facts (+ later_absent), view(), raised(), VerbRow, Blocking, LastTransition, View
  lib.rs      EDIT `pub mod view;`
  chantier.rs EDIT  ONE `pub fn option_label` + `decision()` calling it (RG-217-38, Full, a named stop)
  (transition.rs, reconcile.rs, session.rs, refusal.rs: read only, NOT edited; S-A2 exports `session_verbs` there, RG-217-37)
crates/cli/src/wiring/agents_chantier.rs  EDIT  facts collection, PrState read, show_of/list_chantiers fields,
                                                show_out()/list descriptor properties, one digest helper
docs/contract/ST-217.md  NEW (proposed, signature pending)   docs/glossary.md  EDIT (3 entries)
crates/agents/tests/{view,view_ties,view_props}.rs + view_common/mod.rs   NEW (tests)
crates/cli/tests/{chantier_view.rs, support/view_samples.rs, golden/chantier_view/*.json}   NEW (tests, goldens)
```

**Zones** (`zones.toml` lists exact files, no glob over an existing directory):
- Full **by default** (`scripts/full-paths.toml`, never lowered): `crates/cli/src/wiring/agents_chantier.rs` and now `crates/agents/src/chantier.rs` (one function, RG-217-38, listed in `zones.toml`; `session.rs`, `machine.rs` are untouched) [DA-F05, F21].
- Full **by omission** (not listed, hence Full): `crates/agents/src/lib.rs`, `crates/agents/src/reconcile.rs` (read, not edited).
- Full **named explicitly** (not in `full-paths.toml`, so it would otherwise rely on omission): `crates/agents/src/view.rs`. It decides which pilot gestures are offered, so it is named Full on purpose, together with `lib.rs` and `agents_chantier.rs` for the reader.
- Gen, one file each: the new tests, support, the 36 golden files, `docs/contract/ST-217.md`, `docs/glossary.md` (not in `scripts/full-paths.toml`, so it needs an explicit Gen line or it defaults to Full), `.ctdd/stories/ST-217/**`. New test modules are declared by `#[path]` from an existing test root (as `mvp_store_snapshot.rs` l.15 does), so `crates/cli/tests/support/mod.rs` is not edited [DA-F21]. The golden directory is new; there is no glob over it for the same reason as ST-207's rule (listing keeps a stray file from slipping in; a renamed sample is a reviewed diff of `zones.toml`).

**Dependency rules (`make graph`).** `anvil-agents` depends on `anvil-core` only (`ALLOWED`), `anvil-ctdd` as a dev-dependency (`ALLOWED_DEV`); `view.rs` imports `anvil_core::{Value, ...}` only if it builds `Value`s (it does not: it returns typed structs; the wiring converts, as `show_of` does today) and `crate::{chantier, transition, reconcile, refusal}`. `proptest` is already a dev-dependency of `crates/agents`. **No `Cargo.toml` edit, so `make graph` is not required**; stated in the PR body, and run once anyway as the one-line sanity check (no cost). Modules depend on the foundation only: `view.rs` is foundation (agents lib), the wiring is the interface; nothing imports `crates/cli`. `view.rs` must not import `session.rs` types beyond `Lifecycle` (S-A2): it has its own `RecordFact` so that tests build facts without a store.

## 2. Types and signatures (prose, no code files)

`view.rs` (all `pub`, derive `Debug, Clone, PartialEq, Eq`):

- `pub const CONDITIONS: [&str; 19]`: the single list, RA-W2 order (RG-217-6). Everything else indexes it by position; no second list anywhere (priority, `detail` sort, completeness test).
- `PrState`: `NoReview | Open | Merged | Unreadable`. `Default` is `NoReview`.
- `Life`: `Reserved | Running | Ended | Lost | Released` (`Released` records are **kept**: S-A2's `owed` counts them, RG-216-3; a `Released` holder reads `no_live_session`, DA-F07). `RecordFact {id: String, attempt: Option<u32>, life: Life, started_at: Option<u64>, lost_since: Option<u64>, observation_since: Option<u64>, has_ref: bool, adopted: bool}` (no `ended_at`, DA-F09; `has_ref`, `adopted` feed S-A2's `session_verbs`, DA-F02).
- `RefusalFact {id, transient: bool, at: u64, not_before: Option<u64>}`; `LimitFact {until: u64, since: Option<u64>}`; `Since {since: Option<u64>}` (for `patch_changed`, `request_open`, `delivery_failed`); `Rejections` (`Absent | Unknown{since: Option<u64>} | Known{ids: Vec<String>, since: Option<u64>}`); `PrereqFact {story: String, kind: Prereq}` using `reconcile::Prereq` (`Open | Abandoned | NotStarted`), built by the wiring from a stored `story_blocked` refusal's `cause` and `after` (RG-217-37 A2), never from an epic read.
- `Facts<'a>`: fields exactly as RG-217-6 (`now`, `rec: &'a Chantier`, `records: &'a [RecordFact]`, `refusal`, `pr`, `patch_changed`, `rejections`, `limit`, `request_open`, `delivery_failed`, `prerequisites`, `law_changed_since_plan`, `question_open`, `digest`; no `sheet_ready`, it had no producer, DA-F19).
- `Facts::later_absent(rec, records, now, digest) -> Facts`: every optional field at its absent value. Production wiring builds `Facts` only by `later_absent(..)` then struct-update (`Facts { refusal, pr, prerequisites, limit, ..base }`), so a field added later is absent for every caller that does not name it. `Facts` has **no `Default` impl** (`rec` is a reference): `later_absent` is the one constructor.
- `Blocking {condition: &'static str, owner: String, since: Option<u64>, until: Option<u64>, detail: Vec<&'static str>}`; `LastTransition {rev: u64, kind: String, phase: String, by: String, at: u64}`.
- `VerbRow {action: String, label: String, name: &'static str, option: String, enabled: bool, reason: &'static str, takes_note: bool, confirm: bool, expects: Expects}`; `Expects {chantier: Option<String>, id: Option<String>, phase: Option<String>, rev: Option<u64>, digest: Option<String>, confirm: Option<bool>, extend_cap: Option<String>, answer: Option<String>}`. One struct, eight optional members, no map: a member cannot be mistyped, and the catalogue schema helper in the wiring lists the same names.
- `View {blocking: Option<Blocking>, last_transition: Option<LastTransition>, attempt: u32, actions: Vec<VerbRow>, other_actions: Vec<VerbRow>}`.
- `pub fn view(f: &Facts) -> View`; `pub fn raised(f: &Facts) -> Vec<&'static str>` (the full list, order of `CONDITIONS`, no skipping, no leading: the property tests call it directly).
- Private functions, each with its own table test: `cond(i, f) -> Option<Raised>` where `Raised {since: Option<u64>, owner: String, until: Option<u64>}` (one `match` over the 19 indices, one arm per RA-W2 row, so the predicate, the owner and the `since` of a row sit together); `skipped(f, raised) -> bool` (XR-19, RG-217-9); `cited(rec) -> BTreeSet<String>`; `holder(f) -> Option<&RecordFact>`; `w_actions(f) -> Vec<VerbRow>` (RG-217-19, 22); `other_actions(f) -> Vec<VerbRow>` (RG-217-23: always the five rows of the named session built around S-A2's `session_verbs`, plus the two `settle_*` rows on a final item with an open question; `named_session(f) -> Option<&RecordFact>`); `last_transition(rec) -> Option<LastTransition>`.

**Wiring** (`agents_chantier.rs`, all private, no new action):
- `collect(ctx, name, st, records, pr) -> Facts`: builds `Facts` from the stored item (`st.rec`, `st.launch_refused` and its `cause`/`after`, `st.question` read as `settle` reads it), the records slice of the item's `(project, name)` group (already read once, RG-217-36), the `PrState` argument, the stored limit fact if the module exposes it (else absent; the plan states which, RG-217-16 table), prerequisites from the stored refusal (RG-217-37 A2), `digest` via the one helper below.
- `with_view(output, &View) -> Output` adds the fields; called by the SHOW arm, `restate` and each `list` row, never inside `show_of` (RG-217-35). `list_chantiers` becomes a method of `Agents` (needs `self.repo` for the old-sheet digest case, RG-217-24).
- `view_fields(&View) -> Vec<(&'static str, Value)>`: converts to the wire fields (`blocking`, `last_transition`, `actions`, `other_actions`; a `None` is skipped, never a null). Called by `show_of` and by each `list` row: one converter, so equality of the two is structural.
- `pr_state(ctx, repo, review) -> PrState`: the same forge read as `agents_end::ended_state` (`ForgeKind::Review`, `ForgeState::Merged` maps to `Merged`, open or closed unmerged to `Open`, a failed read to `Unreadable`, empty locator to `NoReview`). **Reused from S-A2's `merged_outside` fact** (ST-216 §1 names it in `show`): the plan makes S-A2's read return `PrState` (or wraps it) rather than a second reader. Not a new reader.
- `digest_for(c, sheet_docs)`: replaces the two call shapes (`digest_of(&rec, docs_of(..))` and `digest_of(&c, "")`); `list` builds the sheet view (records slice already read, one `repo.head`, one blob read) for an old `sheet` entry with an empty stored digest only (RG-217-24, no forge).
- Catalogue: `view_props() -> Vec<Property>` returns the four optional properties with nested object schemas and a description each; `show_out()` and the `list` row schema both include it (DRY; same for `verb_row_schema()`, which S-A2's `session.list` row reuses, PD-10).

## 3. Where the forge/PR snapshot is read, and how `list` stays bounded

- `view.rs` never reads the forge (RG-217-15). The wiring reads it **before** `collect`, once per item: `show` one read; `list` one read per **live item with a non-empty review**, none for a final item, an empty `review` or a session principal (RG-217-29).
- Bound: sequential, in item order, inside the single `list` call, one read each (no cache, no thread, no dependency: finding 0.1), a per-`list` budget `LIST_FORGE_BUDGET_MS = 10_000` on the injected `Clock` (the remaining rows read `Unreadable`), a per-read deadline owned by the forge adapter (T-1 checks it exists; a stop if not) [DA-F12]. The read count is `<= live items with a review`, asserted by a counting sim forge (test in `chantier_view.rs`: 3 live+review, 1 final+review, 1 live without: exactly 3; second `list`: 3 more). A failed read is `Unreadable` for that row only; the others are unaffected (the loop never `?`s a read).
- Order of work in `list`: (1) one scope read of rows; (2) one `session` records read, grouped by `(project, name)` with `scope::is_of` in a `BTreeMap<(project, name), Vec<RecordFact>>` (RG-217-36); (3) per row decode, forge read if live and review non-empty, `collect`, `view`, `view_fields`. The forge read is the only await per row.
- Locks: `list` and `show` take **no** lock today (only `sessions.lock` in `agents_session.rs` and `agents_end`'s `lock(&data)` do); this story adds none, and the forge read holds none [DA-F20]. A merge landing between the reads is the RA-C2 "fact changed after the read" case, covered by RG-217-21.
- Risk carried to the contract: C polling `list` costs N forge reads per poll (CN-6, PD-8). `ponytail:` comment at the loop: "one forge read per live item with a review; a short-lived snapshot cache if polling cost shows".

## 4. Data flow per output field

| Field | Source facts | Function | Rules |
|---|---|---|---|
| `attempt` | `rec.attempt()` | `view` (copy) | 2 |
| `last_transition` | `rec.history.last()`, `rec.rev()` | `last_transition` | 2, 28 |
| `blocking.condition`, `detail` | `raised(f)` minus `skipped` | `view` (first remaining leads; the rest in `detail`) | 6, 7, 8, 9, 10 |
| `blocking.owner` | `Raised.owner`; `refusal.transient/id` for `launch_refused`; holder id for `working`; smallest story id for `prerequisite_open` | `cond` | 11, 14 |
| `blocking.since` | per-row source column of RG-217-7 (entry `at`, `lost_since`, `ended_at`, `started_at`, `observation_since`, fact `since`); absent if none | `cond` | 12 |
| `blocking.until` | `limit.until`, only on `limit_until` | `cond` | 13 |
| `actions` | `rec`, `facts.digest`, `records` (idle via `resume_sessions`), `refusal.id`, `patch_changed`, `pr` | `w_actions` (dry run `apply` x candidates) | 19, 20, 22, 24, 25 |
| `other_actions` | `rec.end`, `records` (named session), `question_open`, `actions` (resume); `session_verbs` from S-A2 | `other_actions` | 23 |
| `pr` (Q1) | S-A2's field, read not computed | wiring copies | 27 |
| `merged_outside` | `facts.pr == Merged` | `cond(2)` | 15 |

## 5. How the RG-217 rules map to modules

| Rules | Where | Tested in |
|---|---|---|
| 1..5 (wire shape, absence, order) | types in `view.rs`; conversion and catalogue schema in `agents_chantier.rs` | `view.rs` tests (types), `chantier_view.rs` (`conforms`, `check_catalog`), goldens |
| 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18 | `view.rs` only (`cond`, `skipped`, `view`) | `view.rs` (one test per row), `view_ties.rs` (tie table, XR-19 rows), `view_props.rs` (INV-A6, owner, detail) |
| 19, 20, 22, 25 | `view.rs::w_actions` | `view_props.rs` (RA-C1/RA-C2 over `transition::all()`), `view.rs` (literal lists) |
| 21 (external facts) | none: this is wiring behaviour of existing actions | `chantier_view.rs`, one test per row of the RG-217-21 table |
| 23 | `view.rs::other_actions`, guard rows from `reconcile.rs` | `view.rs` |
| 24 (digest) | `agents_chantier.rs::digest_for` | `chantier_view.rs` (old `sheet` entry, `list` = `show`) |
| 26, 28, 29 | `agents_chantier.rs` (`collect`, loops) | `chantier_view.rs` (counting sims, empty history, unreadable row) |
| 27 (`pr`) | S-A2; conditional task only if absent | goldens `20`, `24a`, `24b` |
| 30, 31, 32 | `crates/cli/tests/{golden,support/view_samples.rs}` | `chantier_view.rs` byte equality |
| 33, 34 | contract, order, zones | review |

## 6. Decisions and rejected alternatives

| Id | Decision | Rejected, why |
|---|---|---|
| AD-1 | One pure `view(&Facts) -> View`; wiring collects facts once per item. | A trait `FactSource` with a store-backed and a test impl: a port with two implementations that only differ by who fills a struct; the struct is the port. |
| AD-2 | `cond(i, f)` is one `match` on the index with 19 arms; `CONDITIONS[i]` names it. | One function per condition plus a registration list: a second list that can drift from `CONDITIONS` (the completeness test would have two things to check). |
| AD-3 | `W` actions come from `Chantier::apply` run on each candidate (clone per candidate). | A hand-written verb list per `RecordRow` (RA-C1 forbids; RG-217-20 oracle catches it). A new `admits()` in `chantier.rs`: a Full S-A1 file edit and a second entry point; deferred behind the `ponytail:` note. |
| AD-4 | `VerbRow` is one flat struct with one `Expects` struct of optional members. | A `BTreeMap<String,String>` for `expects` (loses types: `extend_cap` vs `confirm`); an enum per verb (a variant per verb for a 9-field row; the table in RG-217-19 is data, not a hierarchy). |
| AD-5 | Wire lists of objects (`actions`, `other_actions`), no JSON-line strings (PD-1). | JSON line per verb as for `cites`: only needed because `cites` is also an input; outputs allow object lists. |
| AD-6 | `Facts` has no `Default`; `later_absent` is the only constructor. | `#[derive(Default)]`: impossible with a reference field and would let a test forget a fact silently. |
| AD-7 | `list` reads the forge sequentially, once per live item with a review (PD-8). | `buffered(8)`: needs `futures` (a new dependency, stop 2). `list` without `merged_outside`: breaks AC-10 and the Needs-you list. A cache: not built, noted. |
| AD-8 | `view.rs` has its own `RecordFact`; the wiring maps `Rec` to it. | Taking `session::SessionFacts`/`Rec` into the view: couples a pure module to store-shaped types and makes property generators build store records. |
| AD-9 | One shared `view_fields()` and `verb_row_schema()` used by `show`, `list` and (S-A2, PD-10) `session.list`. | Separate encodings per action: AC-10 equality becomes a test of two encoders instead of a structural fact. |
| AD-10 | The golden files hold `{"list","show"}` halves; the test builds both from the same situation and diffs bytes; no regenerate mode. | A `BLESS=1` rewrite switch: it makes C's copies drift silently (Q3). |
| AD-11 | Item-level `other_actions` is the fixed five of the named session plus two `settle_*` rows on a final item with an open question (PD-12, DA-F01). | The v1 variable set per record without `resume`: ST-211 WK-23 and ST-210 N-69 would need amendments and `verbsOf` would differ from the session row. |
| AD-12 | Two PRs: A pure view, B wiring, goldens, contract (DA-F15). | One PR of 700-1 000 lines: the v1 estimate ignored the tests, the sims and the 36 goldens. |

## 7. How S-A2's rows are consumed (ST-216)

- `resume_sessions(&[HeldRec]) -> Held` and `resume_guard(item, records) -> Result<(), &'static str>` (ST-216 §2.1, "shared with S-A3") are called as is: `w_actions` maps `RecordFact` to `HeldRec` (`{id, attempt, lifecycle}`), calls `resume_sessions`, passes `Held` into `PilotEvent::Resume`. `resume` is listed iff `apply` accepts; RG-217-25 asserts it equals `resume_guard`'s `Ok`.
- `other_actions` rows: `reconcile.rs` exports the pure `session_verbs` (S-A2 amendment A1, RG-217-37; today ST-216 T-16 exports only `resume_guard`), the same function `session_list` calls; `view.rs` builds the five `VerbRow`s around it for the named session (name, label, `confirm`, `expects`) and mirrors `resume` from `actions`. **Never** widened or copied locally: a missing `session_verbs` is a stop (an amendment PR to S-A2's file). `[PILOT]` PD-10, PD-12, PD-13.
- `prerequisite(dep) -> Prereq` and `StoredRefusal` (`id`, `class_of` -> `transient`, `at`, `not_before`) feed `PrereqFact` and `RefusalFact`; `StoredRefusal::valid_for(current, holders, any_lost)` (three arguments, ST-216 RG-216-6 amended DA-1) is called by the wiring before filling `refusal` (the view trusts "already valid", RG-217-6). `merged_outside`: the S-A2 read becomes `PrState` (§2).
- Dev-visible risk: S-A2 is a plan at this writing. T-1 (plan) opens with "reread merged S-A2, rename to what is there"; a mismatch is an amendment to the pilot (CN-1..CN-11), never a local bend.

## 8. How later stories add a fact (S-A4, S-A5, S-A6)

A later story adds **one fact and one row test**, never a condition and never a second list:
1. Supply the field in `Facts` at the wiring (`collect`): e.g. S-A6 fills `request_open`, `delivery_failed`, `rejections`; S-A5 PR 2 fills `law_changed_since_plan`; S-A1's head compare fills `patch_changed`. The field already exists (RG-217-6), at its absent value until then.
2. Add a row to `ROWS` in `crates/agents/tests/view.rs` only if the condition did not exist; for the existing 19 the row is there, and the story adds a **wiring** test (the fact planted in the sim, `blocking` served) and a golden file switch (the sample moves from "injected" to "built from the store"; its bytes do not change).
3. A *new* condition id (rare, framing amendment) is one line in `CONDITIONS`, one arm in `cond`, one row in `ROWS`, one owner row: the completeness test is red until all four exist; the properties need no edit.
4. A new W `Kind` or verb is one line in `KIND_TO_ROWS` (or `NOT_OFFERED`) and one in `w_actions`' candidate list; the RA-C1/RA-C2 property needs no edit.

## 9. Test architecture

- **Pure tests**, `crates/agents/tests/`:
  - `view.rs`: the 19 condition rows (`ROWS: [(id, builder, leading)]`), completeness (`ROWS` ids == `CONDITIONS`), absent-fact test (S0 plus each later fact flips exactly its id), owner table, boundary rows (`limit` `NOW` vs `NOW+1`), `since` sources, literal action lists per situation, `other_actions` rows, `VerbRow` shape and `takes_note`/`confirm` tables, empty-history corner.
  - `view_ties.rs`: tie table (a)..(g) and XR-19 rows (a)..(i) from RG-217-8/9 with literal expected `condition`, `owner`, `detail`.
  - `view_props.rs`: `proptest` properties: INV-A6 over generated work items (events applied through `Chantier::apply`, including `amend`, non-pilot phases, `launch_exists`, `resume`, `back-<q>`, `reopen-<q>`) with a direct-`match` oracle written in the test; RA-C1/RA-C2 over `transition::all()` with `KIND_TO_ROWS`/`NOT_OFFERED` completeness and a **literal guard oracle** not calling `view`; `detail` invariants; owner regex; call-recipe conformance via `anvil_core::conforms` against the descriptor of `name` (the descriptors come from a small test-visible re-export or are rebuilt from the wiring in the CLI test: the plan picks; the pure side cannot see `descriptors()`, so this one property lives in `chantier_view.rs`).
  - `view_common/mod.rs`: builders (`at10_code_in_progress`, `all_validated`, `with_holder`, pinned timeline `T(i)`, `NOW`), shared by the three files.
- **Wiring tests**, `crates/cli/tests/chantier_view.rs` with `support/view_samples.rs`: golden byte equality (36 files), `show` = `list` halves, catalogue conformance (`check_catalog` and `conforms` of every golden), counting forge and store sims (RG-217-26, 29), digest equality (RG-217-24), later-facts-absent in production (RG-217-16), the six RG-217-21 external-fact rows, scenario 15 (F-ATLAS identities, `end` gives `ended`/`outside_cycle`), `pr` rows.
- **Fixtures.** Extended, none edited: F-STORE (`crates/cli/tests/support/mvp_store_snapshot.rs`, `fixtures/mvp/store/snapshot.json`, `crates/agents/tests/mvp_fault_launcher.rs`) is **used** by `support/view_samples.rs`, which adds `with_times(item, T)`, `with_review(item, locator)` and holder record shapes through the S-A2 store fields; `snapshot.json`/`expected.json`/`mvp_store_snapshot.rs` are not edited. F-ATLAS (`crates/agents/tests/common/atlas.rs`, `fixture_atlas.rs`) only for scenario 15's patch identities. New facts no fixture has are injected into `Facts` by the sample builder.
- **Wrong case per task** (planner lists it): a `HashSet` for `actions`; `detail` sorted alphabetically; `since: 0`; `Reserved` mapped to `launch_pending`; non-strict `now <= until`; `extend_cap` as bool; forge read for a final item; `history[att-1]` with `att == 0`.
- **Tests first** (`docs/decisions/tests-first-coder.md`): the story session writes `view.rs` as a skeleton (types, `CONDITIONS`, `todo!()` bodies) and all tests plus the 36 golden files; the fresh coder fills `view.rs` and the wiring and touches no file under `tests/` or `golden/`; the dispatcher checks `git diff --name-only <start>..HEAD`.
- **Local checks** (engine-first refonte, workflows off): `cargo fmt --check`; `cargo clippy -p anvil-agents -p anvil-cli --all-targets --all-features -- -D warnings`; `cargo nextest run -p anvil-agents -p anvil-cli --all-features --status-level fail`; `cargo test --doc -p anvil-agents`. No UI change, so no `npm test`.

## 10. Mandatory stops

Stop 0 (before the skeleton, DA-F17): the wire shape (PD-1, PD-2, PD-5, PD-6, PD-9, PD-12), PD-13 (ST-216 amendments A1..A4 applied) and ST-211/ST-210 amended for ms and the F-01 names. Stop 1: Full zones (`view.rs` named Full, `agents_chantier.rs`, `chantier.rs` for `option_label`, PD-14); the contract `docs/contract/ST-217.md` is signed by the pilot before merge of PR B (stop 3, new output rows; nobody but the pilot edits it). Stop 2: none expected (no new dependency). Stop 5: a PR over twice the size class. The coder neither writes nor edits the contract nor any test or golden.

## 11. Pilot decisions PD-1..PD-11: resolved or carried

| Id | Status in this architecture |
|---|---|
| PD-1 wire shape | **Carried** `[PILOT]` (stop 3); implemented as written (AD-4, AD-5); recommendation unchanged. |
| PD-2 ms | **Carried**; all times `u64` ms in `view.rs`, `Int` on the wire; no unit conversion layer. |
| PD-3 `ended` variants | **Carried**; `CONDITIONS` has the one id; variant stays `show.end`. |
| PD-4 owner of `ended` | **Carried**; `""` is the one empty owner, asserted by the owner regex property. |
| PD-5 bare ids in `detail` | **Carried**; `detail: Vec<&'static str>` makes a parameter unrepresentable. |
| PD-6 absence | **Carried**; typed `Option` and no `Null` in `Value`; the converter skips `None`. |
| PD-7 dry run over RA-W5 wording | **Carried**; `w_actions` is the dry run, no per-condition filter. Plan records the RA-W5 amendment note. |
| PD-8 `list` forge reads | **Carried**; sequential per §3, no dependency. |
| PD-9 `until` | **Carried**; `Raised.until` set only by row 12. |
| PD-10 session rows adopt `VerbRow` | **Carried** `[PILOT]` and an S-A2 coordination point; `verb_row_schema()` is shared so the adoption is one call there; widened by RG-217-37 A1..A4. |
| PD-11 `settle` | **Carried**; two arms (`settle_release`, `settle_keep`) in `other_actions` (DA-F10). |
| PD-12 five-entry `other_actions` | **New** `[PILOT]` (DA-F01): the fixed set of the named session; recommendation accept. |
| PD-13 ST-216 amendments | **New** `[PILOT]` (DA-F02, F06, F18): A1..A4; recommendation accept. |
| PD-14 `option_label` in `chantier.rs` | **New** `[PILOT]` (DA-F05): one Full edit; recommendation accept. |

## Objections to specs

- **O-1 RG-217-29 "at most 8 in flight".** Not achievable without a concurrency primitive and no dependency is available (finding 0.1). Sequential reads satisfy "at most 8" trivially. Proposed rewording: "one read per live item with a review, sequentially, no concurrency". The count test is unchanged.
- **O-2 RG-217-19, `Applied::Replay` and cost.** Building `Step.next` per candidate clones the record 20 times per item per call; acceptable now (finding 0.2), but if `list` of a large project is polled, a read-only `admits` in S-A1's file is the clean fix. Specs should record the `ponytail:` ceiling.
- **O-3 RG-217-20 call-recipe property placement.** "The input built from `option` + `expects` conforms to the descriptor named by `name`" needs the catalogue descriptors, which live in `crates/cli`; it is a wiring test, not a pure test. RG-217-3's "Property (generic)" must say so (the pure property keeps the shape and the `takes_note` table).
- **O-4 RG-217-30 36 golden files.** The table lists about 33 rows plus `21a2`, `24a/24b`, and the ties `t1..t5`; the file list in `zones.toml` fixes the names (`07b`, `20b`, `21a2`, `24a`, `24b`, `t1`..`t5` get names there). If the plan merges two of them, `zones.toml` is amended with them. Not a rule change.
- **O-5 RG-217-17 oracle language.** "exactly one of ..." is clearer as "the conditions of the other cases are not raised, except `session_lost` from an older attempt" (already said); no change, noted so the test author reads it once.
