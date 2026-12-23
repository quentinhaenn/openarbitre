# ST-242 - Review: read a pull request in three levels

UX proposal, for the pilot's decision. No product code changes in this pull request.
Look first: [`prototype.html`](prototype.html), one local file, opened in a browser. Captures: [`captures/`](captures/).

**Every measure uses one pinned pair of commits of #618: base `32b17c53`, head `3f4a4819`.** The head has moved since.

## Need (pilot, 2026-12-22, reception of Review on #618)

The page is out of proportion. It must open on a summary (purpose, risks and blockers, decisions, merge state), then show one selected decision, then depth on demand, folded, with counters and any risk named. Old assumptions of three stories appear without a visible reason. The banner says "Decision 1" over the general context.

Limits: same type sizes, same information within reach, no blocker or important risk hidden, same guarantees on evidence, no invisible elements built for nothing, no model call.

## Today's page on #618

| | 1440 px | 1100 px | 390 px |
|---|---|---|---|
| Height, in screens | 161 | 126 | 212 |
| Screens before the first decision | 13.4 | 11.1 | 18.3 |
| Words before the first decision | 2,165 | 2,165 | 2,165 |
| Elements in the page | 11,263 | 11,263 | 11,263 |

Words in the page: about 22,000. Share of the height at 1440 px: unexplained changes 65 %, unaddressed observations 24 %, declared intent 7.5 %, **the four decisions 2.6 %**, everything else under 1 %.

Three causes in `ReviewG3.tsx`:

- **Length.** Everything is drawn in one flow. The page reads and draws the code of all 128 unexplained blocks and lists 250 places that use changed code.
- **Banner.** `useCurrent` answers `null` above the first decision; line 569 (`?? ds[0]`) turns that into the first one.
- **Phone, found while measuring.** At 390 px the "Next source" bar lies entirely under the bottom navigation: it cannot be seen or pressed.

## Proposal

### Level 1: the summary

One order in the centre at every width: title and purpose, "Risks and blockers", then the decisions, then depth. The pilot asked for it after the first mock-up (2026-12-22): the summary is short enough to be read before the decisions.

- **A risk is one line.** Pressing it shows its detail and a "Show it" button that goes to the exact row; nothing else moves away.
- **The right column holds the merge part alone at level 1**, from 1280 px up: blockers, checks, rules, verdicts, target, button. An opened source covers it until it closes. Below 1280 px the merge part follows the decisions.
- The bar at the bottom always says the blockers and the number of risks.

- **Purpose.** The title of the pull request, in the author's words. Anvil does not read the description today, and the page says so. The button at the top of the prototype shows what the description would add (delivery 3).
- **Risks and blockers.** Never folded. First what blocks the merge, or "No blocker reported. The decision check runs when you merge": the page never says the merge is clear, as today. Then each risk, with names and numbers; a press goes to its proof. On #618:
  - 97 % of the changed lines are in no decision;
  - no check is reported on this head;
  - no rule covers the four decisions;
  - one test removed and two that check less, "counted by name: a moved or renamed test looks the same";
  - widely used code changed outside every decision (10 places or more outside the tests, all named, the others counted);
  - two decisions without a source.

  Every kind of risk has its place, listed below under "Where each risk is named".
- **Decisions, ranked without a model.** In order: refused or contradicted by an observed source; the risk of the decision summary (high, medium, low); the number of places outside the change that use the changed code; the path. The rule is written above the list. Each row says its risk, its uses, whether a rule covers it, the changed lines it does not explain and what is left to open. Above seven decisions, the rest is one fold that names the highest risk inside. Refused, contradicted and high-risk decisions are always listed. Decisions of the summary that match nothing in the report are in the same list, marked as such.
- **Merge.** Blockers, checks, rules, verdicts, the target branch and the button, together.

### Level 2: one decision

What changes, why, consequences (uses the analysers observed), sources, verdict, previous and next. The text the report does not give stays one quiet line (ST-235 R-10). Beside the verdict: whether a rule covers it, and how many changed lines of its files are in no decision. Then depth limited to the files of this decision: comments, unexplained changes, diff.

### Level 3: depth

Six folds, closed at first: stories and specifications, commit messages and comments, analyser observations, unexplained changes, full diff, how the report was made. Inside, one more fold per file or story, the largest first.

- **Built when opened, removed when closed.** The code of a file is read when that file opens, not before.
- **Counters:** what, how many, then the risk in words: "Unexplained changes, 128 blocks in 28 files, 97 % of the changed lines are in no decision".
- **A fold never holds the only mention of a risk.** The warnings of the folds and the list of level 1 come from one function; a test checks that each warning is in the list.
- **Empty** sections are one line, not a fold.

### Where each risk is named

The rule: **an observation or a limit of a kind this table does not know gets its own line at level 1.** Nothing is silent because it is new.

| Risk | At level 1 |
|---|---|
| Refusal given or kept from an earlier analysis, rule violated, checks failing, blocker of GitHub | first, as a blocker |
| Report missing or partial, no analyser run, decisions unreadable or too many | first, "Anvil cannot say what changed", with the cause |
| Decision or observation contradicted by a source, source that cannot be read, decision without a source | a line, and in the row of the decision |
| Law changed, rule removed, rule weakened, zone lowered (#510: 3 laws, 2 rules) | a line, with their names |
| Structural change no decision cites (dependency, public API, module, migration, configuration), change of file mode, symbolic link, submodule | a line per kind, with the number |
| Test removed or checking less; widely used code in no decision; lines in no decision | a line |
| No check reported, no rule on a decision, rules of the base refused or unknown | a line |
| Files the analysers could not read (#634: 4), commits not all read (#510: 50 of 112), binary files (#629: 13) | a line, with the number |
| Other limits of the report: rule absent from the specification, source dropped, narration failed, correspondence with the older report unavailable | a line per kind |
| Risks and open questions the report gives for a decision, guarantee that failed, verdict given at another head | in the row of the decision |
| Callers and tests the change does not touch, lockfiles, generated files, renames | in the fold only, counted |

`zones_lowered` is in the decision summary but today's page does not read it.

### Banner, route, Back

- The banner follows the route, not the scroll. Summary: "#618, Summary, 4 decisions for you", or the name of the open fold being read. Decision: "#618, Decision 2 of 4" and its sentence. It can no longer name a decision that was not selected.
- A selected decision has an address: `#/review?sel=pr:…&g=<decision>`. `g` exists already, for links from the old list; it also takes the report's id. No new parameter. An address whose decision is no longer in the report says so above the summary.
- Back returns to the summary in one step, at the same place, with the same folds open and the focus on the decision just left. Previous and next replace the history entry, so Back never walks through ten decisions.

### Keyboard, screen reader, phone

- `j` and `k` change decision, `o` opens the next source, `[` and `]` change source, `esc` closes the source, then returns to the summary.
- Folds are native `<details>`; risk is a word and a rune, never a colour alone. Opening a decision moves the focus to its article and changes the page title.
- 390 px: one column, the bar above the navigation, 44 px targets for previous, next, the next step, folds, the risks link and Merge.

### Guarantees of ST-235

| Guarantee | How it holds |
|---|---|
| Accept only after every source was shown | Sources and verdict are together on level 2, never in a fold. Opening a fold or a decision counts for nothing: only a source whose text was shown does |
| No source, no Accept | Said in the row, in the risks and beside the button |
| Refuse always possible | Same button, never locked by a source |
| An unreadable source is named | On its decision, beside the verdict, and in the row and the risks of level 1. It is known once tried, as today |
| Nothing moves when a source opens (R-1) | The column is there at both levels. At level 1 the source covers the merge part until it closes; the centre and the bottom bar still say the blockers and the number of risks. The merge box stays mounted under it, or a typed message would be lost |

### Measured on the prototype, same method

| | 1440 px | 1100 px | 390 px |
|---|---|---|---|
| Summary, in screens | 2.2 (161 today) | 2.5 (126) | 3.2 (212) |
| First decision, in screens from the top | 0.75 (13.4) | 0.75 (11.1) | 1.0 (18.3) |
| Elements | 199 (11,263) | 199 | 199 |
| A decision, in screens | 2.0 | 1.8 | 2.2 |

Measured again after the risks moved to the centre: the first decision is in the first screen at 1440 and 1100 px, and just under it at 390 px (title, purpose and six risks fill the phone). Before the move: 0.4, 1.1 and 1.6.

Reached by opening every fold, on the version before the move: the 100 quotes, the 37 observations and their 250 places, the 1,640 changed lines. After closing, the elements are back to their first number. The element counts leave out the navigation around the page, in both columns.

**Real:** the report, the decision summary and the code, computed by a copy of the release binary with no model, a throwaway store and an isolated home; the state GitHub gives (open, no check, no blocker). **Not real:** verdicts and merge do nothing; the four specification passages are not in today's report; the description is a placeholder until delivery 3.

## Are the quotes relevant?

**On #618, no.** For each story folder that holds one changed file, `cycle_docs` (rule A6) reads the whole `01_story.md` and keeps every passage under a heading such as "Hypotheses" or "Open questions". #618 changes three lines of the ST-33 and ST-44 specifications, so all the assumptions of both stories come up. They are chosen by folder, not by content.

- 6 passages, 436 words, 20 separate assumptions and questions: 7 from ST-33, 5 from ST-37, 8 from ST-44. All written on 5 December. #618 changes none of them.
- None cites a rule, a file or an action that #618 changes. By my own reading, two of the twenty concern the same subject (ST-44: which identity a reader presents, and a session resumed under a new identifier). #618 answers neither.
- **What is missing is worse.** The rule #618 really writes ("names are never compared; work items are, by record key") is in `02_specs.md`, which A6 never reads.

What each rule keeps of the story passages, in passages and words. The three rules were run on the engine's own output, and the script finds exactly the engine's passages on every pull request:

| Rule | #618 | #510 | #632 |
|---|---|---|---|
| Today, by folder | 6, 436 | 5, 1,522 | 10, 1,322 |
| **1. Changed by the pull request** | **0, 0** | **3, 800** | **0, 0** |
| 2. The story named in the title or branch | 2, 97 | 3, 800 | 2, 164 |
| 3. Cites a rule, file or action that changes | 0, 0 | 4, 1,520 | 2, 815 |

#629 and #634 have none under any rule.

- Rule 2 keeps, on #618, the default duration of a run and the life of its output file: no tie to the change. Belonging to the right story is not relevance.
- Rule 3 keeps, on #510 and #632, the same 700-word criteria list of ST-197, because it names common actions. It is the least reliable.
- Rule 1 has no false positive on these cases. It misses an old assumption that the change contradicts without editing it, and, on #632, the open question of ST-134 that the pull request is about. It also misses a passage from which lines were only removed.
- The table keeps today's filter on headings. Under any other heading, #632 also changes one passage of the ST-134 sheet (123 words) and one of the ST-197 sheet (1,648 words): today's report quotes neither.

**Recommended: rule 1, for a passage under any heading, extended to `02_specs.md`; everything else stays reachable, folded and counted.** On #618:

- **Shown first:** the 4 changed specification passages (914 words, 9 changed lines, marked in place).
- **Left out of the first list, never out of the page:** the 20 old assumptions and questions, under their story, headed "Assumptions and open questions this pull request does not change", the story of the title first. The count is on the closed fold.

Cost to know: on a large pull request the extension brings a lot (#510: 53 specification passages, 8,206 words). They stay folded, one by one.

### What it changes in the signed contracts

The page alone can already separate changed from unchanged story passages: the report gives their lines and the changed lines. The rest is an engine change, for signature:

| Row | Change |
|---|---|
| W-1 `Report.declared` (rule A6) | add-only: `changed: bool` on a `cycle_doc` item; the changed passages of `01_story.md` and `02_specs.md` join the list, with any heading. Unchanged passages stay in it, so no kept quote loses its source (rule C8) |
| X-4 `allow_cycle_docs` | when allowed, only the passages with `changed: true` go to the model as declared sources. It sends less than today on the six old passages of #618, and adds the changed specification passages, whose changed lines are already sent as diff. Off stays off |
| W-3 `context_revision` | same formula, another value: the list it hashes changes |

### Contract rows

**W-1, X-4 and W-3 are signed by the pilot (2026-12-22), as drafted below**; they move to `docs/contract/ST-207.md` with delivery 4. **The row of `prs.description` (A-14) is signed on 2026-12-22 as drafted below**, "ok pour Touch ID", relayed by the orchestrator session; it moves to the contract with delivery 3.

- **W-1, relevance (delivery 4).** "`Report.declared` items gain `changed?: bool`, on `cycle_doc` only: `true` when a new-side changed line of the comparison falls in `range`, else `false`. For each `.ctdd/stories/<id>/` holding a changed path, the items are the passages with a role of `01_story.md`, as before, and the changed passages of `01_story.md` and `02_specs.md` under any heading. Absent on a report stored before."
- **X-4.** "When `allow_cycle_docs` is on, only `cycle_doc` items with `changed: true` are sent as declared sources; the others stay in the report and are listed as withheld, reason `not_changed`. Off, none is sent. Changed lines of cycle documents are part of the diff and are sent either way, as before." The pilot asks for this sentence on the page, beside the switch and where a run is started: "The changed lines are still sent in the diff, whatever this switch says."
- **W-3.** "Formula unchanged. `sources` covers the wider list and `changed`, so `context_revision` differs from that of a report stored before."
- **Description, signed (delivery 3).** "New read action `prs.description {environment, locator}` -> `{locator, body}`: the description of the pull request on GitHub, whole, `body` empty when there is none. **`pilot_only`**: it answers in the open Touch ID window of the interface, and is neither offered nor answered to an agent, over MCP with or without a session, on the command line, or to an untrusted client. It is read from GitHub at each call and Anvil does not store it. It is for display only: not an item of `Report.declared`, not sent to a model by a run, not part of what a verdict was given on. `prs.list` does not change, and `pr_body_unavailable` stays in the report."

Why a separate action and not `body?` in `prs.list`: `prs.list` is on the cards of the orchestrator, "my agent" and reviewer roles and is offered over MCP. Leaving `body` out for agents is not enough: the page without a window and a shell that lost `ANVIL_SESSION` are the same caller (`Principal::LocalCli`), so an agent that drops its name would receive it (confirmed by auth-architecture, ST-243, from the code). With `pilot_only` the check that exists does the work, and no new test on the caller is written.

What it costs: the description shows once the Touch ID window is open. Until then the page shows the title, a link to GitHub and "Open the window to read the description here". The verdicts ask for the same window.

What the row promises is what Anvil gives, no more: an agent that can run `gh` can read the description on GitHub.

Tests of delivery 3: over MCP without a session, over MCP with one, and on the command line, the action is refused and MCP does not list it; the page without a window is refused; the page with a window receives it; after a call, the store does not hold the text.

- **Description, lighter alternative, not retained.** "`prs.list` rows gain `body?: string`, given to `Principal::Pilot` and `Principal::LocalCli`, never to `Principal::Agent` or an untrusted client. An agent that drops its name, or imitates the page, receives it." No Touch ID, but it does not hold what the pilot asked, and the text stays in the store.

On the page, the description is the author's words and untrusted text: plain text, no link made, no image loaded, no HTML or Markdown rendered, invisible and reordering characters spelled out as elsewhere. It shows its first lines, then "Show all" with its length. Nothing in it can look like a statement of Anvil: it stands under "The author's description, not checked against the code".

What this form loses: the report still says the description was not read; no decision can cite it as its reason; a model does not know it.

- **Description, wider alternative.** "The description is stored with the row of `prs.list`, and the report reads it as `declared` items, `source: pr_body`, role by heading as for any passage; `pr_body_unavailable` stays only when it is not stored." It gives what the main draft loses, at two prices, both from rules already signed: it goes to a model when the pilot starts a run, and editing it on GitHub, even for a typo, makes given verdicts stale (rule D1 of ST-207).

The main draft can be widened later: the action would not change.

## Alternatives

- **A. Summary, then a decision with its own address (recommended).** The banner, Back and the reading position become simple, and only one decision is in the page.
- **B. One page, each decision folded in place.** A smaller change, and the browser's search finds more. But the position jumps when a fold opens above, the banner still depends on the scroll, and Accept sits in the middle of a long page.

## Neighbours

- **Merge target (b-diff).** "This merges into main." stays just above the button, inside the merge part. Its new refusals stay in the box. An unknown target is also a blocker of level 1.
- **Refusals kept from an earlier analysis (p0-perf).** They block the merge: they open the "Risks and blockers" list, never folded, with their words, their reason and "Take back this refusal".
- **Evidence before approval (ST-239, ux-review).** Same rule as Review; no shared file.

## Deliveries, the smallest useful first

| | What the pilot gets | Size | Cycle |
|---|---|---|---|
| 1 | The long sections folded, counted, built when opened; old story passages apart from changed ones; the banner tells the truth; the phone bar is visible. Same page otherwise: 6.8 screens instead of 161 at 1440 px | S | Light |
| 2 | The summary, the risks, the ranking, one decision at a time, Back | M | Light |
| 3 | The purpose: the description of the pull request, for display only, in the Touch ID window | S | Full: contract row |
| 4 | The relevance rule in the engine: changed story and specification passages, and what a model receives | S | Full: contract rows |

1 and 2 change only the interface. 3 and 4 do not wait for 2, nor for each other.

## Decisions for the pilot

Answered on 2026-12-22: (1) yes, "short summary, one decision at a time, complementary context folded", and on the first mock-up "it is good", with the summary of the right panel moved to the centre, before the decisions: done here, to be shown once; (2) signed: "the changed passages come first, the historical assumptions stay reachable"; (3) yes, display only, sent neither to the model nor to the agents, read once Touch ID is open: row signed the same day.

1. Three levels with alternative A: recommended.
2. The relevance rule (changed here, extended to the specifications, the rest folded and counted), and its three contract rows: recommended.
3. The description of the pull request (delivery 3), for display only: recommended. Without it the purpose is only a title: on #618 the page cannot say that every go given before the change stops being valid, which the author writes in the description.

## Known limits

- Without a model, a decision reads "changes the public API of …: adds 3, removes 0, changes 1". The proposal orders and frames these sentences; it does not make them better.
- Two of the four decisions of #618 have no source, so they can only be refused. The merge does not wait for a verdict.
- The test risk of #618 is mostly a false alarm: the removed test was replaced by two others and one of the "checking less" now calls a helper. The analyser counts by name; the page says so but cannot tell.
- Not tried on the prototype: contrast, a real screen reader, real touch, and the states #618 does not have (a refused or contradicted decision, more than seven decisions, unread files, an unreadable source, a kept refusal).

## Acceptance criteria (deliveries 1 to 3)

- AC-1 On the #618 report, the summary is under 2.5 screens at 1440 px and under 400 elements, the first decision starts inside the first screen at 1440 px, and each risk is one line until it is pressed; no `diff.excerpt` is asked before a source or a file is opened.
- AC-2 Every kind of observation and of limit has a line in "Risks and blockers" or is in the written list of routine kinds; an unknown kind has a line. Tried on the #510 report (laws and rules) and on an invented kind.
- AC-3 The banner names a decision only when the route does.
- AC-4 Every quote, observation and changed line of the report can be reached, and the counters equal what the folds hold.
- AC-5 Opening a fold or a decision leaves Accept locked; the last source shown unlocks it; Refuse is never locked by a source.
- AC-6 Back from the third decision returns to the summary, same position, focus on that decision.
- AC-7 The limits of the analysers are a risk of level 1, with the number of files: tried on the #634 report. In delivery 1 their notice stays where it is.
- AC-8 No check, or no rule on a decision, is never shown as a good result.
- AC-9 (delivery 3) A description with a link, an image, HTML and a reordering character shows as plain text and makes no request; a long one is cut with "Show all"; changing it leaves the report, what a run sends and every verdict unchanged.
- AC-10 At 390 px the next-step bar is entirely visible above the navigation.

## Independent review

One Opus reviewer, from the pilot's point of view, on the first version (captures before the text). In one minute they understood the change from its title, that nothing known blocked it, and that four decisions were expected, two of them refusable only. They could not tell what changes after the merge, nor what each decision decides.

Verdict: not ready, two blocking findings. Both are corrected here: the limits of the analysers had no place, and "no check" and "no rule" read as good news. Also corrected: the risk links reach their exact row, the threshold of "widely used" is stated, the test risk says how it counts, the heading filter of rule 1, the lost address, the focus after a reload, the phone targets, and the description moved before the relevance rule in the deliveries. 
Second read, by the same reviewer, on the corrected version: both blocking findings corrected, the risk links, the lost address and the reload confirmed. One new blocking finding: a changed law, a removed rule or a lowered zone would be only inside a closed fold. Corrected here by the table "Where each risk is named", the rule on unknown kinds and AC-2; in the prototype, every kind of observation is now drawn and named. Also corrected: the row and the verdict of a decision say how many lines it does not explain and that no rule covers it; the merge link; the height of the next step. These last corrections were measured and looked at by the author, and will be read again with the review of delivery 1; #618 has no law or rule change, so no capture shows one.

Third read, by another Opus reviewer with the code of delivery 1: every kind has a place through the rule on unknown kinds, but kinds the engine already emits were missing from the table, and a contradicted observation too. Added above; not re-read.

## Later, in the UX pass

On the second mock-up the pilot asked, as a question and not as a request, whether the right panel is still of much use. Review of the orchestrator (2026-12-22):

- **Keep the right column**: it is where the code of a source is read. At level 1, three of its four lines (blockers, checks, rules) repeat the centre: keep there only the verdicts given, the target and the button, plus a blocker when there is one. Later, since two other streams edit this part.
- **No icon alone for checks or rules**: "No check is reported" is short, and an icon would have to be learnt.
- Ranking the risks: after the MVP, `docs/product-direction.md` §5.
