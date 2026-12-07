// Theme and font preferences. Run: node --test src/
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { applyPrefs, pref, setPref } from './theme.ts'

const mem = (init: Record<string, string> = {}) => ({ getItem: (k: string) => init[k] ?? null, setItem: (k: string, v: string) => void (init[k] = v) })
const root = () => ({ dataset: {} as Record<string, string | undefined> })

test('startup sets the stored theme and font on the root, defaults when nothing valid is stored', () => {
  const r = root()
  applyPrefs(r, mem({ theme: 'dracula', font: 'plex' }))
  assert.deepEqual(r.dataset, { theme: 'dracula', font: 'plex' })
  applyPrefs(r, mem({ theme: 'neon', font: '' }))
  assert.deepEqual(r.dataset, { theme: 'light', font: 'inter' })
  assert.equal(pref(undefined, 'theme'), 'light')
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
const vars = (theme: string) => Object.fromEntries([...css.match(new RegExp(`html\\[data-theme=${theme}\\] \\{[^}]*\\}`))![0].matchAll(/--([\w-]+): (#[0-9a-f]{6})/g)].map((m) => [m[1], m[2]]))
const lum = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((n, c, i) => n + c * [0.2126, 0.7152, 0.0722][i], 0)
const ratio = (a: string, b: string) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }

test('text shades of every non-light theme reach WCAG AA (4.5:1) on page, card and hover surfaces', () => {
  for (const theme of ['tokyo', 'dracula', 'solarized']) {
    const v = vars(theme)
    for (const text of ['z500', 'z600', 'z700', 'z800', 'z900'])
      for (const ground of ['bg', 'card', 'z100']) assert.ok(ratio(v[text], v[ground]) >= 4.5, `${theme} ${text} on ${ground}: ${ratio(v[text], v[ground]).toFixed(2)}`)
  }
})
