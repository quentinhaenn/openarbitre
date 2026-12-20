# ST-200 phase 8 review (light cycle, zone Gen)

Reviewer + ponytail-review passes, branch `story/st-200-f476-fixture`, diff `origin/main...HEAD`.

## Verdict

**Approve.** No blocker, no major. Five minors/nits below; none needs a code change before merge (two are one-line doc fixes worth doing in the same PR).

## Verified

- `cargo fmt --check` clean; `cargo clippy -p anvil-diff --all-targets --all-features -- -D warnings` clean; `cargo nextest run -p anvil-diff --all-features`: 422/422 pass in 3.1 s (whole crate, parallel), so the fixture is fast and the 10 s budget has a large margin.
- Scope: changed files are only `.ctdd/stories/ST-200/*`, `crates/diff/tests/f476.rs`, `crates/diff/tests/f476_support/mod.rs`, `crates/diff/tests/fixtures/f476/*`. Nothing under `src/`, `scripts/`, `.github/`, `.anvil/`; no `Cargo.toml` change; no new dependency. Matches `zones.toml` (all Gen) and the light-cycle conditions.
- Test files after the red commit: `git diff 7da71605..HEAD -- crates/diff/tests/f476.rs` is exactly one line, `2.0 -> 10.0` in ac1 (the documented F-4 budget edit). `f476_support/mod.rs` changed in `8549767c` (generator, expected) and `009fd813` (ambient thread-local, F-1 fix): it is the support/generator file, not a test.
- Expected values against real git (hermetic env): pinned RB-B6 command on `87f4fefe..2ee6b939` gives 8 hunks; numstat is the five lines of `expected.json`, 17 + 22 = 39; `87f4fefe^{tree}` is `318daf56…` (`base_tree`). `h2`/`h3` ids are exercised by ac6/ac7/ac11 (they build the commits and compare to the literals in `expected.json`), so a wrong id in the file is red.
- Tags: `git ls-remote --tags origin 'fixture/*'` shows both on the remote, peeling to `87f4fefe…` and `2ee6b939…`. `git rev-parse fixture/f476-head` returns `9607a0cf…`, the tag object, not the commit (see F-1 below).
- Thread-local `AMBIENT`: sound. It is set and cleared on the calling thread inside `build_ambient`; `git_env` reads it only on that thread; libtest gives each test its own thread and nextest its own process; `build` spawns no thread. A panic inside `build_inner` leaves it set only on a thread that is about to die. It cannot leak between parallel tests. The doc line in `build_inner` ("Sanitisation wins over ambient GIT_*: ambient is dropped") is accurate for `GIT_*` keys (the sanitisation overrides or removes them), which is exactly what ac11 proves.
- Tests that can fail: wrong cases tried and listed in `wrong_cases.md` (date +1 s, no ref deletion, kept remote, hostile config order, h3 tree, pinned const prefixes / context, sanitisation lines with the process-env variant). Hunk/numstat/header assertions are against literals read from `expected.json` and real git output, not two copies of the same literal. No assertion on source text (the `field`/`list` extractors parse a data file, not code).
- Consumers' needs are in the sheet: B.1 reads blobs with `git show`/tree readers because the scratch has no working tree (Design, AC-10, Out of scope); C.3 owns the `forge.json` mapper (Design, Out of scope, Q-2); B.3 asserts `withdrawn(change_removed)` and that the empty `h3` comparison does not short-circuit to empty/`unavailable` (Out of scope). Q-2 gives the `#[path]` include route for `crates/cli`.

## Findings

1. **minor, doc.** The sheet says "two lightweight tags"; the remote tags are annotated (`git cat-file -t fixture/f476-head` is `tag`). Harmless for the fixture (tests pin SHAs, not tags; `^{}` peels to the right commits) but a consumer doing `git rev-parse fixture/f476-head` gets the tag object. Fix: say "tags" and tell consumers to use `^{commit}`, or leave and amend the sentence. Evidence: `ls-remote` above.
2. **minor, doc.** `wrong_cases.md` table still reads "NOT caught (F-1)" for the three sanitisation rows; the "Fix of F-1" section below re-proves two of them as caught and one as equivalent. A reader of the table alone is misled. Fix: update the three rows (or mark them superseded).
3. **minor, test.** ac5's first assertion reads the plain `-U0` count from the key `hostile.pinned_hunks` (value 8). It is right numerically (plain `-U0` gives 8) but the key name says the opposite of what is asserted. Rename the key (`plain_u0_hunks`) or use `pinned_hunks`. No behaviour change; cheap to fix with the next touch of the file.
4. **nit, doc.** AC-8's list of `expected.json` keys omits `base_tree`, which ac7/ac8 use. Also the sheet's phase 5 in `state.json` still says `to_validate` ("waits for the wave 0 batch validation") although wave 0 is validated; phase 8 closes in the merging PR as usual.
5. **nit, hermeticity.** `require_commits` builds its own `Command` and strips only `GIT_DIR`, while the story says every spawned `git` removes all `GIT_*`. It runs `cat-file -e`, read-only, so a stray `GIT_OBJECT_DIRECTORY` could only produce a false "missing" error. Accepted limit; not worth a second helper.
6. **nit, test.** ac8 only checks the data file against itself (sums, counts, 40-hex); it cannot fail when code is wrong and the sums are already asserted against real git in ac3. Kept on purpose by AC-8 ("a missing or mistyped entry is red"); see cut 1.
7. **nit, accepted limits (already recorded).** F-2 (`diff.algorithm` and `diff.renames` in the hostile set are overridden by the pinned command, so they are decorative) and F-3 (a shallow clone cannot be simulated, so skipping `require_commits` in `build` is invisible). Both are in the sheet's "Known limits" with the right wording; S3-V1 coverage of those two keys needs a synthetic head with a rename, correctly left to a separate unit. ac1's wall-clock assertion is inherently load-sensitive; 10 s against a measured 1 s (3 s for the whole crate) is adequate.

## Ponytail cuts

1. `ac8`'s per-column numstat sum and `added + removed == changed_lines` duplicate ac3's checks on the same literals; the remaining ac8 value is the 40-hex and count checks. Cut the `col` closure and the sum assert (about 10 lines) if the file is touched again.
2. `build_inner` removes `.git/f476.index` and `.git/f476.blob` at the end; the whole scratch directory is deleted by `done(&f)`. Drop the two `remove_file` lines (the index/blob never outlive the scratch dir).
3. `make_hostile`'s `diff.algorithm` and `diff.renames` are decorative (finding 7). Keep only if S3-V1 is meant to name them; otherwise two config lines less. Recommendation: keep, they document the scenario, and the sheet already states the limit.
4. Nothing else: one helper, one thread-local, one generator, no dependency, no abstraction for a single use. No dead code under `#![allow(dead_code)]` beyond what other test binaries that include the support module may leave unused.
