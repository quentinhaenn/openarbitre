// Frame logic: layers, layer memory, show in source, output info, provenance (ST-203 R-18 to R-24). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as frame from './frame.ts'
import { age, LAYERS, backFromSource, layerOf, openLayer, outputInfo, provenanceOf, rememberLayer, showInSource, type Layer } from './frame.ts'
import * as motion from './motion.ts'

// --- R-18 layers --------------------------------------------------------------------------------------------------
test('the four layers, in order (R-18)', () => {
  assert.deepEqual([...LAYERS], [{ n: 1, id: 'gist', label: 'Gist' }, { n: 2, id: 'behaviour', label: 'Behaviour' }, { n: 3, id: 'grounds', label: 'Grounds' }, { n: 4, id: 'source', label: 'Source' }])
})
test('layerOf keeps the integers 1 to 4 and falls back to 1 for everything else (R-18)', () => {
  for (const n of [1, 2, 3, 4]) assert.equal(layerOf(n), n)
  for (const bad of [0, 5, -1, 1.5, '2', '', NaN, Infinity, null, undefined, {}, [], true, 2.0000001]) assert.equal(layerOf(bad), 1, String(bad))
})

// --- R-19 layer memory --------------------------------------------------------------------------------------------
test('openLayer: the route wins, else the remembered layer of that id, else 1 (R-19)', () => {
  const empty = new Map<string, Layer>()
  assert.equal(openLayer(empty, 'fx-d1', undefined), 1)
  const m3 = rememberLayer(empty, 'fx-d1', 3)
  assert.equal(openLayer(m3, 'fx-d1', undefined), 3)
  assert.equal(openLayer(m3, 'fx-d1', 2), 2)
  assert.equal(openLayer(m3, 'fx-d2', undefined), 1)
})
test('rememberLayer is pure and stores layerOf of what it is given (R-19)', () => {
  const empty = new Map<string, Layer>()
  const m = rememberLayer(empty, 'fx-d1', 3)
  assert.equal(empty.size, 0, 'the input memory is not mutated')
  assert.notEqual(m, empty)
  assert.equal(m.get('fx-d1'), 3)
  assert.equal(rememberLayer(m, 'fx-d1', 9 as never).get('fx-d1'), 1)
  assert.equal(m.get('fx-d1'), 3, 'still not mutated')
  assert.equal(rememberLayer(m, 'fx-d2', 2).get('fx-d1'), 3, 'other ids keep their layer')
})
test('an empty or missing id stores nothing (R-19)', () => {
  const m = rememberLayer(new Map<string, Layer>(), 'fx-d1', 2)
  assert.equal(rememberLayer(m, '', 3).size, 1)
  assert.equal(rememberLayer(m, undefined as never, 3).size, 1)
  assert.equal(openLayer(m, '', undefined), 1)
})

// --- R-20, R-21 show in source and back ---------------------------------------------------------------------------
test('showInSource goes to layer 4 at the range and remembers the way back (R-20)', () => {
  assert.deepEqual(showInSource({ layer: 1, scroll: 300 }, { start: 14, end: 19 }), { layer: 4, at: { start: 14, end: 19 }, back: { layer: 1, scroll: 300 } })
  assert.deepEqual(showInSource({ layer: 3, scroll: 0 }, { start: 14, end: 19 }), { layer: 4, at: { start: 14, end: 19 }, back: { layer: 3, scroll: 0 } })
  assert.deepEqual(showInSource({ layer: 2, scroll: 12 }, { start: 7, end: 7 }), { layer: 4, at: { start: 7, end: 7 }, back: { layer: 2, scroll: 12 } })
})
test('an invalid range offers no control: undefined (R-20)', () => {
  const cur = { layer: 1 as Layer, scroll: 300 }
  for (const bad of [{ start: 0, end: 3 }, { start: 19, end: 14 }, { start: 1.5, end: 3 }, { start: 1, end: 3.5 }, { start: -1, end: 2 }, undefined, null, {}, { start: 3 }, { end: 3 }, { start: '1', end: '3' }])
    assert.equal(showInSource(cur, bad as never), undefined, JSON.stringify(bad))
})
test('backFromSource returns the stored way back (R-21)', () => {
  const s = showInSource({ layer: 1, scroll: 300 }, { start: 14, end: 19 })
  assert.ok(s)
  assert.deepEqual(backFromSource(s), { layer: 1, scroll: 300 })
})
test('a second hop from source never overwrites the way back with layer 4 (R-21)', () => {
  const first = showInSource({ layer: 1, scroll: 300 }, { start: 14, end: 19 })
  assert.ok(first)
  const second = showInSource({ layer: 4, scroll: 0, back: first.back }, { start: 20, end: 22 })
  assert.deepEqual(second, { layer: 4, at: { start: 20, end: 22 }, back: { layer: 1, scroll: 300 } })
})

// --- R-22 age identity --------------------------------------------------------------------------------------------
test('frame.age is motion.age, one definition (R-22)', () => {
  assert.equal(frame.age, motion.age)
  assert.equal(age, motion.age)
})

// --- R-23 output info ---------------------------------------------------------------------------------------------
test('a fresh output: revision, age, no action (R-23)', () => {
  assert.deepEqual(outputInfo({ rev: 'f52a19c', ageSecs: 120, currentRev: 'f52a19c' }), { revision: 'f52a19c', age: '2 min ago', stale: false, words: 'rev f52a19c · 2 min ago' })
})
test('an output behind the current revision is stale, with the refresh action (R-23)', () => {
  assert.deepEqual(outputInfo({ rev: 'f52a19c', ageSecs: 7200, currentRev: '9e41b02' }), { revision: 'f52a19c', age: '2 h ago', stale: true, words: 'stale · rev f52a19c · 2 h ago · current is 9e41b02', action: { id: 'refresh', label: 'Refresh' } })
})
test('a superseded output is stale too (R-23)', () => {
  assert.deepEqual(outputInfo({ rev: 'f52a19c', ageSecs: 60, superseded: true }), { revision: 'f52a19c', age: 'just now', stale: true, words: 'superseded · rev f52a19c · just now', action: { id: 'refresh', label: 'Refresh' } })
})
test('no revision reads "unknown", never an empty string, and is not stale by itself (R-23)', () => {
  for (const rev of ['', undefined]) {
    const o = outputInfo({ rev: rev as never, ageSecs: 60 })
    assert.equal(o.revision, 'unknown')
    assert.ok(o.words.includes('revision unknown'), o.words)
    assert.equal(o.stale, false)
    assert.equal('action' in o, false)
  }
})
test('staleness is claimed only when the engine says so (R-23)', () => {
  assert.equal(outputInfo({ rev: 'f52a19c', ageSecs: 60 }).stale, false)
  assert.equal('action' in outputInfo({ rev: 'f52a19c', ageSecs: 60 }), false)
  assert.equal(outputInfo({ rev: 'f52a19c', ageSecs: 9_999_999 }).stale, false, 'old is not stale')
})
test('revisions compare as exact strings (R-23)', () => {
  assert.equal(outputInfo({ rev: 'f52a19', ageSecs: 60, currentRev: 'f52a19c' }).stale, true)
  assert.equal(outputInfo({ rev: 'f52a19c', ageSecs: 60, currentRev: 'f52a19' }).stale, true)
  assert.equal(outputInfo({ rev: 'f52a19c', ageSecs: 60, currentRev: 'f52a19c' }).stale, false)
  assert.equal(outputInfo({ rev: 'F52A19C', ageSecs: 60, currentRev: 'f52a19c' }).stale, true)
})
test('invariants over a grid: fresh has no action; stale has the word first and the refresh action; revision and age are never empty (R-23)', () => {
  for (const rev of ['f52a19c', '', undefined, 'x'])
    for (const ageSecs of [0, 119, 120, 3600, 86400, -5])
      for (const currentRev of [undefined, 'f52a19c', '9e41b02'])
        for (const superseded of [undefined, false, true]) {
          const o = outputInfo({ rev: rev as never, ageSecs, currentRev, superseded })
          const label = JSON.stringify({ rev, ageSecs, currentRev, superseded })
          assert.ok(o.revision.length > 0 && o.age.length > 0, label)
          if (o.stale) {
            assert.match(o.words, /^(stale|superseded) · /, label)
            assert.deepEqual(o.action, { id: 'refresh', label: 'Refresh' }, label)
          } else {
            assert.equal('action' in o, false, label)
            assert.doesNotMatch(o.words, /^(stale|superseded)/, label)
          }
        }
})

// --- R-24 provenance ----------------------------------------------------------------------------------------------
test('raised by: three literals, resultFrom absent (R-24)', () => {
  assert.deepEqual(provenanceOf({ raised: { by: 'B report', rev: 'r3' } }), { raisedBy: 'Raised by B report · r3' })
  assert.deepEqual(provenanceOf({ raised: { by: 'A condition', id: 'blocked_by_pilot' } }), { raisedBy: 'Raised by A condition · blocked_by_pilot' })
  assert.deepEqual(provenanceOf({ raised: { by: 'CI', rev: 'run 481' } }), { raisedBy: 'Raised by CI · run 481' })
})
test('result from: two literals, raisedBy absent (R-24)', () => {
  assert.deepEqual(provenanceOf({ result: { kind: 'verdict', rev: 'r2', head: '9f8e7d6' } }), { resultFrom: 'Result from verdict · r2 on head 9f8e7d6' })
  assert.deepEqual(provenanceOf({ result: { kind: 'merge_verdict', head: '9f8e7d6' } }), { resultFrom: 'Result from merge verdict · head 9f8e7d6' })
})
test('both lines come in two fields, raised first; neither draws nothing (R-24)', () => {
  const both = provenanceOf({ raised: { by: 'B report', rev: 'r3' }, result: { kind: 'verdict', rev: 'r2', head: '9f8e7d6' } })
  assert.deepEqual(both, { raisedBy: 'Raised by B report · r3', resultFrom: 'Result from verdict · r2 on head 9f8e7d6' })
  assert.deepEqual(Object.keys(both), ['raisedBy', 'resultFrom'])
  assert.deepEqual(provenanceOf({}), {})
  assert.equal('raisedBy' in provenanceOf({}), false)
  assert.equal('resultFrom' in provenanceOf({}), false)
})
test('a raised revision never appears in the result line, and the reverse (R-24)', () => {
  const p = provenanceOf({ raised: { by: 'B report', rev: 'r3' }, result: { kind: 'verdict', rev: 'r2', head: '9f8e7d6' } })
  assert.equal(p.resultFrom?.includes('r3'), false)
  assert.equal(p.raisedBy?.includes('r2'), false)
  assert.equal(p.raisedBy?.includes('9f8e7d6'), false)
  assert.ok(p.raisedBy?.startsWith('Raised by '))
  assert.ok(p.resultFrom?.startsWith('Result from '))
})
