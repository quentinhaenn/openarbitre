// File guards (ST-203 R-33, R-36 to R-38, R-42, R-47, R-51, R-52, R-61, R-65, R-66). Each guard is a function shown to catch a bad fixture (R-66).
import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, normalize } from 'node:path'
import { test } from 'node:test'

const SRC = new URL('./', import.meta.url)
const PUBLIC = new URL('../public/', import.meta.url)
const css = readFileSync(new URL('./index.css', import.meta.url), 'utf8')
const read = (f: string) => readFileSync(new URL(f, SRC), 'utf8')
/** Non-test sources under src/: css, ts, tsx. */
const sources = (exts: RegExp) => (readdirSync(SRC, { recursive: true }) as string[]).filter((f) => exts.test(f) && !f.includes('.test.')).sort()

// --- guards (pure: a string in, the offending fragments out) ------------------------------------------------------
const PALETTE_NAME = /\b(zinc|gray|slate|neutral|stone|indigo|amber|rose|red|emerald|green|sky|blue|violet|yellow|orange|teal)-\d+|\b(verdigris|bronze)-\d+|\b(bg|text|ring|border|fill)-white\b|--color-white|\bfont-(semi)?bold\b/g
const paletteNames = (s: string) => s.match(PALETTE_NAME) ?? []
const colourLiterals = (s: string) => s.match(/#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\(|\[#/g) ?? []
const loops = (s: string) => s.match(/\binfinite\b|animation-iteration-count:\s*(?!1\b)[^;}\s]+|\banimate-(?:spin|pulse|ping|bounce)\b/g) ?? []
const ms = (v: string) => (v.endsWith('ms') ? parseFloat(v) : parseFloat(v) * 1000)
/** Duration literals above 600 ms in `animation`/`transition` declarations and Tailwind `duration-N` classes. */
const longDurations = (s: string) => [
  ...[...s.matchAll(/(?:animation|transition)(?:-duration)?\s*:\s*([^;}]+)/g)].flatMap((m) => [...m[1].matchAll(/(?<![\w.])(\d*\.?\d+)(ms|s)\b/g)].map((d) => d[0])),
  ...[...s.matchAll(/\bduration-(\d+)\b/g)].map((d) => `${d[1]}ms`),
].filter((d) => ms(d) > 600)
/** Rules (selector, body) of a stylesheet, comments dropped. */
const rules = (text: string) => [...text.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => ({ sel: m[1].trim().replace(/\s+/g, ' '), body: m[2] }))
const outlineRemoved = (text: string) => rules(text).filter((r) => /outline(-style|-width)?\s*:\s*(none|0)\b/.test(r.body) && !/^:where\([^)]*\):focus:not\(:focus-visible\)$/.test(r.sel)).map((r) => r.sel)
const heavyWeights = (text: string) => text.match(/font-weight\s*:\s*(?:[6-9]00|bold|bolder)\b/g) ?? []
const verdigrisText = (text: string) => text.match(/(?<![\w-])color\s*:\s*var\(--verdigris[\w-]*\)/g) ?? []
/** Font sizes outside the scale (ST-230 R-3): a size is `var(--text-<step>)`, or `em` inside a sentence; any other class, style or declaration is returned. */
const STEP = /^(?:var\(--text-(?:xs|sm|base|lg|xl|2xl)\)|[\d.]+em|max\(1em, var\(--text-sm\)\))$/
const rawSizes = (s: string) => {
  const css = s.replace(/\/\*[\s\S]*?\*\//g, '')
  return [
    ...(css.match(/\btext-\[(?!color:)[^\]]*\]|\btext-\((?!color:)[^)]*\)|\btext-[3-9]xl\b|\[font(?:-size)?:[^\]]*\]|\bfontSize\b/g) ?? []),
    ...[...css.matchAll(/(?<![\w[-])font-size['"]?\s*:\s*['"]?([^\s;}'"][^;}'"]*)/gi)].map((m) => m[1].trim()).filter((v) => !STEP.test(v)),
    ...[...css.matchAll(/(?<![\w[-])font\s*:\s*['"]?([^\s;}'"][^;}'"]*)/gi)].map((m) => m[1].trim()).filter((v) => !STEP.test(v.replace(/^500\s+/, '').split(/[/\s](?![^(]*\))/)[0])),
  ]
}
const inlineStyle = (s: string) => s.match(/\bstyle\s*=\s*[{"']|<style\b/g) ?? []
/** Non-test sources (relative to src/) that import `module` (a path relative to src/, with extension). */
const importers = (module: string) => sources(/\.tsx?$/).filter((f) => [...read(f).matchAll(/from\s+['"](\.{1,2}\/[^'"]+)['"]/g)].some((m) => normalize(join(dirname(f), m[1])) === module))

// --- R-66 each guard can fail -------------------------------------------------------------------------------------
test('every guard catches its negative fixture and lets a clean one through (R-66)', () => {
  assert.deepEqual(paletteNames('<div className="bg-zinc-100">'), ['zinc-100'])
  assert.deepEqual(paletteNames('border-verdigris-500 text-bronze-700 font-bold'), ['verdigris-500', 'bronze-700', 'font-bold'])
  assert.deepEqual(paletteNames('<div className="bg-surface text-ink border-rule font-medium">'), [])
  assert.deepEqual(colourLiterals('const c = "#fff"'), ['#fff'])
  assert.deepEqual(colourLiterals('color: rgba(0,0,0,.5); bg-[#0a1622]'), ['rgba(', '[#'])
  assert.deepEqual(colourLiterals('<a href="#/cockpit">Go</a> {role} bg-surface'), [])
  assert.deepEqual(loops('<div className="animate-pulse">'), ['animate-pulse'])
  assert.deepEqual(loops('animation: spin 1s linear infinite'), ['infinite'])
  assert.deepEqual(loops('animation-iteration-count: 3'), ['animation-iteration-count: 3'])
  assert.deepEqual(loops('animation-iteration-count: 1; animation: x 400ms both'), [])
  assert.deepEqual(longDurations('animation: quench 700ms both'), ['700ms'])
  assert.deepEqual(longDurations('transition: color 1.2s'), ['1.2s'])
  assert.deepEqual(longDurations('className="duration-1000"'), ['1000ms'])
  assert.deepEqual(longDurations('animation: quench 600ms both; transition: color 150ms; animation: none !important'), [])
  assert.deepEqual(outlineRemoved('a:focus { outline: none }'), ['a:focus'])
  assert.deepEqual(outlineRemoved(':where(a):focus:not(:focus-visible) { outline: none } :where(a):focus-visible { outline: 2px solid red }'), [])
  assert.deepEqual(heavyWeights('h1 { font-weight: 700 }'), ['font-weight: 700'])
  assert.deepEqual(heavyWeights('b { font-weight: 500 } p { font-weight: 400 }'), [])
  assert.deepEqual(verdigrisText('.l-clause { color: var(--verdigris-ink) }'), ['color: var(--verdigris-ink)'])
  assert.deepEqual(verdigrisText('.edge { border-color: var(--verdigris); background-color: var(--verdigris) }'), [])
  assert.deepEqual(rawSizes('className="text-[13px] text-sm" { font: 500 14.5px/1.4 var(--ui); font-size: 1rem }'), ['text-[13px]', '1rem', '500 14.5px/1.4 var(--ui)'])
  for (const bad of ['text-[clamp(10px,1vw,12px)]', 'text-[length:11px]', 'text-[calc(1rem-4px)]', 'text-[.7rem]', 'text-3xl', '[font-size:11px]', '[font:11px_x]', 'style={{ fontSize: 11 }}', '<text fontSize="11">', 'a { font-size: 9pt }', 'a { font-size: 80% }', 'a { font-size: small }', 'a { font-size: 1.2vw }', 'a { font-size: var(--fs) }', 'a { font-size: calc(.8*var(--text-xs)) }', 'a { font: var(--fs)/1.4 var(--ui) }', '@media (width > 1px) { a { font-size: 11px } }', "style={{ font: '15px/1.4 var(--ui)' }}", "a: { 'font-size': '11px' }", 'text-[var(--x)]', 'text-(length:--x)', 'text-[small]', 'a { FONT-SIZE: 11px }']) assert.equal(rawSizes(bad).length, 1, bad)
  assert.deepEqual(rawSizes('text-[color:red] text-2xl font-medium'), [])
  assert.deepEqual(rawSizes('font: 500 var(--text-sm)/32px var(--ui); font-size: .92em; font-family: var(--ui); font-weight: 500'), [])
  assert.deepEqual(inlineStyle('<div style={{ width: 3 }}>'), ['style={'])
  assert.deepEqual(inlineStyle('<style>a{}</style>'), ['<style'])
  assert.deepEqual(inlineStyle('<div className="styled" data-style-x>'), [])
})

// --- R-65 no palette names and no hex in components ---------------------------------------------------------------
test('components name colours by role, never by palette, and no text is bold (R-65, docs/brand/palette.md)', () => {
  const files = sources(/\.tsx?$/)
  assert.ok(files.length > 20 && files.includes('ui.tsx'))
  assert.deepEqual(files.filter((f) => paletteNames(read(f)).length > 0), [])
})

const zones = readFileSync(new URL('../../../../.ctdd/stories/ST-203/zones.toml', import.meta.url), 'utf8')
/** The story's `Gen` entries that are non-test ts/tsx files under src/, minus the data table `theme.ts` (F-15). */
const genSources = [...zones.matchAll(/"crates\/web\/ui\/src\/([^"*]+\.tsx?)"/g)].map((m) => m[1]).filter((f) => !f.includes('.test.') && f !== 'theme.ts')
test('the file list of the no-colour guard comes from zones.toml, so a new file is covered by default (R-65)', () => {
  for (const f of ['ui.tsx', 'registers.ts', 'hallmark.ts', 'glyphs.ts', 'motion.ts', 'marks.tsx', 'shell.tsx', 'frame.ts', 'route.ts', 'App.tsx', 'screens/Scenarios.tsx', 'screens/Frame.tsx'])
    assert.ok(genSources.includes(f), `${f} is a Gen entry of zones.toml`)
  assert.equal(genSources.includes('theme.ts'), false)
  for (const f of ['ui.tsx', 'registers.ts', 'hallmark.ts', 'glyphs.ts', 'motion.ts']) assert.ok(existsSync(new URL(f, SRC)), `${f} exists in PR 1`)
})
test('no component or logic file of the story holds a hex, rgb(), hsl() or Tailwind arbitrary colour (R-65)', () => {
  const bad = genSources.filter((f) => existsSync(new URL(f, SRC)) && colourLiterals(read(f)).length > 0)
  assert.deepEqual(bad, [])
})
test('no rule of index.css sets text colour to verdigris (R-33, R-65)', () => assert.deepEqual(verdigrisText(css), []))

// --- R-36 font files ----------------------------------------------------------------------------------------------
const FONT_FILES: [file: string, bytes: number, family: string, weight: string, style: string][] = [
  ['cinzel-latin-500-normal.woff2', 15040, 'Cinzel', '500', 'normal'],
  ['alegreya-latin-400-normal.woff2', 22884, 'Alegreya', '400', 'normal'],
  ['alegreya-latin-400-italic.woff2', 23156, 'Alegreya', '400', 'italic'],
  ['alegreya-latin-500-normal.woff2', 24200, 'Alegreya', '500', 'normal'],
  ['alegreya-sans-latin-400-normal.woff2', 23708, 'Alegreya Sans', '400', 'normal'],
  ['alegreya-sans-latin-400-italic.woff2', 24380, 'Alegreya Sans', '400', 'italic'],
  ['alegreya-sans-latin-500-normal.woff2', 23928, 'Alegreya Sans', '500', 'normal'],
  ['alegreya-sans-sc-latin-500-normal.woff2', 23372, 'Alegreya Sans SC', '500', 'normal'],
  ['jetbrains-mono-latin-400-normal.woff2', 21168, 'JetBrains Mono', '400', 'normal'],
  ['jetbrains-mono-latin-400-italic.woff2', 22228, 'JetBrains Mono', '400', 'italic'],
]
const fontDir = () => { try { return readdirSync(new URL('fonts/', PUBLIC)).sort() } catch { return [] } }
test('public/fonts holds exactly the ten woff2 files and OFL.txt, with their byte sizes (R-36)', () => {
  assert.deepEqual(fontDir(), [...FONT_FILES.map(([f]) => f), 'OFL.txt'].sort())
  for (const [file, bytes] of FONT_FILES) {
    const path = new URL(`fonts/${file}`, PUBLIC)
    assert.equal(statSync(path).size, bytes, file)
    assert.equal(readFileSync(path).subarray(0, 4).toString('latin1'), 'wOF2', `${file} magic`)
  }
  const ofl = new URL('fonts/OFL.txt', PUBLIC)
  assert.equal(statSync(ofl).size, 7510)
  assert.ok(readFileSync(ofl, 'utf8').includes('SIL OPEN FONT LICENSE'))
  assert.equal(FONT_FILES.reduce((n, [, b]) => n + b, 0), 224064)
})

// --- R-37 @font-face, R-38 roles and scale ------------------------------------------------------------------------
const unquote = (s: string) => s.trim().replace(/^["']|["']$/g, '')
const faces = [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map((m) => {
  const get = (p: string) => new RegExp(`(?<![\\w-])${p}\\s*:\\s*([^;]+)`).exec(m[1])?.[1].trim()
  return { family: unquote(get('font-family') ?? ''), weight: get('font-weight'), style: get('font-style') ?? 'normal', display: get('font-display'), src: get('src') ?? '' }
})
test('index.css declares ten @font-face, one per file, swapped, from /fonts, no remote font (R-37)', () => {
  assert.equal(faces.length, 10)
  assert.deepEqual(faces.map((f) => /url\(\s*["']?\/fonts\/([\w.-]+\.woff2)["']?\s*\)/.exec(f.src)?.[1]).sort(), FONT_FILES.map(([f]) => f).sort())
  for (const f of faces) {
    const file = /\/fonts\/([\w.-]+\.woff2)/.exec(f.src)?.[1]
    const want = FONT_FILES.find(([n]) => n === file)
    assert.ok(want, `${f.family}: src names a known file`)
    assert.deepEqual([f.family, f.weight, f.style], [want[2], want[3], want[4]], file)
    assert.equal(f.display, 'swap', file)
    assert.ok(existsSync(new URL(`fonts/${file}`, PUBLIC)), `${file} resolves under public/`)
  }
  assert.equal(/@import[^;]*(https?:|\/\/)|url\(\s*["']?https?:/i.test(css), false)
})
test('no weight above 500 is declared or used (R-37)', () => {
  assert.deepEqual(heavyWeights(css), [])
  assert.deepEqual(faces.filter((f) => Number(f.weight) > 500).length, 0)
})
test('font roles are variables with a generic fallback (R-38)', () => {
  const role = (n: string) => new RegExp(`--font-${n}\\s*:\\s*([^;]+);`).exec(css)?.[1].trim()
  for (const [n, first] of [['display', 'Cinzel'], ['read', 'Alegreya'], ['ui', 'Alegreya Sans'], ['code', 'JetBrains Mono']] as const) {
    const v = role(n)
    assert.ok(v, `--font-${n} undefined`)
    assert.equal(unquote(v.split(',')[0]), first, `--font-${n} starts with ${first}`)
    assert.match(v, /(?:^|,)\s*(?:ui-)?(?:serif|sans-serif|monospace)\s*$/, `--font-${n} ends with a generic family`)
  }
})
test('each text role sits on its step of the scale: hero, title, lead, body, meta, fine, runhead (R-38, sizes of ST-230 R-2)', () => {
  const step = (sel: string) => rules(css).filter((r) => r.sel.split(',').map((s) => s.trim()).includes(sel)).map((r) => /font-size\s*:\s*var\(--text-(\w+)\)/.exec(r.body)?.[1]).find(Boolean)
  for (const [sel, t] of [['.t-hero', '2xl'], ['.t-title', 'xl'], ['.t-lead', 'lg'], ['body', 'base'], ['.t-meta', 'sm'], ['.t-fine', 'xs'], ['.runhead', 'xs']] as const) assert.equal(step(sel), t, sel)
  assert.ok(/\.runhead[^{]*\{[^}]*font-family\s*:\s*var\(--font-display\)/.test(css), '.runhead is set in Cinzel')
})
test('no font-size under 13 px, except gutters at 12 (R-38)', () => {
  const small = rules(css).flatMap((r) => [...r.body.matchAll(/(?<![\w-])font-size\s*:\s*([\d.]+)(px|rem)/g)].map((m) => ({ sel: r.sel, px: m[2] === 'rem' ? parseFloat(m[1]) * 16 : parseFloat(m[1]) }))).filter((d) => d.px < (d.sel.includes('gutter') ? 12 : 13))
  assert.deepEqual(small, [])
})
test('the font picker is gone: no data-font rule, no Inter feature settings, no FONTS in the sources (F-01)', () => {
  assert.equal(css.includes('data-font'), false)
  assert.equal(css.includes('"cv11"'), false)
  assert.deepEqual(sources(/\.tsx?$/).filter((f) => /\bFONTS\b|data-font/.test(read(f))), [])
})

// --- R-42 nothing loops, R-61 focus --------------------------------------------------------------------------------
test('nothing loops and no duration exceeds 600 ms in css, ts or tsx (R-42)', () => {
  const files = sources(/\.(css|tsx?)$/)
  assert.ok(files.includes('index.css') && files.includes('ui.tsx'))
  assert.deepEqual(files.flatMap((f) => loops(read(f)).map((x) => `${f}: ${x}`)), [])
  assert.deepEqual(files.flatMap((f) => longDurations(read(f)).map((x) => `${f}: ${x}`)), [])
})
test('the two motion guards stay: prefers-reduced-motion and html.no-anim, both animation and transition none (R-42)', () => {
  assert.match(css, /@media \(prefers-reduced-motion: reduce\)\s*\{[^{}]*\{[^}]*animation: none !important;\s*transition: none !important/)
  assert.match(css, /html\.no-anim[^{]*\{[^}]*animation: none !important;\s*transition: none !important/)
})
test('no rule removes the focus outline, and the indicator is a 2 px --action outline (R-61)', () => {
  assert.deepEqual(outlineRemoved(css), [])
  assert.match(css, /:focus-visible\s*\{\s*outline: 2px solid var\(--action\)/)
})

// --- R-68 render thresholds are pinned (DA O-4): loosening a constant in render/rules.mjs fails here -----------------
test('render/rules.mjs thresholds equal the spec literals (R-68)', async () => {
  const r = await import(new URL('../render/rules.mjs', import.meta.url).href)
  assert.deepEqual([r.ANIM_START_MS, r.ANIM_END_MS, r.LIVE_REGION_MS, r.SCROLL_TOL_PX, r.LAYOUT_TOL_PX], [50, 700, 500, 2, 1])
  assert.deepEqual([r.FONT_FACES, r.MIN_DISTINCT_COLOURS], [10, 5])
  assert.equal(r.LEAF_RULE_ENGRAVED, '0 0 0 1px #D5CDC0, 0 1px 0 1px #FFFFFF')
  assert.equal(r.BACKGROUND_POLL, '/api/|/favicon')
  assert.deepEqual(r.BODY_BG, { g1: 'rgb(10, 22, 34)', g3: 'rgb(10, 22, 34)', g2: 'rgb(236, 229, 217)' })
  assert.deepEqual([r.FONT_FLOOR_PX, r.GUTTER_FLOOR_PX, r.LEAF_MAX_PX, r.HEADER_MAX_PX, r.TOUCH_H_PX, r.TOUCH_W_PX, r.BAR_ENTRIES, r.BUBBLE_CORNER_PX, r.FOCUS_MIN_PX, r.FRAME_TALL_PX, r.UNKNOWN_VISIBLE_PX, r.PAGE_PAD_MAX_PX, r.FRAME_SHOTS], [13, 12, 860, 160, 44, 72, 5, 80, 2, 1800, 900, 32, 12])
  assert.deepEqual([r.DOM_DEADLINE_MS, r.SETTLE_MS, r.MAX_TABS, r.NOT_YET_MIN_CHARS, r.FIXTURE], [3000, 500, 80, 20, '#/scenarios?sel=fx-d1'])
  assert.deepEqual(r.PLACE_WORDS, ['Needs you', 'Work', 'Laws', 'Knowledge', 'More'])
  assert.deepEqual([r.MOMENT_IDS, r.ANIMATED], [['revision', 'strike', 'broken', 'unblocked', 'new-ask', 'agent-active', 'phase'], ['strike', 'revision', 'unblocked', 'new-ask', 'phase']])
  assert.deepEqual(r.LEAF_BG, { g3: 'rgb(236, 229, 217)', g1: 'rgb(21, 38, 58)', g2: 'rgb(255, 255, 255)' })
  assert.deepEqual([r.LEAF_TEXT, r.LEAF_INSET, r.BRONZE_RGB], ['rgb(26, 34, 42)', 'rgb(244, 239, 230)', 'rgb(140, 109, 63)'])
  assert.deepEqual(r.ACTION_RGB, { g1: 'rgb(151, 187, 227)', g3: 'rgb(151, 187, 227)', g2: 'rgb(36, 71, 108)', leaf: 'rgb(36, 71, 108)' })
  assert.deepEqual(r.STILLS, { revision: 'new · 2 min ago', strike: 'verified 12:04 at f52a…', broken: 'failed 12:04 at f52a…', unblocked: 'unblocked by AT-11 (12:03)', 'new-ask': 'new', 'agent-active': 'working · last event 3 min ago', phase: 'Phase: code · since 11:40' })
  assert.deepEqual(r.ANNOUNCE, { 'new-ask': 'New ask: Grace period after a share link expires', strike: 'Verification finished: REF-01 pass', broken: 'Verification finished: REF-01 fail', sent: 'Fixture: nothing was sent', refreshed: 'Fixture: nothing was refreshed' })
  assert.deepEqual(r.PAGE_CASES.map((c: { page: string }) => c.page), ['cockpit', 'agenda', 'review', 'roadmap', 'knowledge', 'laws', 'inbox', 'projects', 'terminals', 'agents', 'settings', 'project', 'new-project', 'scenarios'])
  assert.deepEqual(r.RULES.map((x: { id: string }) => x.id), ['R-28', 'R-28b', 'R-39', 'R-42', 'R-67', 'R-05', 'R-10', 'R-28c', 'R-39b', 'R-43', 'R-44', 'R-45', 'R-46', 'R-47', 'R-48', 'R-49', 'R-50', 'R-51', 'R-52', 'R-53', 'R-54', 'R-55', 'R-56', 'R-57', 'R-58', 'R-59', 'R-60', 'R-61', 'R-62', 'R-63', 'R-64', 'R-67b'])
})

// --- PR 2 (C.1b): the shell and the frame ------------------------------------------------------------------------
const PR2_FILES = ['frame.ts', 'frameFixture.ts', 'shell.tsx', 'marks.tsx', 'screens/Frame.tsx', 'screens/Scenarios.tsx']
test('the PR 2 modules exist and sit in the no-colour guard through zones.toml (R-65)', () => {
  for (const f of PR2_FILES) {
    assert.ok(existsSync(new URL(f, SRC)), `${f} exists`)
    assert.ok(genSources.includes(f), `${f} is a Gen entry`)
  }
})
test('the new components carry no inline style and no <style> (C-AR-1, T-16)', () => {
  assert.deepEqual(['shell.tsx', 'marks.tsx', 'screens/Frame.tsx', 'screens/Scenarios.tsx'].filter((f) => existsSync(new URL(f, SRC)) && inlineStyle(read(f)).length > 0), [])
})
test('every PR 1 module has an importer in PR 2, or is to be deleted (plan, review of PR 1)', () => {
  for (const m of ['registers.ts', 'hallmark.ts', 'glyphs.ts', 'motion.ts']) assert.ok(importers(m).length > 0, `${m} has no non-test importer`)
  assert.ok(importers('motion.ts').includes('frame.ts'), 'frame.ts imports age from motion.ts')
  assert.ok(importers('glyphs.ts').includes('marks.tsx'), 'marks.tsx draws the glyphs')
})
test('frameFixture.ts has one importer, screens/Scenarios.tsx, so C.3 deletes it with one file (R-51)', () => {
  assert.deepEqual(importers('frameFixture.ts'), ['screens/Scenarios.tsx'])
})
test('one live region: data-live-region and aria-live live only in shell.tsx, App.tsx has no role=status (R-52)', () => {
  const mine = sources(/\.tsx?$/).filter((f) => f === 'App.tsx' || PR2_FILES.includes(f))
  assert.deepEqual(mine.filter((f) => f !== 'shell.tsx' && /data-live-region|aria-live/.test(read(f))), [])
  assert.ok(read('shell.tsx').includes('data-live-region'))
  assert.equal(/role=["']status["']/.test(read('App.tsx')), false)
  assert.ok(read('App.tsx').includes('useAnnounce'), 'the store toast is routed through useAnnounce()')
})
test('the floating bubble is gone and the old paths to the same screens are removed (R-47, R-48, F-ARCH-4, F-ARCH-11)', () => {
  const all = sources(/\.tsx?$/).map((f) => [f, read(f)] as const)
  assert.deepEqual(all.filter(([, t]) => /Agent chat|AgentBubble/.test(t)).map(([f]) => f), [])
  assert.equal(/\['laws',/.test(read('screens/Roadmap.tsx')), false, 'Roadmap has no Laws tab')
  const app = read('App.tsx')
  const avatar = app.slice(app.indexOf('function Avatar'), app.indexOf('function TouchPrompt'))
  assert.ok(avatar.includes('toggleWindow'), 'the Touch ID close action stays in the avatar menu')
  assert.equal(/page: 'settings'/.test(avatar), false, 'Settings is no longer in the avatar menu')
  assert.equal(app.includes('function Sidebar') || app.includes('function NavItem') || app.includes('const TITLE'), false, 'Sidebar, NavItem and TITLE moved to shell.tsx and route.ts')
})
test('the shell CSS is one delimited section of index.css (T-16)', () => {
  assert.equal(css.split('/* Shell (C.1b) */').length, 2)
})

// --- ST-230 one type scale ----------------------------------------------------------------------------------------
test('every font size comes from the scale of index.css (ST-230 R-3)', () => {
  const files = sources(/\.(css|tsx?)$/)
  assert.ok(files.includes('g3.css') && files.includes('index.css') && files.includes('screens/Cockpit.tsx'))
  assert.deepEqual(files.filter((f) => f !== 'screens/TerminalDock.tsx').flatMap((f) => rawSizes(read(f)).map((x) => `${f}: ${x}`)), [])
})

/** Tags that carry a message (a status, an alert, a warning or error colour) in the accessory size (ST-230 R-4). */
const smallMessages = (s: string) => (s.match(/<\w+[^<>]*\b(?:text-xs|t-fine)\b[^<>]*>/g) ?? []).filter((t) => /\brole="(?:status|alert)"|\btext-(?:attention|error)\b/.test(t))
test('a status, an alert, a warning or an error is never set in the accessory size (ST-230 R-4)', () => {
  assert.equal(smallMessages('<p role="status" className="text-xs">').length, 1)
  assert.equal(smallMessages('<span className="text-xs text-error">').length, 1)
  assert.equal(smallMessages('<p role="status" className="t-fine">').length, 1)
  assert.equal(smallMessages('<p role="status" className="text-sm">x</p><i className="text-xs text-soft">').length, 0)
  assert.deepEqual(sources(/\.tsx$/).flatMap((f) => smallMessages(read(f)).map((x) => `${f}: ${x.slice(0, 90)}`)), [])
})
