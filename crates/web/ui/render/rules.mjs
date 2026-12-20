// Render rules, PR 1 (ST-203 R-28, R-39, R-42, R-67). Written by the story session: a coder never edits this file
// (guard: `git diff --name-only` on return, plus the literals pinned in src/guards.test.ts). Plumbing is render/check.mjs.
//
// A rule is `{ id, run(page) }`; `run` throws an Error with a one-line reason to fail. Every threshold is a named
// constant below; waits poll to a deadline, never a fixed sleep.
//
// The `page` API check.mjs must implement (one CDP target, fresh load per rule):
//   page.goto(hash)              load `<base>/<hash>` (e.g. '#/settings'), return after document.fonts.ready and no pending navigation
//   page.evaluate(fn, arg)       run `fn(arg)` in the page (awaited, JSON in and out), return its value
//   page.waitFor(fn, ms, arg)    poll `fn(arg)` in the page until truthy or `ms` elapse; return the last value
//   page.screenshot()            PNG as a Buffer (Page.captureScreenshot)
//   page.setViewport(w, h)       Emulation.setDeviceMetricsOverride, scale 1, mobile false
//   page.setTheme(id)            set `data-theme` on <html> (g1|g2|g3)
//   page.emulateMedia(features)  Emulation.setEmulatedMedia, e.g. { 'prefers-reduced-motion': 'reduce' }
//   page.addInitScript(src)      run `src` in every new document before its scripts (Page.addScriptToEvaluateOnNewDocument)
//   page.save(name, png)         write a screenshot into the runner's mkdtemp directory (never committed)

export const TREATMENTS = ['g3', 'g1', 'g2']
export const VIEWPORTS = { 1440: 900, 390: 844 } // width -> height (R-67)
export const SETTINGS = '#/settings'
export const COCKPIT = '#/cockpit'

export const BODY_BG = { g1: 'rgb(10, 22, 34)', g3: 'rgb(10, 22, 34)', g2: 'rgb(236, 229, 217)' } // R-28 (#0A1622, #ECE5D9)
export const LEAF_RULE_ENGRAVED = '0 0 0 1px #D5CDC0, 0 1px 0 1px #FFFFFF' // R-28b: --rule-engraved on a g3 leaf (#D5CDC0 rule, #FFFFFF rule-under)
export const FONT_FACES = 10 // R-39: faces declared in index.css, all must load
export const FONT_DEADLINE_MS = 5000 // R-39: deadline for the ten loads
export const MIN_DISTINCT_COLOURS = 5 // R-67: an image needs MORE than this many distinct sampled colours
export const SAMPLE_GRID = 40 // R-67: pixels sampled per axis
export const ANIM_START_MS = 50 // R-43 (PR 2): a moment animation is running within this
export const ANIM_END_MS = 700 // R-43 (PR 2): and none left after this
export const LIVE_REGION_MS = 500 // R-52 (PR 2)
export const SCROLL_TOL_PX = 2 // R-56 (PR 2)
export const LAYOUT_TOL_PX = 1 // R-62 (PR 2)

const fail = (msg) => { throw new Error(msg) }
const eq = (got, want, what) => got === want || fail(`${what}: got ${got}, want ${want}`)

async function inEach(page, hash, each) {
  for (const t of TREATMENTS) for (const [w, h] of Object.entries(VIEWPORTS)) {
    await page.setViewport(Number(w), h)
    await page.goto(hash)
    await page.setTheme(t)
    await each(t, Number(w))
  }
}

export const RULES = [
  { id: 'R-28', // body ground per treatment, #/settings at 1440
    async run(page) {
      await page.setViewport(1440, VIEWPORTS[1440])
      for (const t of TREATMENTS) {
        await page.goto(SETTINGS)
        await page.setTheme(t)
        const bg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor)
        eq(bg, BODY_BG[t], `body background in ${t}`)
      }
    } },

  { id: 'R-28b', // --rule-engraved resolves with the leaf's local colours inside a g3 .leaf, not the chrome's
    async run(page) {
      await page.setViewport(1440, VIEWPORTS[1440])
      await page.goto(SETTINGS)
      await page.setTheme('g3')
      const read = await page.evaluate(() => {
        const norm = (s) => s.replace(/\s+/g, ' ').replace(/#[0-9a-f]{3,8}\b/gi, (h) => (h.length === 4 ? '#' + [...h.slice(1)].map((c) => c + c).join('') : h).toUpperCase()).trim()
        const div = document.createElement('div')
        div.className = 'leaf'
        document.body.appendChild(div)
        const out = { leaf: norm(getComputedStyle(div).getPropertyValue('--rule-engraved')), html: norm(getComputedStyle(document.documentElement).getPropertyValue('--rule-engraved')) }
        div.remove()
        return out
      })
      eq(read.leaf, LEAF_RULE_ENGRAVED, '--rule-engraved on a g3 .leaf')
      read.html !== read.leaf || fail(`--rule-engraved on <html> equals the leaf value (${read.html}): the chrome must keep its own colours`)
    } },

  { id: 'R-39', // the ten faces really load, under the product CSP, no violation
    async run(page) {
      await page.addInitScript('window.__csp=[];addEventListener("securitypolicyviolation",e=>window.__csp.push(e.violatedDirective+" "+e.blockedURI))')
      await page.setViewport(1440, VIEWPORTS[1440])
      await page.goto(SETTINGS)
      const faces = await page.waitFor(async (n) => {
        const all = [...document.fonts]
        await Promise.allSettled(all.map((f) => f.load()))
        return all.length === n && all.every((f) => f.status === 'loaded') ? all.length : -all.filter((f) => f.status !== 'loaded').length - 1
      }, FONT_DEADLINE_MS, FONT_FACES)
      eq(faces, FONT_FACES, 'FontFace entries with status loaded')
      const csp = await page.evaluate(() => window.__csp)
      eq(csp.length, 0, `securitypolicyviolation events (${csp.join('; ')})`)
    } },

  { id: 'R-42', // compiled CSS never loops
    async run(page) {
      await page.goto(SETTINGS)
      const bad = await page.evaluate(() => {
        const out = []
        const walk = (rules) => { for (const r of rules) { if (r.style?.animationIterationCount?.includes('infinite')) out.push(r.selectorText); if (r.cssRules) walk(r.cssRules) } }
        for (const s of document.styleSheets) walk(s.cssRules)
        return out
      })
      eq(bad.length, 0, `rules with animation-iteration-count: infinite (${bad.join(', ')})`)
    } },

  { id: 'R-67', // screenshots of Settings (3 treatments x 2 widths) and Cockpit (g3), none blank
    async run(page) {
      const shoot = async (name, t, w) => {
        const png = await page.screenshot()
        const colours = await page.evaluate(async ([b64, grid]) => {
          const bmp = await createImageBitmap(new Blob([Uint8Array.from(atob(b64), (ch) => ch.charCodeAt(0))], { type: 'image/png' }))
          const c = new OffscreenCanvas(bmp.width, bmp.height)
          const g = c.getContext('2d'); g.drawImage(bmp, 0, 0)
          const seen = new Set()
          for (let i = 0; i < grid; i++) for (let j = 0; j < grid; j++) seen.add(g.getImageData(Math.floor((i + 0.5) * bmp.width / grid), Math.floor((j + 0.5) * bmp.height / grid), 1, 1).data.join(','))
          return seen.size
        }, [png.toString('base64'), SAMPLE_GRID])
        colours > MIN_DISTINCT_COLOURS || fail(`${name}-${t}-${w}.png has ${colours} distinct colours, need more than ${MIN_DISTINCT_COLOURS}`)
        await page.save(`${t}-${w}-${name}.png`, png)
      }
      await inEach(page, SETTINGS, (t, w) => shoot('settings', t, w))
      for (const w of Object.keys(VIEWPORTS)) {
        await page.setViewport(Number(w), VIEWPORTS[w]); await page.goto(COCKPIT); await page.setTheme('g3')
        await shoot('cockpit', 'g3', Number(w))
      }
    } },
]
