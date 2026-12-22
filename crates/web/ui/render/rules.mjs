// Render rules, PR 1 and PR 2 (ST-203 R-05, R-10, R-28, R-39, R-42..R-67). Written by the story session: a coder never edits this file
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
// PR 2 addition (the only one): page.press(key, { shift }) presses and releases a real key with Input.dispatchKeyEvent
//   (keyDown with `key`, `code`, `windowsVirtualKeyCode`, and `text` for Enter; keyUp; `shift` sets the modifier), so Tab moves
//   focus and Enter activates a link or button. Back, Forward and reload go through evaluate (history.back()), not a key chord.
// DOM hooks beyond the plain roles: the contract of 02_specs.md "Conventions". Helpers for the page live in HELPERS below,
//   injected into every document with addInitScript (window.__t); nothing there asserts.

export const TREATMENTS = ['g3', 'g1', 'g2']
export const VIEWPORTS = { 1440: 900, 390: 844 } // width -> height (R-67)
export const SETTINGS = '#/settings'
export const COCKPIT = '#/cockpit'

export const BODY_BG = { g1: 'rgb(10, 22, 34)', g3: 'rgb(10, 22, 34)', g2: 'rgb(236, 229, 217)' } // R-28 (#0A1622, #ECE5D9)
export const BACKGROUND_POLL = '/api/|/favicon' // R-52: GETs under /api/ are the store's retry polls while the engine is down; the action's own requests are the non-GET fetches and any non-/api resource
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
export const DOM_DEADLINE_MS = 3000 // PR 2: polled deadline for an element or a state to appear
export const SETTLE_MS = 500 // R-49, R-50: wait after load before reading errors and text
export const FONT_FLOOR_PX = 13 // R-39b
export const GUTTER_FLOOR_PX = 12 // R-39b: inside [data-gutter]
export const LEAF_MAX_PX = 860 // R-28c
export const PAGE_PAD_MAX_PX = 32 // R-28c, R-47, R-63: the page padding a full-width block may lose at 390
export const HEADER_MAX_PX = 160 // R-64
export const TOUCH_H_PX = 44 // R-62
export const TOUCH_W_PX = 72 // R-62
export const BAR_ENTRIES = 5 // R-62
export const BUBBLE_CORNER_PX = 80 // R-47
export const FOCUS_MIN_PX = 2 // R-61
export const FRAME_TALL_PX = 1800 // R-55
export const UNKNOWN_VISIBLE_PX = 900 // R-57
export const MAX_TABS = 80 // R-60: a walk longer than this has lost its way
export const FRAME_SHOTS = 12 // R-67b: 3 treatments x 2 widths x 2 layers
export const NOT_YET_MIN_CHARS = 20 // R-50: "not yet" plus what is coming
export const FIXTURE = '#/scenarios?sel=fx-d1' // R-51
export const LEAF_BG = { g3: 'rgb(236, 229, 217)', g1: 'rgb(21, 38, 58)', g2: 'rgb(255, 255, 255)' } // R-28c (#ECE5D9, #15263A, #FFFFFF)
export const LEAF_TEXT = 'rgb(26, 34, 42)' // R-28c: g3 leaf text (#1A222A)
export const LEAF_INSET = 'rgb(244, 239, 230)' // R-28c: g3 inset (#F4EFE6)
export const BRONZE_RGB = 'rgb(140, 109, 63)' // R-56: #8C6D3F, same in all treatments
export const ACTION_RGB = { g1: 'rgb(151, 187, 227)', g3: 'rgb(151, 187, 227)', g2: 'rgb(36, 71, 108)', leaf: 'rgb(36, 71, 108)' } // R-61
export const MOMENT_IDS = ['revision', 'strike', 'broken', 'unblocked', 'new-ask', 'agent-active', 'phase'] // R-43
export const ANIMATED = ['strike', 'revision', 'unblocked', 'new-ask', 'phase'] // R-43: the others never animate
export const STILLS = { revision: 'new · 2 min ago', strike: 'verified 12:04 at f52a…', broken: 'failed 12:04 at f52a…', unblocked: 'unblocked by AT-11 (12:03)', 'new-ask': 'new', 'agent-active': 'working · last event 3 min ago', phase: 'Phase: code · since 11:40' } // R-44
export const ANNOUNCE = { 'new-ask': 'New ask: Grace period after a share link expires', strike: 'Verification finished: REF-01 pass', broken: 'Verification finished: REF-01 fail', sent: 'Fixture: nothing was sent', refreshed: 'Fixture: nothing was refreshed' } // R-52, R-59
export const PLACE_WORDS = ['Needs you', 'Work', 'Laws', 'Knowledge', 'More'] // R-45, R-62
export const MORE_ITEMS = [['Settings', '#/settings'], ['Inbox', '#/inbox'], ['Scenarios', '#/scenarios'], ['Agenda', '#/agenda'], ['Projects', '#/projects'], ['Terminals', null]] // R-45
export const ACTIONS = ['Accept this decision', 'Refuse this decision', 'Ask for an explanation', 'Talk to the agent'] // R-53
export const LAYER_WORDS = ['Gist', 'Behaviour', 'Grounds', 'Source'] // R-53
/** R-49 / R-50: every page, its place word, the click path from the shell (at most two clicks) and the title. */
export const PAGE_CASES = [
  { page: 'cockpit', hash: '#/cockpit', place: 'Needs you', path: ['Needs you'], title: 'Needs you' }, // pilot, 2026-12-21: titles follow the tabs
  { page: 'agenda', hash: '#/agenda', place: 'More', path: ['More', 'Agenda'], title: 'Agenda' },
  { page: 'review', hash: '#/review', place: 'Work', path: ['Work'], title: 'Review' },
  { page: 'roadmap', hash: '#/roadmap', place: 'Work', path: ['Work', 'Roadmap'], title: 'Roadmap & C-TDD' },
  { page: 'knowledge', hash: '#/knowledge', place: 'Knowledge', path: ['Knowledge'], title: 'Knowledge' },
  { page: 'laws', hash: '#/laws', place: 'Laws', path: ['Laws'], title: 'Laws' },
  { page: 'inbox', hash: '#/inbox', place: 'More', path: ['More', 'Inbox'], title: 'Inbox' },
  { page: 'projects', hash: '#/projects', place: 'More', path: ['More', 'Projects'], title: 'Projects' },
  { page: 'terminals', hash: '#/terminals', place: 'More', path: ['More', 'Terminals'], title: 'Terminals' },
  { page: 'agents', hash: '#/agents', place: 'Work', path: ['Work', 'Agents'], title: 'Agents' },
  { page: 'settings', hash: '#/settings', place: 'More', path: ['More', 'Settings'], title: 'Settings' },
  { page: 'project', hash: '#/project/p', place: 'More', path: ['More', 'Projects'], title: 'p' }, // reached from the Projects page
  { page: 'new-project', hash: '#/new-project', place: 'More', path: ['More', 'Projects'], title: 'New project' }, // idem: its "New project" link
  { page: 'scenarios', hash: '#/scenarios', place: 'More', path: ['More', 'Scenarios'], title: 'Scenarios' },
]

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

/** Screenshot `page`, fail on a blank image (R-67), save as `<t>-<w>-<name>.png`. */
async function shoot(page, name, t, w) {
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

const PR1 = [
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
      await inEach(page, SETTINGS, (t, w) => shoot(page, 'settings', t, w))
      for (const w of Object.keys(VIEWPORTS)) {
        await page.setViewport(Number(w), VIEWPORTS[w]); await page.goto(COCKPIT); await page.setTheme('g3')
        await shoot(page, 'cockpit', 'g3', Number(w))
      }
    } },
]

// --- PR 2 (C.1b) --------------------------------------------------------------------------------------------------
/** Injected into every document: read-only helpers for the rules (window.__t). */
const HELPERS = `window.__errs = []
addEventListener('error', (e) => window.__errs.push(String(e.message)))
addEventListener('unhandledrejection', (e) => window.__errs.push(String(e.reason)))
window.__t = {
  txt: (el) => (el?.textContent ?? '').replace(/[\\s\\u00a0]+/g, ' ').trim(),
  name(el) {
    if (!el) return ''
    const a = el.getAttribute('aria-label'); if (a) return a.trim()
    const by = el.getAttribute('aria-labelledby'); if (by) return by.split(/\\s+/).map((i) => document.getElementById(i)?.textContent ?? '').join(' ').replace(/\\s+/g, ' ').trim()
    if (el.labels?.length) return window.__t.txt(el.labels[0])
    return window.__t.txt(el)
  },
  find: (sel, text, root = document) => [...root.querySelectorAll(sel)].find((e) => window.__t.txt(e) === text),
  vis(el) { if (!el) return false; const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none' },
  rect(el) { if (!el) return null; const r = el.getBoundingClientRect(); return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, width: r.width, height: r.height } },
  role(name, el) { const p = document.createElement('i'); p.style.color = 'var(--' + name + ')'; el.appendChild(p); const c = getComputedStyle(p).color; p.remove(); return c },
  focusables: (root = document) => [...root.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')].filter((e) => window.__t.vis(e)),
}`
const seen = new WeakSet()
/** Fresh load of `hash` at width `w`, helpers injected, theme `t`; waits for <main>. */
async function open(page, hash, { w = 1440, t = 'g3' } = {}) {
  if (!seen.has(page)) { seen.add(page); await page.addInitScript(HELPERS) }
  await page.setViewport(w, VIEWPORTS[w])
  await page.goto(hash)
  await page.setTheme(t)
  await must(page, () => !!document.querySelector('main'), undefined, `<main> never mounted on ${hash}`)
}
/** Poll `fn` in the page until truthy or DOM_DEADLINE_MS; fail with `what`; return the value. */
async function must(page, fn, arg, what, ms = DOM_DEADLINE_MS) {
  const v = await page.waitFor(fn, ms, arg)
  return v || fail(what)
}
const settle = (page, ms) => page.waitFor(() => false, ms)
const clickText = async (page, sel, text) => {
  const ok = await page.evaluate(([s, t]) => { const e = window.__t.find(s, t); if (e) e.click(); return !!e }, [sel, text])
  ok || fail(`no ${sel} with text "${text}"`)
}
const hashIs = (page, h, what) => must(page, (x) => location.hash === x, h, `${what}: hash is not ${h}`)
const fx = (l, extra = '') => `${FIXTURE}${l ? `&l=${l}` : ''}${extra}`
const frameLayer = (page, n, what) => must(page, (x) => document.querySelector('[data-frame]')?.dataset.layer === String(x), n, `${what}: data-layer is not ${n}`)
const live = (page) => page.evaluate(() => window.__t.txt(document.querySelector('[data-live-region]')))
const liveIs = (page, text, what) => must(page, (x) => window.__t.txt(document.querySelector('[data-live-region]')) === x, text, `${what}: live region does not say "${text}"`, LIVE_REGION_MS)
const bodyTop = (page) => page.evaluate(() => document.querySelector('[data-frame-body]')?.scrollTop ?? -1)
const scrollBody = (page, y) => page.evaluate((v) => { document.querySelector('[data-frame-body]').scrollTop = v }, y)
const nearScroll = (page, y, what) => must(page, ([v, tol]) => Math.abs((document.querySelector('[data-frame-body]')?.scrollTop ?? -1e9) - v) <= tol, [y, SCROLL_TOL_PX], `${what}: scrollTop is not within ${SCROLL_TOL_PX} px of ${y}`)
const NEUTRAL = '* { color: inherit !important; font-style: normal !important; font-family: monospace !important }'

async function hallmarks(page) {
  return page.evaluate(() => [...document.querySelectorAll('[data-hallmark]')].map((e) => ({
    shape: e.dataset.hallmark, text: window.__t.txt(e), svg: !!e.querySelector('svg'), raster: !!e.querySelector('img, canvas'),
    paths: [...e.querySelectorAll('svg path')].map((p) => p.getAttribute('d')).join('|'),
    interactive: !!e.closest('a, button') || e.hasAttribute('tabindex') || !!e.querySelector('a, button, [tabindex]') })))
}

/** Press Tab up to MAX_TABS times, recording each stop, until `until(name)`. Returns the stops. */
async function tabs(page, until, { shift = false } = {}) {
  const stops = []
  for (let i = 0; i < MAX_TABS; i++) {
    await page.press('Tab', { shift })
    const s = await page.evaluate(() => {
      const e = document.activeElement
      const c = getComputedStyle(e)
      return { name: window.__t.name(e), tag: e.tagName, outlineStyle: c.outlineStyle, outlineWidth: parseFloat(c.outlineWidth), outlineColor: c.outlineColor, inLeaf: !!e.closest('.leaf') }
    })
    stops.push(s)
    if (until(s.name)) return stops
  }
  fail(`Tab walk did not reach its target in ${MAX_TABS} presses (${stops.map((s) => s.name).join(' > ')})`)
}
/** `want` appears in `names` as an ordered subsequence (D-13); returns the first missing item or null. */
const missingFrom = (names, want) => { let i = 0; for (const n of names) if (n === want[i]) i++; return i === want.length ? null : want[i] }
const ROW = 'Grace period after a share link expires'
const NAMED_A = [...PLACE_WORDS, 'Project']
const NAMED_B = [...ACTIONS, ...LAYER_WORDS]

/** Phase A and B of the keyboard journey in treatment `t`: Tab to the row, Enter, Tab through the open frame to `Show in source`. */
async function journey(page, t) {
  await open(page, '#/scenarios', { t })
  await page.evaluate(() => { document.activeElement?.blur?.(); window.scrollTo(0, 0) })
  const a = await tabs(page, (n) => n.includes(ROW))
  const missA = missingFrom(a.map((s) => s.name.replace(/[\s\d]+$/, '')).map((n) => (n.includes(ROW) ? 'row' : n)), [...NAMED_A, 'row'])
  missA === null || fail(`Tab stops before the first row lack "${missA}" in order (saw ${a.map((s) => s.name).join(' > ')})`)
  await page.press('Enter')
  await must(page, () => document.activeElement?.tagName === 'H1' && !!document.activeElement.closest('[data-frame]'), undefined, 'Enter on a row did not move focus to the frame title (h1)')
  const b = await tabs(page, (n) => n === 'Show in source')
  const missB = missingFrom(b.map((s) => s.name), [...NAMED_B, 'Show in source'])
  missB === null || fail(`Tab stops inside the frame lack "${missB}" in order (saw ${b.map((s) => s.name).join(' > ')})`)
  return { a, b }
}

const PR2 = [
  { id: 'R-05', // each statement: register, rune and word; never colour alone
    async run(page) {
      const read = () => page.evaluate(() => [...document.querySelectorAll('[data-frame] [data-register]')].map((e) => ({ register: e.dataset.register, text: window.__t.txt(e), svg: !!e.querySelector('svg[aria-hidden="true"]') })))
      const check = (rows, [register, word]) => rows.some((r) => r.register === register && r.text.includes(word) && r.svg) || fail(`no [data-register=${register}] with the word "${word}" and an aria-hidden svg rune`)
      await open(page, fx(1))
      await must(page, () => !!document.querySelector('[data-frame] [data-register]'), undefined, 'no [data-register] in the frame at layer 1')
      const l1 = await read()
      for (const w of [['intent', 'declared'], ['reading', 'Anvil reads'], ['unknown', 'unknown']]) check(l1, w)
      await page.goto(fx(3)); await page.setTheme('g3')
      await must(page, () => !!document.querySelector('[data-frame] [data-register]'), undefined, 'no [data-register] in the frame at layer 3')
      const l3 = await read()
      check(l3, ['fact', 'observed'])
      await page.evaluate((css) => { const s = document.createElement('style'); s.textContent = css; document.head.append(s) }, NEUTRAL)
      const after = await read()
      eq(JSON.stringify(after), JSON.stringify(l3), 'statements with colour, italics and font neutralised')
      check(after, ['fact', 'observed'])
    } },

  { id: 'R-10', // the four hallmarks: shape by silhouette, word beside, never a control
    async run(page) {
      await open(page, fx(3))
      await must(page, () => !!document.querySelector('[data-hallmark]'), undefined, 'no [data-hallmark] at layer 3')
      const want = { struck: 'L · pass', unstruck: 'T · not run', broken: 'I · fail', tarnished: 'L · stale' }
      const read = () => hallmarks(page)
      const rows = await read()
      for (const [shape, text] of Object.entries(want)) {
        const r = rows.find((x) => x.shape === shape) ?? fail(`no [data-hallmark=${shape}] at layer 3`)
        eq(r.text, text, `hallmark ${shape} text`)
        r.svg || fail(`hallmark ${shape} has no inline svg`)
        !r.raster || fail(`hallmark ${shape} uses a raster`)
        !r.interactive || fail(`hallmark ${shape} is, or holds, a button, link or tabindex`)
      }
      await page.evaluate((css) => { const s = document.createElement('style'); s.textContent = css; document.head.append(s) }, NEUTRAL)
      const shapes = (await read()).filter((x) => x.shape in want).map((x) => x.paths)
      eq(new Set(shapes).size, 4, 'distinct svg path data across the four hallmarks')
    } },

  { id: 'R-28c', // the leaf per treatment, at 1440 and 390
    async run(page) {
      for (const t of TREATMENTS) {
        await open(page, fx(4, '&at=14-19'), { t })
        await must(page, () => !!document.querySelector('.leaf'), undefined, `no .leaf in ${t}`)
        const m = await page.evaluate(() => {
          const leaf = document.querySelector('.leaf'); const c = getComputedStyle(leaf)
          const insets = [...document.querySelectorAll('[data-frame] pre, [data-frame] code')].map((e) => getComputedStyle(e).backgroundColor)
          return { body: getComputedStyle(document.body).backgroundColor, bg: c.backgroundColor, color: c.color, width: leaf.getBoundingClientRect().width, insets }
        })
        eq(m.body, BODY_BG[t], `body background in ${t}`)
        eq(m.bg, LEAF_BG[t], `leaf background in ${t}`)
        m.width <= LEAF_MAX_PX + LAYOUT_TOL_PX || fail(`leaf is ${m.width} px wide in ${t}, at most ${LEAF_MAX_PX}`)
        if (t === 'g3') {
          eq(m.color, LEAF_TEXT, 'g3 leaf text colour')
          m.insets.includes(LEAF_INSET) || fail(`no code inset with background ${LEAF_INSET} in g3 (saw ${m.insets.join(' | ')})`)
        }
      }
      await open(page, fx(1), { w: 390 })
      const w = await page.evaluate(() => document.querySelector('.leaf')?.getBoundingClientRect().width ?? 0)
      w > 390 - 2 * PAGE_PAD_MAX_PX && w <= 390 || fail(`at 390 the leaf is ${w} px wide: expected the viewport minus the page padding`)
    } },

  { id: 'R-39b', // type on screen: floor, families, faces
    async run(page) {
      const scan = (root) => page.evaluate(([floor, gutter]) => {
        const bad = []
        for (const el of document.querySelectorAll('nav[aria-label="Places"] *, main *, [data-status-line] *, nav[aria-label="Places"], main, [data-status-line]')) {
          if (['SCRIPT', 'STYLE', 'TITLE'].includes(el.tagName)) continue
          if (![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue
          const px = parseFloat(getComputedStyle(el).fontSize)
          const min = el.closest('[data-gutter]') ? gutter : floor
          if (px < min) bad.push(`${el.tagName.toLowerCase()}.${String(el.className).slice(0, 30)} ${px}px "${el.textContent.trim().slice(0, 20)}"`)
        }
        return bad
      }, [FONT_FLOOR_PX, GUTTER_FLOOR_PX])
      for (const w of Object.keys(VIEWPORTS)) for (const l of [1, 3, 4]) {
        await open(page, fx(l), { w: Number(w) })
        await must(page, () => !!document.querySelector('[data-frame]'), undefined, `no frame at ${w} px layer ${l}`)
        const bad = await scan()
        eq(bad.length, 0, `text under the floor at ${w} px layer ${l} (${bad.slice(0, 4).join('; ')})`)
      }
      await open(page, fx(4))
      const fam = await page.evaluate(() => {
        const f = (sel) => { const e = document.querySelector(sel); return e ? getComputedStyle(e).fontFamily : null }
        return { title: f('[data-frame] h1'), runhead: f('.runhead'), code: f('[data-frame] pre, [data-frame] code'), row: null }
      })
      const row = await (async () => { await page.goto('#/scenarios'); return page.evaluate(() => { const e = document.querySelector('[data-sel]'); return e ? getComputedStyle(e).fontFamily : null }) })()
      fam.title?.startsWith('Alegreya') && !fam.title.startsWith('Alegreya Sans') || fail(`frame title font-family is ${fam.title}, want Alegreya first`)
      fam.runhead?.startsWith('Cinzel') || fail(`.runhead font-family is ${fam.runhead}, want Cinzel first (is there a .runhead in the shell or frame?)`)
      fam.code?.startsWith('"JetBrains Mono"') || fail(`pre/code font-family is ${fam.code}, want JetBrains Mono first`)
      row?.startsWith('"Alegreya Sans"') || fail(`list row font-family is ${row}, want Alegreya Sans first`)
      const checks = await page.evaluate(() => ['500 13px Cinzel', '400 15px Alegreya', '400 15px "Alegreya Sans"', '400 13px "JetBrains Mono"'].map((f) => [f, document.fonts.check(f)]))
      for (const [f, ok] of checks) ok || fail(`document.fonts.check(${f}) is false`)
    } },

  { id: 'R-43', // motion on: five animate once, two never
    async run(page) {
      for (const id of MOMENT_IDS) {
        await open(page, fx(1))
        await clickText(page, '[aria-label="Fixture controls"] button', `Simulate: ${id}`)
        await must(page, (x) => !!document.querySelector(`[data-moment="${x}"]`), id, `no [data-moment=${id}] after Simulate: ${id}`)
        const running = await page.waitFor((x) => [...document.querySelectorAll(`[data-moment="${x}"]`)].some((e) => e.getAnimations().length >= 1), ANIM_START_MS, id)
        eq(!!running, ANIMATED.includes(id), `${id}: an animation running within ${ANIM_START_MS} ms`)
        await settle(page, ANIM_END_MS)
        const after = await page.evaluate(() => ({ n: document.getAnimations().length, counts: [...document.querySelectorAll('[data-moment]')].flatMap((e) => getComputedStyle(e).animationIterationCount.split(', ')) }))
        eq(after.n, 0, `${id}: animations left after ${ANIM_END_MS} ms`)
        after.counts.every((c) => c === '1' || c === '0') || fail(`${id}: animation-iteration-count is ${after.counts.join(',')}, want 1 or 0`)
      }
    } },

  { id: 'R-44', // motion off: nothing runs, every still is on screen, in all four modes
    async run(page) {
      const modes = [['motion on', false, false], ['reduced', true, false], ['no-anim', false, true], ['both', true, true]]
      for (const [name, reduce, noAnim] of modes) {
        await page.emulateMedia({ 'prefers-reduced-motion': reduce ? 'reduce' : 'no-preference' })
        await open(page, fx(1))
        if (noAnim) await page.evaluate(() => document.documentElement.classList.add('no-anim'))
        for (const id of MOMENT_IDS) {
          await clickText(page, '[aria-label="Fixture controls"] button', `Simulate: ${id}`)
          if (reduce || noAnim) eq(await page.evaluate(() => document.getAnimations().length), 0, `${name}, ${id}: animations right after the click`)
        }
        await settle(page, name === 'motion on' ? ANIM_END_MS : 0)
        const m = await page.evaluate(() => ({ off: [...document.querySelectorAll('[data-moment]')].filter((e) => { const c = getComputedStyle(e); return c.animationName !== 'none' || c.transitionDuration.split(', ').some((d) => d !== '0s') }).length, stills: Object.fromEntries([...document.querySelectorAll('[data-still]')].map((e) => [e.dataset.still, window.__t.txt(e)])) }))
        if (reduce || noAnim) eq(m.off, 0, `${name}: [data-moment] elements with an animation-name or a transition`)
        for (const [id, text] of Object.entries(STILLS)) eq(m.stills[id], text, `${name}: [data-still=${id}] text`)
      }
    } },

  { id: 'R-45', // places at 1440, More menu
    async run(page) {
      await open(page, '#/cockpit')
      const read = () => page.evaluate(() => { const navs = [...document.querySelectorAll('nav[aria-label="Places"]')]; if (navs.length !== 1) return { count: navs.length }; const n = navs[0]; return { count: 1, current: [...n.querySelectorAll('[aria-current]')].map((e) => [window.__t.txt(e), e.getAttribute('aria-current')]), items: [...n.querySelectorAll('a, button')].map((e) => ({ tag: e.tagName, word: window.__t.txt(e).replace(/[\s\d]+$/, ''), svg: !!e.querySelector('svg[aria-hidden="true"]'), href: e.getAttribute('href') })) } })
      const n = await read()
      eq(n.count, 1, 'nav[aria-label="Places"] elements')
      eq(JSON.stringify(n.items.map((i) => i.word)), JSON.stringify(PLACE_WORDS), 'Places entries in order')
      eq(JSON.stringify(n.items.map((i) => i.tag)), JSON.stringify(['A', 'A', 'A', 'A', 'BUTTON']), 'Places entry kinds (four links and a button)')
      n.items.every((i) => i.svg) || fail('a Places entry has no aria-hidden place rune')
      eq(JSON.stringify(n.current.map((c) => c[0].replace(/[\s\d]+$/, ''))), JSON.stringify(['Needs you']), 'entries with aria-current on #/cockpit')
      eq(n.current[0][1], 'page', 'aria-current value')
      for (const [word, hash] of [['Work', '#/review'], ['Laws', '#/laws'], ['Knowledge', '#/knowledge'], ['Needs you', '#/cockpit']]) {
        await page.evaluate(() => { location.hash = '#/inbox' })
        await hashIs(page, '#/inbox', 'setup')
        await page.evaluate((w) => { [...document.querySelectorAll('nav[aria-label="Places"] a')].find((e) => window.__t.txt(e).replace(/[\s\d]+$/, '') === w)?.click() }, word)
        await hashIs(page, hash, `clicking ${word}`)
      }
      await page.evaluate(() => [...document.querySelectorAll('nav[aria-label="Places"] button')].find((e) => /^More/.test(window.__t.txt(e)))?.focus())
      await page.press('Enter')
      const menu = await must(page, () => { const b = [...document.querySelectorAll('nav[aria-label="Places"] button')].find((e) => /^More/.test(window.__t.txt(e))); const m = b?.getAttribute('aria-expanded') === 'true' && document.getElementById(b.getAttribute('aria-controls') ?? ''); return m ? [...m.querySelectorAll('a, button, [role="menuitem"]')].map((e) => [window.__t.txt(e).replace(/[\s\d]+$/, ''), e.getAttribute('href')]) : false }, undefined, 'More did not open a menu (aria-expanded=true, aria-controls naming it)')
      eq(JSON.stringify(menu.map((m) => m[0])), JSON.stringify(MORE_ITEMS.map((m) => m[0])), 'More menu entries')
      for (const [i, [, href]] of MORE_ITEMS.entries()) href === null ? (menu[i][1]?.startsWith('#/') && fail('Terminals must open the dock, not a page link')) : eq(menu[i][1], href, `More menu link ${MORE_ITEMS[i][0]}`)
      await page.press('Escape')
      await must(page, () => { const b = [...document.querySelectorAll('nav[aria-label="Places"] button')].find((e) => /^More/.test(window.__t.txt(e))); return b?.getAttribute('aria-expanded') !== 'true' && document.activeElement === b }, undefined, 'Esc did not close the More menu and return focus to More')
    } },

  { id: 'R-46', // layout at 1440, status line
    async run(page) {
      await open(page, FIXTURE + '&l=1')
      await must(page, () => !!document.querySelector('[data-frame]') && !!document.querySelector('[data-inspect]') && !!document.querySelector('[data-status-line]'), undefined, 'need nav Places, [data-list], [data-frame], [data-inspect] and [data-status-line] together')
      await must(page, () => document.querySelector('[data-status-line]')?.textContent.includes('not answering'), undefined, 'the status line settles on "Local service: not answering" (the store reads "loading" or briefly "live" first)')
      const r = await page.evaluate(() => { const q = (s) => window.__t.rect(document.querySelector(s)); return { nav: q('nav[aria-label="Places"]'), list: q('[data-list]'), frame: q('[data-frame] .leaf') ?? q('[data-frame]'), inspect: q('[data-inspect]'), status: q('[data-status-line]'), text: window.__t.txt(document.querySelector('[data-status-line]')) } })
      const t = LAYOUT_TOL_PX
      for (const k of ['nav', 'list', 'frame', 'inspect', 'status']) r[k] || fail(`missing ${k}`)
      r.nav.right <= r.list.left + t || fail('the places rail is not left of the list column')
      r.list.right <= r.frame.left + t || fail('the list column is not left of the frame')
      r.frame.right <= r.inspect.left + t || fail('the Inspect panel is not right of the frame')
      r.status.top >= r.frame.bottom - t && r.status.top >= r.list.bottom - t || fail('the status line is not below the list and the frame')
      const rest = r.text.replace('Local service: not answering', '').replace('Fixture data', '').replace('Usage unavailable', '').replace('Agent', '').replace(/[\s·|•-]/g, '')
      eq(rest, '', `status line words besides the four of R-46 (${r.text})`)
      r.text.includes('Local service: not answering') || fail(`status line: ${r.text}`)
      r.text.includes('Usage unavailable') || fail(`status line lacks the usage: ${r.text}`)
      r.text.includes('Fixture data') || fail('status line lacks "Fixture data" while the fixture frame is open')
      await page.goto('#/scenarios'); await page.setTheme('g3')
      const closed = await must(page, () => document.querySelector('[data-status-line]') && window.__t.txt(document.querySelector('[data-status-line]')), undefined, 'no status line on #/scenarios')
      !closed.includes('Fixture data') || fail('status line says "Fixture data" with no frame open')
    } },

  { id: 'R-47', // no bubble; the panel is anchored, from a frame and from the status line
    async run(page) {
      const corner = () => page.evaluate((px) => [...document.querySelectorAll('body *')].filter((e) => getComputedStyle(e).position === 'fixed' && window.__t.vis(e)).filter((e) => { const r = e.getBoundingClientRect(); return r.right >= innerWidth - px && r.bottom >= innerHeight - px }).map((e) => e.tagName + '.' + String(e.className).slice(0, 30)), BUBBLE_CORNER_PX)
      await open(page, FIXTURE + '&l=1')
      eq(await page.evaluate(() => document.querySelectorAll('[aria-label="Agent chat"]').length), 0, 'elements labelled "Agent chat"')
      eq(JSON.stringify(await corner()), '[]', 'position:fixed elements in the bottom-right corner')
      const panelState = () => page.evaluate(() => { const p = [...document.querySelectorAll('[data-agent-panel]')]; const e = p[0]; return { n: p.length, inFrame: !!e?.closest('[data-frame]'), inMain: !!e?.closest('main'), fixed: e ? getComputedStyle(e).position === 'fixed' : null, rect: window.__t.rect(e), header: window.__t.rect(document.querySelector('[data-frame-header]')) } })
      await clickText(page, '[data-frame] button', 'Talk to the agent')
      await must(page, () => !!document.querySelector('[data-agent-panel]'), undefined, 'Talk to the agent mounted no [data-agent-panel]')
      const s = await panelState()
      eq(s.n, 1, 'agent panels'); s.inFrame || fail('the panel is not inside [data-frame]'); !s.fixed || fail('the panel is position: fixed')
      await page.press('Escape')
      await must(page, () => !document.querySelector('[data-agent-panel]') && window.__t.txt(document.activeElement) === 'Talk to the agent', undefined, 'Esc did not close the panel and return focus to "Talk to the agent"')
      await open(page, '#/cockpit')
      await clickText(page, '[data-status-line] button', 'Agent')
      await must(page, () => !!document.querySelector('[data-agent-panel]'), undefined, 'the status-line Agent button mounted no [data-agent-panel]')
      const o = await panelState()
      o.inMain || fail('the panel opened from the status line is not inside <main>'); !o.fixed || fail('the status-line panel is position: fixed')
      await page.press('Escape')
      await must(page, () => !document.querySelector('[data-agent-panel]') && window.__t.txt(document.activeElement) === 'Agent', undefined, 'Esc did not close the panel and return focus to "Agent"')
      await open(page, fx(2), { w: 390 })
      await clickText(page, '[data-frame] button', 'Talk to the agent')
      await must(page, () => !!document.querySelector('[data-agent-panel]'), undefined, 'no panel at 390')
      const n = await panelState()
      n.rect.width > 390 - 2 * PAGE_PAD_MAX_PX || fail(`at 390 the panel is ${n.rect.width} px wide, not full width`)
      n.rect.top >= n.header.bottom - LAYOUT_TOL_PX || fail('at 390 the panel is not under the frame header')
    } },

  { id: 'R-48', // one navigation, no sub-tree, one project selector
    async run(page) {
      await open(page, '#/review')
      const rows = await page.evaluate(() => {
        const more = [...document.querySelectorAll('nav[aria-label="Places"] button')].find((e) => /^More/.test(window.__t.txt(e)))
        more?.click()
        const menu = document.getElementById(more?.getAttribute('aria-controls') ?? '')
        const nav = [...document.querySelectorAll('nav[aria-label="Places"] a[href^="#/"]')]
        const hrefs = [...nav, ...(menu ? menu.querySelectorAll('a[href^="#/"]') : [])].map((a) => a.getAttribute('href'))
        const tabs = [...document.querySelectorAll('nav[aria-label="Work"] a[href^="#/"]')].map((a) => a.getAttribute('href'))
        const sub = [...document.querySelectorAll('nav a[href^="#/"]')].map((a) => a.getAttribute('href')).filter((h) => /^#\/(cockpit|roadmap|agenda|agents|review|knowledge)\/[^?]+/.test(h))
        const selects = [...document.querySelectorAll('select')].filter((s) => window.__t.name(s) === 'Project').length
        return { hrefs, tabs, sub, selects, places: document.querySelectorAll('nav[aria-label="Places"]').length }
      })
      eq(rows.places, 1, 'nav[aria-label="Places"] at 1440')
      eq(new Set(rows.hrefs).size, rows.hrefs.length, `duplicate hrefs among the Places and More links (${rows.hrefs.join(' ')})`)
      eq(new Set(rows.tabs).size, rows.tabs.length, 'duplicate hrefs among the Work tabs')
      eq(rows.tabs.length, 3, 'Work tabs (Review, Agents, Roadmap)')
      eq(rows.sub.length, 0, `project sub-tree links in navigation (${rows.sub.join(' ')})`)
      eq(rows.selects, 1, 'select labelled "Project"')
      await open(page, '#/review', { w: 390 })
      eq(await page.evaluate(() => document.querySelectorAll('nav[aria-label="Places"]').length), 1, 'nav[aria-label="Places"] at 390')
    } },

  { id: 'R-49', // every old page loads without an uncaught error, right place, within two clicks
    async run(page) {
      for (const c of PAGE_CASES) {
        await open(page, c.hash)
        await settle(page, SETTLE_MS)
        const r = await page.evaluate(() => ({ errs: window.__errs, cur: [...document.querySelectorAll('nav[aria-label="Places"] [aria-current]')].map((e) => window.__t.txt(e).replace(/[\s\d]+$/, '')), title: window.__t.txt(document.querySelector('nav[aria-label="Where you are"]')) }))
        eq(r.errs.length, 0, `${c.page}: uncaught errors (${r.errs.join('; ')})`)
        eq(JSON.stringify(r.cur), JSON.stringify([c.place]), `${c.page}: Places entry with aria-current`)
        eq(r.title, c.title, `${c.page}: title in "Where you are"`)
        await open(page, c.page === 'cockpit' ? '#/settings' : '#/cockpit')
        for (const step of c.path) {
          const ok = await page.evaluate((w) => { const e = [...document.querySelectorAll('nav[aria-label="Places"] a, nav[aria-label="Places"] button, nav[aria-label="Work"] a, [role="menu"] a, [role="menu"] button, [role="menuitem"]')].find((x) => window.__t.txt(x).replace(/[\s\d]+$/, '') === w); if (e) e.click(); return !!e }, step)
          ok || fail(`${c.page}: no "${step}" to click on the path ${c.path.join(' > ')}`)
        }
        if (c.page === 'project') continue
        if (c.page === 'new-project') await must(page, () => !!document.querySelector('a[href^="#/new-project"]'), undefined, 'new-project: the Projects page has no link to #/new-project')
        else if (c.page !== 'terminals') await must(page, (p) => location.hash.startsWith('#/' + p), c.page, `${c.page}: ${c.path.join(' > ')} did not reach #/${c.page}`)
      }
    } },

  { id: 'R-50', // an honest "not yet", never an empty area
    async run(page) {
      for (const c of PAGE_CASES) {
        await open(page, c.hash)
        await settle(page, SETTLE_MS)
        const r = await page.evaluate(() => ({ main: window.__t.txt(document.querySelector('main')).length, notYet: [...document.querySelectorAll('main *')].filter((e) => /not yet/i.test([...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent).join(''))).map((e) => window.__t.txt(e).length) }))
        r.main > 0 || fail(`${c.page}: <main> is empty`)
        r.notYet.every((n) => n >= NOT_YET_MIN_CHARS) || fail(`${c.page}: a "not yet" line does not say what is coming (${r.notYet.join(',')} chars, want at least ${NOT_YET_MIN_CHARS})`)
      }
    } },

  { id: 'R-51', // scenarios place and fixture banner
    async run(page) {
      await open(page, '#/scenarios')
      const r = await must(page, () => document.querySelector('[data-sel="fx-d1"]') && { heading: [...document.querySelectorAll('main h1, main h2')].map((e) => window.__t.txt(e)), main: window.__t.txt(document.querySelector('main')), row: window.__t.txt(document.querySelector('[data-sel="fx-d1"]')) }, undefined, 'no row [data-sel="fx-d1"] on #/scenarios')
      r.heading.includes('Scenarios') || fail(`no heading "Scenarios" (saw ${r.heading.join(' | ')})`)
      r.main.includes('Fixture data: nothing here is real') || fail('no banner "Fixture data: nothing here is real"')
      for (const w of ['Grace period after a share link expires', 'decide', 'Proposed', '2 min ago']) r.row.includes(w) || fail(`row fx-d1 lacks "${w}" (${r.row})`)
      await page.evaluate(() => document.querySelector('[data-sel="fx-d1"]').click())
      await hashIs(page, '#/scenarios?sel=fx-d1', 'activating the row')
      await must(page, () => !!window.__t.find('[data-frame-header] *', 'Fixture'), undefined, 'the frame header has no labelled mark with the word "Fixture"')
    } },

  { id: 'R-52', // one live region, announcements without moving focus, actions send nothing
    async run(page) {
      await open(page, fx(1))
      const info = () => page.evaluate(() => { const l = [...document.querySelectorAll('[data-live-region]')]; return { n: l.length, role: l[0]?.getAttribute('role'), live: l[0]?.getAttribute('aria-live'), same: !!l[0] && l[0] === (window.__live ??= l[0]) } })
      const i0 = await info()
      eq(i0.n, 1, '[data-live-region] elements'); eq(i0.role, 'status', 'live region role'); eq(i0.live, 'polite', 'live region aria-live')
      await page.evaluate(() => { location.hash = '#/inbox' })
      await hashIs(page, '#/inbox', 'navigation')
      await page.evaluate(() => { location.hash = '#/scenarios?sel=fx-d1&l=1' })
      await frameLayer(page, 1, 'navigation back')
      const i1 = await info()
      i1.same || fail('the live region element was replaced between navigations')
      await page.evaluate(() => { window.__writes = []; const f = window.fetch; window.fetch = (u, i) => { if ((i?.method ?? 'GET').toUpperCase() !== 'GET') window.__writes.push(String(u)); return f(u, i) } })
      const names = () => page.evaluate((poll) => [...performance.getEntriesByType('resource').filter((e) => !new RegExp(poll).test(e.name)).map((e) => e.name), ...window.__writes], BACKGROUND_POLL)
      const count = async () => (await names()).length
      const before = await count()
      const sim = async (id, want) => {
        const probe = await page.evaluate(() => { const b = document.querySelector('[aria-label="Fixture controls"] button'); b?.focus(); window.__el = document.activeElement; window.__y = [scrollY, document.querySelector('[data-frame-body]')?.scrollTop]; return !!b })
        probe || fail('no button in [aria-label="Fixture controls"]')
        await clickText(page, '[aria-label="Fixture controls"] button', `Simulate: ${id}`)
        await liveIs(page, want, `Simulate: ${id}`)
        const same = await page.evaluate(() => ({ focus: document.activeElement === window.__el || document.activeElement?.textContent?.startsWith('Simulate'), y: JSON.stringify([scrollY, document.querySelector('[data-frame-body]')?.scrollTop]) === JSON.stringify(window.__y) }))
        same.focus || fail(`Simulate: ${id} moved the focus`); same.y || fail(`Simulate: ${id} scrolled the page`)
      }
      await sim('new-ask', ANNOUNCE['new-ask']); await sim('strike', ANNOUNCE.strike); await sim('broken', ANNOUNCE.broken)
      for (const a of ['Accept this decision', 'Refuse this decision', 'Ask for an explanation']) {
        await clickText(page, '[data-frame] button', a)
        await liveIs(page, ANNOUNCE.sent, a)
        await sim('new-ask', ANNOUNCE['new-ask'])
      }
      const after = await names()
      eq(after.length, before, `network requests after the initial load (${after.slice(before).join(', ')})`)
    } },

  { id: 'R-53', // frame header: order, layer bar, sticky
    async run(page) {
      await open(page, fx(1))
      await must(page, () => !!document.querySelector('[data-frame] h1'), undefined, 'no h1 in [data-frame]')
      const read = () => page.evaluate(() => {
        const f = document.querySelector('[data-frame]'); const h1 = f.querySelector('h1'); const bar = f.querySelector('nav[aria-label="Depth"]')
        const pos = (e) => e ? [...f.querySelectorAll('*')].indexOf(e) : -1
        const st = window.__t.find('*', 'Proposed', f) ?? [...f.querySelectorAll('*')].find((e) => e.children.length <= 2 && window.__t.txt(e) === 'Proposed')
        const act = ['Accept this decision', 'Refuse this decision', 'Ask for an explanation', 'Talk to the agent'].map((t) => window.__t.find('button', t, f))
        const links = bar ? [...bar.querySelectorAll('a')].map((a) => [window.__t.txt(a), a.getAttribute('href'), a.getAttribute('aria-current')]) : []
        return { title: window.__t.txt(h1), h1cls: h1.className, statusSvg: !!st?.parentElement?.querySelector('svg') || !!st?.querySelector('svg'), order: [pos(h1), pos(st), ...act.map(pos), pos(bar)], links, vis: [h1, st, ...act].every((e) => window.__t.vis(e)) }
      })
      for (const l of [1, 2, 3, 4]) {
        await page.evaluate((x) => { location.hash = '#/scenarios?sel=fx-d1&l=' + x }, l)
        await frameLayer(page, l, 'layer change')
        const r = await read()
        eq(r.title, 'Grace period after a share link expires', `title at layer ${l}`)
        r.h1cls.includes('t-hero') || fail('the title h1 lacks class t-hero')
        r.statusSvg || fail('the status "Proposed" has no rune beside it')
        r.order.every((p) => p >= 0) || fail(`header parts missing at layer ${l} (positions ${r.order.join(',')})`)
        r.order.every((p, i, a) => i === 0 || p > a[i - 1]) || fail(`header parts out of order at layer ${l} (positions ${r.order.join(',')}): title, status, four actions, layer bar`)
        r.vis || fail(`title, status or actions not visible at layer ${l}`)
        eq(JSON.stringify(r.links.map((x) => x[0])), JSON.stringify(LAYER_WORDS), 'layer bar entries')
        eq(JSON.stringify(r.links.map((x) => x[1])), JSON.stringify([1, 2, 3, 4].map((n) => `#/scenarios?sel=fx-d1&l=${n}`)), 'layer bar hrefs')
        eq(JSON.stringify(r.links.map((x) => x[2])), JSON.stringify([1, 2, 3, 4].map((n) => (n === l ? 'true' : null))), `aria-current on the layer bar at layer ${l}`)
      }
      await page.evaluate((x) => { location.hash = '#/scenarios?sel=fx-d1&l=' + x }, 1)
      await frameLayer(page, 1, 'back to layer 1')
      await scrollBody(page, 600)
      const s = await page.evaluate(() => ({ h: window.__t.rect(document.querySelector('[data-frame-header]')), b: window.__t.rect(document.querySelector('[data-frame-body]')), sticky: getComputedStyle(document.querySelector('[data-frame-header]')).position }))
      s.h && s.b || fail('no [data-frame-header] / [data-frame-body]')
      eq(s.sticky, 'sticky', 'header position')
      Math.abs(s.h.top - s.b.top) <= LAYOUT_TOL_PX || fail(`header is ${s.h.top - s.b.top} px from the top of the frame body after scrolling 600 px`)
    } },

  { id: 'R-54', // layers in the URL
    async run(page) {
      await open(page, fx(1))
      await frameLayer(page, 1, 'open')
      for (const [n, w] of [[1, 'Gist'], [2, 'Behaviour'], [3, 'Grounds'], [4, 'Source']]) {
        await clickText(page, '[data-frame] nav[aria-label="Depth"] a', w)
        await hashIs(page, `#/scenarios?sel=fx-d1&l=${n}`, `clicking ${w}`)
        await frameLayer(page, n, `clicking ${w}`)
      }
      for (const [h, n] of [[fx(3), 3], [fx(9), 1]]) { await open(page, h); await frameLayer(page, n, h) }
      await open(page, fx(0)); await frameLayer(page, 1, 'first visit without l')
      await page.evaluate(() => { location.hash = '#/scenarios?sel=fx-d1&l=3' }); await frameLayer(page, 3, 'l=3')
      await page.evaluate(() => { location.hash = '#/scenarios' }); await hashIs(page, '#/scenarios', 'list')
      await page.evaluate(() => { location.hash = '#/scenarios?sel=fx-d1' }); await frameLayer(page, 3, 'later visit without l uses the last layer')
      await open(page, '#/scenarios?sel=nope')
      await must(page, () => window.__t.txt(document.querySelector('main')).includes('This object was not found') && !!document.querySelector('main a[href="#/scenarios"]'), undefined, 'sel=nope: no "This object was not found" with a link back to #/scenarios')
      await open(page, fx(2)); await frameLayer(page, 2, 'before reload')
      await page.evaluate(() => location.reload())
      await frameLayer(page, 2, 'after reload'); await hashIs(page, fx(2), 'after reload')
    } },

  { id: 'R-55', // Back restores the layer and the scroll
    async run(page) {
      await open(page, fx(1))
      for (const l of [1, 3]) {
        await page.evaluate((x) => { location.hash = '#/scenarios?sel=fx-d1&l=' + x }, l)
        await frameLayer(page, l, 'height check')
        const h = await page.evaluate(() => document.querySelector('[data-frame-body]')?.scrollHeight ?? 0)
        h >= FRAME_TALL_PX || fail(`layer ${l} is ${h} px tall, at least ${FRAME_TALL_PX} wanted`)
      }
      await page.evaluate(() => { location.hash = '#/scenarios?sel=fx-d1&l=1' }); await frameLayer(page, 1, 'layer 1')
      await scrollBody(page, 300)
      await clickText(page, '[data-frame] nav[aria-label="Depth"] a', 'Grounds'); await frameLayer(page, 3, 'Grounds')
      await scrollBody(page, 500)
      await clickText(page, '[data-frame] nav[aria-label="Depth"] a', 'Source'); await frameLayer(page, 4, 'Source')
      await page.evaluate(() => history.back()); await frameLayer(page, 3, 'Back 1'); await nearScroll(page, 500, 'Back to layer 3')
      await page.evaluate(() => history.back()); await frameLayer(page, 1, 'Back 2'); await nearScroll(page, 300, 'Back to layer 1')
      await page.evaluate(() => history.forward()); await frameLayer(page, 3, 'Forward')
      await open(page, fx(3)); await frameLayer(page, 3, 'pasted URL')
      await nearScroll(page, 0, 'a page loaded with no history state')
    } },

  { id: 'R-56', // the literal content of each layer, the bronze bar, the Inspect panel
    async run(page) {
      const text = async (l, w = 1440, t = 'g3') => { await open(page, fx(l), { w, t }); await frameLayer(page, l, `layer ${l}`); return page.evaluate(() => window.__t.txt(document.querySelector('[data-frame-body]') ?? document.querySelector('[data-frame]'))) }
      const has = (txt, list, l) => { for (const x of list) txt.includes(x) || fail(`layer ${l} lacks "${x}"`) }
      has(await text(1), ['A reader who opened a shared document before noon keeps reading until 12:15.', 'declared by spec-writer, 18 Dec', 'Show in source', 'Anvil reads: pages opened after 12:15 are refused.', 'Unknown: the measured effect on download time. No run is attached.', 'Open question: should a page streamed across 12:15 be cut?'], 1)
      const l2 = await text(2)
      has(l2, ['11:58 open, 12:01 next page', '12:14 open, 12:16 next page', 'now', 'proposed', 'declared'], 2)
      const l3 = await text(3)
      has(l3, ['Contradicts', 'Spec line RG-1.2 requires refusal after 12:00', 'Supports', 'link.expires_at is read in 3 places', 'Verification output', 'rev f52a19c · 2 min ago', 'stale · rev f52a19c · 2 h ago · current is 9e41b02'], 3)
      l3.indexOf('Contradicts') < l3.indexOf('Supports') || fail('layer 3: Contradicts does not come before Supports')
      eq(await page.evaluate(() => [...document.querySelectorAll('[data-frame] button')].filter((b) => window.__t.txt(b) === 'Refresh').length), 1, 'Refresh buttons at layer 3')
      for (const t of TREATMENTS) {
        await text(4, 1440, t)
        const s = await page.evaluate(() => {
          const gut = [...document.querySelectorAll('[data-gutter]')].map((e) => window.__t.txt(e))
          const hl = [...document.querySelectorAll('[data-hl]')].map((e) => { const c = getComputedStyle(e); return c.boxShadow + ' ' + c.borderLeftColor + ' ' + c.borderLeftWidth })
          const ctx = [...document.querySelectorAll('[data-context]')].map((e) => [getComputedStyle(e).color, window.__t.role('text-secondary', e.parentElement)])
          return { text: window.__t.txt(document.querySelector('[data-frame]')), gut, hl, ctx }
        })
        s.text.includes('sharing.law') || fail('layer 4 lacks the file name sharing.law')
        eq(JSON.stringify(s.gut.flatMap((g) => g.match(/\d+/g) ?? []).map(Number).filter((n, i, a) => a.indexOf(n) === i)), JSON.stringify([14, 15, 16, 17, 18, 19]), 'gutter line numbers')
        s.gut.some((g) => g.includes('−')) && s.gut.some((g) => g.includes('+')) || fail('gutter has no "−" and "+" signs')
        s.hl.length > 0 && s.hl.every((h) => h.includes(BRONZE_RGB) && /3px/.test(h)) || fail(`highlighted lines lack a 3 px ${BRONZE_RGB} bar in ${t} (saw ${s.hl.join(' | ')})`)
        s.ctx.length > 0 && s.ctx.every(([a, b]) => a === b) || fail(`context lines are not in text-secondary in ${t}`)
      }
      await text(3)
      const insp = await page.evaluate(() => { const i = document.querySelector('[data-inspect]'); if (!i) return null; const all = [...i.querySelectorAll('*')]; const a = all.find((e) => /^Raised by B report · r3$/.test(window.__t.txt(e))); const b = all.find((e) => /^Result from verdict · r2 on head 9f8e7d6$/.test(window.__t.txt(e))); return { a: !!a, b: !!b, order: a && b ? !!(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING) : false, stale: window.__t.txt(i).includes('stale · rev f52a19c · 2 h ago · current is 9e41b02') } })
      insp || fail('no [data-inspect] at 1440')
      insp.a && insp.b || fail('Inspect lacks "Raised by B report · r3" and "Result from verdict · r2 on head 9f8e7d6" as two elements'); insp.order || fail('Inspect: Raised by does not precede Result from'); insp.stale || fail('Inspect lacks the stale output info')
      await text(3, 390)
      eq(await page.evaluate(() => document.querySelectorAll('[data-inspect]').length), 0, '[data-inspect] elements at 390')
    } },

  { id: 'R-57', // unknowns on the gist, not repeated
    async run(page) {
      await open(page, fx(1))
      const r = await must(page, () => { const f = document.querySelector('[data-frame-body]'); const u = [...document.querySelectorAll('[data-register="unknown"]')].find((e) => window.__t.txt(e).includes('Unknown: the measured effect on download time')); const q = [...document.querySelectorAll('[data-frame-body] *')].filter((e) => e.children.length === 0 && window.__t.txt(e).includes('Open question: should a page streamed across 12:15 be cut?'))[0]; if (!f || !u || !q) return null; const top = f.getBoundingClientRect().top; return { u: u.getBoundingClientRect().top - top + f.scrollTop, q: q.getBoundingClientRect().top - top + f.scrollTop, grounds: window.__t.txt(f).includes('Contradicts'), word: u.textContent.includes('unknown') } }, undefined, 'layer 1 has no unknown U1 [data-register=unknown] and open question Q1')
      r.u < UNKNOWN_VISIBLE_PX && r.q < UNKNOWN_VISIBLE_PX || fail(`U1 at ${r.u} px and Q1 at ${r.q} px: both must be within the first ${UNKNOWN_VISIBLE_PX} px of the frame body`)
      !r.grounds || fail('layer 1 shows Grounds content (Contradicts)')
      r.word || fail('U1 lacks the word "unknown"')
      for (const l of [2, 3, 4]) {
        await page.evaluate((x) => { location.hash = '#/scenarios?sel=fx-d1&l=' + x }, l); await frameLayer(page, l, `layer ${l}`)
        const t = await page.evaluate(() => ({ f: window.__t.txt(document.querySelector('[data-frame]')), h: window.__t.txt(document.querySelector('[data-frame-header]')) }))
        t.h.includes('Proposed') || fail(`layer ${l}: the header lost the status`)
        !t.f.includes('Unknown: the measured effect on download time') || fail(`layer ${l} repeats the unknown list`)
      }
    } },

  { id: 'R-58', // show in source and back
    async run(page) {
      const hop = async (l, y) => {
        await open(page, fx(l)); await frameLayer(page, l, `layer ${l}`)
        await scrollBody(page, y); await nearScroll(page, y, `scroll to ${y}`)
        const ok = await page.evaluate(() => { const b = [...document.querySelectorAll('[data-frame] button, [data-frame] a')].find((e) => window.__t.txt(e) === 'Show in source'); if (b) b.click(); return !!b })
        ok || fail(`no "Show in source" control at layer ${l}`)
        await hashIs(page, `#/scenarios?sel=fx-d1&l=4&at=14-19`, `Show in source from layer ${l}`); await frameLayer(page, 4, 'source')
        await must(page, () => { const b = document.querySelector('[data-frame-body]').getBoundingClientRect(); const r = [...document.querySelectorAll('[data-hl]')].map((e) => e.getBoundingClientRect()); return r.length === 6 && r.every((x) => x.top >= b.top - 1 && x.bottom <= b.bottom + 1) }, undefined, 'lines 14 to 19 are not six [data-hl] lines scrolled into view')
        await page.evaluate(() => history.back()); await frameLayer(page, l, 'Back from source'); await nearScroll(page, y, `Back to layer ${l}`)
      }
      await hop(1, 300)
      await hop(3, 450)
      await open(page, fx(1))
      for (const part of ['pages opened after 12:15 are refused', 'Unknown: the measured effect']) {
        const r = await page.evaluate((p) => { const e = [...document.querySelectorAll('[data-frame] [data-register]')].find((x) => window.__t.txt(x).includes(p)); return e ? { src: [...e.querySelectorAll('a, button')].some((b) => window.__t.txt(b) === 'Show in source'), words: window.__t.txt(e).includes('no source') } : null }, part)
        r || fail(`no statement containing "${part}"`)
        !r.src || fail(`"${part}": has a Show in source control but no range`); r.words || fail(`"${part}": lacks the words "no source"`)
      }
    } },

  { id: 'R-59', // outputs carry age and revision; Refresh; provenance
    async run(page) {
      await open(page, fx(3))
      const r = await must(page, () => document.querySelector('[data-frame-body]') && window.__t.txt(document.querySelector('[data-frame-body]')), undefined, 'layer 3 has no frame body')
      for (const w of ['rev f52a19c · 2 min ago', 'stale · rev f52a19c · 2 h ago · current is 9e41b02']) r.includes(w) || fail(`output line "${w}" missing`)
      const buttons = await page.evaluate(() => [...document.querySelectorAll('[data-frame] button')].filter((b) => window.__t.txt(b) === 'Refresh').map((b) => window.__t.txt(b.closest('li, div, p, section') ?? b.parentElement)))
      eq(buttons.length, 1, 'Refresh buttons'); buttons[0].includes('stale') || fail('the Refresh button is not on the stale line')
      await clickText(page, '[data-frame] button', 'Refresh')
      await liveIs(page, ANNOUNCE.refreshed, 'Refresh')
      const p = await page.evaluate(() => { const i = document.querySelector('[data-inspect]'); const e = i ? [...i.querySelectorAll('*')] : []; const a = e.findIndex((x) => /^Raised by /.test(window.__t.txt(x)) && x.children.length === 0); const b = e.findIndex((x) => /^Result from /.test(window.__t.txt(x)) && x.children.length === 0); return { a, b } })
      p.a >= 0 && p.b > p.a || fail(`Inspect: "Raised by" and "Result from" must be two elements in that order (positions ${p.a}, ${p.b})`)
    } },

  { id: 'R-60', // the keyboard journey, ordered subsequence (D-13)
    async run(page) {
      const { a, b } = await journey(page, 'g3')
      a.length > 0 && b.length > 0 || fail('empty walk')
      const names = b.map((s) => s.name)
      const back = []
      for (let i = names.length - 2; i >= 0; i--) { const s = (await tabs(page, () => true, { shift: true }))[0]; back.push(s.name) }
      eq(JSON.stringify(back.slice(0, names.length - 1)), JSON.stringify(names.slice(0, -1).reverse()), 'Shift+Tab visits the same stops in reverse')
      await open(page, fx(3))
      await page.evaluate(() => document.querySelector('[data-frame] h1').focus())
      const c = await tabs(page, (n) => n === 'Refresh')
      const miss = missingFrom(c.map((s) => s.name), [...NAMED_B, 'Refresh'])
      miss === null || fail(`layer 3 Tab stops lack "${miss}" in order`)
      await open(page, fx(1))
      await page.evaluate(() => [...document.querySelectorAll('[data-frame] nav[aria-label="Depth"] a')].find((e) => window.__t.txt(e) === 'Behaviour').focus())
      await page.press('Enter')
      await frameLayer(page, 2, 'Enter on Behaviour')
      await must(page, () => window.__t.txt(document.activeElement) === 'Behaviour', undefined, 'Enter on a layer-bar entry moved the focus off it')
      await open(page, fx(1))
      await page.evaluate(() => [...document.querySelectorAll('[data-frame] a, [data-frame] button')].find((e) => window.__t.txt(e) === 'Show in source').focus())
      await page.press('Enter')
      await must(page, () => document.activeElement?.tagName === 'H2' && document.activeElement.getAttribute('tabindex') === '-1' && document.activeElement.closest('[data-frame]')?.dataset.layer === '4', undefined, 'Enter on Show in source did not focus the layer-4 heading (h2 tabindex=-1)')
      await page.evaluate(() => history.back())
      await must(page, () => window.__t.txt(document.activeElement) === 'Show in source', undefined, 'Back did not return focus to Show in source')
      await open(page, '#/scenarios')
      await page.evaluate(() => document.querySelector('[data-sel="fx-d1"]').click())
      await must(page, () => document.activeElement?.tagName === 'H1', undefined, 'opening a frame from a row did not focus its title')
      await page.evaluate(() => history.back())
      await must(page, () => document.activeElement?.dataset?.sel === 'fx-d1', undefined, 'closing the frame (Back) did not return focus to its row')
      await open(page, '#/scenarios')
      await page.evaluate(() => { document.activeElement?.blur?.() })
      const h0 = await page.evaluate(() => location.hash)
      for (const k of ['j', 'k', 'g', '1', '2', '3', '4', '?', '/', 'f']) await page.press(k)
      eq(await page.evaluate(() => location.hash), h0, 'hash after single-key presses (no shortcuts in C.1)')
    } },

  { id: 'R-61', // focus is visible at every Tab stop, in the three treatments
    async run(page) {
      for (const t of TREATMENTS) {
        const { a, b } = await journey(page, t)
        for (const s of [...a, ...b]) {
          s.outlineStyle !== 'none' || fail(`${t}: "${s.name}" has outline-style none`)
          s.outlineWidth >= FOCUS_MIN_PX || fail(`${t}: "${s.name}" outline is ${s.outlineWidth}px, at least ${FOCUS_MIN_PX}px wanted`)
          eq(s.outlineColor, ACTION_RGB[s.inLeaf && t === 'g3' ? 'leaf' : t], `${t}: outline colour of "${s.name}"`)
        }
      }
    } },

  { id: 'R-62', // 390: one column, a bar of five
    async run(page) {
      for (const h of ['#/scenarios', fx(1), fx(2), fx(3), fx(4, '&at=14-19')]) {
        await open(page, h, { w: 390 })
        await settle(page, 100)
        const m = await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, wide: [...document.querySelectorAll('body *')].filter((e) => !e.closest('[data-scroll], pre, code') && e.clientWidth > 1 && e.scrollWidth > e.clientWidth + 1 && window.__t.vis(e)).map((e) => e.tagName + '.' + String(e.className).slice(0, 25)), inspect: document.querySelectorAll('[data-inspect]').length }))
        m.sw <= 390 || fail(`${h}: page scrollWidth ${m.sw} > 390`)
        eq(m.wide.length, 0, `${h}: elements wider than their box outside [data-scroll] (${m.wide.slice(0, 3).join(', ')})`)
        eq(m.inspect, 0, `${h}: [data-inspect] elements`)
      }
      await open(page, '#/scenarios', { w: 390 })
      const n = await page.evaluate(() => { const nav = document.querySelector('nav[aria-label="Places"]'); const r = nav.getBoundingClientRect(); return { pos: getComputedStyle(nav).position, bottom: r.bottom, left: r.left, right: r.right, vh: innerHeight, items: [...nav.querySelectorAll('a, button')].map((e) => { const b = e.getBoundingClientRect(); const t = [...e.querySelectorAll('*')].find((x) => [...x.childNodes].some((c) => c.nodeType === 3 && c.textContent.trim())) ?? e; return { word: window.__t.txt(e).replace(/[\s\d]+$/, ''), w: b.width, h: b.height, svg: !!e.querySelector('svg') && window.__t.vis(e.querySelector('svg')), font: parseFloat(getComputedStyle(t).fontSize) } }), top: r.top } })
      eq(n.pos, 'fixed', 'Places bar position')
      Math.abs(n.bottom - n.vh) <= LAYOUT_TOL_PX || fail(`Places bar bottom ${n.bottom} is not the viewport bottom ${n.vh}`)
      n.left <= LAYOUT_TOL_PX && n.right >= 390 - LAYOUT_TOL_PX || fail('Places bar does not span the width')
      eq(n.items.length, BAR_ENTRIES, 'bar entries'); eq(JSON.stringify(n.items.map((i) => i.word)), JSON.stringify(PLACE_WORDS), 'bar entries in order')
      for (const i of n.items) { i.h >= TOUCH_H_PX && i.w >= TOUCH_W_PX || fail(`bar entry "${i.word}" is ${i.w}x${i.h}, at least ${TOUCH_W_PX}x${TOUCH_H_PX} wanted`); i.svg || fail(`bar entry "${i.word}" shows no rune`); i.font >= FONT_FLOOR_PX || fail(`bar entry "${i.word}" word is ${i.font}px`) }
      for (const h of ['#/scenarios', fx(3)]) {
        await open(page, h, { w: 390 })
        const last = await page.evaluate(() => { for (const e of [document.querySelector('[data-frame-body]'), document.querySelector('main'), document.scrollingElement]) if (e) e.scrollTop = e.scrollHeight; const bar = document.querySelector('nav[aria-label="Places"]').getBoundingClientRect().top; const c = window.__t.focusables(document.querySelector('main')); return { bottom: Math.max(0, ...c.map((e) => e.getBoundingClientRect().bottom)), bar } })
        last.bottom <= last.bar + LAYOUT_TOL_PX || fail(`${h}: the last control ends at ${last.bottom}, under the bar top ${last.bar}`)
      }
    } },

  { id: 'R-63', // list or frame, one column
    async run(page) {
      await open(page, '#/scenarios', { w: 390 })
      const a = await must(page, () => document.querySelector('[data-list]') && { list: window.__t.vis(document.querySelector('[data-list]')), frame: window.__t.vis(document.querySelector('[data-frame]')) }, undefined, 'no [data-list] at 390')
      a.list || fail('the list is not shown at 390 on #/scenarios'); !a.frame || fail('a frame is laid out at 390 with no selection')
      await open(page, fx(2), { w: 390 })
      const b = await page.evaluate(() => { const f = document.querySelector('[data-frame]'); const first = window.__t.focusables(f)[0]; return { list: window.__t.vis(document.querySelector('[data-list]')), frame: window.__t.vis(f), first: window.__t.txt(first) } })
      b.frame || fail('the frame is not shown at 390 with a selection'); !b.list || fail('the list is still shown beside the frame at 390')
      eq(b.first, 'Back to list', 'first control of the frame')
      const w = await page.evaluate(() => { const f = document.querySelector('[data-frame]'); const inView = (e) => { const r = e.getBoundingClientRect(); return r.left >= -1 && r.right <= 391 }; return { actions: [...f.querySelectorAll('button')].filter((e) => ['Accept this decision', 'Refuse this decision', 'Ask for an explanation', 'Talk to the agent'].includes(window.__t.txt(e))).map(inView), bar: [...f.querySelectorAll('nav[aria-label="Depth"] a')].map(inView) } })
      eq(w.actions.length, ACTIONS.length, 'visible actions'); w.actions.every(Boolean) || fail('an action is clipped by the viewport'); eq(w.bar.length, 4, 'layer bar entries'); w.bar.every(Boolean) || fail('a layer bar entry needs horizontal scroll')
      for (const [l, parts] of [[1, ['Unknown: the measured effect on download time']], [3, ['Refresh', 'stale · rev f52a19c']], [4, ['sharing.law']]]) {
        await open(page, fx(l, l === 4 ? '&at=14-19' : ''), { w: 390 })
        const r = await page.evaluate((ps) => { const t = window.__t.txt(document.querySelector('[data-frame]')); const right = Math.max(...[...document.querySelectorAll('[data-frame] *')].filter((e) => !e.closest('[data-scroll], pre, code') && window.__t.vis(e)).map((e) => e.getBoundingClientRect().right)); return { missing: ps.filter((p) => !t.includes(p)), right, scroll: !!document.querySelector('[data-frame] [data-scroll]') } }, parts)
        eq(r.missing.length, 0, `layer ${l} at 390 lacks ${r.missing.join(', ')}`)
        r.right <= 390 + LAYOUT_TOL_PX || fail(`layer ${l}: content reaches ${r.right} px, beyond the viewport`)
        l !== 4 || r.scroll || fail('layer 4: the code block has no [data-scroll] container')
      }
      await open(page, fx(2), { w: 390 })
      await page.evaluate(() => { [...document.querySelectorAll('[data-frame] button')].find((e) => window.__t.txt(e) === 'Back to list').click() })
      await hashIs(page, '#/scenarios', 'Back to list')
    } },

  { id: 'R-64', // header budget at 390
    async run(page) {
      for (const l of [1, 2, 3, 4]) {
        await open(page, fx(l), { w: 390 })
        await must(page, () => !!document.querySelector('[data-frame-body]'), undefined, 'no [data-frame-body]')
        for (const y of [0, 600]) {
          await scrollBody(page, y)
          const h = await page.evaluate(() => document.querySelector('[data-frame-header]')?.getBoundingClientRect().height ?? -1)
          h > 0 || fail('no [data-frame-header]')
          h <= HEADER_MAX_PX || fail(`layer ${l}, scrolled ${y}: header is ${h} px high at 390, at most ${HEADER_MAX_PX}`)
        }
      }
    } },

  { id: 'R-67b', // the twelve frame screenshots
    async run(page) {
      let n = 0
      for (const t of TREATMENTS) for (const w of Object.keys(VIEWPORTS)) for (const l of [1, 3]) {
        await open(page, fx(l), { w: Number(w), t })
        await frameLayer(page, l, `${t} ${w} l${l}`)
        const banner = await page.evaluate(() => { const s = document.querySelector('[data-status-line]'); const r = s && s.getBoundingClientRect(); return !!s && window.__t.txt(s).includes('Fixture data') && r.bottom <= innerHeight + 1 })
        banner || fail(`${t} ${w} layer ${l}: the "Fixture data" status line is not visible in the viewport`)
        await shoot(page, `frame-l${l}`, t, Number(w)); n++
      }
      eq(n, FRAME_SHOTS, 'frame screenshots written')
    } },
]
export const RULES = [...PR1, ...PR2]
