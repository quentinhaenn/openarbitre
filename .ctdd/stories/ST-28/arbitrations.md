# Arbitrations for Quentin: ST-28

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues; a different answer is cheap to apply unless noted.

## A-1 : What counts as "modified"
- **Question**: the same decision id at two iterations: when is it "modified" (an accepted one goes back to review)?
- **Options**: (a) a digest of the facts the decision rests on, added to ST-26's `Decision`; (b) the summary text ST-26 offered (no change to ST-26).
- **Recommendation**: (a). The summary of a dependency decision is `changes dependency "regex" in Cargo.toml` whether `regex` goes to 2 or to 3: with (b) an accepted bump stays accepted after the version changed, the exact failure INV-78 forbids. Cost: one field in ST-26's `Decision`, `sha2` inherited from the workspace, literal digests pinned in tests.

## A-2 : How the previous iteration is found
- **Question**: after a forced push the previous head is no longer an ancestor of the new one.
- **Options**: (a) a stored line of heads per branch (or PR), written by `summarize`, previous = the entry before; `--since` overrides; (b) `--since` only, the caller supplies the sha.
- **Recommendation**: (a). (b) makes the pilot dig the old sha out of the PR timeline at the exact moment a forced push hurts. Cost: one small record kind `diff/line/<key>` (50 heads at most) and one more write in `summarize`. A line is per machine; the pilot's machine only has one for what it summarized itself, so a missing line reads "no earlier iteration on record".

## A-3 : A modified decision and a rejection
- **Question**: a decision you rejected is modified in the next push. Does the rejection stand?
- **Options**: (a) no, it goes back to review (a verdict binds the substance it judged); (b) it stays rejected.
- **Recommendation**: (a), same rule as for acceptances. A rejection of a thing that no longer exists as written is not a rejection of the new thing.

## A-4 : Lost rejections
- **Question**: "N acceptances lost": count lost rejections too?
- **Options**: (a) yes, both, worded `N acceptances lost, M rejections lost`; (b) acceptances only, as the sheet words it.
- **Recommendation**: (a). A lost rejection is the more dangerous silence: the decision comes back looking new. The sheet's wording is kept when only acceptances are lost.

## A-5 : Who can write a verdict (needs your eye, concerns ST-27 more than this story)
- **Question**: acceptances live in the branch's file (D-5), and the agent writes that branch. It can commit `accepted` blocks with the right digest, and ST-28's "settled" then hides those decisions from you.
- **Options**: (a) ST-27's reader returns only verdicts corroborated by a record in your local store (the file is a shared copy, not the authority); (b) the file alone, limit documented; (c) signed blocks.
- **Recommendation**: (a), decided at ST-27's cycle. Default for ST-28: (b) with the limit written in the docs, because the delta trusts whatever ST-27's reader returns and changes nothing when that gets stricter. If ST-27 keeps (b), "settled" is advisory, not a control.
