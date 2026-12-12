# Rebrand to Anvil: plan

Pilot decision of 2026-12-12: the product is renamed **Anvil**, everything is renamed, with a migration. Command `anvil`; alias `anv` offered when a foreign `anvil` (Foundry) is on the PATH.

## What carries the old name (measured on 658ad856)

| Where | Old name | Migration |
|---|---|---|
| Crates, binary, imports, 11 `wiring/arbitre_*` files | `arbitre-*` | plain rename |
| Action namespace, MCP server and tool names | `arbitre.*`, `mcp__arbitre__*` | contract change, described in the PR |
| Store: `writes.module` (1708 of 2748 rows), setting keys `arbitre.*` | `arbitre` | one-shot rewrite after a backup (no sync peer: `watermarks` is empty) |
| Data directory, database file | `Application Support/arbitre/arbitre.db` | moved at first launch; `git worktree repair`; stored copy paths rewritten |
| Second directory (calendar) | `openarbitre` | read old |
| launchd label, log file | `dev.openarbitre.serve`, `arbitre-serve.log` | boot out the old agent, install the new one |
| Keychain service, signing identity | `openarbitre.calendar`, `openarbitre-local` | read old, write new; the keychain asks once |
| Google event properties | `openarbitre.block`, `openarbitre.written` | read both, write new (events live outside the machine) |
| Repository files | `.arbitre/` | read `.anvil/`, else `.arbitre/` |
| Git hook | `arbitre-diff-summarize v1`, bare command | reinstall replaces it; absolute path |
| Environment variables | `ARBITRE_*` | `ANVIL_*`, old read for a while, one helper |
| Session names | `oa-<id>`, `oa/<work>/<id>` | new sessions `an`; stored old names still read |
| HTTP header, UI title and labels | `X-Arbitre-Presence`, "Arbitre" | plain rename |

Not renamed: closed `.ctdd/stories` and `docs/decisions` (history; only `zones.toml` path patterns follow the renamed files), user data in the store (project names, note texts), the local clone folder.

## Delivery (pilot, 2026-12-12)

- One branch, `rebrand`: every story merges into it, no PR before the end, then one large PR.
- The store is rewritten, internal names included.
- Mechanical rewriting goes to Haiku. The migration's red tests are written first, with the old names as literals that the sweep must not touch.
- Closing check: a text search for the old name returns only an explicit list of allowed places. Tests alone do not prove it, since the sweep renames their expected values too.

## Method for the rename (pilot, 2026-12-12)

1. **Identifiers, code and tests** (crates, imports, binary target, file names, `ARBITRE_*` variables, build scripts, `zones.toml`): the suite stays green. The variables are in this pass so that no test loses its fakes or its temporary store and touches the real machine.
2. **Values, production code only** (not test files nor inline `mod tests`): run the suite with a temporary `HOME`; the red tests are the work list.
3. **Burn the list down**: in a test, the only change allowed is old name to new name. A red test that needs more is reported.
4. Closing text search (below) for what no test covers.

## Stories, in this order

| Story | Content | Cycle |
|---|---|---|
| ST-186 | Scripted rename: crates, binary, actions, MCP, env vars, UI strings, scripts, Makefile, workflows, `zones.toml`, contract record | light; `ci-change` label (pilot) |
| ST-187 | Migration: data directory, store, launchd, keychain, calendar marks, `.arbitre/`, hook, env fallback | full (user data), devil's advocate, red tests first |
| ST-188 | Command collision: detect a foreign `anvil`, offer `anv`; internal calls use an absolute path | light |
| ST-189 | Brand assets: SVG mark, favicons, web manifest, sidebar mark, `docs/brand/` | light |
| ST-190 | README (absorbs PR #456), PRIVACY, CONTRIBUTING, AGENTS.md, guides, positioning pitch | light |

No parallel work before ST-186 is merged into `rebrand`. No reinstall between ST-186 and ST-187.

## ST-187 acceptance points

- Refuses to migrate while the old service or a session is running.
- Backup of the database first; a failed step leaves the old installation usable.
- Running it twice changes nothing.
- Tried on a copy of the real store before the real one; record count per category is equal before and after.
- Old presence authenticators and attestations still read.

## Before and after

- Before ST-186: sort out the draft PRs #254, #268, #294, #350 (they will conflict).
- After the migration: delete the old `target/release/arbitre`, which would recreate an empty store.
- Before renaming the repository: check who calls its GitHub Action (renamed actions are not redirected).

## Pilot gestures

1. Rename the GitHub repository (after ST-190).
2. Rename the Google OAuth consent screen.
3. Reinstall, accept the keychain prompt, check the data is there.

## Out of scope

App themes and colours (gold on parchment is about 2.2:1, and gold is close to the "action" amber of R-UI-3): later, with the interface pass. Positioning document, articles, preprint: next.
