# C · Framing 5 — Identity, design system and libraries

[Information architecture](04-information-architecture.md) · The palette frozen on 2026-12-12 ([palette.md](../../../../docs/brand/palette.md), [palette.css](../../../../docs/brand/palette.css)) is respected. Any change to it is listed as an arbitration (C-AR-x) and never applied silently.

## Idea: the assay office

A forge makes the object, a library keeps its memory, and an **assay office** certifies it: it tests the metal and strikes a **hallmark** on the piece. The hallmark is small and precise. It says who made the piece, what standard it meets, which office tested it, and when. That is exactly what Anvil must say about a decision or a rule: who stated it, what holds, which engine checked it, on which revision, and what was not tested.

This gives Anvil an iconography that is its own and that **carries information**, which avoids medieval decoration for its own sake:

- **Forge (Forge theme):** blued steel and patinated metal (navy and cool greys), engraved geometry (hairline double rules, chamfered corners on frames that matter), a very discreet warm light (bronze and gold as material only: the mark, the hallmark rim, the active entry).
- **Library (Parchment theme):** ivory, ink and bronze; fine elven linework (single hairlines, a running head, folio numbers); an editorial reading face; marginal notes for evidence.
- **Instrument:** both themes share the precision layer: tabular figures, aligned columns, exact revisions, keyboard-first.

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

Colour roles stay those of `palette.css`. Additions are **roles built on existing values**, with no new hue:

| New role | Parchment | Forge | Use |
|---|---|---|---|
| `--rule` | `--border` `#E2DBD2` | `--border` `#2A3D55` | Hairlines between rows and bands |
| `--rule-engraved` | double hairline `--border` + `--surface` 1 px offset | double hairline `#2A3D55` + `#0D1B2A` | Section dividers ("engraved") |
| `--hallmark` | `--card-edge` `#8C6D3F` (bronze, 4.5:1 on `--bg`) | `--card-edge` `#D4AF6A` | Rim of a struck hallmark. A graphic, never a button, never text on light. |
| `--context-ink` | `--text-secondary` | `--text-secondary` | Unchanged context lines in excerpts |
| `--diff-old` / `--diff-new` | `--error` / `--success` at 8 % on `--surface`, plus `−`/`+` in the gutter | same at 14 % | Removed and added lines. The sign carries the meaning, not the tint. |

Status colours keep R-UI-3: amber and red only for what waits for the pilot, green for success only. Unknown, reading and not-run are **never** green or amber: they use ink and shape.

**C-AR-2 (themes).** The four generic themes (Light, Tokyo, Dracula, Solarized) need the new roles to stay supported. Proposal: map the roles from their existing values and keep them selectable, but design and test only Parchment and Forge, with a contrast test extended to both (`theme.test.ts`).

## Typography

| Role | Face | Size and measure | Where |
|---|---|---|---|
| UI | Inter (already in the stack), tabular figures on | 13–14 px | Rows, controls, labels |
| Reading | A serif. Proposal: **Source Serif 4** (SIL OFL), vendored as local files. Fallback: Iowan Old Style, Charter, Georgia. | 16–17 px, line height 1.55, measure 60–70 characters | Gists, decisions, documents, rule sentences |
| Code | JetBrains Mono (already in the stack), vendored | 12.5–13 px | Excerpts, `.law`, revisions |
| Running heads | Serif small caps, letter-spaced 0.06 em | 11–12 px | Section and folio heads in the Register and documents (not uppercase mono tags) |

Text is not bold (palette rule). Hierarchy comes from size, face and space.

**C-AR-4 (fonts).** Vendoring two font families adds about 300–500 KB of static assets to `crates/web/dist`. These are not npm dependencies, but they are new bundled files. The proposal treats them like a dependency in the PR: licence, files and size listed.

## Glyphs (drawn for Anvil, inline SVG, 16 px grid, 1.5 px stroke)

| Glyph | Meaning | Note |
|---|---|---|
| Bell | Needs you (kept from `palette.md`) | Ask rows of the band "Yours" |
| Cross / check / circle | Failure / success / idle (kept) | |
| **Hallmark, struck** | A guarantee holds: rounded cartouche, bronze or gold rim, with the engine letter (L law, T test, I invariant, P proof later) | Always with the word and scope: "L · pass · 14 act." |
| **Hallmark, unstruck** | Never exercised (`vacuous`, `none`, `not_run`): dashed rim, empty | "unstruck" |
| **Hallmark, broken** | Failed (`fail`, `violated`, `failed`): rim with a cross notch | error colour |
| **Hallmark, tarnished** | Stale or drift: rim with a tilde, ink only | "stale: law changed" |
| Square ▪ | Fact (observed, ran) | |
| Quill | Intent (declared, confirmed) | |
| Brackets ⟨ ⟩ | Reading (Anvil infers) | Italic text |
| Hollow diamond ◇ | Unknown | |
| Lens | Review | Ask kind |
| Key | Unblock | Ask kind |
| Return arrow | Recheck | Ask kind |
| Scale | Decide | Ask kind |
| The Anvil mark | Identity, empty states, About | Already in `docs/brand` |

Lucide stays for generic UI (chevrons, close, search). Anvil's own glyphs are reserved for meaning.

## Ornament by surface

| Surface | Intensity | Allowed |
|---|---|---|
| Watch | **Low** | Hairlines, band heads in small caps, hallmarks. No texture. |
| Review | **Low to medium** | Engraved divider between decisions and residuals; margin notes for evidence |
| Register, documents, law reading | **Medium** | Running head, folio (rule id) in the margin, engraved section rules, serif |
| Law source editor | **Low** | Code first. Hallmarks in the gutter only. |
| Empty states, About | **High** | The emblem, one line of text |

There are no textures in the MVP. A paper grain or brushed-steel image costs contrast, size and print fidelity, for little information. The option is listed as a candidate in the prototypes' Forge headers only.

## Motion: the catalogue

Every moment is **once**, under 400 ms, never looping, and triggered by a real event. Each has a still equivalent that carries the same information in words. With `prefers-reduced-motion` or the in-app "no animation" setting (`html.no-anim`, already there), only the still version shows.

| Event | Motion | Still equivalent |
|---|---|---|
| New revision of a decision or rule | **Quench**: the revision tag glows warm (`--hallmark`) and cools to ink over 600 ms | "new · 2 min ago" beside the revision |
| Verification finished, pass | **Strike**: the hallmark scales from 1.15 to 1 with a 1 px settle | Hallmark plus "verified 12:04 at f52a…" |
| Verification finished, fail | No celebration. The broken hallmark appears at once and the row moves to "Yours" | Same |
| Dependency unblocked | **Illuminated link**: the line joining the two rows draws once in `--action` | "unblocked by AT-11 (12:03)" |
| New ask in "Yours" | The row slides in from the band above (150 ms), with a 1 px bronze underline that fades | "new" word for 10 minutes |
| Agent active | **No animation.** A static "working" glyph and a time since the last event that updates each minute | Same. Constant motion is banned. |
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
| Gate panel | Rework of the Merge section | |
| Document reader (outline, tables, links, source toggle) | Extends `markdown.ts` | |
| Law editor (three panes) | New | CodeMirror if approved |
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
