## My agent, the cross-project chat (1/1)

Quentin's mode change of 2026-12-07 (quota, usable app first) merged the three planned PRs into one: server, interface and the story documents. Decisions A-1 to A-5 are recorded in `.ctdd/stories/ST-71/arbitrations.md`.

### Changes
- `crates/agents`: `MY_AGENT` (`my:agent`), its prompt, `validate_cites`, `validate_relay`, `split_cite`, `relay_body`, three refusal ids (small diff, no signature changed).
- `crates/memory/src/reach.rs`: `everywhere` (read any scope, write none).
- `crates/cli`: `Proven.reads_all` and the read rule in `project_of` / `project_list` (`arbitre_memory.rs`); launch refused for my agent (`my_agent_no_launch`, `agents_session.rs`); `say` takes `cites`, `relay_project`, `relay_text`; `thread` rows carry them; `agents.orchestrator.pass {message}` (`pilot_only`, `agents_orchestrator.rs`).
- `crates/web`: `screens/MyAgent.tsx` panel on the overview (thread, cite chips read from memory, relay card with **Pass it**, suggestions, start with a repository select, retire); `orchestrator.ts` mappers; the greyed "My agent" entry is removed; `dist` rebuilt.
- Docs: `docs/decisions/ST-71-my-agent.md`, `CONTRIBUTING.md` (ids, action, fields), `.ctdd/stories/ST-71/` (DA iteration 4, `07_review.md`).

### Trade-offs (where)
- R-10 stated limit: my agent's token reads every scope and any process of the same OS user can read the token file; the launch sandbox configures no read denial (`docs/decisions/ST-71-my-agent.md`, 3).
- Once-only `pass` through the push key `push-relay-<message id>`, no `agents/relay` record (M9) (`agents_orchestrator.rs`, `relay_key`).
- `withdraw` / `restore` / `withdraw-edge` have no `project` input: my agent meets `memory_scope_required` instead of `memory_scope_forbidden`; a released my agent cannot launch either (decision file, 2 and 4).
- Panel sits above the Projects list rather than in the frame's two columns.

### Wrong cases tried (watched fail, restored)
- `everywhere` allows `Write`; relay accepted for a non-my-agent caller; cite split at the last `@`.
- `reads_all` without `!released`; `reads_all` for any orchestrator; launch guard removed; `everywhere` result ignored in `project_of`.
- `pass` without the `relay_done` check; relay-owner check replaced by `true`.
- Not tried: the UI relay sentences, "Pass it" window gating (see debt in `07_review.md`).

### Checks
`cargo fmt --check`; `cargo clippy -p arbitre -p arbitre-agents -p arbitre-memory --all-targets --all-features -- -D warnings` clean; `cargo test` of the touched crates: bin 371 passed, `memory_my_agent` 6, memory, agents, orchestrator, session, wake, deposit, docs, codes, mcp suites green; `conformance` passes alone (`check_7`), but 4 to 5 of its 10 tests time out ("no hang") under the machine load of parallel agent sessions; `npm test` 129 passed; `npm run build` clean.

### Mutation catch-up files
`crates/agents/src/orchestrator.rs`, `crates/memory/src/reach.rs`, `crates/cli/src/wiring/arbitre_memory.rs`, `crates/cli/src/wiring/agents_orchestrator.rs`.

Closes #198

🤖 Generated with [Claude Code](https://claude.com/claude-code)
