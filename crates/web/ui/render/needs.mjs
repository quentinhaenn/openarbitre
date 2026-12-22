// ST-232. Run after the UI build: Needs you on the labelled fixture. No engine, no network.
import assert from 'node:assert/strict'
import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { cleanup, connect, findChrome, launchChrome, openPage, serveDist } from './check.mjs'

const out = process.argv[2] ?? mkdtempSync(join(tmpdir(), 'anvil-needs-'))
const server = await serveDist(fileURLToPath(new URL('../../dist', import.meta.url)))
const chrome = await launchChrome(findChrome())
const cdp = await connect(chrome.wsUrl)
try {
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    const p = await openPage(cdp, server.url, out)
    await p.setViewport(w, h)
    await p.goto('#/cockpit?m=fixture')
    assert.ok(await p.waitFor(() => document.querySelectorAll('[data-group]').length === 3, 8000), 'three groups')
    const got = await p.evaluate(() => ({
      groups: [...document.querySelectorAll('[data-group]')].map((e) => [e.dataset.group, e.querySelector('h2').innerText.replace(/\s+/g, ' ').toLowerCase()]),
      order: [...document.querySelectorAll('[data-rows] > *')].filter((e) => e.matches('[data-group]') || e.querySelector('article')).map((e) => e.dataset.group ?? '.').join(''),
      why: [...document.querySelectorAll('article[data-nature]')].filter((e) => !e.querySelector('[data-why]')?.innerText.trim() && !e.querySelector('dl')).map((e) => e.innerText.slice(0, 80)),
      diagnoses: [...document.querySelectorAll('[data-diagnosis]')].map((e) => [e.dataset.diagnosis, [...e.querySelectorAll('li a')].map((a) => a.getAttribute('href')), !!e.querySelector('[data-clears]')?.innerText.trim()]),
      critical: document.querySelector('[data-rows] article')?.innerText.includes('Critical'),
      generic: /Your verdict is recorded for the session|It stays on this step\.(\s|$)/.test(document.querySelector('[data-rows]').innerText),
      over: document.documentElement.scrollWidth - innerWidth,
      title: document.querySelector('main h2, main h3')?.innerText,
    }))
    assert.deepEqual(got.groups, [['now', 'blocks work now · 7'], ['you', 'waits for you · 6'], ['tidy', 'records to tidy · 4']])
    assert.match(got.order, /^now\.+you\.+tidy\.+$/, 'each group is followed by its entries')
    assert.deepEqual(got.why, [], 'every entry says why it is there')
    assert.deepEqual(got.diagnoses, [
      ['passed', ['#/roadmap?g=FX-9'], true],
      ['blocked', ['#/roadmap?g=FX-10'], true],
      ['unreadable', ['#/roadmap?g=FX-11', '#/roadmap?g=FX-12'], true],
    ])
    assert.equal(got.critical, true, 'the critical request comes first')
    assert.equal(got.generic, false, 'no generic line on a declared step')
    assert.equal(got.over, 0, 'no horizontal overflow')
    p.save(`needs-${w}.png`, await p.screenshot())
    // R-8: a typed note survives while the list is read again
    const kept = await p.evaluate(async () => {
      const open = [...document.querySelectorAll('[data-rows] button')].find((b) => b.innerText.trim() === 'Resume')
      open?.click()
      await new Promise((r) => setTimeout(r, 300))
      const t = document.querySelector('[data-rows] textarea, [data-rows] input[type=text], [data-rows] input:not([type])')
      if (!t) return 'no note field'
      t.focus()
      Object.getOwnPropertyDescriptor(Object.getPrototypeOf(t), 'value').set.call(t, 'my note')
      t.dispatchEvent(new Event('input', { bubbles: true }))
      window.dispatchEvent(new Event('focus'))
      await new Promise((r) => setTimeout(r, 1500))
      return document.contains(t) && t.value
    })
    assert.equal(kept, 'my note')
    await p.close()
  }
  console.log(`PASS ST-232 needs you\nscreenshots: ${out}`)
} finally {
  await cleanup({ chrome, cdp, server })
}
