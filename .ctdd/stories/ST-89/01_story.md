# ST-89: no more merge conflicts on shared lists

Light cycle (`docs/decisions/light-cycle.md`). Size S, zone Gen/Std. It changes where the contract is written, not the contract.

## Need

Two PRs that each add an action conflicted on shared lists. Measured on the 10 merges since 2026-12-05 (`git show --remerge-diff`): the built interface `crates/web/dist/assets/*` was resolved by hand in 8 of 10 (the ST-73 driver refuses outside `git merge`), `ui` sources and one `state.json` otherwise. The next hot spots, appended to by every action story: the hand list in `pilot.rs` and the contract list in `CONTRIBUTING.md`.

## Acceptance criteria

1. Adding a `pilot_only` action edits no existing file: it adds `crates/cli/tests/pilot_only/ST-xx.txt`. The test still fails if an action loses `pilot_only` (name missing from the catalogue) or gains it without a file.
2. A story's contract additions go in `docs/contract/ST-xx.md`; `CONTRIBUTING.md` only points there. No script parses that list (`scripts/ci.sh`, `scripts/lib/judge.py` checked).
3. `docs/glossary.md`: not seen conflicting in the sample; left as is.

## Tasks

- T-1 `pilot_only` files read by `pilot.rs` (`base.txt` = the former list).
- T-2 `docs/contract/` convention and pointer in `CONTRIBUTING.md`.

## Left, needs the pilot (`ci-change`)

The built interface stays committed. `arbitre serve` reads it from a directory at run time (default `crates/web/dist`, not embedded), and `scripts/ci.d/63-st46-web-build.sh` checks the committed build equals its sources. The fix: stop committing it (`.gitignore`, build in the serve setup and in CI where step 63 becomes a plain build, drop the ST-73 driver). That edits `scripts/ci.d/` and likely `.github/`, so it waits for the label. Until then GitHub shows dist conflicts as CONFLICTING.
