import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as folds from './folds.ts'
import { gateOf } from './gateReads.ts'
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

const row = (id: string, o: Partial<folds.Ranked> = {}): folds.Ranked => ({ id, path: `${id}.rs`, uses: 0, risk: 'medium', refused: false, contradicted: false, ...o })

test('decisions rank by refusal or contradiction, then risk, then uses, then path', () => {
  const r = folds.rankDecisions([
    row('low', { risk: 'low', uses: 99 }), row('b', { uses: 2 }), row('unknown', { risk: null }), row('a', { uses: 2 }),
    row('used', { uses: 3 }), row('high', { risk: 'high' }), row('contra', { risk: 'low', contradicted: true }), row('refused', { risk: 'low', refused: true, uses: 1 }),
  ])
  assert.deepEqual(r.listed, ['refused', 'contra', 'high', 'unknown', 'used', 'a', 'b'])
  assert.deepEqual(r.rest, ['low'])
  assert.equal(r.highest, 'low')
})

test('seven decisions are all listed; refused, contradicted and high ones are never in the rest', () => {
  assert.deepEqual(folds.rankDecisions(Array.from({ length: 7 }, (_, i) => row(`d${i}`))).rest, [])
  const many = [...Array.from({ length: 9 }, (_, i) => row(`h${i}`, { risk: 'high' })), row('m'), row('l', { risk: 'low' })]
  const r = folds.rankDecisions(many)
  assert.equal(r.listed.length, 9)
  assert.deepEqual([r.rest, r.highest], [['m', 'l'], 'medium'])
})

const DEC = (id: string, evidence: ReturnType<typeof at>[] = [at(`${id}.rs`, 1)], observations: string[] = []) => ({ id, after: { text: id, basis: 'fact' }, evidence, observations })
const report = (o: Record<string, unknown> = {}) => ({ status: 'complete', repo: 'r', pr: 1, head: 'h', base: { resolved: 'b' }, decisions: [DEC('one')], unaddressed: [], withdrawn: [], analyzers: [{ name: 'a' }], limits: [], residuals: { fragments: { total: 10, cited: 10, mechanical: 0, uncited: 0 }, blocks: { explained: 1, partial: 0, unexplained: 0, mechanical: 0 } }, ...o }) as unknown as Report
const sumDec = (coverage = 'respects', o: Record<string, unknown> = {}) => ({ id: 'one', category: 'config', summary: 'one', files: ['one.rs'], risk: 'high', coverage, digest: '0123456789abcdef', review: 'to_review', ...o })
const summary = (o: Record<string, unknown> = {}) => gateOf({ ok: true, data: { base: 'b', head: 'h', verdict: 'pass', rules: [{ name: 'layers', state: 'ok', violations: 0 }], zones_lowered: [], base_refused: false, decisions: [sumDec()], ...o } })
const GREEN = { label: 'Checks', state: 'info' as const, word: 'none failing', text: '1 check' }
const NONE = { label: 'Checks', state: 'unknown' as const, text: 'GitHub reports no check on this head.' }
const idsOf = (xs: folds.Risk[]) => xs.map((x) => x.id)
const one = (xs: folds.Risk[], id: string) => xs.find((x) => x.id === id)!

test('a change with nothing to say has no risk line', () => {
  assert.deepEqual(folds.risks(report(), comparison(), summary(), GREEN), [])
})

test('no check, no rule, an uncovered decision and an unread summary are never good news', () => {
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), summary(), NONE)), ['no-check'])
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), summary({ rules: [] }), GREEN)), ['no-rule'])
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), summary({ decisions: [sumDec('uncovered')] }), GREEN)), ['no-rule'])
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), summary({ base_refused: true }), GREEN)), ['base-rules'])
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), summary({ base_refused: undefined }), GREEN)), ['base-rules'])
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), { kind: 'down' }, GREEN)), ['decisions'])
  assert.deepEqual(idsOf(folds.risks(report(), comparison(), summary({ decisions: undefined, decisions_error: 'change_too_large' }), GREEN)), ['decisions'])
})

test('laws, rules, zones and tests have their line with names; a cited one too', () => {
  const c = comparison([], [obs('the law L-1', 'law-changed'), obs('rule layers', 'rule-removed'), obs('test a', 'test-removed'), obs('test b', 'assertions-lowered')])
  const r = folds.risks(report({ decisions: [DEC('one', undefined, ['rule layers'])], unaddressed: ['the law L-1', 'test a', 'test b'] }), c, summary({ rules: [{ name: 'deps', state: 'weakened', violations: 0 }], zones_lowered: ['src/auth.rs'] }), GREEN)
  assert.deepEqual(idsOf(r), ['law-changed', 'rule-removed', 'rule-weakened', 'zone-lowered', 'tests'])
  assert.equal(one(r, 'tests').words, '1 test removed, 1 checking less')
  assert.deepEqual(one(r, 'rule-removed').names, ['rule layers'])
  assert.deepEqual(one(r, 'rule-weakened').names, ['deps'])
  assert.deepEqual(one(r, 'zone-lowered').names, ['src/auth.rs'])
  assert.match(one(r, 'law-changed').words, /1 law changed/)
})

test('contradiction, missing source, structural, unknown kind, wide use and lines each have a line; routine kinds none', () => {
  const wide = obs('wide one', 'callers', Array.from({ length: 10 }, (_, i) => at('src/b.rs', i + 1)))
  const narrow = obs('narrow', 'callers', [at('src/c.rs', 1)])
  const c = comparison([], [wide, narrow, obs('dep x', 'dependency'), obs('dep y', 'dependency'), obs('new kind', 'from-tomorrow'), obs('lock', 'lockfile'), obs('pic', 'binary')])
  const against = { ...at('one.rs', 1), role: 'contradicts' }
  const r = folds.risks(report({ decisions: [DEC('one', [against]), DEC('two', [])], unaddressed: c.observations.map((o) => o.id), residuals: { fragments: { total: 100, cited: 3, mechanical: 0, uncited: 97 }, blocks: { explained: 1, partial: 0, unexplained: 1, mechanical: 0 } } }), c, summary(), GREEN)
  assert.deepEqual(idsOf(r).sort(), ['contradicted', 'no-source', 'obs:binary', 'obs:dependency', 'obs:from-tomorrow', 'unexplained', 'wide'])
  assert.deepEqual(one(r, 'contradicted').at, ['one'])
  assert.deepEqual(one(r, 'no-source').at, ['two'])
  assert.deepEqual([one(r, 'obs:dependency').at, one(r, 'obs:dependency').fold], [['dep x', 'dep y'], 'observations'])
  assert.match(one(r, 'obs:dependency').words, /2/)
  assert.match(one(r, 'obs:from-tomorrow').words, /from-tomorrow/)
  assert.equal(one(r, 'unexplained').words, '97% of this change is in no decision')
  assert.equal(one(r, 'wide').words, 'Widely used code in no decision')
  assert.equal(one(r, 'no-source').words, '1 decision without a source')
})

test('every warning of the observation fold is a line of the list', () => {
  const c = comparison([], [obs('t', 'test-removed'), obs('r', 'rule-removed'), obs('m', 'mode'), obs('n', 'from-tomorrow'), obs('z', 'generated', [{ ...at('a.rs', 1), role: 'contradicts' }])])
  const unaddressed = c.observations.map((o) => o.id)
  const words = folds.risks(report({ unaddressed }), c, summary(), GREEN).map((x) => x.words).join(' | ')
  for (const w of folds.observationWarnings(unaddressed, c).filter((w) => !/to look at/.test(w))) assert.ok(words.includes(w), `${w} in ${words}`)
  assert.match(words, /mode/)
  assert.match(words, /from-tomorrow/)
})

test('a report that cannot say, no analyzer and each limit have a line', () => {
  assert.equal(folds.risks(report({ status: 'unavailable', decisions: undefined, residuals: undefined }), undefined, summary(), GREEN)[0].id, 'report')
  assert.ok(idsOf(folds.risks(report({ status: 'partial' }), comparison(), summary(), GREEN)).includes('report'))
  assert.ok(idsOf(folds.risks(report({ analyzers: [] }), comparison(), summary(), GREEN)).includes('no-analyzer'))
  const r = folds.risks(report({ limits: [{ code: 'unread_files', text: '4 files were not read' }, { code: 'code_of_tomorrow', text: 'something new' }, { code: 'pr_body_unavailable', text: 'x' }] }), comparison(), summary(), GREEN)
  assert.deepEqual(idsOf(r), ['limit:unread_files', 'limit:code_of_tomorrow'])
  assert.match(one(r, 'limit:unread_files').words, /4 files were not read/)
})

test('the list keeps the order and the words of the accepted mock-up', () => {
  const wide = obs('w', 'callers', Array.from({ length: 10 }, (_, i) => at('src/b.rs', i + 1)))
  const c = comparison([], [wide, obs('t', 'test-removed'), obs('a', 'assertions-lowered'), obs('b', 'assertions-lowered')])
  const r = folds.risks(report({ decisions: [DEC('one'), DEC('two', []), DEC('three', []), DEC('four')], unaddressed: ['w', 't', 'a', 'b'], residuals: { fragments: { total: 100, cited: 3, mechanical: 0, uncited: 97 }, blocks: { explained: 1, partial: 0, unexplained: 1, mechanical: 0 } } }), c, summary({ rules: [] }), NONE)
  assert.deepEqual(idsOf(r), ['unexplained', 'no-check', 'no-rule', 'tests', 'wide', 'no-source'])
  assert.deepEqual(r.map((x) => x.words), ['97% of this change is in no decision', 'No check is reported on this head', 'No rule covers these 4 decisions', '1 test removed, 2 checking less', 'Widely used code in no decision', '2 decisions without a source'])
})


test('a contradicting observation cited by a decision counts, and points at that decision', () => {
  const c = comparison([], [obs('o', 'callers', [{ ...at('src/a.rs', 1), role: 'contradicts' }])])
  const r = folds.risks(report({ decisions: [DEC('one', undefined, ['o'])] }), c, summary(), GREEN)
  assert.deepEqual([one(r, 'contradicted')?.words, one(r, 'contradicted')?.at], ['1 contradicted by a source', ['one']])
})

test('no-rule names only the decisions really uncovered; an unmatched one never points at a covered one', () => {
  const two = report({ decisions: [DEC('one'), DEC('two')] })
  const covered = sumDec()
  const bare = sumDec('uncovered', { id: 'two', summary: 'two', files: ['two.rs'] })
  const linked = one(folds.risks(two, comparison(), summary({ decisions: [covered, bare] }), GREEN), 'no-rule')
  assert.deepEqual([linked.at, linked.names, linked.fold], [['two'], ['two'], undefined])
  const apart = one(folds.risks(two, comparison(), summary({ decisions: [covered, sumDec('uncovered', { id: 'z', summary: 'elsewhere' })] }), GREEN), 'no-rule')
  assert.deepEqual([apart.at, apart.names, apart.fold], [[], ['elsewhere'], 'other'])
})

test('an unread summary says why, a stale review and unavailable review fields have their lines', () => {
  assert.deepEqual(one(folds.risks(report(), comparison(), { kind: 'down' }, GREEN), 'decisions').names, ['The service does not answer: the decision summary is not read.'])
  const r = folds.risks(report(), comparison(), summary({ base_refused: true, stale_reviews: [{ decision: 'one', state: 'accepted', digest: '0123456789abcdef', head: 'abcdef0123' }] }), GREEN)
  assert.deepEqual(idsOf(r), ['base-rules', 'stale-review'])
  assert.equal(one(r, 'stale-review').words, 'A review no longer applies: one changed since head abcdef0 (digest 01234567).')
  const f = folds.risks(report({ limits: [{ code: 'review_fields_unavailable', text: 'review fields are unavailable' }] }), comparison(), summary(), GREEN)
  assert.deepEqual(idsOf(f), ['limit:review_fields_unavailable'])
})
