# Arbitrations for Quentin: ST-27

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues. A-1 and A-2 depart from the cadre or the sheet: read those two first. A-5 is your call on the interface and blocks nothing in the plan.

## A-1 : Who can write a verdict (departs from the sheet's "identical by CLI and MCP")
- **Question**: the sheet asks that accepting be identical from CLI and MCP; the brief of the epic asks for CLI, MCP and the pilot route. A **pilot-only** action is offered by the interface only (`check_pilot` refuses any author but `UiUser`; MCP does not list it; the pilot route requires the presence window). The two cannot both hold.
- **Options**: (a) `diff.verdict.set` is `pilot_only`: written from the interface's route behind presence; CLI, MCP and the route all **read** verdicts through `diff.verdict.list`, identical on the three. (b) An open action: CLI, MCP and route can all write; the record keeps the author. (c) Open, but only a `UiUser` write counts as accepted, others stored as "suggested".
- **Recommendation**: (a). The point of accepting a decision is that the human judged it; a session runs the CLI and MCP too, and an unproven CLI call is indistinguishable from the pilot's, so (b) lets an agent accept its own decisions and hollows the review (the F-5 of the 2026-10 cadre review, the reason pilot actions exist, ST-44). (c) adds a second kind of verdict for a case nobody asked for. Cost of (a): from a terminal you read verdicts but set them in the interface, as for granting a gesture. Reversible towards (b) by one flag; the other direction, after agents wrote verdicts, is not.

**Answer (Quentin, 2026-12-07):** default kept.

## A-2 : Where verdicts live (departs from D-5, which you arbitrated in 2026-10)
- **Question**: the cadre says the state is written in a file of the branch, `.arbitre/decisions/<branch>.toml`, versioned with the change, so reviewers share it. The brief says keyed by repository, PR, decision id.
- **Options**: (a) a record in the pilot's store (`diff/verdict/<owner/repo#n>/<decision id>`), nothing in the repository; (b) (a) plus an **export** of it to the TOML file, pushed by the pilot, for the PR page and other reviewers; (c) the file only, as D-5.
- **Recommendation**: (a) now, (b) as the decision of ST-29. ST-28's specs (#247) raised the same forgery and ask for the store as authority. Reasons: a file of the branch is written by whoever commits to the branch, so the **agent that authored the PR could write "accepted" in it** (F-3 of `05_da_review.md`), and a forced push erases it (CONFLIT-13, which needed a "N acceptances lost" signal only because of this). In the store neither holds. Cost: the Action in CI cannot see verdicts (it has no store), so a PR page shows decisions without judgement unless ST-29 adds the export; and a second reviewer does not see yours (one pilot, H-1). Your 2026-10 arbitration chose the file when the tool had no store of its own; if sharing between reviewers matters more than the forgery risk, say (c) and ST-27 becomes a file reader with a trust rule to specify.

**Answer (Quentin, 2026-12-07):** Verdicts live in OpenArbitre's store as pilot actions, not in a branch file. This supersedes cadre D-5 (2026-10) by Quentin's decision. A mirror file stays ST-29's call.

## A-3 : Effect of a rejection (AMB-19)
- **Question**: does a rejected decision block the merge or fail a check?
- **Options**: (a) a signal only: shown, readable by agents and by ST-53; (b) ST-53's merge gate refuses while a decision is rejected; (c) the check fails.
- **Recommendation**: (a). A rejection already stops you merging, since you are the one pressing the button; (b) is ST-53's decision, taken with the panel in front of it, and `diff.verdict.list` gives it the input; (c) would put a human judgement in a deterministic check (INV-72).

**Answer (Quentin, 2026-12-07):** default kept.

## A-4 : The key, and what a verdict is bound to
- **Question**: "keyed by repository, PR or head, decision id".
- **Options**: (a) `(PR locator, decision id)`; the review stores the `head` it was given on, the decision's `digest` (ST-28's hash of its substance, which binds it) and its `summary` (display only); (b) `(head, decision id)`: every push starts again, ST-28 copies by hand; (c) `(PR, head, id)`.
- **Recommendation**: (a). A push, forced or not, must not erase a judgement on a decision that did not change (AC-17.2); the stored `head` lets ST-28 tell a forced push (new head not a descendant) from a normal one; the stored `digest` stops an accept from silently covering a decision that changed meaning under the same id (the summary text would not: a dependency bump leaves it as is). Owner and repository are lower-cased in the key (GitHub names are case-insensitive).

**Answer (Quentin, 2026-12-07):** default kept.

## A-5 : The interface control (yours; the plan does not wait for it)
Frames 05a to 05c show "What it decides" as a list of decisions with a risk tag and no control. Options, from the wireframe's vocabulary; none is built by ST-27:
- **(a) Row buttons**: each decision row gets two small buttons, Accept and Reject, and a state chip (To review, grey; Accepted, green; Rejected, red). Reject opens a one-line reason field; Accept has an optional one. Fastest for 3 to 5 decisions; closed window: buttons disabled with "Touch ID window closed", as the Merge button in 05a.
- **(b) Expanded row**: the row opens (the wireframe says "openable down to the code on demand"); the verdict bar sits at the top of the opened row with the files and `file:line` beneath. Keeps the list clean, costs one click more per decision.
- **(c) Bulk bar**: checkboxes on rows and one bar "Accept N / Reject N" in the section header. Fast for a long list, but encourages accepting without opening each; reasons for several at once.
- **Recommendation**: (a) for the row, (b)'s expanded view for the reason, no bulk in v1; one new frame, "05d decision judged" (chips in the three states, Reject with a reason open, a "lost" notice under the list when `stale` is not empty). The Merge button's state does not depend on verdicts (A-3). Needs from you: the choice, the frame, and the words on the buttons.

**Answer (Quentin, 2026-12-07):** Accept and Reject buttons on each row of "What it decides", with a state chip. Reject asks for a one-line reason. The buttons are disabled outside the Touch ID window. No bulk action. New frame 05d.

## A-6 : Reason format
- **Question**: how long, and for which states.
- **Options**: (a) optional, at most 200 characters, no control characters (ST-44's send-back note rule), kept for `accepted` and `rejected`, dropped when the state goes back to `to_review`; (b) longer (1000); (c) required for a rejection.
- **Recommendation**: (a). One line is what a panel row and an agent's context can carry; (c) turns a quick reject into a form and an agent can already read the reason only if there is one, which is better than no verdict at all. Longer reasons belong in the PR review.

**Answer (Quentin, 2026-12-07):** default kept.
