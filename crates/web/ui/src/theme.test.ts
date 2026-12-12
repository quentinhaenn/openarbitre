// Theme and font preferences. Run: node --test src/
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { applyPrefs, pref, setPref, THEMES } from './theme.ts'

const mem = (init: Record<string, string> = {}) => ({ getItem: (k: string) => init[k] ?? null, setItem: (k: string, v: string) => void (init[k] = v) })
const root = () => ({ dataset: {} as Record<string, string | undefined> })

test('startup sets the stored theme and font on the root, defaults when nothing valid is stored', () => {
  const r = root()
  applyPrefs(r, mem({ theme: 'dracula', font: 'plex' }))
  assert.deepEqual(r.dataset, { theme: 'dracula', font: 'plex' })
  applyPrefs(r, mem({ theme: 'neon', font: '' }))
  assert.deepEqual(r.dataset, { theme: 'parchment', font: 'inter' })
  assert.equal(pref(undefined, 'theme'), 'parchment')
})

test('choosing a theme sets the attribute and persists it; an unknown id changes nothing', () => {
  const r = root()
  const store = mem()
  setPref('theme', 'tokyo', r, store)
  assert.equal(r.dataset.theme, 'tokyo')
  assert.equal(store.getItem('theme'), 'tokyo')
  setPref('theme', 'neon', r, store)
  assert.equal(r.dataset.theme, 'tokyo')
  assert.equal(store.getItem('theme'), 'tokyo')
})

const css = readFileSync(new URL('./index.css', import.meta.url), 'utf8')
const vars = (theme: string) => Object.fromEntries([...css.match(new RegExp(`html\\[data-theme=${theme}\\] \\{[^}]*\\}`))![0].matchAll(/--([\w-]+): (#[0-9a-fA-F]{6})/g)].map((m) => [m[1], m[2]]))
const lum = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((n, c, i) => n + c * [0.2126, 0.7152, 0.0722][i], 0)
const ratio = (a: string, b: string) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }

const PAIRS: [string[], string[]][] = [
  [['text', 'text-secondary', 'action', 'attention', 'error', 'success'], ['bg', 'surface']],
  [['text', 'text-secondary'], ['sidebar', 'hover']],
  [['text'], ['nav-active-bg']],
  [['on-action'], ['action', 'action-hover']],
  [['on-status'], ['attention', 'error', 'success']],
]
for (const { id } of THEMES) {
  test(`${id}: every text role is at least 4.5:1 on its grounds`, () => {
    const v = vars(id)
    for (const [texts, grounds] of PAIRS)
      for (const t of texts)
        for (const g of grounds) {
          assert.ok(v[t] && v[g], `${id} defines --${t} and --${g}`)
          assert.ok(ratio(v[t], v[g]) >= 4.5, `${id} ${t} on ${g}: ${ratio(v[t], v[g]).toFixed(2)}`)
        }
  })
}

test('components name colours by role, never by palette, and no text is bold (docs/brand/palette.md)', () => {
  const src = new URL('./', import.meta.url)
  const files = (readdirSync(src, { recursive: true }) as string[]).filter((f) => /\.tsx?$/.test(f) && !f.includes('.test.'))
  const banned = /\b(zinc|gray|slate|neutral|stone|indigo|amber|rose|red|emerald|green|sky|blue|violet|yellow|orange|teal)-\d+|\b(bg|text|ring|border|fill)-white\b|--color-white|\bfont-(semi)?bold\b/
  assert.deepEqual(files.filter((f) => banned.test(readFileSync(new URL(f, src), 'utf8'))), [])
})
