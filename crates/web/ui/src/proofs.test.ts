import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createProofs, gate, step } from './proofs.ts'

const evs = [{ key: 'a', role: 'contradicts' }, { key: 'b', role: 'supports' }, { key: 'c', role: 'supports' }]

test('a contradicting proof is shown open by default but only the pilot opening counts', () => {
  const p = createProofs()
  assert.equal(p.isOpen('f', 'd1', evs[0]), true)
  assert.equal(p.count('f', 'd1', evs), 0)
  p.setOpen('f', 'd1', 'b', true)
  assert.equal(p.count('f', 'd1', evs), 1)
  p.setOpen('f', 'd1', 'a', false)
  assert.equal(p.isOpen('f', 'd1', evs[0]), false)
  assert.equal(p.count('f', 'd1', evs), 1)
})

test('open state is per fixture and per decision', () => {
  const p = createProofs()
  p.openAll('f', 'd1', evs)
  assert.equal(p.count('f', 'd1', evs), 3)
  assert.equal(p.count('f', 'd2', evs), 0)
  assert.equal(p.count('g', 'd1', evs), 0)
})

test('inspecting a proof counts as opening it; closing the panel keeps it open', () => {
  const p = createProofs()
  p.inspect({ fx: 'f', dec: 'd1', key: 'c' })
  assert.deepEqual(p.target(), { fx: 'f', dec: 'd1', key: 'c' })
  assert.equal(p.count('f', 'd1', evs), 1)
  p.inspect(null)
  assert.equal(p.target(), null)
  assert.equal(p.count('f', 'd1', evs), 1)
})

test('subscribers hear every change and the snapshot moves', () => {
  const p = createProofs()
  let n = 0
  const off = p.subscribe(() => n++)
  const v0 = p.snapshot()
  p.setOpen('f', 'd1', 'b', true)
  p.inspect(null)
  assert.equal(n, 2)
  assert.notEqual(p.snapshot(), v0)
  off()
  p.inspect(null)
  assert.equal(n, 2)
})

test('the gate says how many proofs are open and what stays inert', () => {
  assert.deepEqual(gate(1, 3), { opened: false, text: 'Open the evidence to enable Accept / Refuse: 1 of 3 proofs opened by you.' })
  assert.equal(gate(3, 3).opened, true)
  assert.match(gate(3, 3).text, /Evidence opened\. .*no allowed_actions/)
  assert.match(gate(0, 1).text, /0 of 1 proof opened by you\./)
  assert.deepEqual(gate(0, 0), { opened: true, text: 'No evidence is attached to this decision: there is nothing to open. Accept and Refuse stay inert, the fixture serves no allowed_actions.' })
})

test('stepping moves one proof and stops at the ends', () => {
  const ks = ['a', 'b', 'c']
  assert.equal(step(ks, 'a', 1), 'b')
  assert.equal(step(ks, 'c', 1), 'c')
  assert.equal(step(ks, 'a', -1), 'a')
  assert.equal(step(ks, 'zz', 1), 'a')
})

test('gate names the source: the fixture by default, this report when live', () => {
  assert.match(gate(0, 1).text, /^Open the evidence/)
  assert.match(gate(1, 1, 'this report').text, /this report serves no allowed_actions/)
  assert.match(gate(1, 1).text, /the fixture serves no allowed_actions/)
})
