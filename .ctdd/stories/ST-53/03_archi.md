# Architectural framing: ST-53, Pull requests for me (list and merge)

Sources: `02_specs.md` (RG-ST53-*), `CADRAGE.md` (modules depend on the foundation only; logic in libraries, interfaces wire), `CONTRIBUTING.md` ("Adding a module", frozen contract, zones), ST-36 decision (`docs/decisions/ST-36-presence.md`), ST-34 (`Forge`, `Gh`), code at `368db29`. Descriptive: the plan decides how. **No change in `crates/agents/`** (another writer): everything the screen needs from it is read through open actions.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core` (`Forge`, `ForgeObject`, `PortError`, `pilot_only`, `check_pilot`) | frozen ports and contract | none: `Forge` stays read only; `PortError` reused as is | none |
| `crates/prs` (**new**, `arbitre-prs`; no dependency: the adapter owns `serde_json`, the wiring owns the record) | — | the port `PullForge`, the types (`Pr`, `Checks`, `Merge`), the pure rules (`decide`, `blocker`, rollup, input checks), the simulator `SimPullForge`, the module codec of the merge record | new |
| `crates/sources` | native adapters (`Gh` for `Forge`, `Git`) | new `pulls.rs`: `GhPulls` implements `PullForge` over `gh api` (GraphQL list, `GET pulls/n`, `PUT pulls/n/merge`), reusing `Gh`'s runner, timeout, `segment_ok`/`number_ok` and `exit_error` (made `pub(crate)`) | new file + small edit of `forge.rs` |
| `crates/cli/src/wiring/prs.rs` (**new**) | — | module `prs`: descriptors `prs.list` and `prs.account.list` (read), `prs.merge` and `prs.account.set` (`pilot_only`), dispatch, the record writes; holds `Box<dyn PullForge>` | new |
| `crates/cli/src/modules.rs` | list of modules | one `mod` line, one line in `all()` | modification (2 lines) |
| `crates/cli/Cargo.toml`, `crates/sources/Cargo.toml` | deps | `arbitre-prs` path dependency (an in-repo crate: not a new shared dependency) | 1 line each |
| `crates/cli/src/serve/routes.rs` | route table | `prs.list` goes through a single-flight `joined`, like `arbitre.source.refresh`; the pilot route is unchanged | modification (small) |
| `crates/cli/src/serve/gate.rs` | the gate | one small step for `prs.merge` (RG-ST53-3.8): drop a client `decision`, call `diff.summary` through `run.call` if the catalogue has it, set `decision`; a pure mapping function `decision_input` carries the rule. The window and the merge's own checks are unchanged | modification (small) |
| `crates/agents/` | sessions, work items | **none**; read only through `agents.session.list` and `agents.chantier.show` in the interface | none |
| `crates/web/ui` | the interface | real `prs` screen (one list per environment, account form), panel, merge flow, greyed ids; `dist` rebuilt | modification |
| `CONTRIBUTING.md`, `docs/decisions/ST-53-pull-requests.md` | contract and why | amendment note, glossary rows, error ids, new records | docs |

### Targeted tree
```
crates/prs/Cargo.toml, src/{lib,port,model,rules,sim}.rs, tests/rules.rs       new
crates/sources/src/{pulls.rs, forge.rs (visibility), lib.rs}, tests/pulls.rs    new + small edits
crates/cli/src/wiring/prs.rs                                                    new
crates/cli/src/{modules.rs, serve/routes.rs}, crates/cli/Cargo.toml             small edits
crates/cli/tests/prs.rs                                                         store level, SimPullForge
crates/web/ui/src/{prs.ts, prs.test.ts, screens/Prs.tsx, store.tsx, App.tsx, greyed.ts, greyed.test.ts, route.ts?}   new + edits
crates/web/dist/**                                                              rebuilt
docs/decisions/ST-53-pull-requests.md, CONTRIBUTING.md                          docs
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in a crate, wiring file reads, sequences, writes | `arbitre-diff` + `wiring/diff.rs`; `arbitre-agents` + `wiring/agents*.rs` | Yes | `rules.rs` takes plain values, no I/O |
| Port + simulator behind feature `sim`, adapter in `arbitre-sources` | `Forge`/`SimForge`/`Gh` | Yes, with the port in `arbitre-prs` (see decision 1) | simulator in the crate, `#[cfg(any(test, feature = "sim"))]` |
| `pilot_only` action through `POST /api/pilot/<action>` and `gate::go` | ST-36, ST-44 | Yes | no gate edit |
| Fixed argv, never a shell; `gh` with timeout | `forge.rs` | Yes | free text only after `-f` |
| `refresh::joined` single flight | `serve/refresh.rs` | Yes | reused for `prs.list` |
| Interface reads actions, no rule in the page; pure view-model in `.ts` with vitest | `model.ts`, `card.ts`, `projects.ts` | Yes | `prs.ts` holds `holder`, row view-model, blocker text |
| `NotYet` greyed parts keyed by id | `greyed.ts` | Yes | `prs` becomes real; `prsSummary` and `prsHand` are new greyed ids |

## Architectural decisions

1. **A new port `PullForge` in a new crate `arbitre-prs`, not an extension of `Forge` and not in core.** `Forge` is frozen and documented read only (RG-STA1-11.2); adding `merge` to it would amend the frozen contract and force every `Forge` implementor (`Gh`, `SimForge`, agents tests) to change. Putting a new trait in `arbitre-core` is also a Full-zone, no_std change for one consumer. A port owned by the module that uses it, with the adapter `GhPulls` in the `arbitre` crate (`crates/cli/src/wiring/pulls.rs`: modules never depend on the foundation, so `arbitre-sources` does not depend on `arbitre-prs`), is the smaller diff and keeps `crates/agents/` untouched. Rejected: reusing `Forge` by widening `ForgeObject` (it feeds ST-34's cached readings and the gate's `fresh`; more fields would change what is stored).
2. **One crate, three small adapters' worth in one file.** `GhPulls` has three calls (`list`, `get`, `merge`); no trait per call, one trait with three methods (the single real consumer plus the simulator).
3. **The merge is an action of module `prs`, not a gate branch and not a serve route.** It is then a catalogue entry (`pilot_only`), gets conformance check 7 for free, an audit record in the store, and `check_pilot` refusing any non-UI author. The gate stays generic. The action reads fresh and merges (RG-ST53-3.4) so the whole rule is testable at store level with `SimPullForge`.
4. **The race between "read and decide" and "merge" is closed on GitHub's side** with the `sha` parameter of the merge call, not by locking here. The window is checked by the gate right before the action; the action's remaining network time (at most one 8 s read plus one 8 s merge) is an accepted ceiling (DA F-1): the pilot expressed intent while present.
5. **One account per environment, bound by a record of the module** (A-5, Quentin 2026-12-07). Environments are `employer`/`personal` (ST-41 `ENVIRONMENTS`) and live on the project record, whose repositories are local paths with no GitHub name, so a PR cannot be mapped to an environment: the screen lists per environment. `prs/account/<environment>` holds a login; every call gets a token from `gh auth token --user <login>` and passes it as `GH_TOKEN` to the `gh api` child (never an argument, never stored); no record means `pr_account_unset`, no ambient fallback. The port methods take the token, so the sim can assert which account acted. Rejected: a key of `arbitre/settings/pilot` (a module reads only its namespace; the generic setter cannot validate a login), an environment variable (silent mixing). No frozen type, no settings-schema change.
6. **Frames 05a to 05c need no further server field** (RG-ST53-6.1): project, holder, agent merge state and footer are interface rules over `prs.list`, `agents.session.list`, `agents.gesture.list/show` (already read by the store) and `arbitre.project.list`. "Hand to an agent" is not built (A-9).
7. **The list is one GraphQL search**, aliased for `assignee:` and `review-requested:` and merged by locator; one call, one point of rate budget, and `statusCheckRollup` gives the per-check detail in the same answer. Queries are constants; the adapter picks `@me` for the viewer (A-5).
8. **Holder and cycle warning are computed in the interface** from two open reads, because a module reaches only its own namespace (`ModuleStore`) and `crates/agents/` may not change. They are display rules, tested in `prs.test.ts`; the server's merge rules do not depend on them (RG-ST53-2.2).
9. **Merge commit only** (A-2, Quentin 2026-12-07: `merge_method=merge`, no other method): the panel prefills the title with the PR title and leaves the message empty; the adapter always sends both (RG-ST53-3.4), so the PR description (which may end with an attribution line) is never copied by GitHub's default.
10. **The record of a merge is its own category `prs/merge/<id>`**, written after the fact, never rewritten; ST-57 reads it to mark an agent merge request stale. No field is added for the summary (RG-ST53-4.1).
11. **Single flight for `prs.list` in `routes.rs`**, one flight per environment, next to the existing `arbitre.source.refresh` special case; the merge is never joined.

## Interfaces

### New
```
trait PullForge:
    list(token: &Token)                -> Result<Listing, PortError>      // viewer, prs, truncated
    get(token, locator: &str)          -> Result<Pr, PortError>
    merge(token, locator, head, title, message) -> Result<MergeAnswer, MergeError>   // merge commit
        // MergeError: HeadMoved (409), Refused(String) (405, 422), Forbidden (403), NotFound,
        //             Unreachable, Unknown (timeout or unparsable: the caller re-reads)
```
Port `Accounts::token(login) -> Result<Token, AccountError>` (adapter: `gh auth token --user`; `Token` has no `Debug`/`Display`). Types `Pr`, `Checks`, `Check`, `Listing`, `MergeAnswer { merge_sha }`; pure `decide(&Pr, head: &str) -> Result<(), Refusal>`, `blocker(&Pr) -> Option<Refusal>`, `rollup(&[Check]) -> CheckState`, `merge_input_ok`, `RefusalId::as_str`.

### Existing, unchanged
`Forge`, `ForgeObject`, `PortError`, `ActionDescriptor` (`pilot_only`), `Presence`. `gate::go` gains the one step above.

`decide(&Pr, head, Option<&Verdict>) -> Result<Checked, Refusal>`; `Verdict` is `Pass`, `Fail(Vec<String>)`, `Unreadable`. Error ids added: `pr_decision_failed`, `pr_decision_unreadable`, `pr_override_reason_invalid`. The override (RG-ST53-3.9) is the optional input `override_reason` of `prs.merge`; its trace on the pull request is two trailer lines of the merge commit message (no extra API call, no comment permission); `decide` takes the reason as a fourth argument.

## DDD classification and rigor

| Component | Zone | C-TDD rigor |
|---|---|---|
| `prs/rules.rs`: `decide`, `blocker`, `merge_input_ok` (authorization of a merge) | Core-like, **Full** | literal expectations per row; wrong case tried |
| `prs/{port,model,sim}.rs`, `sources/pulls.rs` (parse GraphQL, argv, error mapping) | Supporting, **Std** | argv table, parse fixtures, error mapping |
| `cli/wiring/prs.rs`, `serve/routes.rs` edit | Generic, **Gen** | store-level tests with `SimPullForge` |
| `web/ui/src/prs.ts`, `screens/Prs.tsx` | Gen (not mutated) | vitest on view-model; screen by hand with the sim |

Zones file: `.ctdd/stories/ST-53/zones.toml`. Mutation testing is suspended this sprint; the catch-up covers `rules.rs` and `pulls.rs`.

## Dependencies

- Internal: `arbitre-core` (frozen types only), `arbitre-sources` (`Gh` runner), the store through `ModuleStore` (own namespace `prs`).
- External: `gh` on `PATH` (already required by ST-34), GitHub API and GraphQL. **No new crate, no new npm package.** `arbitre-prs` is an in-repo crate: `CONTRIBUTING.md` "Adding a module" allows it ("a module may be a crate"), with one dependency line in `crates/cli/Cargo.toml`.

## Constraints and limits

- **Frozen contract**: no frozen type changes. Additive only: module id `prs` and actions `prs.list`, `prs.merge`; record categories `prs/merge` and `prs/account`; error ids (refusals): `forge_unreachable`, `forge_failed`, `pr_input_invalid`, `pr_not_found`, `pr_not_open`, `pr_head_moved`, `pr_draft`, `pr_conflict`, `pr_mergeability_unknown`, `pr_checks_failed`, `pr_checks_pending`, `pr_checks_missing`, `pr_blocked`, `pr_behind`, `pr_merge_refused`, `pr_forbidden`, `pr_merge_unconfirmed`, `pr_account_unset`, `pr_account_unavailable`. Recorded in `CONTRIBUTING.md` in the same PR as an amendment note ("ST-53 adds ..."), as every story does. Check the ids against existing ones (`forge_*` must not collide: grep at T-4).
- **Module is off by default** (`DEFAULT_ON` has only `plan`): the screen stays greyed until `arbitre module enable prs`; the greyed text says so. Making it default-on is a one-line change in the foundation, left to Quentin (not in this story).
- **Worker pool**: `serve` has 4 workers; a slow `gh` blocks one for up to 10 s (list, single-flight) or 16 s (merge worst case). Accepted for one pilot; `ponytail:` names the ceiling.
- **Account**: the list and the merge run as the environment's account (A-5); the interface shows `viewer`. The token lives in memory for one call and in the child's environment only.
- **Rate**: one GraphQL call per list read; the interface reads on screen open, on manual refresh and every 60 s while the screen is visible and the window is not busy; never in the background.
- **Bounded**: 50 PRs, 50 checks per PR, 120 characters per check name.
- **Bounded Context**: the merge module knows nothing of sessions or work items; the interface joins. The summary's seam is `(locator, head)`.

## Anti-patterns detected (existing debt)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| `gate.rs` has an `agents.gesture.grant` special case by action name | `gate::go` | a second case for `prs.merge` is now needed | keep it to the one reading of `diff.summary` (a module cannot call another module's action; the gate owns the catalogue); every merge rule stays in `decide` |
| `Forge` documented read only while ST-36's `fresh` reads through it | `core/ports.rs` | none | leave; `PullForge` is separate |
| `Gh::run` is private to `forge.rs` | `forge.rs` | `GhPulls` needs it | make it `pub(crate)` and share; do not copy the runner (DRY) |
| 4 blocking workers | `serve/mod.rs` | slow forge starves the page | single flight and timeouts (RG-ST53-1.7); revisit if a second slow read appears |
