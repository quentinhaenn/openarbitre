# ST-203 — MVP C.1: Foundations and the G shell (full cycle)

Phase 1 (story). Unit C.1 of stream C ([breakdown](../../cadre/mvp/workshop/07-breakdown.md), [execution graph](../../cadre/mvp/execution.md)). Branch `story/st-203-g-foundations-shell`. Size L, zone `Gen` (UI). Full cycle as framed (see "Split option"). Wave 0: the plan awaits the pilot's batch validation, plus the fonts stop.

## Need

Every screen of the MVP (C.2 to C.6) must be drawn in one identity, direction G, treatment G3 by default with G1 and G2 as its dark and light variants. Today the UI has bordered cards, one sans at one size, a floating chat bubble and a flat page list. C.1 builds the identity and the shell once (tokens, type, glyphs, registers, hallmarks, materials, the object frame with its four layers, the four places), so C.2 to C.6 only fill places and frames. Scenarios S1 to S5 (`../../cadre/mvp/scenarios/`) all walk through this shell: a place list, an object opened in a frame, a layer bar, a status line, an agent panel anchored to the frame.

## Scope in

1. **Tokens and roles** (C-AR-1, C-AR-2, C-AR-12): `--rule`, `--rule-engraved`, `--hallmark`, `--diff-old/new`, material tokens (`--bronze`, `--gold`, `--inlay`, `--stone`, `--verdigris` as material only, `--lintel`, terminal ground). Frames get the full edge; lists, bands and side panels get hairlines. Light, Tokyo, Dracula, Solarized stay selectable with the new roles mapped and contrast-tested only.
2. **Treatments as themes** (C-AR-18): G3 (default), G1 (dark), G2 (light), through `data-theme`; G3's leaf `#ECE5D9` 860 px at most, inset `#F4EFE6`, leaf rule `#D5CDC0`.
3. **Fonts** (C-AR-4): Cinzel 500, Alegreya, Alegreya Sans (and SC), JetBrains Mono, woff2, vendored with `OFL.txt`, `@font-face` with `font-display: swap`, type scale `.t-hero/.t-title/.t-lead/.t-meta/.t-fine`, type floor 13 px (code gutters 12 px).
4. **Glyphs** (C-AR-13, P-1): runes for states and registers, always with their word; hallmarks (struck, unstruck, broken, tarnished); place constellations; inline SVG, 16 px grid.
5. **Pure modules**: `registers.ts` (B basis to register and words), `hallmark.ts` (verdict result to hallmark and words), `frame.ts` (layers, layer memory, "show in source" return); `route.ts` carries place, layer and selection.
6. **Components**: statement (register mark and source link), hallmark, object frame (title, status, actions, layer bar), reduced `Card`/`Badge` in `ui.tsx`.
7. **Motion catalogue** with a still equivalent for each of the seven moments of `05-design-system.md`; nothing loops; off under `prefers-reduced-motion` and `html.no-anim`.
8. **Shell**: places Needs you, Work, Laws, Knowledge and a More menu (settings, inbox, scenarios); list, frame, Inspect panel, status line; at 390 px list or frame with a five-entry bottom bar; the agent panel anchored to the frame (the floating bubble removed); duplicate navigation removed. Existing screens stay reachable (under More or inside their place) until C.2 to C.6 replace them.
9. **A labelled UI fixture** (one decision with the four layers, one unknown, one stale output) to drive the frame, marked as a fixture in the interface.

Zones touched (all `Gen`): `crates/web/ui/src/{index.css,theme.ts,ui.tsx,route.ts,App.tsx,registers.ts,hallmark.ts,frame.ts}`, `screens/AgentPanel.tsx`, a new `screens/Frame.tsx` and a fixture module, `crates/web/ui/public/fonts/`, and `docs/brand/palette.css` and `palette.md` (the amendments, see Dependencies). No Rust, no `docs/contract/`, no authorization, presence or executor code. `zones.toml` comes with the plan.

## Acceptance criteria

Each is a unit test (`node --test`) unless marked *render* (scripted headless Chrome over DevTools, no npm dependency, asserting text and state, C-AR-17).

1. **AC-1 (RC-F3)** Each B basis maps to exactly one register (fact, intent, reading, unknown); the word is always returned with the glyph; an unknown basis maps to `unknown`, never to `fact`.
2. **AC-2 (RC-F3, RC-V2)** Each verdict result maps to a hallmark and a word; `vacuous`, `none`, `not_run`, `unknown` and `stale` never produce the "struck" (success) hallmark; `fail`, `violated`, `failed` produce "broken".
3. **AC-3 (RC-F2)** Route round-trip: `parseRoute(hashOf(r))` is the identity for place, layer (1 to 4), selection and project; an unknown layer falls back to layer 1; old hashes (`cockpit`, `review`, ...) still parse.
4. **AC-4 (RC-F1, RC-F2, exit)** *render*: the fixture decision opens in the frame with title, status, actions and the layer bar; at each of the four layers the URL holds the layer and the selection; Back returns to the previous layer and scroll position.
5. **AC-5 (RC-F4)** *render*: the fixture's unknowns and open questions show at layer 1.
6. **AC-6 (RC-F5)** *render*: "Show in source" from a statement opens layer 4 at the range; Back restores the previous layer and scroll.
7. **AC-7 (RC-F6, RC-F7)** `frame.ts` returns, for any output shown, its age and revision; a stale output returns the words "stale" plus the refresh action; "Raised by" and "Result from" are separate fields.
8. **AC-8 (RC-V1, exit)** Contrast test extended from `theme.test.ts` to G1, G2 and G3 and to every new role pair: 4.5:1 for text roles, 3:1 for hallmark rims and focus rings; G3's leaf text and inset pairs included. Written before the `palette.css` amendment; the amendment lands only when green.
9. **AC-9 (RC-V2, exit)** Each of the seven motion moments has a still equivalent in words; *render* with `prefers-reduced-motion` and with `html.no-anim`: no running animation or transition, and each still equivalent is on screen; no `infinite` animation anywhere in the CSS.
10. **AC-10 (RC-V3)** *render*: places, layers and frame actions are reachable by keyboard with a visible focus; a polite live region announces a new ask or a finished verification.
11. **AC-11 (RC-V4, exit)** *render* at 390 px: one column, no horizontal scroll outside code, a bottom bar of five entries (Needs you, Work, Laws, Knowledge, More), list or frame, the fixture decision readable with its layers.
12. **AC-12 (RC-V5)** Grep guard over the new files and folders: no palette name (zinc, amber, ...) and no hex value in a component; hex values live in the CSS token layer only.
13. **AC-13 (shell)** The four places and More are present at 1440 px; the floating bubble is gone and the agent panel opens anchored to the frame; no duplicate navigation; every old screen is still reachable.
14. **AC-14 (exit)** Screenshots at 1440 and 390 px of the shell and the frame in G3, G1 and G2 (six at least) in the PR; the fonts PR section lists licence, files and sizes.

## Not in C.1

- Needs you, Work, Review, Laws and Knowledge content (C.2 to C.6): the places host the existing screens or an honest "not yet" until then; no `needs.ts`, `work.ts`, `docs.ts`, no CodeMirror, no excerpt renderer, no Bench.
- Any wiring to A's or B's contracts (`law.status` v2, `review_summary`, session lifecycle, `diff.excerpt`); no new engine action; no Rust.
- `pilotWrites.ts` (created by C.2, first pilot write); measurement events (C.3); ornament levels 2 and 3 (textures, knots): G's default is no texture, and the switch can wait for the polish pass (C-AR-14).
- The optional 30-minute session (P-6, C-AR-3).

## Dependencies

- **Decided:** P-1 (runes, always with a word); P-5 (new palette values as a `palette.css` amendment after the contrast tests: verdigris `#4A7068` material only, stones `#ECE5D9`, `#DDD3C3`, `#102032`, `#0A1622`, plate bronzes `#5B4426`, `#3A2B17`, `#2C2112`, terminal `#08121D`, leaf `#F4EFE6`, `#D5CDC0`); C-AR-1, 2, 4, 12, 13, 18.
- Start after: wave 0 plan validation and the **fonts amendment** (execution graph). Nothing from A or B. Needs no engine; `kg.*` and the other existing reads are untouched.
- Blocks: C.2, C.3, C.4, C.5 (fixtures), C.6 from T-2 on. C.4's CodeMirror spike (ST-205) is independent.

## Integrator note

`App.tsx`, `route.ts` and (later) `pilotWrites.ts` belong to the stream C lead (README, "Integrators of shared files"). C.1 is that lead's own change, so it edits them directly; A's S-A1 change to `Story.tsx`/`progress.ts` (`rev`) must reach C through this integrator, and C.2 to C.6 hand route changes to it rather than editing in parallel. C.1 merges first on `index.css`, `theme.ts` and `ui.tsx`; later stories add to them after rebasing.

## Split option C.1a / C.1b

07 offers C.1a (tokens, fonts, glyphs, components) and C.1b (shell and frame). Observed: both halves edit `index.css`, `theme.ts` and `ui.tsx` (today `App.tsx` 428 lines, `ui.tsx` 301, `index.css` 98, `AgentPanel.tsx` 235), so parallel work would collide; C.1b needs C.1a's tokens, runes and components, so they are strictly serial. C.2 to C.6 need the frame, so C.1a alone unblocks nothing but C.4's and C.6's pure work. The two mandatory stops (vendored fonts, palette amendment) all sit in C.1a, and the navigation change in C.1b: separate PRs keep each stop reviewable on its own. A single PR would carry about a dozen new files, the font binaries, the CSS layer and the shell: too large for the targeted review `AGENTS.md` asks for.

**Recommendation: one story (ST-203, full cycle, one plan, one devil's advocate), two PRs, C.1a then C.1b.** No second story id and no change of cycle (07 sizes both halves M and light; a real split into two light stories is a scope change of the framed unit and so the pilot's call, not ours). C.1a's merge is the bar for C.2 to C.6 only through C.1b; nothing downstream starts earlier by splitting stories, so the gain is review size, not schedule.

## Flags (mandatory stops, not decided here)

1. **Vendored assets**: 10 font files, 232 KB, OFL (stop 2). Already a "Pilot stop" in the graph for C.1; lands in C.1a's PR.
2. **Palette amendment** to the frozen `docs/brand/palette.css` / `palette.md` (new hues and C-AR-1's rule change on card edges): decided by P-5, but applied only after green contrast tests; confirm at the plan batch that this is not a "contract row" change.
3. **Existing font preference** (`theme.ts` `FONTS`: Inter, JetBrains Mono, IBM Plex, System; `data-font`, Settings page): with vendored faces the picker either disappears or keeps overriding G's type roles. Removing a user setting is a scope question for the pilot (see Q-1).
4. **Navigation (direction G)**: mapping old pages to the four places (see Q-2) and removing the floating bubble change the navigation; confirm it matches G before the shell task.
5. **Render checks**: C-AR-17's scripted headless-Chrome runner does not exist in `scripts/`; building it is new tooling (no npm dependency, but a new script and a Chrome requirement on the machine). Confirm it is in C.1's scope (Q-3).

## Open questions

- **Q-1** Keep the font picker (as Inter/Plex overrides of the UI role only) or drop it? Recommended: drop it, G's roles are the identity; the setting is easy to restore.
- **Q-2** Old page to place mapping during the transition: Needs you = Cockpit; Work = Agents, Review, Roadmap (tabs); Laws = Laws; Knowledge = Knowledge; More = Settings, Inbox, Agenda, Projects, Terminals. Recommended as stated; each moves to its real place in C.2 to C.6.
- **Q-3** Where the render-check runner lives and whether the CI-off local checks run it (`make ui`?), or it stays a manual script whose output is the PR evidence.
- **Q-4** The UI fixture: a small `frameFixture.ts`, labelled "fixture" in the interface, to be deleted when C.3 draws real decisions. Confirm it is not shared with the A/B fixtures (F-ATLAS), which C.3 consumes later.
- **Q-5** Contrast for G3's leaf and inset pairs when verdigris is "material only": confirm no text is ever set in verdigris (the framing says never), so the test needs no pair for it.
