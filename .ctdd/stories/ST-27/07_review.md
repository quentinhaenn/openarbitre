# Review: ST-27, accept or reject each decision

## PR 1: the verdict rule and record (T-1, `crates/diff/src/verdict.rs`, Full)

Verdict: APPROVED (after one fix, below). Skills run: `reviewer` and `ponytail:ponytail-review`, checklist applied to the diff.

### Conformity to specs
| Rule | Status | Notes |
|---|---|---|
| RG-ST27-1 (key, body, validity) | covered | `key`, `prefix`, `parse_key`, `to_body`, `from_body`; cases 1, 2, 5, 21, 22 (round trip both ways), 23, 30 |
| RG-ST27-2 (reason) | covered | `valid_reason`; cases 18, 19; reason on `to_review` refused by `from_body` |
| RG-ST27-3 (resolve) | covered | cases 24 to 29, 35, 36; property 34 (INV-ST27-1: nothing dropped, `stale` sorted) |
| INV-ST27-3 (id and digest) | covered | cases 26, 35, 36, and a same-digest-other-id test |
| `from_body` rejections listed in the plan | covered | missing key, extra key, bad state, head 39/41/uppercase, `to_review` + reason, id without decision part |

Cases 25 (forced push, unchanged) is not a separate test: the head is not an input of `resolve`, so it is case 24; a duplicate test was deleted as hollow.

### Findings
- [MINOR, fixed] `REASON_MAX` was `pub` with no caller: made private (ponytail `yagni`).
- [MINOR, kept] `resolve` returns the named structs `Judged` and `Resolved` instead of tuples (RG-ST27-3 gives the shape, not the type): readable for PR 2's wiring; no extra logic.
- [MINOR, kept] `from_body` also refuses a negative `at` (not in RG-ST27-1; `at` is milliseconds from a clock). Reader-side only, never refuses what `to_body` writes.
- [MINOR, kept] Duplicate reviews of one decision (cannot happen: record ids are unique): the first applying one is used, the others go to `stale`, so the sum of INV-ST27-1 holds even then.
- Ponytail: `Lean already` apart from the fix; one `ponytail:` comment (linear scan in `resolve`), as planned.

### Wrong cases tried (each run, test failed, code restored)
`applies` on id only (cases 26, 35 fail); on digest only (same-digest-other-id fails); prefix without trailing slash (case 23); reason bound 201 (cases 18, 30); `stale` unsorted (case 29, property 34); `to_review` dropped from `stale` (case 29, property 34); reason kept on `to_review` (case 5); key not lower-cased (cases 21, 23); negative `at` accepted (case 30).
Not tried: `applies` on summary (no summary parameter exists; case 36 pins the behaviour).

### Mutation
Suspended (sprint v4.1). Catch-up: `crates/diff/src/verdict.rs` (Full, 85 %).

## PR 2 (wiring: `diff.verdict.set`, `diff.verdict.list`)

Verdict: APPROVED, draft until ST-26 PR 4.

### Conformity
RG-ST27-1 (`verdict_unreadable` in `revalidate`), RG-ST27-4 (set grammar, digest and text taken from the stored summary, idempotence ignoring `at`), RG-ST27-5 (list, pure read) and the `pilot_only` rule are covered by `diff_verdict_tests.rs` (17), `serve/tests_verdict.rs` (4) and `tests/diff_verdict.rs` (5). T-2 to T-4 done.

### Findings
- [MINOR, kept] Case 17: `state` is a string, so a bad state is `verdict_invalid`, not `input_invalid` (the catalogue refuses `_` in enum values). Decision by the pilot: stays a string.
- [MINOR, kept] Case 10: GET of a pilot action is 405; POST on the generic route is `presence_required`.
- [MINOR, kept] `set` and `list` cannot write end to end until ST-26 PR 4 (`decisions_unavailable`); `ask`/`record`/`document` take the summary as a `Value` so module tests can feed a fixture.
- [MINOR, open] Wrong case that survived: `list` also calling `set`. Not catchable end to end before ST-26 PR 4; INV-166 end-to-end test lands with it.
- Ponytail: no helper duplicated (`head_ok`, `descriptor`, `summary` reused); no cut found beyond the test volume, which is the specified matrix. Lean already.

### Wrong cases tried (each run, test failed, code restored)
`pilot_only` false (7 tests); input field renamed `id`; `summary` accepted as input; `at` compared in idempotence; `decision_unknown` removed; prefix without `/`; reason kept on `to_review`; digest taken from summary text; idempotence disabled; `revalidate` skipping verdict records. Survived: see above.

### Mutation
Suspended (sprint v4.1). Catch-up: `crates/cli/src/wiring/diff_verdict.rs` (Std, 70 %).
