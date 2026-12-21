// Work rows: bands, honesty of counts and signals (ST-211). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildRows, countsLine, needsRows, remainingOf, since } from './work.ts'
import { workFixture } from './workFixture.ts'

const NOW = Date.parse('2026-12-21T12:00:00Z')
const fx = workFixture(NOW)
const rows = buildRows(fx.sessions, fx.stories, NOW - 60_000, NOW - 3600_000)
const row = (k: string) => rows.find((r) => r.key === k)!

test('the four reception cases land in their band', () => {
  assert.deepEqual(['fx-1', 'fx-2', 'fx-3', 'fx-4', 'fx-5'].map((k) => row(k).band), ['working', 'you', 'trouble', 'waits', 'you'])
})

test('a normal wait stays out of Needs you, a permission and a dead session are in', () => {
  assert.deepEqual(needsRows(rows).map((r) => r.key), ['fx-2', 'fx-5', 'fx-3'])
})

test('a merge wait says nothing watches the pull request and links Review', () => {
  assert.match(row('fx-4').wait.resume, /none yet/)
  assert.deepEqual(row('fx-4').links.map((l) => l.href), ['#/roadmap?g=FX-4', '#/review'])
})

test('a session ended without a story closed is not a verified delivery', () => {
  assert.equal(row('fx-5').wait.cause, 'Ended without a verified result.')
  const closed = buildRows(fx.sessions, fx.stories.map((s) => (s.story === 'FX-5' ? { ...s, end: 'ended' } : s)), NOW, 0)
  assert.equal(closed.find((r) => r.key === 'fx-5')!.band, 'done')
})

test('tasks are counted as tasks; without a list the last milestone is shown', () => {
  assert.equal(remainingOf(fx.stories[0]), '2 of 3 tasks done')
  assert.equal(remainingOf({ ...fx.stories[0], tasks: [], steps: [{ name: 'plan', state: 'validated', reason: '' }, { name: 'impl', state: 'in_progress', reason: '' }] }), 'No task list. Last milestone: plan.')
  assert.equal(remainingOf(undefined), 'Unknown: no declared work item.')
})

test('observation and last progress are separate; progress is fresh only after the last visit', () => {
  assert.match(row('fx-1').sessions[0].signal, /^Observed \d\d:\d\d · last activity 20 s ago$/)
  assert.equal(row('fx-1').progress!.fresh, true)
  assert.equal(row('fx-5').progress!.fresh, false)
  const lost = buildRows([{ ...fx.sessions[1], silentSecs: undefined }], [], NOW, 0)
  assert.match(lost[0].sessions[0].signal, /last activity unknown/)
})

test('agents sit under their orchestrator', () => {
  assert.deepEqual(row('fx-1').sessions.map((v) => v.s.id), ['fx-orch', 'fx-test'])
})

test('a permission is lifted by the pilot and resumes on his answer; an unobservable session is not guaranteed', () => {
  assert.deepEqual([row('fx-2').wait.by, row('fx-2').wait.resume], ['You can lift it.', 'Resumes when you answer.'])
  const unk = buildRows([{ ...fx.sessions[1], chantier: 'ZZ', shown: 'unknown', state: 'unknown' }], [], NOW, 0)
  assert.match(unk[0].wait.resume, /not guaranteed/)
})

test('elapsed words', () => {
  assert.deepEqual([since(20), since(300), since(7200), since(3 * 86400)], ['20 s', '5 min', '2 h', '3 d'])
})

test('the counts line separates what needs the pilot from a normal wait', () => {
  assert.equal(countsLine(rows), '2 need you · 1 failed or unobservable · 1 working · 1 waiting normally')
})

test('a story with a task still open is not waiting for a merge', () => {
  const half = { ...fx.stories[3], tasks: [fx.stories[3].tasks[0], { ...fx.stories[3].tasks[1], status: 'todo' }] }
  const r = buildRows([], [half], NOW, 0).find((x) => x.key === 'fx-4')!
  assert.notEqual(r.wait.cause, 'Declared complete with pull request #612; its merge is not observed.')
})

test('a finished helper beside a working agent, or one with no work item, is not an intervention', () => {
  const [orch, test] = fx.sessions
  const done = { ...test, id: 'h', shown: 'finished', state: 'stopped' }
  assert.equal(buildRows([orch, done], [], NOW, 0)[0].band, 'working')
  assert.equal(buildRows([{ ...done, chantier: 'ZZ' }], [], NOW, 0).length, 0)
})

test('on a first visit nothing is new', () => {
  assert.equal(buildRows(fx.sessions, fx.stories, NOW, Infinity).some((r) => r.progress?.fresh), false)
})
