import assert from 'node:assert/strict'
import { test } from 'node:test'
import { toPrList } from './prs.ts'
import { groupRows, scoreWords, SORT_MODES, sortRows, type ReviewRow, type SortMode } from './review.ts'

const row = (n: number, o: Partial<ReviewRow> = {}): ReviewRow => ({
  environment: 'employer', locator: `acme/app#${n}`, title: 't', author: 'a', headRef: 'b', head: 'h', base: 'main', state: 'open', draft: false,
  reviewRequested: false, crossRepo: false, checks: 'success', items: [], roles: [], additions: 1, deletions: 0,
  updatedAt: '2026-12-01T00:00:00Z', group: 1, impact: 'low', difficulty: 'S', ...o,
})
const day = (d: number) => `2026-12-${String(d).padStart(2, '0')}T00:00:00Z`
const ids = (rows: ReviewRow[]) => rows.map((r) => Number(r.locator.split('#')[1]))
const order = (mode: SortMode, rows: ReviewRow[]) => ids(sortRows(rows, mode))

const EIGHT = [
  row(1, { group: 4, impact: 'high', difficulty: 'XL', updatedAt: day(12) }),
  row(2, { group: 2, impact: 'low', checks: 'failure' }),
  row(3, { group: 2, impact: 'high', difficulty: 'L' }),
  row(4, { impact: 'unknown', difficulty: 'M' }),
  row(5, { impact: 'high', updatedAt: day(10) }),
  row(6, { impact: 'high', difficulty: 'XL', updatedAt: day(1), environment: 'personal' }),
  row(7, { impact: 'high', updatedAt: day(11) }),
  row(8, { group: 3, draft: true }),
]

test('the triage order: group, red checks in group 2, impact, difficulty, newest update', () => {
  assert.deepEqual(order('triage', EIGHT), [6, 7, 5, 4, 2, 3, 8, 1])
  assert.deepEqual(ids(EIGHT), [1, 2, 3, 4, 5, 6, 7, 8]) // the input is not reordered
})

test('red checks only move a row up inside group 2', () => {
  assert.deepEqual(order('triage', [row(1, { impact: 'high' }), row(2, { checks: 'failure' })]), [1, 2])
  assert.deepEqual(order('triage', [row(1, { group: 4, impact: 'high' }), row(2, { group: 4, checks: 'failure' })]), [1, 2])
})

test('impact ranks high, medium, unknown, low', () => {
  const rows = [row(1, { impact: 'low' }), row(2, { impact: 'unknown' }), row(3, { impact: 'medium' }), row(4, { impact: 'high' })]
  assert.deepEqual(order('triage', rows), [4, 3, 2, 1])
})

test('decisions come before difficulty, more first and none last; then the locator', () => {
  const rows = [row(1, { difficulty: 'XL' }), row(2, { decisions: 0 }), row(3, { decisions: 7 }), row(4, { decisions: 2, difficulty: 'L' })]
  assert.deepEqual(order('triage', rows), [3, 4, 2, 1])
  assert.deepEqual(order('triage', [row(3), row(1), row(2)]), [1, 2, 3])
})

test('a row with no group sorts with everything else', () => {
  assert.deepEqual(order('triage', [row(1, { group: undefined, impact: 'high' }), row(2, { group: 3 })]), [2, 1])
})

test('updated is newest first, age is oldest first', () => {
  const rows = [row(1, { updatedAt: day(5), group: 1 }), row(2, { updatedAt: day(9), group: 4 }), row(3, { updatedAt: day(2), group: 2 })]
  assert.deepEqual(order('updated', rows), [2, 1, 3])
  assert.deepEqual(order('age', rows), [3, 1, 2])
})

test('repo is A to Z ignoring case, triage order inside', () => {
  const rows = [
    row(1, { locator: 'acme/web#1' }),
    row(2, { locator: 'acme/app#2', group: 4 }),
    row(3, { locator: 'Acme/Beta#3' }),
    row(4, { locator: 'acme/app#4', group: 1 }),
  ]
  assert.deepEqual(order('repo', rows), [4, 2, 3, 1])
})

test('size counts added and removed lines, then the newest update', () => {
  const rows = [row(1, { additions: 10, deletions: 0 }), row(2, { additions: 1, deletions: 40, group: 4 }), row(3, { additions: 5, deletions: 5, updatedAt: day(9) }), row(4, { additions: 30 })]
  assert.deepEqual(order('size', rows), [2, 4, 3, 1])
})

test('impact ignores the groups', () => {
  const rows = [row(1, { group: 1, impact: 'low' }), row(2, { group: 4, impact: 'high' }), row(3, { group: 2, impact: 'medium', checks: 'failure' }), row(4, { group: 3, impact: 'high', decisions: 1 })]
  assert.deepEqual(order('impact', rows), [4, 2, 3, 1])
})

test('headings name the groups that have rows, in triage only', () => {
  const rows = [row(1, { group: 4 }), row(2, { group: 2 }), row(3, { group: 1 }), row(4, { group: 1, impact: 'high' }), row(5, { group: undefined })]
  assert.deepEqual(groupRows(rows, 'triage').map((s) => [s.heading, ids(s.rows)]), [
    ['Waiting for your review', [4, 3]],
    ['Yours, open', [2]],
    ['Everything else', [1, 5]],
  ])
  assert.deepEqual(groupRows([row(8, { group: 3 })], 'triage').map((s) => s.heading), ['Yours, draft'])
  assert.deepEqual(groupRows(rows, 'age').map((s) => [s.heading, ids(s.rows)]), [[null, [1, 2, 3, 4, 5]]])
  assert.deepEqual(groupRows([], 'triage'), [])
  assert.deepEqual(groupRows([], 'size'), [])
})

test('the score of a row', () => {
  assert.equal(scoreWords({ impact: 'high', difficulty: 'L' }), 'impact high · L')
  assert.equal(scoreWords({ impact: 'unknown', difficulty: 'M' }), 'impact unknown · M')
  assert.equal(scoreWords({ impact: 'low', difficulty: 'XL' }), 'impact low · XL')
  assert.equal(scoreWords({ impact: 'high' }), '')
  assert.equal(scoreWords({ difficulty: 'S' }), '')
})

test('the menu', () => {
  assert.deepEqual(SORT_MODES.map((m) => m.mode), ['triage', 'updated', 'age', 'repo', 'size', 'impact'])
})

test('the engine score is read; absent or unknown values are left out', () => {
  const pr = (o: object) => ({ locator: 'acme/app#1', head: 'h', ...o })
  const [a, b, c] = toPrList({ environment: 'employer', viewer: 'me', prs: [pr({ group: 2, impact: 'medium', difficulty: 'XL', decisions: 0 }), pr({}), pr({ group: 9, impact: 'huge', difficulty: 'XXL', decisions: '3' })] })!.prs
  assert.deepEqual([a.group, a.impact, a.difficulty, a.decisions], [2, 'medium', 'XL', 0])
  for (const p of [b, c]) assert.deepEqual([p.group, p.impact, p.difficulty, p.decisions], [undefined, undefined, undefined, undefined])
})
