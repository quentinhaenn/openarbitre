// The read model of the friction inbox. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { contextOf, isCaptureKey, toFrictions } from './inbox.ts'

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
