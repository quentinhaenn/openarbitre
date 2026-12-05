# Functional specifications — ST-34: sources and reconciliation

## Traceability
- Source: `.ctdd/stories/ST-34/01_story.md` (US-1 to US-5); parent rules RG-19.10, RG-20.1 to 20.7, RG-22.7, RG-23.1 to 23.7, RG-21.7 (rule and bounded read; periodic call in ST-36); "Arbitrages de Quentin" sections of `.ctdd/cadre/` (binding); frozen contract of ST-A1 (`Forge`, `ForgeState`, `SourceFreshness`, `item::status`, `may_set_status`); ST-33 typed objects.
- Date: 2026-12-05. Status: v3 (v2 = DA iteration 1 folded; v3 = Quentin's arbitrations Q1 (b), Q2 (b), Q3 (c), see "Arbitrations" at the end).
- Rule ids `RG-ST34-n.m`; parent ids kept in brackets.

## Glossary

| Term | Definition |
|---|---|
| Gesture | An item of type `gesture` or `pending_decision` created by the agents module. |
| Main object / secondary objects | First / other `kind:locator[@version]` of a gesture. Readable kinds in V1: `code_review` (`owner/repo#n`), `ci_run` (`owner/repo/runs/n`); `other` is not readable. |
| Verifiable | `objects ≠ [] ∧ kind(main) ∈ readable` (RG-22.7). Computed on read. |
| Reading | `(object, result, at)` where result is a `ForgeObject` or a `PortError`, `at` the local clock when the call returned. |
| Closed object | `ForgeState ∈ {Merged, Closed}`; a finished CI run is `Closed`. |
| Source | Here: the forge `github`. Third-party source: yes (RG-20.2 a). |
| `A_source` | Max age of a reading, setting `sources.max_age`, default 120 s. |
| Budget | Max forge calls of one run, setting `sources.budget`, default 20. |
| Run | One execution of `refresh`: select, read within budget, reconcile, write. |
| Candidate | Active pilot-addressed gesture of form `by_hand` (never `decision`, never `authorize`, DA F-4) that **the pilot suspects done** with the pilot-only action `source suspect` (Q3 (c)). The tool never makes a gesture a candidate by itself; `sources.candidate_after` is dropped. |
| Flag | Separate fact "cites closed object `o`" attached to a gesture; never rewrites the gesture. |

## Specifications by user story

### SPEC-US-1: A gesture done at the forge leaves the stack
**Ref:** US-1.

**RG-ST34-1.1: Main object decides** `@Property` [RG-23.1, US-1/AC-1.1, AC-1.2]
- **Q2 (b):** a CI run counts as done only if it **passed** (`ForgeObject.passed`, foundation amendment, `CONTRIBUTING.md`); a finished but failed run leaves the gesture active, is not "closed" for flags either, and is not unknown. A review counts as closed when `Merged` or `Closed`.
- **Pre:** `g` active, addressed to the pilot, verifiable; a reading of `main(g)` younger than `A_source` succeeded.
- **External state:** object state at the forge. **Simulator:** `SimForge` (put, set_state, fail_next) + `SimClock` + call counter.
- **Formal:** `closed(reading(main(g))) → stored(g) = done, author = source:github` and `g ∉ pile ∧ g ∈ history`; `open(...) → g unchanged`. Closing is the only effect on `g`; its signed fields are never written.
- **Errors:** reading failed → RG-ST34-4.1 (unknown), nothing closed; `NotFound` → flag "not found at the forge" on `g`, nothing closed.

**RG-ST34-1.2: Third-party source only** `@Invariant` [RG-20.7, RG-20.2 b]
- **Formal:** `reconcile` produces `done` for a pilot-addressed `g` only from a reading of a source kind marked third-party and an object that is `main(g)`. A reading attributed to an agent-written source on a pilot-addressed `g` produces `deleted ("withdrawn by the agent", alert)`, never `done`. `recipient(g) = agent → done` allowed.
- **Errors:** none (total).

**RG-ST34-1.3: Idempotence** `@Invariant` [RG-20.1, US-1/AC-1.5]
- **Formal:** `reconcile(s, R) = reconcile(reconcile(s, R), R)` (same readings, same state: second application yields no op). One object read for several gestures costs one call.

**RG-ST34-1.4: Reopen** `@Property` [RG-23.7, AC-1.4]
- **Formal:** `stored(g) = done ∧ author(done) = source ∧ reading(main(g)) open → stored(g) = active ∧ alert "reopened at the forge"`. A `done` set by the pilot or the executor is not reopened by a reading (alert only). `deleted` is final.
- **Simulator:** `SimForge.set_state(Open)` after `Merged`.

**RG-ST34-1.5: Done outside the executor** `@Property` [RG-23.1, N-20, AC-1.3]
- **Formal:** `form(g) = authorize ∧ closed by source ∧ no execution taken for g → alert "done outside the executor"`. A reading received while `g` is `In execution` is kept aside and applied after the outcome, without this alert. (Execution states belong to ST-37; until it lands the "taken" fact is absent and the alert always fires for authorize gestures; recorded.)

**RG-ST34-1.6: Malformed objects** `@Invariant` [RG-20.6]
- **Formal:** a batch of citations is `valid ⊎ invalid`; every valid one is processed; every invalid one is skipped and listed in the run report. One malformed object never stops a run.

### SPEC-US-2: Purge of closed objects
**Ref:** US-2.

**RG-ST34-2.1: Secondary citation flagged** `@Property` [RG-23.3, AC-2.1, AC-2.3]
- **Formal:** `closed(o) → ∀ g active, o ∈ objects(g), o ≠ main(g) : flag(g, o)`. `closed(main(g)) → g done` (RG-ST34-1.1), flag irrelevant. A flag clears when `o` reads open again or when `g` leaves active. Citation is the parsed `objects` field only; command text is never scanned (it is signed).
- **Errors:** an object cited by many gestures is read once (RG-ST34-1.3).

**RG-ST34-2.2: Flagged gesture is never current** `@Invariant` [pain point 7, AC-2.2]
- **Formal:** `flag(g) ≠ ∅ → g ≠ current gesture ∧ g is not first in the pile's default order`, until the pilot answers (Q1). Exposed by a pure predicate `flagged(g)` that ST-06's ordering and ST-36's view call; ST-34 does not change ST-06's code.
- **Cross-lane:** the ordering effect itself belongs to ST-06 (merged or in flight); see [CONFLICT-ST34-4].

### SPEC-US-3: One grouped question
**Ref:** US-3.

**RG-ST34-3.1: One question, whole set** `@Invariant` [RG-23.2, AC-3.1, AC-3.2]
- **Formal:** `N = candidates; N ≠ ∅ → exactly one open question of key "already_done"` covering all of `N` in plain words (title, form, age); `N = ∅ → none open`. Set change updates the same item; a second one is never created, including on concurrent runs (deterministic id). `source suspect` adds to `N` and writes the question in the same atomic apply (actor pilot); a run retires it when `N` becomes empty (gestures closed elsewhere). A new question after an answer takes the next id `source-already-done-<n>` (a closed item cannot be reused).

**RG-ST34-3.2: Answers** `@Property` [AC-3.3, AC-3.4, RG-23.4]
- **Formal:** options `all_done` (every listed gesture done, author pilot, no caveat) and `none` (every listed gesture stays active and is no longer a candidate; `one_by_one` is dropped: with a pilot-made list it is the same as `none`). The answer is the `pilot_only` action `source answer` (author `UiUser`, CLI and MCP refused): in one atomic apply it applies the effect as the pilot, closes the question and updates the facts. `reconcile_source` itself never closes anything on the pilot's behalf (DA F-1). `by_hand ∧ pilot declares done → done at once` (RG-23.4): no extra step, no warning.
- **Errors:** a listed gesture closed meanwhile → skipped silently in the answer.

### SPEC-US-4: Honest unknown
**Ref:** US-4.

**RG-ST34-4.1: Derived unknown for gestures** `@Invariant` [RG-19.10, RG-20.4, RG-23.6, AC-4.2]
- **Formal:** `status(g) = unknown ⇔ stored(g) = active ∧ verifiable(g) ∧ (never read ∨ last attempt failed ∨ now − last_ok(source) > A_source)`. Never stored. An unknown gesture stays in the pile, marked, keeps blocking its targets (RG-19.3), is never presented as done or "nothing to do". Failure keeps all items and facts.
- **Note:** the frozen `item::status` derives unknown only for source-created items (RG-STA1-4.1); gestures are module-created, hence this separate pure function [CONFLICT-ST34-1].

**RG-ST34-4.2: Reading age** `@Invariant` [RG-23.5, AC-4.1, AC-4.3]
- **Formal:** `view(pile) carries age_oldest = now − min last_ok(s)` over sources having a verifiable active gesture; `pile = ∅ ∧ ∃ s : age(s) > A_source → "not up to date"`. The age motivates no refusal (RG-25.10).
- **Errors:** no source ever read → age "never read", state unknown.

### SPEC-US-5: Bounded cost
**Ref:** US-5; decision "when reconciliation runs" (Q-A2).

**RG-ST34-5.1: Triggers** `@Property` [AC-5.1, AC-5.4]
- **Formal:** a run starts only on the explicit action `source refresh` (CLI, MCP, GUI). A read of the pile never starts a run nor writes: it returns `due` (some verifiable active gesture has a reading older than `A_source`) and the reading age; the page calls the action when `due` (ST-36), a CLI read prints the age and a hint, no network call. No timer, no resident thread, no change trigger is created by ST-34 (DA F-2, F-3). Periodic calls while a page is open: ST-36, bounded here.
- **Simulator:** SimClock; idle-bench of ST-35 (`scripts/ci.d`): zero wakeups added.

**RG-ST34-5.2: Budget and order** `@Property` [RG-23.1, RG-20.5, AC-5.2, case 7]
- **Formal:** a run makes `≤ Budget` calls per source; objects read oldest-reading-first, objects never read first; unread ones keep their previous reading (and thus age out toward unknown). Per-call time limit 5 s (setting `sources.timeout`); a run never exceeds `Budget × timeout`. A display never awaits a run. 50 gestures at one display per second → calls bounded by budget and by `A_source` (an object younger than `A_source` is not re-read).
- **Errors:** quota or rate limit error from `gh` → treated as unreachable for the rest of the run (no retry storm), reading failed.

**RG-ST34-5.3: One run at a time** `@Property` [AC-5.3]
- **Formal:** a run requested during a run joins its result; two processes (serve and CLI refresh) never write contradictory results: writes are idempotent (RG-ST34-1.3) and applied in one atomic apply per run.

**RG-ST34-5.4: Only `gh`** `@Property` [RG-20.5, PROP-2, AC-5.5]
- **Formal:** every outgoing call of the forge adapter is `gh` with a fixed argument vector (never a shell), read-only verbs; locators validated by the ST-33 grammar before use; observer on the adapter sees only these calls. With the network cut, the adapter returns `Unreachable`, no other effect.
- **Errors:** `gh` missing or unauthenticated → `Unreachable`; unparsable output → `Failed`, reading failed.

### SPEC-US-6 (cross-cutting): where facts live
**RG-ST34-6.1: Source facts** `@Invariant` [F-4]
- **Formal:** a new disposition `arbitre/source` stores per source `(last_ok, last_attempt_failed, max_age)` and per gesture `(flags, closed_by_source_at, reading version)`; declared in `core/source.rs`, new file, one `mod` line. The author of source-driven writes is `System`; the closing is attributed to the source in the fact and the alert.

## Case matrix

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Morning after merges | Nominal | display | 8 gestes, 4 main objects merged, 2 unverifiable | 4 done and hidden, 2 in one question | 1.1, 3.1 |
| 2 | Main open | Nominal | reading open | gesture active | untouched | 1.1 |
| 3 | Secondary merged | Edge | reading merged | cited as secondary | flagged, not current | 2.1, 2.2 |
| 4 | Both main and secondary closed | Edge | readings | — | done | 2.1 |
| 5 | Forge down | Error | `Unreachable` | gestures known | all kept, unknown + last reading time | 4.1 |
| 6 | Run after outage | Nominal | forge back | unknown gestures | statuses recomputed, closes applied | 1.1, 4.1 |
| 7 | Reopen | Edge | merged → open | done by source | active + alert | 1.4 |
| 8 | Done by pilot, reading open | Edge | open | done by pilot | stays done, alert | 1.4 |
| 9 | Not found | Error | `NotFound` | — | flag, never done | 1.1 |
| 10 | Malformed object among ten | Error | batch | — | 9 processed, 1 listed | 1.6 |
| 11 | Same object in 5 gestures | Edge | one reading | — | one call | 1.3, 5.2 |
| 12 | 50 gestures, display each second | Edge | requests | budget 20 | ≤ 20 calls per run, display not blocked | 5.2 |
| 13 | Rate limit | Error | `Failed(rate)` | mid-run | stop run, remaining unread | 5.2 |
| 14 | Agent-written source closes pilot gesture | Error | deposit tool closes | pilot-addressed | withdrawn by the agent, never done | 1.2 |
| 15 | Two runs at once | Edge | two requests | — | one call set, one result | 5.3 |
| 16 | Idle | Edge | nothing | process up | no call, no wakeup | 5.1 |
| 17 | Empty pile, old reading | Edge | display | age > max | "not up to date" | 4.2 |
| 18 | Authorized gesture merged by hand | Edge | merged | authorize, no execution | done + "outside the executor" | 1.5 |
| 19 | Candidate set changes | Edge | pilot suspects another by_hand gesture | question open | same question updated | 3.1 |
| 26 | CI run finished, failed | Edge | `Closed`, `passed = false` | main object | gesture stays active, not flagged | 1.1 |
| 27 | Gesture never suspected by the pilot | Edge | 24 h passed, no object | by_hand | never in the question | 3.1 |
| 20 | CLI calls the answer | Error | answer by CLI | — | refused `pilot_only` | 3.2 |
| 21 | Hand gesture declared done | Nominal | pilot done | by_hand | done at once, no caveat | 3.2 |
| 22 | Write failure during apply | Error | store error | — | nothing written, facts unchanged, next run retries | 6.1 |
| 23 | Unanswered decision, old | Edge | 24 h passed | form decision, no object | never in the question | 3.1 |
| 24 | Authorisation without object, old | Edge | 24 h passed | form authorize, scope draft | never in the question | 3.1 |
| 25 | List read while stale | Edge | read | stale readings | store unchanged, `due` true, age shown | 5.1, 4.2 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-33 | Internal | gestures, typed objects, `arbitre-sources` crate | Blocking, merged |
| ST-A1 | Internal | `Forge`, `SimForge`, `SourceFreshness`, `ItemOp`, settings, `pilot_only` | Blocking, merged |
| ST-35 | Internal | `serve` seam `refresh.rs`, idle bench | Blocking, merged |
| `gh` | External | authenticated GitHub CLI | Unreachable if absent |

## Conflicts and ambiguities

| # | Rules | Description | Proposed resolution |
|---|---|---|---|
| CONFLICT-ST34-1 | RG-19.10 vs frozen `item::status` | `status` derives unknown only for source-created items; gestures are module-created. | RG-ST34-4.1: a separate pure function in `core/source.rs` taking the same freshness; frozen file untouched. Decided. |
| CONFLICT-ST34-2 | RG-20.2 a vs frozen `may_set_status` | A source cannot set the status of an item whose creator is a module. Closing a gesture "by the source" is refused by the frozen rule. | Architecture phase: close as the creating module through the agents wiring (no frozen amendment), the source named in the fact. Alternative: amend the closing rule. To decide in architecture. |
| CONFLICT-ST34-3 | RG-23.1 vs `ForgeObject` | A finished CI run cannot be told passed from failed (state is Open/Closed/Merged). | Decided Q2 (b): `ForgeObject.passed` added (amendment). |
| CONFLICT-ST34-4 | RG-ST34-2.2 vs ST-06 | The ordering rule lives in ST-06's code; ST-34 only exposes the predicate. | Predicate in `core/source.rs`; ST-36 composes. Recorded. |
| AMB-28 | RG-23.2 | "candidate" undefined. | Definition in the glossary, Q3. |
| AMB-ST34-1 | pain point 6 | "branch deleted", "secret set" cannot be read. | Out of scope; they stay in the grouped question. |

## Candidate invariants (C-TDD synthesis)

### @Invariant
- `INV-ST34-1`: only a third-party source reading a main object produces done on a pilot-addressed gesture — RG-ST34-1.2 (INV-156)
- `INV-ST34-2`: reconciliation is idempotent, an object is read once per run — RG-ST34-1.3
- `INV-ST34-3`: a malformed object never stops a batch — RG-ST34-1.6
- `INV-ST34-4`: flagged gesture is never current nor first — RG-ST34-2.2
- `INV-ST34-5`: exactly one "already done?" question over the whole candidate set — RG-ST34-3.1
- `INV-ST34-6`: unknown derived, never stored, keeps blocking — RG-ST34-4.1 (INV-91 to 93)
- `INV-ST34-7`: reading age on every pile view; empty + stale = "not up to date" — RG-ST34-4.2

### @Property
- `PROP-ST34-1`: closed main object ⇒ gesture done, hidden, in history — `SimForge` + `SimClock` — RG-ST34-1.1 (PROP-25)
- `PROP-ST34-2`: reopen restores active with alert — `SimForge` — RG-ST34-1.4 (PROP-26)
- `PROP-ST34-3`: secondary citation flagged — `SimForge` — RG-ST34-2.1 (PROP-30)
- `PROP-ST34-4`: unreachable forge ⇒ all kept, unknown, last reading time — `SimForge.fail_next` — RG-ST34-4.1 (PROP-27)
- `PROP-ST34-5`: calls ≤ budget; younger readings not re-read; display not blocked — call counter — RG-ST34-5.2 (PROP-31)
- `PROP-ST34-6`: no call, no wakeup at rest, a read leaves the store unchanged — idle bench + store comparison — RG-ST34-5.1 (PROP-32)
- `PROP-ST34-7`: `gh` is the only outgoing path — observer — RG-ST34-5.4 (PROP-2)

## Questions for Quentin

- **Q1: what happens to a gesture that cites a merged review only as a secondary object?** (a) Keep its place, show a note "cites a merged review". (b) Keep it, never as current gesture or first until you answer, and add it to the grouped "already done?" question. (c) Hide it until a session redeposits. **Recommendation (b)**: pain point 7 was exactly a stale action on top; (c) hides real work.
- **Q2: a CI run that finished but failed: is its gesture done?** (a) Yes, finished means done (only possible with the current forge port). (b) Only if it passed: needs one field added to the frozen forge port (an amendment in ST-A1's contract, small). **Recommendation (a)** for V1: gestures with a CI run as main object are rare, and the limit is displayed; revisit with (b) if it bites.
- **Q3: which gestures nobody can verify go in the "already done?" question, and when?** (a) All, as soon as deposited. (b) Those still open after 24 hours (setting). (c) Those you flag by hand. **Recommendation (b)**: (a) re-creates "everything arrives at once" (pain point 1).

Minor points decided (recorded): max age 2 min, budget 20 calls, timeout 5 s, one run at a time; closing mechanism left to architecture (CONFLICT-ST34-2).

## Arbitrations (Quentin, 2026-12-05, binding)

- **Q1 (b)**: a gesture citing a merged review only as a secondary object is never current or first and joins the grouped question. In this version it is flagged (RG-ST34-2.1) and never current; it joins the grouped question only if it is `by_hand` and the pilot suspects it (Q3 (c) prevails: the tool never adds a gesture by itself).
- **Q2 (b)**: only a passed CI run counts as done; `ForgeObject.passed`.
- **Q3 (c)**: only gestures the pilot flags with `source suspect` (pilot-only) go into the grouped question.
