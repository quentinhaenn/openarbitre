// The groups, reasons, order and diagnoses of Needs you (ST-232). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { toCard } from './card.ts'
import { toLeft } from './left.ts'
import type { Session } from './model.ts'
import type { Story } from './progress.ts'
import { deadlines, diagnose, projectWords, rankCard, ranked, rankRow, rankSession, waiters, type Rank } from './urgency.ts'
import { toView } from './view.ts'
import { buildRows, needsRows } from './work.ts'
import { workFixture } from './workFixture.ts'

const NOW = Date.parse('2026-12-22T12:00:00Z')
const DAY = 86400_000
const fx = workFixture(NOW)
const all = buildRows(fx.sessions, fx.stories, NOW, 0, fx.views)
const row = (k: string) => all.find((r) => r.key === k)!
const rank = (k: string, due = new Map()) => rankRow(row(k), NOW, all, due)
const story = (o: Partial<Story>): Story => ({ ...fx.stories[0], story: 'ST-1', title: 'ST-1 — One', current: '', steps: [], tasks: [], ...o })
const step = (name: string, state: string) => ({ name, state, reason: '' })
const task = (id: string, status: string, note = '') => ({ id, status, note, at: '', pr: 0 })
const rowsOf = (...stories: Story[]) => buildRows([], stories, NOW, 0, [])
const passed = (o: Partial<Story>) => diagnose(rowsOf(story(o))).diagnoses.map((d) => [d.key, d.items[0].detail])

test('an idle agent or a held message blocks work now; an ended or silent session and a plain decision wait for you', () => {
  assert.deepEqual(['fx-2', 'fx-3', 'fx-5', 'fx-6', 'fx-7', 'fx-8'].map((k) => rank(k).group), ['now', 'you', 'you', 'you', 'you', 'you'])
  const held: Session = { ...fx.sessions[0], id: 's-1', chantier: '', shown: 'working', unconfirmedReplies: 1 }
  assert.equal(rankSession(held, NOW).group, 'now')
  assert.equal(rankSession({ ...held, unconfirmedReplies: 0, lifecycle: 'lost' }, NOW).group, 'you')
})

test('an entry says how long its agent has been stopped, and that no session waits on a declared step', () => {
  assert.deepEqual(rank('fx-2').reasons, ['An agent has been stopped on it for 5 min'])
  assert.deepEqual(rankSession(fx.sessions[4], NOW).reasons, ['An agent has been stopped on it for 2 min'])
  const [r] = rowsOf(story({ steps: [step('specs', 'to_validate')], tasks: [{ ...task('T-1', 'todo'), at: new Date(NOW - 13 * DAY).toISOString() }] }))
  assert.deepEqual(rankRow(r, NOW, [r], new Map()).reasons, ['No session waits on it', 'Last progress 13 d ago'])
  assert.equal(rankRow(r, NOW, [r], new Map()).idle, true)
  assert.equal(rank('fx-6').idle, false) // the engine holds it
})

const waiting = (id: string, after: string, project = 'p') => toView({ chantier: id, project, blocking: { condition: 'launch_refused', owner: 'pilot', detail: [] }, launch_refused: { id: 'prerequisite', message: 'm', cause: 'prerequisite_not_started', after } })!

test('what other work waits for blocks work now, within its own project only', () => {
  const one = story({ steps: [step('specs', 'to_validate')] })
  const rows = buildRows([], [one], NOW, 0, [waiting('ST-2', 'st-1'), waiting('ST-3', 'ST-1'), waiting('ST-4', 'ST-9')])
  const r = rows.find((x) => x.story?.story === 'ST-1')!
  assert.deepEqual(waiters(r, rows).sort(), ['ST-2', 'ST-3'])
  assert.equal(rankRow(r, NOW, rows, new Map()).group, 'now')
  assert.match(rankRow(r, NOW, rows, new Map()).reasons[0], /^ST-[23] and ST-[23] wait for it$/)
  const alone = buildRows([], [one], NOW, 0, [waiting('ST-2', 'ST-1')])
  assert.equal(rankRow(alone.find((x) => x.story?.story === 'ST-1')!, NOW, alone, new Map()).reasons[0], 'ST-2 waits for it')
  const other = buildRows([], [{ ...one, project: 'q' }], NOW, 0, [waiting('ST-2', 'ST-1')])
  assert.deepEqual(waiters(other.find((x) => x.story?.story === 'ST-1')!, other), [])
})

const left = toLeft({ blocks: [{ repo: '/r', milestones: [
  { milestone: 'MVP', target: '2026-12-31', epics: [{ name: 'e1', title: 'Reading', end: '2026-12-24', stories: [{ id: 'FX-6' }] }, { name: 'e2', title: 'Later', end: '2027-01-15', stories: [{ id: 'FX-7' }] }] },
  { milestone: 'None', epics: [{ name: 'e3', title: 'Open', stories: [{ id: 'FX-8' }] }] },
] }] })

test('the deadline of a story is the nearest of its epic and its milestone', () => {
  const due = deadlines(left)
  assert.deepEqual([...due], [['fx-6', { day: '2026-12-24', what: 'Epic “Reading”' }], ['fx-7', { day: '2026-12-31', what: 'Milestone “MVP”' }]])
  assert.deepEqual(rank('fx-6', due).reasons, ['Epic “Reading” ends 24 Dec 2026'])
  assert.deepEqual(rankRow(row('fx-6'), NOW + 5 * DAY, all, due).reasons, ['Epic “Reading” was due 24 Dec 2026'])
  assert.deepEqual(rankRow(row('fx-6'), Date.parse('2026-12-24T12:00:00Z'), all, due).reasons, ['Epic “Reading” ends 24 Dec 2026'])
  assert.deepEqual(rank('fx-8', due).reasons, [])
})

const card = (o: object) => rankCard(toCard({ id: 'g-1', title: 'T', form: 'authorize', state: 'waiting', playable: true, modified_at: NOW - 3 * 3600_000, objects: [], session: 's-1', ...o })!, NOW)

test('a waiting request blocks its agent; a gesture by hand, a stale or a postponed one does not', () => {
  assert.deepEqual([card({}).group, card({ form: 'decision' }).group, card({ form: 'by_hand' }).group, card({ state: 'stale' }).group, card({ deferred_until: NOW + 1000 }).group], ['now', 'now', 'you', 'you', 'you'])
  assert.deepEqual(card({}).reasons, ['An agent asked 3 h ago'])
  assert.deepEqual(card({ session: '' }).reasons, ['Asked 3 h ago'])
  assert.match(card({ deferred_until: NOW + 1000 }).reasons.join(), /Reminds you at 12:00 UTC/)
})

test('critical and production are marks, not reasons', () => {
  assert.deepEqual([card({ critical: true }).critical, card({ scope: 'production' }).production, card({}).critical, card({}).production], [true, true, false, false])
})

test('the order: group, importance, what waits for it, deadline, a waiter before a mere file, age; equal ones keep their place', () => {
  const r = (id: string, o: Partial<Rank> = {}) => ({ id, rank: { group: 'you', critical: false, production: false, waiting: [], idle: false, reasons: [], ...o } as Rank })
  const day = (d: string) => ({ deadline: { day: d, what: 'x' } })
  const list = [
    r('plain'), r('plain-2'), r('declared', { idle: true, since: 1 }), r('old', { since: 5 }), r('older', { since: 2 }),
    r('late', day('2026-12-30')), r('soon', day('2026-12-24')), r('one', { waiting: ['a'] }), r('two', { waiting: ['a', 'b'] }),
    r('prod', { production: true }), r('critical', { critical: true }), r('now', { group: 'now' }),
  ]
  assert.deepEqual(ranked(list).map((x) => x.id), ['now', 'critical', 'prod', 'two', 'one', 'soon', 'late', 'older', 'old', 'plain', 'plain-2', 'declared'])
  assert.equal(list[0].id, 'plain') // the input is not reordered
})

test('identical diagnoses make one entry, and no record is lost', () => {
  const needs = needsRows(all)
  const { rest, diagnoses } = diagnose(needs)
  assert.deepEqual(diagnoses.map((d) => [d.key, d.items.map((i) => i.id)]), [['passed', ['FX-9']], ['blocked', ['FX-10']], ['unreadable', ['FX-11', 'FX-12']]])
  assert.deepEqual(diagnoses.map((d) => d.question), ['1 record waits for a step that its work has passed', '1 finished story still lists a blocked task', '2 records cannot be read'])
  assert.deepEqual([...rest, ...diagnoses.flatMap((d) => d.items.map((i) => i.row))].map((r) => r.key).sort(), needs.map((r) => r.key).sort())
  assert.ok(diagnoses.every((d) => /state\.json/.test(d.clears)))
  assert.deepEqual(diagnoses[1].items[0], { id: 'FX-10', title: 'Calendar reading', detail: 'T-8: needs the account of the pilot', row: row('fx-10') })
  assert.equal(diagnoses[2].items[0].title, '')
  assert.deepEqual(diagnose([]), { rest: [], diagnoses: [] })
})

test('a step is passed when code after it is validated or every task is done, not when the plan was only challenged', () => {
  const plan = step('plan', 'to_validate')
  assert.deepEqual(passed({ steps: [plan, step('skeleton', 'validated')] }), [['passed', 'plan to validate, skeleton already validated']])
  assert.deepEqual(passed({ steps: [plan], tasks: [task('T-1', 'done'), task('T-2', 'done')] }), [['passed', 'plan to validate, all 2 tasks done']])
  assert.deepEqual(passed({ steps: [plan, step('da', 'validated')] }), [])
  assert.deepEqual(passed({ steps: [plan], tasks: [task('T-1', 'done'), task('T-2', 'todo')] }), [])
  assert.deepEqual(passed({ steps: [step('skeleton', 'validated'), plan] }), [])
  assert.deepEqual(passed({ steps: [step('review', 'to_validate')], tasks: [task('T-1', 'done')] }), []) // the last word is the pilot's
})

test('a record an agent or the engine still holds is never only something to tidy', () => {
  const late = story({ steps: [step('plan', 'to_validate'), step('implementation', 'validated')] })
  const held = buildRows([{ ...fx.sessions[1], id: 's-1', chantier: 'ST-1', parent: '', shown: 'waiting_answer' }], [late], NOW, 0, [])
  assert.deepEqual([diagnose(held).rest.length, diagnose(held).diagnoses.length], [1, 0])
  const view = toView({ chantier: 'ST-1', project: 'fixture', blocking: { condition: 'waiting_pilot', owner: 'pilot', detail: [] } })!
  const served = buildRows([], [{ ...late, project: 'fixture' }], NOW, 0, [view])
  assert.deepEqual([served.length, diagnose(served).rest.length], [1, 1])
})

test('every blocked task of a finished story is said, one of a running story is not a record to tidy', () => {
  const tasks = [task('T-8', 'blocked', 'blocked: needs a key'), task('T-9', 'blocked')]
  assert.deepEqual(passed({ steps: [step('review', 'validated')], tasks }), [['blocked', 'T-8: needs a key · T-9: no reason declared']])
  assert.deepEqual(passed({ steps: [step('plan', 'validated'), step('review', 'todo')], current: 'review', tasks }), [])
})

test('an entry without a project says why', () => {
  const [none, some] = rowsOf(story({ repo: '', steps: [step('specs', 'to_validate')] }), story({ story: 'ST-2', repo: '/w/x', steps: [step('specs', 'to_validate')] }))
  assert.equal(projectWords('Anvil', none), 'Anvil')
  assert.equal(projectWords('No project', none), 'No project: its record names no repository')
  assert.equal(projectWords('No project', some), 'No project: no declared project holds /w/x')
  assert.equal(projectWords('No project'), 'No project')
})
