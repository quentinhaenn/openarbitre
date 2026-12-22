import assert from 'node:assert/strict'
import { test } from 'node:test'
import { byProject, fold, outsideEpics, projectOf, toEpics, urgency } from './roadmap.ts'
import { ofProject, summary, toStories } from './progress.ts'

const projects = [{ name: 'a', repos: ['/w/a', '/w/shared'] }, { name: 'b', repos: ['/w/b/', '/w/shared'] }]
const doc = {
  epics: [
    { name: 'e1', title: 'E1', milestone: 'v1', repo: '/w/a', stories_finished: 1, stories_total: 2, stories: [
      { id: 'ST-1', title: 'one', finished: true, progress: { story: 'ST-1', title: 'ST-1 — one', source: 'repo', steps: [{ name: 'story', state: 'validated' }] } },
      { id: 'ST-2', title: 'two', finished: false },
    ] },
    { name: 'e2', title: 'E2', milestone: 'v2', repo: '/w/x', stories_finished: 0, stories_total: 1, stories: [{ id: 'ST-3', title: 'three', finished: false }] },
    { name: 'e3', title: 'E3', milestone: 'v3', repo: '/w/b', stories_finished: 0, stories_total: 0, stories: [] },
    { name: 'e4', title: 'E4', milestone: 'v4', repo: '/w/a', stories_finished: 0, stories_total: 0, stories: [] },
  ],
  unreadable: [{ record: 'bad', reason: 'repo does not decode' }],
  reason: 'beyond 20',
}

test('epics keep the server counts and order; a declared story without a row is a bare one, with a row it keeps its steps', () => {
  const r = toEpics(doc)
  assert.deepEqual(r.epics.map((e) => [e.name, e.milestone, e.done, e.total]), [['e1', 'v1', 1, 2], ['e2', 'v2', 0, 1], ['e3', 'v3', 0, 0], ['e4', 'v4', 0, 0]])
  assert.deepEqual(r.epics[0].stories[0].story.steps.map((s) => s.name), ['story'])
  assert.deepEqual(r.epics[0].stories[1].story, { story: 'ST-2', title: 'two', kind: '', repo: '', source: '', current: '', waiting: '', end: '', steps: [], tasks: [], plan: { effort: '', delivery: '', watch: '' }, decision: '', alert: '', unreadable: false })
  assert.deepEqual(r.unreadable, [{ record: 'bad', reason: 'repo does not decode' }])
  assert.equal(r.reason, 'beyond 20')
  assert.deepEqual(toEpics({ epics: [{ title: 'no name' }] }).epics, [])
  assert.deepEqual(toEpics({ epics: [{ name: 'x', stories: [{ id: 'A' }, { id: 'B' }] }, { name: 'y', stories_total: 5, stories: [{ id: 'A' }] }] }).epics.map((e) => [e.title, e.done, e.total]), [['x', 0, 2], ['y', 0, 5]])
})

test('project: exactly one repo match, a trailing slash ignored; none or two give "No project"', () => {
  assert.equal(projectOf('/w/a', projects), 'a')
  assert.equal(projectOf('/w/b', projects), 'b')
  assert.equal(projectOf('/w/x', projects), 'No project')
  assert.equal(projectOf('/w/shared', projects), 'No project')
  assert.equal(projectOf('/w/a', []), 'No project')
})

test('epics group by project keeping the server order, "No project" last', () => {
  const g = byProject(toEpics(doc).epics, projects)
  assert.deepEqual(g.map((x) => [x.project, x.epics.map((e) => e.name)]), [['a', ['e1', 'e4']], ['b', ['e3']], ['No project', ['e2']]])
})

test('the flat list drops the stories an epic declares, whatever the case', () => {
  const all = toStories({ stories: [{ story: 'st-1' }, { story: 'ST-9' }, { story: 'ST-3' }] })
  assert.deepEqual(outsideEpics(all, toEpics(doc).epics).map((s) => s.story), ['ST-9'])
  assert.deepEqual(outsideEpics(all, []).map((s) => s.story), ['st-1', 'ST-9', 'ST-3'])
})

test('urgency adds the non-critical live-product requests of that project to its critical count', () => {
  const cards = [{ id: 'r1', critical: false, scope: 'production' }, { id: 'r2', critical: true, scope: 'production' }, { id: 'r3', critical: false, scope: 'merge' }, { id: 'r4', critical: false, scope: 'production' }]
  assert.deepEqual(urgency({ critical: 1, requests: [{ id: 'r1' }, { id: 'r2' }, { id: 'r3' }] }, cards), { critical: 1, high: 1 })
  assert.deepEqual(urgency({ critical: 0, requests: [] }, cards), { critical: 0, high: 0 })
})

test('fold: projects with critical + high come first by count, the rest fold; the label counts every project', () => {
  const rows = [{ n: 'p', c: 0 }, { n: 'q', c: 1 }, { n: 'r', c: 3 }, { n: 's', c: 0 }]
  const f = fold(rows, (r) => r.c)
  assert.deepEqual(f.first.map((r) => r.n), ['r', 'q'])
  assert.deepEqual(f.rest.map((r) => r.n), ['p', 's'])
  assert.equal(f.label, 'Show all 4 projects')
  assert.deepEqual(fold([], (r: { c: number }) => r.c), { first: [], rest: [], label: 'Show all 0 projects' })
})

test('a card bar counts done, waiting and running of the stories of that project\'s repos only', () => {
  const s = toStories({ stories: [
    { story: 'A', source: 'repo', repo: '/w/a', steps: [{ name: 'story', state: 'validated' }] },
    { story: 'B', source: 'repo', repo: '/w/a', steps: [{ name: 'story', state: 'validated' }, { name: 'plan', state: 'to_validate' }], current: 'plan', waiting: 'plan' },
    { story: 'C', source: 'repo', repo: '/w/a', steps: [{ name: 'story', state: 'in_progress' }], current: 'story' },
    { story: 'D', source: 'repo', repo: '/w/a' },
    { story: 'F', source: 'repo', repo: '/w/b', steps: [{ name: 'story', state: 'done' }] },
    { story: 'E', source: 'store', repo: '/w/other', steps: [{ name: 'story', state: 'validated' }] },
  ] })
  assert.deepEqual(summary(ofProject(s, ['/w/a'])), { total: 4, done: 1, waiting: 1, running: 1 })
  assert.deepEqual(summary(ofProject([], [])), { total: 0, done: 0, waiting: 0, running: 0 })
})
