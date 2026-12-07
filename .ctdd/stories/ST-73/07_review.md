# ST-73 review (phase 8)

Verdict: APPROVED. One pass, read by hand against the acceptance criteria (AC-1 to AC-5).

## Findings

- No blocker.
- Major, fixed during the pass: the first driver read `MERGE_HEAD`, which git has not written yet when drivers run. It now reads `GITHEAD_<sha>`. Found by the test.
- Major, fixed: the test repo committed the `node_modules` symlink (the ui `.gitignore` only matches a directory), and the driver's `ln` then polluted the real `node_modules`. The test now excludes it.
- Minor, accepted: no content hash in asset names (a hard reload may be needed after an update). Written in the story.
- Minor, accepted: rebase and cherry-pick are not supported, they conflict as before.

## ponytail-review

- The in-memory merge (`merge-tree`) is the one non-trivial part; the work tree cannot be used because git checks it out after merging. Nothing to cut.
- No cache class, no hook, no config file: one driver, one setup script, one test.
- Fixed asset names replace any add/delete bookkeeping.

## Wrong case tried

Driver changed to keep our side (`cp "$src" "$dest"` replaced by a no-op): `tools/test-dist-merge.sh` fails with "merged build lacks a side". Restored.

## debt (berzerk 2026-12-07)

- Phase 8 done by one hand-read pass; the `reviewer` and `ponytail:ponytail-review` skills were not invoked (quota).
- Not run in CI (hand-run only): `scripts/` and `.github/` are off limits for this story.
- Not tested: `git pull`, a changed `package-lock.json`, a failing build, a conflicting `ui`; only the three scenarios of the test.
