// File guards (ST-203 R-33, R-36 to R-38, R-42, R-61, R-65, R-66). Each guard is a function shown to catch a bad fixture (R-66).
import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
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
test('the type scale: t-hero 30, t-title 21, t-lead 17, body 15, t-meta 13.5, t-fine 13, runhead 13 (R-38)', () => {
  const size = (sel: string) => rules(css).filter((r) => r.sel.split(',').map((s) => s.trim()).includes(sel)).map((r) => /font-size\s*:\s*([\d.]+)px/.exec(r.body)?.[1]).find(Boolean)
  for (const [sel, px] of [['.t-hero', '30'], ['.t-title', '21'], ['.t-lead', '17'], ['body', '15'], ['.t-meta', '13.5'], ['.t-fine', '13'], ['.runhead', '13']] as const) assert.equal(size(sel), px, sel)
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
  assert.deepEqual(r.BODY_BG, { g1: 'rgb(10, 22, 34)', g3: 'rgb(10, 22, 34)', g2: 'rgb(236, 229, 217)' })
  assert.deepEqual(r.RULES.map((x: { id: string }) => x.id), ['R-28', 'R-28b', 'R-39', 'R-42', 'R-67'])
})
