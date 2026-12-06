# Devil's Advocate review: ST-42, Shared memory (vocabulary, contradictions, freshness)

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read: `crates/core/src/item.rs` (`apply_items`, `create`, `choose`, `may_set_status`, `valid`), `crates/memory/src/{validate,ops,record}.rs`, `crates/cli/src/wiring/{arbitre_memory,arbitre_pilot,agents_session}.rs`, `crates/cli/src/call.rs`, `crates/sources/src/git.rs`.

## Iteration 1 (plan v1): BLOCKED

### [BLOCKING] F-1 : A question and its item can disagree, and the guard misses `reopen`
- **Axis**: Coherence, Régressions. **Source**: specs RG-ST42-2.2 ("one open question per key"), RG-ST42-2.5 (guard on `item.choose` and `item.done`); `arbitre_pilot.rs` (pilot actions `item.done`, `item.reopen`, `item.choose`); `item.rs` `may_set_status` (`Actor::Pilot` may set any status); archi decision 7 ("derivable from the item id suffix, or a single `records` read"). **Tasks**: T-4, T-6.
- **Description**: INV-ST42-4 and -5 can be violated through existing pilot actions: `item.reopen` on an answered question shows it again with no open record; `item.done` is guarded but the item can also be closed out of band. A record `open` with a non-active item means no question the pilot can see, and reconcile (keyed on records) believes it exists. The mapping from the item id the interface knows to the question record is left open in the archi and absent from the plan; `answer` has no defined input id.
- **Proof**: specs RG-ST42-2.5 lists two actions out of three; no spec or task defines the behaviour when the item is not active while the record is `open`; matrix has no row for it.

### [MAJOR] F-2 : A failed question write refuses the assertion
- **Axis**: Cas d'erreur, Cohérence. **Source**: specs RG-ST42-2.2 (error: "refused whole, `memory_reconcile_failed`"); ST-41 `02_specs.md` INV-ST41-1 and `01_story.md` AC-1.5 ("never refused for a typing reason"); RG-ST42-2.2 itself ("`contradicted` is derived and never waits for the question"). **Task**: T-4.
- **Description**: a session's finding is lost because a side effect meant for the pilot could not be written, although the derived state is correct without it and `reconcile` repairs it.
- **Proof**: the two statements of the same rule contradict each other; the ST-41 invariant says an assertion is refused only for its own reasons.

### [MAJOR] F-3 : Free names reach the pilot's stack, the vocabulary and the threshold
- **Axis**: Sécurité, Edge cases. **Source**: `validate.rs` (`kinds`, `edge_name`: trimmed and non-empty only; no length, no control characters; "Debt" and "debt" differ); specs RG-ST42-1.2 and D-6 (title "Add <name> to the vocabulary?"); `item.rs` `valid` (title only non-empty, no bound). **Tasks**: T-1, T-2, T-4, T-6.
- **Description**: a session-chosen string of any size or with line breaks becomes an item title shown to the pilot and listed by `item list` to every other agent (an injection channel), becomes a vocabulary entry name, and variants of one name never add up to `N`.
- **Proof**: the cited validators; no spec or task bounds or normalises names.

### [MAJOR] F-4 : "The project of the session's repository" has no identity rule
- **Axis**: Edge cases. **Source**: specs RG-ST42-4.1; `arbitre_memory.rs` `evidence` (matches `r == top || folder name`); `agents_session.rs` (`ask.repo` is passed as given to `head` and `worktree_add`); ST-41 `set_project` (entries any name without `:`). **Tasks**: T-5, T-7.
- **Description**: `/work/r`, `/work/r/`, a relative path, a symlink or a folder name are the same repository to a human and different strings; a legitimate session gets `memory_no_project` or, worse, is bound to the wrong project. No matrix row covers a removed copy either (session cleanup, ST-39).
- **Proof**: no rule in specs or plan; matrix rows 44 to 52 use one spelling.

### [MAJOR] F-5 : Verified identity and binding are not a one-liner in this wiring
- **Axis**: Cohérence, Under-engineering. **Source**: archi decision 6 ("calls `agents_session::caller` (already `pub(super)`)", "`Rec` gets a `repo` field"); `agents_session.rs` (`caller` takes a `ModuleStore` of module `agents`; `Rec` fields private); `arbitre_memory.rs` (`Env` holds a `SqliteStore`, no `Context`); `call.rs` (`caller()` returns a bare string). **Tasks**: T-5, T-7.
- **Description**: the call cannot be written as planned; the case where the `agents` module is not in the build is not handled; `Rec` has no `copy` accessor either.
- **Proof**: signatures cited.

### [MINOR] F-6 : Matrix rows without a task
- **Axis**: Complétude. **Source**: specs matrix rows 14, 38, 40; plan T-1, T-5 completion lists. INV-ST42-10 maps to T-5 but its row 38 is not in T-5.

### [MINOR] F-7 : Where a class name can come from is unsaid
- **Axis**: Complétude. **Source**: RG-ST42-1.2 ("uses `n` as a kind or an edge name"); `ops.rs` (`kind_of` target is a free string, not a record). The counting view of T-2 cannot be built without it.

### [MINOR] F-8 : Output types and ST-41 / ST-38a tests
- **Axis**: Régressions. **Source**: ST-41 `arbitrations.md` A-2 ("the field exists so agents' code does not change at ST-42"); `arbitre_memory.rs` `summary_row` (`freshness`, `contradicted` are strings); RG-ST42-3.5 (`contradicted` "with the question id"); ST-38a watched-list tests. Types unspecified; tests to rewrite not named.

### [MINOR] F-9 : `tbox-entry` repeats what `tbox-version` holds
- **Axis**: Over-engineering. **Source**: archi decision 1 (entry "as last written" plus versions plus refusals in entries); `AGENTS.md` DRY (one source of truth per fact). Two writers for one fact, and the fold already exists.

### [MINOR] F-10 : Smaller gaps
- **Axis**: Complétude, Sécurité. **Source**: `ops.rs` `withdraw`, `withdraw_edge` use `apply_local`, the plan hooks reconcile into them without saying they change path; `reconcile` missing from the bound-session action list (RG-ST42-4.1); a contradiction can be reopened at will (K-14 analogue, flood accepted under Q-M2 but not written).

### [MINOR] F-11 : Folder fingerprints and untracked files
- **Axis**: Edge cases. **Source**: `git.rs` `tree_of_copy` (`git add -- path` on a scratch index: untracked, non-ignored files count) against `Place::Default` (`ls-tree`: committed only). Folder-level statements can read `to_recheck` from build debris.

Axes without flaw: Complétude of properties (PROP-ST42-1 to 5 each have a task), Over-engineering of the plan size (three PRs, A-7 asks the split question), Régressions on the core (untouched), Cas d'erreur of git (unreadable repository handled, never `up_to_date`).

## Changes applied (iteration 1)

Specs v2: RG-ST42-2.2 liveness rule and `mq-<record>-<generation>` item ids, failed question write never refuses (D-4), RG-ST42-2.5 guard on `reopen`, RG-ST42-1.5 names (normal form, well formed, name sources), RG-ST42-4.1 repository identity by canonical path and removed copy, RG-ST42-3.5 string output types, rows 53 to 58, D-1 (no `tbox-entry`), D-11, D-12, `memory_reconcile_failed` removed. Archi: decisions 1, 2, 4, 6, 7 and the risk table. Plan v2: T-1, T-4, T-5, T-6, T-7 amended, rows assigned (F-6), ST-41 and ST-38a tests to rewrite named (F-8).

## Iteration 2 (plan v2): PASS WITH RESERVATIONS

- F-1 to F-5 closed on re-reading: the three item actions are guarded, a non-active item reopens the question as a new generation, a failed question write no longer refuses, names are normalised and bounded before any title, binding uses canonical paths, `proven` replaces the `Rec` change.
- F-6 to F-11 folded (rows assigned, sources named, output types fixed, one record kind, `apply_items` path named, folder-fingerprint ceiling written as D-12).
- [MINOR] F-12 : the retry on a taken question id cannot rely on an error id. **Source**: `item.rs` `create` returns `invalid("item id ... is empty or taken")` (a generic `invalid` refusal, not a stable id). Reservation for T-4: decide "taken" by reading the item state before and after the failure, not by matching the message; the probe of R-1 covers it.
- [MINOR] F-13 : two arbitrated deviations from the frame (no `tbox-entry` record, row 12 without a parent) are written in `arbitrations.md`; the plan holds the recommended option and a different answer is cheap before phase 6.
- No reservation touches the core: **no iteration 3**.

**Verdict: PASS WITH RESERVATIONS.**
