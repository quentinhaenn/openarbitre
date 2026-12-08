// The calendar sync mappers. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { byEnvironment, countsLine, opLine, toSync, unresolvedLine } from './calendarSync.ts'

const op = (o: string, environment: string, result = 'planned') => ({ op: o, key: 'k', title: 'Focus', start: '2026-01-16T09:00:00+01:00', end: '2026-01-16T10:30:00+01:00', environment, kind: 'focusTime', result })

test('an answer without counts is not a sync', () => {
  assert.equal(toSync({}), null)
})

test('a pilot answer keeps its operations, the counts and the unresolved blocks', () => {
  const s = toSync({ counts: { create: 2, update: 1, delete: 0, applied: 0, skipped: 0, unresolved: 1 }, operations: [op('create', 'personal'), { op: '' }], unresolved: [{ key: 'k2', reason: 'mixed_environments' }], stopped: '', written: false })!
  assert.equal(s.ops.length, 1)
  assert.equal(s.counts.create, 2)
  assert.deepEqual(s.unresolved, [{ key: 'k2', reason: 'mixed_environments' }])
})

test('a non-pilot answer has counts and no operation', () => {
  const s = toSync({ counts: { create: 1 } })!
  assert.deepEqual([s.ops, s.unresolved, s.counts.create], [[], [], 1])
})

test('operations are grouped by environment, employer first', () => {
  const g = byEnvironment([op('create', 'personal'), op('move', 'employer'), op('delete', 'personal')])
  assert.deepEqual(g.map((x) => [x.environment, x.ops.length]), [['employer', 1], ['personal', 2]])
})

test('a line names the verb, the times, the kind and the result', () => {
  assert.equal(opLine(op('create', 'employer')), 'Create "Focus" 09:00 to 10:30, focus time')
  assert.equal(opLine({ ...op('move', 'employer', 'skipped'), kind: 'plain' }), 'Move "Focus" 09:00 to 10:30, busy event (skipped: changed on the calendar since the preview)')
  assert.equal(opLine({ ...op('delete', 'employer', 'written'), title: '' }), 'Delete 09:00 to 10:30, focus time (written)')
})

test('the counts line tells a preview from a result', () => {
  const c = { create: 2, update: 1, delete: 1, applied: 3, skipped: 1, unresolved: 0 }
  assert.equal(countsLine({ counts: c, ops: [], unresolved: [], stopped: '', written: false }), '4 changes to write: 2 to create, 1 to move or rename, 1 to delete.')
  assert.equal(countsLine({ counts: { ...c, create: 0, update: 0, delete: 0 }, ops: [], unresolved: [], stopped: '', written: false }), 'The calendar already matches the plan.')
  assert.equal(countsLine({ counts: c, ops: [], unresolved: [], stopped: 'agenda_unreachable', written: true }), '3 written, 1 skipped. Stopped (agenda_unreachable): the rest was not tried.')
})

test('an unresolved block says why it is left alone', () => {
  assert.equal(unresolvedLine({ key: 'k', reason: 'unknown_environment' }), 'k: left alone, its tasks have no project with an environment.')
})
