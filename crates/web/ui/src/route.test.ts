// Hash routes with a project. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { href, parseRoute } from './route.ts'

test('the selected project rides on the pages of the sidebar project menu, and round-trips', () => {
  assert.equal(href({ page: 'today', project: 'a b' }), '#/today/a%20b')
  assert.equal(href({ page: 'needs', project: 'p' }), '#/needs/p')
  assert.deepEqual(parseRoute('#/sessions/p'), { page: 'sessions', project: 'p', g: undefined, m: undefined })
  assert.equal(href({ page: 'project', project: 'p' }), '#/project/p')
})

test('pages outside the project menu drop the project', () => {
  assert.equal(href({ page: 'settings', project: 'p' }), '#/settings')
  assert.equal(href({ page: 'inbox', project: 'p' }), '#/inbox')
})
