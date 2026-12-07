// Level badge split. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { levelSplit } from './levels.ts'

test('1 critical among 3 waiting shows 1 in red and 2 in grey', () => {
  assert.deepEqual(levelSplit(1, 3), { urgent: 1, rest: 2, label: '1 to look at now (critical), 2 others' })
})

test('no critical request: all grey; one other is singular', () => {
  assert.deepEqual(levelSplit(0, 1), { urgent: 0, rest: 1, label: '1 other' })
})

test('a critical count above the total is capped at the total', () => {
  assert.deepEqual(levelSplit(5, 2), { urgent: 2, rest: 0, label: '2 to look at now (critical), 0 others' })
})
