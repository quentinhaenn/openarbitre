import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pilot } from './api.ts'
import { needsFreshClick, openWindow, toPresence } from './presence.ts'

const seen: { url: string; header?: string }[] = []
let asked = 0
Object.defineProperty(globalThis, 'navigator', {
  configurable: true,
  value: { credentials: { get: async () => { asked++; throw new Error('no Touch ID in a sandbox run') } } },
})
Object.assign(globalThis, {
  fetch: async (url: string, init?: RequestInit) => {
    seen.push({ url, header: (init?.headers as Record<string, string> | undefined)?.['X-Anvil-Presence'] })
    const data = url.endsWith('presence/open-simulated') ? { secret: 's-sim', open: true } : url.endsWith('presence/challenge') ? { challenge: 'AAAA', credentials: [] } : {}
    return new Response(JSON.stringify({ ok: true, data }))
  },
})

test('the presence state says whether the store is a sandbox', () => {
  assert.equal(toPresence({ authenticators: [], sandbox: true })?.sandbox, true)
  assert.equal(toPresence({ authenticators: [] })?.sandbox, false)
})

test('a sandbox page opens its window by the simulated route, no Touch ID, and keeps the secret', async () => {
  seen.length = 0
  asked = 0
  const r = await openWindow(true)
  assert.equal(r.ok, true)
  assert.deepEqual(seen.map((s) => s.url), ['/api/presence/open-simulated'])
  assert.equal(asked, 0)
  await pilot('agents.gesture.done', {})
  assert.equal(seen[seen.length - 1].header, 's-sim')
})

test('a real page never calls the simulated route', async () => {
  seen.length = 0
  const r = await openWindow(false)
  assert.equal(r.ok, false)
  assert.ok(!seen.some((s) => s.url.includes('open-simulated')), JSON.stringify(seen))
  assert.equal(seen[0].url, '/api/presence/challenge')
})

test('a browser refusal a new click can fix is told from a real failure', () => {
  assert.equal(needsFreshClick('Touch ID did not complete: The operation either timed out or was not allowed.'), true)
  assert.equal(needsFreshClick('Touch ID did not complete: NotAllowedError'), true)
  assert.equal(needsFreshClick('The server sent no challenge.'), false)
})

test('a copy carries what taking it over would do; a store at its place carries nothing', () => {
  const adopt = { path: '/s/anvil.db', sessions: 2, approvals: 3 }
  assert.deepEqual(toPresence({ authenticators: [], copy: true, adopt })?.copy, adopt)
  assert.equal(toPresence({ authenticators: [], copy: false })?.copy, undefined)
  assert.equal(toPresence({ authenticators: [] })?.copy, undefined)
})
