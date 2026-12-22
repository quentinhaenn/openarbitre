import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as folds from './folds.ts'
import type { Comparison, Report } from './renderDecision.ts'

const at = (path: string, start: number, end = start) => ({ kind: 'code', ref: { revision: 'h' }, path, side: 'new', range: { start, end }, role: 'context', claim: 'call', support: [] })
const obs = (id: string, kind: string, evidence: ReturnType<typeof at>[] = []) => ({ id, analyzer: 'a', kind, text: id, evidence })
const block = (path: string, side: string, ...lines: number[]) => ({ occurrence: `${path}:${side}`, path, fragments: lines.map((line) => ({ id: `${path}:${side}:${line}`, line, side })) })
const comparison = (blocks: Comparison['blocks'] = [], observations: Comparison['observations'] = []): Comparison => ({ blocks, observations })
const quote = (id: string, source: string, path?: string, start = 1, end = start) => ({ id, role: 'unknown', source, ref: { type: 'blob', id: 'c0ffee', revision: 'h' }, path, range: path ? { start, end } : undefined, section: 'Open questions', text: `text of ${id}` })
const declared = (...xs: ReturnType<typeof quote>[]) => xs as unknown as Report['declared']
const ids = (xs: { id: string }[]) => xs.map((x) => x.id)
const A = '.ctdd/stories/ST-01/01_story.md'
const B = '.ctdd/stories/ST-02/01_story.md'

test('a story passage is "changed here" only when a new line of the comparison falls inside it', () => {
  const q = folds.quoteFolds(
    declared(quote('first', 'cycle_doc', A, 10, 20), quote('last', 'cycle_doc', A, 30, 40), quote('before', 'cycle_doc', A, 21, 29), quote('elsewhere', 'cycle_doc', B, 10, 20), quote('removed', 'cycle_doc', B, 50, 60)),
    comparison([block(A, 'new', 20, 30), block(B, 'old', 55), block('src/x.rs', 'new', 10)]),
  )
  assert.deepEqual(ids(q.changed), ['first', 'last'], 'both bounds count')
  assert.deepEqual(q.unchanged.map((g) => [g.story, ids(g.items)]), [['ST-01', ['before']], ['ST-02', ['elsewhere', 'removed']]])
  assert.equal(folds.storyWords(q), '2 passages changed here · 3 passages not changed here')
})

test('without a comparison no passage is said to be changed or unchanged', () => {
  const q = folds.quoteFolds(declared(quote('a', 'cycle_doc', A), quote('b', 'cycle_doc', B)), undefined)
  assert.deepEqual(ids(q.changed), [])
  assert.equal(folds.storyWords(q), '2 passages, not compared with this change')
})

test('every quote is in exactly one fold, whatever its source', () => {
  const xs = [quote('m1', 'commit'), quote('m2', 'commit'), quote('c1', 'comment', 'src/x.rs', 3), quote('c2', 'comment', 'src/y.rs', 3), quote('c3', 'comment', 'src/x.rs', 9), quote('s', 'cycle_doc', A), quote('new', 'a_source_nobody_knows')]
  const q = folds.quoteFolds(declared(...xs), comparison())
  assert.deepEqual(ids(q.commits), ['m1', 'm2'])
  assert.deepEqual(q.comments.map((g) => [g.path, ids(g.items)]), [['src/x.rs', ['c1', 'c3']], ['src/y.rs', ['c2']]])
  assert.deepEqual(ids(q.other), ['new'], 'an unknown source is shown, never dropped')
  const all = [...q.changed, ...q.unchanged.flatMap((g) => g.items), ...q.commits, ...q.comments.flatMap((g) => g.items), ...q.other]
  assert.deepEqual(ids(all).sort(), ids(xs).sort())
  assert.equal(folds.quoteWords(q), '2 commit messages · 3 code comments · 1 other')
  assert.equal(folds.quoteWords(folds.quoteFolds(declared(quote('m', 'commit')), comparison())), '1 commit message')
})

test('a closed fold names what weakens the change, in order', () => {
  const c = comparison([], [
    obs('m', 'mode'), obs('l', 'law-changed'), obs('r1', 'rule-removed'), obs('r2', 'rule-removed'),
    obs('w', 'assertions-lowered'), obs('t', 'test-removed'), obs('calls', 'callers', [at('src/a.rs', 1)]),
  ])
  assert.deepEqual(folds.observationWarnings(ids(c.observations), c), ['1 test removed', '1 test checking less', '2 rules removed', '1 law changed', '1 other to look at: mode'])
})

test('an observation a decision already cites is not named again', () => {
  const c = comparison([], [obs('t1', 'test-removed'), obs('t2', 'test-removed')])
  assert.deepEqual(folds.observationWarnings(['t2'], c), ['1 test removed'])
})

test('routine observations raise no warning; an unknown kind or a lost observation does', () => {
  const calm = ['callers', 'tests', 'lockfile', 'generated', 'rename'].map((k) => obs(k, k))
  const c = comparison([], [...calm, obs('x', 'a-kind-of-tomorrow')])
  assert.deepEqual(folds.observationWarnings(ids(calm), c), [])
  assert.deepEqual(folds.observationWarnings(['x'], c), ['1 other to look at: a-kind-of-tomorrow'])
  assert.deepEqual(folds.observationWarnings(['gone'], c), ['1 not in the comparison'])
})

test('binary files are named: nothing on the page can show what changed in them', () => {
  const c = comparison([], [obs('b1', 'binary'), obs('b2', 'binary')])
  assert.deepEqual(folds.observationWarnings(['b1'], c), ['1 binary file, content not shown'])
  assert.deepEqual(folds.observationWarnings(['b1', 'b2'], c), ['2 binary files, content not shown'])
})

test('widely used means ten places or more outside the tests', () => {
  const places = (n: number, path = 'src/a.rs') => Array.from({ length: n }, (_, i) => at(path, i + 1))
  const c = comparison([], [obs('nine', 'callers', [...places(9), ...places(30, 'crates/x/tests/a.rs'), ...places(30, 'crates/x/src/a_tests.rs'), ...places(30, 'src/a.test.ts')]), obs('ten', 'callers', places(10)), obs('more', 'callers', places(11)), obs('covered', 'tests', places(40))])
  assert.deepEqual(folds.observationWarnings(['nine'], c), [])
  assert.deepEqual(folds.observationWarnings(['ten'], c), ['1 changed item used in 10 places or more'])
  assert.deepEqual(folds.observationWarnings(ids(c.observations), c), ['2 changed items used in 10 places or more'])
})

test('a source that contradicts, in an observation no decision cites, is named first', () => {
  const c = comparison([], [obs('t', 'test-removed'), obs('no', 'callers', [{ ...at('src/a.rs', 1), role: 'contradicts' }])])
  assert.deepEqual(folds.observationWarnings(['t', 'no'], c), ['1 contradicted by a source', '1 test removed'])
  const removed = comparison([], [obs('r', 'rule-removed', [{ ...at('spec.md', 1), role: 'contradicts' }])])
  assert.deepEqual(folds.observationWarnings(['r'], removed), ['1 rule removed'], 'one fact is counted once')
})

test('the share of lines in no decision is rounded down, and says nothing at zero', () => {
  const a = (total: number, uncited: number) => ({ lines: { total, cited: total - uncited, mechanical: 0, uncited }, blocks: { explained: 0, partial: 0, unexplained: 0, mechanical: 0 } })
  assert.equal(folds.unexplainedWarning(a(1640, 1599)), '97% of the changed lines are in no decision')
  assert.equal(folds.unexplainedWarning(a(1000, 999)), '99% of the changed lines are in no decision', 'never 100 while one line is explained')
  assert.equal(folds.unexplainedWarning(a(1000, 1)), 'Less than 1% of the changed lines are in no decision')
  assert.equal(folds.unexplainedWarning(a(10, 10)), '100% of the changed lines are in no decision')
  assert.equal(folds.unexplainedWarning(a(10, 0)), null)
  assert.equal(folds.unexplainedWarning(null), 'Lines not counted: the report carries no line accounting')
})

test('the running head names a decision only when one is read', () => {
  const ds = [{ id: 'a' }, { id: 'b' }]
  assert.deepEqual(folds.reading(null, ds), { at: 'before', words: '2 decisions below' })
  assert.deepEqual(folds.reading(null, [{ id: 'a' }]), { at: 'before', words: '1 decision below' })
  assert.deepEqual(folds.reading('b', ds), { at: 'decision', id: 'b' })
  assert.deepEqual(folds.reading('past', ds), { at: 'past' })
  assert.equal(folds.reading(null, []), null)
  assert.deepEqual(folds.reading('of another report', ds), { at: 'before', words: '2 decisions below' })
})
