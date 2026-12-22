import assert from 'node:assert/strict'
import type { Obj } from './api.ts'
import { test } from 'node:test'
import { toPrList } from './prs.ts'
import {
  ageWords, checkKind, rowKey, toggleOpen, decisionCounts, diffReviewInput, heldLine, heldOf, kgSeeds, memoryNotes, mergeBlockedLines, nextList, prState, reasonError,  reviewRows, ruleCoverage, staleBanner, toReview,
} from './review.ts'

const row = (o: object) => ({ locator: 'acme/app#1', head: 'a'.repeat(40), title: 't', checks: 'success', roles: ['assignee'], ...o })
const list = (environment: string, prs: object[]) => toPrList({ environment, viewer: 'me', prs })!
const D = (o: object) => ({ id: 'd1', category: 'api', summary: 's', files: ['a.rs'], risk: 'high', coverage: 'respects', digest: '0123456789abcdef', review: 'to_review', ...o })

test('toPrList reads the state, open when absent or unknown', () => {
  const l = list('employer', [row({ state: 'merged' }), row({ locator: 'acme/app#2' }), row({ locator: 'acme/app#3', state: 'queued' })])
  assert.deepEqual(l.prs.map((p) => p.state), ['merged', 'open', 'open'])
})

test('the list follows the global scope: environment, then project by repo name', () => {
  const lists = [list('employer', [row({ locator: 'acme/app#1' }), row({ locator: 'acme/web#2' })]), list('personal', [row({ locator: 'me/side#3' })])]
  const repos = (p: string) => (p === 'App' ? ['/code/app'] : [])
  assert.deepEqual(reviewRows(lists, { env: 'all', project: null }, repos).map((r) => r.locator), ['acme/app#1', 'acme/web#2', 'me/side#3'])
  assert.deepEqual(reviewRows(lists, { env: 'personal', project: null }, repos).map((r) => r.locator), ['me/side#3'])
  assert.deepEqual(reviewRows(lists, { env: 'employer', project: 'App' }, repos).map((r) => r.locator), ['acme/app#1'])
  assert.equal(reviewRows(lists, { env: 'all', project: 'Nope' }, repos).length, 0)
  assert.equal(reviewRows(lists, { env: 'all', project: null }, repos)[2].environment, 'personal')
})

test('state icon: merged and closed win over draft, no queued', () => {
  assert.equal(prState({ state: 'open', draft: true }), 'draft')
  assert.equal(prState({ state: 'open', draft: false }), 'open')
  assert.equal(prState({ state: 'merged', draft: true }), 'merged')
  assert.equal(prState({ state: 'closed', draft: false }), 'closed')
  assert.equal(prState({ state: 'queued', draft: false }), 'open')
})

test('no checks is distinct from checks running', () => {
  const kind = (checks: string, ...states: string[]) => checkKind({ checks: checks as never, items: states.map((state) => ({ name: 'x', state })) })
  assert.deepEqual([kind('success', 'success', 'skipped'), kind('failure', 'failure'), kind('pending', 'pending'), kind('none')], ['pass', 'fail', 'running', 'none'])
  assert.deepEqual([kind('success', 'skipped', 'neutral'), kind('success')], ['none', 'none'], 'nothing succeeded: not a pass')
  assert.equal(kind('success', 'success', 'failure'), 'none', 'a success its own checks contradict is not a pass')
})

test('a new list replaces the last known, a failed read keeps it marked old', () => {
  const a = list('employer', [row({})])
  const b = list('employer', [row({ locator: 'acme/app#9' })])
  assert.deepEqual(nextList(a, b), { list: b, old: false })
  assert.deepEqual(nextList(a, null), { list: a, old: true })
  assert.deepEqual(nextList(null, null), { list: null, old: false })
})

test('decision counts for the selected PR', () => {
  const m = toReview({ decisions: [D({ id: 'a', review: 'rejected' }), D({ id: 'b', review: 'accepted' }), D({ id: 'c' }), D({ id: 'd', review: 'accepted' })] })
  assert.deepEqual(decisionCounts(m.items), { total: 4, rejected: 1, accepted: 2, toReview: 1 })
})

test('the review model: impact, cards, digest 8 hex, unknown values flagged', () => {
  const m = toReview({
    impact: { untouched_callers: [{ symbol: 's', file: 'f' }, { symbol: 't', file: 'g' }], tests: ['x'] },
    decisions: [D({ review: 'rejected', reason: 'no' }), D({ id: 'd2', reviewed_head: 'f'.repeat(40), digest: 'zz', risk: 'weird', coverage: '', review: 'odd' }), { id: '', summary: 'x' }],
  })
  assert.equal(m.kind, 'list')
  assert.deepEqual(m.impact, { untouchedCallers: 2, tests: 1 })
  assert.equal(m.items.length, 2)
  assert.deepEqual(m.items[0], { id: 'd1', category: 'api', summary: 's', files: ['a.rs'], risk: 'high', coverage: 'respects', digest: '0123456789abcdef', digest8: '01234567', review: 'rejected', reason: 'no' })
  assert.equal(m.items[1].digest8, '')
  assert.equal(m.items[1].reviewedHead, 'f'.repeat(40))
  assert.equal(m.items[1].risk, 'unknown')
  assert.equal(m.items[1].coverage, 'unknown')
  assert.equal(m.items[1].review, 'to_review')
  assert.equal(toReview({}).kind, 'absent')
  assert.equal(toReview({ decisions_error: 'change_too_large' }).kind, 'too_large')
  assert.equal(toReview({ decisions: [] }).impact, null)
})

test('rule coverage counts the coverage fields', () => {
  const m = toReview({ decisions: [D({}), D({ coverage: 'violates' }), D({ coverage: 'uncovered' }), D({ coverage: 'uncovered' })] })
  assert.deepEqual(ruleCoverage(m.items), { respects: 1, violates: 1, uncovered: 2, unknown: 0 })
})

test('a reason is one line, at most 200 characters, no control character', () => {
  assert.equal(reasonError('too risky'), null)
  assert.equal(reasonError('x'.repeat(200)), null)
  assert.notEqual(reasonError('x'.repeat(201)), null)
  assert.notEqual(reasonError(''), null)
  assert.notEqual(reasonError('two\nlines'), null)
  assert.notEqual(reasonError('tab\there'), null)
  assert.equal(reasonError('é'.repeat(200)), null)
})

test('merge blocked lines are the server ones: decision <id>: <reason>', () => {
  const m = toReview({ decisions: [D({ id: 'a', review: 'rejected', reason: 'bad\u0007idea' }), D({ id: 'b', review: 'accepted' }), D({ id: 'c', review: 'rejected' }), D({ id: 'd', review: 'rejected', reason: '' })] })
  assert.deepEqual(mergeBlockedLines(m.items), ['decision a: bad idea', 'decision c', 'decision d'])
  assert.deepEqual(mergeBlockedLines([]), [])
})

test('stale reviews banner', () => {
  assert.equal(staleBanner([]), null)
  assert.equal(
    staleBanner(toReview({ stale_reviews: [{ decision: 'd1', state: 'accepted', digest: '0123456789abcdef', head: 'b'.repeat(40) }] }).stale),
    'A review no longer applies: d1 changed since head bbbbbbb (digest 01234567).',
  )
  assert.equal(staleBanner(toReview({ stale_reviews: [{ decision: 'a', state: 'accepted', digest: '0123456789abcdef', head: 'b'.repeat(40) }, { decision: 'b', state: 'rejected', digest: 'fedcba9876543210', head: 'c'.repeat(40) }] }).stale), '2 reviews no longer apply: a, b changed since the head they were given on.')
})

const held = (o: Obj = {}): Obj => ({ decision: 'd1', state: 'rejected', digest: '0123456789abcdef', head: 'b'.repeat(40), summary: 'old words', reason: 'too wide', blocks: true, ...o })

test('a refusal a new analysis no longer matches is held, with its own words (ST-225)', () => {
  const stale = toReview({ stale_reviews: [held(), held({ decision: 'd2', blocks: undefined }), { decision: 'd3', state: 'unreadable', digest: 'abcdabcdabcdabcd', blocks: true }] }).stale
  const got = heldOf(stale)
  assert.deepEqual(got.map((s) => s.decision), ['d1', 'd3'])
  assert.deepEqual([got[0].summary, got[0].reason], ['old words', 'too wide'])
  assert.deepEqual(got.map(heldLine), ['decision d1, refused before this analysis: too wide', 'decision d3: its recorded review cannot be read'])
  assert.equal(heldLine(toReview({ stale_reviews: [held({ reason: undefined })] }).stale[0]), 'decision d1, refused before this analysis')
})

test('the banner leaves out what is held and what was taken back', () => {
  assert.equal(staleBanner(toReview({ stale_reviews: [held(), held({ decision: 'd2', state: 'to_review', blocks: undefined })] }).stale), null)
})

test('the diff.review input', () => {
  assert.deepEqual(diffReviewInput('acme/app#1', 'h', { id: 'd1', digest: 'dg' }, 'rejected', 'why'), { pr: 'acme/app#1', head: 'h', decision: 'd1', digest: 'dg', state: 'rejected', reason: 'why' })
  assert.deepEqual(diffReviewInput('acme/app#1', 'h', { id: 'd1', digest: 'dg' }, 'accepted'), { pr: 'acme/app#1', head: 'h', decision: 'd1', digest: 'dg', state: 'accepted' })
  assert.deepEqual(diffReviewInput('acme/app#1', 'h', { id: 'd1', digest: 'dg' }, 'to_review', 'ignored'), { pr: 'acme/app#1', head: 'h', decision: 'd1', digest: 'dg', state: 'to_review' })
})

test('memory notes: file seeds from the locator repo, statements shown', () => {
  assert.deepEqual(kgSeeds('acme/app#1', [D({ files: ['b.rs', 'a.rs'] }), D({ files: ['a.rs'] })].map((d) => ({ files: d.files }))), ['file:app:a.rs', 'file:app:b.rs'])
  assert.deepEqual(kgSeeds('bad', [{ files: ['a'] }]), [])
  assert.deepEqual(memoryNotes({ picks: [{ id: 'n1', class: 'decision', statement: 'use X', reason: 'file', freshness: 'to_recheck' }, { id: '', statement: 'x' }] }), [{ id: 'n1', statement: 'use X', stale: true }])
  assert.deepEqual(memoryNotes({}), [])
})

test('toggleOpen opens one row, a second click closes it, another click switches', () => {
  assert.equal(toggleOpen(null, 'a'), 'a')
  assert.equal(toggleOpen('a', 'a'), null)
  assert.equal(toggleOpen('a', 'b'), 'b')
  assert.equal(rowKey({ environment: 'employer', locator: 'acme/app#1' }), 'employer:acme/app#1')
})

test('ageWords counts minutes, hours, days; empty on a bad date', () => {
  const now = Date.parse('2026-12-12T12:00:00Z')
  assert.equal(ageWords('2026-12-12T11:55:00Z', now), '5m')
  assert.equal(ageWords('2026-12-12T09:00:00Z', now), '3h')
  assert.equal(ageWords('2026-12-10T12:00:00Z', now), '2d')
  assert.equal(ageWords('2026-12-12T13:00:00Z', now), '0m')
  assert.equal(ageWords('nope', now), '')
})
