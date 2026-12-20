# Phase 8 review — ST-207 PR 1a (pure interpretation core)

Scope: `crates/diff/src/interpret.rs`, `crates/diff/src/lib.rs` (+1 line), `crates/diff/tests/interpret_{policy,validate,record}.rs`, `interpret_common/mod.rs`, `fixtures/interpret/answer-valid.json`. Against `02_specs.md` Part B (RG-ST207-18..26), RG-7..13, RG-33/34, RG-46, and `04_plan.md` T-1..T-4.
Head reviewed: `ce5010c2`. Two passes: (A) correctness and data policy, (B) over-engineering.

## Verdict

**Changes requested, small.** Two fixes before merge (F-1, F-2), both a few lines with one test each; one test gap to close (F-3). The rest is minor or for wave 2. The validator is hard: every hostile answer tried is rejected whole, the floor cannot be lowered by the answer, the recorded request is the sent bytes by construction (`Built.bytes` is the only string; the record stores it and hashes it). 65/65 interpret tests green.

## Findings

| F | Severity | Where | Finding | Fix |
|---|---|---|---|---|
| F-1 | **Major** (data policy, fails open) | `interpret.rs:174-176`, `:207` | A `Fragment` or `ContextExcerpt` with `path: None` skips both `path_invalid` and the deny-list and is sent. Probe: `frag(".env", "canary")` with `path = None` -> canary in stdin, `withheld` empty. The request item also lacks its required `path` key (JSON shapes: `fragment {id, kind, path, side, line, text}`). The only test on absent paths (`an_absent_path_is_fine_for_a_rationale_but_an_empty_one_is_not`) covers a rationale, never a fragment. Wave 2 callers always pass a path, but the gate is the builder, not the caller. | Withhold `path_invalid` when the kind is `Fragment`/`ContextExcerpt` and `path` is `None`; one test (canary absent, reason `path_invalid`). |
| F-2 | **Major** (V10 weaker than the rule) | `interpret.rs:472-480` | `range` is bounded only when the cited item has its own `range`; otherwise the bound is `(1, i64::MAX)`. Probe: evidence on fragment `f1` (line 10) with range `1..999_999_999` accepted; a range on rationale `r1` accepted. V10 says "lies inside the cited item's own range": an item with no range has nothing to lie inside. In wave 2 a range drives support resolution and excerpt display, so the model could point at lines it was never sent. | Accept `range` only on an item that has one (`context_excerpt`); or, if fragments must take one, bound it to `[line, line]`. Reject otherwise (`V10 …range`). One test each way. |
| F-3 | Minor (test gap) | `interpret_policy.rs:306` | The case-insensitive deny-list (`to_lowercase`, `interpret.rs:135`) is untested: removing it leaves all 65 tests green (M6). The choice itself is right (macOS and Windows file systems are case-insensitive; stricter than the spec, accepted). | Add `.ENV`, `Secrets.TOML`, `.Git/config` to `denied`. |
| F-4 | Minor (pilot point, P-2 list) | `interpret.rs:109-122` | Deny-list gaps found by probe, all sent: `id_ecdsa`, `id_dsa` (real private keys, not in the signed list), `id_rsa ` (trailing space), a directory named `.env/` (`.env/prod`), lookalikes (`.еnv` Cyrillic e, `x.pem` + U+200B, `transcrіpt.md` Cyrillic i). Traversal and encoding tricks are covered: `./.env`, `src//.env`, `a/./.ssh/k`, `..`, NUL, backslash, `~`, drive, leading `/` all withheld. Lookalike names are not files tools load as secrets: accept under the existing `ponytail:` ceiling. | Propose to the pilot adding `id_ecdsa`, `id_dsa` (or prefix `id_` minus `.pub`) and `.env` as a component. No code change without the pilot (signed list). |
| F-5 | Minor | `interpret.rs:188-189`, `:637-639` | Two fragment candidates with the same id give two request items with one id; the validator's id map keeps the last (range bound and kind taken from it). Caller bug, not reachable from the model. | Withhold the second (`duplicate_id`) or debug-assert. Optional. |
| F-6 | Minor | `interpret.rs:263-268`, `:614` | `validate` and `outcome` are `pub` over `&Value` and panic (`unreachable!`) on a request without `items`. | Take `&Built` (the only valid source of a request), or return `V1`. |
| F-7 | Minor | `interpret.rs:752-755` | Run cost sum `a + n` unchecked: overflow panics in debug on hostile envelope costs (parsed in 1b). | `checked_add`, `None` -> `"unknown"`. |
| F-8 | Info, wave 2 | `interpret.rs:405-413` | Statement text rejects `Cc` controls only; bidi overrides (U+202E) and zero-width characters pass (spec-compliant). | Cover in RG-ST207-47 (T-11 renderer): render or strip `Cf`. |
| F-9 | Info, wave 2 | `interpret.rs:692-718` | `outcome` returns the answer unfloored; `apply_floor` is a separate call wave 2 must not forget. | Either fold the `Full` set into `outcome`, or a wave 2 test that a `Full` fragment decision comes out `high` end to end. |
| F-10 | Info, spec | `02_specs.md` RG-24 example | The example request shows `pr.title`; the rule text says the title is an item only. Code follows the rule text (right call). Rationale ids sort lexicographically (`r10` before `r2`): deterministic, cosmetic. | Fix the example in the specs. |
| F-11 | Nit (boy scout) | `interpret.rs:2` | Module doc still says "Skeleton: every body is `unimplemented!()`". | Delete the line. |

Strictness choices checked: case-insensitive deny-list (stricter, keep; F-3 test); V11 checked first (cheap reject of a huge answer before any traversal; only changes the reported check id; keep); evidence range only when the cited item has one (a hole, F-2). Hostile answers: huge (V11), nested unknown keys (rejected at the first closed key set, never traversed; `decode` caps depth at 32), wrong types at every field, fragments not in the request or only in free text (V5), duplicate ids (V4), `d-../x`, `../../etc/passwd`, `$(rm -rf /)` (V4/V7/V10, used only as keys), `verdict`/`review` keys (V4), `measured: true`, `observed` basis: all rejected whole with zero decisions. The answer cannot lower the floor: the `Full` set is caller input and `max` never lowers. Canary tests are not vacuous: each pairs the forbidden canary with a control canary that must be present.

## Wrong cases tried

Each mutation applied to `interpret.rs`, `cargo nextest run -p anvil-diff --all-features -E 'binary(/interpret/)'`, then `git checkout`.

| # | Mutation | Result |
|---|---|---|
| M1 | `.env` prefix -> exact `.env` | red: `deny_list_withholds_each_listed_path` |
| M2 | V5 fragment membership check removed | red: 5 tests (`v5_*`, `v12_a_withheld_fragment_cannot_be_cited`, record mapping) |
| M3 | request cap `>` -> `>=` | red: `the_request_cap_is_200_000_bytes` |
| M4 | floor dropped | red: `floor_raises_…`, `i1_obeyed_injection_…` |
| M5 | floor lowers non-`Full` decisions to `normal` | red: `floor_raises_a_full_zone_decision_to_high_and_never_lowers` |
| M6 | `to_lowercase` removed | **survived** (F-3) |
| M7 | V10 range bound skipped | red: `v10_range_lies_inside_the_cited_excerpt` |
| M8 | memory-note kind gate off | red: 2 policy tests |
| M9 | V11 size cap off | red: `v11_the_answer_is_capped_at_262_144_bytes` |
| M10 | `measured` check off | red: `v7_measured_is_absent_or_false` |
| P1 | probe: fragment with `path: None` | **sent** (F-1) |
| P2 | probe: range `1..999_999_999` on a fragment, any range on a rationale | **accepted** (F-2) |

## Ponytail (over-engineering)

Lean for the scope: about 830 lines including the schema literal, no trait, no builder type, reuses `anvil_core::encode`/`decode` and the existing `sha256_hex` (the crate already depends on `anvil-codegraph`). Cuts:

- `Outcome::Failed.offline` (`interpret.rs:683-687`): derivable from `id == "ai_unreachable"`; drop the field, or keep a method.
- `BUDGET_MICROUSD` (`:17`) restates `BUDGET_USD` (`:11`): two sources of one fact. Keep one (an integer) and format the argv string in 1b.
- `failure_error` (`:721-731`) has no 1a caller besides tests: fine as the 1b hook, but the wave 2 refusals (`interpret_not_authorized`, …) will need it to grow a refusal list, so keep the `id == "request_too_large"` branch as the single place.

Nothing else to cut.

## Fixes

Applied in `fix(ST-207): PR 1a review fixes` (tests first, each seen red; table in `wrong_cases.md`): F-1 (fragment/excerpt without a path is `path_invalid`), F-2 (V10 range only on an item with its own range), F-3 (case rows in the denied table), F-5/F-6 (duplicate ids -> `RequestError::DuplicateId`; `validate`/`outcome` on a request without `items` -> `V1`/`output_invalid`, no panic), F-7 (checked cost sum -> `unknown`; `expires_ms` saturates), F-11 and the duplicate `BUDGET_MICROUSD` (now one `pub` constant, `BUDGET_USD` removed). Not done: F-4 (pilot-signed list, in `wrong_cases.md`), `Outcome::Failed.offline` (pinned by a test). F-8..F-10 stay for wave 2.
