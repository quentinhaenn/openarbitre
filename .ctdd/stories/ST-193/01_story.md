# ST-193 — Setup knowledge attached to its files (light cycle)

Light cycle (size S/M, zone Std: `crates/web/ui/src/setup.ts`, `agents_setup.rs`, `kg.rs` `link_facts`; no frozen-contract, authorization, presence or executor file touched).

## Origin

Pilot friction (real blocker): knowledge validated from the project setup is attached to no file, so `anvil kg context-for --files file:<repo name>:<path>` finds nothing and a coder's code pack gets no memory. Evidence: node `n-cf52ac0b…c9eec6a06636` (project Anvil, finding on `crates/agents` and `adapters/claude_code.rs`).

## Root cause (traced)

`setup.ts` `nodeInput` writes `concerns:file:${repo}:${f}` with `repo = r.repo`, the ABSOLUTE path (`agents.setup.show` row `repo`). Anchors are read by registry NAME (`agents_pack.rs` `memory_lines` seeds `file:{name}:{path}`; `CodeAnchors::dir`). The stored edge is `file:/Users/…/openarbitre:crates/…`: `context-for` finds it only with that path as repo (freshness `unresolved`), never with `file:openarbitre:…`. `kg.rs` `link_facts` accepts it silently: `validate::resolve` takes any parseable `Ref` (`Ref::parse` splits at the first colon, so a path parses as a repo). The show row carries no registry name, so the UI cannot do better.

## Need

A knowledge item validated from the setup is found by `context-for` on each of its files, and a link no anchor resolver can reach is refused, not stored.

## Acceptance criteria

- AC-1 `agents.setup.show` rows carry `name`, the project registry name of the repository (`with_declared` joins `names` next to `declared`, same order).
- AC-2 A knowledge item's links use that name: `concerns:file:<name>:<path>` (`applies_to` for a convention). The epic input keeps the path.
- AC-3 After validating a setup item, `context-for --files file:<name>:<path>` returns it for each of its files.
- AC-4 `anvil.kg.node.add` (and `supersede`, same `link_facts`) refuses with `kg_link_unresolved` a `file:`/`sym:` link whose repository is not a registry name readable by the caller; nothing is written.
- AC-5 An item with no file stays as today (hypothesis, no link); so does an item whose row has no registry name (no path link is sent).

## Tasks

- T-1 `crates/cli/src/wiring/agents_setup.rs`: `with_declared` adds `names` (from `p.names`, parallel to `repos`); `setup_show` puts `name` on each row (schema `repo_row` too) (AC-1).
- T-2 `crates/web/ui/src/setup.ts`: `SetupRepo.name` read in `toSetup`; `plan` passes `r.name` to `nodeInput`, empty name means no links (AC-2, AC-5). Update the old assertions in `setup.test.ts` / `tiers.test.ts` that use `/r` as link repo.
- T-3 `crates/cli/src/wiring/kg.rs` `link_facts`: for `Ref::File`/`Ref::Symbol`, refuse when the repo is not in `self.anchors()` names (AC-4). Reuse `CodeAnchors`/`self.projects`. Existing `kg_tests.rs` anchors built from `f.p.display()` (about 8) become `file:<basename>:…`, or the registry name.

## Out of scope / follow-up (pilot decides)

- Re-anchoring nodes already validated (at least the node above): a one-shot fix is needed, since edges are append-only facts. Proposed follow-up: a pilot-run script that lists nodes with a `file:/…` object and re-writes the link by name (`anvil kg unlink` then `link`), run once by the pilot.
- Directories in `files`: stay `file:<name>:<dir>` (context_for takes dirs as seeds); no change.
