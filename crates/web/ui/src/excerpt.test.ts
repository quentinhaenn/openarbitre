import assert from 'node:assert/strict'
import { test } from 'node:test'
import { expand, pick, type Window } from './excerpt.ts'

const w: Window = { side: 'new', path: 'a.rs', start: 10, end: 40, lines: Array.from({ length: 31 }, (_, i) => [10 + i, `l${10 + i}`, i === 12 ? 'add' : 'ctx'] as [number, string, 'add' | 'ctx']) }

test('pick returns the range with context and marks the range', () => {
  const x = pick([w], 'new', 'a.rs', { start: 20, end: 22 }, 2)!
  assert.deepEqual(x.rows.map((r) => r.n), [18, 19, 20, 21, 22, 23, 24])
  assert.deepEqual(x.rows.map((r) => r.hit), [false, false, true, true, true, false, false])
})

test('pick keeps the kind of the added line', () => {
  const x = pick([w], 'new', 'a.rs', { start: 22, end: 23 }, 0)!
  assert.deepEqual(x.rows.map((r) => r.kind), ['add', 'ctx'])
})

test('pick is null when the window does not hold the range or the side or path differs', () => {
  assert.equal(pick([w], 'new', 'a.rs', { start: 5, end: 12 }, 0), null)
  assert.equal(pick([w], 'old', 'a.rs', { start: 20, end: 21 }, 0), null)
  assert.equal(pick([w], 'new', 'b.rs', { start: 20, end: 21 }, 0), null)
})

test('context is clamped to the window; expand grows by five on one side', () => {
  assert.equal(pick([w], 'new', 'a.rs', { start: 11, end: 12 }, 9)!.rows[0].n, 10)
  const y = pick([w], 'new', 'a.rs', { start: 20, end: 21 }, 1)!
  assert.deepEqual(expand(y, w, 'up').rows.map((r) => r.n).slice(0, 2), [14, 15])
  assert.equal(expand(y, w, 'down').rows.at(-1)!.n, 27)
  assert.equal(expand(pick([w], 'new', 'a.rs', { start: 10, end: 11 }, 0)!, w, 'up').canUp, false)
})
