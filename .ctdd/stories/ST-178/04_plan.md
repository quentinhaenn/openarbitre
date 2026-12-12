# ST-178 plan

Red tests first (commit `ST-178: sheet, skeleton, red tests`), then a fresh coder makes them green without touching a test.

- T-1 `crates/cli/src/wiring/snapshot.rs`, tests in `snapshot_tests.rs`: rules AC-1 to AC-4, AC-7 to AC-9. Reuse `ModuleStore` (`state`, `apply`, `Change::field` / `Change::Delete`), `crate::store::wait`, `arbitre_core::decode`, `foundation::object`. Fields `body`, `fetched_at`, `attempted_at`, `version`, `hash`, `status`, `account`, one `apply` per write. Hash: FNV-1a 64 written inline (stable across builds). Version = previous + 1 when the hash differs; re-read the record right before writing. Status: scrub then cap with the `clean` rule of `pulls.rs:129` (control chars out), 200 chars.
- T-2 `crates/cli/src/serve/refresh.rs`: `Flights { map: Mutex<BTreeMap<(String, String), Arc<Flight>>> }`, `joined(action, env, run)`, a `static FLIGHTS` used by `snapshot::refresh`. Reuse `Flight`.
- T-3 `crates/cli/src/call.rs` `execute`: add `prs.refresh` and `calendar.refresh` to the cut list; tests in `call_tests.rs`.
