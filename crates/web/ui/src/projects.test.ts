// The read model of the project reading. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { addInput, projectEdit, projectLabel, toItemProjects, cleanRepo, dirsInput, filterRepos, suggestionsOf, GLOBAL_SCOPES, idsOf, needsNow, NO_PROJECT, only, placement, sessionsInScope, projectInput, projectPage, scopeLabel, scopesOf, toProjects, topNotes } from './projects.ts'

test('the project form becomes a trimmed name and the repository list, and a blank name submits nothing', () => {
  assert.deepEqual(projectInput('  acme ', 'personal', ['/a', '/b']), { name: 'acme', environment: 'personal', repos: ['/a', '/b'] })
  assert.deepEqual(projectInput('x', 'employer', [])?.repos, [])
  assert.equal(projectInput('   ', 'employer', ['/a']), null)
})

test('a typed repository loses its trailing slashes, the root stays', () => {
  assert.equal(cleanRepo(' /Users/me/work/ '), '/Users/me/work')
  assert.equal(cleanRepo('/a//'), '/a')
  assert.equal(cleanRepo('/'), '/')
})

test('only an absolute typed path asks the server for directories', () => {
  assert.deepEqual(dirsInput('/Users/me/w'), { path: '/Users/me/w' })
  assert.equal(dirsInput('work'), null)
  assert.equal(dirsInput(''), null)
})

test('suggestions are filtered by any-case text and lose what is already chosen', () => {
  const all = ['/h/Perso/Arbitre', '/h/Perso/blog', '/h/code/arbitre-web']
  assert.deepEqual(filterRepos(all, [], ' ARBI '), ['/h/Perso/Arbitre', '/h/code/arbitre-web'])
  assert.deepEqual(filterRepos(all, ['/h/Perso/Arbitre'], 'arbi'), ['/h/code/arbitre-web'])
  assert.deepEqual(filterRepos(all, [], ''), all)
  assert.deepEqual(filterRepos(all, [], 'zzz'), [])
})

test('the suggestion answer keeps strings only and a missing home is empty', () => {
  assert.deepEqual(suggestionsOf({ repos: ['/a', 3, null], home: '/h' }), { repos: ['/a'], home: '/h' })
  assert.deepEqual(suggestionsOf({ repos: 'x' }), { repos: [], home: '' })
})

test('after creation the pilot lands on the project page, by the trimmed name', () => {
  assert.deepEqual(projectPage(' acme '), { page: 'project', project: 'acme' })
})

const doc = {
  projects: [
    { name: 'p', environment: 'employer', repos: ['/w/p'], waiting: 2, critical: 1, sessions_live: 1, requests: [{ id: 'g2', basis: 'proven', critical: true }, { id: 'g1', basis: 'declared', critical: false }], sessions: [{ id: 's1' }] },
    { name: 'q', environment: 'personal', repos: [], waiting: 0, critical: 0, sessions_live: 0, requests: [], sessions: [] },
    { environment: 'x' },
  ],
  unassigned: { waiting: 1, critical: 0, sessions_live: 0, requests: [{ id: 'g3', basis: 'declared', critical: false }], sessions: [] },
}

test('the server numbers and ids are kept as stated, a row without a name is dropped', () => {
  const r = toProjects(doc)
  assert.deepEqual(r.projects.map((p) => [p.name, p.waiting, p.critical, p.live]), [['p', 2, 1, 1], ['q', 0, 0, 0]])
  assert.deepEqual(r.projects[0].requests, [{ id: 'g2', basis: 'proven', critical: true }, { id: 'g1', basis: 'declared', critical: false }])
  assert.deepEqual(r.projects[0].sessions, ['s1'])
  assert.equal(r.unassigned?.waiting, 1)
  assert.equal(toProjects({ projects: [], reason: 'no_project_declared' }).reason, 'no_project_declared')
  assert.equal(toProjects({ projects: [] }).unassigned, null)
})

test('a filter keeps the order of the pilot list and ignores an id the list does not hold', () => {
  const ids = idsOf(toProjects(doc).projects[0], 'requests')
  const mine = [{ id: 'g1' }, { id: 'g9' }, { id: 'g2' }]
  assert.deepEqual(only(mine, ids), [{ id: 'g1' }, { id: 'g2' }])
  assert.deepEqual(only([{ id: 'g1' }], idsOf(toProjects(doc).projects[0], 'requests')), [{ id: 'g1' }])
  assert.deepEqual(only([{ id: 'g1' }], idsOf(null, 'requests')), [])
})

test('what no bucket lists is under no project, and the basis travels with the request', () => {
  const at = placement(toProjects(doc))
  assert.deepEqual(at.request('g2'), { project: 'p', basis: 'proven' })
  assert.deepEqual(at.request('g1'), { project: 'p', basis: 'declared' })
  assert.equal(at.request('g3').project, NO_PROJECT)
  assert.equal(at.request('unknown').project, NO_PROJECT)
  assert.equal(at.session('s1'), 'p')
  assert.equal(at.session('s7'), NO_PROJECT)
  assert.equal(placement(null).session('s1'), NO_PROJECT)
})

test('a project needs you now only when the server counts a critical request', () => {
  const [p, q] = toProjects(doc).projects
  assert.equal(needsNow(p), true)
  assert.equal(needsNow(q), false)
})

test('the notes of a request are asked of its project, of both global scopes when it has none', () => {
  const p = toProjects(doc)
  assert.deepEqual(scopesOf(p, 'g1'), ['p'])
  assert.deepEqual(scopesOf(p, 'g3'), ['global:employer', 'global:personal'])
  assert.deepEqual(scopesOf(null, 'g1'), GLOBAL_SCOPES)
})

test('the project page shows the first three notes of the search, skipping rows without text', () => {
  const r = (id: string, statement?: string) => ({ id, statement })
  assert.deepEqual(topNotes({ results: [r('a', 'one'), r('b'), r('c', 'two'), r('d', 'three'), r('e', 'four')] }), [{ id: 'a', statement: 'one' }, { id: 'c', statement: 'two' }, { id: 'd', statement: 'three' }])
  assert.deepEqual(topNotes({}), [])
})

test('a global scope reads as its environment, a project keeps its name', () => {
  assert.equal(scopeLabel('global:employer'), 'Employer (all projects)')
  assert.equal(scopeLabel('bulq'), 'bulq')
})

test('the item project reading keeps only items with a project, and labels it with its environment', () => {
  const m = toItemProjects({ items: [{ id: 'a', project: 'Acme', environment: 'employer' }, { id: 'b', project: '', environment: '' }, { id: 'c', project: 'Ghost', environment: '' }] })
  assert.deepEqual([...m.keys()], ['a', 'c'])
  assert.equal(projectLabel(m.get('a')), 'Acme · employer')
  assert.equal(projectLabel(m.get('c')), 'Ghost')
  assert.equal(projectLabel(m.get('b')), '')
})

test('a task is added with its project only when one is chosen, and "No project" removes it', () => {
  assert.deepEqual(addInput(' t ', '', ''), { title: 't' })
  assert.deepEqual(addInput('t', '15', 'Acme'), { title: 't', minutes: 15, project: 'Acme' })
  assert.deepEqual(projectEdit('i', 'Acme'), { id: 'i', project: 'Acme' })
  assert.deepEqual(projectEdit('i', ''), { id: 'i', remove_project: 'yes' })
})

test('sessions_follow_the_environment_of_their_project', () => {
  const p = toProjects({ projects: [{ name: 'bulq', environment: 'employer', sessions: [{ id: 's1' }] }, { name: 'me', environment: 'personal', sessions: [{ id: 's2' }] }] })
  const all = [{ id: 's1' }, { id: 's2' }, { id: 's3' }]
  const ids = (env: 'all' | 'employer' | 'personal') => sessionsInScope(all, { env, project: null }, p).map((x) => x.id)
  assert.deepEqual(ids('all'), ['s1', 's2', 's3'])
  assert.deepEqual(ids('personal'), ['s2', 's3'])
  assert.deepEqual(ids('employer'), ['s1', 's3'])
})
