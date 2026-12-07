import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pilot, post, setSecret } from './api.ts'
import { closeWindow, openWindow, removeAuthenticator } from './presence.ts'

const seen: { url: string; header?: string }[] = []
const buf = new Uint8Array([1, 2, 3]).buffer
Object.defineProperty(globalThis, 'navigator', {
  configurable: true,
  value: { credentials: { get: async () => ({ rawId: buf, response: { clientDataJSON: buf, authenticatorData: buf, signature: buf } }) } },
})
Object.assign(globalThis, {
  fetch: async (url: string, init?: RequestInit) => {
    seen.push({ url, header: (init?.headers as Record<string, string>)['X-Arbitre-Presence'] })
    const data = url.endsWith('presence/challenge') ? { challenge: 'AAAA', credentials: [] } : url.endsWith('presence/open') ? { secret: 's-open' } : {}
    return new Response(JSON.stringify({ ok: true, data }))
  },
})
const last = () => seen[seen.length - 1]

test('pilot calls carry the secret header, other calls never do', async () => {
  setSecret('s3cret')
  await pilot('agents.gesture.done', {})
  assert.equal(last().header, 's3cret')
  await post('presence/close')
  assert.equal(last().header, undefined)
})

test('remove carries the secret when one is held', async () => {
  setSecret('s3cret')
  await removeAuthenticator('a1')
  assert.equal(last().url, '/api/presence/remove')
  assert.equal(last().header, 's3cret')
})

test('openWindow keeps the secret of the reply, closeWindow drops it', async () => {
  setSecret(null)
  await pilot('agents.gesture.done', {})
  assert.equal(last().header, undefined)
  assert.equal((await openWindow()).ok, true)
  await pilot('agents.gesture.done', {})
  assert.equal(last().header, 's-open')
  await closeWindow()
  await pilot('agents.gesture.done', {})
  assert.equal(last().header, undefined)
})
