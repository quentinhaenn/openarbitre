# ST-220 · G3 product design pass

The pilot should be able to switch from Tern, Linear, Zed or Conductor to Anvil without feeling they stepped into a generated prototype. Judge it in motion, with the mouse and keyboard, on a laptop and a phone. Keep G3 recognisable as a lamp-lit reading desk in a working forge. A smaller gap above the fold alone does not meet the brief.

The pilot owns taste and final acceptance. The design lead owns the visual decisions and checks the rendered result. One mechanical coder executes the bounded changes. This continues T-3 and T-4 on isolated fixtures. The live path, gates, permissions, report data, installed server, dependencies and other agents' work stay untouched.

## Sequence and acceptance

1. **Workspace.** Give the brand, places, scope, menus and status bar one hierarchy across the application. Remove clipping and competition between navigation and controls. Keep the active place, available actions and keyboard focus obvious. Exercise More and a neighbouring screen. Respect existing themes and reduced motion.
2. **Reading.** Warm paper, quiet iron, precise brass inlays. Cinzel for small headings, Alegreya for meaning, Sans for controls, Mono for source. Use light and spacing instead of stacks of outlined cards. Keep evidence, decisions and merge state distinct. Make the first contradiction and both choices on #476 visible at 1440 × 900. Keep fixture provenance explicit. Preserve the difference between absent, empty, stale and unaddressed.
3. **Interaction.** Let the pilot open a conflicting passage from the alert. Put the cited lines first. Keep metadata within reach. Step through proofs with buttons and brackets. Escape returns focus to the trigger. Keep the decision visible beside the proof on desktop. On mobile preserve a route back and avoid covering content with a fixed dock. No real verdict or fabricated title.
4. **Reception.** Compare against workshop/06-prototypes/captures/g-forge-folio-t3-pr476.jpg and the first implementation. Exercise 1440, intermediate and 390 widths on the built app. Check #33, partial and unavailable reports, fixtures and live separation, and shared surfaces. Run TypeScript, unit and browser checks. Record gaps honestly. Return a local preview and images. Stop before deployment.

**Question for the pilot.** Would I choose to review the next change here?

## First reception · 2026-12-21

Local worktree only. The first browser run failed because the dock obscured the choices. The first implementation also wrapped the inspector arrows at 1024, pushed the conflict below the phone viewport and repeated the same decision text in three places. The revision keeps one compact progress control per decision, with disabled verdicts and consequences in the document. Open the conflict, check the last cited line, step both ways, close it and compare the old and new checks.

The normal workspace uses the lintel. The Scenarios demonstration retains the rail required by ST-203 R-46. Review and Knowledge were inspected in the offline preview. Other places share the shell and still need their own content design. The offline strip is expected on this server. Live report integration and user acceptance remain open.

Reproduce in crates/web/ui with npm run build, npm test, npm run render and node render/reading.mjs. TypeScript, unit tests (764), the shared render suite and the reading journey passed in local Chrome. Local captures are in target/design-preview. This pass does not measure live latency, Safari behaviour or assistive technology support.

## Second pass · reading continuity

T-3/T-4 follow-up from pilot review. Give the source reader room by reclaiming the list column while inspecting. Keep the decision visible and avoid repeating open excerpts. Group unanswered questions once per decision. Show one file at a time, with deletions and additions together per comparison block. Respect the supplied ranges, including context-only windows. Do not infer correspondence from similar text. Check the real two-block file, the long one-sided excerpt, the short mobile layout, and keyboard return.

The source panel takes 46% above 900 px and temporarily replaces the list column. The active excerpt only appears in the source panel. The previous fixed-width rendering failed the desktop width check. Chrome passed the revised reading journey at 1920, 1440, 1024 and 390. Decision one has three questions and decision two has one. The first file now shows 13 changed lines and three context lines instead of 71 source lines. Expanding the original windows restores all 71. Tests verify the two block boundaries, switching after expansion, and the addition-only case. This is a view of fixture excerpts, not a reconstruction of omitted changes.

## Third pass · finish

T-3/T-4. Keep the second pass reading flow. Reserve the engraved type for the brand and major waypoints. Make workspace navigation quiet and keyboard reachable. Give the page one footer with evidence progress and merge status. Keep unsupported checks explicit. Test arrow navigation and Escape in More, reduced motion and first-view geometry, then compare against pass two.

Reception. The first run failed on the two-row dock. A later visual check caught borders around both comparison columns. The added single-rule check failed before the correction and passed afterwards. The reading journey now covers More wrapping and focus return, reduced motion, and the reading and source views at four widths. The UI build, 764 unit tests and 32 shared render checks passed. The focused reading journey was rerun after final CSS cleanup. Earlier renders remain in target/design-preview/pass2. No live actions or deployment.

## Fourth pass · argument sheet

T-3/T-4, brief `target/Carbon-G3/PROMPT-CARBON.md`. Diagnosis: five horizontal bands framed a flat card, three "unknown" ledger rows held the best place, and the case against decision 1 was spread over the alert, the body, the questions, the evidence list and the check row.

The decision now reads as one argument. The contents list carries each decision and hangs its contradiction under it, with the one-gesture source button. Each decision gives before and after side by side, then reason, risk and open questions as margin notes that keep their register word and rune. Its sources follow as rows, and each row opens the reader. The reader is the only place source text appears, and the opened count comes from it alone. The verdict sits in its own well. The three unknown ledger states share one line, with their reasons one fold away. Partial and unavailable reports no longer repeat their limit under the status line. The light is a lamp glow on the iron ground and the vellum, with brass for the leaf edge, the decision marks and the active row. Cinzel is kept for waypoints.

Reception. TypeScript build, 764 unit tests, 32 shared render checks and the reading journey passed in local Chrome. The journey gained one check: a source row opens the reader in one gesture, counts as opened, and Escape returns to the row. It failed with the click disabled. The proofs store lost its unused inline-open API, and its tests were rewritten (wrong case tried: inspect not recording). Captures are in target/design-preview/carbon/before and after. Main changed #33 (ST-206 PR 3a): its analyzers now run, so the "no analyzer" state is no longer in the fixtures. No live actions, no deployment, no new dependency.

## Fifth pass · a living desk

Pilot review of the fourth pass: right direction, still too static and without a soul next to the tools it sits beside. The vellum is now the page itself, lit from above, set between the iron list and the reader, and darkening toward them. The lamp's pool stays put while the page scrolls under it. Once the title scrolls away, a running head follows the decision under the reading line. The contents mark the same decision, and so does the footer. Each source has a lozenge mark in the decision, the running head and the footer: hollow, then struck when the pilot opens it, and a click on it opens the source. The list shows how much of each pull request has been opened and which ones are contradicted. In the reader, cited lines arrive hot and cool to brass in a top-down sweep, and a step slides the proof in from its side. Keys: j and k move between decisions, o opens the next unopened source of the decision being read, and the footer shows them. The three verdicts sit side by side, each with its consequence.

Reception. The 600 ms motion guard (R-42) caught the first heat duration of 1.1 s. It is now 600 ms. Unit tests, the 32 shared render checks and the reading journey passed. The journey now covers o, j, k, the running head and the footer. It failed when o ignored opened sources. Captures are in target/design-preview/carbon/after2.

## Sixth pass · materials, lintel, guidance

Pilot review of the fifth pass: much better, more fluid. Next asks were transitions, materials and the shared shell, an identity that is clear at first sight, and a review a six-year-old could follow.

Materials. The vellum has a paper grain and the iron a finer one, both inline SVG noise with no file and no request. The lintel is blued iron with a brass seam, and the active place has a lit brass bar. Struck marks and ink buttons catch the light. Every G3 page gets the lamp and the grain, not only the review.

Guidance. The footer holds one next step in the same place every time: "Next source", with the claim it will open, until "Every source opened". With nothing selected, the review shows the emblem and one sentence. A decision reached with j or k glows briefly where the eye lands. The offline banner is now a pill in the top bar, reduced to its icon on phones (the full text stays for screen readers). The status line shows the service state as a coloured dot.

Motion. Opening and closing the reader, and switching pull requests, run in a view transition (morph.ts, no dependency). The reading column slides to its new width, the reader comes in from the right, and the list selection travels to the new row. All of this is skipped without browser support, with reduced motion, or with html.no-anim. Navigation between places keeps no view transition: R-49 clicks Work, then Roadmap, at once, and a transition applies the route one frame late. A new screen settles in with a 240 ms entrance instead.

Reception. Unit tests (764), the 32 shared render checks and the reading journey passed. R-46 failed once in a full run and passed 6 times out of 6 alone: the store briefly reads "answering" (noted in the rule itself), unrelated to this pass. The journey checks that the next step names the first unopened source. It failed when the search skipped the first source. Captures are in target/design-preview/carbon/after3.

## Seventh pass · the G3 system

Pilot review of the sixth pass: the materials were too faint, and the design system should be finished before the other screens. The pilot granted C-AR-19 (textures visible by default) and C-AR-20 (full page with the seam). Both are recorded in `.ctdd/cadre/mvp/workshop/05-design-system.md`.

The materials moved into a system layer at the top of g3.css: tokens, the lintel, primitives and the vellum. Needs you (the cockpit) was the second user. It needed one new primitive, `CardLabel`, for four hand-written card titles, and `PageHead`. Apart from that, it took the system without screen-specific CSS. Two palette breaches from earlier passes were fixed: the next step is now blue, and the heat is now gold. Every text size is at least 13 px again, except code gutters. On phones, the disabled notification bell is hidden.

Reception. A first sampling of the vellum without text gave 4.31:1 for error and 4.06:1 for success at the darkest spot. The reading column is now lit (+32 % white wash). Sampled minimums are now 11.0 for text, 5.8 for secondary, 6.6 for action, 5.2 for error and 4.9 for success at 1440, and 4.8 for success at 390. `render/contrast.mjs` decodes the screenshot with node:zlib, and the reading journey fails below 4.5:1 (it failed with the wash removed). Paint cost is not measured (C-AR-14).

## Eighth pass · forged metal

Pilot review of the seventh pass: the direction is right, the craft is not. The rivet seam looked like a CSS line with dots, the brushed iron like cheap aluminium that hurt legibility, and the vellum was good but could be better. The pilot asked for aged metal, with cracks like an old forgotten anvil.

The metal is drawn in SVG by `scripts/textures.py`, tuned in a zoomed lab before use: a forged bronze strap with domed rivets, verdigris in the hollows and hairline cracks; hammered, pitted blued iron as a soft-light overlay; a cracked lintel. The cracks are jagged, forking random walks; a first try with thresholded noise drew soft worms. The column light that showed as a band now has 240 px falloffs. A radial pool was tried and dropped: it also faded toward the top and bottom of a tall page, and the contrast check failed it (success 4.37:1).

Reception. Unit tests (764), the 32 shared render checks and the reading journey passed. The journey includes the sampled contrast of the vellum at 1440 and 390.

## Ninth pass · vellum

The pilot chose all three vellum proposals. The aligned fibres are gone; vellum.svg is a skin (clouds at two scales, translucent patches, a cool drift, rare follicles). Its first draw was a smoked marble and was halved. The margins beyond the text block now sink into warm shade. Drypoint ruling frames the text block, on trial. Unit tests, the 32 render checks and the reading journey (with the sampled contrast) passed.

## Tenth pass · halo and the other screens

The column light is now a halo: a radial pool fixed to the window over the text block, wherever the text block sits (with the list, with the reader open, on a phone). It holds the sampled 4.5:1. The system reached the other screens through its primitives. `PageHead` gained a running head (a date) and actions on its right, and nine screens use it: Settings, Knowledge, New project, Inbox, Sessions, Roadmap, Agenda, Projects and the placeholders. `Unoffered` replaces six copies of "This server does not offer …", with the text unchanged. The Work tabs take a brass bar. Story and Project keep their own composite headers for now. Unit tests (764), the 32 render checks and the reading journey passed.

## Eleventh pass · the browser report

A Claude-in-Chrome run walked the review by mouse, keyboard and window size, and visited the other screens. Fixed:
- Roadmap waited forever for the catalogue when offline. It now renders, and each of its parts says what it lacks.
- j from the top skipped decision 1. A decision reached by key now has a visible 2 px action outline and clears the running head (scroll margin 66 px).
- The next step names its decision ("Decision 2 · after") at every width. Its key hint is a keycap in letters, after a reader took the round "o" for a zero. On phones it stays at the bottom of the screen in a compact bar; the full footer stays at the end of the page.
- The reader counts sources and checks apart ("source 2 of 4", "check 1 of 1"). The Sources header and the gate already did. Check rows say open / shown like source rows. "Guarantee" no longer runs into its seal.
- The withdrawn refusal shows a readable UTC date. A report with no changed line says so, instead of "Every changed block is cited".
- The review list header offers the Work views (Review, Agents, Roadmap); they were unreachable from the review. The top bar's place name reads as a breadcrumb. Register words on vellum sit one step closer to the ink.
- Laws has a page title. Projects has an empty state, and an offline line.

Found by the extended journey: if a key moved the focus while the reader was closing, the close transition took it back. Focus now returns only when nothing else has taken it.

Not reproduced: two zero-size focusable DIVs (90 Tab presses in headless Chrome found none; likely scroll containers in the tester's Chrome, or an extension). Left to the engine: "1 untouched callers" comes from the analyzer's text. Deferred: a plain-words pass over internal names (inbox.list, plan.day.timeline, allowed_actions (B.3)).

Reception. Unit tests (764) passed, and the reading journey passed. The journey gained four checks: j from the top, the decision named by the next step, check counting, and the phone next step. The j check failed under a mutation of the fix. The 32 render checks passed three times in a row; one earlier run had the known R-46 flake.

## Twelfth pass · plain words

The pilot approved the three proposals from the browser report.
- Page titles follow the tabs: Needs you (it was Cockpit; R-49's PAGE_CASES title follows, by the pilot's decision) and Agents (it was Sessions). The queue card on Needs you reads "Waiting for you".
- No action id or story id is shown on screen any more. `Unoffered` says what is missing and why: the local service is not answering when it is offline, does not offer this yet when it is online. `UNSERVED` replaces a dozen "Not available on this server: it lacks …" reasons. The ids stay in tooltips. NotYet keeps its "Made real by ST-…" in a tooltip. The verdict gate speaks of sources and sample data, not of allowed_actions (B.3).
- For newcomers: every register word and every source role explains itself on hover (REGISTER_HINT, ROLE_HINT in reportWords.ts). A one-line "New here? How to read this page" under the title opens five sentences. It stays closed by default, so the decisions stay above the fold.

## Thirteenth pass · the second browser report

The second Claude-in-Chrome run confirmed the eleventh-pass fixes. Its two invisible tab stops came from the Proton Pass extension, not from Anvil. It tested a page loaded before the twelfth pass, so it still reported the old titles and internal names.
- The focus a close gives back was hidden under the running head. Every link, button and summary on the page now has a 66 px top and 72 px bottom scroll margin, which clears the running head and the footer.
- Escape after the last "Next source" lost the focus: the button had become "Every source opened". The close now falls back to the row shown, then to its decision.
- The running head missed a decision after a fast jump: it was driven by intersection events, which can skip an article. It now reads the articles' positions on scroll. Below the last decision, it names "Accounting and file changes".
- When the reader moves to a row out of view, the reading column centres it; a row already visible stays put.
- With the reader open, the footer keeps one line. The opened counts become screen-reader text, and the marks show them.
- A new page takes the focus on its title.

The extended journey also hung for good. The newcomer legend's example mark carried the stamp animation, and inside a closed `<details>` Chrome reports that animation finished but never settles its promise. The example marks no longer animate, and the journey's animation wait is bounded at 2 s. Unit tests (764), the 32 render checks and the reading journey passed. The journey gained the Next-source fallback, the running head below the decisions and the page-title focus. The fallback check failed under a mutation.

## Fourteenth pass · the third browser report

The third Claude-in-Chrome run, at 1409, 1024 and 407 px, found no blocker and nothing major.
- The reading column did not follow the reader to decision 2. The cause was the scroll-restore ref: a new callback on every render, which reset `.fr` to its saved position on every state change, undoing the centred row and j/k jumps. It is now a stable callback, once per pull request.
- With the reader open, the footer keeps one line and keeps its counts in words. The marks leave the footer, since the running head and the rows carry them. Below 640 px of column, the per-decision progress leaves too, and "Merge" becomes screen-reader text.
- On phones the reader keeps "Decision N", and the next-step bar is slimmer.
- Codes read as words in withdrawn refusals (change_removed reads "change removed"). "1 block is not fully explained by any decision".

Left as is: "1 untouched callers" is the analyzer's text. On phones, the status line and the tab bar are shared shell; a merge with the next-step bar is a shell decision. Unit tests (764), the 32 render checks and the reading journey passed. The new follow check, and the running-head check, failed with the unstable ref put back.
