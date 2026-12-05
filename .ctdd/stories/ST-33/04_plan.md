# Implementation plan — ST-33: Gesture deposit (v2)

v2 folds DA iteration 1 (`05_da_review.md`, `history/04_plan_v1.md`): F-1 (real `Git` everywhere, no `SimRepo` in the binary), F-2/F-3/F-7/F-9 (generations, replay adds edges, concurrency outcome, key without session), F-4 (by-hand copy), F-5 (invisible characters), F-6 (Q-ST33-5), F-8, F-10 to F-12.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md` (UX-1 to UX-6), `02_specs.md` (RG-ST33-*, INV-ST33-*, PROP-ST33-*), `03_archi.md` (decisions 1 to 6, spec amendments); frame `.ctdd/cadre/04_plan.md` v4.1 § ST-33 (L, 419 min, arbitrage moyenne), § Collisions, F-8, F-10.
- Arbitrations of 2026-12-05 are binding (end of file) and changed the specs; tasks below are amended `[Arb]`.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it. A catch-up session runs `cargo mutants --copy-vcs=true --jobs 1` on `crates/agents` (Full files) at the sprint's end and kills non-equivalent survivors; tests below assert exact values to make that cheap.

## Technical context
- **Codebase**: `arbitre-core` frozen (`item`, `module`, `ports`, `sim_ports`); `arbitre` CLI (`modules.rs`, `wiring/diff.rs` as the pattern, `tests/support/` conformance). New: `arbitre-agents`, `arbitre-sources`.
- **Stack**: Rust 2024, std crates, `proptest` (shared), `git` CLI in tests; no new dependency.
- **Patterns**: pure crate + thin `Module` impl in `wiring/` (as `diff`); ports injected through the module constructor; canonical `encode`; refusals as `ActionError::refusal`.

## Decisions taken by this plan (within the specs' latitude)
- **P-1** Three PRs, merge in order (merge commits only): PR 1 crates, git adapter, keys and all pure gesture rules (no behavior visible, 185 min), PR 2 the deposit module end to end (the J0 path, 130 min), PR 3 reports, framing batch, revalidate, docs (104 min).
- **P-2** One binary, the real `Git` adapter, everywhere. Acceptance tests run it on a **real temporary git repository** (`git init` under `std::env::temp_dir()`, unique name). The conformance run calls every action with its minimal input (relative `--copy`, short strings): each is a deterministic refusal or a success, identical across surfaces and subsets (checks 3 to 5, 7), so no simulated `Repo` is injected into the binary. `SimRepo` is used in unit tests of the pure and wiring logic only.
- **P-3** Settings (`critical_targets` only [Arb Q-ST33-3]) in tests are written through a module-owned helper used only by tests (`settings::write_for_test`, `cfg(any(test, feature = "sim"))`); no production writer (ST-44).
- **P-4** Idempotency reads the item first; the foundation's "id taken" refusal is never the mechanism.
- **P-5** `Git` shells out with `Command::new("git").args(["-C", copy, …])`, never `sh -c`; `tracked_clean` = `git -c core.fsmonitor=false -C <copy> status --porcelain --untracked-files=no` empty (F-10: other repository-controlled configuration, such as hooks, is residual risk of the threat model, stated in the PR body); absent directory → `NotFound`, not a repository or git failure → `Failed`; spawn error → `Unreachable`.
- **P-7** Replay and generations (RG-ST33-1.7): items of one key are found by `g-<hash(key ∥ n)>` for n = 0, 1, … until one is absent; a loop bounded by the count of `agents/gesture` records.
- **P-8** `ActionDescriptor` literals are built by one helper in `wiring/agents.rs` so ST-A1 PR 2's new field is a one-line rebase (F-11).
- **P-6** Every error id and command word from `01b_ux.md` is final; the new ids are added to the list in `CONTRIBUTING.md` in PR 3 (add-only).

## Prerequisite (not a task of this story)

**CI edge table.** `scripts/lib/graph.py` `ALLOWED` lacks `arbitre-agents` and `arbitre-sources`: `30-st01-graph.sh` reports "workspace crate missing from the allowed table", so **no PR of this story can be green** until the table has `arbitre-agents: {core}`, `arbitre-sources: {core}` and both added to `arbitre`'s set. Not editable from a code PR (frozen CI, `ci-change` label set by Quentin alone, no path under `crates/`).
- **Path A (preferred)**: CI-1 (lane F, soirée 4) carries these two rows and merges before PR 1; check at the start of the skeleton phase by reading `graph.py` on `main`.
- **Path B (fallback)**: a dedicated `CI-33` PR (`scripts/lib/graph.py` rows only, plus a unit test in the existing graph test file), opened by this lane, labelled by Quentin, merged before PR 1; 30 min, not on the critical path of other lanes.
- **Path C (last resort)**: develop on branches with the table patched locally and uncommitted; push nothing red.

## Pre-plan analysis

### Over-engineering detected
- A hashing crate or a `sha2` dependency for ids: replaced by FNV-1a-64 plus the stored key as collision guard (archi decision 1). Trade-off: not collision-proof, but a collision is refused, never merged.
- A signal for every refusal: dropped (archi decision 2); durable records and a list action instead.
- A `Launcher` or session registry for "verified" deposits: not here (ST-38a); `verified` is always `0`.
- An executable-path analyzer for RG-ST33-3.1: only the first word is read (contains `/`, starts `~` or `..`, or is absolute outside the copy). `ponytail:` shell metacharacters and interpreters (`sh -c "…"`) are not parsed; the empreinte and the go (ST-36/37) are the safeguards.
- Operation key for "engaging operations" (`gh pr` = first two words): a naive match; `ponytail:` upgrade when ST-44 defines how the pilot declares them.

### Under-engineering detected
- `apply_items` is read-validate-write; two identical deposits race only on the message `already deposited`, convergence holds by record identity (INV-ST33-3, PROP-ST33-3 verifies with two processes).
- `Repo` has nine methods; `Git` must implement all. Only `head` and `tracked_clean` are real; the others return `Failed("not implemented, ST-38a")`, named in a `ponytail:` comment. A contract test asserts the stub's error so that ST-38a notices.
- Module writing a refusal record then returning `Err`: checked against `crates/cli/tests/conformance.rs` (DA F-1): checks 3 and 4 accept writes of the module's namespace and items/edges; check 5 compares `(record, change)` pairs between subsets, which the refusal record (deterministic content, `ARBITRE_TEST_NOW` pinned) satisfies; check 7 compares exit code and document across surfaces. So the pattern is accepted as is; T-5 confirms with the first conformance run before building the rest.

### Risks identified
| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | CI edge table missing (see Prerequisite) | Haute | no PR green | Path A/B above; asked in "Questions for Quentin" |
| R-2 | Minimal conformance inputs hit git with a path that is neither refused deterministically nor absent | Basse | conformance red | relative `--copy` is refused before any git call (RG-ST33-5.1); first conformance run is T-5's first step |
| R-3 | Other lanes edit `crates/cli/Cargo.toml` and `modules.rs` at the same time (ST-05, ST-22) | Haute | textual conflict | one line each, alphabetical, rebase before merge, `Cargo.lock` taken from `main` |
| R-4 | Host git behaviour (safe.directory, locale, default branch) breaks the contract test | Moyenne | flaky tests | tests set `GIT_CONFIG_GLOBAL=/dev/null`, `LC_ALL=C`, explicit `init -b main`, local `user.*` |
| R-5 | Plain-title and locator defaults (Q-ST33-2) change | Moyenne | constants and 3 cases | constants isolated in one module with named consts |
| R-6 | Item id from FNV collides with a foundation-generated id format | Basse | `Create` refused | ids prefixed `g-` / `p-` (gesture, report point); asserted by a test |
| R-8 | ST-A1 PR 2 adds `pilot_only` to `ActionDescriptor` | Haute | rebase of every literal | P-8 helper |
| R-9 | Concurrent-deposit test flaky | Moyenne | red CI | outcome fixed by RG-ST33-1.7 (both exit 0, one item); assertions on counts only |
| R-7 | ST-44/ST-34 need fields not stored here | Moyenne | extension migration | extension fields are the archi's list; additions are add-only |

## Tasks

### PR 1 — crates, git adapter, keys, pure gesture rules (T-1, T-2, T-3)

#### T-1 : `arbitre-sources` and the `Git` adapter
- **Zone DDD** : Generic
- **Réf specs** : RG-ST33-5.4, 5.1 (adapter part); PROP-ST33-2 (contract)
- **Dépendances** : Prerequisite
- **Description** : new crate `crates/sources` (`arbitre-core` only), `git.rs` with `Git: Repo`; `head`, `tracked_clean` real (P-5), all other methods stubbed (see Under-engineering). `Cargo.toml` per crate, workspace member, `crates/cli/Cargo.toml` gets `arbitre-sources` (alphabetical).
- **Livrable** : `crates/sources/{Cargo.toml, src/lib.rs, src/git.rs, tests/git.rs}`; workspace member line.
- **Critère de complétion** : on a real temporary repository: head after two commits equals `git rev-parse HEAD`; dirty tracked file → `tracked_clean = false`; an untracked file → `true`; absent path → `NotFound`; a directory that is not a repository → `Failed`; a path with a space and a `;` is read correctly and no file is created by the `;` (wrong case tried: replace the argument vector by a shell string, watch the `;` test fail); the stubs return the named `Failed` error. `scripts/ci.sh` green (given the prerequisite).
- **Effort estimé** : S (50 min)

#### T-2 : `arbitre-agents` skeleton, keys, strip, settings reader
- **Zone DDD** : Core (`key.rs`, `strip`), Supporting (`settings.rs`)
- **Réf specs** : RG-ST33-1.7, 3.4, 5.3 (fingerprint canonical form), 1.3 (`strip_control` only); INV-ST33-3 (id part), 9, 13
- **Dépendances** : T-1 (same PR, no code dependency; ordering for review)
- **Description** : new crate `crates/agents`; `key.rs`: `canonical_key`, FNV-1a-64 `fn id(prefix, key)` (`ponytail:` ceiling), key-order-independent encoding via `arbitre_core::encode`; `strip_control` (`char::is_control`, ANSI sequences and the invisible set of RG-ST33-3.4); `settings.rs`: `Settings::read` from records, absent = empty; `rel_dir` normalizer.
- **Livrable** : `crates/agents/{Cargo.toml, src/{lib,key,settings}.rs, tests/key.rs}`.
- **Critère de complétion** : proptests: same key tuple ⇒ same id, one changed field ⇒ different key; id independent of map order; FNV known-answer vectors written literally; `strip_control` strips `\x1b[31m`, `\x07`, U+202E, U+200B and U+2028, keeps tab-free text unchanged, does not touch a string without control characters; `rel_dir`: `.`, `a/b` kept, `../x`, `/x`, `a/../b` refused; settings absent → `critical_targets` empty, malformed list → empty and reported (`Problem`-ready). Wrong case tried: change FNV offset basis, vectors fail.
- **Effort estimé** : S (45 min)

#### T-3 : Gesture rules (pure)
- **Zone DDD** : Core
- **Réf specs** : RG-ST33-1.3, 3.1 to 3.5, 4.1, 4.2, 4.4, 5.3, 6.1, 6.3; INV-ST33-2, 6, 7, 8, 10, 11, 12, 13
- **Dépendances** : T-2
- **Description** : `gesture.rs`: `Deposit`, `Facts`, `Gesture`, `Refusal`; one function per rule family (title, authorize, by-hand, decision, objects, category), `validate(&Deposit, &Facts) -> Result<Gesture, Refusal>` applying them in the fixed order title → form → scope → objects → category → copy facts, first failure wins (documented so tests can pin it). Copy facts are read by the wiring only after the pure rules on the other fields pass, so a bad title never depends on git (F-4/I-O order); the refusal key is built from the raw stripped inputs (F-8). Constants (4096, 3 letters, 20-char token, locator forms) named in one block (R-5). Fingerprint as canonical encoding. `verified` always `0`.
- **Livrable** : `crates/agents/src/gesture.rs`, `refusal.rs` (error ids and `to_action_error`), `tests/gesture.rs`.
- **Critère de complétion** : every row of the specs' matrices US-1 (rules only), US-3, US-4, US-5 (facts given as input) and US-6 passes with literal expected ids and fields [Arb Q-ST33-2/3: multi-line command accepted, draft/preprod accepted without settings]; boundaries: 4096 vs 4097 command characters, 2 and 4 vs 1 and 5 steps, options `a,b` vs `a,c`, 3 letters vs 2; proptests: any control or invisible character (including U+202E, U+2028) in a command refuses, in a title it is stripped; a valid gesture never changes under `validate` twice. Wrong case tried: flip `≤ 4096` to `< 4096`, boundary test fails.
- **Effort estimé** : L (90 min)

### PR 2 — gesture deposit end to end (T-5)

#### T-5 : Module wiring: three deposit actions, refusal record, listings
- **Zone DDD** : Supporting (sequencing); Generic where it only wires
- **Réf specs** : RG-ST33-1.1, 1.2, 1.4 to 1.8, 5.1, 5.2, 6.2; UX-1 to UX-6; PROP-ST33-1, 2, 3; INV-ST33-1, 3, 12
- **Dépendances** : T-1, T-3
- **Description** : `wiring/agents.rs`: `Agents<R: Repo>`; actions `agents.gesture.authorize`, `.by-hand`, `.decide`, `.list`, `agents.refusal.list`; sequence per `03_archi.md` (read settings and existing item → `Repo` calls outside any write → `validate` → refusal record or one `apply_items` with `Create`, `AddEdge`*, extension record); `--unblocks`, `--recipient`, `--category` defaults per UX; idempotent re-deposit; key-collision refusal; one line in `modules.rs` (`Agents::new(Git)`), The first step is a conformance run on a stub action set (R-2). Existence is read by generation (P-7); replay adds missing `--unblocks` edges only.
- **Livrable** : `crates/cli/src/wiring/agents.rs`, `modules.rs` line, `crates/cli/tests/agents_deposit.rs`, conformance registration of the module.
- **Critère de complétion** : on a real temporary git repository: a nominal authorize prints `deposited g-…` and `arbitre agents gesture list` shows form, category, `unverified depositor`; a refusal exits with the refusal category, writes **no** item, extension or edge (asserted by listing the store's records) and appears in `agents refusal list` with title and reason; a repeated deposit prints `already deposited` and the store holds one item and writes nothing (record count unchanged); two simultaneous identical processes leave one item and one extension and **both exit 0**; three redeposits after closing at an unchanged head give generations 1, 2, 3; a replay with an extra `--unblocks` adds the edge and prints `added 1 edge`; a resumed session id (`ARBITRE_SESSION` changed) is `already deposited`; `gesture list` shows what each gesture unblocks, its session or tool/chantier/copy, form, category, `unverified depositor`, and `address dropped` with the reason; `--json` carries the facts of UX-4; by-hand with an absent copy is refused, with a dirty copy accepted; a missing `--repo` or `--copy` is a usage error naming the flag; refusal then fixed retry creates the item and keeps the refusal record; dirty tracked file refused, untracked accepted, stale `--revision` names both ids; git missing (PATH emptied) gives a tool error and no refusal record; `--unblocks` creates the `blocks` edge, an unknown id or a loop refuses and writes nothing; wrong-form flag gives exit 2 naming the flag; conformance green for the module. Wrong case tried: write the extension before `validate`, the "refusal writes nothing" test fails.
- **Effort estimé** : L (130 min)

### PR 3 — reports, framing batch, revalidate, docs (T-4, T-6, T-7)

#### T-4 : Report rules (pure)
- **Zone DDD** : Core
- **Réf specs** : RG-ST33-2.1, 2.2, 2.3 (rules); INV-ST33-4, 5; PROP-ST33-4
- **Dépendances** : T-2
- **Description** : `report.rs`: point identity (key, else normalized title), ids `p-…` per (chantier, identity), selection of remaining/blocking points and their recipient (remaining → agent, blocking → pilot), batch parent id per (chantier, phase), framing questions validated with the T-3 decision rules.
- **Livrable** : `crates/agents/src/report.rs`, `tests/report.rs`.
- **Critère de complétion** : matrix US-2 rows 1 to 9 as pure-function cases with literal ids; proptest: any permutation of a batch gives the same set of ids; case and whitespace variants of a title give one id; the session id and tool are not inputs (compile-time: not in the signature). Wrong case tried: drop lowercase in normalization, the variant test fails.
- **Effort estimé** : S (45 min)

#### T-6 : Report action and framing batch
- **Zone DDD** : Supporting
- **Réf specs** : RG-ST33-2.1 to 2.3, UX journey 3; INV-ST33-5; PROP-ST33-4
- **Dépendances** : T-4, T-5
- **Description** : action `agents.report` (`--chantier`, repeated `--point KEY=TITLE`, `--framing-question`, `--phase`), one `apply_items` per report (atomic), `reported N new, M already known`; point item type `gesture`, form `point`; recipient `agent` for remaining, `pilot` for blocking [Arb Q-ST33-1].
- **Livrable** : `wiring/agents.rs` additions, `tests/agents_report.rs`.
- **Critère de complétion** : acceptance on the CLI: empty and all-done reports add nothing and exit 0; a remaining point is addressed to the agent and a blocking one to the pilot; replay after a new `ARBITRE_SESSION` adds nothing; two sessions same title give one item; 4 framing questions give 1 parent with 4 children and `parent` set (depth 1); one invalid question refuses the whole report and writes nothing (record count asserted); report order permutations over two processes converge. Wrong case tried: key the id on the session, the replay test fails.
- **Effort estimé** : M (40 min)

#### T-7 : Revalidate, docs, PR bodies
- **Zone DDD** : Generic
- **Réf specs** : RG-ST33-1.1 (revalidate), UX table; `CONTRIBUTING.md` glossary and error ids
- **Dépendances** : T-6
- **Description** : `revalidate` lists gestures whose extension no longer decodes; `CONTRIBUTING.md`: error ids (`gesture_title_unclear`, `gesture_form_invalid`, `gesture_scope_invalid`, `gesture_category_invalid`, `gesture_object_invalid`, `gesture_copy_invalid`, `gesture_key_collision`), glossary rows (gesture, form, depositor, refusal record), dependency line in `docs/decisions/ST-01-dependencies.md` only if a crate is added (none); README command list; `pr_body.md` for each PR with trade-offs and the "wrong case tried" lines.
- **Livrable** : `wiring/agents.rs` revalidate, docs, `.ctdd/stories/ST-33/pr_body.md`.
- **Critère de complétion** : a hand-corrupted extension record is reported by `revalidate`, never fatal; docs list every new id; `scripts/ci.sh` green.
- **Effort estimé** : S (19 min)

## Execution order

```
Prerequisite (CI table) → PR 1: T-1 ∥ T-2 → T-3 → PR 2: T-5 → PR 3: T-4 ∥ (T-6 after T-5) → T-7
```
Sizes sum to 419 min (50 + 45 + 90 + 130 + 45 + 40 + 19). J0 needs PR 1 and PR 2; PR 3 is not on the J0 path but is on ST-34's input (point idempotency) and ST-44's reading of stored fields (already in PR 2).

## Dependencies
- **In**: ST-A1 PR 1 (merged); the CI table prerequisite. Not ST-A1 PR 2, not S7 (spike findings only confirm that trust and `/tmp` are later concerns; copy checks here are git-only).
- **Out**: ST-34 (consumes `arbitre-sources`), ST-44 (extension fields, settings record layout, `pilot_only` writer), ST-37, ST-38a (`Git` stubs), ST-06 (refusal records, `agents gesture list`), ST-42 (fingerprints stub).
- **Collisions**: `crates/cli/Cargo.toml`, `modules.rs` (one line each, ST-05 and ST-22 also edit); every `ActionDescriptor` literal when ST-A1 PR 2 adds `pilot_only` (P-8); `arbitre-agents` and `arbitre-sources` are owned by lane A for the whole story.

## Invariants and properties to verify

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST33-1 (atomic write, refusal writes nothing) | T-5, T-6 | store record counts before/after on refusal; wrong case tried above |
| INV-ST33-2 (plain title) | T-3 | boundary cases, literal ids |
| INV-ST33-3 (same key, one item; generations) | T-2, T-5 | proptest on ids; replay writes no gesture field; three redeposits give three generations |
| INV-ST33-4, 5 (report identity, count) | T-4, T-6 | proptests + CLI replay |
| INV-ST33-6, 7, 8 (authorize, by-hand, decision) | T-3 | matrix rows, boundaries |
| INV-ST33-9 (strip) | T-2, T-3 | vectors, proptest |
| INV-ST33-10 (objects) | T-3 | locator forms, required main object |
| INV-ST33-11 (form × category) | T-3 | full 3 × 5 matrix test |
| INV-ST33-12 (verified 0, identity stored) | T-3, T-5 | acceptance with and without `ARBITRE_SESSION` |
| INV-ST33-13 (rel_dir, canonical fingerprint) | T-2, T-3 | proptest, order independence |
| PROP-ST33-1 (refusal visible) | T-5 | CLI: refusal listed; tool error not listed |
| PROP-ST33-2 (copy checks) | T-1, T-5 | real temporary git repository |
| PROP-ST33-3 (concurrent deposits) | T-5 | two processes, one SQLite file; both exit 0, counts only |
| PROP-ST33-4 (report order) | T-4, T-6 | permutation proptest, two processes |

Mutation: none in this plan; catch-up session at the sprint's end on `crates/agents/src/{gesture,key,report}.rs` (Full).

## Questions for Quentin
- **Q-ST33-1, Q-ST33-2, Q-ST33-3** of `02_specs.md` (defaults hold).
- **Q-ST33-5:** refused deposits visible as a durable list, not as a signal (the cadre said signal). Default (a), see `02_specs.md`.
- **Q-ST33-4 (CI):** may the lane open a `CI-33` PR (graph table rows only) if CI-1 does not carry them, and will you set its `ci-change` label? Default: yes, Path B.

## Arbitrations (Quentin, 2026-12-05)

- **Q-ST33-1:** remaining points are never lost: a **remaining** point becomes an item addressed to the agents (listed by `arbitre item list`, picked up by the next session); a **blocking** point goes to the pilot's stack, since a block may need him. (Hybrid of (a) and (b).)
- **Q-ST33-2:** plain-title rule and locator forms confirmed. **Command limit raised**: multi-line commands allowed, sanity cap 4096 characters; the 200-character one-line rule came from pasting into a terminal (pain point 17), which the interface and the executor make moot (the PWA shows the full command with a copy button; the executor runs it).
- **Q-ST33-3:** `draft` and `preprod` gestures are **accepted** now (no refusal waiting for ST-44).
- **Q-ST33-4:** a dedicated `CI-33` PR adds `arbitre-agents` and `arbitre-sources` to `graph.py` `ALLOWED`; Quentin sets `ci-change`.
- **Q-ST33-5:** durable list, `arbitre agents refusal list`.
