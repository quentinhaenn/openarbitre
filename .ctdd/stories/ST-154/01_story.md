# ST-154: Progress, compiler status, phase documents, tiers

Chantier 6, epic E6-C. Audit Part III chantier 6 item 3 (CTDD status plus `skeleton_lock`, Tier and model shown, three Tiers settings); pilot UX notes: phase documents as rendered markdown, Progress overdue alerts weak in Tokyo Night, double scrollbar on Progress, calendar event contrast (shared contrast helper). Needs chantier 4 ST-131/132/133 (compiler) and ST-137/138 (tiers).

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| phase documents are raw text | confirmed | `Progress.tsx:190` `<pre ...>{x.text}</pre>` |
| tier settings missing | confirmed | `agentSettings.ts:4-5,26` one row per role, no tier; ST-138 adds `agents.settings.tier` (pilot-only) with `tier1..tier3` |
| session shows no tier | confirmed | `model.ts:59` `Session` has no model source or tier |
| CTDD status not shown | confirmed | no read of `ctdd.compile` in `src/` |
| double scrollbar on Progress | plausible, visual | `App.tsx:62` main is `overflow-y-auto`; `Progress.tsx:190` nests `max-h-96 overflow-auto` inside it; fix is dropping the inner scroll once documents are blocks, checked by eye in ST-159 |
| overdue alerts weak in Tokyo Night | unverified by number | no contrast value exists in `theme.ts`; T-4 measures with a WCAG ratio function and fixes below 4.5 |
| `page-scroll-clipping` (page cut at the top when scrolled, screen unknown) | not reproducible here | candidate: a sticky header over `main` (`App.tsx:62`); no repro, stays in the inbox |

## Rules
**RG-154-1** `renderMd(text)` returns blocks `{t:'h',level,text}`, `{t:'p',text}`, `{t:'ul'|'ol',items}`, `{t:'table',head,rows}`, `{t:'code',lang,text}`; `inline(s)` returns `{t:'text'|'b'|'code'|'a', s, href?}`. Links keep only `http:` and `https:`; everything else stays plain text. No HTML is ever produced or interpreted (React text nodes only).
**RG-154-2** `ctddLine(compiled, locks)`: `Compiled: N rules, no gap.` or `Compiled: N rules, G gap(s) (ids).`, then ` Skeleton sealed: K tests.` or ` Skeleton not sealed.`; a broken seal appends ` Seal broken: <name>.`.
**RG-154-3** `tierRows(settings)` gives three rows with the defaults `haiku/low`, `sonnet/medium`, `opus/medium` when unset; `tierInput(row)` is the `agents.settings.tier` input; `sessionTierLine(s)` words the tier and its source (`router` or `role`).
**RG-154-4** `contrastRatio(a, b)` is WCAG 2.x; the overdue colour and each calendar event colour of every theme reach at least 4.5 against their background.

## Acceptance criteria
AC-1 tests; AC-2 phase documents render headings, lists, tables, code; a `<script>` in a document appears as text (manual); AC-3 Tier rows editable through the pilot window (manual).
