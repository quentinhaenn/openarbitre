// Render runner plumbing (ST-203 T-8): serves dist, drives headless Chrome over CDP, runs render/rules.mjs. No assertion here.
// Hand-mirrored from crates/cli/src/serve (expose.rs security_headers, routes.rs content_type): a change there is NOT picked up automatically.
import { spawn } from 'node:child_process'
import { createServer } from 'node:http'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import { RULES } from './rules.mjs'

const UI = join(dirname(fileURLToPath(import.meta.url)), '..') // crates/web/ui; dist is ../dist (vite outDir)
const ROOT = join(UI, '../../..')
// Every journey imports this file: it starts again under the runner that removes its temp folder (docs/decisions/test-temp.md).
if (!tmpdir().includes('/anvil-tests/')) process.execve(join(ROOT, 'scripts/test-tmp.pl'), ['test-tmp.pl', process.execPath, ...process.argv.slice(1)])
const CSP = "default-src 'self'; img-src 'self' data:; frame-ancestors 'none'"
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.webmanifest': 'application/manifest+json', '.json': 'application/json', '.png': 'image/png', '.jpg': 'image/jpeg', '.ico': 'image/x-icon', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' }
const MAC_CHROME = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const NAV_MS = 15000
const EXIT_MS = 3000

/** node:http server of `distDir` with the product CSP, nosniff, the routes.rs content_type() table, /api/* 404. Returns { url, close }. */
export const serveDist = async (distDir) => {
  const server = createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    const file = normalize(join(distDir, path === '/' ? 'index.html' : path))
    const ok = !path.startsWith('/api/') && file.startsWith(normalize(distDir)) && existsSync(file)
    res.writeHead(ok ? 200 : 404, { 'Content-Security-Policy': CSP, 'X-Content-Type-Options': 'nosniff', 'Content-Type': ok ? TYPES[extname(file)] ?? 'application/octet-stream' : 'text/plain' })
    res.end(ok ? readFileSync(file) : 'not found')
  })
  await new Promise((r) => server.listen(0, '127.0.0.1', r))
  return { url: `http://127.0.0.1:${server.address().port}`, close: () => new Promise((r) => { server.close(r); server.closeAllConnections() }) }
}

/** CHROME_BIN, CHROME, then the macOS path; throws if none exists. */
export const findChrome = (flag) => {
  const found = [flag, process.env.CHROME_BIN, process.env.CHROME, MAC_CHROME].find((p) => p && existsSync(p))
  if (!found) throw new Error('Chrome not found: install Google Chrome or set CHROME_BIN')
  return found
}

/** Where a journey writes its captures: kept, replaced by the next run. */
export const shots = (name) => {
  const dir = join(ROOT, 'target/render', name)
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir, { recursive: true })
  return dir
}

/** Poll `fn` until it returns truthy or `ms` elapse; returns the last value. */
export const pollUntil = async (fn, ms, everyMs = 25) => {
  const end = Date.now() + ms
  for (;;) {
    const v = await fn()
    if (v || Date.now() >= end) return v
    await new Promise((r) => setTimeout(r, everyMs))
  }
}

/** Start headless Chrome (fresh mkdtemp profile), read DevToolsActivePort. Returns { pid, wsUrl, profileDir, proc }. */
export const launchChrome = async (chromePath) => {
  const profileDir = mkdtempSync(join(tmpdir(), 'anvil-render-profile-'))
  const profile = `--user-data-dir=${profileDir}`
  // the input of this shell closes when the journey ends, even killed: Chrome never outlives it
  spawn('/bin/sh', ['-c', `trap '' INT TERM HUP; read _; pkill -KILL -f -- "$0"`, profile.replace(/[^\w/-]/g, '\\$&')], { stdio: ['pipe', 'ignore', 'ignore'], detached: true }).unref()
  // BackForwardCache: a page left behind keeps its connections, six and Chrome sends nothing more.
  // MacAppCodeSignClone: Chrome leaves a copy of itself when it is killed. It ignores TMPDIR on macOS.
  // Chrome holds the folder's lock: the runner removes the folder once Chrome is dead, or Chrome would make it again
  const lock = process.env.ANVIL_TEST_LOCK ? [Number(process.env.ANVIL_TEST_LOCK)] : []
  const proc = spawn(chromePath, ['--headless=new', '--remote-debugging-port=0', profile, '--no-first-run', '--no-default-browser-check', '--disable-gpu', '--disable-features=BackForwardCache,MacAppCodeSignClone', 'about:blank'], { stdio: ['ignore', 'ignore', 'ignore', ...lock], env: { ...process.env, MAC_CHROMIUM_TMPDIR: tmpdir() } })
  const portFile = join(profileDir, 'DevToolsActivePort')
  const ready = await pollUntil(() => existsSync(portFile) && readFileSync(portFile, 'utf8').split('\n')[1], NAV_MS, 50)
  if (!ready) { proc.kill('SIGKILL'); throw new Error('Chrome did not publish DevToolsActivePort') }
  const [port, path] = readFileSync(portFile, 'utf8').split('\n')
  return { pid: proc.pid, wsUrl: `ws://127.0.0.1:${port}${path}`, profileDir, proc }
}

/** One browser-level CDP connection; `send(method, params, sessionId)` and `on(sessionId, method, cb)`. */
export const connect = async (wsUrl) => {
  const ws = new WebSocket(wsUrl)
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = () => rej(new Error('CDP websocket failed')) })
  let id = 0
  const pending = new Map()
  const listeners = []
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data)
    if (m.id) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.rej(new Error(`${p.method}: ${m.error.message}`)) : p.res(m.result) }
    else listeners.forEach((l) => l.session === m.sessionId && l.method === m.method && l.cb(m.params))
  }
  return {
    send: (method, params = {}, sessionId) => new Promise((res, rej) => { pending.set(++id, { res, rej, method }); ws.send(JSON.stringify({ id, method, params, sessionId })) }),
    on: (session, method, cb) => listeners.push({ session, method, cb }),
    close: () => ws.close(),
  }
}

/** Build the `page` API documented in rules.mjs over a fresh CDP target (global WebSocket). */
export const openPage = async (cdp, baseUrl, shotDir) => {
  const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' })
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true })
  const send = (m, p) => cdp.send(m, p, sessionId)
  await Promise.all(['Page.enable', 'Runtime.enable'].map((m) => send(m)))
  const evaluate = async (fn, arg) => {
    const r = await send('Runtime.evaluate', { expression: `(${fn})(${JSON.stringify(arg)})`, awaitPromise: true, returnByValue: true })
    if (r.exceptionDetails) throw new Error(`page error: ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`)
    return r.result.value
  }
  return {
    async goto(hash) {
      await send('Page.navigate', { url: 'about:blank' }) // fresh document even when only the hash differs
      const loaded = new Promise((res) => cdp.on(sessionId, 'Page.loadEventFired', res))
      await send('Page.navigate', { url: `${baseUrl}/${hash}` })
      await Promise.race([loaded, new Promise((_, rej) => setTimeout(() => rej(new Error(`load of ${hash} timed out`)), NAV_MS))])
      await evaluate(() => document.fonts.ready.then(() => true))
    },
    evaluate,
    waitFor: (fn, ms, arg) => pollUntil(() => evaluate(fn, arg), ms),
    screenshot: async () => Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).data, 'base64'),
    setViewport: (width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }),
    setTheme: (id) => evaluate((t) => { document.documentElement.dataset.theme = t; localStorage.setItem('theme', t) }, id),
    emulateMedia: (features) => send('Emulation.setEmulatedMedia', { features: Object.entries(features).map(([name, value]) => ({ name, value })) }),
    addInitScript: (source) => send('Page.addScriptToEvaluateOnNewDocument', { source }),
    async press(key, { shift = false } = {}) {
      const named = { Tab: ['Tab', 9], Enter: ['Enter', 13], Escape: ['Escape', 27] }[key]
      const [code, vk] = named ?? [/^[a-z]$/i.test(key) ? `Key${key.toUpperCase()}` : /^\d$/.test(key) ? `Digit${key}` : key, key.length === 1 ? key.toUpperCase().charCodeAt(0) : 0]
      const base = { key, code, windowsVirtualKeyCode: vk, modifiers: shift ? 8 : 0 }
      await send('Input.dispatchKeyEvent', { type: key === 'Enter' ? 'keyDown' : key.length === 1 ? 'keyDown' : 'rawKeyDown', ...base, ...(key === 'Enter' ? { text: '\r' } : {}) })
      await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base })
    },
    save: (name, png) => writeFileSync(join(shotDir, name), png),
    close: () => cdp.send('Target.closeTarget', { targetId }).catch(() => {}),
  }
}

/** Kill only the pids this run started, close the server; the runner removes the profile dir. */
export const cleanup = async (started) => {
  const { chrome, server, cdp } = started
  started.chrome = started.server = started.cdp = null
  try { cdp?.close() } catch {}
  if (chrome) {
    const exited = new Promise((r) => chrome.proc.once('exit', r))
    try { process.kill(chrome.pid, 'SIGTERM') } catch {}
    if ((await Promise.race([exited.then(() => 1), new Promise((r) => setTimeout(r, EXIT_MS))])) !== 1) try { process.kill(chrome.pid, 'SIGKILL') } catch {}
  }
  await server?.close()
}

/** Parse --url/--rule/--chrome, run RULES (one PASS/FAIL line each, exit 1 on any failure), print the screenshot dir. */
export const main = async (argv) => {
  const arg = (n) => argv.includes(n) ? argv[argv.indexOf(n) + 1] : undefined
  const started = { chrome: null, server: null, cdp: null }
  const shotDir = shots('rules')
  let failed = 0
  try {
    const chromePath = findChrome(arg('--chrome'))
    const base = arg('--url') ?? (started.server = await serveDist(join(UI, '..', 'dist'))).url
    started.chrome = await launchChrome(chromePath)
    started.cdp = await connect(started.chrome.wsUrl)
    for (const rule of RULES.filter((r) => !arg('--rule') || r.id === arg('--rule'))) {
      const page = await openPage(started.cdp, base, shotDir)
      try { await rule.run(page); console.log(`PASS ${rule.id}`) } catch (e) { failed++; console.log(`FAIL ${rule.id}: ${String(e.message).split('\n')[0]}`) }
      await page.close()
    }
  } catch (e) { failed++; console.error(`runner: ${e.message}`) }
  await cleanup(started)
  console.log(`screenshots: ${shotDir}`)
  process.exitCode = failed ? 1 : 0
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main(process.argv.slice(2))
