# Devil's advocate review: ST-08

Read of `01_story` to `04_plan` against SPEC-US-7 and the code (`lib.rs` `add`, `item.rs`). Same session as the author's, read adversarially from the specs and code, not an independent process.

## Verdict
PASSE AVEC RÉSERVES. No blocking flaw; four points folded into the plan.

## Findings

### [MAJEUR] F-1 : Existing tests reuse one title
- **Axe** : Régressions. **Source** : `crates/plan/tests/*.rs` (`add` helpers default `title = "t"`, some with `minutes`). **Tasks** : T-2.
- A fixed-duration "t" followed by a "t" without minutes now gets a learned duration, so tests asserting the default may break.
- Plan: run the whole crate suite after T-2; fix tests by asserting what they meant (distinct titles), not by weakening the new rule.

### [MAJEUR] F-2 : Sum overflow and range of the result
- **Axe** : Cas d'erreur. **Source** : RG-7.1, `Extension::decode` accepts 1 to 2400. **Tasks** : T-1.
- A long history sums past `u32`. The proposal must stay within 1 to 2400 (RG-7.1: duration > 0).
- Plan: sum in `u64`; unit test with many 2400 and 1 corrections (result inside bounds).

### [MAJEUR] F-3 : "Never rewritten" has no direct test
- **Axe** : Complétude. **Source** : RG-7.3, case 9, AC-1. **Tasks** : T-3.
- Case 9 only tests a type edit. Also needed: after later corrections of similar items, the stored `fixed` and `proposed` durations of existing items read back unchanged (AMB-9).
- Plan: integration test reading back both after new corrections.

### [MINEUR] F-4 : Order independence across devices
- **Axe** : Edge cases. **Source** : PL sync (items merge per field). The history is a set; `propose` is a sum, so item order cannot change the result. State it in a unit test (shuffled history, same result).

### [MINEUR] F-5 : Undecodable extension
- **Axe** : Cas d'erreur. **Source** : `Pile::ext`. An item whose extension does not decode counts as no correction (same fallback as `Pile::ext`: defaults, origin proposed). Note in code.

## Axes without flaw
- Sécurité : RAS, pure function over the pilot's own data, no input crosses a trust boundary.
- Over/Under-engineering : RAS, one module, no new field, no dependency.

## Recommendation
Fold F-1 to F-3 in implementation (done in the tasks below); F-4 and F-5 are tests and a comment.
