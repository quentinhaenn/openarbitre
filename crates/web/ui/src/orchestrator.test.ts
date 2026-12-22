// The orchestrator line, chat words and session order (ST-50). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { ageWords, deliveryWords, firstRepo, groupSessions, lineOf, needsWindow, pilotText, sendable, toOrchestrator, toOrchestrators, toPushes, toThread, type ThreadRow } from './orchestrator.ts'
import { GREYED } from './greyed.ts'

const row = { project: 'acme', session: 's-1', state: 'active', doing: 'reviewing ST-39', doing_age_secs: 90, pending_messages: 0, alert: '', role_gap: 'no' }

test('the line of a working orchestrator: label, doing, no age under two minutes', () => {
  assert.deepEqual(lineOf(toOrchestrator(row)!), { label: 'Working', doing: 'reviewing ST-39', age: undefined, pending: undefined, alert: undefined, warn: undefined })
})

test('the age shows from two minutes in minutes, hours, days', () => {
  assert.equal(ageWords(89), undefined)
  assert.equal(ageWords(119), undefined)
  assert.equal(ageWords(120), '2 min ago')
  assert.equal(ageWords(3599), '59 min ago')
  assert.equal(ageWords(7200), '2 h ago')
  assert.equal(ageWords(172800), '2 d ago')
  assert.equal(lineOf(toOrchestrator({ ...row, doing_age_secs: 7200 })!).age, '2 h ago')
})

test('an age without a doing line is not shown', () => {
  assert.equal(lineOf(toOrchestrator({ ...row, doing: '', doing_age_secs: 7200 })!).age, undefined)
})

test('pending messages agree in number, alert and model gap are said', () => {
  assert.equal(lineOf(toOrchestrator({ ...row, pending_messages: 1 })!).pending, '1 message not received yet')
  assert.equal(lineOf(toOrchestrator({ ...row, pending_messages: 2 })!).pending, '2 messages not received yet')
  const l = lineOf(toOrchestrator({ ...row, state: 'waiting_permission', alert: 'waiting for permission', role_gap: 'yes' })!)
  assert.deepEqual([l.label, l.alert, l.warn], ['Waiting for your permission', 'waiting for permission', 'It runs on a model other than its role’s.'])
  assert.equal(lineOf(toOrchestrator({ ...row, state: 'weird' })!).label, 'Unknown: no recent report')
})

test('a malformed orchestrator row is dropped, not thrown', () => {
  assert.equal(toOrchestrator({ session: 's' }), null)
  assert.equal(toOrchestrator({ project: 'p' }), null)
  const m = toOrchestrators({ orchestrators: [row, { project: 'x' }, 7, { ...row, project: 'beta', session: 's-2' }] })
  assert.deepEqual([...m.keys()], ['acme', 'beta'])
  assert.equal(toOrchestrators({}).size, 0)
})

const p = (state: string, waitingOn = '', attempts = 0, error = ''): ThreadRow => ({ id: 'x', at: 1, from: 'pilot', text: 't', state, attempts, error, waitingOn })

test('the seven delivery sentences', () => {
  assert.equal(deliveryWords(p('pending', 'active')), 'Waiting: the orchestrator is working')
  assert.equal(deliveryWords(p('pending', 'waiting_permission')), 'Waiting: it needs your permission (see its request)')
  assert.equal(deliveryWords(p('pending', 'unknown')), 'Waiting: the session is not reachable')
  assert.equal(deliveryWords(p('pending', 'not_found')), 'Waiting: the session is not reachable')
  assert.equal(deliveryWords(p('pending', 'inactive')), 'Sending')
  assert.equal(deliveryWords(p('pending', 'stopped')), 'Sending')
  assert.equal(deliveryWords(p('delivered')), 'Delivered')
  assert.equal(deliveryWords(p('failed', '', 5, 'resume_refused')), 'Not delivered after 5 tries: resume_refused')
  assert.equal(deliveryWords(p('failed', '', 1)), 'Not delivered after 1 try')
  assert.equal(deliveryWords(p('skipped')), 'Not delivered: the session was returned')
  assert.equal(deliveryWords(p('pending', 'active'), 'the session'), 'Waiting: the session is working')
})

test('an orchestrator row or an unknown state has no delivery words', () => {
  assert.equal(deliveryWords({ ...p('delivered'), from: 'orchestrator' }), '')
  assert.equal(deliveryWords(p('odd')), '')
})

test('the thread keeps the server order and drops malformed rows', () => {
  const t = toThread({
    messages: [
      { id: 'push-b', from: 'pilot', at: '1000', text: 'hi', state: 'pending', attempts: 0, error: '', waiting_on: 'active' },
      { id: 'm-1', from: 'orchestrator', at: '2000', text: 'plan ready' },
      { id: 'm-2', from: 'someone', at: '3000', text: 'x' },
      { from: 'pilot', at: '4000', text: 'no id' },
      { id: 'm-3', from: 'pilot', text: 'no time' },
      { id: 'm-4', from: 'pilot', at: '', text: 'blank time' },
    ],
  })
  assert.deepEqual(t.map((r) => [r.id, r.at, r.from, r.waitingOn]), [['push-b', 1000, 'pilot', 'active'], ['m-1', 2000, 'orchestrator', '']])
})

test('the pilot text comes out of the stored push line, else the line whole', () => {
  assert.equal(pilotText('Anvil: message from the pilot: where are we? [push-a]', 'push-a'), 'where are we?')
  assert.equal(pilotText('Anvil: message from the pilot: x [push-b]', 'push-a'), 'Anvil: message from the pilot: x [push-b]')
  assert.equal(pilotText('odd line', 'push-a'), 'odd line')
  assert.equal(pilotText('Anvil: message from the pilot:  [push-a]', 'push-a'), '')
})

test('the pushes of a session: pilot origin only, a pending one waits on the session state', () => {
  const r = toPushes({ pushes: [
    { id: 'a', origin: 'pilot', created_at: '5', state: 'pending', attempts: 0, error: '', text: 'Anvil: message from the pilot: one [a]' },
    { id: 'b', origin: 'gesture:g1', created_at: '6', state: 'pending', text: 'x' },
    { id: 'c', origin: 'pilot', created_at: '7', state: 'delivered', text: 'Anvil: message from the pilot: two [c]' },
    { origin: 'pilot', created_at: '8', state: 'pending' },
  ] }, 'waiting_permission')
  assert.deepEqual(r.map((x) => [x.id, x.text, x.waitingOn]), [['a', 'one', 'waiting_permission'], ['c', 'two', '']])
})

test('sessions go orchestrator, its children, the rest, each in server order', () => {
  const s = (id: string, parent = '') => ({ id, parent })
  const out = groupSessions([s('A'), s('O'), s('B', 'X'), s('C', 'O'), s('D', 'O')], 'O').map((x) => x.id)
  assert.deepEqual(out, ['O', 'C', 'D', 'A', 'B'])
  assert.deepEqual(groupSessions([s('A'), s('B', 'O')], undefined).map((x) => x.id), ['A', 'B'])
})

test('the window message is absent only while the window is open', () => {
  assert.equal(needsWindow(true), null)
  assert.match(needsWindow(false)!, /Touch ID window/)
  assert.match(needsWindow(undefined)!, /Touch ID window/)
})

test('the start takes the first repository with an absolute path', () => {
  assert.equal(firstRepo(['rel', '/a/b', '/c']), '/a/b')
  assert.equal(firstRepo([]), undefined)
  assert.equal(firstRepo(['rel']), undefined)
})

test('a blank box sends nothing; the text is trimmed at the ends only', () => {
  assert.equal(sendable('   \n'), null)
  assert.equal(sendable(' a  b '), 'a  b')
})

test('the orchestrator and message entries of the greyed list are gone, the terminal says ST-51', () => {
  assert.equal('orchestrator' in GREYED, false)
  assert.equal(GREYED.messages.story, 'ST-51')
  assert.match(GREYED.messages.what, /terminal/i)
  assert.equal(GREYED.answerText.story, 'ST-50, ST-51 (chat with a session)')
})
import { relayWords, splitCite, suggestions } from './orchestrator.ts'

test('a cite splits at its first @ and needs both parts', () => {
  assert.deepEqual(splitCite('k1@global:employer'), { id: 'k1', scope: 'global:employer' })
  assert.deepEqual(splitCite('k1@a@b'), { id: 'k1', scope: 'a@b' })
  for (const bad of ['k1', '@a', 'k1@']) assert.equal(splitCite(bad), null, bad)
})

test('the relay words are the seven sentences, from server fields only', () => {
  const r = (state: string, waitingOn = '') => relayWords({ project: 'acme', text: 't', push: 'p', state, waitingOn })
  assert.equal(r('pending', 'active'), 'Waiting: the orchestrator is working')
  assert.equal(r('pending', 'waiting_permission'), 'Waiting: it needs your permission (see its request)')
  assert.equal(r('pending', 'not_found'), 'Waiting: the session is not reachable')
  assert.equal(r('pending', 'inactive'), 'Sending')
  assert.equal(r('delivered'), 'Delivered')
  assert.equal(r('failed'), 'Not delivered')
  assert.equal(r('skipped'), 'Not delivered: the session was returned')
})

test('suggestions: two fixed chips, a third once a project has an orchestrator', () => {
  assert.deepEqual(suggestions([]), ['What should I do first?', 'Can I deploy today?'])
  assert.equal(suggestions(['search-api', 'docs'])[2], 'Tell the search-api orchestrator: ')
})

test('a thread row carries its cites and relay', () => {
  const d = { messages: [{ id: 'm-1', from: 'orchestrator', at: '5', text: 'ok', cites: ['k@acme'], relay_project: 'acme', relay_text: 'go', relay_push: '', relay_state: '', relay_waiting_on: '' }] }
  const [m] = toThread(d)
  assert.deepEqual(m.cites, ['k@acme'])
  assert.deepEqual(m.relay, { project: 'acme', text: 'go', push: '', state: '', waitingOn: '' })
  assert.equal(toThread({ messages: [{ id: 'm-2', from: 'pilot', at: '6' }] })[0].relay, undefined)
})

test('My agent is no longer a greyed stub', () => {
  assert.equal('overview' in GREYED, false)
})

import { settleTime } from './work.ts'
import { RESEND_WARNING, resolvedLine, resolveInput, toUnsettled } from './orchestrator.ts'
import { NOTHING_SENT } from './progress.ts'

test('only unconfirmed pushes are to settle, whoever sent them, oldest first', () => {
  const p = (id: string, state: string, origin: string, at: string, text: string) => ({ id, state, origin, created_at: '1', unconfirmed_at: at, text })
  assert.deepEqual(toUnsettled({ pushes: [
    p('b', 'unconfirmed', 'gesture:g1', '30', 'Anvil: answered'), p('x', 'pending', 'pilot', '', 'later'), p('y', 'failed', 'pilot', '', 'no'),
    p('a', 'unconfirmed', 'pilot', '20', 'Anvil: message from the pilot: go on [a]'), p('c', 'unconfirmed', 'session:s-2', '40', 'ping'), p('', 'unconfirmed', 'pilot', '50', 'no id'),
  ] }), [
    { id: 'a', at: 20, from: 'You', text: 'go on' },
    { id: 'b', at: 30, from: 'Anvil, for request g1', text: 'Anvil: answered' },
    { id: 'c', at: 40, from: 'Session s-2', text: 'ping' },
  ])
  assert.deepEqual(toUnsettled({}), [])
})

test('settling sends the push and the outcome, nothing else', () => {
  assert.deepEqual([resolveInput('a', 'delivered'), resolveInput('b', 'resend')], [{ id: 'a', outcome: 'delivered' }, { id: 'b', outcome: 'resend' }])
})

test('an uncertain delivery is never said delivered nor lost, and sending again warns of a double', () => {
  const words = deliveryWords({ id: 'a', at: 1, from: 'pilot', text: 't', state: 'unconfirmed', attempts: 1, error: '', waitingOn: '' })
  assert.equal(words, 'Not confirmed: it may have arrived')
  assert.match(RESEND_WARNING, /twice/)
})

test('after settling, the line says what happens next; a refusal keeps its words', () => {
  assert.deepEqual(resolvedLine({ ok: true, data: { id: 'a', state: 'delivered' } }), { ok: true, text: 'Recorded: it arrived. Later messages can go.' })
  assert.deepEqual(resolvedLine({ ok: true, data: { id: 'a', state: 'pending' } }), { ok: true, text: 'Recorded: Anvil will send it again.' })
  assert.deepEqual(resolvedLine({ ok: false, id: 'push_not_unconfirmed', message: 'a is delivered' }), { ok: false, text: 'a is delivered' })
  assert.deepEqual(resolvedLine({ ok: false, id: 'odd', message: '' }), { ok: false, text: 'Refused: odd' })
  assert.deepEqual(resolvedLine(null), { ok: false, text: NOTHING_SENT })
})

test('an uncertain delivery with no served time shows no invented date', () => {
  assert.deepEqual(toUnsettled({ pushes: [{ id: 'a', state: 'unconfirmed', origin: 'pilot', text: 'x' }] })[0].at, 0)
  assert.equal(settleTime(0, 5), '')
  assert.match(settleTime(Date.UTC(2026, 11, 22, 12), Date.UTC(2026, 11, 22, 13)), /^ · \d\d:\d\d$/)
})
