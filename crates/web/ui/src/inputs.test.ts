import assert from 'node:assert/strict'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { test } from 'node:test'
import { callOf, observe, post } from './api.ts'
import { CASES } from './inputs.cases.ts'
import { dumpPairs, scanActions } from './inputs.ts'

const FIXTURE = new URL('../ui-inputs.json', import.meta.url)
const LEDGER = new URL('./inputs.uncovered.json', import.meta.url)

test('read_call_is_parsed', () => {
  assert.deepEqual(callOf('/api/plan.list?input=%7B%22x%22%3A1%7D'), { action: 'plan.list', input: { x: 1 }, route: 'read' })
})

test('pilot_call_input_is_the_body_input', () => {
  assert.deepEqual(callOf('/api/pilot/agents.gesture.done', { method: 'POST', body: '{"input":{"id":"c1"},"seen":{"fingerprint":"f"}}' }), { action: 'agents.gesture.done', input: { id: 'c1' }, route: 'pilot' })
})

test('post_call_input_is_the_body', () => {
  assert.deepEqual(callOf('/api/plan.capacity.set', { method: 'POST', body: '{"minutes":90}' }), { action: 'plan.capacity.set', input: { minutes: 90 }, route: 'post' })
})

test('a_pilot_body_without_input_is_recorded_as_null_input', () => {
  assert.equal(callOf('/api/pilot/x.y', { method: 'POST', body: '{}' })?.input, null)
})

test('non_action_urls_are_not_calls', () => {
  for (const u of ['/api/presence/close', '/api/terminal/t1/in', '/api/changes?since=3']) assert.equal(callOf(u, { method: 'POST', body: '{}' }), null, u)
})

test('the_observer_sees_the_call_and_can_be_removed', async () => {
  Object.assign(globalThis, { fetch: async () => new Response(JSON.stringify({ ok: true, data: {} })) })
  const got: string[] = []
  observe((c) => got.push(c.action))
  await post('plan.add', { title: 't' })
  observe(null)
  await post('plan.add', { title: 't' })
  assert.deepEqual(got, ['plan.add'])
})

test('dump_dedupes_and_sorts', () => {
  const d = dumpPairs([{ action: 'b', input: { z: 1, a: 2 } }, { action: 'a', input: {} }, { action: 'b', input: { a: 2, z: 1 } }])
  assert.equal(d, '[{"action":"a","input":{}},{"action":"b","input":{"a":2,"z":1}}]\n')
})

test('fixture_is_current', () => {
  const now = dumpPairs(CASES)
  if (process.env.UPDATE_UI_INPUTS) writeFileSync(FIXTURE, now)
  assert.equal(now, readFileSync(FIXTURE, 'utf8'))
})

test('a_changed_input_changes_the_dump', () => {
  const wrong = CASES.map((c) => (c.action === 'plan.capacity.set' ? { ...c, input: { minutes: '510' } } : c))
  assert.notEqual(dumpPairs(wrong), dumpPairs(CASES))
  assert.ok(dumpPairs(CASES).includes('"plan.capacity.set","input":{"minutes":510}'))
})

test('scanner_finds_literal_actions', () => {
  assert.deepEqual(scanActions("read('plan.list', {})\npost('plan.add', x)\nuseRead('arbitre.memory.search', y)\npost(`terminal/${id}/in`, z)\nread('actions')"), ['arbitre.memory.search', 'plan.add', 'plan.list'])
})

const ledger: { action: string; why: string }[] = (() => {
  try {
    return JSON.parse(readFileSync(LEDGER, 'utf8'))
  } catch {
    return []
  }
})()

test('a_ledgered_action_that_is_dumped_is_stale', () => {
  const dumped = new Set(CASES.map((c) => c.action))
  assert.deepEqual(ledger.filter((l) => dumped.has(l.action)), [])
})

test('the_ledger_has_a_reason_each', () => {
  assert.ok(ledger.length > 0)
  for (const l of ledger) assert.ok(l.why.trim().length > 0, l.action)
})

test('every_literal_action_is_dumped_or_ledgered', () => {
  const dir = new URL('./', import.meta.url)
  const walk = (u: URL): string[] =>
    readdirSync(u, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(new URL(`${e.name}/`, u)) : /\.tsx?$/.test(e.name) && !/\.(test|cases)\.ts$/.test(e.name) ? [readFileSync(new URL(e.name, u), 'utf8')] : []))
  const found = scanActions(walk(dir).join('\n'))
  const known = new Set([...CASES.map((c) => c.action), ...ledger.map((l) => l.action)])
  assert.deepEqual(found.filter((a) => !known.has(a)), [])
})
