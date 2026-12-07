# Code Review: ST-80 UI frictions batch

## Verdict: APPROVED (after one fix)

Light cycle stays acceptable: the only Full-zone touch is `crates/cli/src/wiring/arbitre.rs` (4 lines: `mod`, `descriptors`, one dispatch arm); no logic, no change to authorization, presence or executor, frozen contract untouched. The action lives in a new Gen/Std file.

## Findings

### [MAJOR] R-1: `arbitre.dirs.list` callable by agent sessions (fixed)
- File: `crates/cli/src/wiring/arbitre_dirs.rs:11` (descriptors).
- It was an open read in the catalogue, so MCP sessions could enumerate directories under `$HOME`. Only the pilot UI needs it. Precedent: `arbitre.settings.get` uses `pilot(...)` although it only reads (`pilot_only` implies `mutating`, RG-STA1-9.1).
- Fix: wrapped in `memory::pilot`; test `the_action_is_offered_to_the_interface_only` (descriptor `pilot_only`; `check_pilot` Ok for `UiUser`, `pilot_only` refusal for CLI user, assistant, system). On the old code `a.pilot_only` is false, the test fails.

### [MINOR] R-2: intermediate symlink not tested
- `arbitre_dirs.rs` tests. `canonicalize()` resolves every component, so an intermediate symlink leaving `$HOME` is refused by `starts_with(home)`; only the last-component case is tested.

### [MINOR] R-3: typing `$HOME` without a trailing slash is refused
- The parent of `$HOME` is outside home, so `path_invalid`. UX only (suggestions carry the trailing slash).

## Security checks (verified in code)
- `..`: parent canonicalised then `starts_with(home)`; the prefix never contains `/`. `~` and relative paths: not absolute, refused.
- Symlinks: never listed (`DirEntry::file_type` does not follow); typed or intermediate symlink out: refused. A symlink inside `$HOME` is listed under its canonical path.
- Case-insensitive FS: both sides canonical. `$HOME` unset: `path_invalid`. TOCTOU: irrelevant (read-only, advisory).
- Cap 30 after sort; directory names only, no files; dotdirs only if typed.

## Other checks
- Knowledge "Add a note": input `{project, kinds:[kind], statement, concerns[], links:[]}` matches `assert_action`; kinds valid; `project` from the project list (global scopes accepted by `project_of`). Blank or over 2,000: nothing sent.
- `theme.test.ts` reads the real `index.css` values and computes WCAG ratios.
- Dist: `npm test` 195 pass, `npm run build`, `git status crates/web/dist` empty.
- Rust: fmt, clippy `-D warnings` clean; `cargo test -p arbitre --all-features` green.
- ponytail-review: Lean already. Ship. net: -0 lines possible.

## Fixes after review
- R-1: three lines plus one test, as above.
