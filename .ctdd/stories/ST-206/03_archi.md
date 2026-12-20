# Architecture frame — ST-206: B.1 Facts and evidence

Binding inputs: `02_specs.md` (RG-ST206-1 to 46), `.ctdd/cadre/mvp/decision-diff/04-architecture.md` (pipeline, report contract v1, "Reads for C"), ST-199 (`LineMap`, `CANON`, PR #500, open) and ST-200 (F-476, PR #499, open). Code read on `origin/main` at `c94c4998`. Pilot points P-1 to P-12 of the specs are taken as recommended and stay **pending pilot**. Plan v2: the devil's advocate (`05_da_review.md`) is folded; four PRs (1, 2, 3a, 3b). Nothing here is code.

## Codebase scope

### Impacted modules (existing)

| File | Role today | Change | PR |
|---|---|---|---|
| `crates/diff/src/checkout.rs` | git shell at a sha: `read_tree`, `blob_at`, `tree_files`, `commit_sha`, `has_commit`; private `Batch`, `rev_ok`, `tree_entries` (lossy UTF-8) | add `rev_safe` (RG-1: 40-hex or `refs/{heads,remotes,tags}/`), `entry_at` + `read_at` (RG-2 to 5), `list_files` (RG-9, cap `MAX_LIST`); every B.1 git call without lazy fetch (RG-49); `Batch::blob` gains a cap variant; `read_tree_capped` beside `read_tree` | 1, 3a |
| `crates/diff/src/lib.rs` | `summarize_with`, private `zones_of_tree`, `with_list` | `pub mod` lines for new files; `zones_of_tree`/`with_list` become `pub(crate)` for RG-41 (importance floor) | 1, 2, 3 |
| `crates/diff/src/repo.rs` | hermetic `git()`, `run()`, `root()` | reused; **B.1's calls add `--no-lazy-fetch`** and the env `GIT_NO_LAZY_FETCH=1`, `GIT_TERMINAL_PROMPT=0` through a B.1-side wrapper (`repo.rs` itself unedited if the wrapper lives in `checkout.rs`/`blocks.rs`; decided at the PR 1 skeleton) | 1 |
| `crates/diff/src/extract/mod.rs` | `MAX_CHANGED_FILES = 300`, `ExtractError::ChangeTooLarge` | **reused**: the one constant for RG-28's 300 cap | - |
| `crates/diff/src/radius.rs` | change-level radius (zone **Std**, ST-119 `zones.toml`) | reused by `impact` (per-symbol call, see RG-35); a `per_symbol` sibling only if needed | 3a |
| `crates/diff/src/zones.rs` | `Zones`, `strictest`, `covered_zone`, `with_full_paths` | reused by the importance floor | 3 |
| `crates/cli/src/serve/gate.rs` | `needs_declared_repo` = 2 names (l.257), serve route only | +3 names (`repo.files`, `repo.file`, `diff.excerpt`); the check is also enforced at the choke point shared by MCP and CLI (P-10, RG-12). The new gate tests live in `crates/cli/tests/gate_repo_reads.rs`, not in this Full file | 1 |
| `crates/cli/src/modules.rs` | `all()` list, one `#[path]` line per module | `#[path = "wiring/repo.rs"] mod repo;` + `Box::new(repo::Repo)` | 1 |
| `crates/cli/src/wiring/diff.rs` | module `diff`, 611 lines (already over the 600-line read threshold) | **wiring lines only** (descriptor delegations, `match` arms, the `COMPARISON` constant); all logic, including the `revalidate` extension (decode, recompute `sha256`), lives in `diff_read.rs` (DA O-23) | 1, 3b |
| `crates/cli/src/wiring/diff_tests.rs` | tests | untouched (new tests in new files) | - |
| `docs/contract/ST-206.md` | - | new, add-only | 1, 2, 3 |

### New files and targeted tree

```
crates/diff/src/
├── checkout.rs      ← +rev_safe, entry_at, read_at, list_files, read_tree_capped        (Full, PR 1/3)
├── reads.rs         ← new: path/rev validation, kind+mime, base64, excerpt window, ReadError→ActionError   (Std, PR 1)
├── model.rs         ← new: Block, Fragment, Range, Observation, Evidence, Ref, Comparison, Report, Decision types + to_value, parse_fragment_id; Guarantee/Changed/WithdrawnDecision/interpretation opaque (`Value`)   (Std, PR 2)
├── blocks.rs        ← new: CANON_ARGS, diff run, unified-diff parser, blocks, fragments, content hash, anchor, carry   (Full, PR 2)
├── comparison.rs    ← new: key (RG-25), build engine over analyzers, statuses (RG-28), pin (RG-29)   (Full, PR 2)
├── analyzers/       ← new (PR 3a): mod.rs (Analyzer, Context), files.rs, rules.rs, tests.rs, impact.rs, laws.rs, structural.rs   (Std)
├── evidence.rs      ← new: seven verifiers, range and identifier checks (RG-36 to 38)   (Full, PR 3b)
├── mechanical.rs    ← new: eligibility (RG-39)   (Std, PR 3b)
└── account.rs       ← new: account (RG-40) + deterministic profile (RG-41)   (Std, PR 3b)
crates/cli/src/wiring/
├── repo.rs          ← new module `repo`: repo.files, repo.file   (Gen, PR 1)
├── diff_read.rs     ← new: diff.excerpt descriptor+handler (PR 1); diff.report descriptor+handler, comparison store (write-if-absent plus post-write check), revalidate extension, ports (PR 3b)   (Gen)
crates/diff/tests/   ← reads.rs, blocks.rs (names `st206_*`), report_fixtures.rs, report_engine.rs, fixtures/report/**   (Gen)
crates/cli/tests/    ← repo_reads.rs, gate_repo_reads.rs, diff_excerpt.rs (PR 1), comparison_store.rs, diff_report.rs (PR 3b)   (Gen, declared in zones.toml)
```

`#[path]` for `diff_read.rs` follows the `diff_tests.rs` pattern in `wiring/diff.rs`.

## Existing patterns identified

| Pattern | Location | Respect? | Notes |
|---|---|---|---|
| Engine in `anvil-diff`, wiring only wires | `lib.rs`, `wiring/diff.rs` | Yes | all rules in the crate; wiring owns store, clone registry, ports to other modules |
| Hermetic git: system/global config off, `GIT_*` removed | `repo::git`/`run` | Yes | segmentation and reads call `run` only; CANON's env vars are already set by `git()` |
| Injected per-file indexer `&dyn Fn(&str)->FileIndex` | `readers_with`, `summarize_cached` | Yes | engine takes the same closure so the CLI passes the cached indexer (`code::cache_db`) |
| Store record: `view.state(cat,id)` / `Change::field("body", ..)` / `view.apply` | `wiring/diff.rs` `store()`, `stored()` | Extended | new `store_comparison` is write-if-absent and refuses a different body (`comparison_conflict`), unlike `store()` which rewrites |
| `revalidate` returns `Problem` per unreadable record | `wiring/diff.rs` | Extended | comparison records: body decodes and `sha256(encode(key fields))` equals the id (key is recomputable from the body) |
| Prefix dispatch: first word of the action = module id (`call.rs` `modules::get(first)`) | `call.rs::execute` | Yes | forces `repo.*` into a new module; `diff.excerpt`, `diff.report` stay in `diff` |
| Canonical encoding `anvil_core::encode(&Value)` sorted keys | `core/value.rs` | Reused | comparison bytes, key preimage |
| `sha2` already a dependency of `anvil-diff` | `Cargo.toml` | Reused | content hash, keys. No new dependency; base64 hand-written (about 10 lines, `reads.rs`) |
| Snapshot lazily read through one `cat-file --batch` | `checkout::read_tree` | Reused | analyzers read both trees through it |
| `needs_declared_repo` + `with_declared_repo` on the serve route only | `serve/gate.rs` | Yes | Q6: CLI route not re-checked (as today) |

## Interfaces

### PR 1 (reads). `checkout.rs` additions

```
pub const MAX_READ: usize = 1_048_576;
pub fn rev_safe(rev: &str) -> bool;                                  // RG-1: 40-hex or refs/{heads,remotes,tags}/..., <= 200 bytes; commit_sha stays the resolver
pub const MAX_LIST: usize = 20_000;                                   // RG-50
pub struct Blob { pub oid: String, pub size: usize }                 // an exact file entry
pub fn entry_at(root, oid: &str, path: &str) -> Result<Option<Blob>, String>   // RG-2/3: --literal-pathspecs ls-tree -z --full-tree <oid> -- <path>; byte-equal path, mode 100644/100755
pub fn read_at(root, blob: &Blob) -> Result<Vec<u8>, ReadAtError>    // cat-file -s checked against MAX_READ first (RG-5), then `cat-file blob <oid>` (no filter, no textconv)
pub fn list_files(root, oid: &str) -> Result<Vec<Vec<u8>>, String>   // ls-tree -r -z --full-tree, modes 100644/100755 only, raw bytes
```

Every call here runs with no lazy fetch (RG-49): a missing object is `object_not_local`, never a network read. `tree_entries` is lossy UTF-8, so `entry_at`/`list_files` parse `-z` output as bytes (a non-UTF-8 path is compared and dropped, never mangled). `blob_at`, `tree_files`, `read_tree` keep today's behaviour (`blob_at` stays "wrong" for `:/x`; its callers are not changed, boy-scout note only).

### `reads.rs` (pure, tested without git where possible)

```
pub enum ReadError { InvalidRev, PathAbsent, TooLarge, NotText, RangeInvalid }  // each → ActionError::refusal(id)
pub fn valid_path(p: &str) -> bool;                       // RG-2 shape
pub enum Content { Text(String), Image { mime: &'static str, bytes: Vec<u8> } }
pub fn classify(path: &str, bytes: Vec<u8>) -> Result<Content, ReadError>;   // RG-6
pub fn base64(bytes: &[u8]) -> String;                    // RG-7
pub struct Excerpt { window: (u32,u32), lines: Vec<(u32,String,bool)> }
pub fn excerpt(text: &str, start: u32, end: u32, context: u32) -> Result<Excerpt, ReadError>;  // RG-10, window cap 2000
pub fn read_file(root, rev, path) -> Result<(String /*40-hex*/, usize, Content), ReadError>;   // one path shared by repo.file and diff.excerpt
pub fn list_under(root, rev, under: &str) -> Result<(String, Vec<String>), ReadError>;         // RG-9
```

One read path (`read_file`) for `repo.file` and `diff.excerpt`, and later for the `git_blob` verifier (DRY: three consumers, one reader).

### PR 1 wiring

- `wiring/repo.rs`: `pub struct Repo` implementing `Module` (`id() = "repo"`), two descriptors (`mutating:false`, `pilot_only:false`, `requires_network` empty, `LoggedAs::None`), `execute` calls `reads::*`. Input `repo` must be an absolute directory; otherwise, not a git repo, or `root(repo)` not equal to the canonical `repo` (a directory below a top level would climb to an enclosing repository): `not_a_repository`. Root resolved by `anvil_diff::repo::root`.
- **Declared repository on every path (P-10, RG-12).** Evidence: `mcp/call.rs` runs every tool as `Principal::Agent` and an unproven caller sees the full tool list, while `needs_declared_repo` is called only in `serve/gate.rs`. The PR 1 skeleton begins with a read-only trace of the serve, MCP and CLI routes to a **single choke point** (the dispatch layer all three share); if none exists, one function `declared(repo) -> Result<(), refusal>` is called by the three handlers, fed by the same projects source as the gate (foundation rule: the module cannot read other modules, so it receives a port from the wiring). The choice is reported to the pilot before code.
- `wiring/diff_read.rs`: `excerpt_descriptor()` and `excerpt(input)`; sides: `ref` is the commit read, `side` echoed (RG-10, Q5); the contract says `old` takes `comparison.base.resolved`, never `requested_oid`.
- `serve/gate.rs`: three names added to `needs_declared_repo`; test pairs each with `repo_not_declared` (`repo: "/other"`).
- Schema output uses existing `Schema` builders (`prop`, `string`, ints) from `foundation`.

### PR 2: types, segmentation, comparison

```
// model.rs (all optional keys absent, never null; to_value() gives anvil_core::Value, sorted by the encoder)
struct Range { start: u32, end: u32 }
struct Fragment { id: String, side: Side, line: u32, symbol: Option<String> }
struct Block { occurrence: String, content: String, path: String, old_path: Option<String>, old: Option<Range>, new: Option<Range>,
               symbols: (Option<String>, Option<String>), fragments: Vec<Fragment>, mechanical: Option<Mechanical>, unreadable: Option<Unreadable> }
struct Analyzer { name: String, version: String, status: Status, limits: Vec<Limit> }
struct Comparison { key, base: {requested_oid, resolved}, head, segmentation, analyzers, blocks, observations }

// blocks.rs
pub const CANON_ARGS: [&str; N]   // compared with the fenced command of docs/contract/ST-199.md by a parity test (RG-47)
pub fn canon_diff(root, base: &str, head: &str) -> Result<Vec<u8>, SegError>;      // via repo::run, from the root, no lazy fetch; bytes (RG-48)
pub fn section_count(root, base, head) -> Result<usize, SegError>;                // CANON pins + `--raw -z`, for the 300 cap before the text is read
pub fn segment(diff: &[u8], index: &dyn Fn(&str)->FileIndex, trees: &Trees) -> Result<Vec<Block>, SegError>;   // parser on bytes, RG-16/17/19/20/21/22/48; sorts sections by block path (RG-24); counts fragments from headers first (RG-50)
impl Block { pub fn anchor(&self) -> Anchor }                                     // RG-18 (anvil_core::Anchor)
pub fn carry(map: &LineMap, b: &Block) -> Result<Carried, LineMapError>;          // anchor path = old_path.unwrap_or(path)

// comparison.rs
pub struct Versions(BTreeMap<String,String>);   // analyzer versions + segmentation, input so a test can change one
pub fn key(versions: &Versions, base_requested: &str, head: &str) -> String;       // RG-25
pub fn build(pin: &Pin, versions: &Versions, analyzers: &[&dyn Analyzer], index: ...) -> Result<Outcome, ActionError>;   // PR 3b adds the evidence-verify and mechanical steps here (Full file, listed in 3b's stops)
pub enum Outcome { Built(Comparison), Unavailable { reason: &'static str } }       // change_too_large | no_merge_base | too_many_fragments | comparison_too_large
pub fn encode(c: &Comparison) -> String;                                           // anvil_core::encode(to_value)
```

In PR 2 `build` takes an empty analyzer list in production wiring tests only for key and segmentation; the six real analyzers arrive in PR 3. The analyzer list in the key's `analyzers` map is the list passed in, so PR 2's fixtures-engine test supplies the six names at `"1"` with stub analyzers for key checks and the byte-for-byte test (`report_engine`) is gated on PR 3 (`#[ignore = "ST-206 PR 3: analyzers"]` with story id, per AGENTS.md).

**`LineMap` consumption.** `anvil-diff` already depends on `anvil-core` (`scripts/lib/graph.py` `ALLOWED["anvil-diff"]` includes it): **no new edge, `make graph` unchanged, `scripts/lib/graph.py` untouched**. Only `blocks.rs` imports `anvil_core::{Anchor, Carried, LineMap, LineMapError}`. `Block::anchor()` is pure; `carry` is a three-line adapter (`u32` ranges match `Anchor`'s `u32`; an out-of-range line is `Unmapped`, never a panic). `LineMap::parse` takes `&str`: it gets `String::from_utf8_lossy` of the **same bytes** segmentation parsed (RG-15, RG-48: only content lines can differ, LineMap reads headers and paths; a `not_utf8` block is never carried). B.1 never picks the base pair for carrying (B.2).

**Own parser vs `LineMap`'s.** #500's section/path parser is private. `blocks.rs` needs hunks, quoted paths, rename headers. Plan: write the minimal parser here (hunk headers + `diff --git`/`rename`/`---`/`+++` + C-unquote) and add a parity test that, for every section of ST-199's `paths.patch` and `renames.patch`, our `(old_path, path)` agrees with `LineMap::carry` behaviour. Duplicated twice at most; if a third consumer appears, ask A x B to export it (not now).

### PR 3a: analyzers; PR 3b: evidence, account, report

PR 3a holds `checkout::read_tree_capped` and `analyzers/*` (nothing publishes a comparison yet, so no evidence is exposed unverified); PR 3b holds `evidence.rs`, `mechanical.rs`, `account.rs`, the store and `diff.report`, and adds the verify and mechanical steps to `comparison::build`.

```
// analyzers/mod.rs
pub struct Context<'a> { blocks: &'a [Block], head: &'a Snapshot<'a>, base: &'a Snapshot<'a>, root: &'a Path, head_oid, resolved_base, index: &'a dyn Fn(&str)->FileIndex }
pub trait Analyzer { fn name(&self)->&'static str; fn version(&self)->&'static str; fn run(&self, c: &Context) -> Result<Output, String>; }
pub struct Output { observations: Vec<Observation>, limits: Vec<Limit> }
pub fn all() -> Vec<Box<dyn Analyzer>>;      // six, name order
```
(One trait with six implementors satisfies the spec's "a test supplies a failing one"; it is the one justified trait of the story.)

```
// evidence.rs
pub trait Ports { fn exists(&self, r: &Ref) -> Result<bool, String>; }     // the five non-git types; wiring passes |_| Ok(false) (fail closed)
pub fn verify(r: &Ref, root: &Path, ports: &dyn Ports) -> Result<(), Dropped>;    // seven types, RG-37
pub fn check_range(ev: &Evidence, file: &str, claim_id: Option<&str>) -> Result<(), Dropped>;   // RG-38
// mechanical.rs  pub fn eligible(blocks: &[Block], obs: &[Observation], files: &Trees) -> Vec<(occurrence, Mechanical)>
// account.rs     pub fn account(c: &Comparison, decisions: &[Decision]) -> Account;  pub fn deterministic(c: &Comparison, zones: &Zones) -> Vec<Decision>
```

`evidence::verify` for `git_blob` reuses `reads::read_file` minus the size test (RG-37 "size not tested"): `entry_at` only.

`impact` reuses `radius::radius` internals: it needs a per-symbol caller; spec RG-35 says `Project::impact` of a single symbol. If `radius.rs` exposes only a change-level function, add a small `pub fn per_symbol(..)` sibling there (the file is Std, ST-119 `zones.toml`; not in `full-paths.toml`).

### `diff.report` wiring (PR 3, `wiring/diff_read.rs`)

1. Parse `pr` (`pr_locator`, as `summary`), `head` 40-hex (`head_ok`), `base` optional 40-hex with `base_ref` (else both from `checkout::default_base`; `base` without `base_ref` is `pr_input_invalid`); refusals `pr_input_invalid`, `pr_not_local` (via `clone_of`), `head_unavailable` (`has_commit`), `base_unavailable` (new).
2. `merge_base`, pin (`context_revision = sha256(encode({"base_ref","profile":"deterministic"}))`, P-9; the report's `base.requested_ref` is the same `base_ref`), `build`.
3. Read `COMPARISON` by key; if absent, build and `store_comparison` only when complete (RG-27: write-if-absent, then re-read and compare bytes; a different body is `comparison_conflict`, so the concurrent-call race is detected). Comparisons of other heads of the same PR are never touched (RG-51). Then `account` + `deterministic` profile; report key per RG-42.
4. Ports for `Ports::exists`: closure `|_| Ok(false)` now.

### Store keys

Module `diff`, category `comparison`, id = comparison key (64-hex), field `body` = `encode(comparison)`. Written only if absent and checked after the write (the store has no compare-and-set); same id and other bytes: tool error `comparison_conflict`; `revalidate` problem `comparison_unreadable`, its logic in `diff_read.rs`. No report record in B.1 (B.2 owns `REPORT/<pr>/<key>` and `CURRENT/<pr>`). Constant `COMPARISON` next to `SUMMARY`/`CLONE`/`REVIEW` in `wiring/diff.rs`, imported by `diff_read.rs`. All of this lands in PR 3b, together with its first caller (`diff.report`), so PR 2 carries no dead code in the `anvil` binary crate (clippy `-D warnings`, DA O-15); PR 2's `comparison.rs` is in the library crate (`pub`).

## Data flow

```
diff.report {pr, head, base?}
 gate (not a repo.* action, no declared-repo check: pr→clone registry)
 → clone_of(pr) ─► root; has_commit(head), has_commit(base)
 → resolved = merge-base(base, head)   ──none──► Unavailable no_merge_base
 → section_count(CANON pins, --raw)    ──>300──► Unavailable change_too_large   (no analyzer runs)
 → fragments from hunk headers > 20 000 ──► Unavailable too_many_fragments
 → canon_diff(resolved, head) ─► text ─┬─► blocks::segment ──► Vec<Block> (symbols via index on read_tree_capped snapshots)
                                       └─► (kept for LineMap::parse by B.2's carry; not stored)
 → analyzers (name order, each isolated) ─► observations + limits
 → evidence::verify (drop + limit) ─► mechanical::eligible (last) ─► Comparison
 → encode > 8 MiB ─► Unavailable comparison_too_large
 → store_comparison if every analyzer ok (write-if-absent, check after)
 → account(comparison, deterministic decisions) ─► Report (never stored in B.1)
repo.file/repo.files/diff.excerpt: (declared repo on every route, P-10) → reads::* → checkout::{commit_sha, entry_at, read_at, list_files}
```

## Determinism and hostile configuration

- One command: `repo::git` pins system/global config off and removes `GIT_*`; `CANON_ARGS` adds the `-c` pins, `--no-relative`, prefixes, trailing `--` (ST-199). A test parses the fenced command in `docs/contract/ST-199.md` and compares tokens to `CANON_ARGS` (parity; red if either drifts).
- **Gaps in `CANON` as written in #500: ten rows, owned by RG-47** (submodule ignore in `.gitmodules` and config, `diff.submodule`, `bigFileThreshold`, `core.attributesFile`, checkout `.gitattributes`, `info/attributes`, `orderFile`, inexact `renameLimit`, partial-clone lazy fetch). B.1 cannot freeze `CANON` (ST-199 owns it, PR #500, open): P-6 is the amendment to ST-199 before it merges; B.1 holds `CANON_ARGS` as a Rust const, a parity test against the contract text, one hostile test per row (rows that need the amendment are `#[ignore = "ST-206: ST-199 CANON amendment pending, hole n"]` until it lands), minimum git 2.44. Two rows B.1 closes itself: `orderFile` by sorting sections by block path (RG-24), lazy fetch by `--no-lazy-fetch` on every B.1 call (RG-49). `info/attributes` stays a documented limit with a test that pins it.
- Output ordering: blocks by (path bytes, diff order); fragments old then new ascending; observations by id; evidence by `(kind, path, side, range.start)`; analyzers by name; maps are `BTreeMap`; encoding through `anvil_core::encode`. No timestamp, path, hostname or PR number in the comparison. Test: build twice at two scratch paths, compare bytes (AC-2).
- Hostile reads: reads never use `show`, `--textconv` or filters (`cat-file blob <oid>`); `ls-tree` under `--literal-pathspecs`; tests use the RG-14 repo config.
- Hostile content: all `unwrap`-free parsing; a malformed hunk header makes `segment` return `SegError` → analyzer `files` `failed` and comparison `partial` (RG-15), never a panic; non-UTF-8 diff bytes are hashed raw, never decoded (interfaces are `Vec<u8>`/`&[u8]`, RG-48; the parser converts a path to `String` only when valid UTF-8, else the block is `unreadable: not_utf8`; a Latin-1 content line never fails the comparison).

## Budgets

| Budget | Value | Where enforced |
|---|---|---|
| Changed files | > 300 sections ⇒ `unavailable change_too_large` | `section_count` (`--raw -z`, same pins) before reading the diff text; constant `extract::MAX_CHANGED_FILES` |
| Single read | 1 048 576 bytes, text and images | `read_at` (`cat-file -s` first); `MAX_READ` |
| Listed files | 20 000 (`list_too_large`) | `list_files`; `MAX_LIST` |
| Fragments | 20 000 (`too_many_fragments`), counted from hunk headers before building | `segment`; `MAX_FRAGMENTS` |
| Comparison bytes | 8 388 608 (`comparison_too_large`) on `encode(comparison)` before store or response | `comparison::build`; `MAX_COMPARISON_BYTES` |
| Excerpt window | 2000 lines | `reads::excerpt` |
| Rev / path | 200 / 4096 bytes | `reads::valid_*` |
| Analyzer file reads | blob over `MAX_READ` is unreadable for that file, not the run | `read_tree_capped` (a `Batch::blob_capped` that checks the size in the `cat-file --batch` header before allocating); `read_tree` unchanged for the summary |
| Diff text size | ponytail: `Command::output()` buffers it all; 300 sections of -U0 hunks stay small, a pathological 300 giant files is the ceiling; upgrade is a streamed read with a byte cap | `canon_diff` |
| Time | one `git diff`, one `merge-base`, one `cat-file --batch` per tree; each analyzer is linear in the changed files; no extra process per file | design |

## Zone table (proposal; `.ctdd/stories/ST-206/zones.toml`, one file for the story; a file not listed is Full)

`scripts/full-paths.toml` already forces `checkout.rs`, `lib.rs`, `zones.rs`, `summary.rs`, `bounds.rs` of `anvil-diff` and `serve/gate.rs` to Full. **No entry is added, removed or lowered in `scripts/full-paths.toml`; none is needed**: new engine files are Full by omission or declared Std. (`merge_verdict`'s file joining the list is B.3's business, not this story's.) If a reviewer wants `blocks.rs` or `evidence.rs` protected against later lowering, that is an edit of a judge-protected file and a **mandatory stop** (pilot, `ci-change` label set by Quentin alone); not planned.

| File | Zone | PR | Why |
|---|---|---|---|
| `crates/diff/src/checkout.rs` | Full (list) | 1, 3 | frozen by the list |
| `crates/diff/src/lib.rs` | Full (list) | 1, 2, 3b | frozen by the list; PR 1 adds `pub mod reads;`, PR 3b the `pub(crate)` lines: named in each PR's stops |
| `crates/cli/src/serve/gate.rs` | Full (list) | 1 | authorization surface |
| `crates/diff/src/reads.rs` | Std | 1 | pure validation, classify, base64 |
| `crates/cli/src/wiring/repo.rs` | Gen | 1 | wiring |
| `crates/cli/src/wiring/diff_read.rs` | Gen | 1, 3b | wiring, store, revalidate logic |
| `crates/cli/tests/{repo_reads,gate_repo_reads,diff_excerpt,comparison_store,diff_report}.rs` | Gen (declared; Full by omission otherwise, DA O-14) | 1, 3b | tests; the gate test is its own file because `serve/gate.rs` is a Full source file the coder also edits and no task-bounds check protects a test inside it |
| `crates/cli/src/modules.rs` | Gen (as today, check existing declaration) | 1 | one line |
| `crates/cli/src/wiring/diff.rs` | existing declaration; wiring lines only | 1-3b | no zone change |
| `crates/diff/src/model.rs` | Std | 2 | types, `to_value` |
| `crates/diff/src/blocks.rs` | Full (omitted) | 2 | segmentation is the base of every verdict |
| `crates/diff/src/comparison.rs` | Full (omitted) | 2 | key, statuses, determinism |
| `crates/diff/src/analyzers/*.rs` | Std | 3a | |
| `crates/diff/src/evidence.rs` | Full (omitted) | 3b | what is published must be verified |
| `crates/diff/src/mechanical.rs`, `account.rs` | Std | 3b | |
| `crates/diff/src/radius.rs` (if `per_symbol` added) | **Std** (ST-119 `zones.toml`), not Full | 3a | verified; R-4 of v1 ("Full by omission") is withdrawn |
| `crates/diff/tests/**`, `fixtures/report/**` | Gen | 1-3 | |
| `docs/contract/ST-206.md`, `.ctdd/stories/ST-206/**` | docs | 1-3 | no zone |

Full-zone mutation threshold applies to `blocks.rs`, `comparison.rs`, `evidence.rs`; mutation is suspended during sprint v4.1, so the plan lists their boundary assertions instead (cap 300/301, 1 048 576/+1, range edges 399-401) for the catch-up session.

## `docs/contract/ST-206.md` plan (add-only)

- PR 1: module `repo`; actions `repo.files`, `repo.file`, `diff.excerpt` with input and output shapes (RG-8, 9, 11); `MAX_READ`; `bytes` as standard base64; refusal ids `invalid_rev`, `path_absent`, `too_large`, `not_text`, `range_invalid`; `needs_declared_repo` +3 names; the P-2/P-3/P-4 amendments to RB-X5.
- PR 2: `Comparison` shape, key formula (RG-25), record kind `comparison`, `comparison_conflict`, `CANON` reference to `docs/contract/ST-199.md`, P-5 amendments (`Fragment.symbol?`, `Block.unreadable?`, `requested_ref` leaves the comparison), the occurrence and content-hash rules.
- PR 3: `diff.report`, `Report` shape, statuses and reasons, observation ids and kinds, limit codes, `base_unavailable`, the seven reference types and their drop codes.
Amendment after merge goes through a contract amendment (pilot signature).

## Dependency on unmerged PRs #499 and #500

- **PR 1 needs neither** (no `LineMap`, no F-476): scratch repositories made by the test itself (pattern of `crates/diff/tests/checkout.rs`). `execution.md` row B.1 says "Start after: plan; K0.1, K0.2", so starting PR 1 before they merge is a graph change: **P-11**, recommended for PR 1 only (it shares no file with K0.1/K0.2 and uses none of their output); PR 2 waits.
- PR 2 needs `anvil_core::LineMap`/`Anchor`/`Carried` (#500), `f476` fixtures (#499) and the **amended** `CANON` (P-6). Wait for both on `main`; never copy their files. T-1 (hand-written report fixtures) needs only `f476/expected.json`, hence #499 alone. If #500 lands late: stack T-1 and `model.rs` first, `blocks.rs` last.
- **#500's merge freezes `CANON`.** B.1 cannot do that amendment itself (ST-199 owns it); the orchestrator has been told. B.1's requirement is RG-47; until the amended contract is on `main` the hostile tests of the affected rows are `#[ignore]` with reason and story id.
- If neither merges before PR 1 is ready, PR 1 merges alone.

## Risks

1. **`diff.orderFile` and `.gitattributes -diff`**: not neutralised by `CANON` verbatim; sorting sections covers the first, the second stays a limit (above).
2. **`repo` module is toggleable**: `module enable --module repo` is needed like `diff`; C's calls fail with unknown-action if the pilot never enabled it. Decide whether the build enables it by default or the contract says so (spec silent).
3. **Parser parity with `LineMap`**: two parsers over one text can disagree on exotic paths (quotes, tabs, renames with spaces); the parity test over ST-199's fixtures is the guard.
4. **Per-symbol impact** may need a new `radius.rs` function; the file is Std (ST-119), so no Full enlargement.
5. **Size**: estimate 2 500-3 500 lines; PR 3 is already split into 3a (analyzers) and 3b (evidence, account, report); PR 2 is XL and runs `blocks.rs` in two coder rounds; over twice L is stop 5.
6. **Relative `repo` input and non-directory** not specified (RG-8): choice `not_a_repository`.
7. **Reads vs `.git` linked worktrees**: `repo::root` resolves toplevel; `ls-tree` works on any repo; a bare path outside a work tree gives `not_a_repository` (existing behaviour).
8. **Fixtures hand-written**: ex1-ex6 must carry 40-hex revisions (the architecture's examples abbreviate `2ee6b939`); symbol ids and structural decision ids are measured by T-1 with `extract_rust`/`diff.summarize`, command quoted in the PR body.
9. **Hidden coupling**: `zones_of_tree`/`with_list` made `pub(crate)` in a Full file; one line each, but a Full-zone review.
10. **`wiring/diff.rs` size**: kept to four wiring lines; any more goes to `diff_read.rs`.

## Spec versus repository reality

- RG-1 must be stricter than `checkout::rev_ok`/`commit_sha` (which only reject empty or leading `-`): new `rev_safe`, `commit_sha` stays for the rest.
- RG-23 listed `diff.orderFile` and `core.attributesFile` among "same bytes" settings, but `CANON` neutralises neither, and eight more holes exist (RG-47): resolved by sorting, a `CANON_ARGS` const with a parity test, and the ST-199 amendment P-6.
- RG-27 says "written only if absent (like `store()`)": the existing `store()` overwrites a differing body and the store has no compare-and-set; the new function writes if absent and re-reads to detect a lost race.
- RG-41 needs `zones_of_tree`/`with_list`, private in `lib.rs`.
- Report contract v1 vs the shapes of plan v1: `Report.withdrawn`, `base`/`head`/`segmentation`/`contract` pins and eight `Decision` fields were dropped; restored (field table in RG-42).
- `repo::git` does not set `--no-lazy-fetch`; `git cat-file` in a partial clone fetches from the remote (DA x6): RG-49.
- `needs_declared_repo` runs on the serve route only; MCP and CLI reach the action unchecked: RG-12, P-10.
- RG-12/AC-9 "`diff.excerpt` through the gate" is consistent (`needs_declared_repo` is name-keyed); `diff.report` is **not** in the list (it takes `pr`, not `repo`), which is correct but should be stated in the contract.
- RG-42 key preimage uses the PR string while `Report.pr` is the integer: both fine, noted to avoid confusion in the fixtures.
- AC-5 "stored in both orders": report store is B.2; only the comparison is stored (already in specs).
