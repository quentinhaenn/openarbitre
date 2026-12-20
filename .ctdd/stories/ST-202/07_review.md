# ST-202 phase 8 review

Diff `origin/main...HEAD` at 7ef37c75. Only new files; nothing under `scripts/`, `.github/`, `crates/*/src`, no `Cargo.toml`, no existing file touched. No test or data file changed since the skeleton commit 0973d407 (only `launcher.rs`, `snapshot.rs`, `state.json`). Both test binaries green (12 + 11).

## Verdict

Go with one major fix (or a documented limit). No blocking finding.

## Findings

- **MAJOR** `fixtures/mvp/store/launcher.rs:142,199`. `hide` stores `reads` as an absolute threshold and `read` compares it with the wrapper's total read count. A launch made after N reads hides the session for `reads - N` reads, or not at all when `reads <= N`. S-A2 reconciles (reads) before it launches, so `LaunchErrStarted{listed_after_reads>0}` and `LaunchOkListedLate` would silently do nothing in the main consumer pattern, and a recovery test would pass without the fault ever acting. Fix is one token: store `calls.read + reads` in `hide`, and add a test "launch after two reads, hidden for the next two". Accepting the quirk is not advisable; if it is kept, the sheet and the PR body must say "counted from wrapper creation" and `with` docs must say so. Recommended: fix.
- **MINOR** `launcher.rs:99`. `times: 0` / `reads: 0` still fire once (the counter is removed after the first firing). Only `listed_after_reads: 0` is tested. Either document or skip a zero-count fault at `with`.
- **MINOR** `snapshot.rs:139` and `Planted.ok`: always `true`, never asserted anywhere. Hollow field; delete it (criterion 2 names it, so amend the sheet) or make it carry a fact.
- **MINOR** `snapshot.rs:158`: `sim.script(...)` is not observed by any test (removing it keeps 11/11 green). Delete it, or assert the scripted read.
- **MINOR** criterion 3 says `plant_sim` uses "the same name as its record"; the planted session record has no `name` field (`an-<id>` exists only in `Live`). The `plant_and_plant_sim_agree` test compares `Live` with itself, not with the store. Wording in the sheet should say "same name as `Live`", or S-A2 must add the record field.
- **NIT** `the_model_gaining_a_key...` (`mvp_store_snapshot.rs:336`) compares `Chantier::fields()` with `expected.json model_keys`, not with the loader's mapping. It is sound because the loader calls `fields()` wholesale, so it follows the model; it only guards `expected.json`. Fine, say so in the PR.

## Criteria coverage

1 to 5, 8: covered by read-back, scoped-key, unmapped, plant_sim and vocabulary tests. 6 and 7: per-fault tests, queue, clone, crash. Criterion 9 (wrong cases) is the author's claim; I re-tried independently.

## Wrong cases tried (all restored with `git checkout`)

| Break | Result |
|---|---|
| crash payload `panic_any("boom")` | red (crash test) |
| FIFO: `rposition` instead of `position` | red (queue test, clone test) |
| counted fault fires one extra time (`> 2`) | red (refused, read timeout) |
| hide threshold `<` instead of `<=` | red (two tests) |
| `ResumeErr` mapped to the stop queue | red |
| `plant_sim` registers only the first session | red |
| `plant_sim` treats `inactive` as live | red |
| drop the `project` field | red |
| drop first key of `Chantier::fields()` | red (show tests) |
| drop `sim.script` in `plant_sim` | GREEN: not covered (minor above) |

## Hermeticity, comments, scope

Hermetic: no env, no `CARGO_MANIFEST_DIR`, `include_str!` next to the file, tmp dirs through `support`. Comments are one line plus structure; no dependency added; `ponytail:` comments absent but the fixture has no deliberate ceiling except the read-count quirk above.

## Ponytail: what to delete

`Planted.ok`; `sim.script` call; the `Kind` enum plus `kind()` could be folded into `take` by matching on the fault inline, but at 7 variants it is a wash, keep. Nothing else.

## PR body must say

The in-crate consumer proof is handed to S-A2's first check (D-6); the read-count semantics of `listed_after_reads` / `reads` (fixed or documented); `ok` field status.

## Resolution (story session)

- Major fixed: `hide` now counts reads from the launch (`calls.read + reads`). The queue test encoded the old absolute threshold and was corrected, and `late_listing_counts_reads_from_the_launch_not_from_the_start` added. Wrong case tried: reverting to the absolute threshold turns two tests red (restored).
- Minor, left as is and noted for S-A2: a fault with `times: 0` or `reads: 0` fires once; `Planted.ok` is always true and not asserted; `plant_sim`'s `sim.script` call is uncovered; criterion 3's "name" is not a field of the planted session record (the `an-<session>` name is the sim's).
