import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pilot, post, read, setOnPresenceLost, setSecret, Unreachable, UNKNOWN_OUTCOME, unknownOutcome } from './api.ts'
import { closeWindow, openWindow, removeAuthenticator } from './presence.ts'

const seen: { url: string; header?: string }[] = []
const buf = new Uint8Array([1, 2, 3]).buffer
Object.defineProperty(globalThis, 'navigator', {
  configurable: true,
  value: { credentials: { get: async () => ({ rawId: buf, response: { clientDataJSON: buf, authenticatorData: buf, signature: buf } }) } },
})
Object.assign(globalThis, {
  fetch: async (url: string, init?: RequestInit) => {
    seen.push({ url, header: (init?.headers as Record<string, string> | undefined)?.['X-Anvil-Presence'] })
    const data = url.endsWith('presence/challenge') ? { challenge: 'AAAA', credentials: [] } : url.endsWith('presence/open') ? { secret: 's-open' } : {}
    return new Response(JSON.stringify({ ok: true, data }))
  },
})
const last = () => seen[seen.length - 1]

test('pilot calls carry the secret header, and so do the others while it is held', async () => {
  setSecret('s3cret')
  await pilot('agents.gesture.done', {})
  assert.equal(last().header, 's3cret')
  await post('plan.add', {})
  assert.equal(last().header, 's3cret')
  setSecret(null)
  await post('plan.add', {})
  assert.equal(last().header, undefined)
})

test('reads_and_posts_carry_the_secret_while_held', async () => {
  setSecret('s3cret')
  await read('plan.list')
  assert.equal(last().header, 's3cret')
  setSecret(null)
  await read('plan.list')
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

test('a pilot call refused for presence asks the page to reopen the window, once per refusal', async () => {
  const real = globalThis.fetch
  let asked = 0
  setOnPresenceLost(() => asked++)
  for (const id of ['presence_secret', 'presence_required', 'setting_invalid']) {
    Object.assign(globalThis, { fetch: async () => new Response(JSON.stringify({ ok: false, error: { id, message: 'm' } })) })
    await pilot('x', {})
  }
  setOnPresenceLost(null)
  Object.assign(globalThis, { fetch: real })
  assert.equal(asked, 2)
})

test('a call that left and got no answer is not said unsent; any other error is not swallowed', () => {
  assert.deepEqual(unknownOutcome(new Unreachable()), { ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME })
  assert.doesNotMatch(UNKNOWN_OUTCOME, /nothing was sent/i)
  assert.throws(() => unknownOutcome(new TypeError('bug')), TypeError)
})
