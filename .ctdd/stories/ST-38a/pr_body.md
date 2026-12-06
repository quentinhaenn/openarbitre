## ST-38a: sessions (launch, real state, one copy per session)

Specs, plan, DA review and arbitrations: `.ctdd/stories/ST-38a/`. Implementation notes, deviations and review: `07_review.md`. Why: `docs/decisions/ST-38a-launcher.md`.

### What
- `Launcher` port, `SimLauncher`, Claude Code adapter (`crates/agents`), pure session rules (`session.rs`).
- Real `Git::worktree_add/remove/list` (`crates/sources/src/git.rs`).
- Actions `agents.session.launch|list|stop|refresh`, pilot-only `agents.settings.session-limit` (`crates/cli/src/wiring/agents_session.rs`); verified deposit (`proven` in `agents.rs`).
- A 10 s `session` loop in `serve` (`serve/refresh.rs`); `idle_threads` expects the new thread name (Linux-only test, not run on the Mac).
- No screen.

### Trade-offs and where they are
- `base` other than the head is refused: the frozen `Repo` port has no base (`base_of`). Needs a foundation amendment.
- Freshness lives in `<data>/sessions/read-at`, not in the store (`write_read_at`); ended sessions do not age (`state_now`).
- `arbitre-agents` now depends on `serde_json` (already shared).
- Wiring is tested through the binary with a fake `claude` script (`crates/cli/tests/agents_session.rs`), poll logic with `SimLauncher` (`crates/agents/tests/launcher.rs`).
- Identity check precedes the deposit form checks (`deposit`).

### Wrong cases tried
`state_of` boundary, `check_cap` `>=`, alert re-arm, `busy` mapping: each test failed, then restored. Git worktree add/remove tests failed on the first version (branch left; path symlink mismatch) and drove the fixes.

### Skipped / open
- **A6 contract run not done**: no repository trusted by Claude Code exists for a scratch run, accepting trust is interactive. Zero session, $0. The ignored test `agents_session_live` is ready: open `~/Documents/arbitre-live/repo` once with `claude`, accept trust, run it (see the decision record). It will also measure the cost, the `agents --json` time, A2 and M9.
- Alert is a session field only (no signal); M9 exclude entry not added.
- `idle_threads` to be confirmed on Linux CI.
