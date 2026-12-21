# C · Framing 5 — Identity, design system and libraries

[Information architecture](04-information-architecture.md) · The palette frozen on 2026-12-12 ([palette.md](../../../../docs/brand/palette.md), [palette.css](../../../../docs/brand/palette.css)) is respected. Any change to it is listed as an arbitration (C-AR-x) and never applied silently.

## The reference: direction G (consolidated 2026-12-19)

The pilot chose **G, "the forge holds the book"**, as the only direction; A to F stay in git history (`00c61900`). Where a section below (written in rounds 1–3) conflicts with G, **G wins**: constellations as place marks, knots and vines, and ornament level 2 on reading places are superseded.

- **Two materials, one per job.** *Iron* is what the pilot operates: rails, lists, instruments, checks, the Bench, terminals, the verdict bar, the merge line. Flat, dense, Alegreya Sans and JetBrains Mono with tabular figures, hairline rules, no ornament. *Vellum* is what the pilot reads and judges: a decision, a law in words, a plan, a document. Alegreya at a 64–72 character measure, a Cinzel running head, numbered margin notes, generous leading.
- **The seam is the signature.** Where vellum meets iron: a 1 px bronze rule with rivet dots on the leaf's top edge. With the struck runes and the leaf, it is the only ornament.
- **Treatments** (themes): **G3 Lamp-lit desk, the reference**: forge chrome one step dimmer, the central document a toned parchment leaf (`#ECE5D9`, never pure white), 860 px at most; **G1 Night forge**: dark everywhere, vellum recognised by its composition; **G2 Day ledger**: light everywhere, instruments on a stone band.
- **Sobriety for eight hours a day.** Type floor 13 px (code gutters 12 px); context never repeated across columns; no initials; no texture by default; plain place labels.
- **Polish is not settled here.** Materials, grounds, textures, ornaments and motion in the prototype set the direction, not the final quality: they are refined during implementation and the final polish (C-AR-14).

## Idea: the assay office

A forge makes the object, a library keeps its memory, and an **assay office** certifies it: it tests the metal and strikes a **hallmark** on the piece. The hallmark is small and precise. It says who made the piece, what standard it meets, which office tested it, and when. That is exactly what Anvil must say about a decision or a rule: who stated it, what holds, which engine checked it, on which revision, and what was not tested.

This gives Anvil an iconography that is its own and that **carries information**, which avoids medieval decoration for its own sake:

- **Forge (Forge theme):** blued steel and patinated metal (navy and cool greys), engraved geometry (hairline double rules, chamfered corners on frames that matter), a very discreet warm light (bronze and gold as material only: the mark, the hallmark rim, the active entry).
- **Library (Parchment theme):** ivory, ink and bronze; fine elven linework (single hairlines, a running head, folio numbers); an editorial reading face; marginal notes for evidence.
- **Instrument:** both themes share the precision layer: tabular figures, aligned columns, exact revisions, keyboard-first.

**Round 2 (pilot feedback, 2026-12-19).** The first three prototypes read as generic. The pilot asked for the ancient-forge and high-fantasy inspiration he put in the logo: runes for symbols, and old stone or patinated, cracked metal on a few elements. The logo gives the material: a bronze anvil with verdigris patina and gold inlay, elven vines, Celtic interlace in the A, constellation node graphs, cracks, chiselled Roman capitals, navy and ivory. The kit now draws from it, at a level the pilot chooses per screen (ornament levels below). The hallmark idea stays: a seal is still a struck stamp that carries information.

## What the identity replaces

| Today | Becomes | Why |
|---|---|---|
| Every block is a bordered card with a shadow | Structure by **rules and alignment**. A frame only for an object you act on (the open decision, the editor). | A frame must mean "this is the thing". 88 equal cards say nothing. |
| Badges for state, kind, scope and count | **Words with a glyph** inline. Hallmarks for guarantees. Counts in band headers. | One shape per meaning |
| One sans at one size | **Three roles:** UI sans, reading serif, code mono | Reading quality for documents and decisions |
| No motion | A short **catalogue of meaningful moments**, each with a still equivalent | Identity through behaviour, not decoration |
| Floating chat bubble | The agent panel is anchored to the object frame | It is part of the work, not a support widget |

**C-AR-1 (palette rule).** `palette.md` says "Cards have a full edge (bronze on light, gold on dark) and a tinted shadow". Proposal: keep the rule for **frames** (the open object, dialogs, the editor) and drop it for lists, bands and side panels, which use hairline rules instead. Colour values are unchanged.

## Tokens

Colour roles stay those of `palette.css`. The round-1 additions below are **roles built on existing values**. Round 2 adds new values, listed under *Material tokens* and arbitrated in C-AR-12:

| New role | Parchment | Forge | Use |
|---|---|---|---|
| `--rule` | `--border` `#E2DBD2` | `--border` `#2A3D55` | Hairlines between rows and bands |
| `--rule-engraved` | double hairline `--border` + `--surface` 1 px offset | double hairline `#2A3D55` + `#0D1B2A` | Section dividers ("engraved") |
| `--hallmark` | `--card-edge` `#8C6D3F` (bronze, 4.5:1 on `--bg`) | `--card-edge` `#D4AF6A` | Rim of a struck hallmark. A graphic, never a button, never text on light. |
| `--context-ink` | `--text-secondary` | `--text-secondary` | Unchanged context lines in excerpts |
| `--diff-old` / `--diff-new` | `--error` / `--success` at 8 % on `--surface`, plus `−`/`+` in the gutter | same at 14 % | Removed and added lines. The sign carries the meaning, not the tint. |

Status colours keep R-UI-3: amber and red only for what waits for the pilot, green for success only. Unknown, reading and not-run are **never** green or amber: they use ink and shape.

**Material tokens (round 2).** `--bronze` and `--bronze-ink` (the mark and declarations), `--gold` and `--inlay` (gold rims and inlaid rules, never text on light, never a button), `--stone`, and **`--verdigris`** with `--verdigris-ink` (the logo's patina `#4A7068`, used for `.law` clauses, the grace band of the Bench and "may move" load). Verdigris is a **new hue** outside the frozen palette (**C-AR-12**, decided: material only). It is 3.15:1 on the Forge background, too low for text, so it is never text: rules, edges, the Bench's grace band. Clause keywords use `--text-secondary`.

**Every value the kit adds to `palette.css`** (C-AR-12 lists them for the pilot): verdigris `#4A7068`; stone `#ECE5D9`, `#DDD3C3` (Parchment) and `#102032`, `#0A1622` (Forge); the plate bronzes `#5B4426`, `#3A2B17`, `#2C2112`; `#08121D` (terminal ground). A theme-aware `--lintel` role replaces hard-coded browns, so a plate stays readable in Parchment. The Forge `--sidebar` follows the frozen `#0D1B2A`.

**C-AR-2 (themes).** The four generic themes (Light, Tokyo, Dracula, Solarized) need the new roles to stay supported. Proposal: map the roles from their existing values and keep them selectable, but design and test only Parchment and Forge, with a contrast test extended to both (`theme.test.ts`).

## Typography

| Role | Face (SIL OFL, vendored) | Size | Where |
|---|---|---|---|
| Display, running heads, carved text | **Cinzel** 500: Roman capitals, the logo's lettering | 11.5–13 px caps letter-spaced 0.12–0.2 em; 19 px on the brand plate | Brand plate, place names (*The Anvil*, *The Rack*), section heads, rule ids |
| Reading | **Alegreya** 400, 400 italic, 500: a calligraphic book face | Hero 30, title 21, lead 17, body 15.5–16.5, line height 1.45–1.55 | Titles, gists, decisions, rules in words, chat |
| UI | **Alegreya Sans** 400, 400 italic, 500, and **Alegreya Sans SC** 500 for small caps | Meta 13.5, fine 12.5, controls 14 | Rows, buttons, labels, metadata |
| Code | **JetBrains Mono** 400 and italic (named in the UI's CSS today, but not vendored: no `@font-face` in `crates/web/ui`) | 12.5–13 | `.law`, excerpts, terminals, revisions |

The four families weigh **232 KB** of woff2 for 10 files, with `OFL.txt` beside them (`06-prototypes/fonts/`); Cinzel 700 was dropped (unused). Text is not bold (palette rule); 500 is a medium weight used for the hero, buttons and Cinzel heads, never 700. Cinzel below 12 px is out of its design range: running heads stay at 11.5 px minimum, and the pillar labels use Alegreya Sans.

**Hierarchy.** The first round had none: every line was 13–15 px. The kit sets six steps, used the same way on every screen: `.t-hero` 30 px (the one object in focus), `.t-title` 21 px (a section's object), `.t-lead` 17 px (the sentence that says why), body 15 px, `.t-meta` 13.5 px secondary ink, `.t-fine` 12.5 px. Place and section heads are Cinzel caps (`.runhead`), not bold. One hero per screen.

**C-AR-4 (fonts), revised.** Four families instead of two, 248 KB. They are bundled files, not npm dependencies; the PR that adopts them lists licence, files and size.

## Glyphs (drawn for Anvil, inline SVG, 16 px grid, 1.5 px stroke)

Round 1 table first; the round-2 runes and constellations follow it and replace the register marks and state icons.

| Glyph | Meaning | Note |
|---|---|---|
| Bell | Needs you (kept from `palette.md`) | Ask rows of the band "Yours" |
| Cross / check / circle | Failure / success / idle (kept) | |
| **Hallmark, struck** | A guarantee holds: rounded cartouche, bronze or gold rim, with the engine letter (L law, T test, I invariant, P proof later) | Always with the word and scope: "L · pass · 14 act." |
| **Hallmark, unstruck** | Never exercised (`vacuous`, `none`, `not_run`): dashed rim, empty | "unstruck" |
| **Hallmark, broken** | Failed (`fail`, `violated`, `failed`): rim with a cross notch | error colour |
| **Hallmark, tarnished** | Stale or drift: rim with a tilde, ink only | "stale: law changed" |
| Square ▪ | Fact (observed, ran) | Round 1; round 2 draws registers as runes (below) |
| Quill | Intent (declared, confirmed) | |
| Brackets ⟨ ⟩ | Reading (Anvil infers) | Italic text |
| Hollow diamond ◇ | Unknown | |
| Lens | Review | Ask kind |
| Key | Unblock | Ask kind |
| Return arrow | Recheck | Ask kind |
| Scale | Decide | Ask kind |
| The Anvil mark | Identity, empty states, About | Already in `docs/brand` |

### Round 2: runes for states, constellations for places

States and registers are drawn as **runes** (12×16 grid, 1.5 px stroke), always followed by their word. Most are Elder Futhark forms chosen for a meaning close to the state; four are drawn for Anvil. Runes **with a far-right history are excluded**: Othala, Algiz (life rune), Sowilo (double sig), Tiwaz and the Hagal variants. Tiwaz would have suited "pass"; Dagaz takes its place.

| State | Rune | Why this rune |
|---|---|---|
| needs you | Naudiz ᚾ | "need" |
| blocked | Thurisaz ᚦ | the thorn |
| waiting on another | Ehwaz ᛖ | the pair, two who move together |
| running | Raidō ᚱ | the ride |
| idle, skipped, suspended | Isa ᛁ | ice, still |
| draft | *Anvil: open frame* | not yet closed |
| open | Ingwaz ᛜ | the seed |
| queued, pending | *Anvil: hourglass* | waits its turn. Jēra was dropped: drawn at 12 px it read as Sowilo |
| merged | Uruz ᚢ | made one, strength |
| closed | *Anvil: capped stave* | sealed |
| pass, holds | Dagaz ᛞ | day, it holds |
| fail, conflict | Gebo form ✕ | the frozen cross; Gebo's X shape, no rune meaning intended |
| stale | *Anvil: bent stave* | has drifted |
| Register: fact | *Anvil: struck block* | observed |
| Register: intent | Ansuz ᚨ | the word, declared |
| Register: reading | Kenaz ᚲ | the torch: Anvil reads |
| Register: unknown | Perthrō ᛈ | the unknown |
| a human | Mannaz ᛗ | |

**Checked in greyscale after the devil's-advocate review**: every state has its own silhouette at 12 px. Two loaded shapes were caught and removed: Jēra drawn small reads as Sowilo, and a stave crossed by an X is the Armanen Hagal. Fail and conflict are neutral ink unless they wait for the pilot. The prototypes have a switch (`?glyphs=icons`) that puts the frozen bell, cross, check and circle in place of the state runes, so the pilot can compare (C-AR-13). Registers and seals keep their runes in both modes.

Tones keep the palette rule: amber and red only for what waits for the pilot (need, blocked, stale; a broken guarantee on the pilot's own law), green for pass and merged only, blue for the live state (running, open), ink for the rest, including an agent's failed check.

**Places** are drawn as small **constellations** (a path with star nodes, after the logo's node graphs): Watch, Review, Pull requests, Laws, Knowledge, Agenda, Terminals, Chat, Ask, Agents, Settings. The UI glyphs (bell, lens, key, recheck, scale, chevrons, close) stay line icons; **C-AR-13** asks whether runes replace check, cross and bell everywhere or in the new modules only.

Lucide stays for generic UI (chevrons, close, search). Anvil's own glyphs are reserved for meaning.

## Ornament levels and materials

Round 1 had no texture. Round 2 adds them, **behind a switch**: `html[data-orn]` with four levels, chosen by the pilot (a setting, and per direction in the prototypes).

| Level | What appears |
|---|---|
| 0 · none | Rules and words only. Plates and stone fall back to flat surfaces. |
| 1 · inlaid | Inlaid hairline rules, Cinzel running heads, flat bronze on the brand |
| 2 · plates and knots | Flat bronze plates (brand, a frame head), knot corners on the object in focus, vine dividers between chapters |
| 3 · textures and cracks | The only level with texture: patina on plates and seals, stone and vellum grain on rails and the object in focus, cracks on the brand plate and on a broken seal |

Materials are **SVG `feTurbulence` textures as data URIs** in `kit.css`: grain, mottle (patina), stone (soft-light on Forge), vellum and fibre (Parchment), crack. No image file, about 2 KB in all, no network.

| Surface | Default level | Allowed |
|---|---|---|
| Needs you, Review | 1–2 | Knot corners on the one object in focus; seals; nothing on lists (superseded by G: no knots) |
| Laws, Knowledge, documents | 2 | Vines between sections, runestone shape for rules, vellum leaf |
| Law source editor, terminals, chat | 0 | Code and text first. Seals in the gutter only. |
| Brand plate, empty states, About | 3 | The cracked plate, the emblem |

Rule kept from round 1: **a texture never sits under body text below 4.5:1**, and nothing ornamental on a control. The contrast test on flat tokens (`theme.test.ts`) cannot see a texture, so text over a texture is checked by sampling the rendered page (C-AR-17), or texture is kept out from under text. Texture costs paint time, so level 3 is measured on the Mac before it becomes a default (**C-AR-14**).

### `.law` highlighting v2

The first highlighter coloured every token and read as noise. The v2 rules, in `kit.css` and `KIT.lawBlock`:

- **Declarations** (`\rule`, `\law`, `\term`…) in bronze; **clauses** (`\when`, `\then`, `\unless`…) in verdigris, in an aligned lead column so every rule reads as a column of keywords and a column of prose.
- **Logic and backslashes dimmed**: `and`, `or`, `not` and the `\` are punctuation, not content.
- **Rule ids** as a small Cinzel chip; **titles** in Alegreya italic, as prose; literals in italic; comments in serif italic.
- An **inlaid bracket** in the gutter spans each rule's lines; the rule's **seal** sits at its first line (stamp only, the word is in the rule list).
- **Diagnostics** as a wavy underline on the exact range plus a note row under the line, never colour alone.
- **The same rendering when editing (consolidation, RC-L11).** The pilot named this colouring the visual reference. Reading and editing use one component, read-only or editable: the colouring, type, gutter with line numbers and rule ids, diagnostics and guarantee marks do not change when the pilot starts typing. Diagnostics computed on an older text turn "stale until checked" rather than vanish. In the product this is one CodeMirror instance with a `.law` mode (C-AR-5a, after its spike); the prototype imitates it with a transparent text area over the highlighted text.

## Motion: the catalogue

Every moment is **once**, under 400 ms, never looping, and triggered by a real event. Each has a still equivalent that carries the same information in words. With `prefers-reduced-motion` or the in-app "no animation" setting (`html.no-anim`, already there), only the still version shows.

| Event | Motion | Still equivalent |
|---|---|---|
| New revision of a decision or rule | **Quench**: the revision tag glows warm (`--hallmark`) and cools to ink over 600 ms | "new · 2 min ago" beside the revision |
| Verification finished, pass | **Strike**: the hallmark scales from 1.15 to 1 with a 1 px settle | Hallmark plus "verified 12:04 at f52a…" |
| Verification finished, fail | No celebration. The broken hallmark appears at once and the row moves to "Yours" | Same |
| Dependency unblocked | **Illuminated link**: the line joining the two rows draws once in `--action` | "unblocked by AT-11 (12:03)" |
| New ask in "Yours" | The row slides in from the band above (150 ms), with a 1 px bronze underline that fades | "new" word for 10 minutes |
| Agent active | **No animation.** A static "working" rune and a time since the last event that updates each minute. Direction D shows recency as a static ember glow that cools with the minutes. | Same. Constant motion is banned. |
| Phase transition | **Turning leaf**: the phase name crossfades | Phase name plus "since 11:40" |

Accessibility: WCAG 2.2 SC 2.3.3 (animation from interactions can be disabled), 2.2.2 (nothing moves for more than 5 s), focus always visible (`:focus-visible` outline exists), keyboard for every action, `aria-live="polite"` for new asks and finished verifications, contrast 4.5:1 for text and 3:1 for hallmark rims in both signature themes.

## Components

| Component | Status | Notes |
|---|---|---|
| Object frame (title, status, actions, layer bar, scroll memory) | New | Core of C3 |
| Ask row (kind glyph, verb, reason, owner, age, verbs, inline expansion) | New, replaces Cockpit rows | |
| Statement (text with register mark and source link) | New | Used by gist, grounds, Bench rows |
| Hallmark (kind, result, scope, revision, rests-on popover) | New | Replaces `VerdictBadge` |
| Excerpt (two sides, context expanders, gutter signs, range header, "open full file") | New | Rendering library question below |
| Bench table (axis, rows, current versus proposed, provenance) | New | Pure logic in `.ts` |
| Report header (status words, accounting, comparison) | New | |
| Review frame of six notions (alert, decision, evidence, unexplained changes, verdict, merge line) | New | Same for every PR (RC-R13) |
| Generic decision renderer | New | Draws only what B gives, each part in its register; specialised views only with data and provenance (RC-R15) |
| Outstanding refusal row | New | "Refused by you · r3 · still owed", independent of the report (RC-R14) |
| Knowledge place (Documents, Decisions, Diagrams, Graph), diagram image or labelled source | New | Reuses `Knowledge.tsx` reads (RC-K); no diagram renderer (XR-10) |
| Gate panel | Rework of the Merge section | |
| Document reader (outline, tables, links, source toggle) | Extends `markdown.ts` | |
| Law reader and editor, one component (three panes) | New | CodeMirror if approved; same rendering in both modes |
| `Modal`, `Sheet`, `MoreMenu`, `ConfirmButton`, `Loading`, `ModuleOff`, `NotYet` | Keep | |
| `Card`, `Badge`, `LevelBadge` | Reduce | Kept for settings-like pages |

## Libraries

No dependency is approved by this framing. Each adoption below is a **foundation amendment** (CONTRIBUTING, ST-45 guard rails: lockfile, exact versions, no install scripts, each one justified in its PR). The facts below were checked on 2026-12-19 from the npm registry, bundlephobia and the official READMEs. Sizes are min+gzip as bundled by bundlephobia; tree-shaken sizes are estimates.

| Candidate | Version · licence | Runtime deps | Size | Fit | Recommendation |
|---|---|---|---|---|---|
| **CodeMirror 6** (`@codemirror/state, view, language, lint, merge`, `@lezer/highlight`) | 6.x (view 6.44.3, 2026-12-10) · MIT | 1–7 tiny each | ~120–150 kB for the set (estimate) | Custom `.law` mode (`StreamLanguage`, a few dozen lines), range diagnostics (`lint`), read-only mode, merge view (`@codemirror/merge`), keyboard and screen-reader support stated in the docs | **Adopt for the law editor** (C-AR-5a). Write the React wrapper (~30 lines) and go-to-definition ourselves. Load it lazily, only on the editor route. |
| Lezer highlighting for read-only excerpts (`highlightTree`) | comes with CodeMirror · MIT | 1 | ~9 kB + parsers (`@lezer/rust`, about 5–20 kB) | Tokens become React spans, so no HTML string (R-UI-8 holds) | **Adopt with CodeMirror** for excerpts and Markdown code blocks |
| **Base UI** (`@base-ui/react`, the old `@base-ui-components/react` is stuck at an RC) | 1.9.0 on npm (1.10.0 announced 2026-12-18) · MIT | 5 | ~20–40 kB for tabs, popover, tooltip, collapsible (estimate) | Unstyled, WAI-ARIA keyboard and focus, Tailwind v4 examples, styling through `data-*` | **Defer.** Native `<dialog>`, `<details>` and our `MoreMenu` cover the MVP. Reconsider if C3 needs a combobox or menubar. `date-fns` peers to check. |
| **@pierre/diffs** (diffs.com) | 1.7.3 · Apache-2.0 | 8, plus Shiki | 177 kB main chunk + 56–253 kB chunks | Split and stacked, annotations, accept/reject hooks; but shadow DOM, Shiki HTML output, WASM by default with a fallback, workers, and a young API | **Do not adopt for the MVP.** Excerpts are small and need our own layout (two sides, context expanders, register marks). Build them on Lezer. Re-evaluate for the full-diff view after the study. |
| **@pierre/trees** | 1.4.0 · Apache-2.0 | 3, including a pinned **Preact beta** | 86.5 kB | Virtualized trees, shadow DOM, no accessibility statement found | **Reject.** The MVP has no file tree that needs virtualization. |
| Shiki | 4.6.1 · MIT | 8 | 73 kB + lazy grammars | HTML output (HAST) | **Reject.** Lezer covers our needs and emits no HTML. |
| Markdown: in-house `markdown.ts` vs `marked` (18.4.2, MIT, **0 deps**, 18 kB, `lexer()` token tree) vs mdast (≈30 transitive packages) | | | | Tables, links, emphasis, inline code, blockquote are missing today | **Extend `markdown.ts` first** (tables, links, inline marks: a bounded parser for our own documents). If it grows past ~250 lines or fails on real `.ctdd` files, adopt `marked` with its lexer only (C-AR-5b). |
| Existing: React 19, Tailwind 4, Lucide, xterm | — | — | — | — | Keep |

Not verified, and to settle in a spike before C4: real tree-shaken sizes in a Vite build, CodeMirror screen-reader behaviour on long files with VoiceOver, and the CSP compatibility of everything we load (the UI sets a CSP for xterm styles, see `xtermCsp.ts`).

## Amendments of 2026-12-21 (ST-220, granted by the pilot)

These amendments supersede the lines of direction G they name. The review pass that led to them is recorded in `.ctdd/stories/ST-220/05-design-pass.md`.

- **C-AR-19 · Textures are visible by default in G3.** This supersedes "no texture by default". Vellum carries grain, fibre and mottle, iron is brushed, and every texture is SVG noise as a data URI. `html[data-orn="0"]` lays every surface flat; no Settings control sets it yet. Text over a texture is held at 4.5:1 by sampling the rendered page (C-AR-17). The lamp lights the reading column more brightly than the margins, so the texture stays at full strength where no text sits. `render/reading.mjs` hides the text, samples the darkest 3×3 area of the vellum at 1440 and 390, and fails below 4.5:1 for the five inks (text, secondary, action, error, success). The paint cost of the textures (C-AR-14) has not been measured on the Mac yet.
- **C-AR-20 · The review's vellum is a full page, with the seam on its iron edges.** This supersedes the 860 px leaf for the review. The vellum fills the column between the iron list and the reader, the reading measure is 880 px, and the page darkens toward the iron. The seam is a 1 px bronze rule with rivets on the page's top and left edges. The lamp's pool is fixed to the viewport, so the page scrolls under it.

**The G3 system in code** (`crates/web/ui/src/g3.css`, first section; React primitives in `ui.tsx`):

- **Material tokens:** `--tx-grain`, `--tx-fibre` and `--tx-mottle` for vellum; `--tx-iron` and `--tx-brush` for iron; `--rivet` and `--metal` for brass; `--iron-plate` and `--iron-rail` for surfaces.
- **Primitives:** `Card` (`data-card`) is an iron plate. `CardHead` and `CardLabel` (`data-card-label`) set a Cinzel running head. `PageHead` (`data-page-head`) sets an Alegreya title over a gold Cinzel running head. Primary buttons are ink plates. The lintel is blued, brushed iron with a brass seam, and its brand is struck metal.
- **Page primitives (2026-12-21):** `PageHead` takes `kicker` (a running head such as a date), `sub` (one line of context) and `right` (actions). Its title carries a short metal inlay. `Unoffered` is the one honest line for a feature the server does not serve. The Work tabs carry a brass bar.
- **Patterns, from the review, ready for a second user:**
  - a running head that follows the item being read;
  - lozenge proof marks, hollow until struck;
  - one next step, in blue because it is clickable, always in the same place;
  - key hints, hidden on touch screens.
- **Motion:**
  - `morph.ts` runs view transitions for panels that change layout. It is never used for navigation between places, because R-49 clicks twice in a row.
  - Cited lines arrive hot, in gold, and cool to brass.
  - A struck mark lands like a stamp.
  - Every motion lasts at most 600 ms (R-42), with the guards for reduced motion and `no-anim`.

**Revision of the same day (pilot review).** The first execution was rejected: the seam looked like a CSS line with dots, and the brushed iron looked like cheap aluminium and hurt legibility. The direction stands; the craft changed. Metal is now drawn in SVG (`crates/web/ui/public/textures`, generated by `scripts/textures.py`). The seam is a forged bronze strap, darkened with age, worn bright on its upper edge, with verdigris only in the hollows by its edges and rivets, hairline cracks, and domed rivets set at uneven steps. It holds the page's top and left edges. Iron is old blued iron: hammered relief and pits as a soft-light overlay (mid grey changes nothing, so the palette's colours stay the colours), with no brushing. The lintel carries a few old cracks running in from its edges. The cracks are jagged random walks that fork and taper, never thresholded noise. The lamp lights the reading column with 240 px falloffs, so no band shows.

**Vellum (same day, pilot's choice of three).** Vellum is a skin, not a paper: the aligned fibres read as cloth and were removed. `public/textures/vellum.svg` carries soft clouds at two scales, thinner translucent patches, a cool drift and rare follicle specks; a first draw was too strong (smoked marble) and was halved. The margins beyond the text block sink into warm shade toward the iron, so a wide screen shows a lit sheet rather than an empty field. **Drypoint ruling, on trial:** a scored line (dark, with a lit lip) either side of the text block, never across text; off below 900 px and with `html[data-orn="0"]`.

Two G3 values from the review pass broke the frozen palette and were withdrawn before this amendment. The next step was gold, and gold is never a button. The cited lines' heat was an ember orange, a colour outside the palette.
