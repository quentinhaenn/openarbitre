// Memory questions rules. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { alertOf, proposal, sidesOf, statementOf, toExamples, toQuestions } from './questions.ts'

const qs = toQuestions({
  questions: [
    { id: 'mq-1', kind: 'promotion', key: 'owns', state: 'open', sort: 'relation', domain: ['Person'], codomain: [] },
    { id: 'mq-2', kind: 'promotion', key: 'Dog', state: 'open', sort: 'class' },
    { id: 'mq-3', kind: 'contradiction', key: 'single_valued:owns', state: 'open', first: 'a', second: 'b', motif: 'explicit' },
    { kind: 'promotion', key: 'no-id' },
    { id: 'mq-4' },
  ],
})

test('questions keep kind, key and state; rows without id or key are dropped', () => {
  assert.deepEqual(qs.map((q) => [q.id, q.kind, q.key, q.state]), [['mq-1', 'promotion', 'owns', 'open'], ['mq-2', 'promotion', 'Dog', 'open'], ['mq-3', 'contradiction', 'single_valued:owns', 'open']])
  assert.deepEqual(toQuestions({}), [])
})

test('a promotion shows its proposed sort, domain and codomain; a contradiction shows nothing', () => {
  assert.equal(proposal(qs[0]), 'Proposed: a relation from Person to any.')
  assert.equal(proposal(qs[1]), 'Proposed: a class.')
  assert.equal(proposal(qs[2]), '')
})

test('an alert is worded; a seen one has no button; no alert gives null', () => {
  assert.deepEqual(alertOf({ alert: 'user_knowledge_withdrawn', alert_seen: false }), { text: 'A session withdrew a note you confirmed.', seen: false })
  assert.equal(alertOf({ alert: 'user_edge_retired', alert_seen: true })!.seen, true)
  assert.equal(alertOf({ alert: 'other' })!.text, 'other')
  assert.equal(alertOf({ statement: 'x' }), null)
})

test('an empty corrected statement is refused', () => {
  assert.equal(statementOf('   '), null)
  assert.equal(statementOf(' new text '), 'new text')
})

test('sides are told apart only for an explicit pair shown in one project', () => {
  const ex = toExamples({ examples: [{ project: 'p', statements: ['x holds', 'x does not hold'] }, { statements: ['no project'] }] })
  assert.deepEqual(ex, [{ project: 'p', statements: ['x holds', 'x does not hold'] }])
  assert.deepEqual(sidesOf(qs[2], ex), ['x holds', 'x does not hold'])
  assert.equal(sidesOf({ ...qs[2], motif: 'disjoint' }, ex), null)
  assert.equal(sidesOf(qs[2], [{ project: 'p', statements: ['one'] }]), null)
  assert.equal(sidesOf(qs[2], [...ex, { project: 'q', statements: ['y'] }]), null)
  assert.equal(sidesOf(qs[2], []), null)
})
