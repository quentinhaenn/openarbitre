# ST-73: Rebuild the interface build on merge instead of conflicting

Light cycle (`docs/decisions/light-cycle.md`): size S, zones Gen/Std (tools, config, a build output), no frozen contract, no authorization/presence/executor. Issue #266.

## Need

`crates/web/dist` is a committed build of `crates/web/ui`. Every interface PR conflicts on it when another one merges first, and the session merges main and rebuilds by hand.

## Acceptance criteria

- AC-1: with the driver on, `git merge` of two branches that changed `crates/web/ui` and rebuilt `dist` succeeds, and the merged `dist` equals a fresh build of the merged sources.
- AC-2: when the driver cannot build (no `node_modules`, `package-lock.json` changed by the merge, build failure, `ui` conflicting, not a `git merge`), the path stays in conflict. It never keeps one side silently.
- AC-3: a clone without the config, and CI, merge exactly as before.
- AC-4: one script run once per clone sets the config; it is documented in `CONTRIBUTING.md` with the reason config is per clone.
- AC-5: a hand-run test fails when the driver is wrong (wrong case tried).

## Design (the choices)

- **Merged sources are not in the work tree when a driver runs** (git merges in memory, then checks out; `dist` sorts before `ui` anyway). The driver therefore merges the two commits itself with `git merge-tree --write-tree` (driver switched off for that call, so no recursion) and builds from `git archive` of the merged `crates/web/ui` tree in a scratch directory inside `.git`. The merged commit comes from the `GITHEAD_<sha>` variable git exports to drivers (`MERGE_HEAD` is not written yet). Only `git merge` and `git pull` are supported; anything else is a conflict.
- **Once per merge, not once per file**: the build is cached in `.git/arbitre-dist-cache/<merged ui tree id>/`, keyed by the merged sources. Older entries are removed.
- **Added and deleted hashed assets**: a driver only runs on a path both sides changed, and cannot add or delete other paths. So the asset names are made fixed (`assets/index.js`, `assets/index.css`, `vite.config.ts`): the file set never changes, and every conflicting path gets its content from the build. Cost: no content hash in the file names. The server reads the files from disk and the app is local; a browser holding an old copy needs a hard reload. Considered and rejected: a post-merge hook (also per clone, and not run on a conflicting merge).
- **Dependencies**: the build reuses the work tree's `node_modules`. If the merge changes `package-lock.json` relative to the work tree's, the driver refuses (conflict) rather than build with stale packages.
- **Per clone**: git reads `merge.<name>.driver` from config only, which is not versioned, so `.gitattributes` declares the driver and `tools/setup-dist-merge.sh` opts a clone in. `tools/`, not `scripts/` (protected).

## Tasks

- T-1: fixed asset names in `vite.config.ts`, rebuild `dist`.
- T-2: `.gitattributes`, `tools/dist-merge-driver.sh`, `tools/setup-dist-merge.sh`.
- T-3: `tools/test-dist-merge.sh` (merge ok, no `node_modules`, no config), wrong case tried.
- T-4: `CONTRIBUTING.md`.
- T-5: review (`07_review.md`).
