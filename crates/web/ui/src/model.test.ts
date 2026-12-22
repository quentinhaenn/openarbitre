// Mappers of plan items and sessions. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cleanable, filterItems, hm, positionAt, shownOf, silentLine, slippedLine, STATE, stepCapacity, toDay, toItem, toProposal, toSession } from './model.ts'

test('a plan item keeps what the server states and nothing else', () => {
  const i = toItem({ id: 'a1', title: 'Write', position: 3, type: 'gesture', priority: 'high', urgent: true, due: '2026-12-08', duration: 45, duration_origin: 'proposed', creator: 'agents', overdue: true })!
  assert.deepEqual(i, { id: 'a1', title: 'Write', type: 'gesture', position: 3, priority: 'high', urgent: true, overdue: true, slipped: false, later: false, planned: undefined, due: '2026-12-08', minutes: 45, proposed: true, creator: 'agents' })
  const d = toItem({ id: 'a2', title: 'T', position: 1 })!
  assert.deepEqual([d.urgent, d.overdue, d.minutes, d.proposed, d.priority], [false, false, 0, false, 'normal'])
})

test('a planned day, slipped and later come from the server flags', () => {
  const s = toItem({ id: 'a', title: 'T', position: 1, planned: '2026-12-05', slipped: true })!
  assert.deepEqual([s.planned, s.slipped, s.later], ['2026-12-05', true, false])
  const l = toItem({ id: 'b', title: 'T', position: 2, planned: '2026-12-07', later: true })!
  assert.deepEqual([l.slipped, l.later], [false, true])
  assert.equal(toItem({ id: 'c', title: 'T', position: 3, planned: 'not planned' })!.planned, undefined)
})

test('the day needs all its numbers; the proposal keeps the moves the server lists', () => {
  assert.deepEqual(toDay({ date: '2026-12-06', capacity: 360, load: 550, over: 190, fits: 11, slipped: 2, later: 0 }), { date: '2026-12-06', capacity: 360, load: 550, over: 190, fits: 11, slipped: 2, later: 0 })
  assert.equal(toDay({ date: '2026-12-06', capacity: 360, load: 550, over: 190, fits: 11, slipped: 2 }), null)
  const p = toProposal({ to: '2026-12-07', minutes: 45, moves: [{ id: 'x', title: 'X', duration: 30 }, { id: 'y' }, { id: 'z', title: 'Z', duration: 15 }] })!
  assert.deepEqual(p.moves.map((m) => m.id), ['x', 'z'])
  assert.equal(toProposal({ minutes: 1 }), null)
})

test('capacity moves by half hours within 30 min and 24 h', () => {
  assert.equal(stepCapacity(360, 1), 390)
  assert.equal(stepCapacity(360, -1), 330)
  assert.equal(stepCapacity(30, -1), 30)
  assert.equal(stepCapacity(1440, 1), 1440)
  assert.equal(stepCapacity(1430, 1), 1440)
})

test('the banner counts and agrees in number', () => {
  assert.equal(slippedLine(1), '1 task slipped from yesterday. It is marked below.')
  assert.equal(slippedLine(2), '2 tasks slipped from yesterday. They are marked below.')
})

test('an item without id, title or position is dropped, not guessed', () => {
  assert.equal(toItem({ title: 'x', position: 1 }), null)
  assert.equal(toItem({ id: 'x', position: 1 }), null)
  assert.equal(toItem({ id: 'x', title: 'x' }), null)
})

test('minutes read as hours', () => {
  assert.equal(hm(0), '0 h')
  assert.equal(hm(45), '0 h 45')
  assert.equal(hm(65), '1 h 05')
  assert.equal(hm(120), '2 h')
})

test('a session keeps the server state; unknown states fall back to the unknown wording', () => {
  const s = toSession({ id: 's1', role: 'build', state: 'waiting_permission', tool: 'claude', chantier: 'ST-1', branch: 'b', copy: '/x/y', alert: '', watched: ['r'] })!
  assert.equal(s.state, 'waiting_permission')
  assert.equal(STATE[s.state].label, 'Waiting for your permission')
  assert.equal(toSession({ role: 'x' }), null)
  assert.equal(toSession({ id: 's2' })!.state, 'unknown')
  assert.equal(STATE.unknown.label, 'Unknown: no recent report')
})

test('a move goes to the stack position of the visible row it lands on, past hidden tasks', () => {
  const at = (position: number) => toItem({ id: `i${position}`, title: 't', position })!
  const visible = [at(1), at(4), at(9)]
  assert.equal(positionAt(visible, 0, 2), 9)
  assert.equal(positionAt(visible, 2, 0), 1)
  assert.equal(positionAt(visible, 1, 1), null)
  assert.equal(positionAt(visible, 1, 3), null)
  assert.equal(positionAt(visible, 1, -1), null)
})

test('quick filters split the list by creator, urgency and priority', () => {
  const mk = (id: string, creator: string, priority: string, urgent = false) => toItem({ id, title: id, position: 1, creator, priority, urgent })!
  const items = [mk('a', 'me', 'normal'), mk('b', 'agents', 'normal'), mk('c', 'me', 'high'), mk('d', 'agents', 'low', true), mk('e', 'me', 'low')]
  const ids = (f: 'all' | 'mine' | 'agents' | 'high') => filterItems(items, f).map((i) => i.id).join('')
  assert.equal(ids('all'), 'abcde')
  assert.equal(ids('mine'), 'ace')
  assert.equal(ids('agents'), 'bd')
  assert.equal(ids('high'), 'cd')
})

test('a row without shown takes the word of its state', () => {
  const w = (state: string) => shownOf(toSession({ id: 'a', state })!)
  assert.deepEqual(['active', 'inactive', 'stopped', 'waiting_permission', 'not_found', 'unknown'].map(w), ['working', 'idle', 'finished', 'waiting_permission', 'not_found', 'unknown'])
})

test('shown wins over state; a word outside the list reads unknown', () => {
  assert.equal(shownOf(toSession({ id: 'a', state: 'active', shown: 'waiting_answer' })!), 'waiting_answer')
  assert.equal(shownOf(toSession({ id: 'a', state: 'active', shown: 'sleeping' })!), 'unknown')
})

test('the silent line floors the minutes and needs silent_secs', () => {
  const s = (o: object) => silentLine(toSession({ id: 'a', state: 'active', ...o })!)
  assert.equal(s({ shown: 'silent', silent_secs: 1859 }), 'No sign of activity for 30 min')
  assert.equal(s({ shown: 'silent', silent_secs: 2400 }), 'No sign of activity for 40 min')
  assert.equal(s({ shown: 'silent' }), undefined)
  assert.equal(s({ shown: 'working', silent_secs: 2400 }), undefined)
})

test('Clean up ends the idle sessions the server still holds, not working, stopped or unknown ones', () => {
  const s = (id: string, state: string) => toSession({ id, state })!
  const asking = toSession({ id: 'f', state: 'inactive', shown: 'waiting_answer' })!
  assert.deepEqual(cleanable([asking, s('a', 'inactive'), s('b', 'active'), s('c', 'stopped'), s('d', 'not_found'), s('e', 'weird')]).map((x) => x.id), ['a'])
})

test('a session reads the served lifecycle facts; absent or empty stays undefined', () => {
  const s = toSession({ id: 's-7', lifecycle: 'lost', observation: 'unavailable', observation_since: 1768485500000, attempt: 3, lost_since: 1768480800000, lost_why: 'timed_out', ended_as: 'stopped', observed_at: 1768485000000 })!
  assert.deepEqual([s.lifecycle, s.observation, s.observationSince, s.attempt, s.lostSince, s.lostWhy, s.endedAs, s.observedAt], ['lost', 'unavailable', 1768485500000, 3, 1768480800000, 'timed_out', 'stopped', 1768485000000])
  const e = toSession({ id: 's-8', lifecycle: 'running', ended_as: '', lost_why: '', observation: '' })!
  assert.deepEqual([e.lifecycle, e.endedAs, e.lostWhy, e.observation, e.attempt, e.lostSince], ['running', undefined, undefined, undefined, undefined, undefined])
})

test('a session reads how many messages wait and how many are not confirmed', () => {
  const s = toSession({ id: 's-7', pending_replies: 2, unconfirmed_replies: 1 })!
  assert.deepEqual([s.pendingReplies, s.unconfirmedReplies], [2, 1])
  assert.deepEqual([toSession({ id: 's-8' })!.pendingReplies, toSession({ id: 's-8', unconfirmed_replies: '1' })!.unconfirmedReplies], [undefined, undefined])
})

test('a session is fenced only when the server says so', () => {
  assert.deepEqual([true, false, undefined, 'true'].map((fenced) => toSession({ id: 's', fenced })!.fenced), [true, undefined, undefined, undefined])
})

test('the model of a session is carried, and unknown is not a model', () => {
  const s = toSession({ id: 's', model_assigned: 'sonnet', model_effective: 'claude-sonnet-5-6', model_gap: 'no' })!
  assert.deepEqual([s.modelAssigned, s.modelEffective, s.modelGap], ['sonnet', 'claude-sonnet-5-6', undefined])
  const u = toSession({ id: 's', model_assigned: 'sonnet', model_effective: 'unknown', model_gap: 'yes' })!
  assert.deepEqual([u.modelEffective, u.modelGap], [undefined, true])
})
