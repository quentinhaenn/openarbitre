import assert from 'node:assert/strict'
import { test } from 'node:test'
import { post, read, setSecret } from './api.ts'
import { isPilotWrite, PILOT_WRITES } from './pilotWrites.ts'

const seen: { url: string; body?: string; header?: string }[] = []
Object.assign(globalThis, {
  fetch: async (url: string, init?: RequestInit) => {
    seen.push({ url, body: init?.body as string | undefined, header: (init?.headers as Record<string, string> | undefined)?.['X-Arbitre-Presence'] })
    return new Response(JSON.stringify({ ok: true, data: {} }))
  },
})
const last = () => seen[seen.length - 1]

test('the_list_is_pinned', () => {
  for (const a of ['agents.settings.get', 'agents.orchestrator.thread', 'agents.session.send', 'agents.settings.tier', 'agents.role.unset', 'diff.review', 'prs.merge', 'plan.blocks.apply']) {
    assert.equal(isPilotWrite(a), true, a)
    assert.ok(PILOT_WRITES.includes(a), a)
  }
  assert.equal(isPilotWrite('plan.add'), false)
  assert.deepEqual([...PILOT_WRITES], [...PILOT_WRITES].sort())
})

test('a_listed_read_goes_through_pilot', async () => {
  setSecret('w1')
  await read('agents.settings.get', { x: 1 })
  assert.deepEqual(last(), { url: '/api/pilot/agents.settings.get', body: '{"input":{"x":1}}', header: 'w1' })
})

test('a_listed_post_goes_through_pilot', async () => {
  setSecret('w1')
  await post('prs.merge', { a: 1 })
  assert.deepEqual(last(), { url: '/api/pilot/prs.merge', body: '{"input":{"a":1}}', header: 'w1' })
})

test('an_unlisted_post_stays_plain', async () => {
  setSecret(null)
  await post('plan.add', { title: 't' })
  assert.deepEqual(last(), { url: '/api/plan.add', body: '{"title":"t"}', header: undefined })
})
