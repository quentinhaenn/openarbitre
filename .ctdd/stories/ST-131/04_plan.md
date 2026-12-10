# ST-131: plan

Zone Full. Owner writes skeleton and all red tests in one commit; one fresh coder. Order T-1, T-2, T-3. Fixtures are the ones of ST-130 (`crates/ctdd/tests/laws/`).

### T-1 Sorts (AC-1, AC-2)
- Files: `crates/ctdd/src/sort.rs`, `tests/sort.rs`.
- Types: `Sort { Int, Decimal, Percent, Duration, Bool, Enum(BTreeSet<String>), Instant, List(Box<Sort>), Entity, Text, Numeric, FromCode }`, `Sorts(BTreeMap<String /*path or call*/, Sort>)`, `fn infer(&Law) -> (Sorts, Vec<Diagnostic>)`.
- RED (`tests/sort.rs`):
  - `pricing_sorts`: `discount` is `Percent`, `profile` is `Enum{Employee, Management}`, `quote` is `Entity`, `quote.final_price` and `quote.cost_price` are `Numeric`, `final_price` and `catalogue_price` are `FromCode`, `auto_discount` is `Percent`; no diagnostic.
  - `an_equality_with_no_evidence_is_from_code`: `\ensure a = b` with nothing else on `a` or `b` gives both `FromCode`, no diagnostic; `\ensure a = b \and a > 3` gives both `Int`.
  - `chantier_sorts`: `phase.state` is `Enum{Closed, InProgress, ToValidate, Validated}`, `phase.pilot` is `Bool`, `work_item.phases` is `List`, `note` is `Text`, `length(note)` is `Int`; `p.state`, `q.state`, `x.state` and `phase.state` are the one key `work_item.phases[].state`.
  - `runs_sorts`: `run.limit` is `Duration`, `usage_window.resets_at` is `Instant`.
  - `a_path_with_two_sorts_is_a_conflict`: `d > 50%` and `d > 2h` in one law give `sort_conflict` naming both lines.
  - `int_and_decimal_compare_other_pairs_do_not`: `x > 1.5` with `x > 2` is fine; `x > 50%` with `x = Draft` gives `sort_conflict`; `50% < 2h` gives `sort_mismatch`.
  - `minus_is_for_instants_only`: `a.at - b.at > 5s` passes and makes both instants; with `x > 3` and `y > 3` elsewhere, `x - y > 3` gives `arithmetic_refused`.
  - `enum_members_are_the_values_named`: a law naming `Draft`, `Sent`, `Signed` for `quote.status` gives exactly those three, sorted.

### T-2 Model and steps (AC-3)
- Files: `src/model.rs`, `tests/model.rs`.
- Types: `State(Vec<u8>)` (one member index per variable, list elements expanded), `Model { vars, steps }`, `fn build(&Law, &Sorts, len: usize) -> Model`, `fn initial(&Model) -> Vec<State>`, `fn next(&Model, &State) -> Vec<(Step, State)>`, `Step { rule: String, allow: usize, element: Option<usize> }`.
- RED (`tests/model.rs`, on `chantier.law`, states written as strings of `C/I/T/V`):
  - `initial_opens_the_first_phase`: lengths 0, 1, 3 give initial states `[""]`, `["I"]`, `["ICC"]`.
  - `next_of_ICC`: exactly `{"TCC", "VIC"}` (ToValidate when pilot, Validated plus next opened when not; `phase.pilot` unknown, both).
  - `reopen_closes_every_later_phase`: from `"VVT"`, `Validated -> InProgress` on element 0 gives `"ICC"`, on element 1 gives `"VIC"`.
  - `compound_moves_read_the_state_before`: law `\forall e \in l`, `\initial e.s = A`, `\allow e.s A \becomes B \and \forall x \in l \when x.s = B : x.s \becomes C`; from `"AA"` the step on element 0 gives `"BA"` (read after the step would give `"CA"`).
  - `an_unknown_guard_explores_both`: `\allow s A \becomes B \when ok(x)` from `"A"` gives the successor `"B"`; the same with `\when s = B` (an enum guard false before the step) gives none.

### T-3 Exploration and findings (AC-4, AC-5)
- Files: `src/check.rs`, `tests/check.rs`.
- Types: `Finding { code, rule: Option<String>, length: Option<usize>, path: Vec<Step>, guard: Option<String>, states: Vec<State> }`, `fn explore(&Law, &Sorts) -> Exploration { reached: Vec<usize> /*per length*/, findings: Vec<Finding> }`.
- RED (`tests/check.rs`):
  - `the_phase_cycle_is_coherent_up_to_8`: `chantier.law` gives no error and `reached == [1, 3, 5, 7, 9, 11, 13, 15, 17]` (brute-forced on 2026-12-10, `spike/chantier.law` header).
  - `the_v0_phase_cycle_breaks_its_invariant`: the per-phase law of v0 (fixture `chantier_v0.law`, `TR-01` without compound moves, `\initial phase.state = Closed`) gives `invariant_broken` on `INV-01` at length 1, initial state `"C"`, path empty (the first length where it breaks).
  - `an_invariant_break_comes_with_the_shortest_path`: a 3-state law `A -> B -> C` with `\invariant ... s != C` gives `invariant_broken`, path `[TR-01 allow 0, TR-01 allow 1]`.
  - `unreachable_and_contradiction`: a member named only in a `\forbid` gives `unreachable` for it; `\allow s A \becomes B` with `\forbid s \becomes B \given s \was A` gives `contradiction` naming both lines.
  - `terminal_states_are_listed_not_errors`: `A -> B` only gives `terminal` with states `["B"]`, no error.
  - `the_cap_stops_and_says_so`: a list law, members `A -> B -> C -> A` per element, `\bound 13` (length 13 alone reaches 3^13 = 1 594 323 states) gives `state_space_too_large` and the total reached is exactly `1_000_001` (the search stops on the first state past the cap). Watch its run time in a debug build.
  - `a_temporal_rule_arms_and_fires`: fixture `timed.law`: `\transition` on `g.status` with `\initial g.status = Pending` and `\allow g.status Pending \becomes Done`; `\temporal TMP-01` `\when g \created \expires_in 2h \unless g.status = Done \then g.status \becomes Expired`. Created armed: from `Pending` the successors are `Done` and `Expired`; from `Done` no firing; `Expired` is `terminal`.
  - `a_collision_is_refused`: `\allow s A \becomes B \and s \becomes C` gives `move_collision`.
  - `no_initial_is_not_explored`: a transition without `\initial` gives the warning `not_explored`.
  - `bound_header_changes_the_lengths`: `\bound 3` on `chantier.law` gives `reached == [1, 3, 5, 7]`.
  - `unreachable_is_judged_over_all_lengths`: `chantier.law` has no `unreachable` although length 0 reaches no member.
  - `same_law_same_findings`: two runs give equal `Exploration`.

Checks before push: `cargo fmt --check`, `make crate C=arbitre-ctdd`. Wrong case: drop the "guards read before the step" rule; `compound_moves_read_the_state_before` must fail.

Coder: Sonnet (hardest story of the epic). Receives the red commit, this plan, `lang.md` 4.3, 4.4, 9.3.
