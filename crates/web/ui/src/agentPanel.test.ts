import assert from 'node:assert/strict'
import { test } from 'node:test'
import { ROLES } from './agentSettings.ts'
import { DEFAULT_ROLE, composeMessage, launchInput, launchState, mergeThread, referenceLine, resolveTarget } from './agentPanel.ts'
import type { Session } from './model.ts'
import { MY_AGENT, type Orchestrator, type ThreadRow } from './orchestrator.ts'

const orch = (project: string, session: string): Orchestrator => ({ project, session, state: 'inactive', doing: '', pending: 0, alert: '', gap: false })
const orchs = new Map([[MY_AGENT, orch(MY_AGENT, 's-my')], ['acme', orch('acme', 's-acme')]])
const sess = (id: string, chantier: string, state: string, orchestrates = ''): Session => ({ id, role: 'coder', state, tool: 't', chantier, branch: 'b', copy: '/c', alert: '', watched: [], parent: '', orchestrates })
const row = (id: string, at: number): ThreadRow => ({ id, at, from: 'pilot', text: id, state: '', attempts: 0, error: '', waitingOn: '' })

test('target_global_is_my_agent', () => {
  assert.deepEqual(resolveTarget({ project: null, story: null }, orchs, []), { kind: 'my-agent', label: 'My agent', thread: 'my:agent', session: 's-my' })
})

test('target_project_is_its_orchestrator', () => {
  assert.deepEqual(resolveTarget({ project: 'acme', story: null }, orchs, []), { kind: 'orchestrator', label: 'acme orchestrator', thread: 'acme', session: 's-acme' })
})

test('target_story_with_live_session_is_that_session', () => {
  const sessions = [sess('old', 'ST-9', 'stopped'), sess('gone', 'ST-9', 'not_found'), sess('o', 'ST-9', 'active', 'acme'), sess('live', 'st-9', 'active')]
  assert.deepEqual(resolveTarget({ project: 'acme', story: { id: 'ST-9', project: 'acme' } }, orchs, sessions), { kind: 'story', label: 'Story ST-9', story: 'ST-9', session: 'live' })
})

test('target_story_without_session_discusses_with_the_project_orchestrator', () => {
  const t = resolveTarget({ project: null, story: { id: 'ST-9', project: 'acme' } }, orchs, [sess('old', 'ST-9', 'stopped'), sess('other', 'ST-8', 'active')])
  assert.deepEqual(t, { kind: 'story-discuss', label: 'Story ST-9 (no session)', story: 'ST-9', thread: 'acme', session: 's-acme', launch: true })
})

test('target_without_orchestrator_has_no_session', () => {
  const p = resolveTarget({ project: 'nope', story: null }, orchs, [])
  assert.deepEqual(p, { kind: 'orchestrator', label: 'nope orchestrator', thread: 'nope', session: undefined })
  const g = resolveTarget({ project: null, story: null }, new Map(), [])
  assert.deepEqual(g, { kind: 'my-agent', label: 'My agent', thread: 'my:agent', session: undefined })
})

test('reference_per_view', () => {
  assert.equal(referenceLine('knowledge', { node: 'D1' }), '[ref: knowledge node=D1]')
  assert.equal(referenceLine('knowledge', {}), '[ref: knowledge]')
  assert.equal(referenceLine('review', { pr: { locator: 'o/r#7', head: 'abc', decision: 'd1' } }), '[ref: review pr=o/r#7 head=abc decision=d1]')
  assert.equal(referenceLine('review', { pr: { locator: 'o/r#7' } }), '[ref: review pr=o/r#7]')
  assert.equal(referenceLine('roadmap', { story: { id: 'ST-1', project: 'acme', phase: '5_plan' } }), '[ref: roadmap story=ST-1 phase=5_plan]')
  assert.equal(referenceLine('roadmap', { story: { id: 'ST-1', project: 'acme' } }), '[ref: roadmap story=ST-1]')
  assert.equal(referenceLine('cockpit', {}), '[ref: cockpit]')
})

test('reference_ignores_a_selection_of_another_view', () => {
  assert.equal(referenceLine('review', { node: 'D1', story: { id: 'ST-1', project: 'a' } }), '[ref: review]')
  assert.equal(referenceLine('agenda', { pr: { locator: 'o/r#7' } }), '[ref: agenda]')
})

test('compose_trims_and_prefixes_the_reference', () => {
  assert.deepEqual(composeMessage('[ref: review]', '  hello \n'), { ok: true, text: '[ref: review]\nhello' })
})

test('compose_refuses_blank', () => {
  assert.deepEqual(composeMessage('[ref: review]', ' \n '), { ok: false, reason: 'empty' })
})

test('compose_allows_exactly_1000_characters_and_refuses_1001', () => {
  const ref = '[ref: x]' // 8 chars + newline
  assert.equal(composeMessage(ref, 'a'.repeat(991)).ok, true)
  assert.deepEqual(composeMessage(ref, 'a'.repeat(992)), { ok: false, reason: 'too_long', over: 1 })
})

test('compose_counts_characters_not_bytes', () => {
  assert.equal(composeMessage('[ref: x]', 'é'.repeat(991)).ok, true)
})

test('merge_orders_dedupes_and_caps_200', () => {
  assert.deepEqual(mergeThread([row('b', 2), row('a', 1)], [row('b', 2), row('c', 3)]).map((r) => r.id), ['a', 'b', 'c'])
  const many = Array.from({ length: 250 }, (_, i) => row(`m${String(i).padStart(3, '0')}`, i))
  const kept = mergeThread(many)
  assert.equal(kept.length, 200)
  assert.equal(kept[0].id, 'm050')
  assert.equal(kept[199].id, 'm249')
})

test('merge_breaks_ties_by_id', () => {
  assert.deepEqual(mergeThread([row('z', 1), row('y', 1)]).map((r) => r.id), ['y', 'z'])
})

test('launch_state_from_the_result', () => {
  assert.deepEqual(launchState(null), { state: 'idle', text: 'Nothing was sent: the Touch ID window is closed or another action is running.' })
  assert.deepEqual(launchState({ ok: true, data: { result: 'started' } }), { state: 'launched', text: 'Launched.' })
  assert.deepEqual(launchState({ ok: false, id: 'story_blocked', message: 'ST-9 is after unfinished ST-8' }), { state: 'blocked', text: 'ST-9 is after unfinished ST-8' })
  assert.deepEqual(launchState({ ok: false, id: 'role_unknown', message: 'no such role' }), { state: 'failed', text: 'no such role' })
})

test('launch_input_lowercases_the_story', () => {
  assert.deepEqual(launchInput('ST-9', '/r', 'coder'), { chantier: 'st-9', repo: '/r', role: 'coder' })
})

test('default_launch_role_is_an_engine_role', () => {
  assert.equal(DEFAULT_ROLE, 'codeur')
  assert.ok((ROLES as readonly string[]).includes(DEFAULT_ROLE))
})
