// ST-230. Run after the UI build: nothing in the top bar covers anything else, in its busiest states, against a stubbed service.
import assert from 'node:assert/strict'
import { existsSync, mkdirSync, mkdtempSync, readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import { cleanup, connect, findChrome, launchChrome, openPage } from './check.mjs'

const DIST = normalize(fileURLToPath(new URL('../../dist/', import.meta.url)))
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.png': 'image/png' }
const WIDTHS = [768, 800, 899, 900, 1024, 1180, 1260, 1261, 1279, 1280, 1365, 1366, 1440, 1441, 1512, 1599, 1600, 1728, 1920]
const out = process.argv[2] ?? mkdtempSync(join(tmpdir(), 'anvil-bar-'))
mkdirSync(out, { recursive: true })

let S = {}
const gauge = (pct, hours) => ({ kind: 'value', pct: String(pct), resets_at: Date.now() + 3600_000 * hours, read_at: Date.now() })
const subs = [{ text: 'a', done: true }, { text: 'b', done: false }]
const request = { id: 'g1', title: 'Deploy it', form: 'authorize', state: 'waiting', status: 'active', playable: true, verified: true, critical: true, fingerprint: 'f', modified_at: 1, command: 'deploy.sh', scope: 'merge', blockers: [], subs }
const prs = (many) => Array.from({ length: many ? 28 : 3 }, (_, i) => i + 1).map((n) => ({ locator: `me/anvil#${n}`, title: `T${n}`, author: 'me', url: '', draft: false, state: 'open', review_requested: many || n === 1, updated_at: 1 }))
const NAMES = ['agents.limits.show', 'agents.gesture.list', 'agents.gesture.show', 'agents.result.list', 'anvil.project.list', 'anvil.module.list', 'inbox.item.list', 'inbox.item.add', 'prs.list', 'prs.account.list']
const answer = (a) => ({
  actions: { actions: NAMES.map((name) => ({ name, pilot_only: false })) },
  'anvil.module.list': { modules: ['agents', 'inbox', 'anvil', 'prs'].map((id) => ({ id, enabled: true })) },
  presence: { open: S.open, remaining_s: 800, minutes: 15, sandbox: true, authenticators: [{ id: 'a', label: 'x' }], ...(S.open ? {} : { reason_closed: 'screen_locked' }) },
  'presence/open-simulated': { secret: 's' },
  'agents.limits.show': { gauges: S.noPct ? { five_hour: { kind: 'reset' }, seven_day: { kind: 'reset' } } : { five_hour: gauge(92, 2), seven_day: gauge(81, 72) }, alerts: [], mode: S.mode },
  'agents.gesture.list': { gestures: S.pin ? Array.from({ length: S.many ? 14 : 1 }, (_, i) => ({ ...request, id: `g${i + 1}` })) : [] },
  'agents.gesture.show': request,
  'agents.result.list': { results: Array.from({ length: S.many ? 14 : 1 }, (_, i) => ({ project: 'p', key: `r${i}`, what: 'w', state: 'ready', rev: 1 })), unreadable: [] },
  'anvil.project.list': { projects: [{ name: 'a-long-project-name', environment: 'personal', repos: ['/r/anvil'] }] },
  'prs.account.list': { accounts: [{ environment: 'personal', login: 'me' }] },
  'prs.list': { environment: 'personal', viewer: 'me', truncated: false, fetched_at: 1, snapshot_version: 1, status: 'ok', prs: prs(S.many) },
})[a]

const server = createServer((q, r) => {
  const { pathname } = new URL(q.url, 'http://x')
  if (pathname.startsWith('/api/')) {
    if (S.down) return r.destroy()
    if (pathname === '/api/changes') return void setTimeout(() => (S.down ? r.destroy() : r.writeHead(204).end()), 300)
    const data = answer(pathname.slice(5))
    r.writeHead(200, { 'Content-Type': 'application/json' })
    return r.end(JSON.stringify(data ? { ok: true, data } : { ok: false, error: { id: 'unknown_action', message: 'x' } }))
  }
  const f = normalize(join(DIST, pathname === '/' ? 'index.html' : pathname))
  const ok = f.startsWith(DIST) && existsSync(f)
  r.writeHead(ok ? 200 : 404, { 'Content-Type': TYPES[extname(f)] ?? 'application/octet-stream' })
  r.end(ok ? readFileSync(f) : '')
})
await new Promise((r) => server.listen(0, '127.0.0.1', r))

/** Controls and chips of the bar that leave the window or overlap the next one. */
const clashes = () => {
  const box = [...document.querySelectorAll('nav[aria-label=Places] > a, nav[aria-label=Places] > div > button, [data-shell-col] > header > *')]
    .concat([...document.querySelectorAll('[data-status-line] > span, [data-status-line] > div > *, [data-status-line] > button')])
    .filter((e) => e.getClientRects().length && !e.matches('[aria-label="Where you are"]'))
    .map((e) => ({ name: (e.getAttribute('aria-label') || e.textContent).trim().slice(0, 30), r: e.getBoundingClientRect() }))
    .sort((a, b) => a.r.top > 60 !== b.r.top > 60 ? a.r.top - b.r.top : a.r.left - b.r.left)
  return box.flatMap((b, i) => [
    ...(b.r.left < -1 || b.r.right > innerWidth + 1 ? [`${b.name} leaves the window`] : []),
    ...(i > 0 && Math.abs(b.r.top - box[i - 1].r.top) < 60 && b.r.left < box[i - 1].r.right - 1 ? [`${b.name} covers ${box[i - 1].name} by ${Math.round(box[i - 1].r.right - b.r.left)} px`] : []),
  ])
}

const STATES = {
  closed: { open: false, mode: 'normal' },
  noPercentage: { open: false, mode: 'normal', noPct: true },
  reserve: { open: false, mode: 'reserve', pin: true },
  elsewhere: { open: true, mode: 'reserve', pin: true },
  here: { open: false, mode: 'economy', pin: true, here: true },
  offline: { open: true, mode: 'reserve', pin: true, goDown: true },
  crowded: { open: true, mode: 'reserve', pin: true, many: true },
  crowdedOffline: { open: true, mode: 'reserve', pin: true, many: true, goDown: true },
}
const chrome = await launchChrome(findChrome())
const cdp = await connect(chrome.wsUrl)
const failed = []
try {
  for (const [name, state] of Object.entries(STATES)) {
    S = { ...state }
    const p = await openPage(cdp, `http://localhost:${server.address().port}`, out)
    await p.setViewport(1440, 900)
    await p.goto('#/cockpit')
    assert.ok(await p.waitFor(() => !!document.querySelector('[data-status-line] [aria-label=Usage]'), 5000), `${name}: usage`)
    if (state.here) {
      S.open = true
      await p.evaluate(() => [...document.querySelectorAll('header button')].find((b) => /Touch ID window/.test(b.textContent)).click())
      const go = () => { const b = [...document.querySelectorAll('button')].find((x) => !x.closest('header') && /touch id|^open|continue/i.test(x.textContent)); b?.click(); return !!b }
      await p.waitFor(go, 4000)
      assert.ok(await p.waitFor(() => /critical still asks/.test(document.querySelector('[data-shell-col] > header').textContent), 4000), 'the window opens here')
    }
    if (state.goDown) {
      S.down = true
      assert.ok(await p.waitFor(() => !!document.querySelector('[data-offline]'), 6000), 'offline')
    }
    const gap = await p.evaluate(() => {
      const [label, rest] = [...document.querySelector('[data-status-line] [aria-label=Usage] [aria-hidden]').childNodes].filter((n) => n.textContent.trim() || n.nodeType === 1).map((n) => { const r = document.createRange(); r.selectNode(n); return r.getBoundingClientRect() })
      return rest ? rest.left - label.right : 0
    })
    if (gap < 3) failed.push(`${name}: the quota label touches what follows it (${gap} px)`)
    for (const w of WIDTHS) {
      await p.setViewport(w, 900)
      await new Promise((r) => setTimeout(r, 60))
      failed.push(...(await p.evaluate(clashes)).map((x) => `${name} ${w}: ${x}`))
      if ([768, 1024, 1440].includes(w)) p.save(`bar-${name}-${w}.png`, await p.screenshot())
    }
    if (state.pin) {
      await p.setViewport(390, 844)
      const opened = () => { const d = document.querySelector('header details'); if (d) d.open = true; return !!d?.querySelector(':scope > ul')?.getClientRects().length }
      assert.ok(await p.waitFor(opened, 5000), `${name}: the pinned list opens`)
      const [l, r] = await p.evaluate(() => { const b = document.querySelector('header details > ul').getBoundingClientRect(); return [b.left, b.right] })
      if (l < 0 || r > 390) failed.push(`${name} 390: the open list goes from ${Math.round(l)} to ${Math.round(r)} px`)
    }
    await p.close()
  }
  assert.deepEqual(failed, [])
  console.log(`PASS ST-230 top bar\nscreenshots: ${out}`)
} finally {
  await cleanup({ chrome, cdp, server: null })
  server.closeAllConnections()
  server.close()
}
