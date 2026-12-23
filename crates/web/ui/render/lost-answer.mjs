// ST-214 [J]. Run after the UI build: a lost, unreadable or missing answer, against a stubbed service. No engine, no network.
// Rules: .ctdd/stories/ST-214/02_specs.md.
import { cleanup, connect, findChrome, launchChrome, openPage, pollUntil, shots } from './check.mjs'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const DIST = process.env.ANVIL_DIST ?? fileURLToPath(new URL('../../dist/', import.meta.url))
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.png': 'image/png' }
const UNKNOWN = 'No readable answer came back: this may have been done, or may still be finishing. Read the state before trying again.'
const UNREACHED = /Nothing was sent: the server cannot be reached\./
const HELD = /Nothing was sent: [^.]*another action is running\./
const NO = 'the stub says no'
const HEAD = 'a'.repeat(40)
const PR = 'me/p#1'
const day = new Date()
const TODAY = `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, '0')}-${String(day.getDate()).padStart(2, '0')}`
const PROOF = { credential_id: 'AQID', client_data_json: 'BAUG', authenticator_data: 'BwgJ', signature: 'CgsM' }

// ---- the stub ----

const gesture = (id, more = {}) => ({ id, form: 'by_hand', state: 'waiting', playable: true, title: `Request ${id}`, modified_at: 1, fingerprint: `f-${id}`, steps: ['one step'], ...more })
const session = (id, role) => ({ id, role, state: 'active', tool: 'claude', branch: 'work', copy: '/w/x', other_actions: [{ action: 'stop', label: 'Stop session', enabled: true, expects: { action: 'agents.session.stop', input: { id } } }] })
const friction = (id, text, more = {}) => ({ id, text, at: 1, status: 'new', kind: 'friction', ...more })

/** Which reads get no answer. */
const [NONE, ALL] = [() => false, () => true]
/** What the stub serves; each step starts from `fresh()`. */
const fresh = () => ({
  sent: [], plan: {}, held: [], applyLost: true, mute: NONE, dropReads: false, muteAfterWrite: null, dropAfterWrite: false,
  open: false, sandbox: true, minutes: 15, authenticators: [], diff: true,
  cards: {
    G1: gesture('G1'),
    G2: gesture('G2'),
    SUB: gesture('SUB', { subs: [{ text: 'first', done: false }] }),
    CRIT: gesture('CRIT', { form: 'authorize', command: 'run it', scope: 'preprod', critical: true, target: 'db' }),
    PROD: gesture('PROD', { form: 'authorize', command: 'run it', scope: 'production', target: 'db' }),
    BOTH: gesture('BOTH', { form: 'authorize', command: 'run it', scope: 'production', critical: true, target: 'db' }),
    STALE: gesture('STALE', { form: 'authorize', command: 'run it', state: 'stale' }),
    LOST: gesture('LOST', { form: 'authorize', command: 'run it', state: 'executing', run_lost: true, executing_since: 1 }),
  },
  sessions: [session('s1', 'alpha'), session('s2', 'beta')],
  frictions: [friction('f1', 'alpha'), friction('f2', 'beta'), friction('f3', 'gamma', { status: 'story' })],
  waiting: 'plan',
  orchestrators: [],
  setup: [],
  quiet: false, polls: 0, hanging: new Set(), // the wait for a change
})
let S = fresh()

const ACTIONS = [
  'agents.gesture.list', 'agents.gesture.show', 'agents.gesture.grant', 'agents.gesture.done', 'agents.gesture.send-back', 'agents.gesture.defer', 'agents.gesture.tick', 'agents.gesture.sub-add',
  'agents.session.list', 'agents.session.stop', 'agents.session.launch', 'agents.session.send', 'agents.exec.recover', 'anvil.source.refresh',
  'agents.orchestrator.list', 'agents.orchestrator.thread', 'agents.progress.list', 'agents.chantier.list', 'agents.chantier.show', 'agents.story.documents', 'agents.chantier.decide', 'agents.chantier.reopen',
  'agents.setup.show', 'agents.setup.start', 'agents.setup.mark', 'agents.trust.set', 'agents.story.draft', 'anvil.kg.question.list', 'anvil.kg.question.show', 'anvil.kg.question.answer', 'agents.roadmap.left', 'agents.roadmap.dates.set',
  'anvil.module.list', 'anvil.module.switch', 'anvil.settings.set', 'anvil.project.list', 'anvil.memory.project.list', 'anvil.kg.search', 'anvil.kg.read', 'anvil.kg.node.add',
  'inbox.list', 'inbox.add', 'inbox.triage', 'inbox.edit', 'inbox.propose', 'inbox.accept', 'inbox.dismiss',
  'plan.list', 'plan.move', 'plan.add', 'plan.capacity.show', 'plan.capacity.set',
  'prs.list', 'prs.account.list', 'prs.version', 'prs.merge', 'diff.summary', 'diff.summarize',
]

/** The digest of the hand-over that waits. */
const HANDED = 'ab'.repeat(32)
/** The `pilot_only` ones, as `crates/cli/tests/pilot.rs` checks them on the server. Like the server, the stub refuses an action sent by the other route. */
const DECLARED = new URL('../../../cli/tests/pilot_only/', import.meta.url)
const RESERVED = new Set(readdirSync(DECLARED).flatMap((f) => readFileSync(new URL(f, DECLARED), 'utf8').split('\n')))

const READS = {
  actions: () => ({ actions: ACTIONS.map((name) => ({ name, pilot_only: RESERVED.has(name), inputs: name === 'plan.add' ? ['project'] : [] })) }),
  presence: () => ({ open: S.open, remaining_s: 600, minutes: S.minutes, sandbox: S.sandbox, authenticators: S.authenticators }),
  'anvil.module.list': () => ({ modules: ['agents', 'anvil', 'diff', 'inbox', 'plan', 'prs'].map((id) => ({ id, enabled: id !== 'diff' || S.diff })) }),
  'agents.gesture.list': () => ({ gestures: Object.values(S.cards).map((c) => ({ id: c.id, status: c.state === 'done' || c.state === 'sent_back' ? c.state : 'active' })) }),
  'agents.gesture.show': (i) => S.cards[i.id] ?? {},
  'agents.session.list': () => ({ sessions: S.sessions }),
  'agents.orchestrator.list': () => ({ orchestrators: S.orchestrators }),
  'agents.orchestrator.thread': () => ({ messages: [] }),
  'agents.progress.list': () => ({ stories: [{ story: 'ST-900', title: 'A story', source: 'store', repo: '/r/p', waiting: S.waiting, decision: 'd1', kind: 'Normal', steps: [], tasks: [] }] }),
  'agents.chantier.list': () => ({ chantiers: [{ chantier: 'st-900', project: 'p', rev: 3, digest: 'dg', actions: [{ action: 'resume', name: 'agents.chantier.reopen', label: 'Send back', enabled: true, takes_note: true, expects: { chantier: 'st-900', rev: 3 } }] }] }),
  'agents.chantier.show': () => ({ chantier: 'st-900', project: 'p', current: S.waiting && 'da', end: '', rev: 3, digest: HANDED, phases: S.waiting ? [{ name: 'da', state: 'to_validate' }] : [], history: [], actions: [{ action: 'validate', name: 'agents.chantier.decide', option: 'validate', label: 'Validate', enabled: true, takes_note: false, confirm: false, expects: { chantier: 'st-900', rev: 3, digest: HANDED } }] }),
  'agents.story.documents': () => ({ found: true, digest: 'd', docs: [{ name: 'da', text: 'An objection', n: 1, at: '' }], phases: [] }),
  'agents.setup.show': () => ({ repos: S.setup }),
  'agents.roadmap.left': () => ({ blocks: [{ repo: '/r/p', stories_left: 1, milestones: [{ milestone: 'M1', stories_left: 1, epics: [] }] }], totals: { stories_left: 1 } }),
  'anvil.project.list': () => ({ projects: [{ name: 'p', environment: 'personal', repos: ['/r/p'] }] }),
  'anvil.memory.project.list': () => ({ projects: [{ name: 'p' }] }),
  'anvil.kg.search': () => ({ results: [] }),
  'anvil.kg.question.list': () => ({ questions: ['k-q1', 'k-q2'].map((id) => ({ id, statement: `Question ${id}`, class: 'question', state: 'open' })) }),
  'inbox.list': () => ({ frictions: S.frictions }),
  'plan.list': () => ({ items: [] }),
  'plan.capacity.show': () => ({ minutes: 360, base: 360 }),
  'prs.account.list': () => ({ accounts: [{ environment: 'personal', login: 'me' }] }),
  'prs.version': () => ({ fetched_at: Date.now(), snapshot_version: 1, status: 'ok' }),
  'prs.list': () => ({ environment: 'personal', viewer: 'me', truncated: false, fetched_at: Date.now(), snapshot_version: 1, status: 'ok', prs: [{ locator: PR, title: 'A change', head_ref: 'work', head: HEAD, state: 'open', checks: 'success', items: [], roles: [], updated_at: '2026-12-22T00:00:00Z' }] }),
  'diff.summary': () => ({}),
}

/** The state change of an accepted (or lost) write, by path. */
const APPLY = {
  'presence/open-simulated': () => ((S.open = true), { secret: 's' }),
  'presence/challenge': () => ({ challenge: 'AAAA', credentials: [] }),
  'presence/open': () => ((S.open = true), { secret: 's' }),
  'presence/close': () => void (S.open = false),
  'pilot/agents.gesture.done': (b) => void (S.cards[b.input.id].state = 'done'),
  'pilot/agents.gesture.send-back': (b) => void (S.cards[b.input.id].state = 'sent_back'),
  'pilot/anvil.settings.set': (b) => void (S.minutes = Number(b.input.value)),
  'pilot/agents.chantier.decide': () => void (S.waiting = ''),
  'pilot/anvil.module.switch': (b) => ((S.diff = b.input.enabled), { enabled: b.input.enabled }),
  'pilot/inbox.triage': (b) => void (S.frictions = S.frictions.map((f) => (f.id === b.input.id ? { ...f, status: b.input.to } : f))),
  'agents.session.stop': (b) => void (S.sessions = S.sessions.map((x) => (x.id === b.id ? { ...x, state: 'stopped', other_actions: [] } : x))),
}

const serve = async () => {
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, 'http://x')
    const json = (d) => { res.setHeader('Content-Type', 'application/json'); res.end(JSON.stringify(d)) }
    if (url.pathname === '/api/changes') {
      if (S.quiet) {
        const { hanging } = S
        S.polls++
        hanging.add(res)
        return void res.on('close', () => hanging.delete(res))
      }
      if (url.searchParams.get('since') !== '0') return void setTimeout(() => (res.writeHead(204), res.end()), 200)
      return json({ ok: true, data: { generation: 1 } })
    }
    if (!url.pathname.startsWith('/api/')) {
      const file = normalize(join(DIST, url.pathname === '/' ? 'index.html' : url.pathname))
      const ok = file.startsWith(normalize(DIST)) && existsSync(file)
      res.writeHead(ok ? 200 : 404, { 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream' })
      return res.end(ok ? readFileSync(file) : '')
    }
    let raw = ''
    for await (const c of req) raw += c
    const action = url.pathname.slice(5)
    const body = JSON.parse(raw || url.searchParams.get('input') || '{}')
    S.sent.push({ action, body })
    const read = req.method === 'GET'
    if (read && S.mute(action)) return void muted.add(res)
    // cut after the headers: with no byte at all, Chrome itself sends the request again (RG-21)
    const cut = () => { res.writeHead(200, { 'Content-Length': 100 }); res.write('{', () => res.destroy()) }
    if (read && S.dropReads) return cut()
    const name = action.replace('pilot/', '')
    if (!read && ACTIONS.includes(name) && RESERVED.has(name) !== (name !== action)) return json({ ok: false, error: { id: name === action ? 'presence_required' : 'not_pilot_action', message: `${name}: wrong route` } })
    const planned = S.plan[action]
    const mode = Array.isArray(planned) ? (planned.length > 1 ? planned.shift() : planned[0]) : planned ?? 'ok'
    if (!read && !action.startsWith('presence/')) {
      if (S.muteAfterWrite) S.mute = S.muteAfterWrite
      if (S.dropAfterWrite) S.dropReads = true
    }
    const answer = () => {
      if (read) return json(READS[action] ? { ok: true, data: READS[action](body) } : { ok: false, error: { id: 'unknown_action', message: action } })
      json({ ok: true, data: APPLY[action]?.(body) ?? { changed: true } })
    }
    if (mode === 'ok') return answer()
    if (mode === 'slow') return void setTimeout(answer, 600)
    if (mode === 'late') return void setTimeout(answer, 1500)
    if (mode === 'silent') { // a held read keeps what it saw on arrival; `end(true)` cuts it
      const then = read && JSON.stringify({ ok: true, data: READS[action](body) })
      return void S.held.push((fail) => (fail === true ? cut() : then ? (res.setHeader('Content-Type', 'application/json'), res.end(then)) : answer()))
    }
    if (mode === 'text') { res.writeHead(200, { 'Content-Type': 'text/plain' }); return res.end('Internal Server Error') }
    if (mode === 'lost') { if (S.applyLost && !read) APPLY[action]?.(body); return cut() }
    return json({ ok: false, error: { id: mode.id ?? 'stub_refusal', message: mode.refuse } })
  })
  await new Promise((r) => server.listen(0, '127.0.0.1', r))
  return { url: `http://localhost:${server.address().port}`, close: () => new Promise((r) => { server.close(r); server.closeAllConnections() }) }
}

// ---- page helpers ----

/** A clean browser state on every load, and a platform authenticator that answers or is cancelled (`window.__touch`). */
const INIT = `localStorage.clear(); sessionStorage.clear(); window.__asked = 0
if (navigator.credentials) navigator.credentials.get = async () => {
  window.__asked++
  if (window.__touch === 'cancel') throw new DOMException('The operation either timed out or was not allowed.', 'NotAllowedError')
  const b = (...x) => new Uint8Array(x).buffer
  return { rawId: b(1, 2, 3), response: { clientDataJSON: b(4, 5, 6), authenticatorData: b(7, 8, 9), signature: b(10, 11, 12) } }
}`
/**
 * Records each limit the page asks for (RG-23), and shortens it only for the urls in `window.__short`
 * (and the limits without a request, by their value, in `window.__shortMs`).
 */
const LIMITS = `window.__waits = []; window.__short = {}; window.__shortMs = {}
{ let arm; const send = window.fetch.bind(window)
  AbortSignal.timeout = (ms) => {
    const c = new AbortController()
    arm = (d) => setTimeout(() => c.abort(new DOMException('signal timed out', 'TimeoutError')), d)
    window.__waits.push(ms)
    arm(window.__shortMs[ms] ?? ms)
    return c.signal
  }
  window.fetch = (url, init) => {
    const d = Object.entries(window.__short).find(([part]) => String(url).includes(part))?.[1]
    if (d !== undefined) arm?.(d)
    return send(url, init)
  } }`
const short = (urls) => `window.__short = ${JSON.stringify(urls)}`
let p // the page of the running step
const WAIT_MS = 3000
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
/** The visible text, without the screen reader's copy of the last status line (it outlives the line). */
const shown = () => p.evaluate(() => {
  const live = document.querySelector('[data-live-region]')
  if (live) live.style.display = 'none'
  const text = document.body.innerText
  if (live) live.style.display = ''
  return text
})
const until = async (fn, why) => assert.ok(await pollUntil(fn, WAIT_MS), `${typeof why === 'function' ? why() : why} | page: ${(await shown()).replace(/\s+/g, ' ').slice(-300)}`)
const says = (words, why) => until(async () => { const t = await shown(); return typeof words === 'string' ? t.includes(words) : words.test(t) }, why)
const has = (selector) => p.evaluate((s) => !!document.querySelector(s), selector)
const valueOf = (selector) => p.evaluate((s) => document.querySelector(s)?.value ?? null, selector)
const sentTo = (action) => S.sent.filter((x) => x.action === action)
const requested = (action, n = 1) => until(() => sentTo(action).length >= n, () => `${n} request(s) for ${action} were expected, the stub got ${sentTo(action).length}`)

/** The last button of that label (the top dialog comes last), inside the list row holding `row` if given. */
const button = (label, row, press) => p.evaluate(([label, row, press]) => {
  const root = row ? [...document.querySelectorAll('li')].filter((li) => li.textContent.includes(row)).pop() : document
  const b = [...(root?.querySelectorAll('button') ?? [])].filter((x) => (x.getAttribute('aria-label') ?? x.textContent.trim()) === label).pop()
  if (!b) return null
  const off = b.disabled
  if (press) b.click()
  return { off }
}, [label, row ?? '', !!press])
const click = async (label, row) => {
  await until(async () => (await button(label, row))?.off === false, `an enabled "${label}" button${row ? ` on the row "${row}"` : ''} was expected`)
  await button(label, row, true)
}
/** Sets a field as typing does, once it is there and enabled. */
const fill = async (selector, value) => {
  await until(() => p.evaluate((s) => document.querySelector(s)?.disabled === false, selector), `the field ${selector} was expected`)
  await p.evaluate(([s, v]) => {
    const i = document.querySelector(s)
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(i), 'value').set.call(i, v)
    i.dispatchEvent(new Event(i.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true }))
  }, [selector, value])
}
/** The submit button of the form holding `selector`. */
const submitOf = (selector, press) => p.evaluate(([s, press]) => {
  const b = document.querySelector(s)?.closest('form')?.querySelector('[type=submit]')
  if (!b) return null
  const off = b.disabled
  if (press) b.click()
  return { off }
}, [selector, !!press])
const submit = async (selector) => {
  await until(async () => (await submitOf(selector))?.off === false, `the form of ${selector} was expected to be sendable`)
  await submitOf(selector, true)
}
/** Reads left without an answer by an earlier step: each holds one of Chrome's six connections to the stub. */
const muted = new Set()
/** The reads that follow an action, and no other: with six reads unanswered, Chrome could not send the next action. */
const followUp = (own) => (action) => muted.size < 4 && (action === 'actions' || action === 'presence' || action === own)
const dropMuted = () => { muted.forEach((res) => res.destroy()); muted.clear() }
/** A fresh page on `hash`, once presence is read: a click before that takes the real Touch ID path. */
const goto = async (hash) => {
  await p.goto(hash)
  dropMuted()
  await until(() => p.evaluate(() => !!document.body.innerText.includes('Local service: answering')), 'the first read was expected')
}
const move = (hash) => p.evaluate((h) => { location.hash = h }, hash)

// ---- the store functions, each through a screen that calls it (RG-09) ----

const MINUTES = '[aria-label="Touch ID window minutes"]'
const saveMinutes = () => p.evaluate((s) => document.querySelector(s).parentElement.querySelector('button').click(), MINUTES)
const MARK_DONE = async () => click('Mark done')
const onInbox = async () => { await move('#/inbox'); await click('To a story', 'beta') }

/** `refused`: the words of a refusal on that screen, as today. `done`: the page shows the action done (RG-18). */
const CASES = [
  { fn: 'act', hash: '#/cockpit?g=G1', action: 'pilot/agents.gesture.done', body: { input: { id: 'G1' }, seen: { fingerprint: 'f-G1' } }, read: 'agents.gesture.list', refused: `Refused: ${NO}`,
    trigger: MARK_DONE, done: () => p.evaluate(() => [...document.querySelectorAll('dialog p')].some((x) => x.textContent === 'Done')),
    next: async (lost) => { if (lost) await move('#/cockpit?g=G2'); await MARK_DONE() }, held: '#/cockpit?g=G2' },
  { fn: 'setting', hash: '#/settings', action: 'pilot/anvil.settings.set', body: { input: { key: 'anvil.presence_minutes', value: '30' } }, read: 'presence', refused: `Refused: ${NO}`,
    prepare: () => fill(MINUTES, '30'), trigger: saveMinutes, done: () => p.evaluate((s) => document.querySelector(s)?.placeholder === '30', MINUTES) },
  { fn: 'decide', hash: '#/roadmap/p?g=ST-900', open: true, action: 'pilot/agents.chantier.decide', body: { input: { chantier: 'st-900', rev: 3, digest: HANDED, option: 'validate', cites: [], project: 'p' } }, read: 'agents.progress.list', refused: NO,
    prepare: () => click("Open the devil's advocate"), trigger: () => click('Approve'), done: async () => !(await button('Approve')),
    next: async (lost) => (lost ? onInbox() : click('Approve')), nextAction: (lost) => (lost ? 'pilot/inbox.triage' : 'pilot/agents.chantier.decide') },
  { fn: 'switchModule', hash: '#/settings?m=diff', action: 'pilot/anvil.module.switch', body: { input: { module: 'diff', enabled: false } }, read: 'anvil.module.list', refused: NO,
    trigger: () => click('Diff module'), done: () => has('[aria-label="Diff module"][aria-checked="false"]') },
  { fn: 'run', hash: '#/inbox', open: true, action: 'pilot/inbox.triage', body: { input: { id: 'f1', to: 'story' } }, read: 'inbox.list', refused: `Refused: ${NO}`,
    trigger: () => click('To a story', 'alpha'), done: async () => /to triage \(1\)/i.test(await shown()), // the heading is upper-cased by CSS
    next: (lost) => click('To a story', lost ? 'beta' : 'alpha') },
  { fn: 'runInWindow', hash: '#/agents', action: 'agents.session.stop', body: { id: 's1' }, read: 'agents.session.list', refused: NO,
    trigger: () => click('Stop session', 'alpha'), done: async () => !(await button('Stop session', 'alpha')),
    next: (lost) => click('Stop session', lost ? 'beta' : 'alpha') },
]

const start = async (c, mode, more = {}) => {
  S = { ...fresh(), open: !!c.open, ...more }
  if (mode) S.plan[c.action] = [mode, 'ok']
  await goto(c.hash)
  await c.prepare?.()
}

/** One request, the literal body (RG-14), the unknown words and nothing that says otherwise. */
const unknownOnce = async (action, body) => {
  await requested(action)
  await says(UNKNOWN, 'the unknown outcome was expected')
  await sleep(300)
  assert.equal(sentTo(action).length, 1, `${action} is sent once (RG-05)`)
  assert.deepEqual(sentTo(action)[0].body, body, `the body of ${action} (RG-14)`)
  assert.doesNotMatch(await shown(), /Refused|Nothing was sent|\bAuthorized\b/, 'an unknown outcome is not a refusal, a "not sent" or a success')
}
const readAfter = (action, read) => until(() => S.sent.slice(S.sent.findIndex((x) => x.action === action) + 1).some((x) => x.action === read), `${read} was expected to be read again after ${action} (RG-06)`)

const functionSteps = CASES.flatMap((c) => [
  [`${c.fn}: a lost answer is unknown, stays so after the read that shows it done, and the page is free`, async () => {
    await start(c, 'lost')
    await c.trigger()
    await unknownOnce(c.action, c.body)
    await readAfter(c.action, c.read)
    await until(c.done, 'the read that follows was expected to show the action done')
    await sleep(200)
    assert.ok((await shown()).includes(UNKNOWN), 'the words stay after a successful read (RG-18)')
    const action = c.nextAction?.(true) ?? c.action
    const before = sentTo(action).length
    await (c.next ?? c.trigger)(true)
    await requested(action, before + 1) // RG-07
  }],
  [`${c.fn}: a refusal is said as today and the page is free`, async () => {
    await start(c, { refuse: NO })
    await c.trigger()
    await requested(c.action)
    await says(c.refused, `"${c.refused}" was expected`)
    assert.ok(!(await shown()).includes(UNKNOWN), 'a refusal is not an unknown outcome')
    assert.deepEqual(sentTo(c.action)[0].body, c.body)
    await sleep(200)
    await (c.next ?? c.trigger)(false)
    await requested(c.nextAction?.(false) ?? c.action, 2)
  }],
  [`${c.fn}: an answer in plain text is unknown`, async () => {
    await start(c, 'text')
    await c.trigger()
    await unknownOnce(c.action, c.body)
    await readAfter(c.action, c.read)
    const action = c.nextAction?.(false) ?? c.action
    await sleep(200)
    await (c.next ?? c.trigger)(false)
    await requested(action, 2)
  }],
])

const windowSteps = [
  ...[0, 6000].map((wait) => [`a window this page opened has closed${wait ? ' for 6 s' : ''}: ${wait ? 'the next click' : 'the click after the refusal'} opens it again (RG-07)`, async () => {
    const f = SAY_TO_AGENT
    S = { ...fresh(), plan: { [f.action]: [{ refuse: NO }, ...(wait ? [] : [{ refuse: 'open the Touch ID window first.', id: 'presence_required' }]), 'ok'] } }
    f.setup()
    await goto(f.hash)
    await click('Agent')
    await fill(MESSAGE, 'hello')
    await f.send()
    await says(NO, 'the refusal was expected')
    S.open = false
    await sleep(wait)
    if (!wait) {
      await f.send()
      await requested(f.action, 2)
      await sleep(300)
    }
    await f.send()
    await requested(f.action, wait ? 2 : 3)
    assert.equal(sentTo('presence/open-simulated').length, 2, 'the window was expected to be opened again')
  }]),
  ['the window is not asked again while a first read of it hangs: a write still leaves (RG-24)', async () => {
    const c = CASES[0]
    // two reads hang: the full read that follows the load, and the 5 s look
    S = { ...fresh(), open: true, plan: { presence: ['ok', 'silent'] } }
    await goto(c.hash)
    await sleep(16000)
    assert.equal(S.held.length, 2, 'the reads of the window were expected not to pile up')
    await c.trigger()
    await requested(c.action)
  }],
  ['a request that cannot be read does not hide what this service offers', async () => {
    S = { ...fresh(), open: true, plan: { 'agents.gesture.show': 'silent' } }
    await p.goto('#/inbox')
    dropMuted()
    await until(async () => (await shown()).includes('alpha'), 'the inbox was expected to be read')
  }],
  ['clean up: an unknown stop is said before a refused one (RG-09)', async () => {
    S = { ...fresh(), open: true, sessions: [session('s1', 'alpha'), session('s2', 'beta')].map((x) => ({ ...x, state: 'inactive', shown: 'idle' })), plan: { 'agents.session.stop': [{ refuse: NO }, 'lost'] } }
    await goto('#/agents')
    await click('Clean up 2 idle')
    await says(UNKNOWN, 'the unknown outcome was expected')
  }],
  ...['lost', { refuse: NO }].map((mode) => [`a request stays open when deferring it is ${mode === 'lost' ? 'unknown' : 'refused'} (RG-12)`, async () => {
    S = { ...fresh(), open: true, applyLost: false, plan: { 'pilot/agents.gesture.defer': mode } }
    await goto('#/cockpit?g=G1')
    await click('in 1 hour')
    await says(mode === 'lost' ? UNKNOWN : NO, 'the outcome was expected')
    await sleep(300)
    assert.match(await p.evaluate(() => location.hash), /g=G1/)
  }]),
]

const lineSteps = [
  ['the unknown line stays longer than 6 s (RG-08, RG-18)', async () => {
    const c = CASES[0]
    await start(c, 'lost')
    await c.trigger()
    await says(UNKNOWN, 'the unknown outcome was expected')
    await sleep(7000)
    assert.ok((await shown()).includes(UNKNOWN), 'the line was expected to be there 7 s later')
  }],
  ['a lost answer whose read fails too shows the service as down (RG-06)', async () => {
    const c = CASES[0]
    await start(c, 'lost', { dropAfterWrite: true })
    await c.trigger()
    await requested(c.action)
    await until(() => has('[data-offline]'), 'the "Offline" mark was expected')
  }],
]

// ---- not sent (RG-01, RG-16, RG-22) ----

const noAction = (action) => assert.equal(sentTo(action).length, 0, `no ${action} request may leave (RG-01)`)
/** `trigger` while the server cannot be reached for the window: said, nothing sent, free after. */
const serverDown = (c, hash = c.hash) => async () => {
  await start({ ...c, hash }, null, { open: false })
  S.plan['presence/open-simulated'] = ['lost', 'ok']
  S.applyLost = false
  await c.trigger()
  await says(UNREACHED, '"Nothing was sent: the server cannot be reached." was expected')
  assert.doesNotMatch(await shown(), /Refused/)
  noAction(c.action)
  await c.trigger()
  await requested(c.action)
}

const openAgent = async () => {
  if (!(await has('textarea[aria-label="Message to My agent"]'))) await click('Agent')
}
const MESSAGE = 'textarea[aria-label="Message to My agent"]'
const AGENT = { hash: '#/cockpit', action: 'pilot/agents.session.send', prepare: async () => { await openAgent(); await fill(MESSAGE, 'hello') }, trigger: () => click('Send') }
const WITH_AGENT = { orchestrators: [{ project: 'my:agent', session: 's9', state: 'active' }] }

const CANCELLED = /Nothing was sent: [^]*not (complete|allowed)[^]*/
const dialogSays = (words, why) => until(async () => words.test(await p.evaluate(() => [...document.querySelectorAll('dialog')].pop()?.innerText ?? '')), why)
const onCard = async (id, more) => {
  S = { ...fresh(), ...more }
  await goto(`#/cockpit?g=${id}`)
}
const AUTHORIZE_CRIT = 'Authorize (Touch ID)'
const notSentSteps = [
  ...CASES.filter((c) => ['act', 'setting', 'switchModule', 'runInWindow'].includes(c.fn)).map((c) => [`${c.fn}: the server is down while the window opens`, serverDown(c)]),
  ['runInWindow (agent message): the server is down while the window opens', async () => {
    await start(AGENT, null, WITH_AGENT)
    await openAgent()
    S.open = false
    S.plan['presence/open-simulated'] = ['lost', 'ok']
    await fill(MESSAGE, 'hello')
    await click('Send')
    await says(UNREACHED, '"Nothing was sent: the server cannot be reached." was expected')
    noAction(AGENT.action)
    assert.equal(await valueOf(MESSAGE), 'hello', 'the message is kept')
  }],
  ['the server is down inside the Touch ID prompt: said there, Cancel frees the page (RG-16)', async () => {
    const c = CASES[0]
    await start(c)
    S.plan['presence/open-simulated'] = [{ refuse: 'NotAllowedError: a fresh click is needed' }, 'lost', 'ok']
    S.applyLost = false
    await c.trigger()
    await click('Use Touch ID')
    await dialogSays(UNREACHED, 'the prompt was expected to say "Nothing was sent: the server cannot be reached."')
    await click('Cancel')
    noAction(c.action)
    await c.trigger()
    await requested(c.action)
  }],
  ['a cancelled Touch ID is said, with the words of the browser (RG-22)', async () => {
    const c = CASES[0]
    await start(c, null, { sandbox: false })
    await p.evaluate(() => { window.__touch = 'cancel' })
    await c.trigger()
    await click('Cancel')
    await says(/Nothing was sent: [^]*Touch ID did not complete: The operation either timed out or was not allowed\./, '"Nothing was sent: " and the browser\'s message were expected')
    assert.doesNotMatch(await shown(), /Refused/)
    noAction(c.action)
    await p.evaluate(() => { window.__touch = 'ok' })
    await c.trigger()
    await until(() => sentTo('presence/open').length === 1, 'the next click was expected to open the window (RG-07)')
  }],
  ['a cancelled critical proof is said, nothing is authorized (RG-10)', async () => {
    await onCard('CRIT')
    await p.evaluate(() => { window.__touch = 'cancel' })
    await click(AUTHORIZE_CRIT)
    await click('Use Touch ID')
    await dialogSays(CANCELLED, 'the prompt was expected to say "Nothing was sent: …"')
    await click('Cancel')
    await says(CANCELLED, 'the cancel was expected to be said after the prompt closed')
    assert.doesNotMatch(await shown(), /Refused|\bAuthorized\b/)
    noAction('pilot/agents.gesture.grant')
  }],
  ['the server is down at the critical proof: not sent, not unknown (RG-10)', async () => {
    await onCard('CRIT')
    S.plan['presence/challenge'] = 'lost'
    S.applyLost = false
    await click(AUTHORIZE_CRIT)
    await click('Use Touch ID')
    await dialogSays(UNREACHED, 'the prompt was expected to say "Nothing was sent: the server cannot be reached."')
    await click('Cancel')
    noAction('pilot/agents.gesture.grant')
    await move('#/cockpit?g=G1')
    await click('Mark done')
    await requested('pilot/agents.gesture.done')
  }],
  ['a cancelled production confirmation is said (RG-22)', async () => {
    await onCard('PROD')
    await click('Authorize')
    await until(() => has('dialog input[data-autofocus]'), 'the typed confirmation was expected')
    await click('Cancel')
    await says(/Nothing was sent: \S/, '"Nothing was sent: " and a reason were expected')
    noAction('pilot/agents.gesture.grant')
  }],
  ['an authorization with a lost answer: proof and confirmation once, never "Authorized" nor "Refused" (RG-10)', async () => {
    await onCard('BOTH')
    S.plan['pilot/agents.gesture.grant'] = 'lost'
    await click(AUTHORIZE_CRIT)
    await fill('dialog input[data-autofocus]', 'db')
    await click('Authorize')
    await click('Use Touch ID')
    await unknownOnce('pilot/agents.gesture.grant', { input: { id: 'BOTH', fingerprint: 'f-BOTH' }, seen: { fingerprint: 'f-BOTH' }, confirm: 'db', proof: PROOF })
    assert.deepEqual(sentTo('presence/challenge').map((x) => x.body), [{ purpose: 'go', id: 'BOTH', fingerprint: 'f-BOTH' }])
    assert.equal(await p.evaluate(() => window.__asked), 1, 'the second Touch ID is asked once')
    assert.equal(await has('dialog input[data-autofocus]'), false, 'the confirmation is not asked again')
  }],
  // a silent `done` on G1 holds the page, then each function is tried on another screen
  ...CASES.map((c) => [`${c.fn}: with another action running, not sent and said; free once it ends`, async () => {
    // `decide` lives on a `g` route: hold the page from a screen with no panel
    const [holder, hash, hold] = c.fn === 'decide' ? ['agents.session.stop', '#/agents', () => click('Stop session', 'alpha')] : ['pilot/agents.gesture.done', '#/cockpit?g=G1', MARK_DONE]
    S = { ...fresh(), open: true, plan: { [holder]: ['silent', 'ok'] } }
    await goto(hash)
    await hold()
    await requested(holder)
    await move(c.held ?? c.hash)
    const before = sentTo(c.action).length
    await c.prepare?.()
    await c.trigger()
    await says(HELD, '"Nothing was sent: another action is running." was expected')
    assert.equal(sentTo(c.action).length, before, `no ${c.action} request may leave (RG-01)`)
    S.held.forEach((end) => end())
    await sleep(500)
    await c.trigger()
    await requested(c.action, before + 1)
  }]),
]

// ---- the limit (RG-23 to RG-25) ----

const waited = async (ms = 120000) => assert.ok((await p.evaluate(() => window.__waits)).includes(ms), `a limit of ${ms} ms was expected to be asked (RG-23)`)
const shorten = (part) => p.evaluate((part) => { window.__short = { [part]: 600 } }, part)
const limitSteps = [
  ...CASES.map((c) => [`${c.fn}: a silent write is unknown after 120 s, and the page is free while the reads that follow hang`, async () => {
    await start(c, 'silent')
    await shorten(c.action)
    await c.trigger()
    await requested(c.action)
    // from here the reads the page would wait for never answer, and keep their real limit: only a page that does not wait for them is free
    S.muteAfterWrite = S.mute = followUp(c.read)
    await unknownOnce(c.action, c.body)
    await waited()
    if (c.fn === 'decide') { S.mute = NONE; S.muteAfterWrite = null; dropMuted(); for (const end of S.held.splice(0)) end() } // an approval first reads its document again (ST-239 R-4)
    await c.trigger()
    await requested(c.action, 2)
  }]),
  ['a window step that never answers is "Nothing was sent", and the page is free (RG-23)', async () => {
    const c = CASES[0]
    await start(c)
    S.plan['presence/open-simulated'] = ['silent', 'ok']
    await shorten('presence/open-simulated')
    await c.trigger()
    await says(/Nothing was sent: \S/, '"Nothing was sent: …" was expected at the limit')
    assert.ok(!(await shown()).includes(UNKNOWN), 'a window step is never unknown')
    await waited()
    noAction(c.action)
    await c.trigger()
    await requested(c.action)
  }],
  ['an answer that comes after the limit changes nothing (RG-25)', async () => {
    const c = CASES[0]
    await start(c, 'late')
    await shorten(c.action)
    await c.trigger()
    await says(UNKNOWN, 'the unknown outcome was expected at the limit, before the late answer')
    await sleep(1800)
    assert.ok((await shown()).includes(UNKNOWN), 'the words are still the unknown ones')
    assert.doesNotMatch(await shown(), /Done\.|Already answered|Refused/)
    assert.equal(sentTo(c.action).length, 1)
  }],
  ['Touch ID that never settles is "Nothing was sent", and the page is free (RG-23)', async () => {
    const c = CASES[0]
    await start(c, null, { sandbox: false })
    await p.evaluate(() => {
      window.__shortMs = { 65000: 600 }
      window.__get = navigator.credentials.get
      navigator.credentials.get = (o) => new Promise((_, no) => o.signal?.addEventListener('abort', () => no(o.signal.reason)))
    })
    await c.trigger()
    await says(/Nothing was sent: Touch ID did not complete/, '"Nothing was sent: …" was expected at the Touch ID limit')
    await waited(65000)
    noAction(c.action)
    await p.evaluate(() => { navigator.credentials.get = window.__get })
    await c.trigger()
    await requested(c.action)
  }],
]

/** On a page whose reads of the catalogue are shortened from the load. */
const silentReadSteps = [
  ['a silent read shows the service as down (RG-23)', async () => {
    S = { ...fresh(), mute: ALL }
    await p.goto('#/cockpit') // no chip here: presence is never answered
    await until(() => has('[data-offline]'), 'the "Offline" mark was expected')
    await waited()
  }],
]

/** Marks any moment the page showed the service as down. */
const watchOffline = () => p.evaluate(() => {
  window.__off = false
  new MutationObserver(() => { if (document.querySelector('[data-offline]')) window.__off = true }).observe(document.body, { subtree: true, childList: true, attributes: true })
})
const wentOffline = () => p.evaluate(() => window.__off || !!document.querySelector('[data-offline]'))

/** On a page whose wait for a change is shortened from the load. */
const quietSteps = [
  ['a quiet store: the wait is asked again at its limit, the page stays live and reads nothing (RG-23)', async () => {
    S = { ...fresh(), quiet: true }
    await goto('#/cockpit')
    await watchOffline()
    await sleep(400)
    const reads = () => S.sent.filter((x) => x.action !== 'prs.version').length
    const before = reads()
    await until(() => S.polls >= 4, () => `the wait was expected to be sent 4 times, the stub got ${S.polls}`)
    assert.equal(await wentOffline(), false, 'the page never leaves "answering"')
    assert.equal(reads(), before, 'no other read is sent')
    await waited()
  }],
]

// ---- overlapping reads, a held page, a long run (RG-23, RG-24) ----

/** A lost `done` on G1 whose re-read is held, then `done` on G2 accepted and shown, then the first read ends. */
const reversed = (fail) => async () => {
  S = { ...fresh(), open: true, plan: { 'pilot/agents.gesture.done': ['lost', 'ok'] } }
  await goto('#/cockpit?g=G1')
  await watchOffline()
  S.plan['agents.gesture.show'] = ['silent', 'ok']
  await MARK_DONE()
  await says(UNKNOWN, 'the unknown outcome was expected')
  await until(() => S.held.length === 1, 'the first re-read was expected to be held')
  await move('#/cockpit?g=G2')
  await MARK_DONE()
  await requested('pilot/agents.gesture.done', 2)
  const open = async () => { await move('#/cockpit'); await move('#/cockpit?g=G2'); await sleep(300) }
  await sleep(800)
  await open()
  assert.equal(await button('Mark done'), null, 'the second action is shown')
  S.held.forEach((end) => end(fail))
  await sleep(800)
  await open()
  assert.equal(await button('Mark done'), null, 'the newer state stays (RG-24)')
  assert.equal(await wentOffline(), false, 'the page stays live')
}

const overlapSteps = [
  ['two reads in reverse order: the older one is dropped (RG-24)', reversed(false)],
  ['two reads in reverse order: the older one fails, the page stays live (RG-24)', reversed(true)],
  ['after a success whose re-read hangs, the next action is held at once and accepted within about 6 s (RG-24)', async () => {
    S = { ...fresh(), open: true }
    await goto('#/cockpit?g=G1')
    S.muteAfterWrite = ALL
    await MARK_DONE()
    await requested('pilot/agents.gesture.done')
    const sentAt = Date.now()
    await move('#/cockpit?g=G2')
    await MARK_DONE()
    await says(HELD, '"Nothing was sent: another action is running." was expected')
    assert.equal(sentTo('pilot/agents.gesture.done').length, 1)
    await sleep(5500 - (Date.now() - sentAt))
    await MARK_DONE()
    await requested('pilot/agents.gesture.done', 2)
    assert.ok(Date.now() - sentAt < 7000, 'the page was held too long')
  }],
  ['eight refused plain writes leave one wait at most, and the ninth arrives (RG-23)', async () => {
    S = { ...fresh(), quiet: true, plan: { 'plan.capacity.set': { refuse: NO } } }
    await goto('#/cockpit')
    for (let n = 1; n <= 8; n++) {
      await click('More capacity, employer')
      await requested('plan.capacity.set', n)
      await sleep(250)
    }
    await until(() => S.hanging.size <= 1, () => `one wait at most was expected, the stub holds ${S.hanging.size}`)
    await click('More capacity, employer')
    await requested('plan.capacity.set', 9)
  }],
]

// ---- what the pilot typed (RG-12) ----

const one = (selector) => [[selector, 'sharper words']]
/** `open` brings the form up if it is gone; `send` presses its button; `closes`: on success the form only has to close. */
const form = (name, f) => ({ name, send: async () => submit(f.fields[0][0]), pressAgain: () => submitOf(f.fields[0][0], true), ...f })
const present = (f) => has(f.fields[0][0])
const openIf = (f, fn) => async () => { if (!(await present(f))) await fn() }
const byButton = (label) => ({ send: () => click(label), pressAgain: () => button(label, '', true) })

const STEP = { fields: one('[aria-label="Add a sub-step"]'), hash: '#/cockpit?g=SUB', action: 'pilot/agents.gesture.sub-add', body: { input: { id: 'SUB', text: 'sharper words' }, seen: { fingerprint: 'f-SUB' } }, ...byButton('Add') }
const REFUSAL = { fields: [['dialog label input', 'sharper words']], hash: '#/cockpit?g=G1', action: 'pilot/agents.gesture.send-back', body: { input: { id: 'G1', note: 'sharper words' }, seen: { fingerprint: 'f-G1' } }, closes: true, ...byButton('Refuse') }
const NOTE = '[role=group][aria-label="Send back"] textarea'
const noteButton = (press) => p.evaluate((press) => {
  const b = [...document.querySelectorAll('[role=group][aria-label="Send back"] button')].find((x) => x.textContent === 'Send back')
  if (!b) return null
  if (press && !b.disabled) b.click()
  return { off: b.disabled }
}, !!press)
const VERB = { fields: one(NOTE), hash: '#/agents', action: 'pilot/agents.chantier.reopen', body: { input: { chantier: 'st-900', rev: 3, cites: [], project: 'p', note: 'sharper words' } },
  send: async () => { await until(async () => (await noteButton())?.off === false, 'the send button of the note was expected'); await noteButton(true) }, pressAgain: () => noteButton(true) }
const CAPTURE = { fields: one('#friction-text'), hash: '#/inbox', action: 'inbox.add', body: { text: 'sharper words', kind: 'friction', screen: 'inbox' } }
const REFINE = { fields: one('#refine-text'), hash: '#/inbox', open: true, action: 'pilot/inbox.edit', body: { input: { id: 'f3', text: 'sharper words' } }, closes: true }
const PROPOSE = { fields: one('#propose-text'), hash: '#/inbox', open: true, action: 'inbox.propose', body: { id: 'f4', to: 'backlog', text: 'sharper words' }, closes: true,
  setup: () => S.frictions.push(friction('f4', 'delta', { proposal_at: 1, proposal_to: 'backlog', proposal_text: 'delta' })) }
const LINK = { fields: [['[aria-label="Story or PR"]', 'ST-90']], hash: '#/inbox', open: true, action: 'pilot/inbox.edit', body: { input: { id: 'f3', ref: 'ST-90' } } }
const AGENDA = { fields: one('[aria-label="New task"]'), hash: '#/agenda', action: 'plan.add', body: { title: 'sharper words', project: 'p' } }
const PROJECT = { fields: one('[aria-label="New task"]'), hash: '#/project/p', action: 'plan.add', body: { title: 'sharper words', project: 'p' } }
const LAUNCH = { fields: [['form label:nth-child(1) input', '/r/p'], ['form label:nth-child(2) input', 'st-900'], ['form label:nth-child(3) input', 'codeur']], hash: '#/agents', action: 'agents.session.launch', body: { repo: '/r/p', chantier: 'st-900', role: 'codeur' }, closes: true }
const SAY_TO_AGENT = { fields: [[MESSAGE, 'hello']], hash: '#/cockpit', open: true, action: 'pilot/agents.session.send', body: { input: { id: 's9', text: '[ref: cockpit]\nhello' } }, setup: () => Object.assign(S, WITH_AGENT), ...byButton('Send') }

const FORMS = [
  form('panel, add a sub-step', { ...STEP, show: openIf(STEP, async () => {}) }),
  form('panel, refusal note', { ...REFUSAL, show: openIf(REFUSAL, () => click('Refuse')) }),
  form('verb bar note', { reopens: true, ...VERB, show: openIf(VERB, () => click('Send back')) }),
  form('inbox, add', { ...CAPTURE, show: openIf(CAPTURE, () => click('Note a friction')) }),
  form('inbox, refine', { ...REFINE, show: openIf(REFINE, () => click('Refine', 'gamma')) }),
  form('inbox, edit the proposal', { ...PROPOSE, show: openIf(PROPOSE, async () => { await click('More actions', 'delta'); await click('Edit') }) }),
  form('inbox, link a group', { ...LINK, show: openIf(LINK, async () => {
    await until(() => has('input[aria-label="Select"]'), 'the refine list was expected')
    await p.evaluate(() => { const c = [...document.querySelectorAll('li')].find((li) => li.textContent.includes('gamma')).querySelector('input[aria-label="Select"]'); if (!c.checked) c.click() })
  }) }),
  form('agenda, new task', { ...AGENDA, show: openIf(AGENDA, async () => {}) }),
  form('project, new task', { ...PROJECT, show: openIf(PROJECT, async () => {}) }),
  form('session launch', { ...LAUNCH, show: openIf(LAUNCH, () => click('Start a session')) }),
  form('message to the agent', { ...SAY_TO_AGENT, show: openIf(SAY_TO_AGENT, () => click('Agent')) }),
]

/** Opens the form, types, sends; the stub answers `mode` and changes nothing but on success. */
const typed = async (f, mode) => {
  S = { ...fresh(), open: !!f.open, applyLost: false }
  f.setup?.()
  S.plan[f.action] = [mode, 'ok']
  await goto(f.hash)
  await f.show()
  for (const [selector, value] of f.fields) await fill(selector, value)
  await f.send()
  await requested(f.action)
  assert.deepEqual(sentTo(f.action)[0].body, f.body, `the body of ${f.action} (RG-14)`)
}
const kept = async (f) => {
  await sleep(500)
  if (!f.reopens) assert.ok(await present(f), 'the form was expected to stay open (RG-12)')
  await f.show()
  await until(() => present(f), 'the form was expected to be open, or to open again')
  for (const [selector, value] of f.fields) assert.equal(await valueOf(selector), value, `${selector} was expected to keep what was typed (AC-5)`)
}
const typedSteps = FORMS.flatMap((f) => [
  [`${f.name}: the text is kept on a lost answer`, async () => {
    await typed(f, 'lost')
    await says(UNKNOWN, 'the unknown outcome was expected')
    await kept(f)
    assert.equal(sentTo(f.action).length, 1)
  }],
  [`${f.name}: the text is kept on a refusal`, async () => {
    await typed(f, { refuse: NO })
    await says(NO, 'the refusal was expected')
    await kept(f)
    assert.equal(sentTo(f.action).length, 1)
  }],
  [`${f.name}: cleared on success`, async () => {
    await typed(f, 'ok')
    await sleep(500)
    if (f.closes) return until(async () => !(await present(f)) || (await valueOf(f.fields[0][0])) === '', 'the form was expected to close')
    await f.show()
    await until(async () => (await valueOf(f.fields[0][0])) === '', `${f.fields[0][0]} was expected to be empty`)
  }],
  [`${f.name}: a second click while sending sends once, the button is off`, async () => {
    await typed(f, 'slow')
    await sleep(100)
    const again = await f.pressAgain()
    await sleep(900)
    assert.equal(sentTo(f.action).length, 1, `${f.action} is sent once`)
    assert.ok(!again || again.off, 'a form that stays open turns its button off while it sends (RG-12)')
  }],
])

const lateCapture = ['inbox, add: closed with Esc while sending and opened again, the late success does not close it', async () => {
  const f = FORMS.find((x) => x.action === 'inbox.add')
  await typed(f, 'slow')
  await p.press('Escape')
  await until(async () => !(await present(f)), 'Esc was expected to close the box')
  await f.show()
  await fill(f.fields[0][0], 'a second note')
  await sleep(1200) // past the late answer
  assert.equal(await valueOf(f.fields[0][0]), 'a second note', 'the new box stays open with what was typed')
  assert.equal(sentTo(f.action).length, 1)
}]

// ---- plain-route writes (RG-06) ----

const plainLost = async (action, body, hash, act, read) => {
  S = { ...fresh(), applyLost: false, plan: { [action]: 'lost' } }
  await goto(hash)
  await act()
  await unknownOnce(action, body)
  await readAfter(action, read)
}
const DECISION = (n) => `[aria-label="Decision for k-q${n}"]`
const lateTextSteps = [
  ['knowledge: what is typed in question 2 while the answer to question 1 is in flight stays (RG-12)', async () => {
    S = { ...fresh(), open: true, plan: { 'pilot/anvil.kg.question.answer': ['slow', 'ok'] } }
    await goto('#/knowledge')
    await fill(DECISION(1), 'first answer')
    await submit(DECISION(1))
    await requested('pilot/anvil.kg.question.answer')
    await fill(DECISION(2), 'second answer')
    await says('Answered.', 'the answer was expected to be accepted')
    await sleep(300)
    assert.equal(await valueOf(DECISION(2)), 'second answer')
    assert.equal(await valueOf(DECISION(1)), '', 'the answered field is emptied')
  }],
  ...[['agenda', AGENDA], ['project', PROJECT]].map(([name, f]) => [`${name}, add a task: what is typed while the previous add is in flight stays (RG-12)`, async () => {
    await typed(form(name, { ...f, show: async () => {} }), 'slow')
    await fill(f.fields[0][0], 'the next task')
    await sleep(1200)
    assert.equal(await valueOf(f.fields[0][0]), 'the next task')
  }]),
]

const plainSteps = [
  ['knowledge: a lost write says the unknown words and reads again', () => plainLost('anvil.kg.node.add', { class: 'decision', statement: 'sharper words', project: 'p' }, '#/knowledge', async () => {
    await fill('textarea[aria-label="Statement"]', 'sharper words')
    await submit('textarea[aria-label="Statement"]')
  }, 'actions').then(async () => assert.equal(await valueOf('textarea[aria-label="Statement"]'), 'sharper words', 'the statement is kept'))],
  ['compute summary: a lost write says the unknown words and reads again', () => plainLost('diff.summarize', { pr: PR, head: HEAD }, `#/review?m=live&sel=${encodeURIComponent(`pr:${PR}`)}`, () => click('Compute decision summary'), 'diff.summary')],
  ['cockpit capacity: a lost write says the unknown words and reads again', () => plainLost('plan.capacity.set', { date: TODAY, minutes: 390, environment: 'employer' }, '#/cockpit', () => click('More capacity, employer'), 'plan.capacity.show')],
]

// ---- sequences and the other writes (RG-10, RG-11, RG-20) ----

const repo = (path, more = {}) => ({ repo: path, name: path.slice(3), key: path.slice(3), trusted: false, state: 'none', knowledge: [], epics: [], dropped: [], ...more })
const onProject = async (setup, plan) => {
  S = { ...fresh(), setup, plan }
  await goto('#/project/p')
}
const trustAll = async () => { await click('Trust all and set up'); await click('Confirm and use Touch ID') }
const starts = () => S.sent.filter((x) => /^pilot\/agents\.(trust\.set|setup\.start)$/.test(x.action))
const chainStops = (answers, n) => async () => {
  await onProject([repo('/r/a'), repo('/r/b')], { 'pilot/agents.trust.set': answers })
  await trustAll()
  await requested('pilot/agents.trust.set', n)
  await says(UNKNOWN, 'the unknown outcome was expected')
  await sleep(500)
  assert.deepEqual(starts().map((x) => x.body.input.repo), ['/r/a', '/r/b'].slice(0, n), 'the chain stops at the first unknown outcome (AC-3)')
  assert.doesNotMatch(await shown(), /Refused|Nothing was sent/)
}

const chainGoes = async () => {
  S = { ...fresh(), setup: [repo('/r/a'), repo('/r/b')], sandbox: false }
  await goto('#/project/p')
  await watchSaid('Nothing was sent')
  await trustAll()
  await until(() => starts().length === 4, () => `two trusts and two starts were expected, the stub got ${starts().length}`)
  await sleep(500)
  assert.equal(await p.evaluate(() => window.__asked), 1, 'Touch ID is asked once')
  assert.equal(await p.evaluate(() => window.__said), false, 'no "Nothing was sent" (RG-22)')
}
/** The read that follows the load asks for the window's state, is held, and lands with "closed" once the window is open. */
const chainBeatsOldRead = async () => {
  await onProject([repo('/r/a'), repo('/r/b')], { presence: ['ok', 'silent', 'ok'], 'pilot/agents.trust.set': ['slow', 'ok'] })
  await until(() => S.held.length === 1, 'a read of the window was expected to be held')
  await trustAll()
  await requested('pilot/agents.trust.set')
  S.held.forEach((end) => end())
  await until(() => starts().length === 4, () => `two trusts and two starts were expected, the stub got ${starts().length}`)
}
/** Marks any moment the page showed `words`. */
const watchSaid = (words) => p.evaluate((words) => {
  window.__said = false
  new MutationObserver(() => { if (document.body.innerText.includes(words)) window.__said = true }).observe(document.body, { subtree: true, childList: true, characterData: true })
}, words)

const knowledge = (id, text) => ({ id, text, class: 'convention', files: [], state: 'pending' })
const review = async (plan) => {
  await onProject([repo('/r/a', { trusted: true, state: 'ended', knowledge: [knowledge('k-1', 'alpha'), knowledge('k-2', 'beta')] })], plan)
  for (const id of ['k-1', 'k-2']) {
    await until(() => has(`[aria-label="Validate ${id}"]`), 'the proposal was expected')
    await p.evaluate((i) => document.querySelector(`[aria-label="Validate ${i}"]`).click(), id)
  }
  await click('Validate 2 ticked')
}
const itemRow = (id) => p.evaluate((i) => { const b = document.querySelector(`[aria-label="Validate ${i}"]`); return { ticked: b.checked, text: b.closest('li').innerText } }, id)

const lostCard = (action, id, label, plan) => async () => {
  await onCard(id, { plan })
  await click(label)
  await unknownOnce(action, {})
}
const checkLive = (plan, recovers, refreshes) => async () => {
  await onCard('LOST', { plan })
  await click('Check live state')
  await requested('agents.exec.recover', recovers)
  await says(UNKNOWN, 'the unknown outcome was expected')
  await sleep(300)
  assert.equal(sentTo('anvil.source.refresh').length, refreshes)
  assert.doesNotMatch(await shown(), /Checked: |Refused|Nothing was sent/, '"Checked" needs both calls to succeed (RG-20)')
}

const DATE = '[aria-label="Target of M1"]'
const enterDate = async (mode) => {
  S = { ...fresh(), open: true, plan: { 'pilot/agents.roadmap.dates.set': mode } }
  await goto('#/roadmap')
  await fill(DATE, '2026-12-31')
  await p.evaluate((s) => document.querySelector(s).focus(), DATE)
  await p.press('Enter')
  await requested('pilot/agents.roadmap.dates.set')
}

const otherSteps = [
  ['setup chain: started with the window closed, every call leaves on one Touch ID (RG-22)', chainGoes],
  ['setup chain: goes on when an older read says the window is closed (RG-22)', chainBeatsOldRead],
  ['setup chain: stops when the first call gets no answer', chainStops(['lost'], 1)],
  ['setup chain: stops when a later call gets no answer', chainStops(['ok', 'lost'], 2)],
  ['replay setup: a lost start is unknown, never "Setup started"', async () => {
    await onProject([repo('/r/p', { trusted: true, state: 'ended' })], { 'pilot/agents.setup.start': 'lost' })
    await click('Replay setup')
    await unknownOnce('pilot/agents.setup.start', { input: { project: 'p', repo: '/r/p' } })
    assert.doesNotMatch(await shown(), /Setup started/)
  }],
  ['validate: an unknown item says so and is unticked, a refused one stays ticked, the other items go (RG-11)', async () => {
    await review({ 'anvil.kg.node.add': ['lost', { refuse: NO }] })
    await requested('anvil.kg.node.add', 2)
    await until(async () => (await itemRow('k-2')).text.includes(NO), 'the refused item was expected to say its refusal')
    assert.deepEqual(sentTo('anvil.kg.node.add').map((x) => x.body), [{ class: 'convention', statement: 'alpha', project: 'p' }, { class: 'convention', statement: 'beta', project: 'p' }])
    const lost = await itemRow('k-1')
    assert.match(lost.text, /may have been done|unknown|not confirmed|No readable answer/i, 'the lost item was expected to say that its outcome is unknown')
    assert.doesNotMatch(lost.text, /nothing was sent|refused|unreachable:/i)
    assert.equal(lost.ticked, false, 'an unknown item is unticked')
    assert.equal((await itemRow('k-2')).ticked, true, 'a refused item stays ticked')
    noAction('pilot/agents.setup.mark')
  }],
  ['validate: a lost mark reads "written, mark not confirmed"', async () => {
    await review({ 'pilot/agents.setup.mark': 'lost' })
    await requested('pilot/agents.setup.mark')
    await says('written, mark not confirmed', '"written, mark not confirmed" was expected')
    assert.deepEqual(sentTo('pilot/agents.setup.mark').map((x) => x.body), [{ input: { project: 'p', repo: '/r/a', applied: ['k-1', 'k-2'] } }])
  }],
  ['hand to an agent: a lost mark is "not confirmed", not "could not be marked" (RG-11)', async () => {
    S = { ...fresh(), open: true, plan: { 'pilot/inbox.triage': 'lost' }, applyLost: false }
    await goto('#/inbox')
    await click('More actions', 'alpha')
    await click('Hand to an agent')
    await submit('#hand-text')
    await requested('pilot/inbox.triage')
    await says(/not confirmed/i, 'the mark was expected to be said as not confirmed')
    assert.doesNotMatch(await shown(), /could not be marked|it stays new/)
    assert.deepEqual(sentTo('pilot/agents.story.draft').map((x) => x.body), [{ input: { text: 'alpha', repo: '/r/p' } }])
  }],
  ['removing a key: a lost answer is said (RG-20)', async () => {
    S = { ...fresh(), authenticators: [{ id: 'a1', label: 'Mac' }], plan: { 'presence/remove': 'lost' } }
    await goto('#/settings')
    await click('Remove')
    await click('Yes, remove')
    await unknownOnce('presence/remove', { id: 'a1' })
    await readAfter('presence/remove', 'presence')
  }],
  ['re-check a source: a lost answer is said (RG-20)', lostCard('anvil.source.refresh', 'STALE', 'Re-check', { 'anvil.source.refresh': 'lost' })],
  ['check live state: a lost first call is said, never "Checked" (RG-20)', checkLive({ 'agents.exec.recover': 'lost' }, 1, 0)],
  ['check live state: a lost second call is said, never "Checked" (RG-20)', checkLive({ 'anvil.source.refresh': 'lost' }, 1, 1)],
  ['closing the window: a lost answer is said (RG-20)', async () => {
    S = { ...fresh(), plan: { 'presence/close': 'lost' } }
    await goto('#/settings')
    await click('Touch ID window closed')
    await click('Close the Touch ID window')
    await unknownOnce('presence/close', {})
  }],
  ['a milestone date is sent once on Enter then leaving the field', async () => {
    await enterDate('ok')
    await sleep(600) // the answer and the read are in: only the page's memory of what it sent stops a second send
    await p.evaluate((s) => document.querySelector(s).blur(), DATE)
    await sleep(500)
    assert.deepEqual(sentTo('pilot/agents.roadmap.dates.set').map((x) => x.body), [{ input: { milestone: 'M1', target: '2026-12-31' } }])
  }],
  ['a refused milestone date: leaving the field sends nothing again, Enter does', async () => {
    await enterDate([{ refuse: NO }, 'ok'])
    await says(NO, 'the refusal was expected')
    await sleep(300)
    await p.evaluate((s) => document.querySelector(s).blur(), DATE)
    await sleep(500)
    assert.equal(sentTo('pilot/agents.roadmap.dates.set').length, 1, 'leaving the field sends nothing again (AC-3)')
    await p.evaluate((s) => document.querySelector(s).focus(), DATE)
    await p.press('Enter')
    await requested('pilot/agents.roadmap.dates.set', 2)
  }],
  ['a milestone date with a lost answer says so', async () => {
    await enterDate('lost')
    await says(UNKNOWN, 'the unknown outcome was expected')
  }],
]

// ---- run ----

const STEPS = [...functionSteps, ...windowSteps, ...lineSteps, ...notSentSteps, ...typedSteps, lateCapture, ...lateTextSteps, ...overlapSteps, ...plainSteps, ...otherSteps]
const ONLY = process.env.ANVIL_STEP

const started = {}
const dir = shots('lost-answer')
let failed = 0
let ran = 0
try {
  started.server = await serve()
  started.chrome = await launchChrome(findChrome())
  started.cdp = await connect(started.chrome.wsUrl)
  const open = async (...scripts) => {
    const page = await openPage(started.cdp, started.server.url, dir)
    await page.setViewport(1440, 900)
    for (const s of scripts) await page.addInitScript(s)
    return page
  }
  const run = async (page, steps) => {
    p = page
    for (const [name, fn] of steps.filter(([n]) => !ONLY || n.includes(ONLY))) {
      ran++
      try { await fn(); console.log(`ok   ${name}`) } catch (e) { failed++; console.log(`FAIL ${name}: ${String(e.message).split('\n')[0]}`) }
      await p.evaluate(() => { location.href = 'about:blank' }).catch(() => {}) // drop the step's pending requests before the next state
      await sleep(100)
    }
    await p.close()
  }
  await run(await open(INIT), STEPS)
  await run(await open(INIT, LIMITS), limitSteps)
  await run(await open(INIT, LIMITS, short({ '/api/actions': 600 })), silentReadSteps)
  await run(await open(INIT, LIMITS, short({ '/api/changes': 600 })), quietSteps)
} finally { await cleanup(started) }
if (!ran) (failed++, console.log(`no step matches ${ONLY}`))
if (failed) console.log(`${failed} step(s) failed`)
else console.log('PASS ST-214 lost answer')
process.exitCode = failed ? 1 : 0
