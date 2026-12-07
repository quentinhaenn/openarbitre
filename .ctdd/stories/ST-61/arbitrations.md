# ST-61 arbitrations

Each item has a reversible default, taken unless Quentin says otherwise.

## A-1: what "Check live state" does
- Options: (a) re-read the card only; (b) **settle lost runs (`agents.exec.recover`) + source refresh (`arbitre.source.refresh`) + re-read**; (c) a new action probing the deploy target.
- Recommendation and default: **(b)**. Both actions exist, are not pilot-only and need no presence; no new action, nothing about authorization touched. (c) cannot be generic (a deploy script has no read side); a request citing a pull request already gets its re-read through (b).
- Plainly: (b) cannot see inside a deploy target; the button says so.

## A-2: when an outcome is shown
- Options: always; **only while it is not older than the current go (`outcome.at >= authorized.at`)**.
- Default: the second, so a new go never carries an old failure.

## A-3: the session can still re-run after unknown (finding, not built)
- After a non-critical unknown run the go is kept (`settle`, ST-37), so the session may `agents gesture run` again: a double run. The page hides Authorize and offers "Withdraw the go", but the server does not refuse.
- Options: (a) leave it, state it; (b) refuse `run` while `last_outcome` is unknown and not older than the go (touches the executor and authorization: Full cycle, its own story).
- Recommendation: (b) as a follow-up story; default (a) here.
- **Decided by Quentin, 2026-12-07: (b)**, as its own full-cycle story ST-72 "No re-run on an unknown outcome". ST-61 does not implement the refusal; the gap stays stated in the PR body and the panel copy.

## A-4: "Mark done" after verifying
- Frame 02b does not show it. Default: not offered; the pilot uses Send back. Add later if wanted.

## A-5: "Ask the session to check"
- Default: greyed button naming ST-50 (no session chat yet).
