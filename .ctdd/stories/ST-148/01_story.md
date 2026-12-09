# ST-148: forge reads use the account of the environment

Chantier 5, epic E5-C. No dependency. Crates: `arbitre-sources`, `arbitre-cli`.

## Need
`prs.list` and `prs.merge` already read GitHub with the token of the account bound to the environment. The two other readers do not: `arbitre.source.refresh` (which closes gestures whose PR merged) and the gate's go re-read (`gate.rs::fresh`) use the machine's ambient `gh` login. A personal repository is read with the employer's account (or not found), and an employer one with the personal login.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 6.5 `prs.rs` leaks the token | false | `wiring/prs.rs:233-253` takes the token of `account/<env>`, "never the ambient one"; used at `:260` and `:416` |
| 6.5 `connect.rs` leaks | false | the login child has `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN` removed (`connect.rs:92-94`) |
| 6.5 `sources.rs` leaks | confirmed | `Gh::new(settings.timeout)` is `Auth::Ambient` (`wiring/sources.rs:121`, `sources/src/forge.rs:159,167`) |
| the gate's go | confirmed | `Ctx::new` builds `Gh::new(FORGE_TIMEOUT_MS)` (`serve/routes.rs:51`), used by `fresh` (`gate.rs:147`) |

## Acceptance criteria
- AC-1 An `AccountForge` reads with exactly one token: `GH_TOKEN` set, the other token variables removed (`Auth::Token`).
- AC-2 `arbitre.source.refresh` groups the cited objects by the environment of their gesture and reads each group with that environment's account; a gesture with no environment or no account is not read, and counted in `unread`; it is never read with the ambient account.
- AC-3 The gate's re-read uses the account of the gesture's environment; with none it refuses `not_verifiable` (`pr_account_unset` text), not an ambient read.

## Contract change (thawed until v2)
`arbitre.source.refresh` output gains `unread` (count). `Ctx.forge` becomes a per-environment lookup.

## Tasks
T-1 account forge, T-2 `source.refresh` per environment, T-3 gate. See `04_plan.md`.

## Out of scope
`prs` (already isolated); the `ponytail:` ceiling that `gh auth token --user` shells out.
