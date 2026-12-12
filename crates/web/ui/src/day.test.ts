// The day proposal rules. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse } from './api.ts'
import { answerOutcome, answerWait, applyInput, applyOutcome, changeOf, controls, loadWords, openQuestions, requestLink, rows, toDayProposal, toggle, warningWords, whyWords } from './day.ts'

const p = toDayProposal({
  date: '2026-12-07',
  agenda: 'read',
  capacity: 300,
  blocks: 60,
  before: { load: 390, over: 90 },
  after: { load: 270, over: 0 },
  free: 30,
  stay: [
    { id: 'a', title: 'A', duration: 120, why: 'urgent' },
    { id: 's', title: 'S', duration: 150, why: 'slipped', from: '2026-12-04' },
  ],
  moves: [{ id: 'm', title: 'M', duration: 120, why: 'planned', to: '2026-12-08' }, { bad: 1 }],
  questions: [
    { id: 'q1', kind: 'overflow', item: 'x', title: 'Q1', options: [{ key: 'plan:2026-12-08', label: 'Tomorrow' }, { key: 'k' }], state: 'open' },
    { id: 'q2', kind: 'urgent', item: 'y', title: 'Q2', options: [], state: 'new' },
    { id: 'q3', kind: 'urgent', item: 'z', title: 'Q3', options: [], state: 'closed' },
  ],
  retire: [],
  warnings: [{ id: 'w', title: 'W', duration: 600, reason: 'too_long' }],
  changes: ['s@2026-12-07', 'm@2026-12-08'],
})!

test('a proposal keeps its sections and drops lines without id or title', () => {
  assert.equal(p.capacity, 300)
  assert.deepEqual(p.before, { load: 390, over: 90 })
  assert.deepEqual(p.stay.map((l) => l.id), ['a', 's'])
  assert.deepEqual(p.moves.map((l) => [l.id, l.to]), [['m', '2026-12-08']])
  assert.deepEqual(p.questions[0].options, [{ key: 'plan:2026-12-08', label: 'Tomorrow' }])
  assert.deepEqual(p.warnings, [{ id: 'w', title: 'W', duration: 600, reason: 'too_long' }])
  assert.equal(toDayProposal({}), null)
  assert.equal(toDayProposal({ date: 'd' }), null)
})

test('reasons are words, a slipped item says its old day', () => {
  assert.equal(whyWords({ why: 'urgent' }), 'Urgent')
  assert.equal(whyWords({ why: 'slipped', from: '2026-12-04' }), 'Slipped from Fri 4 Dec')
  assert.equal(whyWords({ why: 'slipped' }), 'Slipped')
  assert.equal(whyWords({ why: 'new' }), 'New')
  assert.equal(whyWords({ why: 'planned' }), 'Planned for today')
  assert.match(warningWords({ reason: 'too_long' }), /Longer than the room/)
  assert.match(warningWords({ reason: 'no_room' }), /No room in the next seven days/)
})

test('load words state the overflow only when there is one', () => {
  assert.equal(loadWords(p.before, 300), '6 h 30 of 5 h, 1 h 30 too much')
  assert.equal(loadWords(p.after, 300), '4 h 30 of 5 h')
})

test('a row is bound to its change by id, even when the id holds an at sign', () => {
  assert.equal(changeOf('s', p.changes), 's@2026-12-07')
  assert.equal(changeOf('a', p.changes), undefined)
  assert.equal(changeOf('x@y', ['x@y@2026-12-08', 'x@2026-12-09']), 'x@y@2026-12-08')
  const r = rows(p)
  assert.deepEqual(r.stay.map((x) => [x.id, x.change]), [['a', undefined], ['s', 's@2026-12-07']])
  assert.equal(r.stay[1].words, 'Slipped from Fri 4 Dec')
  assert.deepEqual(r.moves, [{ id: 'm', title: 'M', duration: 120, words: 'Planned for today · moves to Tue 8 Dec', change: 'm@2026-12-08' }])
})

test('the payload is the ticked changes, all by default, and none is an empty text', () => {
  assert.deepEqual(applyInput(p, new Set()), { changes: 's@2026-12-07,m@2026-12-08' })
  const off = toggle(new Set(), 'm@2026-12-08')
  assert.deepEqual(applyInput(p, off), { changes: 's@2026-12-07' })
  assert.deepEqual(applyInput(p, toggle(off, 's@2026-12-07')), { changes: '' })
  assert.deepEqual(applyInput(p, toggle(off, 'm@2026-12-08')), { changes: 's@2026-12-07,m@2026-12-08' })
  assert.deepEqual(applyInput(p, new Set(['gone@2026-12-09'])), { changes: 's@2026-12-07,m@2026-12-08' })
})

test('only stored open questions show as buttons; Apply counts ticks and new questions', () => {
  assert.deepEqual(openQuestions(p).map((q) => q.id), ['q1'])
  assert.deepEqual(controls(p, new Set()), { ticked: 2, fresh: 1, canApply: true, label: 'Apply (2)' })
  assert.equal(controls(p, new Set(['gone@2026-12-09'])).ticked, 2)
  assert.deepEqual(controls(p, new Set(p.changes)), { ticked: 0, fresh: 1, canApply: true, label: 'Ask 1 question' })
  assert.deepEqual(controls({ ...p, questions: [], changes: [] }, new Set()), { ticked: 0, fresh: 0, canApply: false, label: 'Apply' })
})

test('apply says what it did, and why a stale proposal was refused', () => {
  assert.deepEqual(applyOutcome({ ok: true, data: { planned: 1, asked: 2, retired: 0 } }), { ok: true, text: '1 task planned, 2 questions asked.' })
  assert.deepEqual(applyOutcome({ ok: true, data: { planned: 0, asked: 0, retired: 1 } }), { ok: true, text: '1 question retired.' })
  assert.deepEqual(applyOutcome({ ok: true, data: {} }), { ok: true, text: 'Nothing to change.' })
  const r = applyOutcome(parse('{"ok":false,"error":{"id":"proposal_changed","message":"m"}}'))
  assert.equal(r.ok, false)
  assert.match(r.text, /list changed since this proposal/)
})

test('answering: the planned day, each refusal in words, the window never prompted', () => {
  assert.deepEqual(answerOutcome({ ok: true, data: { planned: '2026-12-08' } }), { ok: true, text: 'Planned for Tue 8 Dec.' })
  for (const [id, re] of [['question_closed', /already answered/], ['question_stale', /situation changed/], ['option_invalid', /not offered/], ['not_a_question', /not a question/], ['item_not_found', /no longer exists/], ['pilot_only', /Only you/]] as const) {
    const o = answerOutcome({ ok: false, id, message: '' })
    assert.equal(o.ok, false)
    assert.match(o.text, re)
  }
  assert.match(answerOutcome({ ok: false, id: 'presence_required', message: '' }).text, /Touch ID window/)
  assert.equal(answerWait(true, true), null)
  assert.match(answerWait(true, false)!, /Open the Touch ID window/)
  assert.match(answerWait(true, undefined)!, /Open the Touch ID window/)
  assert.match(answerWait(false, true)!, /cannot take answers/)
})

test('an agent item leads by its id prefix: mg- Knowledge, ph- and cl- Progress, else its request', () => {
  assert.deepEqual(requestLink('mg-1'), { page: 'knowledge' })
  assert.deepEqual(requestLink('ph-st-5'), { page: 'roadmap' })
  assert.deepEqual(requestLink('cl-9'), { page: 'roadmap' })
  assert.deepEqual(requestLink('g-abc'), { page: 'cockpit', g: 'g-abc' })
  assert.deepEqual(requestLink('xmg-1'), { page: 'cockpit', g: 'xmg-1' })
})
