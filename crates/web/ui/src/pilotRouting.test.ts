import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { pilotOnlyOf, post, read, setPilotOnly, setSecret } from './api.ts'

const seen: { url: string; body?: string; header?: string }[] = []
Object.assign(globalThis, {
  fetch: async (url: string, init?: RequestInit) => {
    seen.push({ url, body: init?.body as string | undefined, header: (init?.headers as Record<string, string> | undefined)?.['X-Arbitre-Presence'] })
    return new Response(JSON.stringify({ ok: true, data: {} }))
  },
})
const last = () => seen[seen.length - 1]

test('before_the_catalogue_loads_nothing_is_pilot_routed', async () => {
  setPilotOnly(null)
  await post('prs.merge', { a: 1 })
  assert.equal(last().url, '/api/prs.merge')
})

test('a_name_in_the_set_goes_through_pilot', async () => {
  setSecret('w1')
  setPilotOnly(['prs.merge', 'agents.settings.get'])
  await post('prs.merge', { a: 1 })
  assert.deepEqual(last(), { url: '/api/pilot/prs.merge', body: '{"input":{"a":1}}', header: 'w1' })
  await read('agents.settings.get', { x: 1 })
  assert.deepEqual(last(), { url: '/api/pilot/agents.settings.get', body: '{"input":{"x":1}}', header: 'w1' })
})

test('a_name_not_in_the_set_stays_plain', async () => {
  setSecret(null)
  setPilotOnly(['prs.merge'])
  await post('plan.add', { title: 't' })
  assert.deepEqual(last(), { url: '/api/plan.add', body: '{"title":"t"}', header: undefined })
})

test('the_set_is_read_from_the_catalogue_flag', () => {
  assert.deepEqual(pilotOnlyOf({ actions: [{ name: 'a.b', pilot_only: true }, { name: 'c.d', pilot_only: false }, { name: 'e.f' }, { pilot_only: true }] }), ['a.b'])
})

test('the_pilot_only_fixture_files_are_routed', () => {
  const dir = new URL('../../../cli/tests/pilot_only/', import.meta.url)
  const names = readdirSync(dir).filter((f) => f.endsWith('.txt')).flatMap((f) =>
    readFileSync(new URL(f, dir), 'utf8').split('\n').map((l) => l.replace(/#.*/, '').trim()).filter(Boolean))
  const set = pilotOnlyOf({ actions: names.map((name) => ({ name, pilot_only: true })) })
  for (const n of ['agents.gesture.grant', 'inbox.accept', 'arbitre.kg.question.answer', 'prs.merge']) assert.ok(set.includes(n), n)
})
