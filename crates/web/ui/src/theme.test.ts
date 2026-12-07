// Theme and font preferences. Run: node --test src/
import assert from 'node:assert/strict'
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
