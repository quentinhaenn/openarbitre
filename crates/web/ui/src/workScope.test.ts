// The scope of Work and Needs you: nothing leaves the page without a filter that says so (ST-211). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { NO_PROJECT, type Projects } from './projects.ts'
import type { Verb } from './pilotWrites.ts'
import type { View } from './view.ts'
import { offeredProject, scopeWork, SHARED_NAME } from './workScope.ts'
import { workFixture } from './workFixture.ts'

const fx = workFixture(0)
const proj = (name: string, environment: string, repo: string, sessions: string[]) => ({ name, environment, repos: [repo], sessions, waiting: 0, critical: 0, live: 0, requests: [] })
const P: Projects = { projects: [proj('atlas', 'employer', '/a', ['s-a']), proj('lib', 'personal', '/l', ['s-l'])], unassigned: null }
const reconcile: Verb = { action: 'reconcile_now', label: 'Reconcile now', name: 'agents.reconcile', input: { chantier: 'x' }, enabled: true, reason: '', takesNote: false, confirm: false }
const view = (chantier: string, project: string): View => ({ chantier, project, verbs: [reconcile, { ...reconcile, action: 'abandon', name: 'agents.chantier.abandon' }] })
const all = {
  sessions: ['s-a', 's-l', 's-none'].map((id) => ({ ...fx.sessions[1], id })),
  stories: [{ ...fx.stories[0], story: 'A', repo: '/a' }, { ...fx.stories[0], story: 'L', repo: '/l' }, { ...fx.stories[0], story: 'N', repo: '', source: 'store' }, { ...fx.stories[0], story: 'R', repo: '', source: 'repo' }],
  views: [view('a', 'atlas'), view('l', 'lib'), view('old', ''), view('u', 'unlisted')],
}
const ids = (env: 'all' | 'employer' | 'personal', project: string | null, page = '', p: Projects | null = P) => {
  const r = scopeWork(all, { env, project }, page, p)
  return [r.sessions.map((s) => s.id), r.stories.map((s) => s.story), r.views.map((v) => v.chantier)]
}

test('an environment filter hides only what a project places in the other environment', () => {
  assert.deepEqual(ids('employer', null), [['s-a', 's-none'], ['A', 'N', 'R'], ['a', 'old', 'u']])
  assert.deepEqual(ids('all', null), [['s-a', 's-l', 's-none'], ['A', 'L', 'N', 'R'], ['a', 'l', 'old', 'u']])
  assert.deepEqual(ids('employer', null, '', null), [['s-a', 's-l', 's-none'], ['A', 'L', 'N', 'R'], ['a', 'l', 'old', 'u']])
})

test('a project filter keeps that project; "No project" keeps what no project holds', () => {
  assert.deepEqual(ids('all', 'lib'), [['s-l'], ['L', 'R'], ['l']])
  assert.deepEqual(ids('all', null, 'atlas'), [['s-a'], ['A', 'R'], ['a']])
  assert.deepEqual(ids('all', null, NO_PROJECT), [['s-none'], ['N', 'R'], ['old', 'u']])
})

test('each session and story says its project, empty when none holds it', () => {
  const r = scopeWork(all, { env: 'all', project: null }, '', P)
  assert.deepEqual(r.sessions.map((s) => s.project), ['atlas', 'lib', ''])
  assert.deepEqual(r.stories.map((s) => s.project), ['atlas', 'lib', '', ''])
})

test('a shared name is reconciled in its own project; one that names no project is not, even when a filter hides the other', () => {
  const two = { ...all, views: [view('AT-1', ''), view('at-1', 'lib'), view('l', 'lib')] }
  const gone = { ...two, views: [view('AT-1', 'unlisted'), ...two.views.slice(1)] } // its project was renamed or removed
  for (const [from, page] of [[two, ''], [two, NO_PROJECT], [gone, '']] as const) {
    const [first] = scopeWork(from, { env: 'all', project: null }, page, P).views
    assert.deepEqual(first.verbs!.map((v) => [v.action, v.enabled, v.reason]), [['reconcile_now', false, SHARED_NAME], ['abandon', true, '']])
  }
  assert.deepEqual(scopeWork(two, { env: 'all', project: null }, '', P).views.slice(1).map((v) => v.verbs![0].enabled), [true, true])
})

test('a story read from a repository names no repository: a project filter keeps it, unless its own view was filtered out', () => {
  const hidden = { ...all, views: [view('r', 'atlas')] }
  assert.equal(scopeWork(hidden, { env: 'all', project: 'lib' }, '', P).stories.some((s) => s.story === 'R'), false)
  assert.equal(scopeWork(hidden, { env: 'all', project: 'atlas' }, '', P).stories.some((s) => s.story === 'R'), true)
})

test('a kept project the page no longer offers filters nothing', () => {
  const none = { ...P, unassigned: { waiting: 0, critical: 0, live: 0, requests: [], sessions: [] } }
  assert.deepEqual([offeredProject('atlas', P), offeredProject('gone', P), offeredProject(NO_PROJECT, P), offeredProject(NO_PROJECT, none), offeredProject('', P)], ['atlas', '', '', NO_PROJECT, ''])
  assert.equal(offeredProject('atlas', null), 'atlas') // not read yet: kept
})
