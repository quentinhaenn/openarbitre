import assert from 'node:assert/strict'
import { test } from 'node:test'
import { byPath, expand, hunks, pick, type Kind, type Window } from './excerpt.ts'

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

test('full diff groups windows by path, before side first', () => {
  const w = (side: string, path: string, start: number) => ({ side, path, start, end: start + 1, lines: [] as [number, string, Kind][] })
  const g = byPath([w('new', 'a', 5), w('new', 'b', 1), w('old', 'a', 9), w('new', 'a', 1)])
  assert.deepEqual(g.map((x) => x.path), ['a', 'b'])
  assert.deepEqual(g[0].windows.map((x) => `${x.side}${x.start}`), ['old9', 'new1', 'new5'])
})

const win = (side: string, rows: [number, Kind][]): Window => ({ side, path: 'a.rs', start: rows[0][0], end: rows.at(-1)![0], lines: rows.map(([n, k]) => [n, `${side}${n}`, k]) })
const blk = (occurrence: string, old?: { start: number; end: number }, nw?: { start: number; end: number }) => ({ occurrence, path: 'a.rs', fragments: [], old, new: nw })

test('hunks pairs the old and new range of one block and counts exact rows', () => {
  const ws = [win('old', [[1, 'ctx'], [2, 'ctx'], [3, 'del'], [4, 'ctx'], [5, 'ctx']]), win('new', [[1, 'ctx'], [2, 'ctx'], [3, 'add'], [4, 'add'], [5, 'ctx'], [6, 'ctx']])]
  const groups = hunks('a.rs', ws, [blk('x', { start: 3, end: 3 }, { start: 3, end: 4 }), blk('y', undefined, { start: 20, end: 21 })])
  assert.equal(groups.length, 1) // the second block's range is in no window
  const rows = groups[0]
  assert.deepEqual(rows.map((r) => `${r.kind}${r.n}`), ['ctx2', 'del3', 'add3', 'add4', 'ctx5'])
  assert.equal(rows.filter((r) => r.kind === 'add').length, 2)
  assert.equal(rows.filter((r) => r.kind === 'del').length, 1)
  assert.deepEqual(hunks('b.rs', ws, [blk('x', { start: 3, end: 3 })]), []) // another path
})
