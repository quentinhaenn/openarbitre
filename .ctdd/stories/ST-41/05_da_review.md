# Devil's Advocate review: ST-41, Shared memory (assert, read, search)

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read: `crates/core/src/item.rs` (`set_status`, `may_set_status`, `add_edge`, `create`), `crates/sources/src/git.rs`.

## Iteration 1 (plan v1): BLOCKED

### [BLOCKING] F-1 : Withdraw/restore and typed edges do not fit the frozen core
- **Axis**: Coherence, Regressions. **Source**: specs RG-ST41-3.1 and 1.1 (v1), `item.rs` `set_status` (`(Deleted, _) => status_final`; `may_set_status` creator or pilot only), `add_edge` (`name != "blocks"` refused, endpoints must be work items). **Tasks**: T-4, T-5.
- **Description**: v1 stores "withdrawn" as stored status `deleted` and memory relations as core `Edge`s. Core refuses both: `deleted` is final (no restore, AC-3.1), only the creator or the pilot may change status (AC-3.2 "any author"), and free edge names between knowledge are refused.
- **Proof**: the cited lines; matrix rows 9 (links), 23 to 25 cannot pass as planned.

### [MAJOR] F-2 : Locator paths reach git unchecked
- **Axis**: Security. **Source**: RG-ST41-1.3, 1.2 (fingerprints at write). **Tasks**: T-1, T-2. A caller-supplied path (`../`, absolute, leading `-`) goes to `hash-object` and a temporary index; nothing in specs or plan validates it.

### [MAJOR] F-3 : Read by id across scopes is in the specs but in no task
- **Axis**: Completeness. **Source**: RG-ST41-2.4, matrix row 21. **Tasks**: T-5 lists rows 14, 18, 26 only.

### [MAJOR] F-4 : Nearest-neighbour query is unbounded
- **Axis**: Edge cases. **Source**: RG-ST41-2.4, archi decision 7 (statement of up to 2,000 characters, each long term OR-expanded). **Task**: T-3.

### [MAJOR] F-5 : The index cannot hide withdrawn knowledge
- **Axis**: Completeness. **Source**: RG-ST41-2.1 (`include_withdrawn`), T-3 (columns `partition`, `id` only): the filter would be applied after pagination, so pages could be short or empty.

### [MINOR] F-6 : Which copy is "the caller's"
- **Axis**: Coherence. **Source**: RG-ST41-1.2, archi decision 8 (current directory). For an MCP server the working directory is the server's, not necessarily the session's. Not resolved; documented as a limit, see minor points in `arbitrations.md`.

### [MINOR] F-7 : Spoofable identity
- **Axis**: Security. `ARBITRE_SESSION` is declared, not proven; accepted by the threat model, `verified=false` shows it. Author text must be stripped of control characters (as ST-44).

Axes without flaw: Error cases (every refusal has an id), Over/under-engineering (formats and operations without consumer are already cut, A-1 and A-3), Completeness of properties PROP-1 to 4 (each has a task).

## Changes applied (iteration 1)
Specs: withdraw and typed edges in own records (D-8), locator validity, bounded neighbour query, rows 11b, 11c. Archi decision 1 rewritten. Plan v2: T-1, T-3, T-4 amended, row 21 in T-4. F-6, F-7: noted in `arbitrations.md` (minor).

## Iteration 2 (plan v2): PASS WITH RESERVATIONS

- F-1 to F-5 closed on re-reading: the core item stays `active`, nothing calls `SetStatus` or `add_edge`; the index carries `withdrawn`.
- [MINOR] F-8 : `is_work` filter stays the single exclusion point, but the new own-category records are never read by `items()` (they are not `arbitre/item`); the 1,000-item test in T-4 must include a withdrawn and an edge-heavy case. Reservation folded as one line in T-4 completion.
- [MINOR] F-9 : arbitration A-1 to A-5 change task scope if answered differently (A-1 adds confirm/correct and freshness rules; A-4 removes T-2; A-5 option B adds a core amendment). The plan holds the recommendations; the answers are cheap to apply before phase 6.
- No reservation touches the core: **no iteration 3**.

**Verdict: PASS WITH RESERVATIONS.**
