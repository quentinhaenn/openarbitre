# Decision ST-38a: sessions and the launcher

- Date: 2026-12-06 · Story: ST-38a · Sources: `.ctdd/stories/ST-38a/` (specs v2, archi, plan v2, arbitrations A1-A7, M1-M10), spike S7.
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

Pure rules in `arbitre_agents::session` (state, alerts, caps, identity, watched rules, `plan_poll`); port `Launcher` and `SimLauncher` in `launcher.rs`; Claude Code adapter in `adapters/claude_code.rs`; wiring in `wiring/agents_session.rs`; loop thread `session` in `serve/refresh.rs`.

## Why it is built this way

- **Own 10 s loop** (M1): the 30 s source loop would age every state (`A_session` = 30 s) to unknown. A poll with no started session never calls the tool.
- **Freshness is the time of the last good read, kept in a local file** (`<data>/sessions/read-at`), not in the store: a per-session timestamp rewritten every 10 s would grow the synced log for nothing. The store holds only changes (state, alerts). An ended session (stopped, not found) does not age.
- **Alert = entry into a state** (`alert_transition` on the last observed state): a failed read never changes the stored state, so it never re-alerts.
- **`base` other than the repository head is refused (`base_unsupported`)**: the frozen `Repo::worktree_add(repo, path, branch)` has no base. Lifting it is a foundation amendment (add a `base` argument); the session stores `base` already.
- **Identity**: `ARBITRE_SESSION` (id) plus `ARBITRE_SESSION_TOKEN`, read by the agents wiring only (M3); the store keeps a SHA-256 digest. The token is in the session's private files (0600, outside the copy) and the process environment, never on a command line.
- **Setting sources `project`** (A2 b): no user hooks, shared project permission rules. One argument, asserted in a fixture test.
- **Own `serde_json` dependency for the adapter**: `arbitre-agents` gets `serde_json` (already a workspace dependency) to parse `agents --json`; no new crate in the lock.
- **`git worktree remove` without `--force`**: a copy with changes is refused; the branch goes with a clean copy only if merged (`branch -d`). A failed add removes the branch it created.

## Claude Code facts (2.1.337, replay of S7)

`agents --json` shape and vocabulary as in `.ctdd/spikes/S7.md`; fixtures in `crates/agents/tests/fixtures/`. Trust: the tool refuses `--bg` in a repository not trusted by an interactive accept (checked against the real tool on 2026-12-06: a launch in an untrusted repository is refused, mapped to `repo_not_trusted`). Trust does not follow a parent directory or a worktree path.

## Contract run (A6)

Not done: no scratch repository trusted by the tool exists, and accepting the trust prompt is interactive. Zero session started, zero cost. To run: create `~/Documents/arbitre-live/repo` (the test does), open it once with `claude` and accept, then `cargo test -p arbitre --all-features --test agents_session_live -- --ignored --nocapture`. Still to measure there: the cost of a session, the time of one `claude agents --json`, the effect of `--setting-sources project` (A2), the `.claude/.cc-writes/` exclude (M9), and whether `--max-budget-usd` is accepted with `--bg`.

## Known limits

- A crash between the record insert and the tool launch leaves a record without tool reference and a copy (`ponytail:` in `agents_session.rs`; cleaned by ST-39).
- The alert is a field of the session (A5 a); no signal is deposited.
- `model_effective` is always `unknown` (M6).
