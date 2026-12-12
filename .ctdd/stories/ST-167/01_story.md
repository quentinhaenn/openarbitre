# ST-167: Sandbox preview

Supersedes ST-159 (same design, journeys and screens updated for the new UI). Epic: `.ctdd/cadre/refonte-6-epics.md`.

**Need.** Run the app and its journeys on throwaway data, without Touch ID, without touching Google or GitHub.
**Zones.** Full: `crates/cli/src/serve/presence.rs`, `routes.rs`, `crates/cli/src/sandbox.rs`, `crates/cli/src/call.rs`. Std: tests, `docs/journeys/`.

## Rules
- **RG-167-1 Marked at creation.** `arbitre sandbox init --store <dir> [--copy-from <store file>]` creates a NEW directory holding `arbitre.db` and a `sandbox` marker (content `arbitre-sandbox v1`). With `--copy-from`, the source files (`.db`, `-wal`) are copied byte for byte and never opened. A target directory that exists and is non-empty: `store_not_empty`, exit 1, nothing written. No command marks an existing store.
- **RG-167-2 Simulated presence (the presence rule).** `POST /api/presence/open-simulated` opens the window only if the marker sits next to the served store file; the marker is read at every call. Otherwise `sandbox_only`, no window, no secret, no byte written. A sandbox window is a real window (same secret, same header). `presence/open` is not changed and not reachable without a proof, in a sandbox or not.
- **RG-167-3 Write cut.** On a sandbox store, `arbitre.calendar.connect`, `plan.blocks.apply` and `prs.account.connect` answer `sandbox_no_write` before any network call, on every surface. Reads work.
- **RG-167-4 Journeys.** `docs/journeys/{triage,review-reject-blocks-merge,agenda-override,laws,setup,gantt}.toml` with `screen` (a view of `route.ts` `PAGES`), `steps`, `expect`; `docs/journeys/README.md` is the runner brief.
- **RG-167-5 UI-input guard.** Every call of `crates/web/ui/ui-inputs.json` conforms to the catalogue (`arbitre_core::conforms` on the real descriptors); failures are listed.
- **INV-167-1** The bytes of a real store are identical before and after any sandbox command or simulated-presence call.

## Out of scope
The browser run of the journeys (pilot's visual check); a marker for an existing store; any change to the real presence proof.
