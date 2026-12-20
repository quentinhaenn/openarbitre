// Motion catalogue and age words (ST-203 R-22 literals, R-41): seven moments, each with a still equivalent built from the data.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { age, MOMENTS, stillOf } from './motion.ts'

test('age words from the first minute pair up to days; a clock in the future never shows a negative age (R-22)', () => {
  const CASES: [number, string][] = [[0, 'just now'], [119, 'just now'], [120, '2 min ago'], [3599, '59 min ago'], [3600, '1 h ago'], [86399, '23 h ago'], [86400, '1 d ago'], [-5, 'just now']]
  for (const [secs, words] of CASES) assert.equal(age(secs), words, String(secs))
})

test('the catalogue has exactly seven moments with their maximum lengths (R-41)', () => {
  assert.deepEqual(MOMENTS.map((m) => [m.id, m.maxMs]), [['revision', 600], ['strike', 400], ['broken', 0], ['unblocked', 400], ['new-ask', 400], ['agent-active', 0], ['phase', 400]])
  for (const m of MOMENTS) assert.ok(m.event.length > 0 && m.motion.length > 0, m.id)
})

// Times are built in local time: the still shows HH:MM in 24 h on the reader's clock.
const t1204 = new Date(2026, 11, 20, 12, 4)
const t1203 = new Date(2026, 11, 20, 12, 3)
const t1140 = new Date(2026, 11, 20, 11, 40)

test('the still equivalents are the literals of the spec (R-41)', () => {
  assert.equal(stillOf('revision', { ageSecs: 120 }), 'new · 2 min ago')
  assert.equal(stillOf('strike', { rev: 'f52a19c', at: t1204 }), 'verified 12:04 at f52a…')
  assert.equal(stillOf('broken', { rev: 'f52a19c', at: t1204 }), 'failed 12:04 at f52a…')
  assert.equal(stillOf('unblocked', { by: 'AT-11', at: t1203 }), 'unblocked by AT-11 (12:03)')
  assert.equal(stillOf('new-ask', { ageSecs: 120 }), 'new')
  assert.equal(stillOf('agent-active', { ageSecs: 180 }), 'working · last event 3 min ago')
  assert.equal(stillOf('phase', { phase: 'code', since: t1140 }), 'Phase: code · since 11:40')
})

test('boundaries: revision at age 0, new-ask at 599 and 600, short revisions, zero-padded time (R-41)', () => {
  assert.equal(stillOf('revision', { ageSecs: 0 }), 'new · just now')
  assert.equal(stillOf('new-ask', { ageSecs: 599 }), 'new')
  assert.equal(stillOf('new-ask', { ageSecs: 600 }), undefined)
  assert.equal(stillOf('new-ask', { ageSecs: 86400 }), undefined)
  assert.equal(stillOf('strike', { rev: 'abc', at: t1204 }), 'verified 12:04 at abc')
  assert.equal(stillOf('broken', { rev: 'a', at: t1204 }), 'failed 12:04 at a')
  assert.equal(stillOf('strike', { rev: 'f52a19c9e41b02', at: new Date(2026, 11, 20, 9, 5) }), 'verified 09:05 at f52a…')
  assert.equal(stillOf('unblocked', { by: 'AT-11', at: new Date(2026, 11, 20, 0, 0) }), 'unblocked by AT-11 (00:00)')
  assert.equal(stillOf('agent-active', { ageSecs: 30 }), 'working · last event just now')
})

test('a moment with missing data has no still, not a placeholder; an unknown id has none either (R-41)', () => {
  assert.equal(stillOf('revision', {}), undefined)
  assert.equal(stillOf('strike', { rev: 'f52a19c' }), undefined)
  assert.equal(stillOf('strike', { at: t1204 }), undefined)
  assert.equal(stillOf('strike', { rev: '', at: t1204 }), undefined)
  assert.equal(stillOf('broken', { at: t1204 }), undefined)
  assert.equal(stillOf('unblocked', { by: 'AT-11' }), undefined)
  assert.equal(stillOf('unblocked', { at: t1203 }), undefined)
  assert.equal(stillOf('new-ask', {}), undefined)
  assert.equal(stillOf('agent-active', {}), undefined)
  assert.equal(stillOf('phase', { phase: 'code' }), undefined)
  for (const id of ['nope', '', 'constructor', '__proto__', 'toString']) assert.equal(stillOf(id, { ageSecs: 120, rev: 'f52a19c', at: t1204, by: 'AT-11', phase: 'code', since: t1140 }), undefined, id)
})
