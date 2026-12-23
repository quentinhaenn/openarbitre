// ST-223. Run after the UI build: the pilot's review of a decision against a stubbed service whose answers follow the engine's declared outputs.
// Page contract: `[data-state=to_review|accepted|rejected|stale|asked|answered]` on the verdict part of `article#dec-<id>` and on its ranked row.
// `--gate` runs the refused merge alone: its rows are RG-ST223-19, the engine does not serve them yet.
import { cleanup, connect, findChrome, launchChrome, openPage, shots } from './check.mjs'
import { existsSync, readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const DIST = fileURLToPath(new URL('../../dist/', import.meta.url))
const FIX = new URL('../../../diff/tests/fixtures/report/', import.meta.url)
const fixture = (n) => JSON.parse(readFileSync(new URL(`${n}.json`, FIX), 'utf8'))
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.png': 'image/png' }

const report = fixture('ex2-deterministic-complete')
const comparison = fixture('comparison-f476')
const LOC = `${report.repo}#${report.pr}`
const HEAD = report.head
const [dec] = report.decisions
const SEL = `#/review?sel=${encodeURIComponent(`pr:${LOC}`)}`
const DEC = `${SEL}&g=${encodeURIComponent(dec.id)}`
const UNREADABLE = `the review-log record ${dec.id}/5 cannot be read`

const fresh = () => ({
  state: 'to_review', revision: 'r1', reason: undefined,
  actions: undefined, // overrides what the engine would allow
  extra: [], // carriers with no live decision: withdrawn, objection
  requests: [],
  version: 3,
  unreadable: false,
  lost: false, // the next write is cut before its answer
  rows: null, // the refusals a merge answers with
  overridden: false,
  mergeId: undefined, // a refusal of the merge by another id
  into: 'main',
  current: 'rep-1', // the report the engine holds current; the page shows rep-1
  summary: [],
  noReviews: false,
  reports: 0,
  sent: [], // [action, input] of every write
  asked: [], // every action requested
  merges: [],
})
let S = fresh()

const act = (verdict, reason_required = false) => ({ verdict, reason_required, note: '' })
// request.rs, allowed_actions
const allowed = (state) => [...(state === 'accepted' ? [] : [act('accepted')]), ...(state === 'rejected' ? [] : [act('rejected', true)]), act('clarification_requested')]
const carriers = () => [
  ...(S.state === 'rejected' ? [{ kind: 'decision', id: dec.id, actions: allowed('rejected'), review_revision: S.revision, at: 1, reason: S.reason }] : []),
  ...S.extra,
]
// diff_review.rs, reviews
const reviews = () => {
  const base = { pr: LOC, review_version: S.version, analysed: true, head: HEAD, report: S.current }
  if (S.unreadable) return { ...base, unreadable: UNREADABLE, rejections: { state: 'unknown', reason: UNREADABLE } }
  const row = { id: dec.id, review_revision: S.revision, state: S.state, held: [], changed: [], actions: S.actions ?? allowed(S.state), ...(S.reason ? { verdict: 'rejected', reason: S.reason, at: 1 } : {}) }
  return { ...base, decisions: [row], rejections: { state: 'known', carriers: carriers() }, requests: S.requests, blocks: [] }
}

const PILOT = ['prs.merge', 'diff.verdict', 'diff.ask', 'diff.objection.resolve', 'diff.override']
const ACTIONS = ['prs.list', 'prs.account.list', 'prs.version', 'prs.refresh', 'anvil.project.list', 'anvil.module.list', 'diff.report', 'diff.summary', 'diff.summarize', 'diff.excerpt', 'diff.reviews', 'diff.gate', ...PILOT]
const refuse = (id, message, data) => ({ ok: false, error: { id, message, ...(data ? { data } : {}) } })
// RG-ST223-17: an override is not counted in the version
const wrote = (action, input, out) => (S.sent.push([action, input]), action === 'diff.override' || S.version++, { ...out, review_version: S.version })
const answer = (action, input) => {
  switch (action) {
    case 'actions': return { actions: ACTIONS.map((name) => ({ name, pilot_only: PILOT.includes(name) })) }
    case 'anvil.module.list': return { modules: ['prs', 'diff', 'anvil'].map((id) => ({ id, enabled: true })) }
    case 'presence': return { open: false, authenticators: [], minutes: 15, sandbox: true }
    case 'presence/open-simulated': return { secret: 's' }
    case 'anvil.project.list': return { projects: [{ name: 'p', environment: 'personal', repos: ['/r/anvil'] }] }
    case 'prs.account.list': return { accounts: [{ environment: 'personal', login: 'me' }] }
    case 'prs.version': return { fetched_at: Date.now(), snapshot_version: 1, status: 'ok' }
    case 'agents.session.list': return { sessions: [] }
    case 'prs.refresh': return { environment: 'personal', status: 'ok' }
    case 'prs.list': return { environment: input.environment, viewer: 'me', truncated: false, fetched_at: Date.now(), snapshot_version: 1, status: 'ok', prs: [{ locator: LOC, title: 'Nextest configuration', head_ref: 'work', base: S.into, head: HEAD, state: 'open', checks: 'success', items: [{ name: 'ci', state: 'success' }], roles: [], updated_at: '2026-12-22T00:00:00Z' }] }
    case 'diff.report': S.reports++; return { report, comparison, id: 'rep-1' }
    case 'diff.summary': return { base: report.base.resolved, head: input.head, verdict: 'pass', rules: [], zones: [], zones_lowered: [], base_refused: false, freshness: 'current', decisions: S.summary }
    case 'diff.reviews': return S.noReviews ? refuse('store_busy', 'the store is busy') : reviews()
    case 'diff.excerpt': {
      const start = Math.max(1, input.start - input.context)
      const end = input.end + input.context
      return { ref: input.ref, path: input.path, side: input.side, range: { start: input.start, end: input.end }, window: { start, end }, lines: Array.from({ length: end - start + 1 }, (_, i) => ({ line: start + i, text: `line ${start + i}`, in_range: true })) }
    }
    case 'pilot/diff.verdict': {
      const i = input.input
      if (i.verdict === 'acknowledged') S.extra = S.extra.filter((c) => c.id !== i.decision)
      else (S.state = i.verdict, S.reason = i.reason)
      return wrote('diff.verdict', i, { decision: i.decision, verdict: i.verdict })
    }
    case 'pilot/diff.ask': {
      const i = input.input
      S.state = 'clarification_requested'
      S.requests = [{ id: 'q-1', target: { decision: i.decision, review_revision: i.review_revision }, question: i.question, at: 2, open: true, answers: [] }]
      return wrote('diff.ask', i, { request: 'q-1' })
    }
    case 'pilot/diff.objection.resolve': {
      S.extra = S.extra.filter((c) => c.id !== input.input.objection)
      return wrote('diff.objection.resolve', input.input, { objection: input.input.objection, outcome: input.input.outcome })
    }
    case 'pilot/diff.override': {
      S.overridden = true
      return wrote('diff.override', input.input, { codes: input.input.codes })
    }
    case 'pilot/prs.merge':
      S.merges.push(input.input)
      if (S.mergeId) return refuse(S.mergeId, 'layers')
      return S.rows && !S.overridden ? refuse('merge_refused', 'the merge is refused', { pr: LOC, rows: S.rows }) : { decision_check: 'checked', locator: LOC, merge_sha: 'e'.repeat(40) }
    default: return refuse('unknown_action', action)
  }
}

const serve = async () => {
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, 'http://x')
    if (url.pathname === '/api/changes') {
      if (url.searchParams.get('since') !== '0') return void setTimeout(() => (res.writeHead(204), res.end()), 1000)
      return res.end(JSON.stringify({ ok: true, data: { generation: 1 } }))
    }
    if (url.pathname.startsWith('/api/')) {
      let body = ''
      for await (const c of req) body += c
      const action = url.pathname.slice(5)
      S.asked.push(action.replace('pilot/', ''))
      if (S.lost && action.startsWith('pilot/')) {
        S.sent.push([action.slice(6), JSON.parse(body).input])
        return (res.writeHead(200, { 'Content-Length': 100 }), res.write('{', () => res.destroy())) // cut after the headers: with no byte at all, Chrome sends it again
      }
      const d = answer(action, JSON.parse(body || url.searchParams.get('input') || '{}'))
      res.setHeader('Content-Type', 'application/json')
      return res.end(JSON.stringify(d.ok === false ? d : { ok: true, data: d }))
    }
    const file = normalize(join(DIST, url.pathname === '/' ? 'index.html' : url.pathname))
    const ok = file.startsWith(normalize(DIST)) && existsSync(file)
    res.writeHead(ok ? 200 : 404, { 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream' })
    res.end(ok ? readFileSync(file) : '')
  })
  await new Promise((r) => server.listen(0, '127.0.0.1', r))
  return { url: `http://localhost:${server.address().port}`, close: () => new Promise((r) => { server.close(r); server.closeAllConnections() }) }
}

const started = {}
const failed = []
let count = 0
try {
  started.server = await serve()
  started.chrome = await launchChrome(findChrome())
  started.cdp = await connect(started.chrome.wsUrl)
  const p = await openPage(started.cdp, started.server.url, shots('review-decisions'))
  await p.setViewport(1440, 900)

  const wait = async (fn, why, arg) => assert.ok(await p.waitFor(fn, 3000, arg), why)
  const text = (sel) => p.evaluate((s) => document.querySelector(s)?.textContent ?? '', sel)
  /** A button by its accessible name; `null` when there is none. */
  const button = (name) => p.evaluate((n) => { const b = [...document.querySelectorAll('button')].find((x) => (x.getAttribute('aria-label') ?? x.textContent) === n); return b ? { off: b.disabled } : null }, name)
  const press = async (name) => {
    await wait((n) => [...document.querySelectorAll('button')].some((x) => (x.getAttribute('aria-label') ?? x.textContent) === n && !x.disabled), `the button "${name}" is offered`, name)
    await p.evaluate((n) => [...document.querySelectorAll('button')].find((x) => (x.getAttribute('aria-label') ?? x.textContent) === n && !x.disabled).click(), name)
  }
  /** The field whose label starts with `label`, or that carries it as its accessible name. */
  const field = (label, value) => p.evaluate(({ label, value }) => {
    const i = document.querySelector(`[aria-label="${label}"]`) ?? [...document.querySelectorAll('label')].find((x) => x.textContent.startsWith(label))?.querySelector('input, textarea')
    if (!i) return null
    if (value === null) return i.value
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(i), 'value').set.call(i, value)
    i.dispatchEvent(new Event('input', { bubbles: true }))
    return i.value
  }, { label, value: value ?? null })
  const type = async (label, value) => {
    await wait((l) => !!document.querySelector(`[aria-label="${l}"]`) || [...document.querySelectorAll('label')].some((x) => x.textContent.startsWith(l)), `the field "${label}"`, label)
    await field(label, value)
  }
  const goto = async (hash) => (await p.goto('#/review'), await p.goto(hash))
  const openDec = async (state = {}) => {
    S = { ...fresh(), ...state }
    await goto(DEC)
    await wait(() => !!document.querySelector('article .verdict'), 'the decision is open')
  }
  const openSummary = async () => (await goto(SEL), await wait(() => !!document.querySelector('[data-level=summary] .purpose a'), 'the summary'))
  const stateIs = (state) => wait(({ id, state }) => document.querySelector(`#${CSS.escape(`dec-${id}`)} [data-state]`)?.dataset.state === state, `the decision reads ${state}`, { id: dec.id, state })
  const openSources = () => p.evaluate(async () => {
    for (const b of document.querySelectorAll('article .evd .evb')) { b.click(); await new Promise((r) => setTimeout(r, 200)) }
  })
  const blockers = (re, why) => wait((s) => new RegExp(s).test(document.querySelector('[data-blocker]')?.textContent ?? ''), why, re.source)
  const mergeButton = () => p.evaluate(() => [...document.querySelectorAll('[data-merge] button')].find((b) => b.textContent === 'Merge')?.disabled ?? null)

  const merged = async (n) => {
    for (let i = 0; i < 30 && S.merges.length < n; i++) await new Promise((r) => setTimeout(r, 100))
    assert.equal(S.merges.length, n, 'the merge is asked')
  }

  const gateOnly = process.argv.includes('--gate')
  const it = async (name, fn, gate = false) => {
    if (gateOnly !== gate) return
    count++
    try {
      await fn()
      assert.equal(S.asked.includes('diff.review'), false, 'diff.review is never called')
      console.log('PASS', name)
    } catch (e) {
      failed.push(name)
      console.log('FAIL', name, '|', e.message.split('\n')[0])
    }
  }
  const verdictSent = (more) => ['diff.verdict', { pr: LOC, head: HEAD, decision: dec.id, review_revision: 'r1', ...more }]

  await it('accept waits for the sources, then sends the verdict and shows it', async () => {
    await openDec()
    await stateIs('to_review')
    assert.equal((await button('Accept decision 1'))?.off, true, 'locked before the sources')
    await openSources()
    await press('Accept decision 1')
    await stateIs('accepted')
    assert.deepEqual(S.sent, [verdictSent({ verdict: 'accepted' })])
  })

  await it('a refusal with its reason shows on the decision and among the blockers, merge off; the pilot lifts it', async () => {
    await openDec()
    await press('Refuse decision 1')
    await type('Why you refuse', 'too wide')
    await press('Record refusal of decision 1')
    await stateIs('rejected')
    assert.deepEqual(S.sent, [verdictSent({ verdict: 'rejected', reason: 'too wide' })])
    assert.match(await text('article .verdict'), /too wide/)
    await openSummary()
    await blockers(/too wide/, 'the refusal is a blocker')
    await wait((id) => { const a = document.querySelector(`a[data-dec="${CSS.escape(id)}"]`); return (a?.closest('li')?.querySelector('[data-state]') ?? a?.closest('[data-state]'))?.dataset.state === 'rejected' }, 'the ranked row says refused', dec.id)
    assert.equal(await mergeButton(), true, 'merge is off')
    await goto(DEC)
    await wait(() => !!document.querySelector('article .verdict [data-state]'), 'the decision and its verdict are back')
    await openSources()
    await press('Accept decision 1')
    await stateIs('accepted')
    await openSummary()
    await wait(() => !/too wide/.test(document.querySelector('[data-blocker]').textContent), 'lifted')
    assert.equal(await mergeButton(), false, 'merge is on again')
    await press('Merge')
    await merged(1)
    assert.deepEqual([S.merges[0].report, S.merges[0].review_version], ['rep-1', 5], 'RG-22: what the pilot saw, after both verdicts')
  })

  await it('only what the engine allows is offered', async () => {
    await openDec({ actions: [] })
    await stateIs('to_review')
    await openSources()
    for (const name of ['Accept decision 1', 'Refuse decision 1', 'Ask about decision 1']) assert.notEqual((await button(name))?.off, false, `${name} is not offered`)
    await openDec({ state: 'accepted', actions: [act('clarification_requested')] })
    await stateIs('accepted')
    await wait(() => [...document.querySelectorAll('button')].some((b) => b.getAttribute('aria-label') === 'Ask about decision 1' && !b.disabled), 'asking is allowed')
    assert.notEqual((await button('Refuse decision 1'))?.off, false)
  })

  await it('stale is said as stale', async () => {
    await openDec({ state: 'stale' })
    await stateIs('stale')
  })

  await it('a question is sent, shows as asked, then answered with the question and its answer', async () => {
    await openDec()
    await press('Ask about decision 1')
    await type('Your question', 'why thirty?')
    await press('Send question on decision 1')
    await stateIs('asked')
    assert.deepEqual(S.sent, [['diff.ask', { pr: LOC, head: HEAD, decision: dec.id, review_revision: 'r1', question: 'why thirty?', fragments: [] }]])
    assert.match(await text('article .verdict'), /why thirty\?/)
    S.state = 'to_review'
    S.requests = [{ ...S.requests[0], open: false, answers: [{ event: 'e1', responder: 's-1', text: 'the CI limit', applicable: true, at: 3 }] }]
    await openSummary()
    await goto(DEC)
    await stateIs('answered')
    assert.match(await text('article .verdict'), /why thirty\?/)
    assert.match(await text('article .verdict'), /the CI limit/)
  })

  await it('a lost answer keeps the typed reason and says the result is unknown; nothing is sent twice', async () => {
    await openDec()
    await press('Refuse decision 1')
    await type('Why you refuse', 'too wide')
    S.lost = true
    await press('Record refusal of decision 1')
    await wait(() => /this may have been done/.test(document.querySelector('article .verdict').textContent), 'the outcome is unknown')
    assert.equal(await field('Why you refuse'), 'too wide')
    assert.equal(S.sent.length, 1)
  })

  await it('unreadable records are said, never shown as no decision, and merge is off', async () => {
    await openDec({ unreadable: true })
    await wait((s) => document.querySelector('article .verdict').textContent.includes(s), 'the verdict part says it', UNREADABLE)
    assert.equal(await p.evaluate(() => !!document.querySelector('article [data-state]')), false, 'no state is claimed')
    assert.notEqual((await button('Accept decision 1'))?.off, false)
    await openSummary()
    await blockers(new RegExp(UNREADABLE), 'a blocker')
    assert.equal(await mergeButton(), true)
  })

  await it('a refusal on a withdrawn decision is acknowledged', async () => {
    S = { ...fresh(), extra: [{ kind: 'withdrawn', id: 'gone', actions: [act('acknowledged')], review_revision: 'r0', at: 1, reason: 'wrong file' }] }
    await openSummary()
    await blockers(/wrong file/, 'still owed')
    await press('Acknowledge gone')
    await wait(() => !/wrong file/.test(document.querySelector('[data-blocker]').textContent), 'cleared')
    assert.deepEqual(S.sent, [['diff.verdict', { pr: LOC, head: HEAD, decision: 'gone', review_revision: 'r0', verdict: 'acknowledged' }]])
  })

  await it('a refusal recorded before (objection) is settled with a written reason', async () => {
    S = { ...fresh(), extra: [{ kind: 'objection', id: 'config:old', summary: 'old words', reason: 'not this', at: 1, actions: [] }] }
    await openSummary()
    await blockers(/not this/, 'still owed')
    await press('Settle the refusal on config:old')
    await type('Why it is settled', 'redone since')
    await press('Record settlement of config:old')
    await wait(() => !/not this/.test(document.querySelector('[data-blocker]').textContent), 'settled')
    assert.deepEqual(S.sent, [['diff.objection.resolve', { pr: LOC, objection: 'config:old', outcome: 'settled', reason: 'redone since' }]])
  })

  await it('a failed decision check offers no "Merge anyway": the override of merge_refused replaces it', async () => {
    S = { ...fresh(), mergeId: 'pr_decision_failed' }
    await openSummary()
    await press('Merge')
    await merged(1)
    await new Promise((r) => setTimeout(r, 300))
    assert.equal(await button('Merge anyway'), null)
  })

  await it('another target branch turns Merge off until the report is read again', async () => {
    S = fresh()
    await openSummary()
    await wait(() => [...document.querySelectorAll('[data-merge] button')].some((b) => b.textContent === 'Merge' && !b.disabled), 'on for main')
    S.into = 'release'
    await press('Refresh')
    await wait(() => /merges into release/.test(document.querySelector('[data-merge]').textContent), 'the new branch is listed')
    assert.equal(await mergeButton(), true, 'the report on screen was read for main')
    const read = S.reports
    await press('Read again')
    await wait(() => [...document.querySelectorAll('[data-merge] button')].some((b) => b.textContent === 'Merge' && !b.disabled), 'on once read for release')
    assert.equal(S.reports, read + 1)
  })

  await it('the merge never names a report the page does not show', async () => {
    S = { ...fresh(), current: 'rep-2' }
    await openSummary()
    await new Promise((r) => setTimeout(r, 300))
    assert.equal(await mergeButton(), true, 'merge is off while the engine holds another report current')
    await p.evaluate(() => [...document.querySelectorAll('[data-merge] button')].find((b) => b.textContent === 'Merge')?.click())
    await new Promise((r) => setTimeout(r, 500))
    assert.deepEqual(S.merges.map((m) => m.report).filter((r) => r !== undefined && r !== 'rep-1'), [])
  })

  await it('verdicts that could not be read never read as no blocker', async () => {
    S = { ...fresh(), noReviews: true }
    await openSummary()
    await blockers(/store is busy|store_busy/, 'the refused read is said among the blockers')
    assert.doesNotMatch(await text('[data-blocker]'), /No blocker reported/)
    assert.equal(await mergeButton(), true, 'merge is off')
  })

  const row = (code, words, override_allowed) => ({ dimension: code, state: 'refused', reasons: [{ code, text: words, override_allowed }] })
  await it('a refused merge shows the engine reasons; the allowed code is overridden with a written reason', async () => {
    S = { ...fresh(), rows: [row('analysis_partial', 'The analysis is partial.', true)] }
    await openSummary()
    await press('Merge')
    await wait(() => document.querySelector('[data-merge]').textContent.includes('The analysis is partial.'), 'the reason of the engine')
    assert.equal(await p.evaluate(() => [...document.querySelectorAll('[data-merge] button')].find((b) => b.textContent === 'Record override')?.disabled), true, 'no override without a reason')
    await type('Reason to override', 'too large to analyse')
    await press('Record override')
    for (let i = 0; i < 20 && !S.sent.length; i++) await new Promise((r) => setTimeout(r, 100))
    assert.deepEqual(S.sent, [['diff.override', { pr: LOC, head: HEAD, report: 'rep-1', review_version: 3, codes: ['analysis_partial'], reason: 'too large to analyse' }]])
    await press('Merge')
    await merged(2)
    assert.deepEqual([S.merges[1].report, S.merges[1].review_version, S.merges[1].override_reason], ['rep-1', 3, undefined])
    await wait(() => /Merged/.test(document.body.innerText), 'merged under the override')
  }, true)

  await it('a refusal the engine does not allow to override offers no override', async () => {
    S = { ...fresh(), rows: [row('rejection_outstanding', 'A rejection is owed.', false)] }
    await openSummary()
    await press('Merge')
    await wait(() => document.querySelector('[data-merge]').textContent.includes('A rejection is owed.'), 'the reason of the engine')
    assert.equal(await button('Record override'), null)
  }, true)

  console.log(failed.length ? `${failed.length} of ${count} failed` : `PASS ST-223 review decisions (${count})`)
  if (failed.length) process.exitCode = 1
} finally {
  await cleanup(started)
}
