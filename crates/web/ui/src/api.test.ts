import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createServer, type ServerResponse } from 'node:http'
import type { AddressInfo } from 'node:net'
import { changes, isUnknown, pilot, post, read, sent, setOnPresenceLost, setSecret, Unreachable, UNKNOWN_OUTCOME, unknownOutcome, waitOf } from './api.ts'
import { closeWindow, openWindow, removeAuthenticator } from './presence.ts'

const realFetch = globalThis.fetch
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

// --- ST-214: the three outcomes, over a real connection ---------------------------------------------------------
const UNKNOWN = { ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME }

/** Runs `f` with `fetch` sent to a server that answers with `reply`; gives the number of requests received. Waits last 1/1000 of their time. */
async function served(reply: (res: ServerResponse) => void, f: () => Promise<void>): Promise<{ n: number; waits: number[] }> {
  const saw = { n: 0, waits: [] as number[] }
  const server = createServer((req, res) => (saw.n++, req.resume(), reply(res)))
  await new Promise<void>((r) => server.listen(0, '127.0.0.1', r))
  const [stub, timeout] = [globalThis.fetch, AbortSignal.timeout]
  const real = realFetch
  Object.assign(globalThis, { fetch: (u: string, i?: RequestInit) => real(`http://127.0.0.1:${(server.address() as AddressInfo).port}${u}`, i) })
  AbortSignal.timeout = (ms) => (saw.waits.push(ms), timeout.call(AbortSignal, ms / 1000))
  try {
    await f()
  } finally {
    Object.assign(globalThis, { fetch: stub })
    AbortSignal.timeout = timeout
    server.closeAllConnections()
    await new Promise((r) => server.close(r))
  }
  return saw
}
const cut = (res: ServerResponse) => (res.writeHead(200, { 'Content-Length': 100 }), res.write('{', () => res.destroy()))
const text = (s: string, code = 200) => (res: ServerResponse) => (res.writeHead(code), res.end(s))

test('RG-17 an answer cut, cut short or in plain text is unknown, and is asked once', async () => {
  for (const reply of [cut, text('{"ok":true,"da'), text('not found', 404), text('{}')]) {
    const saw = await served(reply, async () => assert.deepEqual(await sent(pilot('agents.gesture.done', { input: {} })), UNKNOWN))
    assert.equal(saw.n, 1)
  }
})

test('RG-02 a refusal or a success of the server is given as it is', async () => {
  await served(text('{"ok":false,"error":{"id":"rev_stale","message":"moved","data":{"rev":4}}}', 409), async () =>
    assert.deepEqual(await sent(pilot('agents.chantier.decide', {})), { ok: false, id: 'rev_stale', message: 'moved', data: { rev: 4 } }))
  await served(text('{"ok":true,"data":{"already":true}}'), async () => assert.deepEqual(await sent(post('plan.add')), { ok: true, data: { already: true } }))
})

test('RG-23 a server that never answers ends as unknown at the limit, asked once', async () => {
  for (const silent of [() => undefined, (res: ServerResponse) => (res.writeHead(200, { 'Content-Length': 100 }), res.write('{'))]) {
    const saw = await served(silent, async () => assert.deepEqual(await sent(post('plan.add')), UNKNOWN))
    assert.deepEqual(saw, { n: 1, waits: [120_000] })
  }
})

test('RG-23 every request has a limit, longer for tests to run or a person to sign in', async () => {
  assert.equal(waitOf('/api/pilot/law.verify'), 600_000)
  assert.equal(waitOf('/api/pilot/anvil.calendar.connect'), 600_000)
  assert.equal(waitOf('/api/diff.summarize'), 600_000)
  assert.equal(waitOf('/api/diff.report'), 600_000)
  assert.equal(waitOf('/api/diff.summary?input=%7B%7D'), 120_000)
  assert.equal(waitOf('/api/pilot/anvil.calendar.connection'), 120_000)
  assert.equal(waitOf('/api/plan.list?input=%7B%22q%22%3A%22/law.verify%22%7D'), 120_000)
  const saw = await served(() => undefined, async () => {
    await assert.rejects(read('plan.list'), Unreachable)
    assert.equal(await changes(0), null, 'a quiet store is not a dead service: ask again')
    await assert.rejects(openWindow(), Unreachable)
  })
  assert.deepEqual(saw.waits, [120_000, 120_000, 120_000])
})

test('RG-23 a wait for a change that is cut or dropped by the page is not a quiet store', async () => {
  await served(cut, async () => { await assert.rejects(changes(0), Unreachable) })
  await served(() => undefined, async () => { await assert.rejects(changes(0, AbortSignal.abort()), Unreachable) })
})

test('RG-13 a read is never an unknown outcome', async () => {
  await served(cut, async () => { await assert.rejects(read('plan.list'), Unreachable) })
  await served(text('nope'), async () => { const r = await read('plan.list'); assert.equal(!r.ok && r.id, 'unexpected') })
})

test('sent lets a mistake of the page through', async () => {
  await assert.rejects(sent(Promise.reject(new TypeError('bug'))), TypeError)
})

test('only the missing answer is unknown', () => {
  assert.equal(isUnknown(unknownOutcome(new Unreachable())), true)
  assert.equal(isUnknown({ ok: false, id: 'rev_stale', message: '' }), false)
  assert.equal(isUnknown({ ok: true, data: {} }), false)
  assert.equal(isUnknown(null), false)
})

test('RG-24 reads that never answer leave a connection for an action, and a waiting read has the same limit', async () => {
  const [stub, timeout] = [globalThis.fetch, AbortSignal.timeout]
  const left: { url: string; answer: () => void }[] = []
  const limits: AbortController[] = []
  AbortSignal.timeout = () => { const c = new AbortController(); limits.push(c); return c.signal }
  globalThis.fetch = ((url: string, init: RequestInit) => new Promise((ok, no) => {
    left.push({ url: url.split('?')[0], answer: () => ok(new Response('{"ok":true,"data":{"generation":2}}')) })
    init.signal?.addEventListener('abort', () => no(new Error('aborted')))
  })) as typeof fetch
  const turn = () => new Promise((r) => setTimeout(r, 0))
  const urls = () => left.map((x) => x.url)
  try {
    const reads = [1, 2, 3, 4, 5, 6].map((n) => read(`a.r${n}`))
    const change = changes(1)
    const terminal = post('terminal/poll')
    const write = post('a.write')
    await turn()
    assert.deepEqual(urls(), ['/api/a.r1', '/api/a.r2', '/api/a.r3', '/api/changes', '/api/terminal/poll', '/api/a.write'], "Chrome's six connections: the action has the last one")
    left[5].answer()
    assert.equal((await write).ok, true)
    limits[3].abort() // the fourth read reaches its limit while it waits
    await assert.rejects(reads[3], Unreachable)
    left[0].answer()
    limits[1].abort()
    assert.equal((await reads[0]).ok, true)
    await assert.rejects(reads[1], Unreachable)
    await turn()
    assert.deepEqual(urls().slice(6), ['/api/a.r5', '/api/a.r6'], 'an answer or a limit lets the next one go, in order')
    left.forEach((x) => x.answer())
    await Promise.all([reads[2], reads[4], reads[5], change, terminal])
    const again = [1, 2, 3, 4].map((n) => read(`b.r${n}`))
    await turn()
    assert.equal(left.length, 11, 'every place is free again')
    left.forEach((x) => x.answer())
    await turn()
    left.forEach((x) => x.answer())
    await Promise.all(again)
  } finally {
    ;[globalThis.fetch, AbortSignal.timeout] = [stub, timeout]
  }
})
