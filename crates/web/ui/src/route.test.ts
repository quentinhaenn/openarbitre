// Hash routes with a project. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { href, PAGES, parseRoute } from './route.ts'

test('the selected project rides on the pages of the sidebar project menu, and round-trips', () => {
  assert.equal(href({ page: 'agenda', project: 'a b' }), '#/agenda/a%20b')
  assert.equal(href({ page: 'cockpit', project: 'p' }), '#/cockpit/p')
  assert.deepEqual(parseRoute('#/agents/p'), { page: 'agents', project: 'p', g: undefined, m: undefined })
  assert.equal(href({ page: 'project', project: 'p' }), '#/project/p')
})

test('pages outside the project menu drop the project', () => {
  assert.equal(href({ page: 'settings', project: 'p' }), '#/settings')
  assert.equal(href({ page: 'inbox', project: 'p' }), '#/inbox')
})

test('the pages are the new views, the project and new-project pages', () => {
  assert.deepEqual([...PAGES], ['cockpit', 'agenda', 'review', 'roadmap', 'knowledge', 'inbox', 'projects', 'terminals', 'agents', 'settings', 'project', 'new-project'])
})

test('an old hash lands on the view that replaced its screen, keeping project and request', () => {
  const to = (h: string) => parseRoute(h).page
  assert.deepEqual([to('#/overview'), to('#/needs'), to('#/today'), to('#/prs'), to('#/progress'), to('#/sessions')], ['cockpit', 'cockpit', 'agenda', 'review', 'roadmap', 'agents'])
  assert.deepEqual(parseRoute('#/needs/p?g=g1'), { page: 'cockpit', project: 'p', g: 'g1', m: undefined })
})

test('an empty or unknown hash opens the Cockpit', () => {
  assert.equal(parseRoute('').page, 'cockpit')
  assert.equal(parseRoute('#/nope').page, 'cockpit')
})
