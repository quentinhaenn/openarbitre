ST-46 CI PR. Draft. **Needs the `ci-change` label, set by Quentin.** No path under `crates/`.

## What

- `scripts/ci.d/63-st46-web-build.sh`: when `crates/web/ui` or `crates/web/dist` changes in the PR, run `npm ci --ignore-scripts`, the client tests (`node --test`) and the build, then fail if `crates/web/dist` differs from what is committed (or has new files). Skipped when the interface is untouched, so no Node cost on other PRs. Node's major version must equal `NODE_MAJOR` of `scripts/tools.env` (26, the machine used to build).
- `ci.yml`: `actions/setup-node` pinned by commit SHA (v7.2.0, `8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce`, resolved with the GitHub API), and the trunk install is gone (`TRUNK_VERSION` removed from `scripts/tools.env`; nothing in `scripts/ci.d` ran it).
- `CONTRIBUTING.md`: one bullet on the check and how to rebuild.

## Trade-off and where

The check is strict: it assumes Vite and Tailwind produce the same bytes on the Linux runner as on the Mac (decision A-2 in `.ctdd/stories/ST-46/arbitrations.md`, DA F-1). It was not run on Linux. If the first interface PR shows a diff, the options are in A-2 (fix the platform cause, or build in CI and commit from there).

## Checked

Run locally on the ST-46 tip: passes when the committed build equals its sources; fails (code 1, message names the rebuild command) when a source changes without rebuilding `dist`; skips on a PR that does not touch the interface. `scripts/ci.sh` green on this branch.
