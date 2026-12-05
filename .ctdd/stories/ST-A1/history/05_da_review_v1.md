# Devil's Advocate review — ST-A1 (iteration 1, plan v1)

- Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md` v1; frame `.ctdd/cadre/04_plan.md` § ST-A1; codebase at `cf1cd60` (`crates/cli/tests/conformance.rs`, `crates/core/src/{lib,merge}.rs`).

## Global verdict
**BLOCKED.** The plan covers every rule of the specs, but the frozen conformance test would reject the first real module that creates an item (ST-05, ST-33), and two specification gaps leave the contract open on field changes and on restoring an edge.

## Findings

### [BLOCKING] F-1: Conformance check 4 refuses item writes by a module
- **Axis**: Regressions
- **Source**: `crates/cli/tests/conformance.rs` `checks_3_4_data_kept_and_namespace_isolated` (`assert_eq!(w, m.id, "… wrote outside its namespace")`); RG-STA1-7.1; `CONTRIBUTING.md` "Frozen contract" (conformance frozen); frame § Collisions (`conformance.rs`: F only, frozen after ST-A1).
- **Tasks**: T-4, T-5, T-10
- **Description**: after ST-A1, an action of `plan` or `agents` that creates an item writes records of module `arbitre` (`arbitre/item`, `arbitre/edge`) in the same apply. Check 4 asserts every write after the action belongs to the module's namespace. No task amends check 4, and the fake module never creates an item, so the conformance stays green in ST-A1 and turns red in ST-05 and ST-33, which may not edit the frozen test.
- **Proof**: check 4 compares `w.record.module` to `m.id` for every write; `apply_items` writes `RecordId { module: "arbitre", … }`.

### [MAJOR] F-2: Name clash `Status`
- **Axis**: Coherence / Regressions
- **Source**: `crates/core/src/merge.rs` (`Status { Present, Deleted }`), `lib.rs` (`pub use merge::*`), glossary row "projection … `Status` (`Present`, `Deleted`)"; archi interface `enum Status { Stored(StoredStatus), Unknown }` exported by `pub use item::*`.
- **Tasks**: T-1, T-2
- **Description**: two glob re-exports of `Status` from the crate root are ambiguous; every use of `arbitre_core::Status` (CLI `wiring/arbitre.rs` uses `Status::Present`) breaks or becomes ambiguous.

### [MAJOR] F-3: Who may change title, due date, recipient, parent of another module's item
- **Axis**: Completeness / Security
- **Source**: RG-STA1-6.1 covers `SetStatus` only; `ItemOp` has `SetTitle`, `SetDue`, `SetRecipient`, `SetParent` (archi); story US-6 ("no agent closes my decision"); RG-24.4 (send back = recipient change, pilot action of ST-44).
- **Tasks**: T-2, T-4
- **Description**: nothing says whether module `plan` may retitle or readdress a gesture created by `agents`, or reparent it. Since the rule is frozen here, leaving it open means a module can silently rewrite what the pilot authorises on (title shown on the go screen).

### [MAJOR] F-4: Restoring a retired edge can close a loop locally
- **Axis**: Edge cases
- **Source**: RG-STA1-2.3 (local edge closing a loop refused), RG-STA1-5.2 (`restore` sets `retired = false`); graph ignores retired edges.
- **Tasks**: T-3, T-4
- **Description**: retire B→A to break a loop A→B→A, then restore B→A: the loop is back by a local action, accepted without check. The loop check is planned for `AddEdge` only (`would_loop` in T-3, T-4).

### [MAJOR] F-5: Ill-formed stored item or edge at read
- **Axis**: Error cases
- **Source**: RG-STA1-1.1 (validity at write only); T-2 "record ↔ Item decoding"; ST-04 `revalidate` exists for merged data (glossary "Problem").
- **Tasks**: T-2, T-4, T-5
- **Description**: a record of `arbitre/item` with a missing title, an unknown type, a creator no longer in the build (module removed from a later build) or a non-JSON field cannot be decoded. The plan does not say whether `read_items` fails the whole call (one bad record would break every pile view and every `apply_items`), skips it, or reports it.

### [MINOR] F-6: Precedence between "module not enabled" and `pilot_only`
- **Axis**: Edge cases
- **Source**: RG-STA1-9.3; RG-ST04-2.2 (`not_enabled` pre-check runs first in `main.rs`).
- **Tasks**: T-8
- **Description**: `arbitre fake-a approve` with `fake-a` disabled: exit 4 or exit 1? Unspecified; tests may pin either.

### [MINOR] F-7: `arbitre.test.item` creates items as which module
- **Axis**: Coherence
- **Source**: T-5 ("creates items through a module view"); test actions are foundation actions (`arbitre.test.*`), not a `Module`; US-3 matrix #5 needs an item whose creator is `fake-a`.
- **Tasks**: T-5
- **Description**: a foundation test action has no module view; the disabled-creator case needs a fake-module item.

### [MINOR] F-8: CI-1 dependency stated twice, differently
- **Axis**: Coherence
- **Source**: T-12 "Deps: PR 2 merged (… can open as soon as PR 1 merges)"; frame: merge order PR 1 → PR 2 → CI-1.
- **Tasks**: T-12
- **Description**: open-after and merge-after should be stated as such.

## Axes without findings
- Over/under-engineering: RAS — no registry, no newtype, no hash; the read-validate-write race is named and lands on an already specified behaviour.
- Security (pilot actions): RAS beyond F-3 — `check_pilot` in one place, pre-parse refusal, defence in depth before `execute`.
- Completeness of frame completion criteria: RAS — each maps to a task.

## Recommendation
Back to the Planner: F-1 before anything; F-2 to F-5 in plan v2 (F-3 needs a rule in the specs). Minors folded in.
