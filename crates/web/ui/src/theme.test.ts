// Theme preferences, token layer and contrast (ST-203 R-25 to R-35, R-27). Run: node --test src/
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import * as theme from './theme.ts'
import { applyPrefs, pref, setPref, THEMES } from './theme.ts'

const mem = (init: Record<string, string> = {}) => ({ getItem: (k: string) => init[k] ?? null, setItem: (k: string, v: string) => void (init[k] = v) })
const root = () => ({ dataset: {} as Record<string, string | undefined> })

test('theme ids, order and labels (R-25)', () => {
  assert.deepEqual(THEMES.map((t) => t.id), ['g3', 'g1', 'g2', 'light', 'tokyo', 'dracula', 'solarized'])
  assert.deepEqual(THEMES.slice(0, 3).map((t) => t.label), ['Lamp-lit desk', 'Night forge', 'Day ledger'])
})

test('startup sets the stored theme on the root; g3 when nothing valid is stored, no migration of old ids (R-25)', () => {
  const r = root()
  applyPrefs(r, mem({ theme: 'dracula' }))
  assert.deepEqual(r.dataset, { theme: 'dracula' })
  for (const stale of ['forge', 'parchment', 'neon', '', 'G1']) {
    applyPrefs(r, mem({ theme: stale }))
    assert.deepEqual(r.dataset, { theme: 'g3' }, `stored "${stale}"`)
  }
  applyPrefs(r, mem())
  assert.deepEqual(r.dataset, { theme: 'g3' })
  assert.equal(pref(undefined, 'theme'), 'g3')
})

test('choosing a theme sets the attribute and persists it; an unknown id changes nothing (R-25)', () => {
  const r = root()
  const store = mem()
  setPref('theme', 'g1', r, store)
  assert.equal(r.dataset.theme, 'g1')
  assert.equal(store.getItem('theme'), 'g1')
  for (const bad of ['neon', 'forge', 'parchment', 'constructor', '__proto__']) {
    setPref('theme', bad, r, store)
    assert.equal(r.dataset.theme, 'g1', bad)
    assert.equal(store.getItem('theme'), 'g1', bad)
  }
})

test('the font picker is gone: no FONTS export and the font pref sets nothing (F-01)', () => {
  assert.equal('FONTS' in theme, false)
  const r = root()
  const store = mem()
  setPref('font' as never, 'inter', r, store)
  assert.equal(r.dataset.font, undefined)
  assert.equal(store.getItem('font'), null)
})

// --- token layer helpers: read index.css and docs/brand/palette.css -----------------------------------------------
const css = readFileSync(new URL('./index.css', import.meta.url), 'utf8')
const paletteCss = readFileSync(new URL('../../../../docs/brand/palette.css', import.meta.url), 'utf8')
const paletteMd = readFileSync(new URL('../../../../docs/brand/palette.md', import.meta.url), 'utf8')

type Vars = Record<string, string>
/** Every `selectors { body }` rule of a stylesheet, in file order; a comma list is split, comments dropped. */
const rulesOf = (text: string) => [...text.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => ({ sels: m[1].split(',').map((s) => s.trim().replace(/\s+/g, ' ')), body: m[2] }))
/** The `--name: value` declarations of every rule naming exactly this selector; later rules win. */
const declsOf = (text: string, selector: string): Vars =>
  Object.fromEntries(rulesOf(text).filter((r) => r.sels.includes(selector)).flatMap((r) => [...r.body.matchAll(/--([\w-]+):\s*([^;]+?)\s*(?:;|$)/g)].map((m) => [m[1], m[2].trim()])))
const LEAF = 'html[data-theme=g3] .leaf'
/** A theme's roles: `:root` defaults under the theme block (F-ARCH-1). */
const treat = (id: string): Vars => ({ ...declsOf(css, ':root'), ...declsOf(css, `html[data-theme=${id}]`) })
/** The g3 leaf: chrome roles under the `.leaf` redefinitions. */
const leaf = (): Vars => ({ ...treat('g3'), ...declsOf(css, LEAF) })

const val = (m: Vars, k: string, hops = 0): string | undefined => {
  const v = m[k]
  const ref = v === undefined ? null : /^var\(--([\w-]+)\)$/.exec(v)
  return ref && hops < 4 ? val(m, ref[1], hops + 1) : v
}
const hexOf = (m: Vars, k: string) => {
  const v = val(m, k)
  return v && /^#[0-9a-fA-F]{6}$/.test(v) ? v.toUpperCase() : undefined
}
const need = (m: Vars, k: string, label: string) => {
  const h = hexOf(m, k)
  assert.ok(h, `${label}: role --${k} undefined (or not a 6-digit hex)`)
  return h
}

const chan = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16))
const lumOf = (c: number[]) => c.map((x) => x / 255).map((x) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)).reduce((n, x, i) => n + x * [0.2126, 0.7152, 0.0722][i], 0)
const lum = (h: string) => lumOf(chan(h))
const ratio = (a: string, b: string) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }
/** Source-over of an 8-digit `#RRGGBBAA` tint on an opaque ground; unrounded channels (the spec's convention). */
const alphaOf = (h8: string) => parseInt(h8.slice(7, 9), 16) / 255
const over = (h8: string, ground: string) => chan(h8).map((c, i) => c * alphaOf(h8) + chan(ground)[i] * (1 - alphaOf(h8)))
const ratioOnTint = (text: string, tint8: string, ground: string) => { const [x, y] = [lum(text), lumOf(over(tint8, ground))].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }
const tint8 = (m: Vars, k: string, label: string) => {
  const v = val(m, k)
  assert.ok(v && /^#[0-9a-fA-F]{8}$/.test(v), `${label}: role --${k} undefined (or not an 8-digit hex)`)
  return v.toUpperCase()
}
const ROUND = 0.006 // spec ratios are rounded to two decimals

// --- R-26 roles and literal values --------------------------------------------------------------------------------
const ROLES = ['bg', 'surface', 'sidebar', 'hover', 'border', 'card-edge', 'text', 'text-secondary', 'action', 'action-hover', 'on-action', 'focus-ring', 'nav-active-bg', 'attention', 'error', 'success', 'on-status', 'rule', 'rule-engraved', 'hallmark', 'diff-old', 'diff-new', 'bronze', 'bronze-ink', 'gold', 'inlay', 'stone', 'stone-deep', 'lintel', 'term-ground', 'iron']
for (const { id } of THEMES) {
  test(`${id} defines every role of the token layer (R-26)`, () => {
    const m = treat(id)
    assert.deepEqual(ROLES.filter((r) => m[r] === undefined), [], `${id}: roles undefined`)
  })
}
test('verdigris is a material defined as #4A7068 in g1, g2 and g3 (R-26, R-33)', () => {
  for (const id of ['g1', 'g2', 'g3']) assert.equal(hexOf(treat(id), 'verdigris'), '#4A7068', id)
})

const DARK: Vars = { bg: '#0D1B2A', surface: '#15263A', border: '#2A3D55', rule: '#2A3D55', text: '#F4F1EA', 'text-secondary': '#BAC5D2', action: '#97BBE3', attention: '#F0CC85', error: '#F2ABAE', success: '#B8DBA6', hallmark: '#D4AF6A', 'card-edge': '#D4AF6A', 'bronze-ink': '#D4AF6A', stone: '#102032', 'stone-deep': '#0A1622', iron: '#0A1622', 'term-ground': '#08121D', bronze: '#8C6D3F', inlay: '#A18153', hover: '#22344A', sidebar: '#0D1B2A', 'nav-active-bg': '#7A5E2E', 'on-action': '#0D1B2A', 'on-status': '#0D1B2A' }
const DAY: Vars = { bg: '#FAF8F4', surface: '#FFFFFF', border: '#E2DBD2', rule: '#E2DBD2', text: '#1A222A', 'text-secondary': '#524C45', action: '#24476C', attention: '#8F5A06', error: '#A8121B', success: '#2C6410', hallmark: '#8C6D3F', 'card-edge': '#8C6D3F', 'bronze-ink': '#6D4F20', stone: '#ECE5D9', 'stone-deep': '#DDD3C3', iron: '#ECE5D9', 'term-ground': '#08121D', bronze: '#8C6D3F', inlay: '#B79667', hover: '#F2ECE3', sidebar: '#F2ECE3', 'nav-active-bg': '#DCE9F9', 'on-action': '#FAF7F0', 'on-status': '#FFFFFF' }
const LEAF_VALUES: Vars = { bg: '#ECE5D9', surface: '#F4EFE6', border: '#D5CDC0', rule: '#D5CDC0', text: '#1A222A', 'text-secondary': '#524C45', action: '#24476C', attention: '#8F5A06', error: '#A8121B', success: '#2C6410', hallmark: '#8C6D3F', 'card-edge': '#8C6D3F', 'bronze-ink': '#524C45', hover: '#F2ECE3', 'nav-active-bg': '#DCE9F9', 'on-action': '#FAF7F0', 'on-status': '#FFFFFF', bronze: '#8C6D3F' }
const LITERALS: [string, () => Vars, Vars][] = [['g1', () => treat('g1'), DARK], ['g2', () => treat('g2'), DAY], ['g3 chrome (= g1 values + iron)', () => treat('g3'), DARK], ['g3 leaf', leaf, LEAF_VALUES]]
for (const [name, get, expected] of LITERALS) {
  test(`${name}: role values are the P-5 hexes of R-26`, () => {
    const m = get()
    for (const [k, hex] of Object.entries(expected)) assert.equal(hexOf(m, k), hex, `${name} --${k}`)
  })
}

// --- R-29 text pairs, R-30 rim pairs: literal ratios of the spec --------------------------------------------------
type Table = Record<string, (number | null)[]>
type Also = [string, string, number][]
/** Each text role on each ground, expected ratio literal (null: not tested), at least `floor` unrounded. */
const pairs = (name: string, m: Vars, floor: number, grounds: string[], table: Table, also: Also = []) => {
  for (const [t, row] of Object.entries(table))
    row.forEach((want, i) => {
      if (want === null) return
      const [a, b] = [need(m, t, name), need(m, grounds[i], name)]
      const got = ratio(a, b)
      assert.ok(got >= floor, `${name} ${t} on ${grounds[i]}: ${got.toFixed(2)} < ${floor}`)
      assert.ok(Math.abs(got - want) <= ROUND, `${name} ${t} on ${grounds[i]}: ${got.toFixed(2)}, spec says ${want}`)
    })
  for (const [t, g, want] of also) {
    const got = ratio(need(m, t, name), need(m, g, name))
    assert.ok(got >= floor, `${name} ${t} on ${g}: ${got.toFixed(2)} < ${floor}`)
    assert.ok(Math.abs(got - want) <= ROUND, `${name} ${t} on ${g}: ${got.toFixed(2)}, spec says ${want}`)
  }
}
const TEXT_DARK: Table = {
  text: [15.42, 13.59, 16.18, 14.6],
  'text-secondary': [9.94, 8.76, 10.43, 9.42],
  action: [8.72, 7.69, 9.15, 8.26],
  attention: [11.33, 9.98, 11.89, null],
  error: [9.29, 8.18, 9.74, null],
  success: [11.37, 10.01, 11.92, null],
  'bronze-ink': [8.4, 7.4, 8.81, 7.95],
}
const ALSO_DARK: Also = [['text', 'hover', 11.23], ['text-secondary', 'hover', 7.24], ['text', 'sidebar', 15.42], ['text', 'nav-active-bg', 5.37], ['on-action', 'action', 8.72], ['on-status', 'attention', 11.33], ['on-status', 'error', 9.29], ['on-status', 'success', 11.37]]
const TEXT_DAY: Table = {
  text: [15.16, 16.08, 12.84],
  'text-secondary': [7.99, 8.47, 6.77],
  action: [9.03, 9.58, 7.65],
  attention: [5.45, 5.78, 4.62],
  error: [7.15, 7.59, 6.06],
  success: [6.74, 7.15, 5.71],
  'bronze-ink': [7.1, 7.53, 6.01],
}
const ALSO_DAY: Also = [['text', 'hover', 13.69], ['text-secondary', 'hover', 7.22], ['text', 'sidebar', 13.69], ['text', 'nav-active-bg', 13.07], ['on-action', 'action', 8.95], ['on-status', 'attention', 5.78], ['on-status', 'error', 7.59], ['on-status', 'success', 7.15]]
const TEXT_LEAF: Table = {
  text: [12.84, 14.04],
  'text-secondary': [6.77, 7.4],
  action: [7.65, 8.36],
  attention: [4.62, 5.05],
  error: [6.06, 6.63],
  success: [5.71, 6.24],
  'bronze-ink': [6.77, 7.4],
}
const ALSO_LEAF: Also = [['text', 'hover', 13.69], ['text-secondary', 'hover', 7.22], ['text', 'nav-active-bg', 13.07], ['on-action', 'action', 8.95], ['on-status', 'attention', 5.78], ['on-status', 'error', 7.59], ['on-status', 'success', 7.15]]

test('g1 text pairs are at least 4.5:1, with the spec ratios (R-29)', () => pairs('g1', treat('g1'), 4.5, ['bg', 'surface', 'iron', 'stone'], TEXT_DARK, ALSO_DARK))
test('g3 chrome text pairs are at least 4.5:1, with the spec ratios (R-29)', () => pairs('g3', treat('g3'), 4.5, ['bg', 'surface', 'iron', 'stone'], TEXT_DARK, ALSO_DARK))
test('g2 text pairs are at least 4.5:1, with the spec ratios; attention on the stone band is 4.62 (R-29)', () => pairs('g2', treat('g2'), 4.5, ['bg', 'surface', 'iron'], TEXT_DAY, ALSO_DAY))
test('g3 leaf text pairs are at least 4.5:1, with the spec ratios; attention on the leaf is 4.62 (R-29)', () => pairs('g3 leaf', leaf(), 4.5, ['bg', 'surface'], TEXT_LEAF, ALSO_LEAF))
test('a lighter g2 attention fails the 4.62 pair (R-29 wrong case)', () => {
  const m = { ...treat('g2'), attention: '#9A6410' }
  assert.throws(() => pairs('g2', m, 4.5, ['bg', 'surface', 'iron'], TEXT_DAY, ALSO_DAY), /attention/)
})

test('hallmark and the focus indicator are at least 3:1 on every ground, with the spec ratios (R-30)', () => {
  const rim = (hall: (number | null)[], act: (number | null)[]): Table => ({ hallmark: hall, action: act })
  pairs('g1 rims', treat('g1'), 3, ['bg', 'surface', 'iron', 'stone'], rim([8.4, 7.4, 8.81, 7.95], [8.72, 7.69, 9.15, 8.26]))
  pairs('g3 chrome rims', treat('g3'), 3, ['bg', 'surface', 'iron', 'stone'], rim([8.4, 7.4, 8.81, 7.95], [8.72, 7.69, 9.15, 8.26]))
  pairs('g2 rims', treat('g2'), 3, ['bg', 'surface', 'iron'], rim([4.53, 4.8, 3.84], [9.03, 9.58, 7.65]))
  pairs('g3 leaf rims', leaf(), 3, ['bg', 'surface'], rim([3.84, 4.19], [7.65, 8.36]))
})

// --- R-31 diff tints ----------------------------------------------------------------------------------------------
const TINT_TOL = 0.05 // a tint is an 8-bit alpha (0x24 is 14.1 %), the spec composites the exact percentage
const diffRows: [string, () => Vars, number, [string, string, number, number][]][] = [
  ['g1', () => treat('g1'), 0.14, [['diff-old', 'surface', 10.21, 6.59], ['diff-new', 'surface', 9.69, 6.25]]],
  ['g2', () => treat('g2'), 0.08, [['diff-old', 'surface', 13.95, 7.35], ['diff-new', 'surface', 14.26, 7.51]]],
  ['g3 leaf on inset', leaf, 0.08, [['diff-old', 'surface', 12.23, 6.45], ['diff-new', 'surface', 12.51, 6.59]]],
  ['g3 leaf on leaf', leaf, 0.08, [['diff-old', 'bg', 11.23, 5.92], ['diff-new', 'bg', 11.49, 6.05]]],
]
for (const [name, get, pct, rows] of diffRows) {
  test(`${name}: text and context ink stay 4.5:1 on a removed or added line (R-31)`, () => {
    const m = get()
    for (const [role, ground, wantText, wantContext] of rows) {
      const t = tint8(m, role, name)
      assert.ok(Math.abs(alphaOf(t) - pct) <= 0.005, `${name} ${role} alpha ${alphaOf(t).toFixed(3)}, spec says ${pct}`)
      const base = role === 'diff-old' ? 'error' : 'success'
      assert.equal(t.slice(0, 7), need(m, base, name), `${name} --${role} is the --${base} colour`)
      const g = need(m, ground, name)
      for (const [ink, want] of [['text', wantText], ['text-secondary', wantContext]] as const) {
        const got = ratioOnTint(need(m, ink, name), t, g)
        assert.ok(got >= 4.5, `${name} ${ink} on ${role}: ${got.toFixed(2)}`)
        assert.ok(Math.abs(got - want) <= TINT_TOL, `${name} ${ink} on ${role}: ${got.toFixed(2)}, spec says ${want}`)
      }
    }
  })
}

// --- R-32 terminal and plates, R-33 verdigris ---------------------------------------------------------------------
test('terminal colours on term-ground are 4.5:1 or better, with the spec ratios (R-32)', () => {
  const TERM = [['#D8DEE6', 13.92], ['#98A3AF', 7.35], ['#F2ABAE', 10.06], ['#F0CC85', 12.27], ['#B8DBA6', 12.31], ['#8FB9AF', 8.73]] as const
  for (const id of ['g1', 'g2', 'g3']) assert.equal(hexOf(treat(id), 'term-ground'), '#08121D', id)
  for (const [hex, want] of TERM) {
    assert.ok(new RegExp(hex, 'i').test(css), `index.css declares the terminal colour ${hex}`)
    const got = ratio(hex, '#08121D')
    assert.ok(got >= 4.5 && Math.abs(got - want) <= ROUND, `${hex} on term-ground: ${got.toFixed(2)}, spec says ${want}`)
  }
})
test('the plate (lintel) is built from the three plate bronzes and carries text at 4.5:1 (R-32)', () => {
  const PLATES = ['#5B4426', '#3A2B17', '#2C2112']
  for (const id of ['g1', 'g2', 'g3']) {
    const m = treat(id)
    const v = m.lintel
    assert.ok(v, `${id}: role --lintel undefined`)
    const used = [...v.matchAll(/#[0-9a-fA-F]{6}\b|var\(--([\w-]+)\)/g)].map((x) => (x[1] ? hexOf(m, x[1]) : x[0].toUpperCase())).filter((x): x is string => !!x)
    assert.ok(used.length > 0 && used.every((h) => PLATES.includes(h)), `${id}: lintel uses plate bronzes only, got ${used}`)
    for (const h of used) assert.ok(ratio('#F4F1EA', h) >= 4.5, `${id}: text #F4F1EA on plate ${h}`)
  }
  for (const [text, plate, want] of [['#F4F1EA', '#5B4426', 8.1], ['#F4F1EA', '#3A2B17', 12.11], ['#D4AF6A', '#3A2B17', 6.59], ['#D4AF6A', '#2C2112', 7.6], ['#F4F1EA', '#2C2112', 13.96]] as const)
    assert.ok(Math.abs(ratio(text, plate) - want) <= ROUND, `${text} on ${plate}`)
})
test('verdigris is a material, never text: below 4.5:1 as text on g1 and on the leaf, and in no text pair (R-33)', () => {
  for (const [name, m, ground] of [['g1 bg', treat('g1'), 'bg'], ['g3 leaf', leaf(), 'bg']] as const) {
    const got = ratio(need(m, 'verdigris', name), need(m, ground, name))
    assert.ok(got < 4.5, `${name}: ${got.toFixed(2)}`)
  }
  assert.ok(Math.abs(ratio(need(treat('g1'), 'verdigris', 'g1'), '#0D1B2A') - 3.15) <= ROUND)
  assert.ok(Math.abs(ratio(need(leaf(), 'verdigris', 'leaf'), '#ECE5D9') - 4.4) <= ROUND)
})
test('the decorative roles are named and sit in no tested pair, so a role cannot slip out by being called decorative (R-29 note)', () => {
  const DECORATIVE = ['rule', 'rule-engraved', 'leaf-rule', 'inset']
  const tested = new Set([...Object.keys(TEXT_DARK), ...Object.keys(TEXT_DAY), ...Object.keys(TEXT_LEAF), 'hallmark', 'on-action', 'on-status', 'hover', 'sidebar', 'nav-active-bg', 'bg', 'surface', 'iron', 'stone', 'action', 'attention', 'error', 'success'])
  assert.deepEqual(DECORATIVE.filter((r) => tested.has(r)), [])
  assert.deepEqual([...new Set(DECORATIVE)].sort(), ['inset', 'leaf-rule', 'rule', 'rule-engraved'])
})

// --- R-34 generic themes, existing 4.5:1 pairs for every id -------------------------------------------------------
const PAIRS: [string[], string[]][] = [
  [['text', 'text-secondary', 'action', 'attention', 'error', 'success'], ['bg', 'surface']],
  [['text', 'text-secondary'], ['sidebar', 'hover']],
  [['text'], ['nav-active-bg']],
  [['on-action'], ['action', 'action-hover']],
  [['on-status'], ['attention', 'error', 'success']],
]
const mustPass = (id: string, v: Vars, skip: string[] = []) => {
  for (const [texts, grounds] of PAIRS)
    for (const t of texts)
      for (const g of grounds.filter((x) => !skip.includes(x))) {
        const [a, b] = [need(v, t, id), need(v, g, id)]
        assert.ok(ratio(a, b) >= 4.5, `${id} ${t} on ${g}: ${ratio(a, b).toFixed(2)}`)
      }
}
for (const { id } of THEMES) {
  test(`${id}: every text role is at least 4.5:1 on its grounds`, () => mustPass(id, treat(id)))
}
test('g3 leaf: every text role is at least 4.5:1 on its grounds', () => mustPass('g3 leaf', leaf(), ['sidebar', 'action-hover'])) // a leaf holds no sidebar, and no spec value for its action-hover

for (const { id } of THEMES) {
  test(`${id}: the hallmark rim is at least 3:1 on bg and surface, and diff tints keep 4.5:1 for text (R-34, R-31)`, () => {
    const m = treat(id)
    for (const g of ['bg', 'surface']) assert.ok(ratio(need(m, 'hallmark', id), need(m, g, id)) >= 3, `${id} hallmark on ${g}: ${ratio(need(m, 'hallmark', id), need(m, g, id)).toFixed(2)}`)
    for (const [role, base] of [['diff-old', 'error'], ['diff-new', 'success']] as const) {
      const t = tint8(m, role, id)
      assert.equal(t.slice(0, 7), need(m, base, id), `${id} --${role} is the --${base} colour`)
      assert.ok(ratioOnTint(need(m, 'text', id), t, need(m, 'surface', id)) >= 4.5, `${id} text on ${role}`)
    }
  })
}
test('generic themes do not take hallmark from card-edge, which fails 3:1 (R-34)', () => {
  for (const id of ['light', 'tokyo', 'dracula', 'solarized']) {
    const m = treat(id)
    assert.ok(ratio(need(m, 'card-edge', id), need(m, 'surface', id)) < 3, `${id} card-edge`)
    assert.notEqual(hexOf(m, 'hallmark'), hexOf(m, 'card-edge'), id)
  }
})

// --- R-27 drift against docs/brand/palette.css --------------------------------------------------------------------
const norm = (s: string) => s.replace(/\s+/g, ' ').replace(/#[0-9a-fA-F]{3,8}\b/g, (h) => h.toUpperCase()).trim()
const scale = (n: string) => [50, 100, 200, 300, 400, 500, 600, 700, 800, 900].map((s) => `${n}-${s}`)
const SHARED_BASE = ['brand', 'ochre', 'grey-warm', 'grey-cool'].flatMap(scale)
const THEME_BASE = ['bg', 'surface', 'sidebar', 'border', 'card-edge', 'text', 'text-secondary', 'logo', 'action', 'action-hover', 'action-pressed', 'focus-ring', 'on-action', 'disabled-bg', 'disabled-text', 'nav-active-bg', 'nav-active-bar', 'attention', 'error', 'success', 'on-status', 'shadow-1', 'shadow-2', 'shadow-3']
const SHARED_ADDED = ['verdigris', 'plate-1', 'plate-2', 'plate-3', 'term-ground', 'leaf-ground', 'leaf-inset', 'leaf-rule']
const THEME_ADDED = ['bronze', 'gold', 'inlay', 'rule-engraved', 'rule-under', 'lintel']
const palette = (sel: string) => declsOf(paletteCss, sel)

test('the palette amendment adds exactly the listed keys and no other (R-27, D-2)', () => {
  assert.deepEqual(Object.keys(palette(':root')).sort(), [...SHARED_BASE, ...SHARED_ADDED].sort())
  for (const sel of ['html[data-theme=forge]', 'html[data-theme=parchment]'])
    assert.deepEqual(Object.keys(palette(sel)).sort(), [...THEME_BASE, ...THEME_ADDED].sort(), sel)
})
test('the shared block carries the P-5 values (R-27)', () => {
  const p = palette(':root')
  const want: Vars = { verdigris: '#4A7068', 'plate-1': '#5B4426', 'plate-2': '#3A2B17', 'plate-3': '#2C2112', 'term-ground': '#08121D', 'leaf-ground': '#ECE5D9', 'leaf-inset': '#F4EFE6', 'leaf-rule': '#D5CDC0' }
  for (const [k, hex] of Object.entries(want)) assert.equal(p[k]?.toUpperCase(), hex, `--${k}`)
})
test('forge equals g1 and parchment equals g2 for every key the palette defines; the shared keys match the tokens (R-27)', () => {
  for (const [sel, id] of [['html[data-theme=forge]', 'g1'], ['html[data-theme=parchment]', 'g2']] as const) {
    const p = palette(sel)
    const t = treat(id)
    assert.ok(Object.keys(p).length > 0, `${sel} is in palette.css`)
    for (const [k, v] of Object.entries(p)) assert.equal(norm(t[k] ?? '(undefined)'), norm(v), `--${k}: palette ${sel} vs index.css ${id}`)
  }
  const shared = palette(':root')
  assert.equal(shared['leaf-ground']?.toUpperCase(), hexOf(leaf(), 'bg'))
  assert.equal(shared['leaf-inset']?.toUpperCase(), hexOf(leaf(), 'surface'))
  assert.equal(shared['leaf-rule']?.toUpperCase(), hexOf(leaf(), 'rule'))
  assert.equal(shared.verdigris?.toUpperCase(), hexOf(treat('g1'), 'verdigris'))
  assert.equal(shared['term-ground']?.toUpperCase(), hexOf(treat('g1'), 'term-ground'))
})
test('--rule-under is #08121D on forge/g1 and #FFFFFF on parchment/g2, palette and tokens alike (R-27)', () => {
  for (const [sel, id, hex] of [['html[data-theme=forge]', 'g1', '#08121D'], ['html[data-theme=parchment]', 'g2', '#FFFFFF']] as const) {
    assert.equal(palette(sel)['rule-under']?.toUpperCase(), hex, sel)
    assert.equal(hexOf(treat(id), 'rule-under'), hex, id)
  }
})
test('the g3 leaf re-declares --rule-engraved so it resolves with the leaf colours; --lintel need not (R-28b)', () => {
  const l = declsOf(css, LEAF)
  assert.equal(norm(l['rule-engraved'] ?? '(undefined)'), '0 0 0 1px var(--rule), 0 1px 0 1px var(--rule-under)')
  assert.equal(l.lintel, undefined)
})
test('palette.md carries the edge rule: full edge for frames, hairlines for lists, bands and side panels (R-27, C-AR-1)', () => {
  assert.match(paletteMd, /full edge/i)
  assert.match(paletteMd, /hairlines/i)
})

// --- M-2 (PR 1 review): the engraved rule's lower line on every theme the shell can wear -------------------------
test('light, tokyo, dracula and solarized declare their own --rule-under, the theme ground, so --rule-engraved never draws the forge colour on them (M-2, C-AR-2)', () => {
  for (const id of ['light', 'tokyo', 'dracula', 'solarized']) {
    const own = declsOf(css, `html[data-theme=${id}]`)
    assert.ok(own['rule-under'] !== undefined, `${id}: --rule-under is inherited from :root, not declared`)
    assert.equal(hexOf(own, 'rule-under')?.toUpperCase(), hexOf(own, 'bg')?.toUpperCase(), `${id}: --rule-under is the theme's --bg`)
  }
})
test('g1, g2 and g3 keep their rule-under: forge #08121D, parchment #FFFFFF, leaf #FFFFFF (M-2)', () => {
  assert.equal(hexOf(treat('g1'), 'rule-under'), '#08121D')
  assert.equal(hexOf(treat('g3'), 'rule-under'), '#08121D')
  assert.equal(hexOf(treat('g2'), 'rule-under'), '#FFFFFF')
  assert.equal(hexOf(leaf(), 'rule-under'), '#FFFFFF')
})

// --- ST-230 the type scale ----------------------------------------------------------------------------------------
test('the scale has six sizes: 13 px at least, secondary 14, running text 15 to 16, each step larger (ST-230 R-2)', () => {
  const size = (t: string) => Number(new RegExp(`--text-${t}:\\s*([\\d.]+)px`).exec(css)?.[1])
  const [xs, sm, base, lg, xl, xxl] = ['xs', 'sm', 'base', 'lg', 'xl', '2xl'].map(size)
  assert.ok(xs >= 13 && sm >= 14 && base >= 15 && base <= 16, `xs ${xs}, sm ${sm}, base ${base}`)
  assert.ok(xs < sm && sm < base && base < lg && lg < xl && xl < xxl, [xs, sm, base, lg, xl, xxl].join(' < '))
})

test('both Alegreya families are enlarged to the x-height of a usual interface font, the others are not (ST-230 R-1)', () => {
  const faces = [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map((m) => ({ family: /font-family:\s*'([^']+)'/.exec(m[1])![1], adjust: /size-adjust:\s*([\d.]+)%/.exec(m[1])?.[1] }))
  assert.equal(faces.length, 10)
  for (const f of faces) assert.equal(f.adjust, f.family.startsWith('Alegreya') ? '112' : undefined, f.family)
})
