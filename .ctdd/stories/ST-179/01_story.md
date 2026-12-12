# ST-179: PR snapshot (Rust)

Light cycle (size M, zones Gen `crates/cli/**` and Std `crates/prs/**`; no frozen-contract, authorization, presence or executor file touched; catalogue changes are add-only). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-179. Rules R-SNAP-1, 5, 9 (and 3, 8 through the helper of ST-178).

## Need

The Review screen must open without calling GitHub. `prs.list` reads the stored snapshot; only `prs.refresh` fetches. Each row also carries the changed paths, so the engine can score impact later (ST-181) from one round trip.

## Acceptance criteria

- AC-1 `prs.list` and `prs.version` never call the forge (R-SNAP-1). Empty store: `prs: []`, `fetched_at: 0`, `snapshot_version: 0`, `status: never`. No bound account: `pr_account_unset`.
- AC-2 `prs.refresh {environment, force?}` fetches through `snapshot::refresh` (one flight per environment, skip under the max age, `force: yes` overrides); a failed fetch keeps the rows and the status reads `failed:<words>`; a body or status never holds a token (R-SNAP-3, 9).
- AC-3 `snapshot_version` rises only when the listing changes (R-SNAP-4); `prs.list` also answers `fetched_at` and `status`.
- AC-4 A merge written by `prs.merge` is written through into the snapshot before the answer (R-SNAP-5): state `merged`, no blocker, version up, `fetched_at` unchanged, no list call.
- AC-5 The list query carries `files(first: 100) { nodes { path } }`, `changedFiles`, `baseRefOid`; a timeout retries once with `files(first: 20)`; above 100 files the row says `paths_truncated`. `get` keeps the light fragment.
- AC-6 `prs.account.set` to another login, and `prs.account.connect`, remove the environment's snapshot (R-SNAP-8); the same login keeps it.
- AC-7 `prs.refresh` in a sandbox answers `sandbox_no_write`, through the real server.

## Tasks

- T-1 `wiring/prs.rs`: `prs.list` and `prs.version` read; descriptors.
- T-2 `wiring/prs.rs`: `prs.refresh`, merge write-through, account drop; `wiring/snapshot.rs`: `rewrite`.
- T-3 `wiring/pulls.rs`: list-only fragment, paths, retry; `crates/prs/src/model.rs`: `files`, `changed_files`, `paths_truncated`, `base_oid`.
