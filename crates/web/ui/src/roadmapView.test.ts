import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildGantt, type GEpic } from './gantt.ts'
import { toForecast } from './left.ts'
import { toStories } from './progress.ts'
import { labelLanes, phaseBar, scopeForecast, tierLabel, ticks } from './roadmapView.ts'

const story = (steps: [string, string][]) => toStories({ stories: [{ story: 'ST-9', steps: steps.map(([name, state]) => ({ name, state })) }] })[0]

test('the phase bar has 8 segments: done before, current on the active phase, to do after', () => {
  const b = phaseBar(story([['story', 'validated'], ['specs', 'validated'], ['archi', 'validated'], ['plan', 'in_progress'], ['da', 'not_started']]))
  assert.deepEqual(b.segments, ['done', 'done', 'done', 'current', 'todo', 'todo', 'todo', 'todo'])
  assert.equal(b.name, 'Plan')
})

test('a phase waiting for the pilot is the current one, a finished story is all done', () => {
  assert.equal(phaseBar(story([['story', 'validated'], ['specs', 'to_validate']])).name, 'Specs')
  const all = phaseBar(story(['story', 'specs', 'archi', 'plan', 'da', 'skeleton', 'impl', 'review'].map((n) => [n, 'validated'] as [string, string])))
  assert.deepEqual(all.segments, Array(8).fill('done'))
  assert.equal(all.name, 'Done')
  assert.deepEqual(phaseBar(story([])).segments, Array(8).fill('todo'))
  assert.equal(phaseBar(story([])).name, 'Not started')
})

test('each way a step ends fills the bar, except deferred and unknown, which the name says (ST-233)', () => {
  const one = (state: string) => phaseBar(story([['story', state]]))
  for (const state of ['done', 'validated', 'skipped', 'admin_closed', 'abandoned']) assert.equal(one(state).segments[0], 'done', state)
  for (const state of ['deferred', 'unknown']) assert.equal(one(state).segments[0], 'todo', state)
  assert.equal(one('deferred').name, 'Deferred')
  assert.equal(one('unknown').name, 'Unknown status')
  assert.equal(one('done').name, 'Done')
  assert.equal(one('abandoned').name, 'Abandoned')
  assert.equal(one('skipped').name, 'No applicable step')
  assert.equal(one('admin_closed').name, 'Closed')
  const names = ['story', 'specs', 'archi', 'plan', 'da', 'skeleton', 'impl']
  assert.equal(phaseBar(story([...names.map((n) => [n, 'done'] as [string, string]), ['review', 'unknown']])).name, 'Unknown status')
})

test('a current or deferred step that no column shows is never "Done" (ST-233)', () => {
  const of = (current: string, name: string, state: string) => phaseBar({ ...story([['story', 'done'], [name, state]]), current })
  assert.deepEqual([of('devil_advocate', 'devil_advocate', 'to_validate').name, of('devil_advocate', 'devil_advocate', 'to_validate').segments[4]], ['Challenge', 'current'])
  assert.equal(of('security', 'security', 'to_validate').name, 'security')
  assert.equal(of('', 'security', 'deferred').name, 'Deferred')
  assert.equal(of('security', 'security', 'unknown').name, 'Unknown status')
})

const rows = [
  { id: 's1', chantier: 'st-9', tier: '2', state: 'stopped', shown: 'finished' },
  { id: 's2', chantier: 'st-9', tier: '3', state: 'active', shown: 'working' },
  { id: 's3', chantier: 'st-4', tier: '1', state: 'active', shown: 'working' },
]

test('the tier is the one of the live session of the story', () => {
  assert.equal(tierLabel('ST-9', rows), 'Tier 3')
  assert.equal(tierLabel('ST-4', rows), 'Tier 1')
})

test('no live session says so: no tier is guessed', () => {
  assert.equal(tierLabel('ST-5', rows), 'no live session')
  assert.equal(tierLabel('ST-9', rows.slice(0, 1)), 'no live session')
})

const projects = [
  { name: 'work', environment: 'employer', repos: ['/w'] },
  { name: 'home', environment: 'personal', repos: ['/h'] },
]
const declared: GEpic[] = [
  { name: 'e-w', title: 'Work epic', milestone: 'M1', repo: '/w' },
  { name: 'e-h', title: 'Home epic', milestone: 'M1', repo: '/h' },
]
const fc = toForecast({
  milestones: [
    { milestone: 'M1', repo: '/w', target: '2026-12-10', finish: '2026-12-11', verdict: 'late' },
    { milestone: 'M1', repo: '/h', target: '2026-12-12', finish: '2026-12-12', verdict: 'on_time' },
  ],
  epics: [{ name: 'e-w' }, { name: 'e-h' }],
  stories: [
    { id: 'ST-1', epic: 'e-w', start: '2026-12-08', finish: '2026-12-09', critical: false, after: [] },
    { id: 'ST-2', epic: 'e-h', start: '2026-12-08', finish: '2026-12-09', critical: false, after: [] },
  ],
  finished: [],
})

test('same-named milestones of two repos are two diamonds with distinct labels', () => {
  const g = buildGantt(fc, declared, projects, '2026-12-08')
  const labels = g.diamonds.filter((d) => d.kind === 'target').map((d) => d.label)
  assert.equal(labels.length, 2)
  assert.notEqual(labels[0], labels[1])
  assert.ok(labels[0].includes('w') && labels[1].includes('h'), labels.join('|'))
})

test('the global scope filters milestones, epics and stories by project', () => {
  const s = scopeForecast(fc, declared, projects, { env: 'all', project: 'work' })
  assert.deepEqual(s.forecast.milestones.map((m) => m.repo), ['/w'])
  assert.deepEqual(s.declared.map((e) => e.name), ['e-w'])
  assert.deepEqual(s.forecast.stories.map((x) => x.id), ['ST-1'])
})

test('the environment filter keeps the repos of that environment; all keeps everything', () => {
  assert.deepEqual(scopeForecast(fc, declared, projects, { env: 'personal', project: null }).forecast.milestones.map((m) => m.repo), ['/h'])
  assert.equal(scopeForecast(fc, declared, projects, { env: 'all', project: null }).forecast.milestones.length, 2)
})

test('a milestone of a repo in no project shows only with no project chosen', () => {
  const lone = toForecast({ milestones: [{ milestone: 'X', repo: '/z', verdict: 'none' }], epics: [], stories: [], finished: [] })
  assert.equal(scopeForecast(lone, [], projects, { env: 'all', project: null }).forecast.milestones.length, 1)
  assert.equal(scopeForecast(lone, [], projects, { env: 'all', project: 'work' }).forecast.milestones.length, 0)
})

test('the scale steps wider as the columns get narrower and labels are dates', () => {
  const wide = ticks('2026-12-03', 30, 40, 56)
  assert.deepEqual(wide.slice(0, 2), [{ col: 0, label: '3 Dec' }, { col: 2, label: '5 Dec' }])
  const narrow = ticks('2026-12-03', 60, 8, 56)
  assert.equal(narrow[1].col - narrow[0].col, 7)
  for (const t of [wide, narrow]) for (let i = 1; i < t.length; i++) assert.ok((t[i].col - t[i - 1].col) * (t === wide ? 40 : 8) >= 56)
})

test('milestone labels that would overlap go to another lane, far ones share lane 0', () => {
  const items = [{ col: 5, text: 'M1 (work) target' }, { col: 6, text: 'M1 (home) target' }, { col: 7, text: 'M2' }, { col: 60, text: 'M3' }]
  const lanes = labelLanes(items, 22, 7)
  assert.deepEqual(lanes.slice(0, 3), [0, 1, 2])
  assert.equal(lanes[3], 0)
  const px = (i: number) => [items[i].col * 22, items[i].col * 22 + items[i].text.length * 7]
  for (let i = 0; i < items.length; i++) for (let j = i + 1; j < items.length; j++) if (lanes[i] === lanes[j]) assert.ok(px(i)[1] <= px(j)[0] || px(j)[1] <= px(i)[0])
})
