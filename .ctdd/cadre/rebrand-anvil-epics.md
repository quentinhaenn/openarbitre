# Rebrand to Anvil: plan

Pilot decision of 2026-12-12: the product is renamed **Anvil**, everything is renamed, with a migration. Command `anvil`; alias `anv` offered when a foreign `anvil` (Foundry) is on the PATH.

## No migration (pilot, 2026-12-12)

Nobody uses the product yet and nothing in the store or the hook is worth keeping: **everything old is deleted and rebuilt**. No legacy read, no fallback, no rewrite of data. This replaces the "with a migration" part of the decision above.

So every old name simply becomes the new one: crates, binary, actions, MCP, env vars, store module, data and config directories, database file and its `application_id`, launchd label, keychain service, signing identity, calendar marks, `.arbitre/`, hook marker, `oa-` / `oa/` session names, UI and docs. Closed `.ctdd/stories` and `docs/decisions` stay as history.

## Method (pilot, 2026-12-12)

1. **Identifiers, code and tests** (crates, files, `ARBITRE_*` variables, build scripts): suite green.
2. **Values, production code only**: the red tests are the work list.
3. **Burn it down**: in a test, only old name to new name.
4. Text search for `arbitre`, `oa-`, `oa/`, `ARBT`: only history remains.

## Delivery

One branch, `rebrand`, no PR before the end, then one large PR. Mechanical work goes to Haiku.

| Story | Content |
|---|---|
| ST-186 | The four steps above |
| ST-187 | Command collision: foreign `anvil` on the PATH, offer `anv`; internal calls by absolute path |
| ST-188 | Brand: SVG mark (potrace), favicons, web manifest, sidebar, `docs/brand/` |
| ST-189 | README (absorbs PR #456), PRIVACY, CONTRIBUTING, AGENTS.md, guides |

## Switch-over, at the end

1. Boot out and delete `dev.openarbitre.serve`; **keep `google-client.json`** (the Google OAuth client, already copied to `~/.config/anvil/`); delete `Application Support/arbitre`, the rest of `~/.config/openarbitre`, the old log, hook and binary.
2. Sign, install, `anvil serve install`, reconnect Google.
3. Pilot: rename the GitHub repository (check who calls its Action) and the Google consent screen.

Before the large PR: sort out the draft PRs #254, #268, #294, #350.

## Status (2026-12-12, evening)

Done on `rebrand` (local, not pushed): rename (ST-186), brand assets (ST-188), colours frozen (`docs/brand/palette.md`). Full Rust suite and interface tests green at `bd31a44e`.

Left, in this order:
1. Themes in the interface: the two palettes, role names in every component (the four existing themes get the same roles), card edges, shadows, states, no bold; an automated greyscale and contrast test.
2. Wordmark "ANVIL" traced from the banner; flat mark and wordmark in the sidebar; full emblem on the empty Cockpit, an About screen and the README.
3. `anv` alias, only when a foreign `anvil` is already on the PATH (ST-187).
4. README and docs (ST-189), then switch-over and the large PR.

## Out of scope

Positioning, articles, preprint.
