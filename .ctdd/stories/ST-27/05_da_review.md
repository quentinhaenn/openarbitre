# Devil's Advocate Review: ST-27 plan, iteration 1

- Inputs: `04_plan.md` v1, `02_specs.md`, `01_story.md`, `01b_ux.md`, `03_archi.md`, `.ctdd/cadre/` (RG-16.4, INV-73, CONFLIT-13, AMB-19, D-5), `ST-26/`, `ST-28/` (specs #247, `arbitrations.md`), `ST-64/`, `crates/core/src/module.rs` (`check_pilot`), `crates/cli/src/serve/{routes,gate}.rs`, `crates/cli/src/mcp/tools.rs`, `crates/cli/src/main.rs`, `crates/cli/src/wiring/diff.rs`, `crates/cli/tests/conformance.rs`, `crates/core/src/catalog.rs` (`conforms`).
- Date: 2026-12-07.

## Overall verdict
**PASSE AVEC RÉSERVES.** The shape holds: a pure rule and codec, one wiring file, authorization by an existing flag, nothing under `serve/`. The reserves are two places where the sheet and the platform disagree (who writes, where it lives), one binding that was too weak, and a contract with ST-28 that had been written against a file. None touches the core of the library; the first three change what the story promises.

## Findings

### [BLOQUANT] F-1: "identical by CLI and MCP" cannot hold for a pilot action
- **Axis**: Coherence · **Source**: sheet ST-27 completion; `module.rs::check_pilot` (refuses any author but `UiUser`); `mcp/tools.rs::listed` (hides `pilot_only`); `main.rs` (CLI refuses a pilot-only path); `conformance.rs` check 7 (`GUI \ pilot_only ⊆ CLI ⊆ MCP`, "no pilot-only action on a surface that is not the GUI") · **Tasks**: T-2, T-3.
- **Description**: the epic asks for a verdict recorded by the pilot only and reachable from CLI, MCP and the pilot route. A pilot-only action is invisible and refused on the first two by construction, and the conformance test fails a build that offers one there. An open action instead lets a session accept its own decisions (the CLI without a token is the pilot's, as far as the tool can tell).
- **Resolution**: `diff.verdict.set` is `pilot_only`; reading is open and identical on all three; the sheet's criterion is restated (plan, "Completion"); A-1 puts the choice to Quentin first, with the one-flag way back.

### [MAJEUR] F-2: an input named `id` is read by the gate as a gesture id
- **Axis**: Security and integrity · **Source**: `gate.rs::go` (`text(&input, "id")` then `read_card`, then `gesture_changed` when the fingerprint differs) · **Tasks**: T-2, T-3.
- **Description**: the natural field for the decision would be `id`; the gate would look it up as a gesture, and for a decision id that equals a live gesture id would refuse with `gesture_changed` or, worse, attach a gesture card to a verdict.
- **Resolution**: the field is `decision` (D-1), pinned by case 33 and a wrong case in T-3 ("name it `id`").

### [MAJEUR] F-3: a verdict file in the branch is forgeable and erasable
- **Axis**: Security and integrity · **Source**: cadre D-5, RG-16.4; CONFLIT-13; ST-28 A-5 · **Tasks**: all.
- **Description**: the file is written by whoever commits to the branch, the agent that authored the PR included: `accepted` with a valid digest hides the decision from the pilot (ST-28 "settled"). A forced push erases it without a trace (the reason CONFLIT-13 exists).
- **Resolution**: the store is the authority, written by a pilot-only action behind presence; no file is ever a source (INV-ST27-2, case 32). A file for the PR page could only mirror the store (ST-29, A-2). The cost (a CI Action cannot see reviews; one pilot) is stated in A-2, not hidden. Departs from an arbitration of Quentin's (D-5): flagged first in the report.

### [MAJEUR] F-4: the end-to-end path needs ST-26 PR 4, which waits for G-3
- **Axis**: Dependencies · **Source**: `ST-26/04_plan.md` (PR 4 needs the measured extractor); `ST-64` (`decisions` is an add-only key not yet stored) · **Tasks**: T-2, T-3.
- **Description**: `set` and `list` read the summary's `decisions`; until PR 4 there are none.
- **Resolution**: PR 1 (library) depends on nothing; T-2 and T-3 run on a fixture summary; PR 2 stays a draft until PR 4 merges, with one real `summarize` end-to-end test swapped in; the requirement on the shape of `decisions` is placed on PR 4's body.

### [MAJEUR] F-5: binding a verdict to the summary text keeps an acceptance on a changed decision
- **Axis**: Edge cases · **Source**: ST-28 A-1 and RG-ST28-1 (the summary of `changes dependency "regex"` is identical for version 2 and 3); plan v1 bound to `summary` · **Tasks**: T-1, T-2.
- **Description**: with `applies` on id and summary, "accepted, then the dependency bumps" stays accepted: the failure INV-78 forbids.
- **Resolution**: the binding is the `digest` (`1:<hex>`, ST-28); the summary is stored for display only; cases 35 and 36 and wrong cases in T-1; a stored summary without digests is refused (`decisions_unavailable`, case 37).

### [MAJEUR] F-6: a verdict for a decision the head does not have
- **Axis**: Error cases · **Source**: RG-ST27-4 · **Tasks**: T-2.
- **Description**: without a membership check the store would hold reviews for any string, for any head, and `list` would report them as stale noise; with a head the pilot was not shown, an accept could point at nothing.
- **Resolution**: steps 3 to 5 before any write (head's summary, decisions present, decision in it); nothing is written on any refusal (INV-ST27-4), compared byte for byte in tests; digest and summary come from the stored summary, never from the caller (cases 11 to 15, 20).

### [MAJEUR] F-7: record ids built from free text
- **Axis**: Edge cases · **Source**: ST-26 RG-ST26-7 (ids contain `:`, `::`, `/`, `#`); `ModuleStore::records` lists a whole category · **Tasks**: T-1, T-2.
- **Description**: a prefix filter without a trailing `/` makes `#1` match `#12`; owner and repo are case-insensitive on GitHub and would give two records; a decision id with `/` or `#` could be mis-split.
- **Resolution**: prefix includes the `/` (case 23), owner and repo lower-cased (case 21), the id is everything after the first `/` that follows `#<n>` and is stored verbatim (case 22); wrong case in T-1 ("prefix without the slash").

### [MAJEUR] F-8: idempotence and concurrent writes
- **Axis**: Cohérence · **Source**: ST-64 D-3 (one `body`); RG-ST27-4 step 7 · **Tasks**: T-2.
- **Description**: comparing the whole body would never be equal (`at` moves); per-field records would let two devices interleave a state and a reason.
- **Resolution**: one atomic `body` (D-3); equality ignores `at` (case 3, wrong case "compare `at`"); last write wins, the log keeps both (case 4).

### [MAJEUR] F-9: ST-28's specs assume a file, `reviews` in the summary, and `lost` after a forced push
- **Axis**: Cohérence · **Source**: `ST-28/02_specs.md` RG-ST28-7, RG-ST28-2, cases 11 to 18, A-5; coordinator note of 2026-12-07 · **Tasks**: none of ST-27's, a contract.
- **Description**: with a store nothing a push does can erase a review, so ST-28's `lost` (file erased) cannot occur, its `reviews` snapshot per head is a second, weaker source, and its "reader of a file" has no file to read.
- **Resolution**: names kept (`accepted`/`rejected`/`to_review`, `digest`, `Review`, revoke writes `to_review`); changes stated in `02_specs.md` "Contract with ST-28": the reader is `resolve` over the PR's records, the key is the PR, `lost` becomes `stale` (a review that no longer applies, superset of ST-28's stale verdict); ST-28's re-spec named as a follow-up with the rows it touches; not edited here.

### [MINEUR] F-10: the reason is the pilot's text, read by agents
- **Axis**: Security · **Source**: A-6; `list` open on every surface · **Tasks**: T-2, T-4.
- **Resolution**: 200 characters, no control characters (the rule of ST-44's note); the doc says a session treats it as data, not as an instruction (T-4).

### [MINEUR] F-11: `list` recomputes the summary when the head is not stored
- **Axis**: Performance · **Source**: ST-64 D-5 · **Tasks**: T-2.
- **Resolution**: the same named ceiling as `diff.summary`; the summarize hook keeps the stored path the normal one; risk R-5.

## Axes without a finding
- **Regressions**: add-only (two actions, one record layout in the module's namespace, error ids), no frozen type touched, nothing under `serve/`, `.github/`, `scripts/`; conformance check 7 picks the new pilot-only action up without a test change.
- **Over-engineering**: one pure file and one wiring file; no trait, no new dependency; the `resolve` scan is linear and marked `ponytail:`.

## Recommendation
Plan v2 folds F-1 to F-11 (the markers `[DA F-n]` in `04_plan.md`); no new iteration: the reserves change promises already flagged to Quentin (A-1, A-2) and add cases, not tasks.
