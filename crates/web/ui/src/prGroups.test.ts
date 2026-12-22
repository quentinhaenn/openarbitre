// The grouped pull request list (ST-231). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { countWords, groupPrs, readClosed, writeClosed } from './prGroups.ts'
import { toPrList } from './prs.ts'
import type { ReviewRow } from './review.ts'

const rows = (...prs: [string, boolean?][]): ReviewRow[] =>
  toPrList({ environment: 'employer', viewer: 'me', prs: prs.map(([locator, draft = false]) => ({ locator, draft, head: 'a'.repeat(40), title: locator })) })!.prs.map((p) => ({ ...p, environment: 'employer' }))
const projects = [
  { name: 'Anvil', repos: ['/me/openarbitre/'] },
  { name: 'BulQ', repos: ['/me/bulq', '/me/bulq-infra'] },
  { name: 'Empty', repos: ['/me/nothing'] },
]
const shape = (rs: ReviewRow[], ps: { name: string; repos: string[]; environment?: string }[] = projects) => groupPrs(rs, ps).map((g) => [g.project, g.repos.map((r) => [r.repo, r.rows.map((p) => p.locator.split('#')[1])])])

test('projects in their declared order, then repositories, each row once and in its order (R-1)', () => {
  assert.deepEqual(shape(rows(['AtBulq/bulq#22'], ['AtBulq/bulq-infra#7'], ['me/openarbitre#3'], ['AtBulq/bulq#5'])), [
    ['Anvil', [['me/openarbitre', ['3']]]],
    ['BulQ', [['AtBulq/bulq', ['22', '5']], ['AtBulq/bulq-infra', ['7']]]],
  ])
})

test('a repository no project holds is under "No project", last, even when it comes first (R-1)', () => {
  assert.deepEqual(shape(rows(['x/other#1'], ['me/openarbitre#3'])), [['Anvil', [['me/openarbitre', ['3']]]], ['No project', [['x/other', ['1']]]]])
  assert.deepEqual(shape(rows(['x/other#1']), []), [['No project', [['x/other', ['1']]]]])
  assert.deepEqual(shape([]), [])
})

test('a repository two projects hold is under the first one only; two owners of one name stay apart (R-1)', () => {
  const twice = [{ name: 'A', repos: ['/r/app'] }, { name: 'B', repos: ['/s/app'] }]
  assert.deepEqual(shape(rows(['one/app#1'], ['two/app#2']), twice), [['A', [['one/app', ['1']], ['two/app', ['2']]]]])
})

test('keys differ between a project and a repository of the same name, and between projects', () => {
  const keys = groupPrs(rows(['x/app#1'], ['y/app#2']), [{ name: 'x/app', repos: ['/r/app'] }]).flatMap((g) => [g.key, ...g.repos.map((r) => r.key)])
  assert.equal(new Set(keys).size, 3)
})

test('a header counts open and draft, without a zero part (R-2)', () => {
  assert.equal(countWords([{ draft: false }, { draft: true }, { draft: true }]), '1 open · 2 drafts')
  assert.equal(countWords([{ draft: true }]), '1 draft')
  assert.equal(countWords([{ draft: false }, { draft: false }]), '2 open')
  assert.equal(countWords([]), 'none')
})

const mem = () => { const m = new Map<string, string>(); return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), m } }

test('what is folded survives a new visit, and unfolding forgets it (R-3)', () => {
  const store = mem()
  const one = writeClosed(readClosed(store), 'p:BulQ', false, store)
  assert.deepEqual([...one], ['p:BulQ'])
  assert.deepEqual([...readClosed(store)], ['p:BulQ'])
  writeClosed(readClosed(store), 'r:x/y', false, store)
  writeClosed(readClosed(store), 'p:BulQ', true, store)
  assert.deepEqual([...readClosed(store)], ['r:x/y'])
})

test('a refused, absent or damaged storage opens everything and never throws (R-3)', () => {
  const refused = { getItem: () => { throw new Error('denied') }, setItem: () => { throw new Error('denied') } }
  assert.equal(readClosed(refused).size, 0)
  assert.deepEqual([...writeClosed(new Set(), 'p:A', false, refused)], ['p:A'])
  for (const bad of ['{', '3', 'null', '{"a":1}']) assert.equal(readClosed({ getItem: () => bad, setItem: () => {} }).size, 0, bad)
  assert.deepEqual([...readClosed({ getItem: () => '["p:A",3,null]', setItem: () => {} })], ['p:A'])
})

test('a project holds only the pull requests of its own environment, when both are known', () => {
  const two = rows(['acme/anvil#1'], ['me/anvil#2'])
  two[1].environment = 'personal'
  assert.deepEqual(shape(two, [{ name: 'Mine', environment: 'personal', repos: ['/r/anvil'] }, { name: 'Work', environment: 'employer', repos: ['/w/anvil'] }]), [['Mine', [['me/anvil', ['2']]]], ['Work', [['acme/anvil', ['1']]]]])
  assert.deepEqual(shape(two, [{ name: 'Any', environment: '', repos: ['/r/anvil'] }]), [['Any', [['acme/anvil', ['1']], ['me/anvil', ['2']]]]])
})

test('a locator that cannot be parsed is its own header, in full', () => {
  const [odd] = rows(['x/app#1'])
  assert.deepEqual(groupPrs([{ ...odd, locator: 'not-a-locator' }], [])[0].repos.map((r) => r.repo), ['not-a-locator'])
})
