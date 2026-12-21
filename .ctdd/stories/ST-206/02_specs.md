# Functional specifications — ST-206: B.1 Facts and evidence

## Traceability

- Source: `01_story.md` (AC-1 to AC-12, Q1-Q7); `decision-diff/03-requirements.md` RB-R1-R7, R9, RB-B1-B7, RB-E1-E6, RB-D3-D4, RB-G1-G3, RB-X1, RB-X5, RB-M2; `04-architecture.md` (pipeline, report contract v1, outputs for C, `Reads for C`); `cross-review-abc.md` XR-17; `contracts.md` rows "Report contract v1", "Excerpt text read", "Repository files at a revision", "Comparison key".
- K0.1 (ST-199, branch `story/st-199-line-map`, PR #500: `anvil_core::{LineMap, Anchor, Carried}`, `CANON`, fixture `ab04`) and K0.2 (ST-200, branch `story/st-200-f476-fixture`, PR #499: `F-476`, `expected.json`, `forge.json`) are read from their branches; neither is on `main` at this writing.
- Code read on `origin/main` (`9073d860`): `crates/diff/src/{checkout,repo,lib,summary,radius}.rs`, `extract/`, `crates/cli/src/{call.rs,modules.rs,serve/gate.rs,wiring/diff.rs,mcp/call.rs}`, `crates/prs/src/model.rs`.
- Rule ids `RG-ST206-n`. Status: DRAFT v2 (devil's advocate `05_da_review.md` folded; dispositions at its end). Items marked **(pending pilot)** are my recommendation, reversible, and are repeated in the last section (P-1..P-12). New rules RG-ST206-47 to 53 are in section F; RG-57 (consumers of `requested_ref`) was added with the wave-1 validation; RG-54 to 56 (git floor and diagnostic, `unsafe_attributes`, real git 2.45.0) come from the A1 fold.
- Language: English. Examples are literal; "F-476" values come from `crates/diff/tests/fixtures/f476/expected.json`, read by the tests, never repeated in them (the values below are for the reader).

## Glossary

| Term | Definition |
|---|---|
| comparison | Facts for one `(base, head)` pair: blocks, fragments, observations, analyzer results. No PR, no profile, no clock, no machine path. |
| block | One hunk of the canonical diff (RG-16). Occurrence id `path#n`, `n` 1-based in diff order within the path. |
| fragment | One changed line of a block: removed (`old`) or added (`new`). Id `<occurrence>:<side>:<line>`, line in that side's file. |
| canonical command | `CANON` of ST-199 (`docs/contract/ST-199.md`), as amended by A1 (`canon-2`, signed 2026-12-20): RB-B6's command with the `-c` pins, three global options, the diff pins, `--no-relative`, trailing `--`, renames on. |
| resolved base | `git merge-base <requested base oid> <head>`. The diff runs from it to `head`. |
| read | The three read actions `repo.files`, `repo.file`, `diff.excerpt` (RG-1 to RG-13). |
| rev | A commit named by a 40-hex id or a safe ref name (RG-1); the actions echo the resolved 40-hex id. |

## Pilot decisions applied (no re-opening)

Pilot 2026-12-20: RB-B6's command is canonical for segmentation and carry, renames enabled (ST-199). Reads use git objects only (ST-200 warning). The story's three-PR split is a proposal (pending pilot, Q7).

## A. Repository reads (PR 1: T-2, T-3)

**RG-ST206-1: `rev` resolution** `@Invariant`
- **Ref AC:** AC-9, AC-10
- **Formal:** `rev` (`repo.*`) and `ref` (`diff.excerpt`) are accepted only if non-empty, at most 200 bytes, and either (a) exactly 40 lowercase hex digits, or (b) a full ref name starting `refs/heads/`, `refs/remotes/` or `refs/tags/` and made of `[A-Za-z0-9._/-]` with no `..` and no empty component. Bare names (`main`, `HEAD`, `FETCH_HEAD`, `stash`), `refs/stash`, reflog and revision forms (`@{`, `^`, `~`, `:`) are `invalid_rev` (a `stash` commit carries uncommitted content; `HEAD` depends on the clone's checkout: DA O-17). It is resolved by `checkout::commit_sha` (`<rev>^{commit}` after `--end-of-options`), never fetching (RG-49). Any failure is `invalid_rev`. The answer always echoes the 40-hex id, never the input. A 40-hex id that is not a commit of the repository (absent, or a blob or tree id) is `invalid_rev`.
- **Example:** `-x` -> `invalid_rev`; `0000000000000000000000000000000000000000` -> `invalid_rev`; `HEAD:AGENTS.md`, `main@{1}`, `a b`, `x^`, `stash`, `refs/stash`, `HEAD`, `FETCH_HEAD`, `main` -> `invalid_rev`; `refs/heads/main` -> the 40-hex id of that branch.
- **Boundary:** 200 bytes accepted if resolvable, 201 refused. The empty string is `invalid_rev`.

**RG-ST206-2: path shape** `@Invariant`
- **Ref AC:** AC-9
- **Formal:** a `path` is valid iff non-empty, at most 4096 bytes, no NUL, does not start with `/`, does not end with `/`, and no `/`-separated component is empty, `.` or `..`. An invalid shape is `path_absent` (one code, no hint about why). A valid path is looked up literally (`git --literal-pathspecs ls-tree -z --full-tree <oid> -- <path>`); the entry selected is the one whose path equals the request byte for byte; the result of `.pop()` on the listing is never used.
- **Example:** `../x`, `/etc/passwd`, `crates/`, `a//b`, `./AGENTS.md`, `:/AGENTS.md` (valid shape, literal lookup, no such entry) -> all `path_absent`. `AGENTS.md` -> found.
- **Wrong case:** `blob_at(.., ":/AGENTS.md")` resolves today; the new reader must refuse it.

**RG-ST206-3: what a path can name** `@Invariant`
- **Ref AC:** AC-9
- **Formal:** only an entry of mode `100644` or `100755` is a file. A directory (`crates`), a symlink (`120000`, never followed) and a submodule (`160000`, and any path below it) are `path_absent`.
- **Example:** `crates` -> `path_absent`; a symlink `link` -> `path_absent`; `sm/x` with `sm` a submodule -> `path_absent`.

**RG-ST206-4: git objects only** `@Invariant`
- **Ref AC:** AC-9
- **Formal:** the bytes come from `git cat-file` on the entry's blob id (the sibling of `blob_at`, `checkout::read_at`). No disk read, no `git show`, no filter, no textconv, no attribute. A file that exists only in the working tree or the index is `path_absent`; a file whose working-tree copy differs from the commit returns the commit's bytes. Repository-local `core.autocrlf`, `.gitattributes` `text`/`filter`/`export-subst` change nothing.
- **Example:** F-476 scratch (empty working tree, `forge.json` head `2ee6b939`): `repo.file {rev: "2ee6b939...", path: "AGENTS.md"}` returns the committed text although the disk has no `AGENTS.md`.

**RG-ST206-5: size cap** `@Invariant`
- **Ref AC:** AC-9
- **Formal:** cap `MAX_READ = 1_048_576` bytes, same for text and images, tested on the blob size (`cat-file -s`) before reading it. Size equal to the cap is returned; one more byte is `too_large`. The check comes before the text/UTF-8 test.
- **Example:** `big.txt` of 1 048 576 bytes `a` -> returned, `size: 1048576`; of 1 048 577 -> `too_large`; `big.png` of 1 048 577 bytes -> `too_large`.

**RG-ST206-6: text, image, not text** `@Invariant`
- **Ref AC:** AC-9 (pending pilot for `not_text`, Q3)
- **Formal:** by the lower-cased extension: `png` -> `image/png`, `jpg` and `jpeg` -> `image/jpeg`, `svg` -> `image/svg+xml`: always `kind: "image"`, bytes returned undecoded (an `.svg` is an image even if it is UTF-8). Any other file: `kind: "text"` iff the bytes are valid UTF-8 and contain no NUL; otherwise the refusal `not_text`. Empty file: text, `""`. A UTF-8 BOM is kept in the text. Extension only, no magic-byte sniffing, no `gif` or `webp` (DA O-7). Contract note: C renders an `svg` as an image only (an `<img>`), never inline, given C's CSP.
- **Example:** `a.txt` = `x\ny\n` -> text `"x\ny\n"`; `bad.txt` = `FF FE 41` -> `not_text`; `nul.txt` = `a\0b` -> `not_text`; `pic.gif` (binary) -> `not_text`; `pic.PNG` -> image.

**RG-ST206-7: bytes encoding** `@Invariant`
- **Ref AC:** AC-9 (pending pilot, Q4)
- **Formal:** `Value` has no bytes variant. `bytes` is standard base64 (RFC 4648 alphabet, `=` padding, no line breaks) of the blob, in a string; about ten lines in `anvil-diff`, no crate.
- **Example:** `pic.png` = `89 50 4E 47` -> `bytes: "iVBORw=="`, `mime: "image/png"`; 0 bytes (`e.png`) -> `bytes: ""`; 1 byte `FF` -> `"/w=="`; 2 bytes `FF FF` -> `"//8="`.

**RG-ST206-8: `repo.file` shape** `@Contract`
- **Ref AC:** AC-9
- **Input:** `{repo: string (absolute path), rev: string, path: string}`, all required.
- **Output:** `{rev: 40-hex, path, size: int, kind: "text"|"image", text?: string, mime?: string, bytes?: string}`; `text` iff `kind` is text, `mime` and `bytes` iff image. Read-only, `mutating: false`, not `pilot_only`.
- **Refusals (ids):** `invalid_rev` (RG-1), `path_absent` (RG-2, 3, 4), `too_large` (RG-5), `not_text` (RG-6), `repo_not_declared` (gate, RG-12), `not_a_repository` (existing id of `repo::root`, when `repo` is not a git repository).
- **Example:** `{repo, rev: "2ee6b939...", path: "AGENTS.md"}` -> `{kind: "text", path: "AGENTS.md", rev: "2ee6b93981c80a9d87817f3c5d152ca08e4f4325", size: <n>, text: "..."}`.

**RG-ST206-9: `repo.files`** `@Contract`
- **Ref AC:** AC-9 (RB-X5)
- **Input:** `{repo, rev, under}`, all required; `under` is `""` (whole tree) or a directory path that passes RG-2.
- **Output:** `{rev: 40-hex, files: [string]}`, paths of the files readable under RG-3 (modes 100644/100755 only: symlinks and submodules are not listed), byte-sorted, with `under` as a whole-component prefix. A path that is not valid UTF-8 is left out (never mangled). `under` that names no directory (absent, a file, bad shape, trailing `/`) is `path_absent`. More than `MAX_LIST = 20_000` listed files is the refusal `list_too_large` (RG-50; no truncation, a truncated list would lie). Same other refusals as RG-8. The listing is a sibling of `tree_files` filtering modes; `tree_files` stays as is.
- **Example (scratch tree `a.txt`, `dir/b.rs`, `dir/sub/c.rs`, `dir2/d.rs`, symlink `link`, submodule `sm`):** `under ""` -> `[a.txt, dir/b.rs, dir/sub/c.rs, dir2/d.rs]`; `under "dir"` -> `[dir/b.rs, dir/sub/c.rs]` (not `dir2/d.rs`); `under "dir/"`, `under "a.txt"`, `under "nope"`, `under ".."` -> `path_absent`.

**RG-ST206-10: `diff.excerpt` lines** `@Contract`
- **Ref AC:** AC-10 (RB-X1, RB-E3)
- **Formal:** reads like `repo.file` (RG-1 to 6; an image is `not_text`). Lines are split on `\n` only (a `\r` stays in the line); a final `\n` does not start a line; an empty file has 0 lines. The requested range `[start, end]` must satisfy `1 <= start <= end <= line count`; the window is `[max(1, start-context), min(count, end+context)]`. `side` (`old`|`new`) is echoed as a label, the read does not interpret it. **Which oid the caller passes (DA O-11):** `new` -> `comparison.head`; `old` -> `comparison.base.resolved` (the merge base the fragment line numbers are relative to), **never** `requested_oid` (`Pr.base_oid`) nor a branch name. Example where the wrong one shows wrong lines with no error: the PR forked at `B0`; `main` then gained 3 lines at the top of `x.rs` (new tip `B1`, `requested_oid = B1`, `resolved = B0`). Fragment `x.rs#1:old:10` read at `B0` line 10 is the changed line; read at `B1` line 10 is the old line 7: other text, a valid range, no refusal. Test (T-5): requested != resolved, both reads asserted, the contract names `resolved`.
- **Example (head `2ee6b939`, `crates/cli/tests/support/conformance.rs`, side new, 68-72, context 0):** 5 lines, line 68 `/// Subsets of \`n\` modules checked by check 5: each module alone (pilot, 2026-12-13; was every`. At `87f4fefe`, side old, 68-69: line 68 ends `(RG-ST04-5.2 item 5): all non-empty ones up to`. Range 1-1, context 5 -> lines 1-6.
- **Boundary:** `start = count`, `end = count` valid; `end = count + 1` -> `range_invalid`; window wider than 2000 lines -> `range_invalid`.

**RG-ST206-11: `diff.excerpt` shape** `@Contract`
- **Ref AC:** AC-10
- **Input:** `{repo, ref, path, side: enum old|new, range: {start: int >= 1, end: int >= 1}, context: int 0..200}`. A `side` outside the enum, `context` 201 or `start` 0 is the schema's own `invalid_value`.
- **Output:** `{ref: 40-hex, path, side, range: {start, end}, window: {start, end}, lines: [{line: int, text: string, in_range: bool}]}`, `lines` ascending, one per window line, `in_range` true inside the requested range.
- **Refusals:** `invalid_rev`, `path_absent`, `too_large`, `not_text`, `range_invalid` (empty file, `start > end`, past the end, window over 2000), `repo_not_declared`, `not_a_repository`.
- **Example:** range 5-5, context 1 on a 10-line file -> `window {4, 6}`, lines 4, 5, 6 with `in_range` false, true, false. Range 11-11 on that file -> `range_invalid`.

**RG-ST206-12: declared repository** `@Invariant`
- **Ref AC:** AC-9 (Q2, Q6; pending pilot for RB-X5's id)
- **Formal (DA O-5, pilot point P-10, authorization):** RB-X5 is unconditional: the `repo` must be a declared repository **on every caller path** (serve, MCP with or without a session, CLI). Evidence: `mcp/call.rs` runs every tool as `Principal::Agent` and an unproven caller sees the full tool list, while `needs_declared_repo` runs in `serve/gate.rs` only, so a local MCP client could read any git repository on the machine. `repo.files`, `repo.file` and `diff.excerpt` are added to `needs_declared_repo` **and** the check is enforced at the single choke point every route shares (the dispatch layer, or failing that the three handlers through one shared function fed by the same projects source); the PR 1 skeleton starts with a read-only trace of the three routes to pick it, reported before code. A missing or non-listed `repo` is `repo_not_declared` (the id the gate already has; RB-X5's `not_declared` is amended, P-2). Additionally `repo::root(repo)` must equal the canonical declared `repo`: a declared directory that is not itself a repository top level (it would climb to an enclosing repository, e.g. dotfiles at `~`) is `not_a_repository`. Recommendation on P-10: yes, unconditional.
- **Example:** `repo: "/other"` while the projects list `/a`, `/b` -> `repo_not_declared` on the serve route, through MCP and through the CLI, and `rev` is not even looked at. `repo: "/a/"` (trailing slash) of a project `/a` passes (`same_dir`). Declared `/a/sub` (not a top level, `.git` at `/a`) -> `not_a_repository`.
- **Tests:** one per caller path (serve, MCP no session, CLI), each with the three names; the gate test lives in its own file `crates/cli/tests/gate_repo_reads.rs`, not inside `serve/gate.rs` (DA O-14).

**RG-ST206-13: no session role lists the reads** `@Invariant`
- **Ref AC:** AC-9
- **Formal:** none of `repo.files`, `repo.file`, `diff.excerpt`, `diff.report` is in the `actions` of any card of `CARDS` (deny by default, ST-78): for every card, `check_action(card, name)` is an error. Each is `mutating: false`, `pilot_only: false`, no presence, no network (`requires_network` empty). The two existing allow-list tests (`setup`, `inbox-triager`) are unchanged.
- **Example:** the setup test's literal list `[agents.setup.show, agents.setup.submit, anvil.kg.read, anvil.kg.search, anvil.project.list]` still holds.

**RG-ST206-14: hostile repository, reads** `@Invariant`
- **Ref AC:** AC-9
- **Formal:** with the repository's `.git/config` set to `core.autocrlf=true`, `core.fsmonitor=/bin/false`, `diff.external=/bin/false`, `core.hooksPath=<dir>`, and a `.gitattributes` `* filter=x diff=y text eol=crlf` plus `[filter "x"] smudge = false`, the three reads return the committed bytes and start no program. `repo::git` already clears `GIT_*`, system and global config; the reads add nothing that reads attributes.
- **Example:** blob `a\nb\n` committed; `eol=crlf` attribute -> `text: "a\nb\n"` (no `\r`).

## B. Segmentation (PR 2: T-4)

**RG-ST206-15: the diff command** `@Invariant`
- **Ref AC:** AC-1, AC-2
- **Formal:** segmentation runs, from the repository root, `CANON` of ST-199 verbatim (as amended, RG-47), through the hermetic `repo::git`, between the resolved base and the head. The signed command (`canon-2`, A1) is, with `<base> <head>` the two 40-hex ids: `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_ATTR_NOSYSTEM=1 git --no-replace-objects --no-lazy-fetch --attr-source=4b825dc642cb6eb9a060e54bf8d69288fbee4904 -c core.quotepath=off -c core.attributesFile=/dev/null -c core.bigFileThreshold=2g -c diff.renames=true -c diff.renameLimit=1000 -c diff.relative= -c diff.noprefix=false -c diff.external= -c diff.mnemonicPrefix=false diff -U0 --inter-hunk-context=0 --no-ext-diff --no-textconv --no-color --full-index --submodule=short --ignore-submodules=none -O/dev/null --diff-algorithm=histogram --indent-heuristic --find-renames=50% --no-relative --src-prefix=a/ --dst-prefix=b/ <base> <head> --`. It is the fenced block of `docs/contract/ST-199.md` once #500 merges; the Rust const `CANON_ARGS` is compared with it token for token by a parity test (RG-47). Its output is **bytes** (RG-48), parsed here for blocks and given to `LineMap::parse` for anchors: one command, one text. The `[base, head]` pair are 40-hex ids (RG-29). Non-zero exit, or a malformed structure (bad hunk header, truncated section), makes the `files` analyzer and the segmentation `failed` (RG-28). Non-UTF-8 **content** in a line never fails the comparison (RG-48).
- **Example:** `87f4fefe..2ee6b939` -> 8 sections-hunks (RG-16).
- **Wrong case:** replacing `CANON` by the older flag list of RB-B6 (no `-c` pins, no trailing `--`), or by the pre-A1 `canon-1` command, must fail RG-23's hostile test and the parity test.

**RG-ST206-16: blocks** `@Invariant`
- **Ref AC:** AC-1, AC-4
- **Formal:** each `@@ -A[,B] +C[,D] @@` hunk is one block, in diff order. `path` is the new path (the old path for a deleted file); `old_path` is present only for a rename. The occurrence is `<path>#<n>`, `n` = 1-based rank among the blocks of that path. `old` is `Range{A, A+B-1}` iff `B > 0` (`B` omitted = 1); `new` is `Range{C, C+D-1}` iff `D > 0`. Identical hunks stay separate blocks.
- **Example (F-476, the 8 blocks in order):** `.config/nextest.toml#1` (new 1-6), `AGENTS.md#1` (old 44, new 44), `AGENTS.md#2` (55), `Makefile#1` (2), `Makefile#2` (6), `crates/cli/tests/conformance.rs#1` (old 353-360, new 353-356), `crates/cli/tests/support/conformance.rs#1` (old 68-69, new 68-69), `#2` (old 71-78, new 71-71).
- **Example (#478, `3d25983b^1..3d25983b`):** two blocks of `crates/cli/src/wiring/agents_setup_tests.rs` at old l.794 and l.804: occurrences `...#1` and `...#2`, **one** content hash.

**RG-ST206-17: fragments** `@Invariant`
- **Ref AC:** AC-1
- **Formal:** a block has one fragment per removed line then one per added line: first the `old` ones ascending, then the `new` ones ascending. Id `<occurrence>:<side>:<line>`, `line` in that side's file; `Fragment {id, side, line, symbol?}`. Counts per block follow `B` and `D`.
- **Example (F-476):** fragment counts per occurrence in diff order `6, 2, 2, 2, 2, 12, 4, 9` (total 39, 22 old and 17 new). `crates/cli/tests/support/conformance.rs#2` has `...#2:old:71` to `...#2:old:78` and `...#2:new:71`. `.config/nextest.toml#1` has `...:new:1` to `...:new:6` and no old fragment.

**RG-ST206-18: anchor of a block** `@Invariant`
- **Ref AC:** AC-4
- **Formal:** `Block::anchor()` is `Anchor::Range{old.start, old.end}` when the block has an old side, else `Anchor::After{line: A}` (the `A` of `-A,0`). A created file has no base: its anchor is `After{0}` and `LineMap::carry` answers `Unmapped` for it. `B.1` computes anchors and carries them with `anvil_core::LineMap` over a diff the caller supplies (the base-move diff comes from `CANON`); it does not choose which bases to carry between (B.2).
- **Example (#478 with `ab04`):** the two blocks' anchors are `Range(794..=794)` and `Range(804..=804)`; carried over `main_shift.patch` they are `797..=797` and `807..=807` (`ab04/expected.json` `carried.main_shift`); over `main_edit.patch`, h1 `Unmapped`, h2 `804..=804`.

**RG-ST206-19: content hash** `@Invariant`
- **Ref AC:** AC-4 (RB-B1)
- **Formal:** `content = hex(sha256(F(path_old) ++ F(path_new) ++ F(old_text) ++ F(new_text)))` with `F(x) = len(x) as 8-byte big-endian ++ x`; `path_old` = old path (`""` for a created file), `path_new` = new path (`""` for a deleted one); `old_text` = the removed lines in order, each followed by `\n` except a line followed by git's `\ No newline at end of file` marker; same for `new_text`; hashed as raw bytes (a non-UTF-8 line is hashed, never decoded). Line numbers are not part of it.
- **Example:** a hunk replacing `x` by `y` in `f.rs` hashes the bytes `len("f.rs")=4`, `f.rs`, `4`, `f.rs`, `2`, `x\n`, `2`, `y\n`; the same replacement elsewhere in `f.rs` gives the same hash and another occurrence. The same replacement in `g.rs` gives another hash.
- **Wrong case:** hashing only the new text makes `x -> y` and `z -> y` collide.

**RG-ST206-20: sections without a hunk, binary, symlink, submodule** `@Invariant`
- **Ref AC:** AC-6 (RB-B6, RB-R4)
- **Formal:** a `Binary files ... differ` / `GIT binary patch` section is one block, no `old`/`new`, no fragment, `unreadable: "binary"`, observation `files/binary`. A section with no hunk and no binary marker (pure rename, mode change) is one block with no range and no fragment, observations `files/rename` or `files/mode`. A change of mode `120000` is an ordinary block (its line is the target) with observation `files/symlink`; of mode `160000` an ordinary block with `files/submodule`. None of these is ever `mechanical`. A binary file degrades only its own blocks.
- **Example:** `logo.png` modified -> block `logo.png#1`, `fragments: []`, `unreadable: "binary"`, the other blocks unaffected, the comparison still `ok`.

**RG-ST206-21: textual oddities** `@Invariant`
- **Ref AC:** AC-1
- **Formal:** paths with a space or `"` arrive quoted and are unquoted by the ST-199 path rule (`core.quotepath=off` keeps accents raw); the block `path` is the unquoted path. A path that is not valid UTF-8 gives a block `unreadable: "not_utf8"`, never a lossy path, and only that file's blocks are degraded (RB-R4; the comparison stays `ok`/`partial` per analyzers, not `failed`). A line of content that is not UTF-8 (Latin-1) is hashed raw and gives ordinary fragments (RG-48). CRLF files keep `\r` inside line text (hash, excerpt). `\ No newline at end of file` adds no fragment.
- **Example:** file `my file.rs` -> `path: "my file.rs"`, occurrence `my file.rs#1`.

**RG-ST206-22: symbols** `@Invariant`
- **Ref AC:** AC-1 (RB-B2)
- **Formal:** for a `.rs` file, each side is indexed once (`anvil_codegraph::extract_rust` on the blob of that side, read with RG-4). A fragment's `symbol` is the id of the innermost symbol whose span contains its line on its own side, else absent (file level). Block `symbols.old`/`symbols.new` is the innermost symbol whose span contains the whole `old`/`new` range, else absent. Other languages and files that do not parse: no symbol, no failure.
- **Example:** fragments of `crates/cli/tests/support/conformance.rs#1` old 68-69 and new 68-69 -> symbol `subsets` (the codegraph id of the function; the literal string is measured by T-1 from the existing index and written in the fixture, not guessed here). A range spanning two functions -> block symbol absent, each fragment its own function.

**RG-ST206-23: hostile Git configuration** `@Invariant`
- **Ref AC:** AC-2 (RB-B6, RB-M2)
- **Formal:** with the F-476 scratch repository made hostile by `make_hostile` (`diff.interHunkContext=4`, `diff.algorithm=patience`, `diff.renames=false`, `diff.noprefix=true`), the comparison has the same 8 blocks, 39 fragments, and its serialised bytes equal the plain run's. The settings the DA measured (`05_da_review.md` O-1, scripts `x2`..`x6`) show `CANON` as written in #500 has more holes than `renameLimit`; the full list, the neutraliser each needs and the test each gets are in **RG-47** (this rule keeps the F-476 case; RG-47 owns the holes). Earlier claims of this rule are corrected: `core.attributesFile` is **not** neutralised by `--attr-source`; and `diff.renameLimit` has an effect only on **inexact** renames (with exact renames git needs no similarity matrix, measured x4), so a hostile test built on F-476's "two renamed files" would pass without the pin: the rename test uses 3 inexact renames.
- **Example:** plain `-U0` under the hostile config gives 6 hunks (the F-476 check), the canonical command 8.
- **No limit left (A1):** a `.git/info/attributes` entry `-diff` would turn a text file into a binary block (RG-20) and no pin exists (RG-47 row 7): the comparison is **refused** with `unsafe_attributes` when the common git directory's `info/attributes` is non-empty or cannot be checked (RG-55); the file is never modified.

**RG-ST206-24: determinism and ordering** `@Invariant`
- **Ref AC:** AC-2, AC-5
- **Formal:** blocks are ordered by the **sort key = the block's `path`** (the new path; the old path for a deletion), bytewise, then diff order within a path; occurrences are numbered after that sort (DA O-16: with rename detection git lists `z.txt -> a.txt` by its new path first, and `diff.orderFile` changes the order; sorting makes both irrelevant). Test: a rename whose old and new paths sort on opposite sides of another file, under `diff.orderFile`. Fragments RG-17; observations sorted by id (bytewise); evidence by `(kind, path, side, range.start)`; analyzers by name; object keys sorted by the canonical encoder. The comparison carries no timestamp, no absolute path, no PR number, no hostname, no cost: building it twice, in another directory or order, gives the same bytes.
- **Example:** `encode(comparison)` of F-476 built at two scratch paths -> equal strings.

## C. Comparison (PR 2: T-5; the account is PR 3)

**RG-ST206-25: comparison key** `@Invariant`
- **Ref AC:** AC-6 (RB-R9)
- **Formal:** `key = hex(sha256(encode({"analyzers": {<name>: <version>, ...}, "base": <requested base oid>, "head": <head oid>, "segmentation": "canon-2"})))` with `encode` = `anvil_core::encode` (sorted keys, no whitespace). Initial versions: six analyzers at `"1"`. The repository, the PR number and the profile are not in it. The engine takes the versions as input (default: the constants), so a test can change one. **Review rule (DA O-13):** a change of an analyzer's behaviour (its observations, ids, limits) bumps its version in the same PR; a stored comparison of an older version is never reused because its key differs. The `segmentation` label is ST-199's label for the amended `CANON`: **`canon-2`** (A1). **Invalidation:** the label is part of the key, so a comparison or report computed under `canon-1` has another key and is **never reused** for a `canon-2` computation; a stored record whose `segmentation` is not the current label is never returned as a hit (no migration: nothing was stored under `canon-1` by B.1).
- **Example:** two PRs with the same `(base, head)`: one key. `files` at `"2"`: another key. `segmentation` `"canon-2"` against `"canon-1"`: another key (test: the same `(base, head)` under the two labels never collide, and a record stored under `canon-1` is not returned for `canon-2`). The key is a function of the *requested* base oid, not of the merge base.

**RG-ST206-26: comparison shape** `@Contract`
- **Ref AC:** AC-1, AC-5 (contract v1, amended: pending pilot)
- **Formal:** `Comparison {key, base: {requested_oid, resolved}, head, segmentation, analyzers: [{name, version, status: ok|failed|skipped, limits: [{code, text}]}], blocks: [Block], observations: [Observation]}`. `requested_ref` (a branch name) is **not** in the comparison (two PRs with one oid pair and different target names would give two byte strings for one key); it moves to the report's `base` pin (RG-29, RG-42, RB-R1): a move, flagged as a contract amendment (P-5, table in RG-42). `Block {occurrence, content, path, old_path?, old?, new?, symbols: {old?, new?}, fragments, mechanical?, unreadable?}`; `Range {start, end}`; optional keys are absent, never `null`. B.1 emits `skipped` for no analyzer.
- **Example:** the comparison of F-476 (fixture `comparison-f476.json`) has 8 `blocks`, 39 fragments, `analyzers` of the six names in alphabetical order, `base.resolved` equal to `base.requested_oid` = `87f4fefe...`.

**RG-ST206-27: comparison store and reuse** `@Invariant`
- **Ref AC:** AC-5, AC-6 (RB-R9)
- **Formal:** a complete comparison (every analyzer `ok`) is written once to module `diff`, record kind `comparison`, id = key, field `body` = `encode(comparison)`; written only if absent. The store has no compare-and-set (`Change` has `Field` and `Delete` only; `store()` is read-then-apply), so the write is **checked after**: re-read the record, compare bytes; a different body is the tool error `comparison_conflict` (the race of two concurrent `diff.report` calls is detected, never silently last-writer-wins; DA O-13). Same key and other bytes at the first read is `comparison_conflict` too, never an overwrite. **Facts only:** a comparison never holds a Ref resolved through a non-git port (`pr_revision`, `test_run`, ...): its evidence is `git_blob`/`git_commit` only (state from outside the comparison would make one key carry several byte strings). A comparison with a `failed` analyzer is returned but not stored, so the next call retries. A reader finds the stored one when the key matches and recomputes nothing.
- **Example:** two reports on one comparison, built in both orders: `COMPARISON/<key>` has the same bytes after each order; the second build finds the record and does not write.

**RG-ST206-28: statuses** `@Invariant`
- **Ref AC:** AC-6 (RB-R2, R3, R4)
- **Formal:** report `status` is `complete` iff every analyzer of the required profile (`deterministic` here: the six) is `ok`; `partial` with `reason: "analyzer_failed"` and the names in `limits` when one is `failed` (blocks, fragments and the other analyzers' observations are kept); `unavailable` with a `reason` and no `decisions` and no residuals when no comparison exists: `change_too_large` (more than 300 sections in the canonical diff: exactly 300 is analysed, 301 is not; the analyzers do not run), `no_merge_base` (the two commits share none), `head_unavailable` (head not a commit; refusals in RG-42), plus the size caps of RG-50: `too_many_fragments` (more than `MAX_FRAGMENTS = 20_000`) and `comparison_too_large` (encoded comparison over `MAX_COMPARISON_BYTES = 8_388_608`), each with a 20 000/20 001 and exact-byte boundary test. `complete` with zero decisions still carries blocks, fragments and residuals.
- **Example:** `files` made to return `Err("boom")` -> `partial`, `limits` `[{analyzer: "files", code: "analyzer_failed", text: "boom"}]`, 8 blocks still present. A change of 301 files -> `{status: "unavailable", reason: "change_too_large"}`, no `decisions` key, no `residuals` key.

**RG-ST206-29: pin** `@Invariant`
- **Ref AC:** AC-6 (RB-R1, R5)
- **Formal:** the engine's input is `{root, base_oid, base_ref, head_oid}` (40-hex ids already verified with `has_commit`). `resolved` = `git merge-base base head` (first line); the diff runs resolved to head (three-dot semantics); no merge base -> `unavailable no_merge_base`. `base_ref` is the requested ref name (RB-R1), supplied by the caller from the PR record (the diff module cannot read it, RG-42). The report pins `repo` (`owner/repo`), `pr`, `base: {requested_ref, requested_oid, resolved}`, `head`, `segmentation`, `contract: 1`, `profile`, `context_revision`, analyzers. In B.1 `context_revision = hex(sha256(encode({"base_ref": <requested ref>, "profile": "deterministic"})))`; the PR body revision joins it when B.2 reads rationale (B.2 and B.3 must extend it before the gate compares it; noted in the last section).
- **Example:** base `main` moved after the branch point: `requested_oid` = the new tip of `main`, `resolved` = the old branch point, the diff shows only the PR's changes.

## D. Analyzers, evidence, account (PR 3: T-6 to T-10)

**RG-ST206-30: analyzer contract** `@Invariant`
- **Ref AC:** AC-6 (RB-R2)
- **Formal:** an analyzer is `{name, version, run: &Context -> Result<{observations, limits}, String>}`; the engine runs them in name order, isolates each (an `Err` is `failed` with its text as a limit; a panic is not caught: no new mechanism), and passes the same read-only context (the segmented blocks, both trees through RG-4). The set is `files`, `impact`, `laws`, `rules`, `structural`, `tests`. The engine accepts a list so a test supplies a failing one.
- **Example:** list `[files, failing]` -> comparison `analyzers [{files ok}, {failing failed}]`.

**RG-ST206-31: observation shape and ids** `@Contract`
- **Ref AC:** AC-3, AC-7
- **Formal:** `Observation {id, analyzer, kind, fragments: [fragment id], text, evidence: [Evidence]}`; `id = "o-" ++ kind ++ "-" ++ subject`, unique in the comparison (two equal ids get `#2`, `#3`). Closed kinds and subjects: `files`: `lockfile`, `generated`, `binary`, `rename`, `mode`, `symlink`, `submodule` (subject = path, new path for a rename); `rules`: `rule-removed` (rule id); `tests`: `test-removed`, `assertions-lowered` (symbol id); `laws`: `law-changed` (path); `structural`: `dependency`, `public-api`, `module`, `migration`, `config` (subject = decision id of the existing extractor); `impact`: `callers`, `tests` (symbol id). `text` is a deterministic English sentence built from the same facts.
- **Example:** `o-rule-removed-RG-ST04-5.2`; `o-lockfile-Cargo.lock`.

**RG-ST206-32: `files` analyzer** `@Invariant`
- **Ref AC:** AC-7 (RB-B4)
- **Formal:** an observation is emitted for a file section **only when a kind below applies**; a plain file yields none (DA O-2: "one per file section" was ambiguous). `lockfile` iff the file name is one of `Cargo.lock`, `package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`, `poetry.lock`, `Gemfile.lock`, `go.sum`, `uv.lock`; `generated` iff a path component is `target`, `node_modules` or `dist`, or one of the first 5 lines of the new blob contains `@generated` or `DO NOT EDIT`; `binary`, `rename`, `mode`, `symlink`, `submodule` per RG-20. Fragments = the section's fragments.
- **Example:** `Cargo.lock` changed -> `o-lockfile-Cargo.lock` on its fragments; its block is never `mechanical`.

**RG-ST206-33: `rules` analyzer** `@Invariant`
- **Ref AC:** AC-3 (RB-G2, RB-E6)
- **Formal:** a rule id matches `RG-ST<[A-Z0-9]+>-<digits>(.<digits>)*`. For each removed fragment line containing one, the id is *removed* iff it occurs in no added line of the same file in the comparison. The observation sits on the removed fragments of that block that contain the id. Evidence: the story is `ST-<[A-Z0-9]+>`; the spec is `.ctdd/stories/<story>/02_specs.md` at the head; it must contain a line starting `**<rule id>` (the heading, line `h`). If the removed line says `<id> item N`, the range is `h` to the line of the first `N. ` list item after `h` (stop at the next line starting `**RG-`); with no item, `h` only. Evidence `{kind: spec, role: contradicts, side: new, ref: git_blob(path, head)}`, support `resolved` and `observed`. No spec file, no heading, or no item line: no evidence, a limit `rule_not_in_spec`, the observation kept.
- **Example (F-476):** removed old line 68 of `crates/cli/tests/support/conformance.rs` (`... (RG-ST04-5.2 item 5): ...`), absent from the file's added lines -> `o-rule-removed-RG-ST04-5.2` on fragment `crates/cli/tests/support/conformance.rs#1:old:68`; evidence `.ctdd/stories/ST-04/02_specs.md`, side new, range 199-205, role `contradicts`.
- **Boundary (RB-E6):** the same claim given as `204-204` or `205-205` (checked by RG-38) is dropped and recorded as a limit.

**RG-ST206-34: `tests` analyzer** `@Invariant`
- **Ref AC:** RB-G3
- **Formal:** for `.rs` files, with both sides indexed (RG-22): a symbol with `is_test` present at the base and absent at the head (same id) -> `test-removed` on the old fragments inside its span; an `is_test` symbol present on both sides whose count of `assert!`, `assert_eq!`, `assert_ne!`, `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!` in its span text is lower at the head -> `assertions-lowered`, text naming both counts, fragments of both sides inside the span. No removed-test detection for other languages (stated limit).
- **Example:** a `#[test] fn a()` with 3 `assert_eq!` replaced by 2 -> `o-assertions-lowered-<id of a>` with text "assertions 3 -> 2".

**RG-ST206-35: `impact`, `laws`, `structural`** `@Invariant`
- **Ref AC:** AC-6 (RB-D3, RB-G1)
- **Formal:** `impact`: for each Rust symbol whose span text differs between base and head (as `radius` computes it) one observation per symbol with untouched non-test callers and impacted tests (`Project::impact` of that single symbol), evidence kind `context`, support `observed` ("code graph callers"); none if no Rust file changed. `laws`: one `law-changed` per changed path ending `.law`; nothing is executed: no `executed` qualification, no guarantee results (S-A5, B.2). `structural`: the existing `extract` decisions of the pair, each as an observation whose `kind` is its category mapped `dependency|public-api|module -> architecture`, `migration -> data`, `config -> operational` kept as the kind names of RG-31, fragments = the fragments whose file and line match the decision's locations, analyzer `structural`. All six are `ok` when their inputs read.
- **Example:** F-476: `structural` gives `config` for `.config/nextest.toml` (6 fragments).

**RG-ST206-36: evidence shape, support** `@Contract`
- **Ref AC:** AC-3, AC-8 (RB-E1, RB-E5)
- **Formal:** `Evidence {kind: changed|context|spec|test|law|rationale, ref: Ref, path?, side?, range?, symbol?, role: supports|contradicts|context, claim, support: [Qualification]}`; `Ref {type, id, revision}`; `Qualification {kind: resolved|observed, scope, ref?}`. B.1 emits only `resolved` (the excerpt exists) and `observed` (an analyzer established the fact) and always both for analyzer evidence (RB-E5: all that apply). `executed`, `inferred`, `confirmed` belong to S-A5, B.2, B.3.
- **Example (AC-3):** `{kind: "spec", ref: {type: "git_blob", id: ".ctdd/stories/ST-04/02_specs.md", revision: "2ee6b939..."}, path: ".ctdd/stories/ST-04/02_specs.md", side: "new", range: {start: 199, end: 205}, role: "contradicts", claim: "RG-ST04-5.2 item 5 is still required by the spec", support: [{kind: "resolved", scope: "excerpt"}, {kind: "observed", scope: "rule id removed from the code, rule still in the spec"}]}`. (The architecture's example lists only `observed`: RB-E5 says all that apply, so the fixture lists both.)

**RG-ST206-37: seven verifiers** `@Invariant`
- **Ref AC:** AC-8 (RB-E1, RB-E2)
- **Formal:** `verify(ref, ports) -> Ok | Dropped(code)`. `git_blob {id: path, revision}`: `revision` resolves per RG-1 and `read_at` finds the entry (RG-2/3, size not tested). `git_commit {id, revision}`: `id` is a 40-hex commit (`has_commit`), `revision` equals `id`. `pr_revision`, `knowledge_revision`, `cycle_doc_revision`, `test_run`, `law_verdict`: one port `exists(&Ref) -> Result<bool, String>` supplied by the wiring (the foundation rule forbids `anvil-diff` reading the other modules). `Ok(false)` drops with `ref_unverifiable`, `Err` drops with `ref_unreadable`, a git type not found drops with `ref_absent`; an unknown `type` string is `ref_type_unknown`. A dropped item is removed from the published list and recorded as a limit of the analyzer that produced it; nothing unverified is published. B.1's wiring passes `exists = |_| Ok(false)` (fail closed) until B.2, B.3, S-A4 and S-A5 provide the sources.
- **Example (one test per type):** `git_blob` of `AGENTS.md@2ee6b939` -> ok; of `nope.md` -> `ref_absent`; `git_commit` of `87f4fefe...` -> ok; of `00..00` -> `ref_absent`; `pr_revision` with a fake port true -> ok, false -> `ref_unverifiable`, `Err("x")` -> `ref_unreadable`; the same three for the four other types.

**RG-ST206-38: range and identifier checks** `@Invariant`
- **Ref AC:** AC-3, AC-8 (RB-E2, RB-E6)
- **Formal:** an evidence with a `range` is kept iff `1 <= start <= end <= lines(file at the side's revision)` (side `old` reads at the resolved base, `new` at the head) and, when the claim names an identifier, the range's text contains it; for a rule item the range runs from the heading to the item (RG-33). Otherwise it is dropped and a limit `evidence_dropped` (`{observation, reason: past_end|identifier_absent}`) is recorded.
- **Example:** `ST-04/02_specs.md` has 400 lines, range 399-401 -> dropped `past_end`; claim `RG-ST04-5.2`, range 204-204 -> dropped `identifier_absent`; 199-205 -> kept.

**RG-ST206-39: mechanical last** `@Invariant`
- **Ref AC:** AC-7 (RB-B4)
- **Formal:** eligibility is computed after every analyzer, on the finished observations. A block is `mechanical` only if no observation references any of its fragments or its file, it is not unreadable, and one of: `whitespace`: dropping the whitespace-only lines of both sides, the remaining lines pair up one to one and each pair has the same whitespace-separated words, and the file is not indentation-sensitive (extensions `py pyx yaml yml mk hs nim coffee pug haml slim md rst`, names `Makefile makefile GNUmakefile`); `comment`: every changed line, trimmed, starts with `//` (`rs js ts tsx jsx java c h cpp go swift kt`) or `#` (`py sh toml yaml yml mk rb`, and `Makefile`), contains none of `RG-`, `INV-`, `PROP-`, `AC-`, a tool directive (`rustfmt clippy noqa eslint @ts- nolint shellcheck pragma cfg( allow( deny( ponytail:`), or a link (`://`, `](`). A pure rename is never mechanical in B.1 (RB-B4 lists it as eligible; B.1 does not use that room: in doubt, unexplained; **pending pilot**, narrower than the row). Lockfiles and generated files never are. `mechanical` holds the reason (`whitespace`|`comment`).
- **Example:** `fn  a ( )` -> `fn a()` in a `.rs` block of one line each: words differ (`(` `)`), not mechanical; `    x` -> `        x` in `a.rs`: `whitespace`; the same in `a.py`: not mechanical; the #476 doc-comment block (rule id removed): not mechanical; `Cargo.lock` whitespace-only: not mechanical, observation `lockfile`.

**RG-ST206-40: account** `@Invariant`
- **Ref AC:** AC-5 (RB-R9, RB-B3, RB-B5, RB-B7)
- **Formal:** `account(comparison, decisions) -> {attributions, block_states, residuals, unaddressed}` is pure. `attributions.fragments[id]` lists the decisions citing the fragment, `.observations[id]` those citing the observation. A block's state: `mechanical`, else `explained` (it has fragments and every one is cited), `partial` (some), `unexplained` (none, including a block with no fragment). `residuals.fragments {total, cited, mechanical, uncited}` with `total = cited + mechanical + uncited` (a fragment cited by two decisions counts once; a fragment of a mechanical block is `mechanical` and not `uncited`); `residuals.blocks {explained, partial, unexplained, mechanical}` sums to the block count. `unaddressed` = observation ids no decision cites. Nothing of it is stored in the comparison. B.1 stores no report (report store is B.2): "two reports on one comparison" is tested by `account` twice, on fixture decisions, in both orders, over one stored comparison.
- **Example:** the enriched fixture decisions over F-476 -> `{total 39, cited 39, mechanical 0, uncited 0}`, blocks `{explained 8, partial 0, unexplained 0, mechanical 0}`, `unaddressed []`; the deterministic report -> `unaddressed ["o-rule-removed-RG-ST04-5.2"]`; both over the same `COMPARISON` bytes.

**RG-ST206-41: deterministic profile** `@Invariant`
- **Ref AC:** AC-5, AC-7 (RB-D3, RB-D4, RB-R7)
- **Formal:** without interpretation, each `structural` observation becomes a decision `{id: "d-" ++ observation id, category, importance, before, after: Stmt{text = observation text, basis: observed, support: [{kind: observed, scope: "analyzer structural"}]}, rationale: "unknown", alternatives: [], risks: [], questions: [], symbols, fragments, observations: [id], evidence, guarantees: [], impact: {callers, tests}, review: {state: "to_review"}}` (every report contract v1 field is present, DA O-3). Value rules: `before` is the extractor decision's `before` text as a `Stmt` of basis `observed` when it has one, else `Stmt{text: "", basis: observed, support: []}` (T-1 measures which, and the fixture states it); `symbols` the distinct symbols of the cited fragments (maybe empty); `impact` from the `impact` observations of those symbols (`[]` when none); `guarantees: []` (RB-G1 is deferred: P-12); `users` absent; `category`: dependency, public-api, module -> `architecture`, migration -> `data`, config -> `operational`. `importance` is `high` iff any fragment's file is in a `Full` zone (zones of the head from the stories' `zones.toml` plus `scripts/full-paths.toml` of the base, via `zones.rs`), else `normal`; interpretation may later raise it, never lower it. Other fragments stay unexplained. `evidence_revision`, `review_revision` and `review.*` beyond `state` belong to B.3 and are absent (made optional until B.3: an **additive** loosening, listed in the RG-42 table; **pending pilot**, P-5). The whole pipeline needs no `Ai`: the hook test runs with no adapter and no network.
- **Example:** F-476 deterministic: one decision `d-o-config-.config/nextest.toml` (`"d-"` ++ the observation id `o-config-.config/nextest.toml`), category `operational`; blocks of `subsets` `unexplained`.

**RG-ST206-42: `diff.report`** `@Contract`
- **Ref AC:** AC-5, AC-6 (Q1; pending pilot: new contract row)
- **Input:** `{pr: "<owner>/<repo>#<n>", head: 40-hex, base?: 40-hex, base_ref?: string}`. `base` absent -> the default base resolved with `checkout::default_base` (the caller, C, passes `Pr.base_oid`). Read-only, computes the deterministic profile, stores only the complete comparison (RG-27), never fetches.
- **Output:** `{report: Report, comparison?: Comparison}` (`comparison` omitted when `unavailable` or not obtainable). `Report {schema: 1, key, repo, pr, base: {requested_ref, requested_oid, resolved}, head, segmentation, contract: 1, analyzers: [{name, version}], comparison: <key>, context_revision, profile: "deterministic", status, reason?, decisions?, attributions, block_states, residuals, unaddressed, withdrawn: [], limits}` (`decisions`, `residuals` omitted when `unavailable`; `withdrawn` is always `[]` in B.1, B.2/B.3 fill it; `interpretation` absent). `report.key = hex(sha256(encode({"comparison": <key>, "context_revision": <rev>, "pr": <pr string>, "repo": <repo>})))`. `pr` is the integer `n`, `repo` is `owner/repo`. `requested_ref` comes from the caller (input `base_ref`): when `base` is absent both default from `checkout::default_base` (oid and ref name); `base` given without `base_ref` is `pr_input_invalid`.
- **Field-by-field table against `04-architecture.md` "Report contract (v1)" (DA O-3).** Any row that is not "same" is a contract amendment, flagged here and in P-5; B.1 removes nothing without saying so.

| v1 field | B.1 | Change | Kind |
|---|---|---|---|
| `Comparison.base.requested_ref` | moves to `Report.base.requested_ref` | moved (key stability, RG-26) | **breaking move**, flagged |
| `Report.base`, `head`, `segmentation`, `contract`, analyzer pins (RB-R1) | present (new top-level pins) | added to Report | additive |
| `Report.withdrawn` | present, `[]` | same (was dropped in v1 draft of the specs) | same |
| `Report.interpretation?` | absent | optional in v1, B.2 | same |
| `Report.limits` | present, `[{analyzer?, code, text}]` | added | additive |
| `Fragment.symbol?` | present | added | additive |
| `Block.unreadable?` | present | added (RB-R4) | additive |
| `Block.symbols`, `mechanical?` | same | - | same |
| limit entries | `{analyzer, code, text}` everywhere (RG-28's form; P-5's `{code, text}` withdrawn) | v1 says `limits` only | additive |
| `Decision.before`, `rationale`, `alternatives`, `risks`, `questions`, `symbols`, `guarantees`, `impact` | present, deterministic values (RG-41) | same | same |
| `Decision.evidence_revision`, `review_revision`, `review.*` beyond `state` | optional until B.3 | required -> optional | additive loosening, flagged |
| `Observation` id scheme | RG-31 | v1 gave no scheme | additive |
| `Guarantee`, `Changed`, `WithdrawnDecision`, `Stmt.source` | opaque to B.1 | typed by B.2/B.3 | same |
- **Refusals (ids):** `pr_input_invalid`, `pr_not_local`, `head_unavailable` (existing, same triggers as `diff.summary`), `base_unavailable` (`base` is not a commit of the clone; new).
- **Example:** `{pr: "quentinhaenn/openarbitre#476", head: "2ee6b939...", base: "87f4fefe..."}` -> `report.status: "complete"`, `comparison.blocks` of length 8. Same call with `head` of an unknown commit -> `head_unavailable`. Not a refusal: a PR of 301 files returns `{report: {status: "unavailable", reason: "change_too_large", ...}}`.

**RG-ST206-43: new module `repo` and registration** `@Invariant`
- **Ref AC:** AC-9, AC-12
- **Formal:** `repo.files`, `repo.file` live in a new module `repo` (`crates/cli/src/wiring/repo.rs`, listed in `modules::all()`; an action named `repo.x` is dispatched by its prefix, so it cannot live in `diff`); `diff.excerpt` and `diff.report` live in `diff`. Every action schema accepts the sample inputs above through `dispatch::prepare` (a Rust test, since `ui-inputs.json` is generated from the UI's own builders and C adds its calls when it writes them; B.1 adds none by hand and **does not edit `inputs.cases.ts`**, DA O-21). The conformance suite (ST-04: every module alone, subsets) passes with the new module. No `diff.summary`, `diff.summarize`, `diff.review` key changes; `review.ts`, `npm test` and `tsc` are unchanged and pass.
- **Example:** `catalog` lists `repo.file`, `repo.files`, `diff.excerpt`, `diff.report`; `diff.summary`'s output keys are the same set as on `main`.

## E. Fixtures for C (T-1, before any engine code)

**RG-ST206-44: fixture set** `@Contract`
- **Ref AC:** AC-11
- **Normative / informative (DA O-2), declared before C starts and written in each fixture's header test constant and in the PR body.** *Normative* (a contract the engine must satisfy exactly; a change after C started is a contract amendment): file set and names, JSON shape and key set, every field listed in RG-26/42 and its enumeration values, counts (8 blocks, 39 fragments, 22 old, 17 new, residual arithmetic), all ids (occurrence, fragment, observation, decision), ranges, statuses and reasons, `base`/`head` oids, analyzer names and versions, the comparison and report keys, evidence `ref`/`path`/`side`/`range`/`role`/`kind`. *Informative* (illustrative until the engine exists; regenerated by it): observation `text`, evidence `claim` and `scope` texts, `limits[].text`, the 8 content hashes, per-symbol `impact` sets and any `impact`/`tests` observation, the symbol id string form (per-file `extract_rust` or crate-qualified `Project` id), structural decision ids beyond `config` of F-476, statement texts. **"Byte for byte" = `anvil_core::encode(decode(file))`** (sorted keys, no whitespace, integers only; hand-written JSON may be pretty-printed or ordered freely, the comparison is on the canonical re-encoding). Plan: at PR 3b (T-15) the engine regenerates the informative parts; the diff of the fixtures is reviewed, committed in that PR, and C and B.2 are notified in the draft fixtures PR; a normative change stays an amendment. `report_engine` asserts the normative part exactly (informative leaves masked on both sides by a path list kept in the test) and, for the informative part, only that the engine's values satisfy their shape and ids.
- **Formal:** `crates/diff/tests/fixtures/report/` holds, written by hand from the architecture's examples and from `f476/expected.json` and the F-476 diff, before `blocks.rs` exists: `comparison-f476.json` (the shared comparison: 8 blocks, 39 fragments, the six analyzers `ok`, observations `o-rule-removed-RG-ST04-5.2` with its evidence, structural `config`), `ex1-enriched-complete.json`, `ex2-deterministic-complete.json` (both: `comparison` = the key of the file above), `ex3-partial-offline.json` (profile enriched, `partial`, limit `interpret: failed (offline)`, content of ex2), `ex4-unavailable-too-large.json` (`change_too_large`, no `decisions`, no `residuals`; plus an `outstanding_rejections`-style note is B.3 and absent), `ex5a-stale.json` and `ex5b-withdrawn.json` (#476 rejected, then `d-subsets` `stale`, then `withdrawn(change_removed)` with `last_state: stale` and `outstanding_rejection`), `ex6-two-decisions-one-block.json` with its own small `comparison-ex6.json` (`is_admin` -> `is_authenticated` and `lock()` -> `read()` in one hunk; block `partial`, the authorization fragment uncited). Values are literal and complete (not the architecture's abbreviations); the symbol strings and the structural decision ids are measured once by T-1 with the existing tools (`extract_rust` ids, `diff.summarize`) and the command is quoted in the PR body. The comparison key literal is the hex of `sha256sum` over the RG-25 string.
- **Example:** `ex2` has `residuals.fragments.total` 39, `unaddressed: ["o-rule-removed-RG-ST04-5.2"]`; `ex1` has `unaddressed: []`; both name the same `comparison` key and `comparison-f476.json.key` equals it.

**RG-ST206-45: fixtures checked, engine against them** `@Invariant`
- **Ref AC:** AC-5, AC-11
- **Formal:** test `report_fixtures` (red until the files exist, green before any engine): every report parses; enumerations are in the contract's sets; `schema` is 1; each `comparison` key equals `comparison-f476.json.key` (ex6: its own); every fragment id in `attributions` exists in that comparison; `residuals` arithmetic of RG-40 holds and block totals equal the block count; `unaddressed` is a subset of the observations. Test `report_engine` (blocks and key part in PR 2, full comparison in PR 3b): the engine's comparison of F-476, canonically re-encoded, equals `encode(decode(comparison-f476.json))` on the normative part (RG-44: informative leaves masked; regenerated at PR 3b); the deterministic report's comparison-independent parts likewise against `ex2`; on a mismatch the test prints the first differing path and fails; on a normative mismatch neither side is bent to fit (stop). `report_fixtures` also asserts the **exact expected file list** (a missing or extra fixture fails; an empty directory is not vacuously green, DA O-2).
- **Example:** editing `ex2` total from 39 to 38 fails `report_fixtures`; editing the engine's fragment order fails `report_engine`.
- **Wrong case:** an `ex2` whose `cited` plus `uncited` plus `mechanical` is 40.

**RG-ST206-46: refusal and status table** `@Contract`
- **Ref AC:** AC-6, AC-9, AC-10
- **Formal:** the complete id list of this story, each with its trigger above: refusals `invalid_rev`, `path_absent`, `too_large`, `not_text`, `range_invalid`, `list_too_large`, `base_unavailable` (new), `git_unsupported` (git older than 2.45.0 or unparseable, RG-54), `unsafe_attributes` (common git dir's `info/attributes` non-empty or unchecked, RG-55), `object_not_local` (an object is missing locally and would need a promisor fetch, RG-49); `repo_not_declared`, `not_a_repository`, `pr_input_invalid`, `pr_not_local`, `head_unavailable` (existing); tool error `comparison_conflict` (new). Statuses `complete`, `partial`, `unavailable` with reasons `analyzer_failed`, `change_too_large`, `no_merge_base`, `too_many_fragments`, `comparison_too_large`. Limit codes `analyzer_failed`, `evidence_dropped`, `rule_not_in_spec`, `ref_absent`, `ref_unverifiable`, `ref_unreadable`, `ref_type_unknown`.

## F. Requirements added by the devil's advocate (PR 1 to 3b)

**RG-ST206-47: B.1 consumes `canon-2` (ST-199, Amendment A1)** `@Invariant`
- **Ref AC:** AC-2, AC-13 (DA O-1; RB-B6 "neutralises local configuration", RB-M2)
- **Context:** the DA's finding O-1 became **Amendment A1 of `docs/contract/ST-199.md`, signed by the pilot on 2026-12-20 (A x B)**: the command is `canon-2`, 13 holes, minimum git **2.45.0** (the pilot's factual correction: `--no-lazy-fetch` is 2.45.0, `--attr-source` 2.41.0), caller duties 6 to 10. B.1 does not own the command; it holds it as a Rust const, tests it and obeys the duties. A's S-A1 uses the same list.
- **Formal, the command** is the one of RG-23 (`canon-2`). **The 13 holes, one real hostile test each** (names are T-8 tests; evidence is in A1, git 2.56.1):

| # | Hole | Pin or rule (A1) | T-8 hostile test |
|---|---|---|---|
| 1 | `diff.ignoreSubmodules`, `submodule.<n>.ignore` in config, committed `.gitmodules` `ignore = all`: the submodule section disappears | `--ignore-submodules=none` | `hostile_submodule_ignore_gitmodules`, `hostile_submodule_ignore_config` (both config keys): section present, bytes equal the clean run |
| 2 | `diff.submodule=log` / `diff` | `--submodule=short` | `hostile_submodule_format_log`, `hostile_submodule_format_diff` |
| 3 | `core.bigFileThreshold=1`: text files become `Binary` | `-c core.bigFileThreshold=2g` | `hostile_big_file_threshold` (a text file, 0 binary sections) |
| 4 | `.gitattributes` in the checkout or index, committed or not (`* -diff`, `binary`, a driver) | `--attr-source=<empty tree>` | `hostile_checkout_gitattributes` (committed and not) |
| 5 | `core.attributesFile` and the XDG default attributes file | `-c core.attributesFile=/dev/null` | `hostile_attributes_file`, `hostile_xdg_attributes` (test `HOME` and `XDG_CONFIG_HOME`) |
| 6 | system `gitattributes` (`GIT_CONFIG_NOSYSTEM` does not cover it) | `GIT_ATTR_NOSYSTEM=1` | not in CI (needs root); `canon_env_exact` asserts the variable is set; by hand: done in A1 (2.43.0 container) |
| 7 | `info/attributes` of the common git dir | **no pin**: duty 8, refusal `unsafe_attributes` (RG-55) | `unsafe_attributes_refused`, `limit_info_attributes_pinned` (git still turns the file binary under every pin, so a git change shows) |
| 8 | `diff.orderFile` | `-O/dev/null` (B.1 still sorts, RG-24) | `hostile_order_file` (same order as the clean run), `hostile_order_file_sorted` |
| 9 | `diff.renameLimit=1` with **3 inexact** renames | `-c diff.renameLimit=1000` | `hostile_rename_limit_inexact` (exact renames pass without the pin: a hollow test) |
| 10 | partial clone, lazy fetch | `--no-lazy-fetch` (global) | `hostile_partial_clone_no_fetch`: local `file://` clone (`-c protocol.file.allow=always`, `--filter=blob:none`), blobs missing: segmentation `failed`, the promisor receives no request |
| 11 | replace refs: trees silently substituted, empty diff | `--no-replace-objects` (global) | `hostile_replace_refs` (`git replace` of the head tree by the base tree: the diff is not empty) |
| 12 | `core.abbrev=12`: `index` lines of 12 digits | `--full-index` | `hostile_core_abbrev` (40-digit `index` lines) |
| 13 | `GIT_DIFF_OPTS=-u5` overrides `-U0` | **no pin**: duty 7, the environment holds only the three `GIT_*` of `CANON` | `hostile_git_diff_opts` (the test process sets it, the engine's clearing removes it: no context lines), `canon_env_exact` |

- **Caller duties 6 to 10 (A1), what B.1 does.** (6) One shared `CANON_ARGS`, run from the repository root, parity test below. (7) `repo::git` clears every `GIT_*` of the process environment and sets exactly `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_ATTR_NOSYSTEM=1`; `-c core.fsmonitor=false` stays a hermeticity rule outside `CANON`. **Conflict resolved here:** RG-49 adds `GIT_NO_LAZY_FETCH=1` and `GIT_TERMINAL_PROMPT=0` for B.1's reads; for `canon_diff` the environment holds exactly the three `GIT_*` of A1 (the `--no-lazy-fetch` flag already covers the diff), the two extras stay for the other git calls only. (8) `unsafe_attributes` refusal (RG-55). (9) Version check and 40-hex ids only (RG-54, RG-29); a non-zero exit is `failed`, never a partial text (RG-28). (10) A change to any token of `CANON`, to the empty-tree id or to the minimum version is a new amendment and a new `segmentation` label: B.1 never edits `CANON_ARGS` alone.
- **`CANON_ARGS`** is a Rust `const` array in `blocks.rs` holding the `canon-2` list (global options before `diff`: after it git exits 129); a test **parses the fenced command in `docs/contract/ST-199.md` and compares tokens to `CANON_ARGS`** (parity, red if either drifts). `segment` and `section_count` use `CANON_ARGS` only (never a second list). The claim is "same bytes for the same git version" (A1 measured bytes on 2.56.1 only).
- **The amendment has landed**: every hostile test is real, none is `#[ignore]` for A1. A SHA-256 repository is out of scope (40-hex ids).
- **Example:** a committed `.gitmodules` with `ignore = all` and a bumped submodule: `canon-1` shows no `sm` section, `canon-2` shows it.
- **Wrong case:** dropping `--ignore-submodules=none`, `--no-replace-objects` or `--full-index` from `CANON_ARGS` fails the parity test and the row's test.

**RG-ST206-54: git floor 2.45.0 and the binary diagnostic** `@Invariant`
- **Ref AC:** AC-13 (A1 "Minimum git version")
- **Formal:** `repo::git` reads `git --version` **once per process** (the binary found on `PATH`, resolved to an absolute path). Below **2.45.0** or unparseable: refusal `git_unsupported`, never a silent degraded run; git **2.44 is refused, 2.45.0 accepted**. The diagnostic reports **the git binary used** (path and version): in the refusal's detail, and as the additive field `account.git {path, version}` of the report (informative leaf, masked in fixtures, listed under P-5 as additive; never in the comparison or the key, which would split one comparison across clones). Apple's git 2.39.5 fails.
- **Example:** a stub `git` on `PATH` printing `git version 2.44.0` -> `git_unsupported`; `git version 2.45.0` -> accepted; `git version 2.39.5 (Apple Git-154)` -> refused; junk -> refused.
- **Test (T-18):** the stub binary for 2.44.0 (refused), 2.45.0 (accepted), 2.56.1, the Apple suffix and junk; the diagnostic carries the stub's path and version.
- **Wrong case:** a floor of 2.44 (accepts 2.44.0) fails the 2.44 test.

**RG-ST206-55: `unsafe_attributes`** `@Invariant`
- **Ref AC:** AC-13 (A1 duty 8; pilot decision 2026-12-20)
- **Formal:** before `canon_diff` (so before any analyzer) the engine resolves `git rev-parse --git-common-dir` (linked worktrees included) and checks `info/attributes` there: absent or empty is fine; **non-empty or impossible to check** (unreadable, a symlink that cannot be resolved, any error) is the refusal `unsafe_attributes`, and no comparison is built or stored. The file is **never modified**. No pin exists: a forced `-diff` would hide a file's lines as `Binary`.
- **Test (T-19):** non-empty file (refused); empty and absent (accepted); unreadable file and dangling symlink (refused); a linked worktree whose common dir holds the file (refused); the file's bytes unchanged after the refusal; `limit_info_attributes_pinned` still asserts that git turns the file binary under all pins.
- **Wrong case:** checking `.git/info/attributes` instead of the common dir fails the linked-worktree test; treating an error as "empty" fails the unreadable test.

**RG-ST206-56: a real git 2.45.0 before B.1 ships** `@Invariant`
- **Ref AC:** AC-13 (pilot, 2026-12-20: test 2.45 for real before B.1 ships)
- **Formal:** A1 measured 2.56.1 (2.43.0 for the floor); 2.45.0 to 2.55 are untested. The hostile-config suite (RG-47) and the partial-clone read tests (RG-49) also run against a **real git 2.45.0**, selected by the environment variable `ANVIL_TEST_GIT_245` (path of a git 2.45.0 binary); **skipped with a printed reason when unset**. The binary is built from the **official source archive** `git-2.45.0.tar.xz` (kernel.org, `pub/software/scm/git/`) in a throwaway directory (scratchpad or `target-b`), **never touching the system git, never installed system-wide, never replacing the `git` on `PATH`**; any system install needs the pilot's explicit go (accepted by the pilot, 2026-12-20). **Archive verification, fail closed (`scripts/build-git-245.sh`)**: (1) download `git-2.45.0.tar.xz` and the maintainer's detached signature `git-2.45.0.tar.sign` (which signs the **uncompressed** `.tar`; `sha256sums.asc` is never used: its issuer is not a git maintainer key); (2) decompress to a `.tar` in the throwaway directory and `gpg --verify` the signature with a throwaway `GNUPGHOME`, accepting only a `VALIDSIG` whose **primary-key fingerprint equals the one pinned in the script** (a key fetched at run time counts only through that match), with a `GOODSIG` and no `BADSIG`, `ERRSIG`, expired or revoked status; (3) only then extract and build. Any failure stops the script with a non-zero exit and builds nothing: `gpg` absent, key or fingerprint unknown, bad signature, missing signature, download error, decompression failure. No fallback to an unsigned digest, no `--no-verify`-style flag. The script prints the digest of the verified `.tar` and the key fingerprint, which go in PR 2's body. PR 2 does not merge before one green run with it is recorded in its body.
- **Wrong case:** a pin that 2.45.0 does not support makes the suite red there while green on 2.56.1: that is the point. A tampered archive (one flipped byte) or a broken `.tar.sign` makes the script exit non-zero before any `make`; the script is exercised once with a corrupted copy and the failure is recorded in the PR body.

**RG-ST206-57: consumers of the moved `requested_ref` (P-5, breaking move)** `@Invariant`
- **Ref AC:** AC-11 (pilot, 2026-12-20: state how v1 consumers are treated)
- **Formal:** survey on `origin/main` (`08fc587a`), grep of `requested_ref`, `requestedRef`, `requested-ref`, `requested_oid`, `base_ref` and of the v1 report fields (`segmentation`, `context_revision`, `residuals`, `block_states`, `diff.report`, `diff.excerpt`) over `crates/` (Rust, `crates/web/ui/src`, CLI, tests), `docs/`, `docs/contract/`, `fixtures/`, `scripts/`, `.github/`, `Makefile`. **There is no v1 consumer: the report contract v1 exists only as text.** Result per consumer:
  - `.ctdd/cadre/mvp/decision-diff/04-architecture.md:27` (`Comparison { key, base: {requested_ref, requested_oid, resolved}, ...}`): the **frozen definition itself**, not a consumer; not edited (the amendment lives in `docs/contract/ST-206.md`, RG-42 table). Treatment: superseded by the contract document, listed there.
  - Rust: no `Comparison`, `Report` (v1) or `requested_ref` type or field exists; `crates/diff/src/report.rs` `Report` (line 58) is the unrelated `diff.check` report; `crates/prs/src/model.rs:46,73` (`Pr.base`, `Pr.base_oid`) and `crates/cli/src/wiring/pulls.rs:214,243` (`baseRefName`, `baseRefOid`) are the PR record, a different object that **feeds** B.1's `base_ref` input and is not changed. Treatment: **absent**.
  - Web UI: `crates/web/ui/src/review.ts` reads `diff.summary` only (lines 1, 91) and `diff.review` (line 148); no `base`, `requested_ref` or comparison field. Treatment: **absent**.
  - CLI, `scripts/`, `docs/contract/*`, `fixtures/`, scenarios, tests (including `crates/diff/tests/f476.rs`, `crates/cli/src/serve/gate/st118_tests.rs`, which only mention segmentation or decision-diff in prose): no read. Treatment: **absent**.
  - **Future consumers** (not yet in code): C (`.ctdd` stories of C/B.2) and B.2 read the report: they receive `requested_ref` at `Report.base.requested_ref` only, from the T-1 fixtures (written there from the start, never in the comparison) and from the PR 2 contract section; no fallback to `Comparison.base.requested_ref` is offered (nothing reads the old place, a fallback would reopen the key split of RG-26). Treatment: **migrated in the same PR** (the fixtures, T-1/T-7, are the first and only writer); C and B.2 are notified when the fixtures are published (stop S-C).
- **Test (T-7, T-10):** the model has no `requested_ref` on `Comparison`: a comparison serialised then searched for the key `requested_ref` finds none; a `Report` fixture has it at `base.requested_ref`; the survey grep is re-run at T-10 against the merged `main` and its output (still zero code hits) is pasted in the PR body. A hit appearing before then is a stop: it gets a migrate-or-fallback decision before merge.
- **Wrong case:** keep `requested_ref` in `Comparison.base` (the two-PRs-one-key test of T-9 fails, bytes differ).

**RG-ST206-48: bytes at the interfaces** `@Invariant`
- **Ref AC:** AC-1, AC-6 (DA O-4; RG-19 "hashed raw", RG-21, RB-R4)
- **Formal:** `blocks::canon_diff(...) -> Result<Vec<u8>, SegError>`, `blocks::segment(diff: &[u8], ...) -> Result<Vec<Block>, SegError>`; the content hash is computed over bytes; a path becomes a `String` only when it is valid UTF-8 (else the block is `unreadable: not_utf8`). `LineMap::parse` takes `&str` (ST-199): B.1 hands it `String::from_utf8_lossy(diff)`, which only alters content lines (LineMap reads headers and paths), and never carries a `not_utf8` block (anchor answer `Unmapped`). A non-UTF-8 **content** line never fails the comparison and never degrades anything: its fragments exist, its hash is of the raw bytes, `symbol` is absent for a file that cannot be indexed.
- **Example:** one Latin-1 file (`caf\xE9`) and one normal file in a PR: status `complete`, two blocks, the Latin-1 block's `content` equals an independent `sha256` of the raw preimage; a file whose path is `\xFF.txt`: block `unreadable: "not_utf8"`, the other block unaffected.
- **Wrong case:** decoding the diff lossily before hashing: the hash test fails.

**RG-ST206-49: no network** `@Invariant`
- **Ref AC:** AC-9 (DA O-6; RG-4, RG-8 `requires_network` empty, RG-42 "never fetches")
- **Formal:** every git call of B.1 (reads, `has_commit`, `merge-base`, `rev-parse`, `diff`, `cat-file`, `ls-tree`) runs with `--no-lazy-fetch` (and `GIT_NO_LAZY_FETCH=1`, `GIT_TERMINAL_PROMPT=0` in the environment of `repo::git` calls B.1 makes, so a promisor fetch can neither run nor prompt and hang the serve process). A missing object is the refusal `object_not_local` for the three reads and `diff.report`'s head/base checks, `unreadable` for one analyzer file read, a `failed` segmentation for the diff. Git older than 2.45.0 is `git_unsupported` (RG-54). **Partial clones (pilot, 2026-12-21, option C, replaces the 2026-12-20 decision):** a partial clone is refused with `partial_clone_unsupported`, before any read, when any one of four signals shows: `extensions.partialClone` set; a `remote.*.promisor` true; any `remote.*.partialclonefilter`; a `*.promisor` file in the common dir's `objects/pack` (raw bytes). One helper (`checkout::partial_clone_guard`) guards `repo.files`, `repo.file`, `diff.excerpt` and the comparison (`build`, `canon_diff`, `section_count`), after the declared-repository check, the path shape and `invalid_rev`, and before any git read; no fetch ever runs. `object_not_local` stays for a missing object in a complete repository. A user who wants these reads makes a complete clone.
- **Example:** a `--filter=blob:none` clone: `repo.file` refuses `partial_clone_unsupported` even for a blob that is local, and the remote's and the clone's object counts are unchanged (`count-objects`, before and after); a normal clone and a linked worktree of it are served.
- **Test:** `crates/diff/tests/partial_clone.rs`: each of the four signals alone on a normal clone, for the four reads and the comparison; a real `--filter=blob:none` clone with counts unchanged; blobs all local still refused; linked worktrees (normal served, partial refused, `.promisor` read from the common dir); a non-UTF-8 `.promisor` name; refusal order; plus the reworked `hostile_partial_clone_no_fetch` (T-8 row 10) and `partial_clone_with_objects_local_is_still_refused`.

**RG-ST206-50: budgets with codes** `@Invariant`
- **Ref AC:** AC-6 (DA O-10)
- **Formal:** `MAX_LIST = 20_000` listed files (refusal `list_too_large`, RG-9); `MAX_FRAGMENTS = 20_000` and `MAX_COMPARISON_BYTES = 8_388_608` (unavailable, reasons `too_many_fragments` and `comparison_too_large`, RG-28). Fragments are counted from the hunk headers (`B` and `D` summed) before any fragment is built, so 300 reformatted files of 3 000 lines are refused without allocating 1.8 M structures; the byte cap is checked on `encode(comparison)` before the store or the response. The numbers are proposals sized from F-476 (39 fragments, a few KB) with a large margin: P-5 lists them as contract constants, a later change is an amendment.
- **Boundary tests:** 20 000 accepted / 20 001 refused (list, fragments); comparison of exactly 8 388 608 bytes accepted, one more refused; plus the existing 300/301 sections.

**RG-ST206-51: a late result is kept, not overwritten (RB-R6, B.1's part)** `@Invariant`
- **Ref AC:** AC-5 (DA O-9; `04-architecture.md` step 8)
- **Formal:** a comparison is immutable and keyed by `(requested base oid, head oid, versions)`: the comparison of an older head or an older base, computed late, is stored under its own key and never replaces, edits or deletes another; B.1 marks nothing `current` or `superseded`. The marker (`CURRENT/<pr>` and a `superseded` report) belongs to B.2's report store: the comparison key and the report's `context_revision` are what B.2 compares. **Requirement on B.2:** to keep a late report as superseded, it needs only these two values from B.1.
- **Example:** `diff.report` for head `H1`, then for `H2` (same PR), then again for `H1`: three calls, two stored comparisons, bytes of both unchanged; the third returns `H1`'s own comparison.

**RG-ST206-52: the raw diff stays reachable (RB-E4)** `@Contract`
- **Ref AC:** AC-10, AC-11 (DA O-9)
- **Formal:** `canon_diff` text is not stored (RG-27), so the carrier of "any decision reaches the raw PR diff" is the comparison itself plus the reads: every block names `path`, `old_path?`, `old?`, `new?`, the comparison names `base.resolved` and `head`, and `diff.excerpt` at `resolved` (old side) and `head` (new side), RG-10, returns exactly the removed and added lines. The contract states this ("C reconstructs any hunk with two `diff.excerpt` calls"), the navigation decision -> block -> excerpt -> residual is C's. A binary or non-UTF-8-path block has no lines: `unreadable` says why and C shows the file through `repo.file`.
- **Test (T-15):** for every block of F-476, the lines `diff.excerpt` returns for its `old` and `new` ranges equal the removed and added lines of the canonical diff.

**RG-ST206-53: fragment id grammar** `@Invariant`
- **Ref AC:** AC-1 (DA O-19; RB-L3 parses these ids)
- **Formal:** an id is `<path>#<n>:<side>:<line>`; `model::parse_fragment_id` parses **from the right**: last `:` gives the line, the previous the side (`old|new`), the rest is the occurrence, split at its last `#` into path and `n`. Paths may contain `#` and `:`.
- **Example:** `a#1.rs#1:old:3` -> path `a#1.rs`, n 1, old, 3; `x:y.rs#2:new:7` -> path `x:y.rs`. Test with both.

## Contract document

`docs/contract/ST-206.md` (written in PR 1 for the reads, extended in PR 2, 3a and 3b): module `repo`; actions `repo.files`, `repo.file`, `diff.excerpt` (PR 1), `diff.report` (PR 3b, if P-1 is signed); inputs, outputs and ids of RG-8, 9, 11, 42, 46; `MAX_READ`, `MAX_LIST`, `MAX_FRAGMENTS`, `MAX_COMPARISON_BYTES`; `bytes` as base64; `needs_declared_repo` gains three names and the all-routes rule; the amendments to the report contract v1 (field table in RG-42: **each removal, move or rename is listed as an amendment; the header says "amendments are listed in the table", not "add-only"**); what B.1 requires of `CANON` (RG-47); which `oid` an excerpt reads (RG-10); the comparison key formula and the record kind `comparison`. A change after merge is a contract amendment.

## Pilot points (P-1..P-12 except P-6; the stop each triggers, `execution.md` §2)

**P-6 is decided** (Amendment A1 of ST-199, signed by the pilot on 2026-12-20, `canon-2`, minimum git 2.45.0; A signs for S-A1, which must show that no file disappears from the zone checks and use the shared command). It leaves the list.

**Pilot validation of 2026-12-20: P-1, P-2, P-3, P-4, P-5, P-7, P-8, P-9, P-10 and P-12 are accepted as recommended** (including the compilation of git 2.45.0 from a verified official archive, RG-56). **P-11 is not in that list and stays pending.** The P-10 authorization stop (stop 1) is **granted**. Remaining stops: the contract signatures (P-5 report contract v1 amendments: at the T-1 publish and at T-7; the other rows of the sign-off table: PR 1 contract section, PR 2 section, `diff.report` row) and **one green real-git-2.45.0 run before PR 2 merges**.

Each is my recommendation, reversible, and nothing that depends on one is written before its sign-off (marked `[P-n]` in the plan). Mandatory stops: **1** Full zone, authorization, presence, executor, `docs/contract/`; **3** a `contracts.md` row or an ST-199/ST-200 contract; **5** a graph change or size over twice L.

| Point | Decision asked | Recommendation | Stop | Needed before |
|---|---|---|---|---|
| P-1 (accepted 2026-12-20) | new action `diff.report {pr, head, base?, base_ref?}` (Q1) | yes, add-only read, deterministic | 3 (contract row) | PR 3b skeleton |
| P-2 (accepted 2026-12-20) | RB-X5 refusal id `not_declared` becomes the gate's `repo_not_declared` (Q2) | amend RB-X5 | 3 | PR 1 skeleton |
| P-3 (accepted 2026-12-20) | `not_text` refusal; `.jpeg` joins `jpg`; images by extension only, `svg` included, no `gif`/`webp` (Q3) | yes | 3 | PR 1 skeleton |
| P-4 (accepted 2026-12-20) | `bytes` base64 string, cap 1 048 576 for text and images; output shape of RG-8 (Q4) | yes | 3 | PR 1 skeleton |
| P-5 (accepted 2026-12-20; v1 consumers: none, RG-57) | report contract v1 amendments, each flagged **breaking** or **additive** in the RG-42 table: move of `requested_ref` (breaking), `Fragment.symbol?`, `Block.unreadable?`, `Report.limits`, `Report` pins, limit entry `{analyzer, code, text}`, `evidence_revision`/`review_revision`/`review.*` optional (additive), observation id scheme, constants of RG-50 | accept | 3 | T-1 publish, T-7 |
| P-7 (accepted 2026-12-20) | a pure rename is never `mechanical` in B.1 (narrower than RB-B4's closed list) | accept | none: stays inside RB-B4's "in doubt, unexplained"; recorded in the contract | T-14 |
| P-8 (accepted 2026-12-20) | four PRs: 1 reads, 2 fixtures and segmentation, 3a analyzers, 3b evidence and report; merge order 1, 2, 3a, 3b | accept | none: plan validation | now |
| P-9 (accepted 2026-12-20) | `context_revision` in B.1 covers profile and requested ref only; B.2/B.3 extend it before the gate compares it | accept | 3 | PR 3b skeleton |
| P-10 | the declared-repository check applies on **every** caller path (serve, MCP, CLI), plus `root(repo)` equals the canonical `repo` | **yes**, RB-X5 is unconditional | **1** (authorization): **granted 2026-12-20** | PR 1 skeleton |
| P-11 | PR 1 starts before K0.1/K0.2 are merged (`execution.md` row B.1: "Start after: plan; K0.1, K0.2") | allowed for PR 1 only: it uses neither `LineMap` nor F-476 (scratch repos built by the tests) and nothing it adds can conflict with them; PR 2 waits | 5 (graph) | PR 1 start |
| P-12 (accepted 2026-12-20) | RB-G1 (`guarantees`) deferred: deterministic decisions carry `guarantees: []`, no result, not even `none` | defer to S-A5/B.2 (results need runs) | 3 (scope) | PR 3b skeleton |

Answered without the pilot (inside the existing rows): Q5 `ref` is the commit read, `side` a label (RG-10, with the `resolved` rule); `diff.excerpt` also gets the declared-repo check because RB-X1 says "same refusals" (RG-12); `rev` accepts a 40-hex id or a full ref under `refs/{heads,remotes,tags}/` (RG-1).

## Inconsistencies found in the framing, against `main`

- No task owns the `structural` analyzer (04-architecture lists six; the story's T-6/T-7 name five). Assigned to T-12 here (RG-35).
- AC-5 says reports are "stored in both orders"; report store is B.2. Only the comparison is stored in B.1 (RG-40).
- AC-12 "new actions entered in the UI input ledger": `ui-inputs.json` is generated from the UI builders, B.1 has no UI caller; replaced by a schema test (RG-43); `inputs.cases.ts` is not edited.
- `Comparison.base.requested_ref` makes bytes differ for one key (RG-26): moved to the report (RG-42 table).
- Evidence example 1 lists only `observed` on spec evidence; RB-E5 says all that apply (RG-36).
- `CANON` as written in #500 was not hermetic against 13 settings (RG-47); A1 (`canon-2`, signed 2026-12-20) closes them. PR #500 and #499 are not merged yet, so PR 2 waits (RG-18 needs `LineMap`).
- "PR `baseRefOid` from the triage snapshot": the field is `Pr.base_oid` (may be empty when unread); the diff module cannot read the prs record, so the caller passes it (RG-42).
- RB-R6 (late result kept as superseded) and RB-E4 (raw diff reachable) had no rule: RG-51, RG-52. RB-G1 is deferred (P-12).

## Coverage: AC to rules

| AC | Rules |
|---|---|
| AC-1 #476 segmentation | 15, 16, 17, 21, 22, 26, 48, 53 |
| AC-2 hostile configuration | 15, 23, 24, 47, 49 |
| AC-3 rule observation | 31, 33, 36, 38 |
| AC-4 #478 | 16, 18, 19 |
| AC-5 two reports, one comparison | 24, 25, 26, 27, 40, 41, 42, 45, 51 |
| AC-6 keys and statuses | 20, 25, 27, 28, 29, 30, 35, 50 |
| AC-7 mechanical last | 32, 39, 41 |
| AC-8 verifiers | 36, 37, 38 |
| AC-9 `repo.file` | 1 to 9, 12, 13, 14, 43, 49 |
| AC-10 `diff.excerpt` | 10, 11, 12, 52 |
| AC-11 fixtures for C | 44, 45, 52 |
| AC-12 UI and `review.ts` | 43 |
