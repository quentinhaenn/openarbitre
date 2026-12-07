# Review: ST-64 (phase 8)

## PR 1: summary, zones, hook, checkout (T-1, T-2, T-3, T-4, T-9)

Reviewers run: `reviewer` (conformity to specs, plan, architecture) and `ponytail:ponytail-review` (over-engineering), both on the diff against `main`. Verdict of the review pass: approved with the items below.

### Fixed
- `pr_locator`: `then_some(())?` replaced by a plain `if` (ponytail shrink).
- Per-file `zone_of(path, &Zones)` and `Zones::union` added for ST-26's reuse (coordinator request): base and head declarations together, strictest wins, so a PR cannot lower its own zone; the summary's `zones` is built on `zone_of`. Test `union_of_base_and_head_cannot_lower_a_zone` (wrong case: union keeps only one side).
- Case 29/30 and INV-ST64-6: `from_body` also refuses a verdict that contradicts the rules (a damaged or forged record is never answered).

### Open
- O-1: `summary::from_report` takes `head` as first argument (the plan's signature omitted it, yet RG-ST64-2.5 says head comes from the caller). PR 2 calls it with the head sha.
- O-2: `pr_locator` now refuses a number above `u64::MAX`; `argv` used to pass it to `gh` (404). No caller depends on it.
- O-3: `hook::install` answers `unchanged` when the bytes equal `HOOK` even if the mode is not 0755 (a manual chmod is not repaired). Low risk; fix with a mode check if it bites.
- O-4: `checkout::parse_origin` knows the three shapes of RG-ST64-7.1 only (no `http://`, no `https://user@github.com`): such a clone gets no entry, `pr_not_local`.
- O-5: `with_checkout` does not clean up when the closure panics (the next call prunes the entry).
- O-6: concurrency (case 38) is exercised at the `with_checkout` level (5 rounds of two threads), not yet through two `summarize` processes (PR 2).
- O-7: mutation suspended; catch-up files in the PR body.

## PR 2: commands, tests through the binary, docs (T-5, T-6, T-7, T-8)

Reviewers run: `reviewer` (conformity) and `ponytail:ponytail-review` (over-engineering) on the diff against `main`. Verdict: approved with the items below; ponytail found nothing to cut.

### Deviations from the specs, decided here
- D-9: `check_failed_unreadable`, `summarize_input_invalid`, `pr_input_invalid`, `head_unavailable`, `pr_not_local`, `hook_foreign` are all refusals (exit 1). An action cannot return a usage error (`call.rs`), so `summarize_input_invalid` is exit 1, not 2; `check_failed_unreadable` is not a tool error because conformance check 6 admits only exits 0 and 1 for an offline action. Epic 4 reads the four contract codes as "unreadable" whatever the category.
- D-10: `diff hook install` refuses (`hook_not_at_root`) outside the repository root. The conformance suite calls every action with minimal input from `crates/cli`: without the rule it writes a hook into the developer's `.git`, and its second call (`unchanged`) differs from the first (`installed`), failing checks 5 and 7.
- D-11: the `zones` items of the output schema are strings, not an enum: the catalogue refuses capitalised enum values (a defect of PR 1's `output_schema`, found when wiring).
- D-12: zones are read from the union of the head and base trees (INV-ST64-1 says "those two trees"; a PR cannot lower its own zone); RG-ST64-3 said head only.
- D-13: `summarize --pr` without `--head` always fetches (the head is only known from `FETCH_HEAD`); with `--head` already in the clone it does not (case 26).

### Open
- O-8: conformance with `diff` enabled takes minutes (each `diff.summarize` call is a full checkout and check of this repository); it passes. If CI times out, the cut is a cheaper minimal input.
- O-9: Q-3, Q-5, Q-6 still pending Quentin (`arbitrations.md`); Q-5 (ST-53's gate passes `head`) is on ST-53's side.
- O-10: PR 1's O-3 to O-5 unchanged; O-1 done (`from_report` takes `head`).
- O-11: mutation suspended; catch-up files in the PR body.
