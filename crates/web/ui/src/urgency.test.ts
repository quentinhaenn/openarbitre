// The groups, reasons, order and diagnoses of Needs you (ST-232). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { toCard } from './card.ts'
import { toLeft } from './left.ts'
import type { Session } from './model.ts'
import type { Story } from './progress.ts'
import { deadlines, diagnose, GROUPS, projectWords, rankCard, ranked, rankRow, rankSession, waiters, type Rank } from './urgency.ts'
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

test('an entry says that its agent is stopped, and that no session is known for a declared step', () => {
  assert.deepEqual(rank('fx-2').reasons, ['An agent is stopped on it', 'Last progress 5 min ago'])
  assert.deepEqual(rankSession(fx.sessions[4], NOW).reasons, ['An agent is stopped on it'])
  assert.equal(rankSession(fx.sessions[4], NOW).since, undefined) // no age is served for an asking session
  const [r] = rowsOf(story({ steps: [step('specs', 'to_validate')], tasks: [{ ...task('T-1', 'todo'), at: new Date(NOW - 13 * DAY).toISOString() }] }))
  assert.deepEqual(rankRow(r, NOW, [r], new Map()).reasons, ['No known session', 'Last progress 13 d ago'])
  assert.equal(rankRow(r, NOW, [r], new Map()).declared, true)
  assert.equal(rank('fx-6').declared, false) // the engine holds it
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
  assert.deepEqual(card({}).reasons, ['Last changed 3 h ago'])
  assert.deepEqual(card({ session: '' }).reasons, ['Last changed 3 h ago'])
  assert.match(card({ deferred_until: NOW + 1000 }).reasons.join(), /Reminds you at 12:00 UTC/)
})

test('critical and production are marks, not reasons', () => {
  assert.deepEqual([card({ critical: true }).critical, card({ scope: 'production' }).production, card({}).critical, card({}).production], [true, true, false, false])
})

test('the order: group, importance, what waits for it, deadline, a waiter before a mere file, age; equal ones keep their place', () => {
  const r = (id: string, o: Partial<Rank> = {}) => ({ id, rank: { group: 'you', critical: false, production: false, waiting: [], declared: false, reasons: [], ...o } as Rank })
  const day = (d: string) => ({ deadline: { day: d, what: 'x' } })
  const list = [
    r('plain'), r('plain-2'), r('declared', { declared: true, since: 1 }), r('old', { since: 5 }), r('older', { since: 2 }),
    r('late', day('2026-12-30')), r('soon', day('2026-12-24')), r('one', { waiting: ['a'] }), r('two', { waiting: ['a', 'b'] }),
    r('prod', { production: true }), r('critical', { critical: true }), r('now', { group: 'now' }),
  ]
  assert.deepEqual(ranked(list).map((x) => x.id), ['now', 'critical', 'prod', 'two', 'one', 'soon', 'late', 'older', 'old', 'plain', 'plain-2', 'declared'])
  assert.equal(list[0].id, 'plain') // the input is not reordered
})

test('identical diagnoses make one entry, and no record is lost', () => {
  const needs = needsRows(all)
  const { rest, diagnoses } = diagnose(needs)
  assert.deepEqual(diagnoses.map((d) => [d.key, d.items.map((i) => i.id)]), [['passed', ['FX-9']], ['unreadable', ['FX-11', 'FX-12']]])
  assert.deepEqual(diagnoses.map((d) => d.question), ['Records waiting for a step that their work has passed', 'Records that cannot be read'])
  assert.deepEqual([...rest, ...diagnoses.flatMap((d) => d.items.map((i) => i.row))].map((r) => r.key).sort(), needs.map((r) => r.key).sort())
  assert.ok(diagnoses.every((d) => /state\.json/.test(d.clears)))
  assert.deepEqual(diagnoses[0].items[0], { id: 'FX-9', title: 'Faster tests', detail: 'story to validate, implementation already validated', row: row('fx-9') })
  assert.equal(diagnoses[1].items[0].title, '')
  assert.deepEqual(diagnose([]), { rest: [], diagnoses: [] })
})

test('a step is passed when implementation or review after it is finished or every task is over, not by a skeleton or a challenge', () => {
  const plan = step('plan', 'to_validate')
  assert.deepEqual(passed({ steps: [plan, step('skeleton', 'validated')] }), []) // a rework
  assert.deepEqual(passed({ steps: [plan, step('implementation', 'validated')] }), [['passed', 'plan to validate, implementation already validated']])
  assert.deepEqual(passed({ steps: [plan, step('review', 'done')] }), [['passed', 'plan to validate, review already done']])
  assert.deepEqual(passed({ steps: [plan], tasks: [task('T-1', 'done'), task('T-2', 'abandoned')] }), [['passed', 'plan to validate, every task done or abandoned']])
  assert.deepEqual(passed({ steps: [plan, step('implementation', 'validated'), step('review', 'to_validate')] }), []) // the review verdict waits too
  assert.deepEqual(passed({ steps: [plan, step('review', 'to_validate')], tasks: [task('T-1', 'done')] }), []) // the second waiting step is judged too
  assert.deepEqual(passed({ steps: [plan, step('implementation', 'in_progress'), step('review', 'validated')] }), [])
  assert.deepEqual(passed({ steps: [plan, step('implementation', 'validated')], source: 'store' }), [])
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

test('a record that other work waits for is never something to tidy', () => {
  const stale = story({ steps: [step('plan', 'to_validate'), step('implementation', 'validated')] })
  for (const one of [stale, story({ unreadable: true })]) {
    const rows = buildRows([], [one], NOW, 0, [waiting('ST-2', 'ST-1')])
    const mine = rows.filter((r) => r.story)
    assert.deepEqual([diagnose(mine, rows).rest.length, diagnose(mine, rows).diagnoses], [1, []])
    assert.equal(rankRow(mine[0], NOW, rows, new Map()).group, 'now')
  }
})

test('a finished story with blocked tasks is an entry that waits for the pilot, not a record to tidy', () => {
  const rows = needsRows(rowsOf(story({ steps: [step('review', 'validated')], tasks: [task('T-8', 'blocked'), task('T-9', 'blocked')] })))
  assert.equal(rows.length, 1)
  assert.deepEqual(diagnose(rows), { rest: rows, diagnoses: [] })
  assert.equal(rankRow(rows[0], NOW, rows, new Map()).group, 'you')
})

test('each group says what being in it means', () => {
  assert.deepEqual(GROUPS.map((g) => g.why), [
    'An agent is stopped on a question, or other work is stopped, until you act.',
    'A decision or a check, or a request you postponed.',
    'These records contradict themselves or cannot be read. No agent is stopped on them.',
  ])
})

const session = (o: Partial<Session>): Session => ({ ...fx.sessions[1], id: 's-1', chantier: 'ST-1', parent: '', ...o })
const one = (o: Partial<Story>, sessions: Session[], views: Parameters<typeof buildRows>[4] = []) => buildRows(sessions, [story(o)], NOW, 0, views)[0]
const ranks = (r: ReturnType<typeof one>) => rankRow(r, NOW, [r], new Map())
const toValidate = { steps: [step('plan', 'to_validate')] }

test('a step to validate says what its session does, and its last progress whatever the sessions', () => {
  const at = { ...toValidate, tasks: [{ ...task('T-1', 'todo'), at: new Date(NOW - 2 * DAY).toISOString() }] }
  assert.deepEqual(ranks(one(at, [session({ shown: 'idle' })])).reasons, ['Its session is idle', 'Last progress 2 d ago'])
  assert.deepEqual(ranks(one(toValidate, [session({ shown: 'finished' })])).reasons, ['Its session has ended'])
  assert.equal(ranks(one(toValidate, [session({ shown: 'idle' })])).group, 'you')
  assert.equal(ranks(one(toValidate, [session({ shown: 'idle' })])).declared, false)
})

test('a held message blocks work now; a replaced session that asked does not', () => {
  const held = ranks(one(toValidate, [session({ shown: 'working', unconfirmedReplies: 1 })]))
  assert.deepEqual([held.group, held.reasons], ['now', ['Its agent gets no other message until you settle one']])
  const view = toView({ chantier: 'ST-1', project: '', attempt: 2 })!
  const old = ranks(one(toValidate, [session({ shown: 'waiting_permission', attempt: 1, lifecycle: 'running' })], [view]))
  assert.deepEqual([old.group, old.reasons], ['you', ['Its session was replaced']])
})

test('a record whose session is not over, or owes a word, is not something to tidy', () => {
  const stale = { steps: [step('plan', 'to_validate'), step('implementation', 'validated')] }
  const kept = (s: Session, views: Parameters<typeof buildRows>[4] = []) => diagnose([one(stale, [s], views)]).rest.length
  assert.equal(kept(session({ shown: 'working' })), 1)
  assert.equal(kept(session({ lifecycle: 'lost' })), 1)
  assert.equal(kept(session({ attempt: 1, lifecycle: 'ended', unconfirmedReplies: 1 }), [toView({ chantier: 'ST-1', project: '', attempt: 2 })!]), 1)
  assert.equal(kept(session({ lifecycle: 'ended', shown: 'finished' }), [toView({ chantier: 'ST-1', project: '' })!]), 0)
})

test('the age of an entry is the served one, and unknown when nothing serves it', () => {
  assert.equal(rank('fx-2').since, NOW - 5 * 60_000)
  const at = new Date(NOW - 13 * DAY).toISOString()
  assert.equal(ranks(one({ ...toValidate, tasks: [{ ...task('T-1', 'todo'), at }] }, [])).since, NOW - 13 * DAY)
  assert.equal(ranks(one(toValidate, [])).since, undefined)
  assert.equal(rankSession(session({ shown: 'silent', silentSecs: 60 }), NOW).since, NOW - 60_000)
  assert.equal(rankSession(session({ shown: 'working', silentSecs: undefined }), NOW).since, undefined)
  assert.equal(card({}).since, NOW - 3 * 3600_000)
})

test('a request whose session ended or was lost waits for you; an unknown session counts as live', () => {
  const of = (s?: Session) => rankCard(toCard({ id: 'g-1', title: 'T', form: 'authorize', state: 'waiting', playable: true, modified_at: NOW, objects: [], session: 's-1' })!, NOW, s).group
  assert.deepEqual([of(), of(session({ shown: 'working' })), of(session({ shown: 'finished' })), of(session({ lifecycle: 'ended' })), of(session({ lifecycle: 'released' })), of(session({ lifecycle: 'lost' }))], ['now', 'now', 'you', 'you', 'you', 'you'])
})

test('a story takes no deadline from the block of another repository', () => {
  const block = (repo: string, end: string) => ({ repo, milestones: [{ milestone: 'M', epics: [{ name: 'e', title: repo, end, stories: [{ id: 'ST-12' }] }] }] })
  const two = toLeft({ blocks: [block('/a', '2027-01-10'), block('/b', '2026-12-24')] })
  const day = (repo?: string) => deadlines(two, repo).get('st-12')?.day
  assert.deepEqual([day('/a'), day('/b'), day(''), day(), day('/c')], ['2027-01-10', '2026-12-24', '2026-12-24', '2026-12-24', undefined])
  assert.equal(deadlines(toLeft({ blocks: [block('', '2027-01-10')] }), '/a').get('st-12')?.day, '2027-01-10')
})

test('a deadline is past once its local day is over, not the UTC one', () => {
  const was = process.env.TZ
  process.env.TZ = 'Pacific/Auckland' // 12:00 UTC on the 24th is the 25th there
  try {
    assert.equal(rankRow(row('fx-6'), Date.parse('2026-12-24T12:00:00Z'), all, deadlines(left)).reasons[0], 'Epic “Reading” was due 24 Dec 2026')
  } finally {
    if (was === undefined) delete process.env.TZ
    else process.env.TZ = was
  }
})

test('an entry without a project says why', () => {
  const [none, some] = rowsOf(story({ repo: '', steps: [step('specs', 'to_validate')] }), story({ story: 'ST-2', repo: '/w/x', steps: [step('specs', 'to_validate')] }))
  assert.equal(projectWords('Anvil', none), 'Anvil')
  assert.equal(projectWords('No project', none), 'No project: its record names no repository')
  assert.equal(projectWords('No project', some), 'No project: no declared project holds /w/x')
  assert.equal(projectWords('No project'), 'No project')
})

test('no known session is said on a declared step that asks for a decision, nowhere else', () => {
  assert.deepEqual(ranks(one(toValidate, [])).reasons, ['No known session'])
  assert.deepEqual(ranks(one({ steps: [step('review', 'validated')], tasks: [task('T-8', 'blocked')] }, [])).reasons, [])
  assert.deepEqual(ranks(one({ unreadable: true }, [])).reasons, [])
})

test('what a session does is never more than what is known of it', () => {
  const says = (...sessions: Session[]) => ranks(one(toValidate, sessions)).reasons
  assert.deepEqual(says(session({ shown: 'working', observation: 'unavailable' })), ['Its session cannot be observed'])
  assert.deepEqual(says(session({ lifecycle: 'lost' })), ['Its session is lost'])
  const served = [toView({ chantier: 'ST-1', project: '' })!] // the engine describes the item: an ended session is done
  assert.deepEqual(ranks(one(toValidate, [session({ lifecycle: 'ended' }), session({ id: 's-2', shown: 'idle' })], served)).reasons, ['Its session is idle']) // the live one speaks
})

test('the age of a held row is the one of its blocking, not of its last progress', () => {
  const view = toView({ chantier: 'ST-1', project: '', blocking: { condition: 'waiting_pilot', owner: 'pilot', detail: [], since: NOW - 3 * DAY } })!
  const r = one({ ...toValidate, tasks: [{ ...task('T-1', 'todo'), at: new Date(NOW - DAY).toISOString() }] }, [], [view])
  assert.equal(ranks(r).since, NOW - 3 * DAY)
})

test('a step passed is judged after the last waiting one', () => {
  assert.deepEqual(passed({ steps: [step('plan', 'to_validate'), step('implementation', 'validated'), step('da', 'to_validate')] }), [])
})

test('an unknown step is a doubt; of the other states ST-233 serves only done passes', () => {
  const plan = step('plan', 'to_validate')
  const built = step('implementation', 'done')
  assert.deepEqual(passed({ steps: [plan, built, step('review', 'unknown')] }), [])
  assert.deepEqual(passed({ steps: [plan, step('review', 'unknown')], tasks: [task('T-1', 'done')] }), [])
  for (const state of ['admin_closed', 'deferred', 'abandoned']) {
    assert.deepEqual(passed({ steps: [plan, step('implementation', state)] }), [], state)
    assert.deepEqual(passed({ steps: [plan, built, step('review', state)] }), [['passed', 'plan to validate, implementation already done']], state)
  }
})
