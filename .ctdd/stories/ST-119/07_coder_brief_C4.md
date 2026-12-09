# ST-119: coder brief C4 (Sonnet): read trees without checkouts

Runs after C3. Record the start commit first. Read only: this brief, `06_red.md` (section C4), `crates/diff/src/checkout.rs`, `crates/diff/src/lib.rs`, `crates/diff/src/repo.rs`, `crates/diff/src/facts.rs` (`Snapshot`, `FileProblem`) and the tests below. No new dependency.

Why: with the parse cache warm, `diff summarize` still takes about 7 s per call (user 2.4 s, the rest system time). `with_checkout` writes the whole tree to disk for head and base (nested in `derive`) and again for the check in `summarize`, and `zone_files` and `blob_at` spawn one `cat-file blob` per file. Same root cause as the double parse: repeated work for nothing.

## Rules

- Never edit a test. A test you think is wrong: stop and report the test and the reason.
- Spec tests are the authority; OLD tests are only a net. If an old test blocks, stop and report it; the owner classifies it: (a) a real regression, fix the code; (b) it pins the old contract: it must cite the spec rule it contradicts, then the owner rewrites it; (c) it forces a design compromise: the PILOT decides, you stop and list it.
- Never restore a file with its old mtime (`cp -p`, `git stash`): cargo would keep a stale build.
- Allowed files: `crates/diff/src/checkout.rs`, `lib.rs`, `repo.rs` (only helpers the check needs), `radius.rs` if it holds a path. `with_checkout` itself is not edited (see 4).
- Comments: one line saying what, no history. No new trait. Boring code. Remove the skeleton comment on `read_tree`.

## Tests

Red: `cargo test -q -p arbitre-diff --test read_tree_st119 --test spawns_st119`. Green already and must stay green: `summarize_st119` (including `the_summary_is_the_one_the_checkout_reader_gave`), `checkout`, `base`, `dogfood`, `summary`, every other diff test, and `cargo test -q -p arbitre`.

## Change per site

1. `checkout::read_tree(root, sha) -> Result<Snapshot<'static>, String>`: `rev_ok(sha)`; ONE `ls-tree -r -z --full-tree <sha>` (entries `mode type oid<TAB>path`); `paths` = blob entries of mode 100644, 100755 and 120000, sorted and deduped; gitlinks (160000) are not listed (as `repo::list` skipped directories). Reads go through ONE `git cat-file --batch` child, spawned on the first read (via `repo::git(..)`, stdin and stdout piped), held in a `Mutex` inside the read closure, killed and waited on drop. Request each blob by its oid. Mapping, to match the checkout reader exactly: a 120000 entry reads as `Err(FileProblem::Symlink)` and is never read; a path not in the map (absent, or a directory) is `Err(CannotRead)`; a blob that is not valid UTF-8 is `Err(NotUtf8)`, the file stays listed and never fails the tree (a Rust reader reports it `unreadable`); a failed batch read is `Err(CannotRead)`.
2. `lib.rs` `derive`: `snap` = `checkout::read_tree(root, sha)` for head and base; no `with_checkout`. The check inside `summarize` too: today `check_report(tree, Some(&base), index)` runs on the head checkout, whose `HEAD` is the head sha. Add the tree variant of the same body, shared with `check_report` (no copy): `Snapshot` from `read_tree(head)`, invariants text from `repo::read_invariants_at(root, head)`, the merge-base of `base` and the head sha (`merge_base` takes the head as a parameter, `"HEAD"` for the working-tree path), changed files from `git diff --name-only --no-renames -z <merge-base> <head>` (the working-tree path keeps `repo::changed`). The working-tree `check` and `check_against` (the `diff check` action) are unchanged. Output unchanged.
3. `zone_files` and `blob_at`: one `ls-tree` as now, then ONE batch read (all zones files, or the one blob); no `"cat-file", "blob"` string left in `checkout.rs`. Behaviour kept: `blob_at` is `Ok(None)` when absent and `Err("<path>: not valid UTF-8")` on a non-UTF-8 blob; `zone_files` errors the same way.
4. `with_checkout` stays, with its tests (`crates/diff/tests/checkout.rs`); `read_tree_st119.rs` uses it as the reference reader. After this run it has NO production caller (before: `lib.rs`, in `derive` twice and in the check). Deleting it and its tests is the pilot's call: say so in the report.

Old tests calling `with_checkout` directly, all in `crates/diff/tests/checkout.rs`: `case16_checkout_shows_only_tracked_content_at_the_sha`, `the_checkout_runs_no_hook`, `a_bad_sha_is_an_error_and_leaves_nothing`, `a_leftover_entry_is_pruned`, and the two concurrency tests near lines 128-160. They stay green because the function stays: no a/b/c. If the pilot removes the function, they pin a checkout contract no caller needs: a (c) for the pilot, never for you.

## Checks (from the worktree, `PATH` has `~/.cargo/bin`)

```
cargo fmt --check
cargo clippy -p arbitre-diff -p arbitre-codegraph -p arbitre --all-targets --all-features -- -D warnings
cargo test -q -p arbitre-diff -p arbitre-codegraph -p arbitre --all-features
cargo tree -p arbitre-diff -e normal | grep -c rusqlite   # prints 0
```

## Measure to report (a timing is not a test)

`cargo build -p arbitre` (debug), then from the repository root `time target/debug/arbitre diff summarize` three times in a row; report the three `real/user/sys` lines. Before C4: about 7 s per call (user 2.4 s). Expected after: the first call (cold cache) about a second at most; the second and third well under 1 s, order of 0.3 to 0.8 s (a few `ls-tree` and one batch each, zero parses), system time no longer dominant. If a warm call is still above 2 s, count the calls with the logging wrapper of `spawns_st119.rs` and report where the time goes before changing anything else.
