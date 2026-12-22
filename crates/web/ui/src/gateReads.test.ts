import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Obj } from './api.ts'
import { checksRow, gateOf, linkDecisions, mergeRow, openedWords, rulesOf, rulesRow, unjudgedWords, verdictOff, verdictsRow, type GateRead, type Listed } from './gateReads.ts'
import { report } from './reviewFixtures.test-util.ts'

const H = 'a'.repeat(40)
const OTHER = 'b'.repeat(40)
const BASE = '87f4fefef4d40fc95d3ce39610c9751837784e3d'
const TEXT = 'adds configuration .config/nextest.toml'
const D = (o: Obj = {}): Obj => ({ id: 'config:.config/nextest.toml', category: 'config', summary: TEXT, files: ['.config/nextest.toml'], risk: 'high', coverage: 'uncovered', digest: '0123456789abcdef', review: 'to_review', ...o })
const read = (o: Obj = {}): GateRead => gateOf({ ok: true, data: { base: BASE, head: H, verdict: 'pass', rules: [], decisions: [D()], ...o } })
const rule = (name: string, state: string) => ({ name, state, violations: state === 'violated' ? 2 : 0 })
const listed = (o: Partial<NonNullable<Listed>['pr']> = {}, old = false): Listed => ({ pr: { head: H, checks: 'success', items: [{ name: 'ci', state: 'success' }, { name: 'lint', state: 'success' }], draft: false, ...o }, old })

test('a summary answer: base, rules, decisions; a refusal keeps its own words', () => {
  const g = read({ rules: [rule('layers', 'ok')] })
  assert.ok(g.kind === 'read')
  assert.equal(g.base, BASE)
  assert.deepEqual(g.rules, [{ name: 'layers', state: 'ok' }])
  assert.equal(g.review.items.length, 1)
  assert.deepEqual(gateOf({ ok: false, id: 'odd_id', message: 'some words' }), { kind: 'refused', id: 'odd_id', text: 'odd_id: some words' })
  assert.match((gateOf({ ok: false, id: 'pr_not_local', message: 'x' }) as { text: string }).text, /anvil diff summarize/)
})

test('one unreadable rule makes the rules unknown, never fewer rules', () => {
  assert.equal(rulesOf({ rules: [rule('a', 'ok'), rule('b', 'odd')] }), null)
  assert.equal(rulesOf({ rules: [{ state: 'ok' }] }), null)
  assert.equal(rulesOf({}), null)
  assert.deepEqual(rulesOf({ rules: [] }), [])
})

test('no declared rule is not a pass, even when the engine verdict says pass', () => {
  assert.deepEqual(rulesRow(read()), { label: 'Rules', state: 'unknown', text: 'This repository declares no rule: nothing was evaluated.' })
})

test('rules: held, weakened, violated, unreadable, not read', () => {
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok'), rule('b', 'ok')] })), { label: 'Rules', state: 'pass', word: 'hold', text: '2 declared rules evaluated at this head, none violated.' })
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok')] })).text, '1 declared rule evaluated at this head, none violated.')
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok'), rule('b', 'weakened')] })), { label: 'Rules', state: 'need', word: 'weakened', text: 'This change weakens 1 of 2 declared rules: b.' })
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'violated'), rule('b', 'weakened')] })), { label: 'Rules', state: 'need', word: 'violated', text: '1 of 2 declared rules violated: a.' })
  assert.equal(rulesRow(read({ rules: 'x' })).state, 'unknown')
  for (const g of [{ kind: 'loading' }, { kind: 'down' }, { kind: 'off' }, { kind: 'refused', id: 'x', text: 'x: y' }] as GateRead[]) assert.equal(rulesRow(g).state, 'unknown', g.kind)
})

test('checks: success is "none failing" because skipped and neutral checks count in it', () => {
  assert.deepEqual(checksRow(listed(), H), { label: 'Checks', state: 'info', word: 'none failing', text: '2 checks on this head: each succeeded, was skipped or is neutral (GitHub does not say which here).' })
})

test('checks: a success rollup that lists no check proves nothing', () => {
  assert.equal(checksRow(listed({ items: [] }), H).state, 'unknown')
})

test('checks: failing and running ones are named', () => {
  assert.deepEqual(checksRow(listed({ checks: 'failure', items: [{ name: 'ci', state: 'failure' }, { name: 'lint', state: 'success' }] }), H), { label: 'Checks', state: 'need', word: 'failing', text: '1 of 2 checks failing: ci.' })
  assert.deepEqual(checksRow(listed({ checks: 'pending', items: [{ name: 'ci', state: 'pending' }, { name: 'lint', state: 'success' }] }), H), { label: 'Checks', state: 'unknown', text: '1 of 2 checks still running: ci.' })
  assert.deepEqual(checksRow(listed({ checks: 'none', items: [] }), H), { label: 'Checks', state: 'unknown', text: 'GitHub reports no check on this head.' })
})

test('checks and merge of another head, of an old list or of an unlisted pull request are unknown', () => {
  for (const l of [listed({ head: OTHER }), listed({}, true), null]) {
    assert.equal(checksRow(l, H).state, 'unknown')
    assert.equal(mergeRow(l, H, read()).state, 'unknown')
  }
  assert.match(checksRow(listed({ head: OTHER }), H).text, /bbbbbbbb/)
  assert.match(checksRow(listed({}, true), H).text, /old/)
})

test('merge: no known blocker is never a pass', () => {
  const m = mergeRow(listed(), H, read({ rules: [rule('a', 'ok')], decisions: [D({ review: 'accepted' })] }))
  assert.deepEqual(m, { label: 'Merge', state: 'unknown', text: 'GitHub reports no blocker. The decision check runs when you merge: no merge verdict exists before that.' })
})

test('merge: what refuses it is said, the recorded refusal first', () => {
  const g = read({ rules: [rule('layers', 'violated')], decisions: [D({ review: 'rejected', reason: 'too wide' })] })
  assert.deepEqual(mergeRow(listed({ blocker: 'pr_conflict' }), H, g), { label: 'Merge', state: 'need', word: 'blocked', text: 'You refused decision config:.config/nextest.toml: too wide. Rule violated: layers. It has a merge conflict.' })
  assert.equal(mergeRow(listed({ draft: true }), H, read()).text, 'It is a draft.')
  assert.equal(mergeRow(listed({}, true), H, g).state, 'need', 'a recorded refusal blocks whatever the list says')
})

test('verdicts: counted, never read as more than what was judged', () => {
  assert.deepEqual(verdictsRow(read({ decisions: [D(), D({ id: 'x', review: 'accepted' })] })), { label: 'Verdicts', state: 'need', word: 'to give', text: '2 decisions in the summary: 1 accepted, 0 refused, 1 without a verdict.' })
  assert.deepEqual(verdictsRow(read({ decisions: [D({ review: 'accepted' })] })), { label: 'Verdicts', state: 'info', word: 'given', text: '1 decision in the summary: 1 accepted, 0 refused, 0 without a verdict.' })
  assert.equal(verdictsRow(read({ decisions: [D({ review: 'rejected' })] })).word, 'refused')
  assert.deepEqual(verdictsRow(read({ decisions: [] })), { label: 'Verdicts', state: 'unknown', text: 'The decision summary lists no decision: there is nothing to judge.' })
  assert.equal(verdictsRow(read({ decisions: undefined })).state, 'unknown')
  assert.match(verdictsRow(read({ decisions: undefined, decisions_error: 'change_too_large' })).text, /too large/)
  assert.equal(verdictsRow({ kind: 'loading' }).state, 'unknown')
})

const rep = report('ex2-deterministic-complete')
test('a report decision takes the summary decision that says the same on the same file and base', () => {
  const { byId, rest } = linkDecisions(rep, read({ decisions: [D(), D({ id: 'config:other', summary: 'adds configuration other' })] }))
  assert.equal(byId.get('d-o-config-.config/nextest.toml')?.id, 'config:.config/nextest.toml')
  assert.deepEqual(rest.map((d) => d.id), ['config:other'])
})

test('no link on another base, another file, another text or an ambiguous text', () => {
  for (const o of [{ base: OTHER }, { decisions: [D({ files: ['x'] })] }, { decisions: [D({ summary: 'else' })] }, { decisions: [D(), D({ id: 'twin' })] }]) {
    const { byId, rest } = linkDecisions(rep, read(o))
    assert.equal(byId.size, 0, JSON.stringify(o))
    assert.ok(rest.length > 0)
  }
  const twice = { ...rep, decisions: [rep.decisions![0], { ...rep.decisions![0], id: 'd-twin' }] }
  assert.equal(linkDecisions(twice, read()).byId.size, 0, 'two report decisions, one summary decision')
  assert.deepEqual(linkDecisions(rep, { kind: 'loading' }), { byId: new Map(), rest: [] })
})

test('verdicts are on only at the listed head, once every source is open', () => {
  const on = { offered: true, listedHead: H, head: H, open: 2, total: 2 }
  assert.equal(verdictOff(on), null)
  assert.equal(verdictOff({ ...on, open: 0, total: 0 }), null)
  assert.equal(verdictOff({ ...on, open: 1 }), 'Open every source first: 1 of 2 opened.')
  assert.match(verdictOff({ ...on, listedHead: OTHER })!, /head moved/)
  assert.match(verdictOff({ ...on, listedHead: undefined })!, /not in the current list/)
  assert.match(verdictOff({ ...on, offered: false })!, /does not record verdicts/)
})

test('a source that could not be read is never part of "every source opened"', () => {
  assert.equal(openedWords(2, 0), 'Every source opened.')
  assert.equal(openedWords(2, 1), 'Every source opened, but 1 of 2 could not be read: what it shows is unknown.')
  assert.equal(openedWords(0, 0), 'No source is attached to this decision: nothing backs it here.')
})

test('why a report decision has no verdict: only a read list says that nothing matches', () => {
  assert.match(unjudgedWords(read({ decisions: [] })), /no decision of the summary the merge gate reads states the same change/)
  for (const g of [{ kind: 'down' }, { kind: 'off' }, { kind: 'refused', id: 'x', text: 'x: y' }, read({ decisions: undefined })] as GateRead[]) assert.equal(unjudgedWords(g), 'No verdict can be recorded on this decision: the list of decisions the merge gate reads is not available.', g.kind)
  assert.equal(unjudgedWords({ kind: 'loading' }), 'Reading the decision summary…')
})
