// The served blocking view: words, owner, band, sentences (ST-211, docs/contract/ST-217.md). Run: node --test src/
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { bandOf, blockingLine, conditionWords, lastLine, ownerLabel, toView, type Blocking } from './view.ts'
import { hhmm } from './work.ts'

const DIR = new URL('../../../cli/tests/golden/chantier_view/', import.meta.url)
const golden = (name: string) => JSON.parse(readFileSync(new URL(`${name}.json`, DIR), 'utf8')).list as Record<string, unknown>
// The goldens carry no name: the list row adds `chantier` and `project`.
const view = (name: string) => toView({ chantier: 'at-10', project: 'atlas', ...golden(name) })!
const b = (condition: string, owner: string, o: Partial<Blocking> = {}): Blocking => ({ condition, owner, detail: [], ...o })
const MIN = 60_000

test('golden 05: a rejection is the pilot\'s', () => {
  assert.deepEqual(view('05_rejection_outstanding'), { chantier: 'at-10', project: 'atlas', attempt: 7, blocking: { condition: 'rejection_outstanding', owner: 'pilot', since: 1768480480000, detail: ['waiting_pilot'] }, last: { rev: 8, kind: 'submitted', phase: 'code', by: 's-1', at: 1768480480000 } })
  assert.equal(bandOf(view('05_rejection_outstanding').blocking!), 'you')
})

test('golden 11: a lost session is the pilot\'s', () => {
  const v = view('11_session_lost')
  assert.deepEqual(v.blocking, { condition: 'session_lost', owner: 'pilot', since: 1768480800000, detail: [] })
  assert.equal(bandOf(v.blocking!), 'you')
  const line = blockingLine(v.blocking!, 1768480800000 + 18 * MIN)
  assert.deepEqual(line, { what: 'Session lost: it may still be running', owner: 'You', since: `since ${hhmm(1768480800000)} (18 min)` })
})

test('golden 12: a provider limit waits, says until when and what else holds', () => {
  const v = view('12_limit_until')
  assert.equal(v.blocking!.until, 1768492800000)
  assert.equal(bandOf(v.blocking!), 'waits')
  const line = blockingLine(v.blocking!, 1768480500000 + 18 * MIN)
  assert.equal(line.what, 'Paused by the provider')
  assert.equal(line.owner, 'The provider')
  assert.equal(line.since, `since ${hhmm(1768480500000)} (18 min)`)
  assert.ok(line.until!.startsWith('until ') && line.until!.endsWith(hhmm(1768492800000)), line.until)
  assert.equal(line.also, 'An agent is working')
})

test('golden 13: an unreadable tool list is trouble, not a dead agent', () => {
  const v = view('13_observation_unavailable')
  assert.equal(bandOf(v.blocking!), 'trouble')
  const line = blockingLine(v.blocking!, 1768485500000 + 18 * MIN)
  assert.deepEqual([line.what, line.owner, line.also, line.until], ['Cannot see the agents', 'Anvil', 'An agent is working', undefined])
})

test('goldens 22 and 23: nothing raised and an unreadable row carry no blocking', () => {
  assert.deepEqual(view('22_nothing_raised'), { chantier: 'at-10', project: 'atlas', attempt: 0, last: { rev: 11, kind: 'validated', phase: 'review', by: 'pilot', at: 1768480660000 } })
  assert.deepEqual(view('23_unreadable_row'), { chantier: 'at-10', project: 'atlas', attempt: 0 })
})

test('every condition the engine serves in a golden is a known one', () => {
  const served = readdirSync(DIR).flatMap((f) => (golden(f.replace('.json', '')).blocking as Blocking | undefined)?.condition ?? [])
  assert.ok(served.length > 20)
  assert.deepEqual(served.filter((c) => !conditionWords(c).known), [])
})

test('the twenty ids of ST-217 are known, with their words', () => {
  const ids = ['ended', 'merged_outside', 'rejection_outstanding', 'rejection_unknown', 'pr_patch_changed', 'waiting_pilot', 'session_lost', 'launch_refused', 'launch_pending', 'no_live_session', 'observation_unavailable', 'limit_until', 'request_open', 'delivery_failed', 'prerequisite_open', 'prerequisite_abandoned', 'prerequisite_not_started', 'law_changed_since_plan', 'working', 'waiting_external']
  assert.deepEqual(ids.filter((c) => !conditionWords(c).known), [])
  assert.equal(new Set(ids.map((c) => conditionWords(c).words)).size, 20)
  assert.deepEqual(['ended', 'waiting_pilot', 'rejection_outstanding', 'working'].map((c) => conditionWords(c).words), ['Ended', 'Waiting for your decision', 'Rejected decision outstanding', 'An agent is working'])
})

test('a normal wait is said calmly', () => {
  const { words } = conditionWords('waiting_external')
  assert.match(words, /wait/i)
  assert.doesNotMatch(words, /_|!|fail|error|urgent|lost|block/i)
})

test('an unknown or hostile condition is shown verbatim, never looked up on the prototype', () => {
  for (const id of ['mystery_state', '__proto__', 'constructor', 'toString']) assert.deepEqual(conditionWords(id), { words: id, known: false })
})

test('owner words', () => {
  assert.deepEqual(['pilot', 'session s-1', 'story st-1', 'system', 'provider', 'event', '', undefined].map(ownerLabel), ['You', 'Session s-1', 'Story st-1', 'Anvil', 'The provider', 'An external event', 'owner not stated', 'owner not stated'])
  assert.deepEqual(['PILOT', 'session', 'someone', '__proto__', 'constructor'].map(ownerLabel), ['PILOT', 'session', 'someone', '__proto__', 'constructor'])
})

test('band: first match wins', () => {
  const cases: [Blocking, string][] = [
    [b('ended', ''), 'done'],
    [b('observation_unavailable', 'system'), 'trouble'],
    [b('rejection_unknown', 'system'), 'you'],
    [b('delivery_failed', 'system'), 'you'],
    [b('waiting_pilot', 'pilot'), 'you'],
    [b('working', ''), 'you'],
    [b('working', 'Session s-7'), 'you'],
    [b('frobnicated', 'someone'), 'you'],
    [b('constructor', '__proto__'), 'you'],
    [b('working', 'session s-7'), 'working'],
    [b('working', 'session s-7', { detail: ['waiting_pilot'] }), 'working'],
    [b('working', 'session s-11', { detail: ['rejection_outstanding'] }), 'waits'],
    [b('working', 'session s-11', { detail: ['rejection_unknown'] }), 'waits'],
    [b('working', 'session s-11', { detail: ['pr_patch_changed'] }), 'waits'],
    [b('launch_pending', 'system'), 'waits'],
    [b('limit_until', 'provider'), 'waits'],
    [b('prerequisite_open', 'story st-12'), 'waits'],
    [b('waiting_external', 'event'), 'waits'],
  ]
  for (const [ask, band] of cases) assert.equal(bandOf(ask), band, `${ask.condition} / ${ask.owner} / ${ask.detail}`)
})

// Local times, so that "same day" does not depend on the machine's zone.
const NOON = new Date(2026, 0, 15, 12, 0).getTime()

test('no served time means no time, never zero and never now', () => {
  assert.deepEqual(blockingLine(b('no_live_session', 'pilot'), NOON), { what: conditionWords('no_live_session').words, owner: 'You' })
  assert.notEqual(conditionWords('no_live_session').words, '')
})

test('a time of another day carries its date', () => {
  const at = new Date(2026, 0, 12, 9, 30).getTime()
  const { since } = blockingLine(b('waiting_pilot', 'pilot', { since: at }), NOON)
  for (const part of [/^since /, /\b12\b/, /Jan/, new RegExp(hhmm(at)), /\(3 d\)/]) assert.match(since!, part)
  assert.equal(blockingLine(b('waiting_pilot', 'pilot', { since: NOON - 18 * MIN }), NOON).since, `since ${hhmm(NOON - 18 * MIN)} (18 min)`)
})

test('the other conditions read in words, unknown ones verbatim', () => {
  const { also } = blockingLine(b('rejection_outstanding', 'pilot', { detail: ['session_lost', 'frobnicated'] }), NOON)
  assert.match(also!, /Session lost: it may still be running.*frobnicated/)
})

test('the last transition in one line', () => {
  const at = new Date(2026, 0, 15, 11, 2).getTime()
  assert.equal(lastLine({ rev: 8, kind: 'submitted', phase: 'code', by: 's-1', at }, NOON), `submitted code by s-1 at ${hhmm(at)}`)
  assert.equal(lastLine({ rev: 12, kind: 'ended', phase: '', by: 'pilot', at }, NOON), `ended by pilot at ${hhmm(at)}`)
})

test('a row without a work item name is no view; malformed parts read as absent', () => {
  assert.equal(toView({ attempt: 1 }), null)
  assert.equal(toView({ chantier: '', attempt: 1 }), null)
  assert.equal(toView({ chantier: 7 }), null)
  assert.deepEqual(toView({ chantier: 'at-10', attempt: '2', blocking: 'no', last_transition: [] }), { chantier: 'at-10', project: '' })
  assert.deepEqual(toView({ chantier: 'at-10', blocking: { owner: 'pilot' }, last_transition: { kind: 'created' } }), { chantier: 'at-10', project: '' })
  assert.deepEqual(toView({ chantier: 'at-10', blocking: { condition: 'working', owner: 7, since: 'x', until: null, detail: ['a', 3, null] } }), { chantier: 'at-10', project: '', blocking: { condition: 'working', owner: '', detail: ['a'] } })
})

// CTDD: RG-252-9
test('a served hold reaches the view, absent when not served', () => {
  assert.deepEqual(toView({ chantier: 'at-10', project: 'atlas', hold: 'quota' }), { chantier: 'at-10', project: 'atlas', hold: 'quota' })
  assert.deepEqual(toView({ chantier: 'at-10', project: 'atlas', hold: '' }), { chantier: 'at-10', project: 'atlas' })
  assert.deepEqual(toView({ chantier: 'at-10', project: 'atlas' }), { chantier: 'at-10', project: 'atlas' })
})
