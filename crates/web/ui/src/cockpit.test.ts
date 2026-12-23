// The Cockpit's rules: the Needs you queue, PR counts, capacity step, next slots. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Card } from './card.ts'
import { capacitySetInput, nextSlots, needsQueue, oneAsk, slotsEmpty, toCapacity, todayIso, unroutedEntries } from './cockpit.ts'
import { toPrList } from './prs.ts'
import { toQuestions } from './questions.ts'

const card = (id: string, critical: boolean) => ({ id, title: `T ${id}`, critical }) as Card
const cards = [card('c1', true), card('c2', false), card('c3', true)]
const questions = toQuestions({ questions: [{ id: 'mq-1', kind: 'promotion', key: 'owns', state: 'open', sort: 'class' }] })
const plans = [{ id: 'plan:st-1', story: 'st-1', title: 'Review the plan: x', project: 'p-emp' }]
const projectOf = (id: string) => ({ c1: 'p-emp', c2: 'p-per' })[id]
const envOf = (p: string) => ({ 'p-emp': 'employer', 'p-per': 'personal' })[p]
const keys = (scope: { env: 'all' | 'employer' | 'personal'; project: string | null }) => needsQueue({ cards, questions, plans, projectOf, envOf }, scope).map((n) => n.key)

test('the queue puts critical gestures first, then the rest as gestures, plan reviews, questions', () => {
  assert.deepEqual(keys({ env: 'all', project: null }), ['g:c1', 'g:c3', 'g:c2', 'p:plan:st-1', 'q:mq-1'])
})

test('the queue follows the environment filter and keeps what has no project', () => {
  assert.deepEqual(keys({ env: 'employer', project: null }), ['g:c1', 'g:c3', 'p:plan:st-1', 'q:mq-1'])
})

test('the queue follows the project filter and drops what has none', () => {
  assert.deepEqual(keys({ env: 'all', project: 'p-emp' }), ['g:c1', 'p:plan:st-1'])
})

test('a queue item names its kind, its target and whether it is critical', () => {
  const q = needsQueue({ cards, questions, plans, projectOf, envOf }, { env: 'all', project: null })
  assert.deepEqual(q[0], { key: 'g:c1', kind: 'gesture', ref: 'c1', title: 'T c1', critical: true, project: 'p-emp', env: 'employer' })
  assert.deepEqual([q[3].kind, q[3].ref, q[4].kind, q[4].ref], ['plan_review', 'st-1', 'kg_question', 'mq-1'])
})

const row = (n: number, o: object) => ({ locator: `acme/app#${n}`, head: 'a'.repeat(40), ...o })
const lists = [
  toPrList({ environment: 'employer', viewer: 'v', prs: [row(1, { review_requested: true }), row(2, { draft: true, review_requested: true }), row(3, {}), row(4, { review_requested: false })] })!,
  toPrList({ environment: 'personal', viewer: 'v', prs: [row(5, { review_requested: true }), row(6, { draft: true })] })!,
]

test('a PR row says whether your review is requested', () => {
  assert.deepEqual(lists[0].prs.map((p) => p.reviewRequested), [true, true, false, false])
})

test('today capacity is read as minutes, base and whether a date overrides it', () => {
  assert.deepEqual(toCapacity({ minutes: 420, base: 360, overridden: true }), { minutes: 420, base: 360, overridden: true })
  assert.deepEqual(toCapacity({ minutes: 360, base: 360 }), { minutes: 360, base: 360, overridden: false })
  assert.equal(toCapacity({ base: 360 }), null)
})

test('the capacity step sends the date and the new minutes, in half hours, from 0 to 1440', () => {
  assert.deepEqual(capacitySetInput('2026-12-12', 480, -1), { date: '2026-12-12', minutes: 450 })
  assert.deepEqual(capacitySetInput('2026-12-12', 480, 1), { date: '2026-12-12', minutes: 510 })
  assert.deepEqual(capacitySetInput('2026-12-12', 20, -1), { date: '2026-12-12', minutes: 0 })
  assert.deepEqual(capacitySetInput('2026-12-12', 0, -1), { date: '2026-12-12', minutes: 0 })
  assert.deepEqual(capacitySetInput('2026-12-12', 1430, 1), { date: '2026-12-12', minutes: 1440 })
})

test('the date is the local day, zero padded', () => {
  assert.equal(todayIso(new Date(2026, 0, 5, 23, 59)), '2026-01-05')
})

test('the next slots are the first three events still ahead, in time order, without all-day ones', () => {
  const ev = (from: number, to: number, title: string, o = {}) => ({ from, to, allDay: false, kind: 'meeting' as const, title, ...o })
  const t = { date: '2026-12-12', agenda: 'x', now: 600, events: [ev(900, 960, 'd'), ev(540, 590, 'past'), ev(570, 660, 'now'), ev(0, 1440, 'all', { allDay: true }), ev(700, 760, 'b'), ev(800, 830, 'c')] }
  assert.deepEqual(nextSlots(t, 3).map((s) => [s.title, s.from, s.to]), [['now', 570, 660], ['b', 700, 760], ['c', 800, 830]])
})

test('no next slot says why: only a read calendar has nothing more today', () => {
  assert.equal(slotsEmpty('read'), 'Nothing more today.')
  assert.equal(slotsEmpty(null), 'No calendar read.')
  assert.equal(slotsEmpty('empty'), 'Calendar not fetched yet.')
  assert.equal(slotsEmpty('none'), 'No calendar is connected.')
  assert.equal(slotsEmpty('agenda_unreachable'), 'The calendar could not be read.')
})

test('a plan review already shown as a work row is asked once; every other ask stays', () => {
  const q = needsQueue({ cards, questions, plans: [...plans, { id: 'plan:st-2', story: 'ST-2', title: 'Review the plan: y', project: 'p-emp' }], projectOf, envOf }, { env: 'all', project: null })
  const keys = (rows: string[]) => oneAsk(q, rows).map((n) => n.key)
  assert.deepEqual(keys(['st-2', 'c1']), q.map((n) => n.key).filter((k) => k !== 'p:plan:st-2'))
  assert.deepEqual(keys([]), q.map((n) => n.key))
  // One name in two projects: only the review of the row's own project is the same ask.
  assert.equal(keys(['st-2@p-emp']).includes('p:plan:st-2'), false)
  assert.equal(keys(['st-2@p-per']).includes('p:plan:st-2'), true)
})

// ST-245 rule 6 (.ctdd/stories/ST-245/01_sheet.md)

const lost = { chantiers: [], unrouted: [{ pr: 'acme/app#7', request: 'q-1' }, { pr: 'acme/app#7', request: 'q-2' }] }

test('each question without an addressee is one entry, two on one pull request included', () => {
  assert.deepEqual(unroutedEntries(lost)?.map((e) => e.key), ['u:acme/app#7/q-1', 'u:acme/app#7/q-2'])
})

test('it names the pull request, says no agent will answer and links to it in Review', () => {
  const [e] = unroutedEntries(lost) ?? []
  assert.equal(e?.need.question, 'No single work item holds acme/app#7: no agent will answer.')
  assert.deepEqual(e?.link, { label: 'Open the question in Review', href: '#/review?sel=pr%3Aacme%2Fapp%237' })
})

test('a question routed, answered or withdrawn is gone; an unserved list is not an empty one', () => {
  assert.deepEqual(unroutedEntries({ chantiers: [], unrouted: [] }), [])
  assert.equal(unroutedEntries({ chantiers: [] }), null)
})
