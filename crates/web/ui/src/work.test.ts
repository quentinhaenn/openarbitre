// Work rows: bands, honesty of counts and signals (ST-211). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Session } from './model.ts'
import type { View } from './view.ts'
import { askHref, asksDecision, authorityFor, authorityLine, buildRows, countsLine, hhmm, lastKnownLine, looseAsks, needsRows, owesSettling, remainingOf, sessionFacts, sessionWait, since, steady } from './work.ts'
import { workFixture } from './workFixture.ts'

const NOW = Date.parse('2026-12-21T12:00:00Z')
const fx = workFixture(NOW)
const rows = buildRows(fx.sessions, fx.stories, NOW - 60_000, NOW - 3600_000)
const row = (k: string) => rows.find((r) => r.key === k)!

test('the four reception cases land in their band', () => {
  assert.deepEqual(['fx-1', 'fx-2', 'fx-3', 'fx-4', 'fx-5'].map((k) => row(k).band), ['working', 'you', 'trouble', 'waits', 'you'])
})

test('a normal wait stays out of Needs you, a permission and a dead session are in', () => {
  assert.deepEqual(needsRows(rows).map((r) => r.key), ['fx-2', 'fx-5', 'fx-6', 'fx-7', 'fx-8', 'fx-9', 'fx-10', 'fx-11', 'fx-12', 'fx-3'])
})

test('a merge wait says nothing watches the pull request and links Review', () => {
  assert.match(row('fx-4').wait.resume, /none yet/)
  assert.deepEqual(row('fx-4').links.map((l) => l.href), ['#/roadmap?g=FX-4', '#/review'])
})

test('a session ended without a story closed is not a verified delivery', () => {
  assert.equal(row('fx-5').wait.cause, 'Ended without a verified result.')
  const closed = buildRows(fx.sessions, fx.stories.map((s) => (s.story === 'FX-5' ? { ...s, end: 'ended' } : s)), NOW, 0)
  assert.equal(closed.find((r) => r.key === 'fx-5')!.band, 'done')
})

test('tasks are counted as tasks; without a list the last milestone is shown', () => {
  assert.equal(remainingOf(fx.stories[0]), '2 of 3 tasks done')
  assert.equal(remainingOf({ ...fx.stories[0], tasks: [], steps: [{ name: 'plan', state: 'validated', reason: '' }, { name: 'impl', state: 'in_progress', reason: '' }] }), 'No task list. Last milestone: plan.')
  assert.equal(remainingOf(undefined), 'Unknown: no declared work item.')
})

test('abandoned tasks and put-off steps are said for what they are (ST-233)', () => {
  const task = (id: string, status: string) => ({ id, status, note: '', at: '', pr: 7 })
  const of = (states: string[], tasks = [task('T-1', 'done'), task('T-2', 'abandoned')]) => ({ ...fx.stories[0], current: '', tasks, steps: states.map((state) => ({ name: 'plan', state, reason: '' })) })
  assert.equal(remainingOf(of(['done'])), '1 of 1 tasks done')
  assert.equal(remainingOf(of(['done'], [task('T-2', 'abandoned')])), 'No task list. Last milestone: plan.')
  const one = (s: ReturnType<typeof of>) => buildRows([], [s], NOW, 0)[0]
  assert.equal(one(of(['done'])).step, 'All steps finished')
  assert.equal(one(of(['done', 'deferred'])).step, 'Remaining steps deferred')
  assert.deepEqual([['abandoned', 'skipped'], ['skipped'], ['admin_closed', 'abandoned']].map((x) => one(of(x)).step), ['Abandoned', 'No applicable step', 'Closed'])
  assert.match(one(of(['done'])).wait.cause, /Declared complete; its merge/)
})

test('observation and last progress are separate; progress is fresh only after the last visit', () => {
  assert.match(row('fx-1').sessions[0].signal, /^Observed \d\d:\d\d · last activity 20 s ago$/)
  assert.equal(row('fx-1').progress!.fresh, true)
  assert.equal(row('fx-5').progress!.fresh, false)
  const lost = buildRows([{ ...fx.sessions[1], silentSecs: undefined }], [], NOW, 0)
  assert.match(lost[0].sessions[0].signal, /last activity unknown/)
})

test('agents sit under their orchestrator', () => {
  assert.deepEqual(row('fx-1').sessions.map((v) => v.s.id), ['fx-orch', 'fx-test'])
})

test('a permission is lifted by the pilot and resumes on his answer; an unobservable session is not guaranteed', () => {
  assert.deepEqual([row('fx-2').wait.by, row('fx-2').wait.resume], ['You can lift it.', 'Resumes when you answer.'])
  const unk = buildRows([{ ...fx.sessions[1], chantier: 'ZZ', shown: 'unknown', state: 'unknown' }], [], NOW, 0)
  assert.match(unk[0].wait.resume, /not guaranteed/)
})

test('elapsed words', () => {
  assert.deepEqual([since(20), since(300), since(7200), since(3 * 86400)], ['20 s', '5 min', '2 h', '3 d'])
})

test('the counts line separates what needs the pilot from a normal wait', () => {
  assert.equal(countsLine(rows), '6 need you · 4 failed or unobservable · 1 working · 1 waiting normally')
})

test('a story with a task still open is not waiting for a merge', () => {
  const half = { ...fx.stories[3], tasks: [fx.stories[3].tasks[0], { ...fx.stories[3].tasks[1], status: 'todo' }] }
  const r = buildRows([], [half], NOW, 0).find((x) => x.key === 'fx-4')!
  assert.deepEqual([r.band, r.wait.cause], ['waits', 'No session is running on it.'])
})

test('a finished helper beside a working agent, or one with no work item, is not an intervention', () => {
  const [orch, test] = fx.sessions
  const done = { ...test, id: 'h', shown: 'finished', state: 'stopped' }
  assert.equal(buildRows([orch, done], [], NOW, 0)[0].band, 'working')
  assert.equal(buildRows([{ ...done, chantier: 'ZZ' }], [], NOW, 0).length, 0)
})

test('on a first visit nothing is new', () => {
  assert.equal(buildRows(fx.sessions, fx.stories, NOW, Infinity).some((r) => r.progress?.fresh), false)
})

// The served view (ST-211): a served blocking replaces the wait derived from the story.
const view = (chantier: string, condition: string, owner: string, o: Partial<View> = {}): View => ({ chantier, project: 'atlas', blocking: { condition, owner, detail: [] }, ...o })
const served = (views: View[], stories = fx.stories, sessions: Session[] = []) => buildRows(sessions, stories, NOW, 0, views)

test('a served blocking replaces the story wait and is kept on the row', () => {
  const v = view('fx-2', 'waiting_external', 'event')
  const r = served([v], [{ ...fx.stories[1], waiting: 'plan', current: 'plan', tasks: [], steps: [{ name: 'plan', state: 'waiting', reason: '' }] }]).find((x) => x.key === 'fx-2')!
  assert.equal(r.band, 'waits')
  assert.deepEqual(r.view, v)
  assert.doesNotMatch(r.wait.cause, /Waiting for your review/)
})

test('a served wait combines with the session waits: the worst band wins', () => {
  const r = served([view('fx-2', 'waiting_external', 'event')], fx.stories, [fx.sessions[2]]).find((x) => x.key === 'fx-2')!
  assert.equal(r.band, 'you')
  assert.equal(r.wait.cause, 'Asking a permission.')
  const s = served([view('fx-1', 'rejection_outstanding', 'pilot')], fx.stories, [fx.sessions[1]]).find((x) => x.key === 'fx-1')!
  assert.equal(s.band, 'you')
  assert.match(s.wait.cause, /Rejected decision outstanding/)
  assert.match(s.wait.by, /\bYou\b/)
})

test('an unreadable story record stays trouble whatever is served', () => {
  const r = served([view('fx-1', 'waiting_external', 'event')], [{ ...fx.stories[0], unreadable: true }]).find((x) => x.key === 'fx-1')!
  assert.equal(r.band, 'trouble')
})

test('a raised condition is never hidden, even with no story, task or session; ended and nothing raised add no row', () => {
  const rows = served([view('zz', 'launch_pending', 'system'), view('old', 'ended', ''), { chantier: 'quiet', project: 'atlas' }], [])
  assert.deepEqual(rows.map((r) => [r.key, r.band]), [['zz', 'waits']])
  assert.match(rows[0].wait.cause, /Starting the next agent/)
})

test('the same name in two projects gives two rows', () => {
  const rows = served([view('at-10', 'waiting_pilot', 'pilot'), view('at-10', 'limit_until', 'provider', { project: 'lib' })], [])
  assert.deepEqual(rows.map((r) => [r.key, r.band, r.view!.project]), [['at-10@atlas', 'you', 'atlas'], ['at-10@lib', 'waits', 'lib']])
  assert.deepEqual(rows.map((r) => r.title), ['at-10 · atlas', 'at-10 · lib'])
})

test('normal, provider and system waits stay out of Needs you', () => {
  const rows = served([view('a', 'waiting_external', 'event'), view('b', 'limit_until', 'provider'), view('c', 'launch_pending', 'system'), view('d', 'session_lost', 'pilot')], [])
  assert.equal(rows.length, 4)
  assert.deepEqual(needsRows(rows).map((r) => r.key), ['d'])
})

test('the fixture carries a normal wait, a lost session and a pilot-owned condition', () => {
  const got = buildRows(fx.sessions, fx.stories, NOW, 0, fx.views)
  assert.deepEqual(['fx-2', 'fx-3', 'fx-4'].map((k) => got.find((r) => r.key === k)!.view?.blocking?.condition), ['waiting_pilot', 'session_lost', 'waiting_external'])
})

// The served session facts (docs/contract/ST-216.md, PR 2).
const base: Session = { ...fx.sessions[1], lifecycle: 'running', observation: 'active', attempt: 3 }
const AT = NOW - 30 * 60_000

test('a lost session is trouble and says since when and why in words', () => {
  const w = (lostWhy: string) => sessionWait({ ...base, lifecycle: 'lost', observation: undefined, lostSince: AT, lostWhy, silentSecs: 5 })
  assert.equal(w('timed_out').band, 'trouble')
  assert.match(w('timed_out').cause, new RegExp(`lost since ${hhmm(AT)}`, 'i'))
  const causes = ['launcher_died', 'no_reference', 'timed_out', 'declared'].map((x) => w(x).cause)
  assert.equal(new Set(causes).size, 4)
  for (const c of causes) assert.doesNotMatch(c, /_/)
})

test('only a session of an older attempt is replaced: it never makes its row urgent', () => {
  const old: Session = { ...base, id: 'old', lifecycle: 'lost', lostSince: AT, lostWhy: 'timed_out', attempt: 2, chantier: 'ZZ', shown: 'waiting_permission' }
  assert.equal(sessionWait(old, { attempt: 3 }).band, 'done')
  assert.match(sessionWait(old, { attempt: 3 }).cause, /newer attempt/i)
  const at3: View = { chantier: 'zz', project: '', attempt: 3 }
  assert.equal(buildRows([{ ...base, chantier: 'ZZ' }, old], [], NOW, 0, [at3])[0].band, 'working')
  // The current attempt, a session with no attempt and an unknown current attempt still ask.
  for (const [attempt, current] of [[3, 3], [undefined, 3], [2, undefined]]) assert.equal(sessionWait({ ...base, attempt, state: 'waiting_permission', shown: 'waiting_permission' }, { attempt: current }).band, 'you', `${attempt}/${current}`)
})

test('a time of another day carries its date in the session sentences too', () => {
  const day = new Date(2026, 0, 12, 9, 30).getTime()
  const now = new Date(2026, 0, 15, 12, 0).getTime()
  assert.match(sessionWait({ ...base, lifecycle: 'lost', lostSince: day }, { now }).cause, /since 12 Jan \d\d:\d\d/)
  assert.match(sessionFacts({ ...base, observation: 'unavailable', observationSince: day }, { now }).join(), /since 12 Jan \d\d:\d\d/)
})

test('a running session that cannot be observed is trouble, never dead or stopped, whatever its age', () => {
  for (const silentSecs of [5, 90_000]) {
    const w = sessionWait({ ...base, observation: 'unavailable', observationSince: AT, silentSecs })
    assert.equal(w.band, 'trouble')
    assert.match(w.cause, new RegExp(`cannot be observed since ${hhmm(AT)}`, 'i'))
    assert.doesNotMatch(`${w.cause} ${w.by} ${w.resume}`, /\b(dead|stopped)\b/i)
  }
  // The engine sees it: a long silence is an age, not a state.
  assert.equal(sessionWait({ ...base, shown: 'silent', silentSecs: 90_000 }).band, 'working')
  assert.equal(sessionWait({ ...base, lifecycle: undefined, observation: undefined, shown: 'silent', silentSecs: 90_000 }).band, 'trouble')
})

test('the signal uses the served observation time, else the time of the read', () => {
  const signal = (observedAt?: number) => buildRows([{ ...base, observedAt }], [], NOW, 0)[0].sessions[0].signal
  assert.equal(signal(AT), `Observed ${hhmm(AT)} · last activity 40 s ago`)
  assert.equal(signal(undefined), `Observed ${hhmm(NOW)} · last activity 40 s ago`)
})

test('session facts: lifecycle, attempt, superseded, observation; nothing for an older server', () => {
  assert.deepEqual(sessionFacts(base), ['Running', 'a3', 'Observed: working'])
  const off = sessionFacts({ ...base, observation: 'unavailable', observationSince: AT }, { attempt: 4 })
  assert.ok(off.includes(`Cannot observe since ${hhmm(AT)}`), off.join())
  assert.ok(off.includes('superseded by a4'), off.join())
  assert.equal(sessionFacts(base, { attempt: 3 }).some((f) => /superseded/.test(f)), false)
  assert.deepEqual(sessionFacts(fx.sessions[1]), [])
})

test('the row of a decision to take opens the work item, any other one opens Work', () => {
  const [ask, wait] = served([view('at-1', 'waiting_pilot', 'pilot'), view('at-2', 'session_lost', 'pilot')], [])
  assert.deepEqual([askHref(ask), askHref(wait)], ['#/roadmap/atlas?g=at-1', '#/agents'])
  const plan = served([], [{ ...fx.stories[1], waiting: 'plan', current: 'plan', tasks: [], steps: [{ name: 'plan', state: 'waiting', reason: '' }] }])[0]
  assert.equal(askHref(plan), '#/roadmap?g=FX-2')
})

test('two projects, one name: a permission request stays with its project and is never judged by the other attempt', () => {
  const views = [view('at-10', 'working', 'session s-1', { attempt: 5 }), view('at-10', 'working', 'session s-2', { project: 'lib', attempt: 2 })]
  const ask: Session = { ...base, id: 'ask', chantier: 'AT-10', attempt: 2, state: 'waiting_permission', shown: 'waiting_permission' }
  const at = (project: string | undefined, vs = views) => needsRows(served(vs, [], [{ ...ask, project }])).map((r) => [r.key, r.sessions.map((v) => v.s.id)])
  assert.deepEqual(at('lib'), [['at-10@lib', ['ask']]])
  assert.deepEqual(at(''), [['at-10', ['ask']]], 'no project known: its own row')
  assert.deepEqual(at('web', [views[0]]), [['at-10@web', ['ask']]], 'the only view is another project\'s')
  // One view and no project to compare: they are the same work item.
  assert.deepEqual(served([views[0]], [], [{ ...ask, attempt: 5, project: '' }]).map((r) => r.key), ['at-10'])
})

test('two projects, one name: each story keeps its own row, named by project', () => {
  const stories = ['atlas', 'lib'].map((project) => ({ ...fx.stories[0], story: 'AT-10', title: `AT-10 — in ${project}`, project }))
  const rows = served([view('at-10', 'waiting_pilot', 'pilot'), view('at-10', 'limit_until', 'provider', { project: 'lib' })], stories)
  assert.deepEqual(rows.map((r) => [r.key, r.title]), [['at-10@atlas', 'AT-10 · in atlas · atlas'], ['at-10@lib', 'AT-10 · in lib · lib']])
})

test('once the engine describes the item, an ended session adds no cause of its own', () => {
  const ended = (endedAs: string, shown: string): Session => ({ ...base, lifecycle: 'ended', observation: undefined, endedAs, shown, state: shown, chantier: 'FX-2' })
  const got = (s: Session, v: View) => { const r = served([v], [fx.stories[1]], [s])[0]; return [r.band, r.wait.cause] }
  assert.deepEqual(got(ended('stopped', 'finished'), view('fx-2', 'waiting_external', 'event', { attempt: 3 })), ['waits', 'Waiting for an external event'])
  assert.deepEqual(got(ended('stopped', 'finished'), view('fx-2', 'waiting_pilot', 'pilot', { attempt: 3 })), ['you', 'Waiting for your decision'])
  assert.deepEqual(got(ended('not_found', 'not_found'), view('fx-2', 'limit_until', 'provider', { attempt: 3 })), ['waits', 'Paused by the provider'])
  assert.equal(got(ended('stopped', 'finished'), { chantier: 'fx-2', project: 'atlas', attempt: 3 })[0], 'waits')
  // Not described by the engine: the old rule stands.
  assert.equal(buildRows([ended('stopped', 'finished')], [fx.stories[1]], NOW, 0)[0].wait.cause, 'Ended without a verified result.')
  // A live request is never covered by it.
  assert.equal(got({ ...base, chantier: 'FX-2', shown: 'waiting_permission', state: 'waiting_permission' }, view('fx-2', 'waiting_external', 'event', { attempt: 3 }))[0], 'you')
})

test('a row asks for the decision when it is raised first, behind another condition, or declared by the story', () => {
  const lead = (condition: string, detail: string[] = []) => served([{ ...view('at-1', condition, 'pilot'), blocking: { condition, owner: 'pilot', detail } }], [])[0]
  assert.deepEqual([lead('waiting_pilot'), lead('merged_outside', ['waiting_pilot']), lead('session_lost')].map(asksDecision), [true, true, false])
  assert.equal(askHref(lead('merged_outside', ['waiting_pilot'])), '#/roadmap/atlas?g=at-1')
  const plan = { ...fx.stories[1], waiting: 'plan', current: 'plan', tasks: [], steps: [{ name: 'plan', state: 'waiting', reason: '' }] }
  assert.equal(asksDecision(served([], [plan])[0]), true)
  assert.equal(sessionWait({ ...base, lifecycle: 'lost', shown: 'finished' }, { served: true }).band, 'trouble')
  assert.equal(asksDecision(served([view('fx-2', 'session_lost', 'pilot')], [plan])[0]), false)
  // A permission request first: the row still asks for the plan, in its own entry (ST-226 R-2).
  assert.equal(asksDecision(served([], [plan], [fx.sessions[2]])[0]), true)
})

test('a message that may not have arrived is the pilot\'s, after a permission request, and stays so when the session ended', () => {
  const s: Session = { ...base, unconfirmedReplies: 1 }
  const w = sessionWait(s)
  assert.deepEqual([w.band, w.cause], ['you', 'A message to this session may not have arrived: it gets no other until you say.'])
  assert.match(sessionWait({ ...s, unconfirmedReplies: 2 }).cause, /^2 messages to this session may not have arrived/)
  assert.equal(sessionWait({ ...s, state: 'waiting_permission', shown: 'waiting_permission' }).cause, 'Asking a permission.')
  // The engine leaves the session stopped after an uncertain delivery: `ended` is the usual case (docs/contract/ST-221.md).
  const all: Partial<Session>[] = [{}, { lifecycle: 'ended' }, { lifecycle: 'lost' }, { lifecycle: 'released' }, { unconfirmedReplies: 0 }, { unconfirmedReplies: undefined }]
  assert.deepEqual(all.map((o) => owesSettling({ ...s, ...o })), [true, true, true, false, false, false])
  const ended: Session = { ...s, state: 'stopped', shown: 'finished', lifecycle: 'ended', endedAs: 'stopped' }
  assert.deepEqual([sessionWait(ended, { served: true }).band, sessionWait(ended).band, sessionWait(ended, { served: true, final: true }).band], ['you', 'you', 'done'])
  const row = served([view('at-1', 'waiting_external', 'event', { attempt: 3 })], [], [{ ...ended, chantier: 'at-1' }])
  assert.deepEqual(needsRows(row).map((r) => [r.key, r.band]), [['at-1', 'you']])
  assert.deepEqual(needsRows(served([view('at-1', 'ended', 'nobody', { attempt: 3 })], [], [{ ...ended, chantier: 'at-1' }])), [])
  assert.equal(sessionWait({ ...s, attempt: 2 }, { attempt: 3 }).band, 'done')
})

test('session facts count the messages that wait and those not confirmed', () => {
  assert.deepEqual(sessionFacts({ ...base, pendingReplies: 1, unconfirmedReplies: 2 }).slice(-2), ['1 message waiting', '2 messages not confirmed'])
  assert.deepEqual(sessionFacts({ ...base, pendingReplies: 0, unconfirmedReplies: 0 }), sessionFacts(base))
})

test('authority is named only when the facts say it (WK-14)', () => {
  const s = (id: string, attempt: number | undefined, lifecycle: string): Session => ({ ...base, id, attempt, lifecycle })
  assert.equal(authorityLine(3, [s('s-11', 3, 'running'), s('s-7', 2, 'ended')], false), 'Session s-11 holds authority: attempt a3 is current and the session is running.')
  assert.equal(authorityLine(3, [s('s-11', 3, 'reserved')], false), 'Session s-11 holds authority: attempt a3 is current and the session is starting.')
  assert.equal(authorityLine(2, [s('s-7', 2, 'lost')], false), 'No session holds authority. Session s-7 (attempt a2) may still be running.')
  // An older attempt still running is not a holder, and is not hidden either.
  assert.equal(authorityLine(3, [s('s-7', 2, 'running')], false), 'No session holds authority. Session s-7 (attempt a2) may still be running.')
  assert.equal(authorityLine(2, [s('s-7', 2, 'ended')], false), 'No session holds authority: no session of attempt a2 is live.')
  assert.equal(authorityLine(3, [s('s-12', 3, 'running'), s('s-11', 3, 'running')], false), 'Two sessions claim attempt a3: s-11, s-12. Anvil does not pick one.')
  assert.equal(authorityLine(undefined, [s('s-1', 1, 'running')], false), 'Authority is not reported yet.')
  assert.equal(authorityLine(3, [s('s-1', undefined, 'running')], false), 'No session holds authority: no session of attempt a3 is live.')
  assert.equal(authorityLine(3, [s('s-11', 3, 'running')], true), 'No session holds authority: the work item is final.')
})

test('the sessions of a row: current attempt first, then the newest, unnumbered last (WK-15)', () => {
  const s = (id: string, attempt?: number): Session => ({ ...base, id, attempt, chantier: 'AT-1' })
  const [r] = served([view('at-1', 'working', 'session s-1', { attempt: 3 })], [], [s('s-7', 2), s('s-11', 3), s('s-3'), s('s-1', 3)])
  assert.deepEqual(r.sessions.map((v) => v.s.id), ['s-1', 's-11', 's-7', 's-3'])
})

test('inside a band the latest step comes first, rows without one after, then the name (WK-32)', () => {
  const v = (n: string, at?: number) => view(n, 'waiting_pilot', 'pilot', at ? { last: { rev: 1, kind: 'x', phase: '', by: 'p', at } } : {})
  assert.deepEqual(served([v('at-9'), v('at-10'), v('at-1', 10), v('at-2', 20), view('at-0', 'limit_until', 'provider')], []).map((r) => r.key), ['at-2', 'at-1', 'at-10', 'at-9', 'at-0'])
})

test('rows that are no longer refreshed say so (WK-45)', () => {
  assert.equal(lastKnownLine('down', true), 'Last known state, not live: the local service is not answering.')
  assert.equal(lastKnownLine('loading', true), 'Last known state, not live: the local service is not answering.')
  assert.deepEqual([lastKnownLine('live', true), lastKnownLine('live', false), lastKnownLine('loading', false), lastKnownLine('down', false)], ['', '', '', ''])
})

test('a fenced session holds nothing; a holder the row does not list is not denied', () => {
  const s: Session = { ...base, id: 's-11', attempt: 3 }
  assert.equal(authorityLine(3, [{ ...s, fenced: true }], false), 'No session holds authority. Session s-11 (attempt a3) may still be running.')
  const row = (owner: string, ss: Session[]) => served([view('at-1', 'working', owner, { attempt: 3 })], [], ss.map((x) => ({ ...x, chantier: 'at-1' })))[0]
  assert.equal(authorityFor(row('session s-11', [])), '')
  assert.match(authorityFor(row('session s-11', [s])), /^Session s-11 holds authority/)
  assert.match(authorityFor(row('pilot', [])), /^No session holds authority/)
})

test('a permission request leads Needs you, whatever moved last', () => {
  const ask: Session = { ...base, id: 's-1', chantier: 'at-1', state: 'waiting_permission', shown: 'waiting_permission' }
  const later = view('at-2', 'waiting_pilot', 'pilot', { last: { rev: 1, kind: 'x', phase: '', by: 'p', at: 20 } })
  const rows = served([later, view('at-1', 'working', 'session s-1', { attempt: 3 })], [], [ask])
  assert.deepEqual([rows.map((r) => r.key), needsRows(rows).map((r) => r.key)], [['at-2', 'at-1'], ['at-1', 'at-2']])
})

test('the order on screen is held while the pilot is in the list; new rows go last', () => {
  const r = (...ks: string[]) => ks.map((key) => ({ key }))
  assert.deepEqual(steady(r('c', 'b', 'new', 'a'), ['a', 'b', 'gone', 'c']).map((x) => x.key), ['a', 'b', 'c', 'new'])
  assert.deepEqual(steady(r('b', 'a'), []).map((x) => x.key), ['b', 'a'])
})

test('a session on no work item that asks or owes a word is in Needs you, permission first', () => {
  const s = (id: string, o: Partial<Session>): Session => ({ ...base, id, chantier: '', ...o })
  const asks = looseAsks([s('idle', {}), s('owes', { lifecycle: 'ended', shown: 'finished', unconfirmedReplies: 1 }), s('perm', { shown: 'waiting_permission' }), s('over', { lifecycle: 'ended', shown: 'finished' }), { ...s('item', { shown: 'waiting_permission' }), chantier: 'at-1' }])
  assert.deepEqual(asks.map((x) => x.id), ['perm', 'owes'])
})

test('the model is said as observed only when it was; a gap shows both', () => {
  const of = (o: Partial<Session>) => sessionFacts({ ...fx.sessions[0], lifecycle: 'running', ...o })
  assert.deepEqual(of({ modelAssigned: 'sonnet', modelEffective: 'claude-sonnet-5-6' }), ['Running', 'Model: claude-sonnet-5-6'])
  assert.deepEqual(of({ modelAssigned: 'sonnet' }), ['Running', 'Model: sonnet (assigned, not observed)'])
  assert.deepEqual(of({ modelAssigned: 'sonnet', modelEffective: 'claude-opus-5-5', modelGap: true }), ['Running', 'Model: claude-opus-5-5, not the assigned sonnet'])
  assert.deepEqual(of({ modelEffective: 'claude-opus-5-5' }), ['Running', 'Model: claude-opus-5-5'])
  assert.deepEqual(of({}), ['Running'])
})

test('a task pr is not said as a GitHub number; only the served one is', () => {
  const done = { ...fx.stories[3], tasks: [{ ...fx.stories[3].tasks[0], pr: 2 }] }
  const bare = buildRows([], [done], NOW, 0)[0]
  assert.equal(bare.wait.cause, 'Declared complete; its merge is not observed.')
  assert.deepEqual(bare.links.map((l) => l.label), ['Open the work item', 'Open Review'])
  const view: View = { chantier: 'fx-4', project: 'fixture', pr: 670 }
  const served = buildRows([], [done], NOW, 0, [view])[0]
  assert.equal(served.wait.cause, 'Declared complete with pull request #670; its merge is not observed.')
  assert.deepEqual(served.links.map((l) => l.label), ['Open the work item', 'Pull request #670 in Review'])
})

test('a story with no title is named by its id alone', () => {
  const r = buildRows([], [{ ...fx.stories[0], title: '' }], NOW, 0)[0]
  assert.equal(r.title, 'FX-1')
})

test('two projects, one work item name: a served pull request number appears on its own only', () => {
  const tasks = [{ ...fx.stories[3].tasks[0], pr: 2 }]
  const stories = ['atlas', 'lib'].map((project) => ({ ...fx.stories[3], story: 'AT-10', title: 'AT-10', tasks, project }))
  const views: View[] = [{ chantier: 'at-10', project: 'atlas', pr: 670 }, { chantier: 'at-10', project: 'lib' }]
  const got = buildRows([], stories, NOW, 0, views).map((r) => [r.key, r.wait.cause, r.links.map((l) => l.label)])
  assert.deepEqual(got, [
    ['at-10@atlas', 'Declared complete with pull request #670; its merge is not observed.', ['Open the work item', 'Pull request #670 in Review']],
    ['at-10@lib', 'Declared complete; its merge is not observed.', ['Open the work item', 'Open Review']],
  ])
})
