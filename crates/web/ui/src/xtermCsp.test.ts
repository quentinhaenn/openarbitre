import assert from 'node:assert/strict'
import { test } from 'node:test'
import { adoptStyles, restoreStyles } from './xtermCsp.ts'

const css: string[] = []
class FakeSheet {
  replaceSync(c: string) {
    css.push(c)
  }
}
const fakeDoc = () => {
  const d: Record<string, unknown> = {
    adoptedStyleSheets: [],
    createElement: (tag: string) => ({ tag, remove() {} }),
  }
  return d as unknown as Document & { adoptedStyleSheets: unknown[] }
}
const setup = () => {
  const d = fakeDoc()
  const original = d.createElement
  Object.assign(globalThis, { document: d, CSSStyleSheet: FakeSheet })
  return { d, original }
}

test('install_twice_patches_once', () => {
  const { d } = setup()
  adoptStyles()
  adoptStyles()
  d.createElement('style')
  assert.equal(d.adoptedStyleSheets.length, 1)
  restoreStyles()
})

test('a_style_element_feeds_a_sheet', () => {
  const { d } = setup()
  adoptStyles()
  const el = d.createElement('style')
  el.textContent = 'a{}'
  assert.deepEqual(css.slice(-1), ['a{}'])
  assert.equal(el.textContent, '')
  restoreStyles()
})

test('remove_drops_the_sheet', () => {
  const { d } = setup()
  adoptStyles()
  const el = d.createElement('style')
  el.remove()
  assert.equal(d.adoptedStyleSheets.length, 0)
  restoreStyles()
})

test('restore_puts_the_original_back', () => {
  const { d, original } = setup()
  adoptStyles()
  d.createElement('style')
  restoreStyles()
  assert.equal(d.createElement, original)
  assert.equal(d.adoptedStyleSheets.length, 0)
  adoptStyles()
  d.createElement('style')
  assert.equal(d.adoptedStyleSheets.length, 1, 'it can be installed again')
  restoreStyles()
})
