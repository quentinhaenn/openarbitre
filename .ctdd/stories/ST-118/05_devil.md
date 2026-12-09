# ST-118: devil's advocate (2026-12-09)

- **False "Full by omission".** `lib.rs` and `summary.rs` are only Full if nothing covers them; ST-115 lists them in `scripts/full-paths.toml` and lands first.
- **Risk follows the hardened zones.** `risk` reads the strictest of three sides (base, head, tip of `default_base`) from ST-115; `risk_cannot_be_lowered_by_the_head` stays the tie.
- **Wrong-case lines added** for T-1 and T-2 (T-3 and T-4 already had theirs or follow the epic's).
- **Coder.** B5 Sonnet: T-1/T-2 first, then T-3/T-4 in a second pass (a stored record format, a judgment task).
- Chantier 5 note (epic, Deferred): `prs.merge` recomputes the summary and never trusts the stored one.
