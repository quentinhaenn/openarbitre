import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Obj } from './api.ts'
import { askInput, mergeRefusal, overrideInput, owedLines, reviewsOf, settleInput, verdictInput, type Reviews } from './verdicts.ts'

const H = 'a'.repeat(40)
const D = { id: 'd1', revision: 'r1' }

test('inputs: each gesture sends what the engine declares, a reason only where one goes', () => {
  assert.deepEqual(verdictInput('o/r#7', H, D, 'accepted', 'ignored'), { pr: 'o/r#7', head: H, decision: 'd1', review_revision: 'r1', verdict: 'accepted' })
  assert.deepEqual(verdictInput('o/r#7', H, D, 'rejected', 'too wide'), { pr: 'o/r#7', head: H, decision: 'd1', review_revision: 'r1', verdict: 'rejected', reason: 'too wide' })
  assert.deepEqual(verdictInput('o/r#7', H, D, 'acknowledged'), { pr: 'o/r#7', head: H, decision: 'd1', review_revision: 'r1', verdict: 'acknowledged' })
  assert.deepEqual(verdictInput('o/r#7', H, D, 'acknowledged', 'seen'), { pr: 'o/r#7', head: H, decision: 'd1', review_revision: 'r1', verdict: 'acknowledged', reason: 'seen' })
  assert.deepEqual(askInput('o/r#7', H, D, 'why 30?'), { pr: 'o/r#7', head: H, decision: 'd1', review_revision: 'r1', question: 'why 30?', fragments: [] })
  assert.deepEqual(settleInput('o/r#7', 'config:x', 'fixed since'), { pr: 'o/r#7', objection: 'config:x', outcome: 'settled', reason: 'fixed since' })
  assert.deepEqual(overrideInput('o/r#7', { head: H, report: 'rep-1', version: 4 }, ['analysis_partial'], 'too large to analyse'), { pr: 'o/r#7', head: H, report: 'rep-1', review_version: 4, codes: ['analysis_partial'], reason: 'too large to analyse' })
})

// `diff.reviews` as the engine writes it (crates/cli/src/wiring/diff_review.rs)
const act = (verdict: string, reason_required = false, note = '') => ({ verdict, reason_required, note })
const row = (id: string, state: string, o: Obj = {}) => ({ id, review_revision: `rev-${id}`, state, held: [], changed: [], actions: [], ...o })
const ask = (decision: string, revision: string, o: Obj = {}) => ({ id: `q-${decision}`, target: { decision, review_revision: revision }, question: `why ${decision}?`, at: 10, open: true, answers: [], ...o })
const answered = (text: string, applicable = true) => ({ open: false, answers: [{ event: 'e1', responder: 's-1', text, applicable, at: 11 }] })
const served = (o: Obj = {}): Reviews => reviewsOf({ ok: true, data: { pr: 'o/r#7', review_version: 4, analysed: true, head: H, report: 'rep-1', rejections: { state: 'known', carriers: [] }, decisions: [], requests: [], blocks: [], ...o } })
const read = (r: Reviews) => {
  assert.equal(r.kind, 'read')
  return r as Extract<Reviews, { kind: 'read' }>
}

test('states: as the engine gives them, asked for clarification_requested, answered when an applying answer is at this revision', () => {
  const r = read(served({
    decisions: [
      row('new', 'to_review'), row('ok', 'accepted'), row('no', 'rejected', { verdict: 'rejected', reason: 'too wide' }), row('old', 'stale', { verdict: 'accepted' }),
      row('q', 'clarification_requested'), row('a', 'to_review'), row('before', 'to_review'), row('void', 'to_review'),
    ],
    requests: [
      ask('q', 'rev-q'), ask('a', 'rev-a', answered('because of CI')),
      ask('before', 'rev-of-yesterday', answered('about other code')), ask('void', 'rev-void', answered('too late', false)),
    ],
  }))
  assert.deepEqual(r.decisions?.map((d) => [d.id, d.state]), [['new', 'to_review'], ['ok', 'accepted'], ['no', 'rejected'], ['old', 'stale'], ['q', 'asked'], ['a', 'answered'], ['before', 'to_review'], ['void', 'to_review']])
  assert.equal(r.decisions?.[2].reason, 'too wide')
  assert.deepEqual(r.decisions?.[4].asked, { question: 'why q?', open: true, answer: null, responder: null })
  assert.deepEqual(r.decisions?.[5].asked, { question: 'why a?', open: false, answer: 'because of CI', responder: 's-1' })
  assert.deepEqual([r.head, r.report, r.version], [H, 'rep-1', 4])
})

test('actions: only those the engine lists, with its reason flag and note', () => {
  const r = read(served({ decisions: [row('a', 'accepted', { actions: [act('rejected', true), act('clarification_requested')] }), row('b', 'to_review')] }))
  assert.deepEqual(r.decisions?.[0].actions, [{ verdict: 'rejected', reasonRequired: true, note: '' }, { verdict: 'clarification_requested', reasonRequired: false, note: '' }])
  assert.deepEqual(r.decisions?.[1].actions, [])
})

test('unreadable: said, and neither decisions nor refusals read as none', () => {
  const why = 'the review-log record d1/5 cannot be read'
  const r = read(reviewsOf({ ok: true, data: { pr: 'o/r#7', review_version: 4, analysed: true, head: H, report: 'rep-1', unreadable: why, rejections: { state: 'unknown', reason: why } } }))
  assert.deepEqual([r.unreadable, r.decisions, r.owed, r.owedUnknown], [why, null, null, why])
  assert.equal(owedLines(r).length, 1)
  assert.match(owedLines(r)[0], /the review-log record d1\/5 cannot be read/)
  assert.deepEqual(reviewsOf({ ok: false, id: 'store_busy', message: 'the store is busy' }).kind, 'refused')
  assert.match((reviewsOf({ ok: false, id: 'store_busy', message: 'the store is busy' }) as { text: string }).text, /the store is busy|store_busy/)
})

test('outstanding refusals: one line each, of the three kinds, with the reason; none, no line', () => {
  const r = served({ rejections: { state: 'known', carriers: [
    { kind: 'decision', id: 'd1', review_revision: 'r1', at: 1, reason: 'too wide', actions: [act('accepted')] },
    { kind: 'withdrawn', id: 'gone', review_revision: 'r0', at: 2, reason: 'wrong file', actions: [act('acknowledged')] },
    { kind: 'objection', id: 'config:x', summary: 'old words', reason: 'not this', at: 3, actions: [] },
  ] } })
  const lines = owedLines(r)
  assert.equal(lines.length, 3)
  assert.match(lines[0], /too wide/)
  assert.match(lines[1], /gone.*wrong file|wrong file.*gone/)
  assert.match(lines[2], /old words/)
  assert.match(lines[2], /not this/)
  assert.deepEqual(read(r).owed?.map((o) => [o.kind, o.id, o.revision, o.actions.map((a) => a.verdict)]), [['decision', 'd1', 'r1', ['accepted']], ['withdrawn', 'gone', 'r0', ['acknowledged']], ['objection', 'config:x', null, []]])
  assert.deepEqual(owedLines(served()), [])
})

// Rows as RG-ST223-19 words them; the engine does not serve them yet.
test('a refused merge: the engine reasons in its words, and only the codes it allows to override', () => {
  const rows = [
    { dimension: 'freshness', state: 'ok', reasons: [] },
    { dimension: 'analysis', state: 'refused', reasons: [{ code: 'analysis_partial', text: 'The analysis is partial.', override_allowed: true }] },
    { dimension: 'rejections', state: 'refused', reasons: [{ code: 'rejection_outstanding', text: 'A rejection is owed on d1.', override_allowed: false }] },
    { dimension: 'cycle', state: 'warning', reasons: [{ code: 'no_work_item', text: 'No work item.', override_allowed: false }] },
  ]
  const m = mergeRefusal({ ok: false, id: 'merge_refused', message: 'refused', data: { pr: 'o/r#7', rows } })
  assert.deepEqual(m, { lines: ['The analysis is partial.', 'A rejection is owed on d1.'], codes: ['analysis_partial'] })
  assert.equal(mergeRefusal({ ok: false, id: 'pr_head_moved', message: 'moved' }), null)
})
