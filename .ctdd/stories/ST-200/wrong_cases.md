# ST-200 wrong cases tried (T-3)

Each break was applied to the generator (`f476_support/mod.rs`; two on the `PINNED` const in `f476.rs`), `-E 'binary(f476)'` run, then restored with `git checkout`.

| Wrong case | First failing test | Verdict |
|---|---|---|
| h2 commit date +1 s | ac11 (then ac6, ac7) | caught |
| `make_hostile` writes nothing | ac5 | caught |
| drop `diff.noprefix` / `diff.interHunkContext` from hostile config | ac5 | caught |
| drop `diff.algorithm` / `diff.renames` from hostile config | none | NOT caught (see F-2) |
| no ref deletion | ac9 | caught |
| keep remote `origin` | ac9 (also ac1, ac2) | caught |
| hostile config (`i18n.commitEncoding`) written before the commits | ac7 (ac6, ac11) | caught |
| h3 tree = h1 tree (differs from base) | ac7 (ac6, ac11) | caught |
| no fixed author date / no fixed committer date | ac6 / ac7 (ac11) | caught |
| skip `require_commits` in `build` | none | NOT caught (F-3: shallow clone cannot be simulated) |
| no `env_remove` of `GIT_*` | none | caught after the F-1 fix (see the F-1 section) |
| no `GIT_CONFIG_GLOBAL=/dev/null` | none | caught after the F-1 fix (see the F-1 section) |
| no `GIT_CONFIG_NOSYSTEM=1` | none | accepted limit: no test can inject a system config (F-1 section) |
| pinned `--src-prefix`/`--dst-prefix` = `./` (test const) | ac4 | caught |
| pinned without `--inter-hunk-context=0` (test const) | ac4 (ac1 as well, timing) | caught |

## Findings

- F-1 (AC-11 is vacuous). `build_ambient` ignores `ambient` (`_ambient`), and the test sets `GIT_CONFIG_GLOBAL` only through that argument, so the generator never sees the hostile file: removing the whole sanitisation leaves all 11 tests green. Same with the process environment clean. Mutation proof only works when the real process env carries the config (`GIT_CONFIG_GLOBAL=<hostile> cargo nextest ...` with sanitisation removed: ac1, ac6, ac7, ac11 fail). Fix (for the pilot/story session, no test added here): `build_ambient` should pass `ambient` to every generator `git` call before the sanitisation (the story says "effective for the raw git call, neutralised for the generator's calls"), or ac11 should set the variable on the test process.
- F-2 `diff.algorithm=patience` and `diff.renames=false` in `make_hostile` are decorative: the pinned command overrides both explicitly and no test reads them. Either test with a command that does not pin them or drop them from the hostile set.
- F-3 Skipping the commit check inside `build` is invisible (the fixture repo is complete); AC-1 only tests `require_commits` itself. Accepted limit.
- F-4 (flake) AC-1's `build` under 2.0 s fails when the whole crate runs in parallel (2.01 s and 8 s seen, 0.5 s alone): the budget is load-dependent. Raise it (e.g. 10 s, still far below a full clone) or measure alone.

## Fix of F-1 and F-4 (story session)

- F-1 fixed: `build_ambient` stores `ambient` in a thread-local read by `git_env`, applied before the sanitisation. F-4 fixed: ac1 budget 2.0 s -> 10 s (test edit by the story session; AC-1 text updated).
- Re-proof, one line removed at a time, then restored:

| Wrong case | Result |
|---|---|
| no `GIT_CONFIG_GLOBAL=/dev/null` | ac11 red (caught) |
| no `env_remove(GIT_*)`, with `GIT_CONFIG_COUNT`/`KEY_0`/`VALUE_0` (i18n.commitEncoding) in the process env | ac6, ac7, ac11 red (caught) |
| no `GIT_CONFIG_NOSYSTEM=1` | green: equivalent here. The only ambient the test injects is `GIT_CONFIG_GLOBAL`; `GIT_CONFIG_SYSTEM` is dropped by the `GIT_*` removal and this host has no `/etc/gitconfig`. Accepted limit. |
