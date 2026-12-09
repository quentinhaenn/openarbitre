# ST-120: the memory trusts a typed Principal, not an absent variable (chantier 3, epic 3A)

Audit 2026-12-09 ch.3.2 points 1 and 2. Depends on ST-106 (chantier 1: `Principal` in `arbitre_core`). Findings are claims, checked against the code on 2026-12-09.

## Need
Today any caller that sets no session reads, writes and retires on every scope; any agent that sets `ARBITRE_SESSION=user` is authored `user` and silences the "your knowledge was changed" alerts. The pilot's knowledge must stay the pilot's.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 3.2.1 `reach::allowed(None,..)` limits nothing | confirmed | `memory/src/reach.rs:22-24` returns `Ok(())` when unbound; test `unbound_caller_is_not_limited` (`:92-97`) asserts it on employer, personal and global. By design until ST-106: "unbound" meant "pilot"; it is now a hole once a surface can be an `UntrustedClient` |
| 3.2.2 `ARBITRE_SESSION=user` is the pilot | confirmed | `cli/src/call.rs:16-20` reads the raw variable; `arbitre_memory.rs:354-356` `(Some(c), _) => (c, proven)` gives author `user`, `verified=false`; `fresh.rs:125` tests `t.by != "user"` and `:126` `authors.contains(&"user")`, `:135` `b != "user"`: none reads `verified` |
| 3.2.2 (`Trace` has no `verified`) | confirmed | `record.rs:104-108` `Trace { withdrawn, by, at }` |

## Acceptance criteria
- AC-1 `reach::allowed` takes a `Principal` (ST-106) and the session's own scope: `Pilot` any scope read and write; `LocalCli` any scope read and write (the pilot's terminal; authored `cli`, unverified); `AgentSession` writes its own scope, reads it and `global:<its env>`, and is refused every scope when it has no own scope; `UntrustedClient` is refused everything. Refusal id `memory_scope_forbidden`. `None` no longer exists.
- AC-2 An alert needs a **verified** `user` attestation. A withdrawal or edge retirement counts as the pilot's only when `by == "user"` and it was made verified. An unverified `user` withdrawal alerts like any session's.
- AC-3 Only `Principal::Pilot` produces author `user` verified. An `AgentSession` whose id is `user` (or `cli`, `assistant`) is refused `identity_reserved`.
- AC-4 `Trace` and the retire event store `verified`; a legacy record without it reads `verified = (by == "user")` (migration: no rewrite).
