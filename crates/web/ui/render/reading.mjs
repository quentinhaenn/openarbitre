// ST-220. Run after the UI build. Uses the same isolated, read-only fixture server as check.mjs.
import { cleanup, connect, findChrome, launchChrome, openPage, serveDist, shots } from './check.mjs'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'
import assert from 'node:assert/strict'
import { darkest, decodePng, luminance, ratio } from './contrast.mjs'

const started = {}
const dir = shots('reading')
console.log(dir)
try {
  started.server = await serveDist(fileURLToPath(new URL('../../dist/', import.meta.url)))
  started.chrome = await launchChrome(findChrome())
  started.cdp = await connect(started.chrome.wsUrl)
  const p = await openPage(started.cdp, started.server.url.replace('127.0.0.1', 'localhost'), dir)
  const wait = async (fn, why) => assert.ok(await p.waitFor(fn, 3500), why)
  // bounded: an animation inside a closed <details> reports finished but never settles its promise
  const settle = () => p.evaluate(() => Promise.race([Promise.all(document.getAnimations().filter(a => a.effect.getTiming().iterations === 1).map(a => a.finished.catch(() => {}))), new Promise(r => setTimeout(r, 2000))]).then(() => true))
  const shot = async name => (await settle(), p.save(name + '.png', await p.screenshot()))
  // ST-242: one decision at a time, reached from its row of the summary
  const decision = async (n) => {
    if (await p.evaluate(() => !!document.querySelector('article'))) await p.evaluate(() => [...document.querySelectorAll('.fr button')].find((b) => b.textContent.startsWith('Back to the summary')).click())
    await wait(() => document.querySelectorAll('.purpose a').length === 2, 'the summary')
    await p.evaluate((i) => document.querySelectorAll('.purpose a')[i].click(), n)
    await wait(() => !!document.querySelector('article'), 'one decision')
  }
  const summary = async () => {
    await p.evaluate(() => [...document.querySelectorAll('.fr button')].find((b) => b.textContent.startsWith('Back to the summary'))?.click())
    await wait(() => document.querySelectorAll('.purpose a').length === 2, 'the summary')
  }
  for (const [w, h] of [[1920, 1080], [1440, 900], [1366, 768], [1024, 768], [390, 844]]) {
    await p.setViewport(w, h)
    await p.goto('#/review?sel=f476')
    await wait(() => document.querySelectorAll('.purpose a').length === 2, 'two decisions')
    await p.evaluate(() => document.fonts.ready.then(() => true))
    await shot('review-' + w)
    assert.ok(await p.evaluate(() => document.querySelector('.dock').getBoundingClientRect().height <= 56), `single compact status row at ${w}`)
    await p.evaluate(() => document.querySelector('nav[aria-label="Places"] button').click())
    await wait(() => {
      const r = document.querySelector('[role="menu"][aria-label="More"]')?.getBoundingClientRect()
      return r?.height > 0 && r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight
    }, 'More menu stays in view')
    await p.evaluate(() => document.querySelector('nav[aria-label="Places"] button').focus())
    await p.press('ArrowDown')
    await wait(() => document.activeElement === document.querySelector('[role="menuitem"]'), 'More enters the first item')
    await p.press('ArrowUp')
    await wait(() => document.activeElement === document.querySelector('[role="menuitem"]:last-child'), 'More wraps to last item')
    await shot('menu-' + w)
    await p.press('Escape')
    await wait(() => document.activeElement?.matches('nav[aria-label="Places"] button[aria-expanded="false"]'), 'More returns focus')
    assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'no horizontal overflow')
    if (w === 1440) assert.ok(await p.evaluate(() => document.querySelector('.purpose a').getBoundingClientRect().top < document.querySelector('.dock').getBoundingClientRect().top), 'the first decision is in the first screen')
    await wait(() => !!document.querySelector('.alert button[aria-controls="ins"]'), 'open proof directly from alert')
    await p.evaluate(() => { const trigger = document.querySelector('.alert button[aria-controls="ins"]'); trigger.focus(); trigger.click() })
    await wait(() => !!document.querySelector('.ins .ln.hit'), 'cited lines rendered')
    await settle()
    assert.ok(await p.evaluate(() => {
      const row = document.querySelector('.itabs').getBoundingClientRect()
      return [...document.querySelectorAll('.itabs button')].every(b => {
        const r = b.getBoundingClientRect()
        return r.top >= row.top && r.bottom <= row.bottom && r.right <= innerWidth
      })
    }), 'all evidence controls fit the toolbar')
    await shot('inspect-' + w)
    assert.ok(await p.evaluate(() => document.querySelector('.ins .ln.hit').getBoundingClientRect().top < innerHeight), 'cited passage visible')
    await p.evaluate(() => document.querySelector('[aria-label="Next proof"]').click())
    await wait(() => document.querySelector('.itabs')?.textContent.includes('source 2 of'), 'next proof by mouse')
    await p.evaluate(() => document.querySelector('[aria-label="Previous proof"]').click())
    await wait(() => document.querySelector('.itabs')?.textContent.includes('source 1 of'), 'previous proof by mouse')
    if (w >= 1440) assert.ok(await p.evaluate(() => document.querySelector('.ins').getBoundingClientRect().width >= innerWidth * .4), 'source reader gets at least 40%')
    if (w === 390) assert.ok(await p.evaluate(() => { const r = document.querySelector('.mnext .next')?.getBoundingClientRect(); return !!r && r.height > 0 }), 'the next step stays reachable on a phone')
    assert.ok(await p.evaluate(() => !document.querySelector('.ev.here .code')), 'no repeated source under active claim')
    await p.press(']')
    await wait(() => document.querySelector('.itabs')?.textContent.includes('2 of'), 'next proof')
    await p.press('[')
    await wait(() => !!document.querySelector('.ins .ln.hit'), 'previous proof')
    await p.press('Escape')
    await wait(() => !document.querySelector('.ins') && !!document.activeElement?.closest('.alert'), 'return focus to alert')
    const questions = []
    for (const n of [1, 0]) {
      await decision(n)
      assert.ok(await p.evaluate(() => Array.from(document.querySelectorAll('.ba > div')).every(el => {
        const css = getComputedStyle(el)
        return css.borderLeftWidth === '0px' && css.borderTopWidth === '1px'
      })), 'before and after have a single top rule')
      questions.unshift(await p.evaluate(() => document.querySelectorAll('article .questions li').length))
    }
    assert.deepEqual(questions, [3, 1])
    await p.evaluate(() => document.querySelector('.questions').scrollIntoView())
    await shot('questions-' + w)
    await summary()
    await p.evaluate(() => document.querySelector('.file-diff > summary').click())
    await wait(() => !!document.querySelector('.fdiff[open] .ln'), 'first file expanded')
    await p.evaluate(() => document.querySelector('.file-diff').scrollIntoView())
    await shot('diff-' + w)
    assert.deepEqual(await p.evaluate(() => Array.from(document.querySelectorAll('.fdiff[open] .ln:is(.del,.add) .n'), n => +n.textContent)), [68,69,68,69,71,72,73,74,75,76,77,78,71])
    await p.evaluate(() => document.querySelector('.fdiff[open] .windows summary').click())
    await wait(() => document.querySelectorAll('.fdiff[open] .windows .ln').length === 71, 'original context available')
    await p.evaluate(() => {
      const file = document.querySelectorAll('.fdiff > summary')[1]
      file.scrollIntoView({ block: 'center' })
      file.focus()
      file.click()
    })
    await wait(() => {
      const r = document.querySelectorAll('.fdiff > summary')[1].getBoundingClientRect()
      return r.top >= document.querySelector('main').getBoundingClientRect().top && r.bottom < innerHeight
    }, 'new file heading remains visible after collapsing a long file')
    await wait(() => document.querySelectorAll('.fdiff[open]').length === 1 && !!document.querySelectorAll('.fdiff')[1]?.open, 'one file open')
    assert.deepEqual(await p.evaluate(() => Array.from(document.querySelectorAll('.fdiff[open] .ln:is(.del,.add) .n'), n => +n.textContent)), [353,354,355,356,357,358,359,360,353,354,355,356])
    await p.evaluate(() => document.querySelectorAll('.fdiff > summary')[3].click())
    await wait(() => document.querySelectorAll('.fdiff[open] .ln.add').length === 6 && !document.querySelector('.fdiff[open] .ln.del'), 'addition-only file')
    await decision(1)
    await p.evaluate(() => document.querySelector('article .evb').click())
    await wait(() => document.querySelector('.ev.here .evb')?.getAttribute('aria-pressed') === 'true' && !!document.querySelector('.ins .ln.hit'), 'a source row opens the reader in one gesture')
    assert.match(await p.evaluate(() => document.querySelector('article .eh .ml').textContent), /1 of 1 opened/, 'opening a source counts it')
    await p.press('Escape')
    await wait(() => !document.querySelector('.ins') && document.activeElement?.classList.contains('evb'), 'Escape returns to the source row')
    for (const n of [1, 0]) {
      await decision(n)
      assert.ok(await p.evaluate(() => document.querySelectorAll('.vcons button:disabled').length === 3 && !document.querySelector('.vcons button:enabled')), 'fixture verdicts disabled')
    }
  }
  await p.setViewport(1440, 900)
  await p.goto('#/review?sel=f476')
  await wait(() => document.querySelectorAll('.purpose a').length === 2, 'keys fixture')
  await p.press('j')
  await wait(() => document.activeElement === document.querySelector('article') && /Decision 1/.test(document.activeElement.textContent), 'j from the summary lands on decision 1')
  assert.ok(await p.evaluate(() => document.querySelector('.next .nc')?.textContent.startsWith('Decision 1 · RG-ST04-5.2')), 'the next step names the first unopened source and its decision')
  await p.evaluate(() => window.scrollTo(0, 0) || document.querySelector('.fr').scrollTo(0, 0))
  assert.equal(await p.evaluate(() => document.querySelector('.ev.contradicts .role')?.title), 'This source says the opposite of the decision: look at it first.', 'a role word explains itself on hover')
  await summary()
  await p.evaluate(() => document.querySelector('[data-fold=report] > summary').click())
  await wait(() => !!document.querySelector('.legend'), 'the fold about the report')
  await p.evaluate(() => document.querySelector('.legend > summary').click())
  assert.equal(await p.evaluate(() => document.querySelectorAll('.legend[open] li').length), 5, 'the newcomer legend opens in five sentences')
  await p.evaluate(() => document.querySelector('[data-fold=report] > summary').click())
  await decision(0)
  await p.press('o')
  await wait(() => document.querySelector('.ev.here')?.classList.contains('contradicts'), 'o opens the first unopened source')
  await p.press('Escape')
  await wait(() => !document.querySelector('.ins'), 'reader closed')
  await p.press('o')
  await wait(() => document.querySelector('.ev.here') === document.querySelectorAll('article .ev')[1], 'o then opens the next unopened one')
  await p.evaluate(() => document.querySelector('article .guars .insb').click())
  await wait(() => document.querySelector('.itabs')?.textContent.includes('check 1 of 1'), 'a check is counted apart from the sources')
  // a source opened while the panel is still closing stays open
  await p.evaluate(() => { dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', cancelable: true })); document.querySelector('.dock .next').click() })
  await new Promise((r) => setTimeout(r, 900))
  assert.match(await p.evaluate(() => document.querySelector('.itabs')?.textContent ?? 'closed'), /source \d+ of/, 'Escape then Next source leaves that source open')
  for (let i = 0; i < 6 && !(await p.evaluate(() => !!document.querySelector('.dock .next.done'))); i++) await p.evaluate(() => document.querySelector('.dock .next')?.click())
  await wait(() => !!document.querySelector('.dock .next.done'), 'Next source walks every source')
  assert.ok(await p.evaluate(() => { const r = document.querySelector('.ev.here').getBoundingClientRect(), f = document.querySelector('.fr').getBoundingClientRect(); return r.top >= f.top && r.bottom <= f.bottom }), 'the reading column follows the reader to decision 2')
  await p.press('Escape')
  await wait(() => !document.querySelector('.ins') && document.activeElement?.classList.contains('evb'), 'Escape falls back to the row shown when Next source is gone')
  await summary()
  await p.evaluate(() => { document.querySelector('.fr').scrollTo(0, 9e9) })
  await wait(() => /Summary.*2 decisions for you/.test(document.querySelector('.runner[data-on="true"]')?.textContent ?? ''), 'the running head names the summary')
  await p.evaluate(() => document.querySelector('.fr').scrollTo(0, 0))
  await p.press('j')
  await wait(() => /Decision 1 of 2/.test(document.querySelector('article')?.textContent ?? ''), 'j from the top again opens a decision')
  const first = await p.evaluate(() => document.querySelector('article').id)
  await p.press('j')
  await wait(() => document.activeElement === document.querySelector('article'), 'j moves to the next decision')
  assert.notEqual(await p.evaluate(() => document.querySelector('article').id), first)
  await p.press('k')
  await wait(() => document.activeElement === document.querySelector('article'), 'k moves back')
  assert.equal(await p.evaluate(() => document.querySelector('article').id), first)
  await p.evaluate(() => document.querySelector('.fr').scrollTo(0, 9e9))
  await wait(() => /Decision 1 of 2/.test(document.querySelector('.runner[data-on="true"]')?.textContent ?? ''), 'the running head follows the route')
  const late = await openPage(started.cdp, started.server.url.replace('127.0.0.1', 'localhost'), dir)
  await late.addInitScript(`{
    const Native = IntersectionObserver
    window.IntersectionObserver = class extends Native {
      constructor(cb, o) {
        const held = []
        super((es) => { held.push(...es); window.held = held.length }, o)
        window.deliver = () => { window.held = 0; cb(held.splice(0), this) }
      }
    }
  }`)
  await late.setViewport(1440, 900)
  await late.goto('#/review?sel=f476')
  assert.ok(await late.waitFor(() => window.held === 1 && document.querySelectorAll('.purpose a').length === 2, 5000), 'the late observer is in place')
  await late.evaluate(() => window.deliver())
  const scroll = (...to) => late.evaluate(async (ys) => {
    const fr = document.querySelector('.fr')
    for (const [i, y] of ys.entries()) { fr.scrollTo(0, y * fr.scrollHeight); for (let n = 0; window.held !== i + 1; n++) { if (n > 300) throw new Error(`crossing ${i + 1} never came`); await new Promise(requestAnimationFrame) } }
    window.deliver()
  }, to)
  await scroll(1)
  assert.ok(await late.waitFor(() => !!document.querySelector('.runner[data-on="true"]'), 3500), 'the running head comes with the first crossing')
  await scroll(0, 1)
  assert.ok(await late.waitFor(() => !!document.querySelector('.runner[data-on="true"]'), 1000), 'the running head follows the last of two crossings')
  await scroll(0)
  assert.ok(await late.waitFor(() => !document.querySelector('.runner[data-on="true"]'), 2000), 'and leaves at the top')
  await late.close()
  // C-AR-17: the vellum's inks keep 4.5:1 over its texture, sampled with the text hidden
  const INKS = { text: [26, 34, 42], secondary: [82, 76, 69], action: [36, 71, 108], error: [168, 18, 27], success: [44, 100, 16] }
  for (const [w, h, box] of [[1440, 900, { x0: 424, x1: 1290, y0: 90, y1: 800 }], [390, 844, { x0: 24, x1: 366, y0: 140, y1: 740 }]]) {
    await p.setViewport(w, h)
    await p.goto('#/review?sel=f476')
    await wait(() => !!document.querySelector('.folio'), 'vellum')
    await settle()
    // the vellum ends where the source column starts (ST-235 R-1)
    const right = await p.evaluate(() => document.querySelector('[data-g3] .folio').getBoundingClientRect().right)
    await p.evaluate(() => document.querySelectorAll('[data-g3] .folio *, [data-g3] .mnext').forEach((e) => { e.style.visibility = 'hidden' }))
    const ground = darkest(decodePng(await p.screenshot()), { ...box, x1: Math.min(box.x1, right - 24) })
    for (const [ink, rgb] of Object.entries(INKS)) assert.ok(ratio(luminance(rgb), ground) >= 4.5, `${ink} at ${w}: ${ratio(luminance(rgb), ground).toFixed(2)}:1 over the darkest vellum`)
  }
  await p.emulateMedia({ 'prefers-reduced-motion': 'reduce' })
  await p.goto('#/review?sel=f476')
  await wait(() => !!document.querySelector('.alert-inspect'), 'reduced motion fixture')
  await p.evaluate(() => document.querySelector('.alert-inspect').click())
  await wait(() => !!document.querySelector('.ins'), 'reduced motion inspector')
  assert.ok(await p.evaluate(() => ['.ins', '.purpose a', '.li', '.alert-inspect'].every(s => {
    const css = getComputedStyle(document.querySelector(s))
    return css.animationName === 'none' && css.transitionDuration === '0s'
  })), 'motion opted out')
  for (const id of ['atlas33', 'f477', 'x4']) {
    await p.goto('#/review?sel=' + id)
    await wait(() => !!document.querySelector('.folio'), 'fixture')
    assert.equal(await p.evaluate(() => !!document.querySelector('.alert button')), false, 'no invented contradiction')
    await shot(id)
  }
  await p.setViewport(1440, 900)
  await p.goto('#/review?sel=f476')
  await wait(() => !!document.querySelector('.folio'), 'review before a place change')
  await p.evaluate(() => [...document.querySelectorAll('nav[aria-label="Places"] a')].find((a) => a.textContent.includes('Laws')).click())
  await wait(() => document.activeElement?.matches('main h1') && document.activeElement.textContent === 'Laws', 'a new page takes the focus on its title')
  await p.goto('#/knowledge')
  await wait(() => !!document.querySelector('nav[aria-label="Places"]'), 'shell')
  await shot('knowledge')
  await p.goto('#/review?m=live')
  await wait(() => !!document.querySelector('main') && !document.querySelector('[data-g3]'), 'separate live path')
  await p.close()
  console.log('PASS ST-220')
} finally { await cleanup(started) }
