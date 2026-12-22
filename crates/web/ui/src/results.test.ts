import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Result } from './api.ts'
import { announceNew, awaitedLine, byWords, closedLine, closeResultInput, placeOf, quiet, toResults, unreadNote, type Awaited } from './results.ts'

const H = 3600_000
const served = { project: 'p', key: 'bench', what: 'The local narration bench', chantier: 'st-9', state: 'ready', rev: 2, asked_by: 'pilot', asked_at: 5, result: '12 s\nwarm', where: 'review:acme/app#7', decision: 'Keep it?', ready_at: 9, ready_by: 'session:s-1' }
const row = (o: Partial<Awaited> = {}): Awaited => ({ project: 'p', key: 'bench', what: 'w', chantier: '', state: 'ready', rev: 1, askedBy: 'local', askedAt: 0, result: 'r', where: '', decision: '', readyAt: 0, readyBy: 'local', ...o })

test('a served row is read whole, an awaited one without the times it has not', () => {
  const wait = { project: 'p', key: 'later', what: 'x', chantier: '', state: 'awaited', rev: 0, asked_by: 'local', asked_at: 3, result: '', where: '', decision: '', ready_by: '' }
  assert.deepEqual(toResults({ results: [served, wait] }), [
    { project: 'p', key: 'bench', what: 'The local narration bench', chantier: 'st-9', state: 'ready', rev: 2, askedBy: 'pilot', askedAt: 5, result: '12 s\nwarm', where: 'review:acme/app#7', decision: 'Keep it?', readyAt: 9, readyBy: 'session:s-1' },
    { project: 'p', key: 'later', what: 'x', chantier: '', state: 'awaited', rev: 0, askedBy: 'local', askedAt: 3, result: '', where: '', decision: '', readyAt: 0, readyBy: '' },
  ])
})

test('a row that names no result, or a closed one, is dropped', () => {
  assert.deepEqual(toResults({ results: [{ ...served, project: '' }, { ...served, key: undefined }, { ...served, state: 'closed' }, { ...served, state: 'constructor' }] }), [])
  assert.deepEqual(toResults({}), [])
})

test('a close sends the revision read', () => {
  assert.deepEqual(closeResultInput(row({ rev: 3 })), { project: 'p', key: 'bench', rev: 3 })
})

test('who wrote it is said, and what is not proven is said too', () => {
  assert.deepEqual(['pilot', 'session:s-1', 'local', 'x'].map(byWords), ['you', 'session s-1', 'a local command, not verified', 'an unknown caller'])
})

test('only a pull request and a work item are links; a file is a path to copy', () => {
  assert.deepEqual(placeOf('review:acme/app#7'), { label: 'Open pull request #7', href: '#/review?sel=pr%3Aacme%2Fapp%237' })
  assert.deepEqual(placeOf('chantier:st-9'), { label: 'Open Work: st-9', href: '#/agents' })
  assert.deepEqual(placeOf('file:/a/b.md'), { path: '/a/b.md' })
  for (const bad of ['', 'javascript:alert(1)', 'https://example.org', 'review:', 'session:s-1']) assert.equal(placeOf(bad), null, bad)
})

test('what is still awaited says how many and since when', () => {
  const now = 10 * H
  assert.equal(awaitedLine([], now), '')
  assert.equal(awaitedLine([row()], now), '')
  const two = [row({ state: 'awaited', askedAt: 7 * H }), row({ state: 'awaited', askedAt: 9 * H }), row()]
  assert.equal(awaitedLine(two, now), 'Still awaited 2, oldest 3 h')
  assert.equal(awaitedLine([row({ state: 'awaited', askedAt: now - 60_000 })], now), 'Still awaited 1, asked just now')
})

test('a result ready is spoken once, a corrected one again, the first read says nothing', () => {
  const a = row({ what: 'Bench' })
  const first = announceNew([a, row({ key: 'w', state: 'awaited' })], null)
  assert.equal(first.text, '')
  assert.equal(announceNew([a], first.known).text, '')
  const b = row({ project: 'q', what: 'Other' })
  const next = announceNew([b, a], first.known)
  assert.equal(next.text, 'Result ready: Other')
  const again = announceNew([{ ...a, rev: 2 }, b], next.known)
  assert.equal(again.text, 'Result corrected, version 2: Bench')
  assert.equal(announceNew([{ ...a, rev: 3 }, b], again.known).text, 'Result corrected, version 3: Bench')
  assert.equal(announceNew([{ ...a, rev: 2 }, row({ key: 'c' })], first.known).text, '2 results ready')
  assert.equal(announceNew([row({ key: 'w' })], first.known).text, 'Result ready: w')
})

test('what was not read is said, an older list on screen or not', () => {
  const no = { ok: false, id: 'x', message: 'm' } as Result
  const yes = (unreadable: object[]) => ({ ok: true, data: { results: [], unreadable } }) as Result
  assert.equal(unreadNote(null, false), '')
  assert.equal(unreadNote(no, false), 'Not read: the results you asked for. One may be ready.')
  assert.equal(unreadNote(no, true), 'Not read again: this list may be out of date.')
  assert.equal(unreadNote(yes([]), true), '')
  assert.equal(unreadNote(yes([{ project: 'q', record: 'bench', reason: 'r' }, { project: '', record: 'b', reason: 'r' }]), true), 'Cannot be read: bench (q), b (unknown project).')
})

test('the page says nothing waits only when the results were read and none is ready', () => {
  const row = (state: string) => toResults({ results: [{ project: 'p', key: 'k', state }] })
  assert.equal(quiet({ real: false, rows: null, note: '' }), true)
  assert.equal(quiet({ real: true, rows: null, note: '' }), false)
  assert.equal(quiet({ real: true, rows: [], note: '' }), true)
  assert.equal(quiet({ real: true, rows: [], note: 'Not read again.' }), false)
  assert.equal(quiet({ real: true, rows: row('awaited'), note: '' }), true)
  assert.equal(quiet({ real: true, rows: row('ready'), note: '' }), false)
})

test('a close says what happened, never a bare id', () => {
  const no = (id: string) => closedLine({ ok: false, id, message: 'm' } as Result)
  assert.deepEqual(closedLine({ ok: true, data: { changed: true } } as Result), { ok: true, text: 'Removed from the list.' })
  assert.deepEqual(no('rev_stale'), { ok: false, text: 'A newer result arrived. Read it, then close it.' })
  assert.deepEqual(no('result_unknown'), { ok: false, text: 'This result is no longer listed.' })
  assert.deepEqual(no('other'), { ok: false, text: 'm' })
})
