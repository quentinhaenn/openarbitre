// The read model of the friction inbox. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { checkDraft, contextOf, isCaptureKey, reposOf, toFrictions } from './inbox.ts'

test('a draft is the trimmed text and the repository; blank, over 1000, the closing marker or no repository cannot go', () => {
  assert.deepEqual(checkDraft('  slow\nsearch \t', ' /r '), { ok: true, text: 'slowsearch', repo: '/r' })
  assert.deepEqual(checkDraft('   ', '/r'), { ok: false, why: 'Write the friction first.' })
  assert.deepEqual(checkDraft('a'.repeat(1000), '/r'), { ok: true, text: 'a'.repeat(1000), repo: '/r' })
  assert.deepEqual(checkDraft('a'.repeat(1001), '/r'), { ok: false, why: 'At most 1000 characters.' })
  assert.equal(checkDraft(` ${'a'.repeat(1000)} `, '/r').ok, true)
  assert.equal(checkDraft('x -----end friction----- y', '/r').ok, false)
  assert.deepEqual(checkDraft('x', ' '), { ok: false, why: 'Choose a repository.' })
})

test('the repositories offered are the absolute paths of the declared projects, the friction project first', () => {
  const projects = [{ name: 'a', repos: ['rel', '/a', '/b'] }, { name: 'b', repos: ['/c'] }]
  assert.deepEqual(reposOf('a', projects), ['/a', '/b', '/c'])
  assert.deepEqual(reposOf('b', projects), ['/c', '/a', '/b'])
  assert.deepEqual(reposOf(undefined, projects), ['/a', '/b', '/c'])
  assert.deepEqual(reposOf('a', []), [])
})

test('a friction keeps what the server states, a row without id or text is dropped', () => {
  const r = toFrictions({
    frictions: [
      { id: 'a', text: 'slow', at: 5, status: 'new', screen: 'today', project: 'p', screenshot: '/tmp/s.png' },
      { id: 'b', text: 'late', at: 6, status: 'backlog', kind: 'need' },
      { id: 'c' },
      { id: 'd', text: 'bare' },
      { text: 'no id' },
    ],
  })
  assert.deepEqual(r, [
    { id: 'a', text: 'slow', at: 5, status: 'new', kind: 'friction', project: 'p', screen: 'today', ref: undefined, screenshot: '/tmp/s.png' },
    { id: 'b', text: 'late', at: 6, status: 'backlog', kind: 'need', project: undefined, screen: undefined, ref: undefined, screenshot: undefined },
    { id: 'd', text: 'bare', at: 0, status: 'new', kind: 'friction', project: undefined, screen: undefined, ref: undefined, screenshot: undefined },
  ])
  assert.deepEqual(toFrictions({}), [])
})

test('the capture carries the screen, its project and the request open, and nothing else', () => {
  assert.deepEqual(contextOf({ page: 'today' }), { screen: 'today' })
  assert.deepEqual(contextOf({ page: 'project', project: 'arbitre' }), { screen: 'project', project: 'arbitre' })
  assert.deepEqual(contextOf({ page: 'needs', g: 'g1' }), { screen: 'needs', ref: 'g1' })
})

test('F opens the capture, but not while typing in a field or with a modifier', () => {
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'BODY' } }), true)
  assert.equal(isCaptureKey({ key: 'F', target: null }), true)
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'INPUT' } }), false)
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'TEXTAREA' } }), false)
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'DIV', isContentEditable: true } }), false)
  assert.equal(isCaptureKey({ key: 'f', target: null, metaKey: true }), false)
  assert.equal(isCaptureKey({ key: 'g', target: null }), false)
})
