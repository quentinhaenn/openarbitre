import assert from 'node:assert/strict'
import { test } from 'node:test'
import { countsLine, dayWords, forecastLine, leftByProject, postable, stepsText, toForecast, toLeft } from './left.ts'

const doc = {
  blocks: [
    { repo: '/w/a', stories_left: 1, tasks_left: 2, gestures_waiting: 0, milestones: [{ milestone: 'Cockpit', done: false, stories_left: 1, tasks_left: 2, gestures_waiting: 0, epics: [{ name: 'epic-2', title: 'Orchestration', stories_left: 1, tasks_left: 2, gestures_waiting: 0, stories: [{ id: 'ST-52', title: 'Progress', state: 'left', steps: [{ name: 'code', state: 'in_progress' }, { name: 'review', state: 'not_started' }], tasks: [{ id: 'T-2', status: 'in_progress', note: 'write the reader' }, { id: 'T-3', status: 'todo', note: 'wire' }], gestures: [] }] }] }, { milestone: 'V1', done: true, stories_left: 0, tasks_left: 0, gestures_waiting: 0, epics: [] }] },
    { repo: '/w/x', stories_left: 1, tasks_left: 0, gestures_waiting: 1, milestones: [] },
    { repo: '/w/a2', stories_left: 2, tasks_left: 1, gestures_waiting: 1, milestones: [] },
  ],
  totals: { stories_left: 4, tasks_left: 3, gestures_waiting: 2 },
}
const projects = [{ name: 'anvil', repos: ['/w/a', '/w/a2'] }]

test('the answer is read as the screen needs it, no story finished in sight', () => {
  const l = toLeft(doc)
  const m = l.blocks[0].milestones
  assert.equal(m.length, 2)
  assert.equal(m[0].milestone, 'Cockpit')
  assert.equal(m[0].epics[0].stories.map((s) => s.id).join(), 'ST-52')
  assert.equal(m[1].done, true)
  assert.equal(m[1].epics.length, 0)
  assert.equal(stepsText(m[0].epics[0].stories[0]), 'code (in progress), review (not started)')
  assert.equal(countsLine(m[0]), '1 story left · 2 tasks left · 0 waiting for you')
  assert.equal(countsLine(l.totals), '4 stories left · 3 tasks left · 2 waiting for you')
})

test('a story with no progress says so', () => {
  const s = { id: 'ST-7', title: '', state: 'no_progress', steps: [], tasks: [], gestures: [] }
  assert.equal(stepsText(s), 'not started, no progress yet')
})

test('repositories of one project merge, the rest is "No project" and last', () => {
  const g = leftByProject(toLeft(doc).blocks, projects)
  assert.deepEqual(g.map((x) => x.project), ['anvil', 'No project'])
  assert.deepEqual(g[0].counts, { stories: 3, tasks: 3, gestures: 1 })
  assert.equal(g[0].blocks.length, 2)
})

test('an empty or malformed answer reads as nothing left', () => {
  assert.deepEqual(toLeft({}), { blocks: [], totals: { stories: 0, tasks: 0, gestures: 0 }, reason: undefined })
})

test('targets and epic ends are read, and what is absent reads as none', () => {
  const e = (name: string, o: object) => ({ name, title: name, stories: [], ...o })
  const d = { blocks: [{ repo: '/w/a', milestones: [{ milestone: 'A', target: '2026-12-25', epics: [e('x', { end: '2026-12-30', after_target: true, overdue: true }), e('y', {})] }, { milestone: 'B' }] }], totals: {} }
  const ms = toLeft(d).blocks[0].milestones
  assert.deepEqual(ms.map((m) => m.target), ['2026-12-25', undefined])
  assert.deepEqual(ms[0].epics.map((x) => [x.end, x.afterTarget, x.overdue]), [['2026-12-30', true, true], [undefined, false, false]])
})

test('a day is worded from its parts, whatever the time zone', () => {
  process.env.TZ = 'America/Los_Angeles'
  assert.equal(dayWords('2026-12-20'), '20 Dec 2026')
  assert.equal(dayWords('2026-01-01'), '1 Jan 2026')
  assert.equal(dayWords('soon'), 'soon')
  assert.equal(dayWords('2026-13-01'), '2026-13-01')
})

test('only a full day or an empty value is posted, never a half-typed one', () => {
  for (const ok of ['', '2026-12-20']) assert.equal(postable(ok), true, ok)
  for (const no of ['2', '2026-12', '2026-12-2', '2026-12-200', ' 2026-12-20']) assert.equal(postable(no), false, no)
})

const fc = { milestones: [{ milestone: 'Cockpit', finish: '2026-12-22', verdict: 'late', slack_days: -2, alert: 'milestone_late', blocking_story: 'ST-52', estimate: 'plan', flags: ['size assumed M'] }, { milestone: 'V1', finish: '2026-12-10', verdict: 'ahead', slack_days: 3, estimate: 'learned (3 samples)', flags: [] }, { milestone: 'V2', finish: '2026-12-11', verdict: 'on_time', slack_days: 0, estimate: 'plan', flags: [] }, { milestone: 'V3', verdict: 'none', estimate: 'plan', flags: ['environment unset'] }], epics: [{ name: 'epic-2', alert: 'end_late' }], assumptions: ['assumes all your employer capacity goes to stories'] }

test('a late milestone says how late and what blocks it, in words', () => {
  const [late] = toForecast(fc).milestones
  assert.equal(forecastLine(late), 'At this pace: around 22 Dec 2026 · likely late by 2 days · ST-52 blocks it · estimate: plan · size assumed M')
})

test('ahead is plain text, on time is said, no forecast keeps only its flags', () => {
  const [, ahead, on, none] = toForecast(fc).milestones
  assert.equal(forecastLine(ahead), 'At this pace: around 10 Dec 2026 · ahead by 3 days · estimate: learned (3 samples)')
  assert.equal(forecastLine(on), 'At this pace: around 11 Dec 2026 · on time · estimate: plan')
  assert.equal(forecastLine(none), 'environment unset')
  assert.ok(!/safe|green/i.test(forecastLine(ahead)))
})

test('an empty forecast reads as nothing and an epic keeps its alert', () => {
  assert.deepEqual(toForecast({}), { milestones: [], epics: [], stories: [], finished: [], assumptions: [] })
  assert.equal(toForecast(fc).epics[0].alert, 'end_late')
  assert.equal(forecastLine({ milestone: 'X', verdict: 'none', estimate: 'plan', flags: [] }), '')
})

test('a deferred or unknown step left is said in words (ST-233)', () => {
  const s = { id: 'ST-1', title: '', state: 'left', steps: [{ name: 'da', state: 'unknown' }, { name: 'review', state: 'deferred' }], tasks: [], gestures: [] }
  assert.equal(stepsText(s), 'da (unknown status), review (deferred)')
})

test('a story served with no step and some tasks keeps its tasks and says no step is left (ST-233)', () => {
  const [block] = toLeft({ blocks: [{ repo: '/r', milestones: [{ milestone: 'm', epics: [{ name: 'e', stories: [{ id: 'ST-1', state: 'left', steps: [], tasks: [{ id: 'T-2', note: 'red tests' }] }] }] }] }] }).blocks
  const s = block.milestones[0].epics[0].stories[0]
  assert.deepEqual([stepsText(s), s.tasks], ['none', [{ id: 'T-2', note: 'red tests' }]])
})
