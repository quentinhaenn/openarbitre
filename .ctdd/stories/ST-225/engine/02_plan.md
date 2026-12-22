# ST-225 PR 2: one comparison reads each tree and each file once

Zone Full (`comparison.rs`, `evidence.rs`, `repo.rs`). Pilot go of 2026-12-22, with the conditions listed below. No contract change: keys, versions, shapes, refusals and stored bytes stay as they are.

## Facts

Release build of `main` d28b009d, real pull requests of this repository, one report at a time: cold 5.7 s (#538) to 226 s (#510), warm 0.10 to 0.38 s. #588 starts 7,709 git processes for 568 evidence items; its time is almost all in `evidence::filter`, which for each item runs the partial-clone guard (2 processes), `rev-parse`, `ls-tree`, then all of it again with `cat-file -s` and `cat-file blob`. `Context::text`, `symbols::annotate` and `mechanical::mark` pay 3 processes per file read, several times per file. On #583 the `impact` analyzer dominates (63 %), mostly parsing the whole head with an uncached indexer, although `diff.summarize` already keeps a blob-keyed index.

## Rules

- R-1 (condition 1) `build_with` works on the resolved merge base and the 40-hex head only. Both ids are known to `Blobs` from the start and never resolved again; a reference naming another revision is resolved once.
- R-2 During one build, each commit's tree is listed once and each file asked by path is read once, through one `cat-file --batch` per commit. Nothing is kept after the build.
- R-3 `Blobs::text(rev, path)` answers exactly what `entry_at` + `read_at` + UTF-8 answered: a regular file (100644, 100755) looked up literally, at most `MAX_READ` bytes, UTF-8; anything else is `None`. The old reads (`entry_at`, `read_at`) still answer, once, when the path is not ASCII (a listing shows a name that is not UTF-8 as U+FFFD, and git on macOS does not find a decomposed name by path), when the listing failed, and when the batch reader could not read the file: one failure must not empty a comparison that is then stored for good.
- R-4 (condition 2) Every git process of the crate runs with `GIT_NO_LAZY_FETCH=1` and `GIT_TERMINAL_PROMPT=0`, set in `repo::git_prog`, the one place they are all built. Today `cat-file --batch` and the `ls-tree` of `read_tree` lack it.
- R-5 (condition 3) `diff.report` runs `comparison::guards` before it looks for a stored comparison, and `build_with` runs them before any object read; unchanged. What changes: the guards no longer run again for each evidence item. A clone made partial during a build is refused at the next one, and R-4 forbids a download meanwhile.
- R-6 (condition 4) `MAX_READ`, `MAX_LS_BYTES`, `MAX_GIT_BYTES`, `MAX_SECTIONS`, `MAX_COMPARISON_BYTES` and every refusal are untouched.
- R-7 (condition 5) The encoded comparison is byte-identical to the one `main` builds, checked on the eight real pull requests.
- R-8 `diff.report` indexes through the blob cache `diff.summarize` uses; a cache that cannot open means everything is parsed.
- R-9 `evidence::filter`, `evidence::verify` and `mechanical::mark` keep their public signatures (stream B calls them): each opens its own `Blobs` for the call.

## Design

New `crates/diff/src/blobs.rs`, `Blobs<'a>` over a root, interior `RefCell` maps: `commit(rev)`, `tree(oid) -> Rc<Snapshot>` (`checkout::read_tree_capped`, once), `regular(oid, path)`, `text(oid, path)`. Only texts asked by path are kept, so a build holds the changed files and the evidence files, not a second copy of the tree. `Context` gains `blobs: &Blobs`; `impact` and `structural` take `ctx.blobs.tree(..)` instead of reading both trees each. `checkout.rs` is not edited.

Not chosen: a cache of blobs across reports (the comparison itself is stored; the second reader is the parse cache, which exists), `gix`/`git2` (a dependency for what one batch process does), a bigger rewrite of `impact`.

## Tasks

- T-4 `blobs.rs` and `git_prog` (R-2, R-3, R-4). Tests: `tests/blobs.rs`.
- T-5 `comparison.rs`, `evidence.rs`, `mechanical.rs`, `analyzers/{symbols,impact,structural,laws}.rs` on `Blobs` (R-1, R-5, R-9). Tests: the count in `tests/blobs.rs`, the existing goldens.
- T-6 `diff_read.rs`, `diff.rs`: the cached indexer (R-8). Test: `crates/cli/tests/diff_report_cache.rs`.
- T-7 Measures (condition 6): processes, cold, warm, peak memory, byte identity.

## Devil's advocate (Opus, 2026-12-22)

One blocking and four important findings on the first version of this plan. Taken: decomposed names, transient failures and incomplete trees (R-1, R-3 above, tests in `tests/blobs.rs`); exact process counts; every process checked for the download ban at `git_prog`. Kept as facts for the pilot:

- R-4 reaches every git process of the crate, so `diff check` in a partial clone can no longer download a missing base invariants file: the base rules are then not enforced and a note says so. `diff.report` already refuses partial clones. Closed by a separate pull request, to merge first: `diff check --base` then refuses a partial clone and a base it cannot read.
- The parse cache separates extractors by `EXTRACTOR_VERSION` only. A stored comparison built from rows of another extractor under the same version would be kept. `diff.summarize` has lived with this; the guard test in `crates/codegraph/tests/rust_symbols.rs` gets a broader sample (T-6).
- `cache_db` followed `ANVIL_STORE` only; it follows `--store` too since ST-227 (#598).
- Texts asked by path stay in memory for the build: at most the changed files (300 sections, 1 MiB each side) and the evidence files. Measured in T-7.

## Measures (T-7, 2026-12-22)

Release builds, `diff report` from the command line on eight real pull requests of this repository, one run each. The comparisons are byte-identical to those of `main` d28b009d on all eight, with the parse cache empty at the start and with it full. Before: machine load 7 to 16. After: load 20 to 33, so the gain is not overstated by the load.

| Pull request | Before | After, cache empty at the start of the series | After, cache full | Git processes before | after |
|---|---|---|---|---|---|
| #510 | 226.4 s | 15.3 s | 13.5 s | not counted | 31 |
| #589 | 86.7 s | 10.1 s | 4.6 s | not counted | 31 |
| #587 | 59.3 s | 3.7 s | 3.3 s | not counted | 31 |
| #588 | 46.1 s | 3.2 s | 2.5 s | 7,709 | 31 |
| #580 | 21.9 s | 2.1 s | 2.0 s | 3,303 | 31 |
| #583 | 20.1 s | 4.2 s | 3.2 s | 2,190 | 31 |
| #482 | 7.0 s | 0.7 s | 0.9 s | 1,080 | 31 |
| #538 | 5.7 s | 2.6 s | 0.9 s | 464 | 31 |

"Before" already parsed every file afresh; only the first pull request of the "empty" series really starts from nothing. The "full" series also carries a wrapper that counts git processes. Peak memory: before 110 to 143 MB (#482, #538, #580, #583), after 120 to 174 MB on the same four and 242 MB at most (#510). The texts kept for the build are the likely cause; it is bounded as said above.

Opening a report already stored is unchanged by this work (0.1 to 0.4 s before; not measured again).
