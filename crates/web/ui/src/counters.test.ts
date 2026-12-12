// ST-185: one number per fact (`.ctdd/stories/ST-185/01_story.md`).
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { inboxNew, lastOk, projectHead, projectWaiting, reviewBadge, reviewCounts, runningLine, sessionsRunning } from './counters.ts'
import { inScopeRows, sections, type Friction } from './inbox.ts'
import { toSession } from './model.ts'
import { toProjects } from './projects.ts'
import { toPrList } from './prs.ts'
import type { Scope } from './scope.ts'

const all: Scope = { env: 'all', project: null }
const employer: Scope = { env: 'employer', project: null }
const personal: Scope = { env: 'personal', project: null }

// 19 vs 0: the page side is wrong. It added the 19 plans waiting for review to the engine's 0 requests.
test('19 vs 0: the project page counts the same requests as the list, plans stated apart', () => {
  const row = { waiting: 0 }
  assert.equal(projectWaiting(row), 0)
  assert.deepEqual(projectHead(row, 19), { title: '0 waiting for you', plans: '19 plans to review' })
})

test('the project title counts requests; one plan is singular, none says nothing', () => {
  assert.deepEqual(projectHead({ waiting: 3 }, 1), { title: '3 waiting for you', plans: '1 plan to review' })
  assert.deepEqual(projectHead({ waiting: 3 }, 0), { title: '3 waiting for you', plans: '' })
  assert.equal(projectWaiting({ waiting: 7 }), 7)
  assert.equal(projectWaiting(undefined), 0)
})

const pr = (locator: string, o: object = {}) => ({ locator, head: 'a'.repeat(40), state: 'open', ...o })
const req = { review_requested: true }
const lists = [
  toPrList({ environment: 'employer', viewer: 'v', prs: [pr('acme/app#1', req), pr('acme/app#2'), pr('acme/app#3', { draft: true, ...req }), pr('acme/app#4', { state: 'merged', ...req }), pr('acme/other#5', req)] })!,
  toPrList({ environment: 'personal', viewer: 'v', prs: [pr('me/tool#1', req), pr('me/tool#2', { draft: true }), pr('me/tool#3', { draft: true, state: 'closed' }), pr('me/tool#4'), pr('me/tool#5')] })!,
]
const repos = (p: string) => (p === 'app' ? ['/w/app'] : [])
const counts = (s: Scope) => reviewCounts(lists, s, repos)

test('review counts over both environments leave out merged and closed pull requests', () => {
  assert.deepEqual(counts(all), { reviewWaiting: 3, reviewOpen: 6, reviewDrafts: 2 })
})

test('review badge 12 vs Cockpit 0: the counts follow the environment filter', () => {
  assert.deepEqual(counts(employer), { reviewWaiting: 2, reviewOpen: 3, reviewDrafts: 1 })
  assert.deepEqual(counts(personal), { reviewWaiting: 1, reviewOpen: 3, reviewDrafts: 1 })
})

test('review counts follow the project filter, by repository name', () => {
  assert.deepEqual(counts({ env: 'employer', project: 'app' }), { reviewWaiting: 1, reviewOpen: 2, reviewDrafts: 1 })
  assert.deepEqual(counts({ env: 'all', project: 'unknown' }), { reviewWaiting: 0, reviewOpen: 0, reviewDrafts: 0 })
})

test('the badge shows waiting and open', () => {
  assert.deepEqual(reviewBadge({ reviewWaiting: 2, reviewOpen: 5, reviewDrafts: 1 }), { waiting: 2, open: 5, label: '2 waiting for your review · 5 open non-draft, mine included' })
})

test('zero waiting shows only the grey number; nothing open shows nothing', () => {
  assert.deepEqual(reviewBadge({ reviewWaiting: 0, reviewOpen: 5, reviewDrafts: 1 }), { waiting: null, open: 5, label: '5 open non-draft, mine included' })
  assert.deepEqual(reviewBadge({ reviewWaiting: 0, reviewOpen: 0, reviewDrafts: 4 }), { waiting: null, open: null, label: '' })
})

const row = (id: string, status: string, project?: string): Friction => ({ id, text: id, at: 0, status, kind: 'friction', project })
const envOf = (p: string) => (p === 'p' ? 'employer' : 'personal')

test('inbox 26 vs 27: the badge counts what the header lists, not the closed row', () => {
  const rows = [...Array.from({ length: 26 }, (_, i) => row(`n${i}`, 'new')), row('closed', 'done')]
  assert.equal(inboxNew(rows, all, envOf), 26)
  assert.equal(sections(inScopeRows(rows, all, envOf), new Set()).fresh.length, 26)
})

test('inbox count follows the environment and the project', () => {
  const rows = [row('a', 'new', 'p'), row('b', 'new', 'q'), row('c', 'story', 'p'), row('d', 'done', 'p'), row('e', 'new')]
  assert.equal(inboxNew(rows, all, envOf), 3)
  // `e` has no project: no environment hides it
  assert.equal(inboxNew(rows, { env: 'personal', project: null }, (x) => (x ? envOf(x) : undefined)), 2)
  assert.equal(inboxNew(rows, { env: 'all', project: 'p' }, envOf), 1)
})

const session = (id: string, shown: string) => toSession({ id, state: 'active', shown })!
const sessions = [session('e1', 'working'), session('e2', 'working'), session('e3', 'idle'), session('p1', 'working'), session('p2', 'finished'), session('none', 'working')]
const bucket = (name: string, environment: string, ids: string[]) => ({ name, environment, repos: [], sessions: ids.map((id) => ({ id })) })
const projects = toProjects({ projects: [bucket('emp', 'employer', ['e1', 'e2', 'e3']), bucket('per', 'personal', ['p1', 'p2'])] })

test('running sessions are the working ones of the scope', () => {
  assert.equal(sessionsRunning(sessions, all, projects), 4)
  // `none` has no project: the environment filter keeps it, the project filter drops it
  assert.equal(sessionsRunning(sessions, employer, projects), 3)
  assert.equal(sessionsRunning(sessions, personal, projects), 2)
  assert.equal(sessionsRunning(sessions, { env: 'all', project: 'emp' }, projects), 2)
})

test('the Agents header counts working sessions only', () => {
  assert.equal(runningLine([session('a', 'working'), session('b', 'idle'), session('c', 'idle'), session('d', 'finished')]), '1 working of 4.')
})

test('a failed read keeps the previous answer', () => {
  const good = { ok: true as const, data: { n: 1 } }
  const newer = { ok: true as const, data: { n: 2 } }
  const bad = { ok: false as const, id: 'x', message: '' }
  assert.equal(lastOk(good, bad), good)
  assert.equal(lastOk(good, null), good)
  assert.equal(lastOk(good, newer), newer)
  assert.equal(lastOk(bad, good), good)
  assert.equal(lastOk(null, bad), bad)
  assert.equal(lastOk(null, null), null)
})

// R-CNT-1 guard.
test('no file outside counters.ts names the old counting functions', () => {
  const root = new URL('.', import.meta.url)
  const files = readdirSync(root, { recursive: true, encoding: 'utf8' }).filter((f) => /\.tsx?$/.test(f) && !/\.test\.ts$/.test(f) && f !== 'counters.ts')
  assert.ok(files.includes('App.tsx'))
  assert.deepEqual(files.filter((f) => /\b(prsWaiting|prKpis|waitingCount)\b/.test(readFileSync(new URL(f, root), 'utf8'))), [])
})
