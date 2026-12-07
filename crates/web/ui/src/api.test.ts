import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pilot, post, setSecret } from './api.ts'

const seen: Record<string, string>[] = []
const trap = { setItem: () => assert.fail('the secret must not be persisted'), getItem: () => null }
Object.assign(globalThis, {
  localStorage: trap,
  sessionStorage: trap,
  fetch: async (_u: string, init?: RequestInit) => {
    seen.push({ ...(init?.headers as Record<string, string>) })
    return new Response('{"ok":true,"data":{}}')
  },
})

test('pilot calls carry the secret header, other calls never do', async () => {
  setSecret('s3cret')
  await pilot('agents.gesture.done', {})
  await post('presence/close')
  assert.equal(seen[0]['X-Arbitre-Presence'], 's3cret')
  assert.equal(seen[1]['X-Arbitre-Presence'], undefined)
})

test('without a secret (page reloaded, window closed) no header is sent', async () => {
  setSecret(null)
  await pilot('agents.gesture.done', {})
  assert.equal(seen[2]['X-Arbitre-Presence'], undefined)
})
