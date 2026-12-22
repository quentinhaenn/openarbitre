import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createProofs, gate, step } from './proofs.ts'

const evs = [{ key: 'a' }, { key: 'b' }, { key: 'c' }]

test('only a proof shown in the reader counts, per fixture and per decision', () => {
  const p = createProofs()
  assert.equal(p.count('f', 'd1', evs), 0)
  p.inspect({ fx: 'f', dec: 'd1', key: 'b' })
  assert.equal(p.count('f', 'd1', evs), 0, 'not before its text is shown')
  p.mark({ fx: 'f', dec: 'd1', key: 'b' })
  p.mark({ fx: 'f', dec: 'd1', key: 'b' })
  assert.equal(p.count('f', 'd1', evs), 1)
  assert.equal(p.count('f', 'd2', evs), 0)
  assert.equal(p.count('g', 'd1', evs), 0)
  assert.equal(p.count('f', 'd1', [{ key: 'a' }]), 0)
})

test('closing the panel before the text arrives opens nothing; after it, the source stays opened', () => {
  const p = createProofs()
  p.inspect({ fx: 'f', dec: 'd1', key: 'c' })
  assert.deepEqual(p.target(), { fx: 'f', dec: 'd1', key: 'c' })
  p.inspect(null)
  assert.equal(p.count('f', 'd1', evs), 0)
  p.mark({ fx: 'f', dec: 'd1', key: 'c' })
  p.inspect(null)
  assert.equal(p.target(), null)
  assert.equal(p.count('f', 'd1', evs), 1)
})

test('subscribers hear every change and the snapshot moves', () => {
  const p = createProofs()
  let n = 0
  const off = p.subscribe(() => n++)
  const v0 = p.snapshot()
  p.inspect({ fx: 'f', dec: 'd1', key: 'b' })
  p.inspect(null)
  assert.equal(n, 2)
  assert.notEqual(p.snapshot(), v0)
  off()
  p.inspect(null)
  assert.equal(n, 2)
})

test('the gate says how many sources are open and what stays off', () => {
  assert.deepEqual(gate(1, 3), { opened: false, text: 'Accept and Refuse are off on sample data; sources opened: 1 of 3.' })
  assert.deepEqual(gate(3, 3), { opened: true, text: 'Every source opened. Accept and Refuse stay off: this is sample data, it cannot record a verdict.' })
  assert.deepEqual(gate(2, 3).opened, false)
  assert.deepEqual(gate(0, 0), { opened: false, text: 'No source is attached to this decision: nothing backs it here. Accept and Refuse stay off: this is sample data.' })
})

test('stepping moves one proof and stops at the ends', () => {
  const ks = ['a', 'b', 'c']
  assert.equal(step(ks, 'a', 1), 'b')
  assert.equal(step(ks, 'c', 1), 'c')
  assert.equal(step(ks, 'a', -1), 'a')
  assert.equal(step(ks, 'zz', 1), 'a')
})

test('a proof whose text could not be read is counted apart until it is read', () => {
  const p = createProofs()
  const t = { fx: 'f', dec: 'd1', key: 'a' }
  p.inspect(t)
  p.mark(t, false)
  assert.equal(p.count('f', 'd1', evs), 1)
  assert.equal(p.unread('f', 'd1', evs), 1)
  assert.equal(p.unread('f', 'd2', evs), 0)
  p.mark(t, true)
  assert.equal(p.unread('f', 'd1', evs), 0)
})

test('a read that failed never counts as opened; it keeps its cause until the text is shown (ST-235 R-2, R-5)', () => {
  const p = createProofs()
  const at = { fx: 'f', dec: 'd1', key: 'a' }
  p.fail(at, 'no answer after 20 s')
  assert.equal(p.count('f', 'd1', evs), 0)
  assert.equal(p.unread('f', 'd1', evs), 1)
  assert.equal(p.cause(at), 'no answer after 20 s')
  assert.equal(p.cause({ ...at, key: 'b' }), null)
  p.mark(at)
  assert.deepEqual([p.count('f', 'd1', evs), p.unread('f', 'd1', evs), p.cause(at)], [1, 0, null])
  p.fail(at, 'later failure')
  assert.equal(p.count('f', 'd1', evs), 1, 'what was shown once stays opened')
})

test('a retry forgets the failure, and is a new state for the page (ST-235 R-5)', () => {
  const p = createProofs()
  const at = { fx: 'f', dec: 'd1', key: 'a' }
  p.fail(at, 'x')
  const v = p.snapshot()
  p.retry(at)
  assert.equal(p.cause(at), null)
  assert.equal(p.unread('f', 'd1', evs), 0)
  assert.equal(p.count('f', 'd1', evs), 0)
  assert.notEqual(p.snapshot(), v)
})

