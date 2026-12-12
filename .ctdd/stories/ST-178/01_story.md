# ST-178: Snapshot helper

Light cycle (size M, zone Gen: `crates/cli/**`; no frozen-contract, authorization, presence or executor file touched). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-178. Rules R-SNAP-2, 3, 4, 7, 8, 9, 10.

## Need

Reads of pull requests and the calendar must come from a stored snapshot, refreshed only on request. ST-179 (PRs) and ST-180 (calendar) both need the same machinery: one generic helper, built and tested once.

## Acceptance criteria

- AC-1 A snapshot is a record `snapshot/<environment>` in the owning module's namespace: `body` (text), `fetched_at` (last good fetch, ms), `attempted_at` (last attempt, ms), `version` (u64), `hash`, `status` (`ok` or `failed:<words>`), `account` (login). Never fetched, dropped, or bound to another login: `read` answers `None`.
- AC-2 `refresh` fetches only when the last good fetch is older than the max age or `force` is set; otherwise it answers `ran: false` and calls nothing (R-SNAP-2).
- AC-3 Version: a counter that rises by one only when the body hash changes, never goes back, also with two connections on one store (R-SNAP-4). An unchanged body younger than `max_age / 2` writes nothing (R-SNAP-7); older, it renews `fetched_at` and keeps the version.
- AC-4 A failed fetch keeps body, version and `fetched_at`, stores `status: failed:<scrubbed, capped at 200>` and the attempt time (R-SNAP-3).
- AC-5 One flight per (action, environment): two environments fetch in parallel, two calls on one environment make one fetch (R-SNAP-2).
- AC-6 `prs.refresh` and `calendar.refresh` in a sandbox answer `sandbox_no_write` (R-SNAP-10).
- AC-7 `remove` removes an environment's snapshot (rebind, connect, disconnect); a snapshot of another login reads as never fetched (R-SNAP-8).
- AC-8 No token in a record: a status is scrubbed (`ghp_`, `gho_`, `ghs_`, `github_pat_`, `Bearer <x>`), a body holding one is refused as a failed fetch (R-SNAP-9).
- AC-9 `snapshot.max_age` pilot setting (seconds, default 120 s).

## Tasks

- T-1 `crates/cli/src/wiring/snapshot.rs`: `read`, `refresh`, `remove`, `max_age_ms`.
- T-2 `crates/cli/src/serve/refresh.rs`: `Flights` keyed by (action, environment), `SOURCE` kept.
- T-3 `crates/cli/src/call.rs`: sandbox cut list.

Wiring of `prs.*` / `calendar.*` actions, and calling `remove` on connect/disconnect/set, is ST-179 / ST-180.
