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
