# ST-68: phase 8 review

Both skills (`reviewer`, `ponytail:ponytail-review`) only returned their instructions; this review applies them by hand (the session that wrote the code, so not an independent read). Verdict: **APPROVED**.

## Reviewer axes

- Acceptance criteria AC-1 to AC-5 (`01_story.md`): each is asserted with a literal value in `crates/cli/tests/memory_seed.rs` (27 = 24 + 3 pieces, the exact summary line of every run, same ids after the second run, one corrected piece with new text after an edit, three confirmed pieces after an unseeded section changes). AC-5 below.
- Wrong case tried: the tag comparison in the script made unequal (`== $tag + "x"`): the test failed (the lookup finds nothing, duplicates are created). Restored, test green.
- Plan: light cycle, one script, one manifest, one test; nothing in `crates/agents/`, `scripts/ci.d/`, `scripts/lib/`, `.github/`; no new server action; no contract change.
- Found while testing, fixed: the evidence of a piece is the writer's working copy (`evidence()`, `here()`), and `confirm` refuses outside a copy (`memory_no_copy`), so the script runs from `REPO`. Search also returns the keyed file individuals (statement = locator), which the test filters on the tag.
- Residual limits, all documented (`01_story.md`, `arbitrations.md` A-2): hand-edited piece makes a second one; renamed heading leaves its old piece; run on a clean `main`; needs `bash` and `jq` (the test too).
- Paging: the project scope holds more than 20 pieces, so the test goes through the second page of `search`.

## Ponytail

- `knowledge.tsv` is a manifest with four rows: needed, it carries the heading filter (AGENTS.md keeps 3 sections of 7). Keep.
- `sections` in awk is the longest part; the only simpler form (one piece per file) breaks the 2,000-character limit and the one-piece-per-frame need. Keep.
- No wrapper, no config file, no second script. `net: -0 lines possible.`
