# Contributing to Anvil

How to work day to day (cycle, tests, checks before a push, PRs) is in [AGENTS.md](AGENTS.md); it applies to humans too. This page holds the project rules. Changing one is a **foundation amendment**: the pilot grants it, and it is dated in a decision record ([docs/decisions/](docs/decisions/)).

## AI-assisted contributions

This project was developed with generative AI, and AI-assisted contributions are welcome on three conditions:

1. The change passes the checks its PR must list.
2. You can explain the code you submit and the main trade-offs it makes, as if you had written it yourself.
3. For critical components (zone `Full`: the merge engine, cryptography, security), you can also explain the implementation details.

You remain responsible for the code you submit, whoever or whatever wrote it.

## Branches and checks

- `main` is protected: every change goes through a PR, docs and `.ctdd/` included.
- The GitHub workflows are off during the engine-first rebuild: a PR merges when its local checks pass and its body lists them ([decision](docs/decisions/engine-first-refonte.md)).
- A change to `.github/`, `scripts/` or `.anvil/` needs the `ci-change` label on its PR. **The label is Quentin's: an agent sets it only when he asks for it on that PR.**
- `ci.sh`, the judge, mutation testing and secret false positives: [docs/ci.md](docs/ci.md).

## Zones

Each file has a zone that says how strictly it is checked: `Full` (strictest), `Std` or `Gen`. Zones are declared in `.ctdd/stories/ST-xx/zones.toml`; the strictest declaration wins and an undeclared file is `Full`. Format: [docs/ci.md](docs/ci.md).

## Archived documents

The documents of closed stories that nothing reads any more were removed from the tree; git keeps them at commit `dec65256`, which is on `main`. In a `state.json`, `dec65256:<path>` names such a document: read it with `git show dec65256:<path>`. A bare file name in an old note resolves the same way, under its story's folder; `git ls-tree -r --name-only dec65256 .ctdd/stories/ST-xx` lists that folder. The proof named by a phase's `ref` stays in the tree when it is a file of its own ([contract](docs/contract/ST-233.md)).

## Language

Everything public in this repository is written in English: code, comments, messages, docs. The ST-01 cycle documents in `.ctdd/` are kept in French as history; they are not translated. `docs/glossary.md` maps their terms to the names used in the code and defines the project's terms.

## Dependencies

- Shared dependencies and their declaration are in `docs/decisions/ST-01-dependencies.md`. A component inherits them with `workspace = true`, without repeating the version.
- A new shared dependency, or a tool version bump (`scripts/tools.env`, `rust-toolchain.toml`), is a foundation amendment.
- On a `Cargo.lock` conflict, never merge by hand: take `main`'s (`git checkout origin/main -- Cargo.lock`), then run `cargo check --workspace`.

## Merge engine (`anvil-core`)

- `anvil-core` is `#![no_std]` + `alloc`: no system time, no I/O.
- A local write goes **only** through `Log::write`, which computes `seen` and stamps the write. `Log::merge` is reserved for received batches.
- **Deserialization contract (ST-02 onwards)**: the round trip of a `Write` is exact, `seen` included. Otherwise a re-emitted copy is an identity with two contents, hence an anomaly.

## Frozen contract

> **Thawed during the engine-first rebuild** ([decision](docs/decisions/engine-first-refonte.md)): a change states itself and its migration in its PR. The contract is frozen again as v2 when the engine is stable.

Changing any of the following is a foundation amendment. The files whose change always takes the full cycle are listed in `scripts/full-paths.toml`.

- **Rust types**: `ActionDescriptor`, `Schema`, `Property`, `Value`, `Output`, `Category`, `ActionError`, `Module`, `Context`, `ModuleStore`, `Problem`, `Ai`, `AiError`, `Store`, `StoreError`, `Clock`, `Item`, `Edge`, `ItemOp`, `ItemType`, `StoredStatus`, `ItemStatus`, `Recipient`, `Creator`, `Actor`, `SourceFreshness`, `BadRecord`, `ItemApplyError`, `Repo`, `PortError`, `Place`, `Context.caller`, and the `ModuleStore` methods `item`, `items`, `edges`, `apply_items`. `Clock::timezone` returns a `jiff::tz::TimeZone`: a major `jiff` upgrade is an amendment. Other public items of `anvil-core` are not frozen.
- **Record layouts**: `anvil/module-state/<device hex>`, `anvil/signal/<device hex>-<ms>-<source>`, `anvil/item/<id>`, `anvil/edge/<id>` ([glossary](docs/glossary.md)).
- **Error ids**: added, never removed.
- **Test tooling**: `crates/cli/tests/support/` and `crates/cli/tests/conformance.rs` change only as described in [docs/testing.md](docs/testing.md).
- **Reserved module ids**: the foundation's command words (including `settings`) and `memory`, `item`, `serve`, `mcp`.

What each story added is in [docs/contract/](docs/contract/), one file per story, never here.

## Adding a module

1. One file `crates/cli/src/wiring/<id>.rs` that implements `Module<SqliteStore>` (`wiring/fake.rs` is the example).
2. One line in `all()` of `crates/cli/src/modules.rs` that adds it, plus its `mod` declaration.
3. A module in its own crate (`anvil-diff`) also adds one dependency line to `crates/cli/Cargo.toml`.

A module may instead be a crate `crates/<id>` that implements `Module<S: Store>` for any store (`anvil-plan` is the example): then there is no wiring file, only the dependency in `crates/cli/Cargo.toml` and the line in `all()`.

Nothing else: the help, `module enable`'s choices, `module list` and the conformance test pick it up. The id has the name-segment form and must not be `anvil`, `module` or `test` (the foundation's id and command words); the whole build is checked at every start and a bad id exits 3 `catalog_invalid`. A module reaches only its own namespace, through `ctx.store`.

## Adding a surface

See [docs/testing.md](docs/testing.md#adding-a-surface).

## Network clients

No network client may disable the proxy settings, and each adapter asserts in its own test, through `Observer`, that its traffic is recorded. Details: [docs/testing.md](docs/testing.md#network-clients).
