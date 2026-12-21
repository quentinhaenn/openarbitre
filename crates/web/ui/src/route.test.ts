// Hash routes, places and the layer grammar (ST-203 R-11 to R-17). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { hashOf, href, PAGE_TITLE, PAGES, parseRoute, PLACE_ENTRY, PLACE_LABEL, PLACE_OF, PLACES, WORK_TABS, type Page, type Route } from './route.ts'

/** A route with every key present, as parseRoute returns it (deepEqual is strict about undefined keys). */
const full = (r: Partial<Route> & { page: Page }): Route => ({ project: undefined, g: undefined, m: undefined, sel: undefined, layer: undefined, at: undefined, ...r })

// --- R-11 pages and places ----------------------------------------------------------------------------------------
test('the pages, in order, with the two new ones at the end (R-11)', () => {
  assert.deepEqual([...PAGES], ['cockpit', 'agenda', 'review', 'roadmap', 'knowledge', 'laws', 'inbox', 'projects', 'terminals', 'agents', 'settings', 'project', 'new-project', 'scenarios'])
})
test('the five places and their words (R-11)', () => {
  assert.deepEqual([...PLACES], ['needs', 'work', 'laws', 'knowledge', 'more'])
  assert.deepEqual(PLACES.map((p) => PLACE_LABEL[p]), ['Needs you', 'Work', 'Laws', 'Knowledge', 'More'])
})
test('every page has exactly one place, the table of R-11 (R-11)', () => {
  assert.deepEqual(Object.keys(PLACE_OF).sort(), [...PAGES].sort())
  const want: Record<Page, string> = {
    cockpit: 'needs', agents: 'work', review: 'work', roadmap: 'work', laws: 'laws', knowledge: 'knowledge',
    settings: 'more', inbox: 'more', scenarios: 'more', agenda: 'more', projects: 'more', terminals: 'more', project: 'more', 'new-project': 'more',
  }
  assert.deepEqual({ ...PLACE_OF }, want)
  for (const page of PAGES) assert.ok((PLACES as readonly string[]).includes(PLACE_OF[page]), page)
})
test('a place entry opens its first page; Work has three tabs, all in Work, and no other page is in Work (R-11, F-05)', () => {
  assert.deepEqual({ ...PLACE_ENTRY }, { needs: 'cockpit', work: 'review', laws: 'laws', knowledge: 'knowledge' })
  assert.equal('more' in PLACE_ENTRY, false)
  assert.deepEqual([...WORK_TABS], ['review', 'agents', 'roadmap'])
  for (const t of WORK_TABS) assert.equal(PLACE_OF[t], 'work', t)
  assert.deepEqual(PAGES.filter((p) => PLACE_OF[p] === 'work').sort(), [...WORK_TABS].sort())
})
test('every page has a title, the old words kept (R-11)', () => {
  assert.deepEqual(Object.keys(PAGE_TITLE).sort(), [...PAGES].sort())
  for (const page of PAGES) assert.ok(PAGE_TITLE[page].length > 0, page)
  assert.equal(PAGE_TITLE.cockpit, 'Needs you')
  assert.equal(PAGE_TITLE.settings, 'Settings')
  assert.equal(PAGE_TITLE.scenarios, 'Scenarios')
  assert.equal(PAGE_TITLE.laws, 'Laws')
})

// --- R-12 round trip ----------------------------------------------------------------------------------------------
const PROJECT_PAGES: Page[] = ['project', 'cockpit', 'agenda', 'agents', 'review', 'knowledge', 'roadmap']
const SELS = [undefined, 'fx-d1', 'a b', 'x/y', 'é&=?#', 'x'.repeat(200)]
const PROJECTS = [undefined, 'p', 'a b', 'x/y', 'é&=?#']
test('parseRoute(hashOf(r)) is r for pages x projects x layers x awkward selections (R-12)', () => {
  let n = 0
  for (const page of ['cockpit', 'review', 'laws', 'knowledge', 'scenarios'] as Page[])
    for (const project of PROJECTS)
      for (const sel of SELS)
        for (const layer of [undefined, 1, 2, 3, 4] as (1 | 2 | 3 | 4 | undefined)[]) {
          if (layer !== undefined && sel === undefined) continue
          const r = full({ page, project: PROJECT_PAGES.includes(page) ? project : undefined, sel, layer })
          assert.deepEqual(parseRoute(hashOf(r)), r, hashOf(r))
          n++
        }
  assert.ok(n > 200)
})
test('g, m and a source range round-trip with the rest (R-12, R-15)', () => {
  const r = full({ page: 'laws', g: 'a b', m: 'é&', sel: 'REF-01', layer: 4, at: { start: 14, end: 19 } })
  assert.deepEqual(parseRoute(hashOf(r)), r)
  const one = full({ page: 'scenarios', sel: 'fx-d1', layer: 4, at: { start: 7, end: 7 } })
  assert.deepEqual(parseRoute(hashOf(one)), one)
})
test('pages outside the project menu drop the project, scenarios and laws included (R-12)', () => {
  for (const page of ['settings', 'inbox', 'scenarios', 'laws'] as Page[]) assert.equal(hashOf({ page, project: 'p' }), `#/${page}`, page)
})

// --- R-13 literals ------------------------------------------------------------------------------------------------
test('hash literals (R-13)', () => {
  assert.equal(hashOf({ page: 'scenarios', sel: 'fx-d1', layer: 3 }), '#/scenarios?sel=fx-d1&l=3')
  assert.equal(hashOf({ page: 'review', project: 'p', sel: 'a b', layer: 1 }), '#/review/p?sel=a%20b&l=1')
  assert.equal(hashOf({ page: 'laws', sel: 'REF-01', layer: 4, at: { start: 14, end: 19 } }), '#/laws?sel=REF-01&l=4&at=14-19')
  assert.equal(hashOf({ page: 'cockpit', project: 'p', g: 'g1', m: 'm2', sel: 's', layer: 2 }), '#/cockpit/p?g=g1&m=m2&sel=s&l=2')
  assert.deepEqual(parseRoute('#/cockpit/p?g=g1&m=m2&sel=s&l=2'), { page: 'cockpit', project: 'p', g: 'g1', m: 'm2', sel: 's', layer: 2, at: undefined })
  assert.equal(href({ page: 'scenarios' }), '#/scenarios')
})

// --- R-14 layer rules ---------------------------------------------------------------------------------------------
test('l is read only with sel; hashOf drops a layer without a selection (R-14)', () => {
  assert.equal(hashOf({ page: 'scenarios', layer: 3 }), '#/scenarios')
  assert.equal(parseRoute('#/scenarios?l=3').layer, undefined)
  assert.equal(parseRoute('#/scenarios?sel=&l=3').layer, undefined)
  assert.equal(parseRoute('#/scenarios?sel=s').layer, undefined)
})
test('an unknown layer falls back to 1; a valid one is read; the first of repeated keys wins (R-14)', () => {
  const l = (q: string) => parseRoute(`#/scenarios?sel=s&l=${q}`).layer
  for (const bad of ['0', '5', '-1', '9', '1.5', 'abc', '', '2x', '02', ' 2', '+2', '1e0']) assert.equal(l(bad), 1, `l=${bad}`)
  assert.equal(l('%32'), 2)
  for (const ok of [1, 2, 3, 4]) assert.equal(l(String(ok)), ok)
  assert.equal(l('1&l=3'), 1)
  assert.equal(l('3&l=1'), 3)
  for (const q of ['0', 'abc', '', '9']) assert.equal(Number.isNaN(l(q)), false)
})

// --- R-15 selection and range -------------------------------------------------------------------------------------
test('an empty sel is no selection (R-15)', () => {
  assert.equal(parseRoute('#/scenarios?sel=').sel, undefined)
})
test('at parses only as start-end with 1 <= start <= end, and only at layer 4 (R-15)', () => {
  const at = (q: string) => parseRoute(`#/laws?sel=s&l=4&at=${q}`).at
  assert.deepEqual(at('14-19'), { start: 14, end: 19 })
  assert.deepEqual(at('7-7'), { start: 7, end: 7 })
  for (const bad of ['14', '19-14', '0-3', 'a-b', '14-', '-3', '1.5-3', '1-2-3', '', '01x-3']) assert.equal(at(bad), undefined, `at=${bad}`)
  assert.equal(parseRoute('#/laws?sel=s&l=3&at=14-19').at, undefined)
  assert.equal(parseRoute('#/laws?sel=s&l=3&at=14-19').layer, 3)
  assert.equal(parseRoute('#/laws?sel=s&at=14-19').at, undefined)
  assert.equal(parseRoute('#/laws?at=14-19&l=4').at, undefined)
})
test('hashOf writes at only for layer 4 and a valid range (R-15)', () => {
  assert.equal(hashOf({ page: 'laws', sel: 's', layer: 3, at: { start: 14, end: 19 } }), '#/laws?sel=s&l=3')
  assert.equal(hashOf({ page: 'laws', sel: 's', layer: 4, at: { start: 19, end: 14 } }), '#/laws?sel=s&l=4')
  assert.equal(hashOf({ page: 'laws', sel: 's', layer: 4, at: { start: 0, end: 3 } }), '#/laws?sel=s&l=4')
  assert.equal(hashOf({ page: 'laws', sel: 's', layer: 4, at: { start: 1.5, end: 3 } }), '#/laws?sel=s&l=4')
})

// --- R-16 old hashes ----------------------------------------------------------------------------------------------
test('an old hash lands on the view that replaced its screen, keeping project and request (R-16)', () => {
  const to = (h: string) => parseRoute(h).page
  assert.deepEqual(['#/overview', '#/needs', '#/today', '#/prs', '#/progress', '#/sessions'].map(to), ['cockpit', 'cockpit', 'agenda', 'review', 'roadmap', 'agents'])
  assert.deepEqual(parseRoute('#/needs/p?g=g1'), full({ page: 'cockpit', project: 'p', g: 'g1' }))
  assert.deepEqual(parseRoute('#/sessions/p'), full({ page: 'agents', project: 'p' }))
})
test('the pages of the old UI parse as before, and an old hash never yields sel or layer (R-16)', () => {
  for (const [h, page, project] of [['#/cockpit', 'cockpit'], ['#/review', 'review'], ['#/agenda', 'agenda'], ['#/roadmap', 'roadmap'], ['#/knowledge', 'knowledge'], ['#/inbox', 'inbox'], ['#/projects', 'projects'], ['#/terminals', 'terminals'], ['#/agents', 'agents'], ['#/settings', 'settings'], ['#/project/p', 'project', 'p'], ['#/new-project', 'new-project']] as [string, Page, string?][]) {
    assert.deepEqual(parseRoute(h), full({ page, project }), h)
  }
  for (const h of ['#/overview', '#/needs/p?g=g1', '#/today', '#/prs', '#/progress', '#/sessions', '#/cockpit', '#/project/p']) {
    const r = parseRoute(h)
    assert.deepEqual([r.sel, r.layer, r.at], [undefined, undefined, undefined], h)
  }
})
test('a malformed percent escape in the project segment never throws (R-16)', () => {
  assert.equal(parseRoute('#/cockpit/%E0%A4%A').project, '%E0%A4%A')
  assert.equal(parseRoute('#/cockpit/my%20proj').project, 'my proj')
})

test('an empty or unknown hash opens the Cockpit (R-16)', () => {
  for (const h of ['', '#', '#/', '#/nope', '#/constructor', '#/__proto__']) assert.equal(parseRoute(h).page, 'cockpit', h)
})

// --- R-17 one entry per layer -------------------------------------------------------------------------------------
test('hashOf is a pure function of the route: a layer change is one new hash, never a mutation (R-17)', () => {
  const r: Route = full({ page: 'scenarios', sel: 'fx-d1', layer: 1 })
  const before = JSON.stringify(r)
  const a = hashOf(r)
  const b = hashOf({ ...r, layer: 2 })
  assert.notEqual(a, b)
  assert.equal(hashOf(r), a)
  assert.equal(JSON.stringify(r), before)
})
