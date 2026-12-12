import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pinsOf, tierInput, tiersOf, unsetInput } from './agentSettings.ts'
import { githubBinding, googleBinding, type EnvRow } from './environments.ts'
import { unblocked, type Row } from './onboarding.ts'
import { removeInput } from './projects.ts'
import { canReplay, nodeInput, plan, replayCalls, setupLine, type SetupRepo } from './setup.ts'

const ok = (data: object) => ({ ok: true as const, data: data as Record<string, unknown> })

test('tiers_are_read_one_to_three_in_order_and_a_failed_read_is_null', () => {
  assert.deepEqual(tiersOf(ok({ tiers: [{ tier: 3, model: 'opus', effort: 'medium' }, { tier: 1, model: 'haiku', effort: 'medium' }, { tier: 2, model: 'sonnet', effort: 'high' }, { tier: 4, model: 'x', effort: 'low' }] })), [{ tier: 1, model: 'haiku', effort: 'medium' }, { tier: 2, model: 'sonnet', effort: 'high' }, { tier: 3, model: 'opus', effort: 'medium' }])
  assert.equal(tiersOf({ ok: false, id: 'pilot_only', message: 'x' }), null)
  assert.equal(tiersOf(null), null)
  assert.deepEqual(tiersOf(ok({})), [])
})

test('a_tier_input_is_checked_like_the_engine', () => {
  assert.deepEqual(tierInput({ tier: 2, model: ' opus ', effort: 'high' }), { tier: 2, model: 'opus', effort: 'high' })
  assert.deepEqual(tierInput({ tier: 3, model: 'claude-opus-4[1m]', effort: 'max' }), { tier: 3, model: 'claude-opus-4[1m]', effort: 'max' })
  assert.equal(tierInput({ tier: 0, model: 'opus', effort: 'low' }), null)
  assert.equal(tierInput({ tier: 4, model: 'opus', effort: 'low' }), null)
  assert.equal(tierInput({ tier: 1, model: '-x', effort: 'low' }), null)
  assert.equal(tierInput({ tier: 1, model: '', effort: 'low' }), null)
  assert.equal(tierInput({ tier: 1, model: 'opus', effort: 'max2' }), null)
  assert.equal(tierInput({ tier: 1, model: 'opus', effort: '' }), null)
})

test('role_pins_keep_the_server_order_and_flag_an_unreadable_one', () => {
  assert.deepEqual(pinsOf(ok({ roles: [{ role: 'codeur', model: 'haiku', effort: 'low', set_at: 1 }, { role: 'reviewer', problem: 'invalid' }] })), [{ role: 'codeur', model: 'haiku', effort: 'low', unreadable: false }, { role: 'reviewer', model: '', effort: '', unreadable: true }])
  assert.deepEqual(pinsOf(ok({ roles: [] })), [])
  assert.equal(pinsOf(null), null)
  assert.deepEqual(unsetInput('codeur'), { role: 'codeur' })
})

const row = (extra: Partial<EnvRow> = {}): EnvRow => ({ environment: 'employer', calendars: [], connected: false, ...extra })

test('github_connects_only_while_unbound_and_idle', () => {
  assert.deepEqual(githubBinding(undefined, false), { state: 'unbound', label: 'Not connected.', connect: true, disconnect: false })
  assert.equal(githubBinding(undefined, true).connect, false)
  assert.deepEqual(githubBinding('me', false), { state: 'bound', label: 'Signed in as me.', connect: false, disconnect: false })
})

test('google_states_bound_stale_unbound', () => {
  assert.deepEqual(googleBinding(row({ account: 'a@x.io', connected: true }), false), { state: 'bound', label: 'a@x.io.', connect: false, disconnect: true })
  assert.deepEqual(googleBinding(row({ account: 'a@x.io', connected: false, implicit: true }), false), { state: 'stale', label: 'a@x.io, bound to employer by default, not connected on this device.', connect: true, disconnect: true })
  assert.deepEqual(googleBinding(row(), false), { state: 'unbound', label: 'Not connected.', connect: true, disconnect: false })
  assert.equal(googleBinding(row(), true).connect, false)
  assert.equal(googleBinding(row({ account: 'a@x.io' }), true).connect, false)
})

const R = (state: Row['state']): Row => ({ id: state, label: state, state, detail: '', fix: '' })

test('get_started_is_unblocked_when_no_row_is_to_do', () => {
  assert.equal(unblocked([R('done'), R('done')]), true)
  assert.equal(unblocked([R('done'), R('unknown')]), true)
  assert.equal(unblocked([R('done'), R('todo')]), false)
  assert.equal(unblocked([]), true)
})

const repo = (extra: Partial<SetupRepo> = {}): SetupRepo => ({ repo: '/r', name: 'rr', key: 'k', trusted: true, state: 'ended', summary: '', items: [], dropped: [], ...extra })

test('the_setup_state_is_readable', () => {
  assert.equal(setupLine(repo({ state: 'none' })), 'Setup not started')
  assert.equal(setupLine(repo({ state: 'running' })), 'Setup running')
  assert.equal(setupLine(repo({ state: 'ended', summary: '3 proposals' })), '3 proposals')
  assert.equal(setupLine(repo({ state: 'ended' })), 'Setup ended')
  assert.equal(setupLine(repo({ state: 'none', trusted: false })), 'Not trusted. Setup not started')
})

test('replay_needs_an_ended_setup_on_a_trusted_repository', () => {
  assert.equal(canReplay(repo()), true)
  assert.equal(canReplay(repo({ state: 'running' })), false)
  assert.equal(canReplay(repo({ state: 'none' })), false)
  assert.equal(canReplay(repo({ trusted: false })), false)
})

test('replay_trusts_when_missing_then_starts_and_does_nothing_while_running', () => {
  assert.deepEqual(replayCalls('p', repo()).map((c) => c.action), ['agents.setup.start'])
  assert.deepEqual(replayCalls('p', repo({ trusted: false })).map((c) => c.action), ['agents.trust.set', 'agents.setup.start'])
  assert.deepEqual(replayCalls('p', repo({ state: 'running' })), [])
  assert.deepEqual(replayCalls('p', repo())[0].input, { project: 'p', repo: '/r' })
})

test('a_setup_knowledge_item_becomes_a_v2_node', () => {
  assert.deepEqual(nodeInput('p', 'rr', 'trap', 'never retry', ['a.rs']), { class: 'finding', statement: 'never retry', polarity: 'negative', project: 'p', links: ['concerns:file:rr:a.rs'] })
  assert.deepEqual(nodeInput('p', 'rr', 'finding', 'it is slow', ['a.rs', 'b.rs']), { class: 'finding', statement: 'it is slow', polarity: 'positive', project: 'p', links: ['concerns:file:rr:a.rs', 'concerns:file:rr:b.rs'] })
  assert.deepEqual(nodeInput('p', 'rr', 'decision', 'use x', []), { class: 'decision', statement: 'use x', project: 'p' })
  assert.deepEqual(nodeInput('p', 'rr', 'convention', 'name it', ['a.rs']), { class: 'convention', statement: 'name it', project: 'p', links: ['applies_to:file:rr:a.rs'] })
  assert.deepEqual(nodeInput('p', 'rr', 'file/component', 'the api lives here', ['a.rs']), { class: 'finding', statement: 'the api lives here', polarity: 'positive', project: 'p', links: ['concerns:file:rr:a.rs'] })
  assert.equal(nodeInput('p', 'rr', 'trap', 'no files', []).class, 'hypothesis')
})

test('the_setup_plan_writes_knowledge_through_node_add', () => {
  const r = repo({ items: [{ id: 'k1', kind: 'knowledge', cls: 'trap', text: 'a trap', files: ['a.rs'], state: 'pending', name: '', milestone: '', stories: [], exists: false }] })
  const calls = plan('p', r, r.items, new Set(['k1']), {})
  assert.equal(calls[0].action, 'anvil.kg.node.add')
  assert.deepEqual(calls[0].input, { class: 'finding', statement: 'a trap', polarity: 'negative', project: 'p', links: ['concerns:file:rr:a.rs'] })
})

test('removing_a_project_sends_its_trimmed_name', () => {
  assert.deepEqual(removeInput(' acme '), { name: 'acme' })
  assert.equal(removeInput('  '), null)
})
