// ST-220 T-11. Run after the UI build: the live review against a stubbed service, over B's report fixture. No engine, no network.
import { cleanup, connect, findChrome, launchChrome, openPage, shots } from './check.mjs'
import { darkest, decodePng, luminance, ratio } from './contrast.mjs'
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
const DEC = `${SEL}&g=${encodeURIComponent(dec.id)}` // one decision has its own address (ST-242)

/** What the stub serves; each scenario starts from `fresh()`. */
const fresh = () => ({
  head: HEAD,
  checks: 'success',
  items: [{ name: 'ci', state: 'success' }],
  blocker: undefined,
  rules: [],
  judged: {}, // the pilot's verdicts by report decision: { state, reason }
  extra: [], // carriers with no live decision: withdrawn, objection
  version: 3,
  stale: false,
  noText: false,
  textMs: 0,
  projectsMs: 0,
  noProjects: false,
  churnMs: 0,
  repos: ['/r/anvil'],
  asked: [],
  lists: 0,
  oldSummary: false,
  age: { freshness: 'current' },
  held: null,
  down: false,
  state: 'open',
  merges: [],
  mergeAnswer: undefined,
  session: false,
  refreshes: 0,
  sent: [],
  prs: undefined,
  projects: undefined,
  accounts: [{ environment: 'personal', login: 'me' }],
  hold: [], // actions never answered, "prs.list" or "prs.list:employer"
  refused: [], // the same keys, answered by a refusal
  truncated: false,
  folds: false, // the report with quotes and a widely used function (ST-242)
  two: false, // a second decision (ST-242 delivery 2)
  matched: false, // the second decision is also in the decision summary
  noComparison: false,
  reviewMs: 0,
})
let S = fresh()
const STORY = '.ctdd/stories/ST-01/01_story.md'
const said = (id, source, path, start, end, role = 'unknown') => ({ id, role, source, ref: { type: 'blob', id: 'c0ffee', revision: HEAD }, text: `words of ${id}`, ...(path ? { path, range: { start, end } } : {}) })
const CALLS = { id: 'obs-calls', analyzer: 'impact', kind: 'callers', text: 'src/a.rs::run changed: 12 untouched callers', fragments: [], evidence: Array.from({ length: 12 }, (_, i) => ({ kind: 'code', ref: { type: 'blob', id: 'x', revision: HEAD }, path: 'src/b.rs', side: 'new', range: { start: i + 1, end: i + 1 }, role: i === 5 ? 'contradicts' : 'context', claim: `call ${i + 1}`, support: [] })) }
const folded = () => ({
  report: { ...report, unaddressed: [...report.unaddressed, CALLS.id], declared: [said('new', 'cycle_doc', STORY, 5, 6), said('old', 'cycle_doc', STORY, 20, 30), ...Array.from({ length: 40 }, (_, i) => said(`commit ${i}`, 'commit')), said('note', 'comment', 'src/a.rs', 3, 4, 'decision'), said('note of a test', 'comment', 'src/b.rs', 3, 4), said('from tomorrow', 'a-source-of-tomorrow', undefined, 0, 0, 'decision')] },
  comparison: { ...comparison, observations: [...comparison.observations, CALLS], blocks: [...comparison.blocks, { occurrence: 'story', path: STORY, new: { start: 5, end: 5 }, fragments: [{ id: 'story:5', line: 5, side: 'new' }] }] },
})
// ST-242 delivery 2: a second decision, so that there is a route between two
const SECOND = { ...dec, id: 'second', importance: 'low', after: { ...dec.after, text: 'the second decision in words' } }
const twoDecisions = () => { const f = folded(); return { ...f, report: { ...f.report, decisions: [dec, SECOND] } } }
let generation = 1
const ACTIONS = ['prs.list', 'prs.account.list', 'prs.version', 'prs.refresh', 'prs.merge', 'anvil.project.list', 'anvil.module.list', 'diff.report', 'diff.summary', 'diff.summarize', 'diff.excerpt', 'diff.reviews', 'diff.verdict', 'diff.objection.resolve', 'diff.override']
const PILOT = ['prs.merge', 'diff.verdict', 'diff.objection.resolve', 'diff.override']
const decisions = () => [
  ...(S.twin ? [{ id: 'config:twin', category: 'config', summary: dec.after.text, files: [dec.evidence[0].path], locations: [], risk: 'low', coverage: 'uncovered', digest: 'aaaaaaaaaaaaaaaa' }] : []),
  { id: 'config:.config/nextest.toml', category: 'config', summary: S.reworded ? 'the same change in other words' : dec.after.text, files: [dec.evidence[0].path], locations: [], risk: 'high', coverage: 'uncovered', digest: '0123456789abcdef' },
  ...(S.matched ? [{ id: 'config:second', category: 'config', summary: 'the second decision in words', files: [dec.evidence[0].path], locations: [], risk: 'low', coverage: 'uncovered', digest: '1111111111111111' }] : []),
  { id: 'module:apart', category: 'module', summary: 'a decision the report does not state', files: ['x.rs'], locations: [], risk: 'low', coverage: 'uncovered', digest: 'fedcba9876543210' },
].map((d) => ({ ...d, review: 'to_review' }))

// `diff.reviews` as the engine writes it (diff_review.rs); allowed actions of request.rs
const act = (verdict) => ({ verdict, reason_required: verdict === 'rejected', note: '' })
const allowed = (state) => ['accepted', 'rejected', 'clarification_requested'].filter((v) => v !== state).map(act)
const engine = () => {
  const rows = (S.two ? [dec, SECOND] : [dec]).map((d) => {
    const j = S.judged[d.id]
    return { id: d.id, review_revision: 'r1', state: j?.state ?? 'to_review', held: [], changed: [], actions: allowed(j?.state), ...(j ? { verdict: j.state, at: 1, ...(j.reason ? { reason: j.reason } : {}) } : {}) }
  })
  const refused = rows.filter((x) => x.state === 'rejected').map((x) => ({ kind: 'decision', id: x.id, review_revision: 'r1', at: 1, reason: x.reason, actions: x.actions }))
  return { pr: LOC, review_version: S.version, analysed: true, head: HEAD, report: 'rep-1', decisions: rows, rejections: { state: 'known', carriers: [...refused, ...S.extra] }, requests: [], blocks: [] }
}
const judged = (state, reason) => ({ [dec.id]: { state, reason } })
const sentOn = (more) => ({ pr: LOC, head: HEAD, decision: dec.id, review_revision: 'r1', ...more })

const withState = ({ report: r, comparison: c }) => ({
  report: r,
  ...(S.noComparison ? {} : { comparison: c }),
})
const refuse = (id, message, data) => ({ ok: false, error: { id, message, ...(data ? { data } : {}) } })
const answer = (action, input) => {
  switch (action) {
    case 'actions': return { actions: ACTIONS.map((name) => ({ name, pilot_only: PILOT.includes(name) })) }
    case 'anvil.module.list': return { modules: ['prs', 'diff', 'anvil'].map((id) => ({ id, enabled: true })) }
    case 'presence': return { open: false, authenticators: [], minutes: 15, sandbox: true }
    case 'presence/open-simulated': return { secret: 's' }
    case 'anvil.project.list': return S.noProjects ? refuse('store_busy', 'no list') : { projects: S.projects ?? [{ name: 'p', environment: 'personal', repos: S.repos }] }
    case 'prs.account.list': return { accounts: S.accounts }
    case 'prs.version': return { fetched_at: Date.now(), snapshot_version: 1, status: 'ok' }
    case 'agents.session.list': return { sessions: S.session ? [{ id: 's1', role: 'coder', state: 'active', branch: 'work' }] : [] }
    case 'prs.refresh': S.refreshes++; return { environment: 'personal', status: 'ok' }
    case 'prs.list': return { environment: input.environment, viewer: 'me', truncated: S.truncated, fetched_at: Date.now(), snapshot_version: 1, status: 'ok', prs: S.prs ?? [{ locator: LOC, title: 'Nextest configuration', head_ref: 'work', base: S.into ?? 'main', head: S.head, state: S.state, checks: S.checks, items: S.items, roles: [], updated_at: '2026-12-22T00:00:00Z', ...(S.blocker ? { blocker: S.blocker } : {}) }] }
    case 'diff.report': S.reports = (S.reports ?? 0) + 1; return S.two ? withState(twoDecisions()) : S.folds ? folded() : S.lostReport ? 'lost' : S.noSource ? { report: { ...report, decisions: [{ ...dec, evidence: [] }] }, comparison } : S.moved ? { report: { ...report, base: { ...report.base, resolved: 'e'.repeat(40) } }, comparison: { ...comparison, base: { ...comparison.base, resolved: 'e'.repeat(40) } }, id: 'rep-1' } : { report, comparison, id: 'rep-1' }
    case 'diff.summary': return S.noSummary ? refuse('store_busy', 'busy') : { base: S.base ?? report.base.resolved, head: input.head, verdict: 'pass', rules: S.rules, zones: [], zones_lowered: [], ...(S.oldSummary ? {} : { base_refused: false }), ...S.age, decisions: decisions() }
    case 'diff.excerpt': {
      S.asked.push(input.repo)
      if (S.repos.length > 1 && input.repo !== '/r/openarbitre') return refuse('invalid_rev', 'not in this repository')
      if (S.noText) return refuse('object_not_local', 'the blob is not local')
      const start = Math.max(1, input.start - input.context)
      const end = input.end + input.context
      return { ref: input.ref, path: input.path, side: input.side, range: { start: input.start, end: input.end }, window: { start, end }, lines: Array.from({ length: end - start + 1 }, (_, i) => ({ line: start + i, text: `line ${start + i}`, in_range: true })) }
    }
    case 'diff.summarize': S.stale = false; S.age = { freshness: 'current' }; return { ...answer('diff.summary', input), written: true }
    case 'pilot/prs.merge': {
      S.merges.push(input.input)
      if (S.mergeAnswer === 'lost') return (S.state = 'merged', 'lost')
      if (S.mergeAnswer && S.mergeAnswer !== 'slow list') return refuse(S.mergeAnswer, 'layers', S.mergeAnswer === 'merge_refused' ? { pr: LOC, rows: [{ dimension: 'analysis', state: 'refused', reasons: [{ code: 'analysis_partial', text: 'The analysis is partial.', override_allowed: true }] }] } : undefined)
      if (S.mergeAnswer !== 'slow list') S.state = 'merged'
      return { decision_check: 'checked', locator: LOC, merge_sha: 'e'.repeat(40) }
    }
    case 'diff.reviews': return engine()
    case 'pilot/diff.verdict': {
      const i = input.input
      S.sent.push(i)
      if (S.stale) return refuse('review_stale_revision', 'the decision changed; read diff.reviews again')
      S.judged[i.decision] = { state: i.verdict, reason: i.reason }
      return { decision: i.decision, verdict: i.verdict, review_version: ++S.version }
    }
    case 'pilot/diff.objection.resolve': {
      S.sent.push(input.input)
      S.extra = S.extra.filter((c) => c.id !== input.input.objection)
      return { objection: input.input.objection, outcome: input.input.outcome, review_version: ++S.version }
    }
    default: return refuse('unknown_action', action)
  }
}

const parked = [] // held requests: Chrome makes the next request for the same address wait on them
const serve = async () => {
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, 'http://x')
    if (url.pathname === '/api/changes') {
      if (S.churnMs) return void setTimeout(() => res.end(JSON.stringify({ ok: true, data: { generation: ++generation } })), S.churnMs)
      if (url.searchParams.get('since') !== '0') return void setTimeout(() => (res.writeHead(204), res.end()), 1000)
      return res.end(JSON.stringify({ ok: true, data: { generation: 1 } }))
    }
    if (url.pathname.startsWith('/api/')) {
      let body = ''
      for await (const c of req) body += c
      if (url.pathname === '/api/diff.excerpt' && S.textMs) await new Promise((r) => setTimeout(r, S.textMs))
      if (url.pathname === '/api/pilot/diff.verdict' && S.reviewMs) await new Promise((r) => setTimeout(r, S.reviewMs))
      if (url.pathname === '/api/diff.summary' && S.down) return res.destroy()
      const action = url.pathname.slice(5)
      const input = JSON.parse(body || url.searchParams.get('input') || '{}')
      const hit = (keys) => keys.includes(action) || keys.includes(`${action}:${input.environment ?? input.path}`)
      if (hit(S.hold)) return void parked.push(res)
      const d = hit(S.refused) ? refuse('gh_failed', 'gh is signed out') : answer(action, input)
      // answered with what was declared when it was asked
      if (action === 'anvil.project.list') {
        S.lists++
        await new Promise((r) => (S.held ? S.held.push(r) : setTimeout(r, S.projectsMs)))
      }
      if (d === 'lost') return (res.writeHead(200, { 'Content-Length': 100 }), res.write('{', () => res.destroy())) // cut after the headers: with no byte at all, Chrome itself sends the request again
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
const dir = shots('review-live')
console.log(dir)
try {
  started.server = await serve()
  started.chrome = await launchChrome(findChrome())
  started.cdp = await connect(started.chrome.wsUrl)
  let p = await openPage(started.cdp, started.server.url, dir)
  const text = (sel) => p.evaluate((s) => document.querySelector(s)?.textContent ?? '', sel)
  const wait = async (fn, why, arg) => assert.ok(await p.waitFor(fn, 5000, arg), `${why} | page: ${(await p.evaluate(() => document.querySelector('.fr')?.innerText ?? document.body.innerText)).slice(0, 600)}`)
  const frames = () => p.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))) // a view transition creates its animations a frame later
  const settled = async () => (await frames(), p.waitFor(() => document.getAnimations().every((a) => a.playState !== 'running' || a.effect.getTiming().iterations === Infinity), 3000))
  const shot = async (name) => (await settled(), p.save(name + '.png', await p.screenshot()))
  const button = (label) => p.evaluate((l) => { const b = [...document.querySelectorAll('button')].find((x) => (x.getAttribute('aria-label') ?? x.textContent) === l); return b ? { off: b.disabled } : null }, label)
  const click = (label) => p.evaluate((l) => [...document.querySelectorAll('button')].find((x) => (x.getAttribute('aria-label') ?? x.textContent) === l).click(), label)
  const open = async (state = {}) => {
    S = { ...fresh(), ...state }
    await p.goto(DEC)
    await wait(() => !!document.querySelector('article .verdict .vcons'), 'the linked decision has its verdict well')
  }
  const openSummary = async (state = {}) => {
    S = { ...fresh(), ...state }
    await p.goto('#/review')
    await p.goto(SEL)
    await wait(() => !!document.querySelector('[data-level=summary] .purpose a') && !!document.querySelector('.other'), 'the summary, its decisions read')
  }

  // ST-231: the list by project and repository. `--list` runs this part alone.
  const row = (locator, more = {}) => ({ locator, title: `Title of ${locator}`, head_ref: 'x', head: 'a'.repeat(40), state: 'open', checks: 'success', items: [], roles: [], updated_at: '2026-12-22T00:00:00Z', ...more })
  const GROUPED = {
    projects: [{ name: 'Anvil', environment: 'personal', repos: ['/r/anvil'] }, { name: 'Shop', environment: 'personal', repos: ['/r/web', '/r/api'] }],
    prs: [row('acme/web#1', { review_requested: true }), row('acme/api#2', { draft: true }), row('me/anvil#3'), row('acme/web#4', { draft: true }), row('x/other#5')],
  }
  const groups = () => p.evaluate(() => [...document.querySelectorAll('.lp details[data-project]')].map((d) => [d.dataset.project, d.open, d.querySelector('summary').innerText.replace(/\s+/g, ' ').trim(), [...d.querySelectorAll('details[data-repo]')].map((r) => [r.dataset.repo, r.open, r.querySelectorAll('a.li').length])]))
  const fold = (sel) => p.evaluate((s) => document.querySelector(`${s} > summary`).click(), sel)
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    await p.setViewport(w, h)
    S = { ...fresh(), ...GROUPED }
    await p.goto('#/review')
    await p.evaluate(() => localStorage.clear())
    await p.goto('#/review')
    await wait(() => document.querySelectorAll('.lp a.li').length === 5, 'five live rows, no fixture among them')
    const g = await groups()
    assert.deepEqual(g.map((x) => x[0]), ['Anvil', 'Shop', 'No project'])
    assert.deepEqual(g[1][3], [['acme/web', true, 2], ['acme/api', true, 1]])
    assert.match(g[1][2], /1 open · 2 drafts/)
    assert.match(await text('.lp details[data-project="No project"]'), /No declared project holds/, 'it says why it is there')
    assert.match(await text('.lp details[data-repo="acme/web"]'), /your review/)
    assert.match(await text('.lp details[data-repo="acme/api"] a.li .sub'), /draft/, 'the row says draft')
    assert.match(await text('.lp .lh'), /3 open · 2 drafts/, 'the head counts them all')
    assert.deepEqual(await p.evaluate(() => { const a = document.querySelector('.lp details a.li'); return [a.title, getComputedStyle(a.querySelector('.t')).webkitLineClamp] }), ['Title of me/anvil#3', '3'])
    assert.ok(await p.evaluate(() => getComputedStyle(document.querySelector('.fr .folio')).backgroundColor.match(/\d+/g).slice(0, 3).every((c) => c > 200)), 'the page is lit with nothing open')
    assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'no horizontal overflow')
    await shot('list-' + w)

    await fold('.lp details[data-project="Shop"]')
    await fold('.lp details[data-repo="me/anvil"]')
    await p.goto('#/review')
    await wait(() => document.querySelectorAll('.lp details[data-project]').length === 3, 'the list is back')
    const again = await groups()
    assert.deepEqual([again[0][1], again[0][3][0][1], again[1][1], again[2][1]], [true, false, false, true], 'what was folded stays folded after a reload')
    await p.goto(`#/review?sel=${encodeURIComponent('pr:me/anvil#3')}`)
    await wait(() => document.querySelector('.lp details[data-repo="me/anvil"] > summary')?.getAttribute('aria-current') === 'true', 'a folded header keeps the mark of the open pull request')

    await p.evaluate(() => document.querySelector('.lp a[href="#/review?m=examples"]')?.click()) // the link at the bottom of the list
    await wait(() => document.querySelectorAll('.lp a.li').length === 8 && !document.querySelector('.lp details[data-project]'), 'the examples, alone')
    assert.match(await text('.lp'), /Examples/)
    assert.equal(await p.evaluate(() => [...document.querySelectorAll('.lp a')].some((a) => a.getAttribute('href') === '#/review')), true, 'a way back to the live list')
    await shot('examples-' + w)
    await p.goto('#/review?sel=f476')
    await wait(() => !!document.querySelector('.folio') && document.querySelectorAll('.lp a.li').length === 8, 'a link to one example still opens it')
    await p.evaluate(() => [...document.querySelectorAll('.fr button')].find((b) => b.textContent === 'Back to list').click())
    await wait(() => location.hash === '#/review?m=examples', 'back from an example stays in the examples')
    assert.equal(await p.evaluate(() => getComputedStyle(document.querySelector('.lp a.li .t')).webkitLineClamp), 'none', 'only the grouped list is cut')
  }
  // a list being read, refused or cut, and projects not yet read
  await p.setViewport(1440, 900)
  const two = [{ environment: 'personal', login: 'me' }, { environment: 'employer', login: 'work' }]
  const list = async (state, closed = []) => {
    S = { ...fresh(), ...GROUPED, ...state }
    parked.splice(0).forEach((r) => r.destroy())
    await p.goto('#/review')
    await p.evaluate((c) => localStorage.setItem('anvil.work.closed', c), JSON.stringify(closed))
    await p.goto('#/review')
  }
  const says = (re, why) => wait((s) => new RegExp(s, 'i').test(document.querySelector('.lp').textContent), why, re.source)
  const head = () => text('.lp .lh')
  const nothing = /No pull request matches/

  await list({ hold: ['prs.list'] })
  await says(/Reading the pull requests…/, 'it says it is reading')
  assert.match(await text('.lp [role=status]'), /Reading the pull requests…/)
  assert.doesNotMatch(await head(), /none|open|draft/, 'no total while reading')
  assert.doesNotMatch(await text('.lp'), nothing)

  await list({ accounts: two, hold: ['prs.list:employer'] })
  await wait(() => document.querySelectorAll('.lp a.li').length === 5, 'the read environment is listed')
  await says(/Reading the pull requests…/, 'the other is still being read')
  assert.doesNotMatch(await head(), /open|draft/)

  await list({ accounts: two, refused: ['prs.list:employer'] })
  await says(/employer: .*gh is signed out/, 'the failed environment is named with its cause')
  await wait(() => document.querySelectorAll('.lp a.li').length === 5, 'the other environment stays listed')
  assert.match(await head(), /at least 3 open · 2 drafts/)

  await list({ truncated: true })
  await says(/personal list is truncated/, 'a cut list says so')
  await wait(() => document.querySelectorAll('.lp a.li').length === 5, 'its rows are listed')
  assert.match(await head(), /at least 3 open/)

  await list({ prs: [] })
  await says(nothing, 'read and empty')
  assert.match(await head(), /none/)

  const shownRows = () => p.evaluate(() => [...document.querySelectorAll('.lp a.li')].filter((a) => a.checkVisibility()).length)
  await list({ hold: ['anvil.project.list'] }, ['p:No project'])
  await says(/Reading the projects…/, 'no project is claimed before they are read')
  assert.equal(await shownRows(), 5, 'a saved fold hides nothing meanwhile')
  assert.doesNotMatch(await text('.lp'), /No project|No declared project/)

  await list({ refused: ['anvil.project.list'] }, ['p:No project'])
  await says(/The projects could not be read\./, 'the failure is said')
  await wait(() => document.querySelectorAll('.lp a.li').length === 5, 'every row is still listed')
  assert.equal(await shownRows(), 5)
  assert.equal(await p.evaluate(() => document.querySelectorAll('.lp details[data-project]').length), 0, 'no project is claimed')
  assert.doesNotMatch(await text('.lp'), /No project|No declared project/)
  await p.evaluate(() => document.querySelectorAll('.lp details > summary').forEach((x) => x.click()))
  await wait(() => !document.querySelector('.lp details[open]'), 'everything folded')
  assert.ok(await p.evaluate(() => [...document.querySelectorAll('.lp .warn')].some((x) => x.checkVisibility() && /projects could not be read/.test(x.textContent))), 'folding never hides the warning')

  await list({ refused: ['prs.account.list'] })
  await says(/The GitHub accounts could not be read\..*gh is signed out/, 'the refused account list is said')
  assert.doesNotMatch(await head(), /none|open|draft/, 'no total without the accounts')
  assert.doesNotMatch(await text('.lp'), /No GitHub account is set|No pull request matches/)

  const inBar = (label) => p.evaluate((l) => [...document.querySelectorAll('button[aria-pressed]')].find((x) => x.textContent === l).click(), label)
  await list({ accounts: two, refused: ['prs.list:employer'] })
  await says(/employer: /, 'every environment: the failure shows')
  await inBar('Personal')
  await wait(() => !/employer: /.test(document.querySelector('.lp').textContent) && document.querySelector('.lp .lh').textContent === 'Review3 open · 2 drafts', 'another environment selected: its failure is not the pilot\'s')

  const twins = [{ name: 'Web A', environment: 'personal', repos: ['/a/web'] }, { name: 'Web B', environment: 'personal', repos: ['/b/web'] }]
  await list({ projects: twins })
  await wait(() => !!document.querySelector('.lp details[data-project="Web A"]'), 'all projects: the first one holds the rows')
  await p.evaluate(() => {
    const select = [...document.querySelectorAll('select')].find((x) => x.options[0]?.textContent === 'All projects')
    Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(select, 'Web B')
    select.dispatchEvent(new Event('change', { bubbles: true }))
  })
  await wait(() => [...document.querySelectorAll('.lp details[data-project]')].map((d) => d.dataset.project).join() === 'Web B', 'the selected project holds its own rows')

  // the old list says why a first read was refused
  S = { ...fresh(), accounts: two, refused: ['prs.list:employer'] }
  await p.goto('#/review?m=live')
  await wait(() => [...document.querySelectorAll('[role=alert]')].some((x) => /gh is signed out/.test(x.textContent)), 'the old list gives the reason')

  await list({}, ['p:Anvil'])
  await p.goto(`#/review?sel=${encodeURIComponent('pr:me/anvil#3')}`)
  await wait(() => document.querySelector('.lp details[data-project="Anvil"] > summary')?.getAttribute('aria-current') === 'true', 'a folded project keeps the mark')

  await p.evaluate(() => localStorage.clear())
  console.log('PASS ST-231 list')
  if (process.argv.includes('--list')) { await p.close(); await cleanup(started); process.exit(0) }

  // ST-242 delivery 2: the summary, then one decision. `--summary` runs this part alone.
  const failed2 = []
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    const it = async (name, run) => {
      await p.setViewport(w, h)
      await p.goto('#/review')
      try { await run(); console.log(`ok ST-242b ${w} ${name}`) } catch (e) { failed2.push(`${w} ${name}`); console.log(`NOT OK ST-242b ${w} ${name}: ${e.message.split(' | page:')[0].split('\n')[0]}`) }
    }
    const summary = async (state = {}) => {
      S = { ...fresh(), two: true, ...state }
      await p.goto(SEL)
      await wait(() => !!document.querySelector('[data-level=summary] .purpose a[data-dec]') && !!document.querySelector('.other'), 'the summary is drawn and the decision summary read')
    }
    const atDecision = (id) => wait((x) => document.querySelectorAll('article').length === 1 && !!document.getElementById(`dec-${x}`), `decision ${id} alone`, id)
    const row = (id) => p.evaluate((x) => document.querySelector(`.purpose a[data-dec="${x}"]`).click(), id)
    const press = (label) => p.evaluate((l) => [...document.querySelectorAll('.fr button')].find((b) => b.textContent.trim().startsWith(l)).click(), label)
    const has = (id) => p.evaluate((x) => !!document.querySelector(`[data-risk="${x}"]`), id)
    const dec1 = dec.id

    await it('AC-1 the summary comes first: no article, no text read, every fold closed', async () => {
      await summary()
      await new Promise((r) => setTimeout(r, 300))
      assert.equal(await p.evaluate(() => document.querySelectorAll('article').length), 0)
      assert.deepEqual(S.asked, [])
      assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('details[data-fold]')].map((d) => [d.dataset.fold, d.open])), ['stories', 'quotes', 'observations', 'unexplained', 'diff', 'report'].map((k) => [k, false]))
      assert.ok(await p.evaluate(() => { const [a, b, c] = ['[data-risks]', '.purpose', 'details[data-fold]'].map((s) => document.querySelector(s).getBoundingClientRect().top); return a < b && b < c }), 'risks, decisions, depth')
      if (w === 1440) assert.ok(await p.evaluate(() => document.querySelector('.purpose a').getBoundingClientRect().top < innerHeight), 'the first decision is in the first screen')
      assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'no horizontal overflow')
      await shot('summary-' + w)
    })
    await it('AC-2 AC-3 each risk is one closed line, and no check or no rule is one', async () => {
      await summary({ checks: 'none', items: [] })
      for (const id of ['no-check', 'no-rule', 'tests', 'rule-removed', 'wide', 'unexplained', 'contradicted']) assert.ok(await has(id), id)
      assert.equal(await p.evaluate(() => [...document.querySelectorAll('[data-risk]')].filter((d) => d.open).length), 0)
      assert.match(await text('[data-blocker]'), /No blocker reported\. The decision check runs when you merge/)
      await summary({ blocker: 'pr_conflict' })
      assert.match(await text('[data-blocker]'), /merge conflict/)
      assert.doesNotMatch(await text('[data-blocker]'), /No blocker reported/)
    })
    await it('AC-2 "Show it" opens what holds the row and goes to it', async () => {
      await summary()
      await p.evaluate(() => document.querySelector('[data-risk=wide] > summary').click())
      await p.evaluate(() => [...document.querySelectorAll('[data-risk=wide] button')].find((b) => b.textContent.trim().startsWith('Show it')).click())
      await wait(() => { const o = document.querySelector('[data-fold=observations][open] [data-observation=obs-calls]'); if (!o) return false; const r = o.getBoundingClientRect(); return o.contains(document.activeElement) && r.top >= 0 && r.top < innerHeight }, 'the row is shown and has the focus')
      assert.equal(await p.evaluate(() => document.querySelectorAll('article').length), 0)
    })
    await it('AC-5 AC-6 AC-7 one decision has an address; previous and next replace it; Back returns in one step', async () => {
      await summary()
      await p.evaluate(() => document.querySelector('[data-fold=report] > summary').click())
      await wait(() => document.querySelector('[data-fold=report]').open, 'a fold left open')
      await p.evaluate(() => document.querySelectorAll('.purpose a[data-dec]')[0].scrollIntoView({ block: 'center' }))
      await frames()
      const where = () => [document.querySelector('.fr'), document.querySelector('main')].map((x) => Math.round(x.scrollTop))
      const was = await p.evaluate(where)
      const first = await p.evaluate(() => document.querySelector('.purpose a[data-dec]').dataset.dec)
      await row(first)
      await atDecision(first)
      assert.match(await p.evaluate(() => decodeURIComponent(location.hash)), new RegExp(`g=${first.replaceAll('.', '\\.')}`))
      assert.match(await text('article'), /Decision 1/)
      const length = await p.evaluate(() => history.length)
      await press('Next')
      const other = first === dec1 ? 'second' : dec1
      await atDecision(other)
      assert.equal(await p.evaluate(() => history.length), length, 'next replaces the entry')
      await p.evaluate(() => { document.querySelector('.fr').scrollTop = 9e9; document.querySelector('main').scrollTop = 9e9 })
      await wait(() => /Decision 2 of 2/.test(document.querySelector('.runner[data-on="true"]')?.textContent ?? ''), 'the banner names the route')
      await p.evaluate(() => history.back())
      await wait(() => !!document.querySelector('[data-level=summary]'), 'one step back is the summary')
      await wait((x) => document.activeElement === document.querySelector(`.purpose a[data-dec="${x}"]`), 'the focus is on the decision just left', other)
      assert.equal(await p.evaluate(() => document.querySelector('[data-fold=report]').open), true)
      assert.deepEqual(await p.evaluate(where), was, 'the same place')
    })
    await it('AC-6 "Back to the summary", j, k and esc', async () => {
      await summary()
      await p.press('j')
      await wait(() => document.querySelectorAll('article').length === 1, 'j opens the first decision')
      const a = await p.evaluate(() => document.querySelector('article').id)
      await p.press('j')
      await wait((x) => document.querySelector('article')?.id !== x, 'j goes on', a)
      await p.press('k')
      await wait((x) => document.querySelector('article')?.id === x, 'k goes back', a)
      await p.press('o')
      await wait(() => !!document.querySelector('.ins .ln.hit'), 'o opens a source')
      await p.press('Escape')
      await wait(() => !document.querySelector('.ins') && !!document.querySelector('article'), 'esc closes the source first')
      await p.press('Escape')
      await wait(() => !!document.querySelector('[data-level=summary]'), 'then returns to the summary')
      await row(dec1)
      await atDecision(dec1)
      await press('Back to the summary')
      await wait(() => !!document.querySelector('[data-level=summary]') && location.hash.indexOf('g=') < 0, 'the button returns')
    })
    await it('AC-7 the banner names no decision on the summary', async () => {
      await summary()
      await p.evaluate(() => { document.querySelector('.fr').scrollTop = 9e9; document.querySelector('main').scrollTop = 9e9 })
      await wait(() => /Summary|decisions for you|How this report/.test(document.querySelector('.runner[data-on="true"]')?.textContent ?? ''), 'the running head')
      assert.doesNotMatch(await text('.runner[data-on="true"]'), /Decision \d/)
    })
    await it('AC-5 an unknown address says so above the summary', async () => {
      S = { ...fresh(), two: true }
      await p.goto(`${SEL}&g=nope`)
      await wait(() => !!document.querySelector('[data-level=summary] [data-lost]'), 'said')
    })
    await it('AC-5 the verdict says what no rule covers, and depth is limited to the files of the decision', async () => {
      await summary()
      await row(dec1)
      await atDecision(dec1)
      assert.match(await text('article'), /no rule covers it/i)
      assert.doesNotMatch(await text('article'), /respects|rule satisfied/i)
      await p.evaluate(() => document.querySelectorAll('[data-fold] > summary').forEach((x) => x.click()))
      await frames()
      const own = new Set(dec.evidence.map((e) => e.path))
      const files = await p.evaluate(() => [...document.querySelectorAll('[data-fold=unexplained] [data-file]')].map((d) => d.dataset.file))
      assert.deepEqual(files.filter((f) => !own.has(f)), [])
      assert.equal(await p.evaluate(() => !!document.querySelector('[data-fold=observations], [data-fold=stories]')), false)
    })
    await it('AC-9 opening a decision is not reading a source; Refuse never waits', async () => {
      await summary()
      await row(dec1)
      await atDecision(dec1)
      await wait(() => !!document.querySelector('article .verdict .vcons'), 'the verdicts are read')
      const off = (verb) => p.evaluate((v) => [...document.querySelectorAll('article .verdict button')].find((b) => b.getAttribute('aria-label')?.startsWith(v)).disabled, verb)
      assert.deepEqual([await off('Accept'), await off('Refuse')], [true, false])
      await p.evaluate(() => document.querySelector('article .evd .evb').click())
      await wait(() => !!document.querySelector('.ins .ln.hit'), 'read')
      await p.press('Escape')
      await wait(() => !document.querySelector('.ins'), 'closed')
      assert.equal(await off('Accept'), false)
    })
    await it('AC-8 the merge part: its place, and a typed reason survives a decision and a source', async () => {
      await summary({ mergeAnswer: 'merge_refused' })
      assert.ok(await p.evaluate((wide) => {
        const m = document.querySelector('[data-merge]').getBoundingClientRect()
        return wide ? m.left >= document.querySelector('.fr').getBoundingClientRect().right - 1 : m.top >= document.querySelector('.purpose').getBoundingClientRect().bottom
      }, w >= 1280), 'the column on a wide screen, after the decisions below')
      await click('Merge')
      await wait(() => !!document.querySelector('.mergebox [role="alert"] input'), 'a reason is asked')
      await p.evaluate(() => { const i = document.querySelector('.mergebox [role="alert"] input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'typed and kept'); i.dispatchEvent(new Event('input', { bubbles: true })) })
      const kept = () => p.evaluate(() => document.querySelector('.mergebox [role="alert"] input')?.value)
      await row(dec1)
      await atDecision(dec1)
      assert.equal(await p.evaluate(() => document.querySelector('[data-merge]').checkVisibility()), false)
      assert.equal(await kept(), 'typed and kept')
      await press('Back to the summary')
      await wait(() => !!document.querySelector('[data-level=summary]'), 'back')
      await p.setViewport(w >= 1280 ? 1100 : 1440, h)
      await frames()
      assert.equal(await kept(), 'typed and kept', 'across 1280 px')
    })
    if (w === 1440) {
      const click2 = (sel) => p.evaluate((s) => document.querySelector(s).click(), sel)
      const typeIn = (sel, v) => p.evaluate(({ s, v }) => { const i = document.querySelector(s); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, v); i.dispatchEvent(new Event('input', { bubbles: true })) }, { s: sel, v })
      const value = (sel) => p.evaluate((s) => document.querySelector(s)?.value ?? null, sel)
      const goes = async (state, ready) => { S = { ...fresh(), two: true, ...state }; await p.goto(SEL); await wait((s) => !!document.querySelector(s), ready, ready) }
      const bar = () => text('.dock .risklink')
      await it('fix 1: a typed reason survives the next decision, and one typed on an earlier refusal too', async () => {
        await summary({ extra: [{ kind: 'objection', id: 'config:old', summary: 'old words', reason: 'not this', at: 1, actions: [] }] })
        const settle = async () => {
          await wait(() => !!document.querySelector('[data-owed="config:old"] button'), 'the earlier refusal')
          if (await value('[data-owed] .vwhy input') === null) await click2('[data-owed="config:old"] button[aria-label^="Settle"]')
          await wait(() => !!document.querySelector('[data-owed] .vwhy input'), 'the form')
        }
        const refuseForm = async () => {
          await wait(() => !!document.querySelector('article button[aria-label^="Refuse"]'), 'the verdicts are read')
          await click2('article button[aria-label^="Refuse"]')
          await wait(() => !!document.querySelector('article .vwhy input'), 'the form')
        }
        await settle()
        await typeIn('[data-owed] .vwhy input', 'kept apart')
        await row(dec1)
        await atDecision(dec1)
        await refuseForm()
        await typeIn('article .vwhy input', 'kept here')
        await press('Next')
        await atDecision('second')
        await press('Previous')
        await atDecision(dec1)
        await wait(() => !!document.querySelector('article .vwhy input'), 'the form is still open')
        assert.equal(await value('article .vwhy input'), 'kept here')
        await press('Back to the summary')
        await wait(() => !!document.querySelector('.other'), 'back')
        await settle()
        assert.equal(await value('[data-owed] .vwhy input'), 'kept apart')
      })
      await it('fix 1: a refusal the server rejects after you moved away is said, and kept', async () => {
        await summary({ stale: true, reviewMs: 700 })
        await row(dec1)
        await atDecision(dec1)
        await wait(() => !!document.querySelector('article button[aria-label^="Refuse"]'), 'the verdicts are read')
        await click2('article button[aria-label^="Refuse"]')
        await wait(() => !!document.querySelector('article .vwhy input'), 'the form')
        await typeIn('article .vwhy input', 'no')
        await click2('article button[aria-label^="Record refusal"]')
        await press('Next')
        await atDecision('second')
        await wait(() => /the decision changed/i.test(document.body.innerText.replace(document.querySelector('.fr').innerText, '')), 'said outside the page')
        await press('Previous')
        await atDecision(dec1)
        assert.ok(await p.evaluate(() => !!document.querySelector('article .vsay [role=alert]')), 'and on its decision')
      })
      await it('fix 1: a verdict still being sent cannot be sent again on return', async () => {
        await summary({ reviewMs: 1500 })
        await row(dec1)
        await atDecision(dec1)
        await wait(() => !!document.querySelector('article button[aria-label^="Refuse"]'), 'the verdicts are read')
        await click2('article button[aria-label^="Refuse"]')
        await wait(() => !!document.querySelector('article .vwhy input'), 'the form')
        await typeIn('article .vwhy input', 'once')
        await click2('article button[aria-label^="Record refusal"]')
        await press('Next')
        await atDecision('second')
        await press('Previous')
        await atDecision(dec1)
        assert.deepEqual(await p.evaluate(() => ['Refuse', 'Record refusal'].map((v) => document.querySelector(`article button[aria-label^="${v}"]`)?.disabled)), [true, true])
        await wait(() => /You refused/.test(document.querySelector('article .verdict')?.textContent), 'recorded')
        assert.equal(S.sent.length, 1)
      })
      await it('fix 2: the bar never reads clear over a failing check, a violated rule or an owed refusal', async () => {
        await summary({ checks: 'failure', items: [{ name: 'ci', state: 'failure' }] })
        assert.match(await bar(), /^blocked/)
        await summary({ rules: [{ name: 'layers', state: 'violated', violations: 1 }], head: 'c'.repeat(40) })
        assert.match(await bar(), /^blocked/)
        await summary({ extra: [{ kind: 'withdrawn', id: 'gone', review_revision: 'r0', at: 1, reason: 'wrong', actions: [act('acknowledged')] }] })
        await wait(() => /^blocked/.test(document.querySelector('.dock .risklink')?.textContent), 'an owed refusal')
      })
      await it('fix 3: without the decision summary the page does not speak of the check at merge', async () => {
        await goes({ noSummary: true }, '[data-risk=decisions]')
        assert.doesNotMatch(await text('[data-blocker]'), /The decision check runs when you merge/)
        assert.match(await text('[data-blocker]'), /decision summary is not read/)
        assert.match(await bar(), /^blockers unknown/)
      })
      await it('fix 4: a recorded refusal and a moved head are both among the blockers', async () => {
        await summary({ head: 'c'.repeat(40), judged: judged('rejected', 'no') })
        await wait(() => /1 refused/.test(document.querySelector('[data-blocker]').textContent), 'the verdicts are read')
        assert.match(await text('[data-blocker]'), /1 refused.*The list shows head cccccccc/s)
        assert.match(await bar(), /^blocked/)
        await summary({ head: 'c'.repeat(40), rules: [{ name: 'layers', state: 'violated', violations: 1 }] })
        assert.match(await text('[data-blocker]'), /violated.*The list shows head cccccccc/s)
      })
      const openObservationSource = async () => {
        await click2('[data-fold=observations] > summary')
        await wait(() => !!document.querySelector('[data-observation=obs-calls]'), 'observations')
        await click2('[data-observation=obs-calls] > summary')
        await wait(() => !!document.querySelector('[data-observation=obs-calls] .evb'), 'its sources')
        await click2('[data-observation=obs-calls] .evb')
      }
      await it('fix 5: an unreadable source of an observation is a risk', async () => {
        await summary({ noText: true })
        await openObservationSource()
        await wait(() => /1 observation could not be read/.test(document.querySelector('[data-risk=unreadable]')?.textContent ?? ''), 'its line')
      })
      await it('fix 6: an unmatched decision shows the importance the report gives', async () => {
        await summary()
        assert.match(await text('.purpose a[data-dec=second]'), /Risk unknown · marked low in the report/)
      })
      await it('fix 7: a verdict renumbers nothing while the decision is open', async () => {
        await summary({ matched: true })
        await row('second')
        await atDecision('second')
        await wait(() => !!document.querySelector('article button[aria-label^="Refuse"]'), 'the verdicts are read')
        await click2('article button[aria-label^="Refuse"]')
        await wait(() => !!document.querySelector('article .vwhy input'), 'the form')
        await typeIn('article .vwhy input', 'no')
        await click2('article button[aria-label^="Record refusal"]')
        await wait(() => /You refused this decision/.test(document.querySelector('article .verdict')?.textContent), 'recorded')
        assert.match(await text('article'), /Decision 2 of 2/)
        await press('Back to the summary')
        await wait(() => document.querySelector('.purpose a[data-dec]')?.dataset.dec === 'second', 'ranked again on the summary')
      })
      await it('fix 8a: two Escapes before the return go back once', async () => {
        await summary()
        await row(dec1)
        await atDecision(dec1)
        await p.evaluate(() => { for (let i = 0; i < 2; i++) dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', cancelable: true })) })
        await new Promise((r) => setTimeout(r, 500))
        assert.deepEqual(await p.evaluate(() => [!!document.querySelector('[data-level=summary]'), location.hash.includes('sel=')]), [true, true])
      })
      await it('fix 8b: "Show it" towards the merge part closes the open source', async () => {
        await summary({ checks: 'none', items: [] })
        await openObservationSource()
        await wait(() => !!document.querySelector('.ins'), 'a source')
        await click2('[data-risk=no-check] > summary')
        await click2('[data-risk=no-check] button')
        await wait(() => !document.querySelector('.ins') && !!document.activeElement?.closest('[data-merge]'), 'closed, on the merge part')
      })
      await it('fix 8c: without a comparison no use is claimed absent', async () => {
        await summary({ noComparison: true })
        assert.doesNotMatch(await text('.purpose'), /no other use observed/)
      })
      await it('fix 8d: the running head follows a fold opened without a scroll', async () => {
        await summary()
        await p.evaluate(() => { document.querySelector('.folio').style.paddingBottom = '2000px'; document.querySelector('[data-fold=quotes] > summary').scrollIntoView({ block: 'start' }) })
        await wait(() => /for you/.test(document.querySelector('.runner[data-on="true"]')?.textContent ?? ''), 'the summary')
        await frames()
        await click2('[data-fold=quotes] > summary')
        await wait(() => /Commit messages and comments/.test(document.querySelector('.runner[data-on="true"]')?.textContent ?? ''), 'the fold opened')
      })
      await it('fix 9: the description is linked on GitHub', async () => {
        await summary()
        assert.deepEqual(await p.evaluate(() => { const a = document.querySelector('.hero a[target=_blank]'); return a && [a.href, a.rel, a.parentElement.textContent] }), [`https://github.com/${report.repo}/pull/${report.pr}`, 'noreferrer', 'The author\u2019s description is on GitHub. Anvil does not read it yet.'.replace('\u2019', "'")])
      })
    }
    if (w === 390) await it('AC-10 the bar says the blockers and the risks, above the navigation', async () => {
      await summary()
      const r = await p.evaluate(() => { const b = document.querySelector('.mnext .risklink').getBoundingClientRect(), n = document.querySelector('nav[aria-label="Places"]').getBoundingClientRect(); return { bottom: b.bottom, nav: n.top, height: b.height } })
      assert.ok(r.height >= 44 && r.bottom <= r.nav, JSON.stringify(r))
      assert.match(await text('.mnext .risklink'), /no blocker reported.*\d+ risks/i)
      assert.equal(await p.evaluate(() => [...document.querySelectorAll('[data-risk] > summary, [data-fold] > summary')].filter((x) => x.getBoundingClientRect().height < 44).length), 0)
      await shot('summary-phone')
    })
  }
  assert.deepEqual(failed2, [], 'ST-242 delivery 2')
  if (process.argv.includes('--summary')) { await p.close(); await cleanup(started); process.exit(0) }

  // ST-242 delivery 1: the long sections are folded and counted. `--folds` runs this part alone.
  const failed = []
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    const it = async (name, run) => {
      await p.setViewport(w, h)
      try { await run(); console.log(`ok ST-242 ${w} ${name}`) } catch (e) { failed.push(`${w} ${name}`); console.log(`NOT OK ST-242 ${w} ${name}: ${e.message.split(' | page:')[0].split('\n')[0]}`) }
    }
    const F = (k) => `[data-fold=${k}]`
    const toggle = async (sel, on) => {
      await p.evaluate((s) => document.querySelector(`${s} > summary`).click(), sel)
      await wait(({ s, on }) => document.querySelector(s).open === on, `${sel} ${on ? 'open' : 'closed'}`, { s: sel, on })
      await frames()
    }
    const head = async (k) => (await text(`${F(k)} > summary`)).replace(/\s+/g, ' ')

    await it('AC-1 nothing long is built, and no text is read, before a fold is opened', async () => {
      await openSummary({ folds: true })
      await new Promise((r) => setTimeout(r, 300))
      assert.deepEqual(S.asked, [], 'no diff.excerpt')
      assert.deepEqual(await p.evaluate(() => ['stories', 'quotes', 'observations', 'unexplained'].map((k) => { const d = document.querySelector(`[data-fold=${k}]`); return d && [d.open, d.querySelectorAll(':scope > :not(summary) *').length] })), Array(4).fill([false, 0]))
    })
    await it('AC-2 a closed fold says how many and names what to look at', async () => {
      await openSummary({ folds: true })
      assert.match(await head('stories'), /1 passage changed here · 1 passage not changed here/)
      assert.match(await head('quotes'), /40 commit messages · 2 code comments · 1 other/)
      assert.match(await head('observations'), /^Unaddressed observations ?4 seen by an analyzer, cited by no decision ?1 contradicted by a source · 1 test removed · 2 rules removed · 1 changed item used in 10 places or more$/)
      assert.match(await head('unexplained'), /84% of the changed lines are in no decision/)
      assert.ok(await p.evaluate(() => [...document.querySelectorAll('[data-fold] > summary [data-warn]')].length === 2 && [...document.querySelectorAll('[data-fold] > summary [data-warn]')].every((x) => x.checkVisibility())), 'the warnings show while closed')
    })
    await it('AC-3 the counters equal what the folds hold, and closing removes it', async () => {
      await openSummary({ folds: true })
      const before = await p.evaluate(() => document.querySelectorAll('.fr *').length)
      await toggle(F('quotes'), true)
      await p.evaluate(() => document.querySelectorAll('[data-fold=quotes] details:not([open]) > summary').forEach((x) => x.click()))
      await wait(() => document.querySelectorAll('[data-fold=quotes] .unad').length === 43, 'the 40 messages, both comments and the quote of an unknown source')
      const quoted = await p.evaluate(() => [...document.querySelectorAll('[data-fold=quotes] .unad .t')].map((x) => x.textContent).sort())
      assert.deepEqual(quoted, folded().report.declared.filter((x) => x.source !== 'cycle_doc').map((x) => x.text).sort(), 'each quote once')
      await toggle(F('quotes'), false)
      await toggle(F('stories'), true)
      await p.evaluate(() => document.querySelectorAll('[data-fold=stories] details:not([open]) > summary').forEach((x) => x.click()))
      await wait(() => document.querySelectorAll('[data-fold=stories] .unad').length === 2, 'both passages')
      assert.match(await text(F('stories')), /changed.*words of new.*not change.*words of old/is, 'the changed one comes first')
      await toggle(F('stories'), false)
      await toggle(F('observations'), true)
      assert.equal(await p.evaluate(() => document.querySelectorAll('[data-fold=observations] [data-observation]').length), 4)
      await toggle(F('observations'), false)
      assert.equal(await p.evaluate(() => document.querySelectorAll('.fr *').length), before, 'closed: the page is back to its size')
    })
    await it('AC-3 the code of a file is read when that file is opened', async () => {
      await openSummary({ folds: true })
      await toggle(F('unexplained'), true)
      const files = await p.evaluate(() => [...document.querySelectorAll('[data-fold=unexplained] details[data-file]')].map((d) => d.dataset.file))
      assert.deepEqual([...files].sort(), [...new Set(Object.entries(report.block_states).filter(([, s]) => s !== 'explained').map(([k]) => comparison.blocks.find((b) => b.occurrence === k).path))].sort())
      assert.deepEqual(S.asked, [], 'opening the list reads nothing')
      await toggle(`${F('unexplained')} details[data-file]`, true)
      await wait(() => !!document.querySelector('[data-fold=unexplained] .unx .ln'), 'the lines of the first file')
      assert.ok(S.asked.length > 0)
      await toggle(`${F('unexplained')} details[data-file]`, false)
      await wait(() => !document.querySelector('[data-fold=unexplained] .unx'), 'closed: its lines are gone')
    })
    await it('AC-4 the running head names a decision only on its address', async () => {
      await openSummary({ folds: true })
      await toggle(F('quotes'), true)
      await p.evaluate(() => document.querySelectorAll('[data-fold=quotes] details:not([open]) > summary').forEach((x) => x.click()))
      await wait(() => document.querySelectorAll('[data-fold=quotes] .unad').length === 43, 'the messages')
      await p.evaluate(() => document.querySelectorAll('[data-fold=quotes] .unad')[20].scrollIntoView({ block: 'start' }))
      await wait(() => /Commit messages/.test(document.querySelector('.runner[data-on="true"]')?.textContent), 'the fold being read is named')
      assert.doesNotMatch(await text('.runner[data-on="true"]'), /Decision \d/)
      await p.goto(DEC)
      await wait(() => !!document.querySelector('article .verdict'), 'the decision')
      await p.evaluate(() => { document.querySelector('.fr').scrollTop = 9e9; document.querySelector('main').scrollTop = 9e9 })
      await wait(() => /Decision 1 of 1/.test(document.querySelector('.runner[data-on="true"]')?.textContent), 'named on its own address')
    })
    await it('coming back to a pull request finds the same folds open at the same place', async () => {
      await openSummary({ folds: true })
      await toggle(F('quotes'), true)
      const page = () => [document.querySelector('.fr'), document.querySelector('main')].map((x) => Math.round(x.scrollTop))
      await p.evaluate(() => document.querySelectorAll('[data-fold=quotes] details > summary')[1].scrollIntoView())
      await frames()
      const at = await p.evaluate(page)
      const hash = await p.evaluate(() => { const h = location.hash; location.hash = '#/review'; return h })
      await wait(() => !document.querySelector('[data-fold]'), 'the list')
      await p.evaluate((h) => { location.hash = h }, hash)
      await wait(() => document.querySelector('[data-fold=quotes]')?.open === true, 'the fold is open again')
      if (w === 1440) assert.deepEqual(await p.evaluate(page), at)
    })
    await it('the sections are still headings, and a contradicting source is marked on its closed row', async () => {
      await openSummary({ folds: true })
      assert.deepEqual(await p.evaluate(() => ['observations', 'unexplained'].map((k) => document.querySelector(`[data-fold=${k}] > summary h2`)?.textContent)), ['Unaddressed observations', 'Unexplained changes'])
      await toggle(F('observations'), true)
      assert.match(await text('[data-observation=obs-calls] > summary'), /contradicts/)
    })
    await it('AC-5 a fold is not a source: Accept stays locked, Refuse, the other decisions and the merge need no click', async () => {
      await openSummary({ folds: true })
      assert.ok(await p.evaluate(() => { const x = document.querySelector('.mergebox'); return x && !x.closest('details') && x.checkVisibility() }), 'the merge is outside the folds')
      assert.ok(await p.evaluate(() => [...document.querySelectorAll('h2.dh')].some((x) => x.textContent.includes('Other decisions the merge gate reads') && !x.closest('details'))))
      for (const k of ['stories', 'quotes', 'observations', 'unexplained']) await toggle(F(k), true)
      await p.evaluate(() => document.querySelector('.purpose a').click())
      await wait(() => !!document.querySelector('article .verdict .vcons'), 'the decision')
      assert.ok(await p.evaluate(() => !document.querySelector('article .verdict').closest('details')))
      assert.equal((await button('Accept decision 1')).off, true)
      assert.equal((await button('Refuse decision 1')).off, false)
    })
    await it('AC-6 a source opened from a fold closes on its own row', async () => {
      await openSummary({ folds: true })
      await toggle(F('observations'), true)
      await toggle('[data-observation=obs-calls]', true)
      assert.equal(await p.evaluate(() => document.querySelectorAll('[data-observation=obs-calls] .evb').length), 12)
      await p.evaluate(() => { const b = document.querySelectorAll('[data-observation=obs-calls] .evb')[3]; b.focus(); b.click() })
      await wait(() => !!document.querySelector('.ins .ln.hit'), 'the source is read')
      await p.press('Escape')
      await wait(() => !document.querySelector('.ins') && document.activeElement === document.querySelectorAll('[data-observation=obs-calls] .evb')[3], 'back on its row, the fold still open')
      await p.evaluate(() => document.querySelectorAll('[data-observation=obs-calls] .evb')[3].click())
      await wait(() => !!document.querySelector('.ins'), 'open again')
      await p.evaluate(() => document.querySelector('[data-observation=obs-calls] > summary').click())
      await wait(() => !document.querySelector('[data-observation=obs-calls] .evb'), 'its row is gone')
      await p.evaluate(() => document.activeElement?.blur())
      await p.press('Escape')
      await wait(() => !document.querySelector('.ins') && document.activeElement === document.querySelector('[data-observation=obs-calls] > summary'), 'focus on the closed row')
    })
    if (w === 390) await it('AC-7 the next step is entirely above the navigation', async () => {
      await openSummary({ folds: true })
      const r = await p.evaluate(() => { const b = document.querySelector('.mnext .next').getBoundingClientRect(), n = document.querySelector('nav[aria-label="Places"]').getBoundingClientRect(); return { bottom: b.bottom, nav: n.top, height: b.height, hit: !!document.elementFromPoint(b.left + b.width / 2, b.bottom - 2)?.closest('.mnext .next') } })
      assert.ok(r.height > 0 && r.bottom <= r.nav && r.hit, JSON.stringify(r))
      assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('[data-fold] > summary')].filter((x) => x.getBoundingClientRect().height < 44).length), 0, 'folds are 44 px high')
    })
  }
  assert.deepEqual(failed, [], 'ST-242 delivery 1')
  if (process.argv.includes('--folds')) { await p.close(); await cleanup(started); process.exit(0) }

  for (const [w, h] of [[1440, 900], [390, 844]]) {
    await p.setViewport(w, h)
    await open()
    const ledger = await text('.ledger')
    assert.match(ledger, /none failing/, 'the checks of GitHub are shown')
    assert.match(ledger, /declares no rule: nothing was evaluated/, 'no rule is not a pass')
    assert.doesNotMatch(ledger, /none violated|pass/, 'nothing positive without a rule')
    assert.match(ledger, /no merge verdict exists before that/)
    assert.equal((await button('Accept decision 1')).off, true, 'verdicts wait for the sources')
    await openSummary()
    assert.equal(await p.evaluate(() => [...document.querySelectorAll('h2.dh')].some((x) => x.textContent.includes('Other decisions the merge gate reads'))), true, 'the unmatched summary decision is listed apart')
    await open()
    assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'no horizontal overflow')
    await shot('live-' + w)

    await p.evaluate(() => document.querySelector('article .evb').click())
    await wait(() => !!document.querySelector('.ins .ln.hit'), 'the source is read')
    await p.press('Escape')
    await wait(() => !document.querySelector('.ins'), 'reader closed')
    assert.equal((await button('Accept decision 1')).off, false, 'every source opened: the verdict is on')
    await click('Accept decision 1')
    await wait(() => /You accepted this decision/.test(document.querySelector('article .verdict')?.textContent), 'the recorded verdict is shown')
    assert.deepEqual(S.sent, [sentOn({ verdict: 'accepted' })])
    await wait(() => /1 accepted, 0 refused, 0 without a verdict/.test(document.querySelector('.ledger')?.textContent), 'the ledger counts it')
    await shot('accepted-' + w)

    await click('Refuse decision 1')
    await wait(() => !!document.querySelector('article .verdict input'), 'a refusal asks for its reason')
    await p.evaluate(() => { const i = document.querySelector('article .verdict input'); i.focus(); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'too wide'); i.dispatchEvent(new Event('input', { bubbles: true })) })
    await shot('reason-' + w)
    await p.evaluate(() => [...document.querySelectorAll('article .verdict button')].find((b) => b.textContent.trim() === "Record refusal").click())
    await wait(() => /You refused this decision: too wide/.test(document.querySelector('article .verdict')?.textContent), 'the refusal and its reason are shown')
    assert.deepEqual(S.sent.at(-1), sentOn({ verdict: 'rejected', reason: 'too wide' }))
    await wait(() => /blocked/.test(document.querySelector('.mline')?.textContent), 'the footer says the merge is blocked')
    await shot('refused-' + w)
  }

  await p.setViewport(1440, 900)
  await open({ rules: [{ name: 'layers', state: 'ok', violations: 0 }], blocker: 'pr_conflict', checks: 'failure', items: [{ name: 'ci', state: 'failure' }] })
  assert.match(await text('.ledger'), /1 declared rule, none violated at this head/)
  assert.match(await text('.ledger'), /1 of 1 check failing: ci/)
  assert.match(await text('.ledger'), /merge conflict/)
  await shot('blocked')

  // a summary that is out of date says so, clears nothing, and computing it again does (ST-225)
  await openSummary({ rules: [{ name: 'layers', state: 'ok', violations: 0 }], age: { freshness: 'stale', stale_because: ['base'] } })
  const OLD = /This summary is out of date: the commit this head is compared with changed since\./
  assert.match(await text('.ledger'), OLD)
  assert.match(await text('.fr .callout'), OLD)
  assert.match(await text('[data-risks]'), OLD)
  await shot('out-of-date')
  await click('Compute decision summary')
  await wait(() => !/out of date/.test(document.querySelector('.fr').textContent), 'computed again, it is current')
  // a refusal of an earlier analysis: its old words, its reason, and the pilot settles it (ST-225, RG-24)
  await openSummary({ extra: [{ kind: 'objection', id: 'module:gone', summary: 'the words judged then', reason: 'too wide', at: 1, actions: [] }] })
  await wait(() => !!document.querySelector('[data-owed="module:gone"]'), 'the earlier refusal')
  for (const said of [/the words judged then/, /too wide/]) assert.match(await text('[data-owed="module:gone"]'), said)
  assert.match(await text('[data-blocker]'), /the words judged then: too wide/)
  assert.equal((await button('Merge')).off, true, 'it turns the merge off')
  await shot('held')
  await click('Settle the refusal on module:gone')
  await wait(() => !!document.querySelector('[data-owed] .vwhy input'), 'a settlement asks for its reason')
  await p.evaluate(() => { const i = document.querySelector('[data-owed] .vwhy input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'redone since'); i.dispatchEvent(new Event('input', { bubbles: true })) })
  await click('Record settlement of module:gone')
  await wait(() => !document.querySelector('[data-owed]'), 'the row is gone once settled')
  assert.equal((await button('Merge')).off, false)
  assert.deepEqual(S.sent, [{ pr: LOC, objection: 'module:gone', outcome: 'settled', reason: 'redone since' }])

  await open({ stale: true })
  await p.evaluate(() => document.querySelector('article .evb').click())
  await wait(() => !!document.querySelector('.ins .ln.hit'), 'source read')
  await p.press('Escape')
  await click('Accept decision 1')
  await wait(() => !!document.querySelector('article .verdict [role="alert"]'), 'a refused act is said')
  await new Promise((r) => setTimeout(r, 400))
  assert.equal(S.sent.length, 1, 'and never retried')
  await shot('stale')
  S.stale = false
  await click('Read the verdicts again')
  await wait(() => !document.querySelector('article .verdict [role="alert"]'), 'reading the verdicts again clears the refusal')

  // a source closed before its text arrives is not opened
  await open({ textMs: 600 })
  await p.evaluate(() => document.querySelector('article .evb').click())
  await wait(() => !!document.querySelector('.ins'), 'reader open, text on its way')
  await p.press('Escape')
  await wait(() => !document.querySelector('.ins'), 'closed before the text')
  assert.equal((await button('Accept decision 1')).off, true, 'the verdict still waits')
  assert.match(await text('article .verdict .gate'), /0 of 1 opened/)

  // agents write to the store faster than the project list answers: the source still opens (ST-225)
  await open()
  Object.assign(S, { projectsMs: 2000, churnMs: 200 })
  await new Promise((r) => setTimeout(r, 1200))
  const from = Date.now()
  await p.evaluate(() => document.querySelector('article .evb').click())
  await wait(() => !!document.querySelector('.ins .ln.hit'), 'the source is read while the store changes')
  assert.ok(Date.now() - from < 1500, 'without waiting for the project list, which the page already has')
  await p.press('Escape')
  await wait(() => ![...document.querySelectorAll('button')].find((b) => b.getAttribute('aria-label') === 'Accept decision 1').disabled, 'and the verdict is on')
  await p.close()
  const q = await openPage(started.cdp, started.server.url, dir)
  // the same from the first paint: a list that is always late is still taken
  S = { ...fresh(), projectsMs: 900, churnMs: 200, repos: ['/r/a', '/r/b', '/r/openarbitre'] }
  await q.goto(DEC)
  assert.ok(await q.waitFor(() => !!document.querySelector('article .evb'), 8000), 'the report opens')
  await q.evaluate(() => document.querySelector('article .evb').click())
  assert.ok(await q.waitFor(() => !!document.querySelector('.ins .ln.hit'), 5000), 'the source is read on a page just loaded')
  assert.deepEqual(new Set(S.asked), new Set(['/r/openarbitre']), 'only the repository named like the pull request is asked')
  await q.close()
  // no list at all: said, not awaited for ever
  S = { ...fresh(), noProjects: true }
  const n = await openPage(started.cdp, started.server.url, dir)
  await n.goto(DEC)
  assert.ok(await n.waitFor(() => !!document.querySelector('article .evb'), 8000), 'the report opens without the project list')
  await n.evaluate(() => document.querySelector('article .evb').click())
  assert.ok(await n.waitFor(() => /declared repositories could not be read \(store_busy: no list\)/.test(document.querySelector('.ins')?.textContent), 5000), 'a refused list is said in the panel')
  // the list comes at last while the panel is open: the source is read
  Object.assign(S, { noProjects: false, churnMs: 200 })
  assert.ok(await n.waitFor(() => !!document.querySelector('.ins .ln.hit'), 5000), 'a list that comes later is used')
  // or on Retry, when nothing else changes
  S = { ...fresh(), noProjects: true }
  await n.goto(DEC)
  assert.ok(await n.waitFor(() => !!document.querySelector('article .evb'), 8000), 'the report opens again')
  await n.evaluate(() => document.querySelector('article .evb').click())
  assert.ok(await n.waitFor(() => [...document.querySelectorAll('.ins button')].some((b) => b.textContent === 'Retry'), 5000), 'Retry is offered')
  S.noProjects = false
  await n.evaluate(() => [...document.querySelectorAll('.ins button')].find((b) => b.textContent === 'Retry').click())
  assert.ok(await n.waitFor(() => !!document.querySelector('.ins .ln.hit'), 5000), 'Retry asks for the list again')
  await n.close()
  // two lists cross: the one asked first answers last, and does not come back
  S = { ...fresh(), held: [], noText: true, repos: ['/r/old', '/r/older'] } // no text yet: the page remembers the repository that gave one
  const late = S.held
  const pause = (ms) => new Promise((r) => setTimeout(r, ms))
  const until = async (ok, why) => { for (let i = 0; i < 160 && !ok(); i++) await pause(50); assert.ok(ok(), why) }
  const o = await openPage(started.cdp, started.server.url, dir)
  await o.goto(DEC)
  await until(() => late.length > 0, 'the list is asked')
  await pause(500)
  const askedOnce = S.lists
  Object.assign(S, { held: null, repos: ['/r/openarbitre', '/r/b'], churnMs: 100 })
  await until(() => S.lists > askedOnce, 'the store changed: the list is asked again')
  S.churnMs = 0
  await pause(1500)
  Object.assign(S, { noText: false, asked: [] })
  late.forEach((go) => go())
  await pause(500)
  assert.ok(await o.waitFor(() => !!document.querySelector('article .evb'), 8000), 'the report opens')
  await o.evaluate(() => document.querySelector('article .evb').click())
  assert.ok(await o.waitFor(() => !!document.querySelector('.ins .ln.hit'), 5000), 'the newer list is the one used')
  assert.deepEqual(new Set(S.asked), new Set(['/r/openarbitre']), 'never the older list')
  await o.close()
  p = await openPage(started.cdp, started.server.url, dir)

  // a summary made before the base was recorded never reads as clean (ST-225)
  await open({ oldSummary: true, rules: [{ name: 'layers', state: 'ok', violations: 0 }] })
  assert.match(await text('.ledger'), /Base evaluation unknown/)
  assert.doesNotMatch(await text('.ledger'), /none violated/)
  await openSummary({ oldSummary: true, rules: [{ name: 'layers', state: 'ok', violations: 0 }] })
  assert.match(await text('.callout'), /Base evaluation unknown/)

  // merge from the page: what it does not wait for is said, one call for the head read
  await p.setViewport(1440, 900)
  await open()
  assert.match(await text('.mergebox'), /2 decisions have no verdict\. The merge does not wait for them\./)
  assert.equal((await button('Merge')).off, false, 'the merge asks no more than the gate does')
  await p.evaluate(() => document.querySelector('.mergebox').scrollIntoView())
  await shot('merge')
  await p.setViewport(390, 844)
  assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'no horizontal overflow')
  await p.evaluate(() => document.querySelector('.mergebox').scrollIntoView())
  await shot('merge-390')
  await p.setViewport(1440, 900)
  await click('Merge')
  await wait(() => /reports this pull request as merged/.test(document.querySelector('.ledger')?.textContent), 'the page says it is merged')
  // report and review_version (RG-22) are proved by review-decisions.mjs
  assert.deepEqual(S.merges.map(({ report: _r, review_version: _v, ...m }) => m), [{ environment: 'personal', locator: LOC, head: HEAD, base: 'main', title: `Merge ${LOC}: Nextest configuration`, message: '' }])
  assert.equal(await button('Merge'), null, 'a merged pull request offers no merge')

  // a lost answer is unknown, and is not sent again
  await open({ mergeAnswer: 'lost' })
  await click('Merge')
  await wait(() => /this may have been done, or may still be finishing/.test(document.body.innerText), 'a lost answer is said as unknown')
  await wait(() => /reports this pull request as merged/.test(document.querySelector('.ledger')?.textContent), 'the list is read again: it did merge')
  await new Promise((r) => setTimeout(r, 400))
  assert.equal(S.merges.length, 1, 'and never retried')

  // the question of a working session: a head that moves under it sends nothing
  await open({ session: true })
  await click('Merge')
  await wait(() => /still working on this branch/.test(document.querySelector('.mergebox')?.textContent), 'the merge asks first')
  assert.equal(S.merges.length, 0)
  S.head = 'c'.repeat(40)
  await click('Refresh')
  await wait(() => /head moved since this report was read: read it again before merging/.test(document.querySelector('.mergebox')?.textContent), 'the head moved under the question')
  await p.evaluate(() => [...document.querySelectorAll('.mergebox button')].filter((b) => /merge/i.test(b.textContent)).forEach((b) => b.click()))
  await new Promise((r) => setTimeout(r, 300))
  assert.equal(S.merges.length, 0, 'a head that was not read is never merged')
  // same head, but the pull request is blocked under the question
  await open({ session: true })
  await click('Merge')
  await wait(() => [...document.querySelectorAll('.mergebox button')].some((b) => b.textContent === 'Yes, merge'), 'asked')
  S.blocker = 'pr_conflict'
  await click('Refresh')
  await wait(() => /has a merge conflict/.test(document.querySelector('.mergebox')?.textContent), 'blocked under the question')
  assert.equal((await button('Yes, merge')).off, true, 'the question does not outlive what it was asked for')
  await open({ session: true })
  await click('Merge')
  await wait(() => [...document.querySelectorAll('.mergebox button')].some((b) => b.textContent === 'Yes, merge'), 'asked again')
  await click('Yes, merge')
  await wait(() => /reports this pull request as merged/.test(document.querySelector('.ledger')?.textContent), 'merged after the question')

  // merged, the list not read again yet: no second merge
  await open({ mergeAnswer: 'slow list' })
  await click('Merge')
  await wait(() => /Merged/.test(document.body.innerText), 'merged')
  assert.equal((await button('Merge')).off, true, 'no second merge on a list that is late')
  assert.equal(S.merges.length, 1)

  // not confirmed: said in the box, GitHub is read again
  await open({ mergeAnswer: 'pr_merge_unconfirmed' })
  const before = S.refreshes
  await click('Merge')
  await wait(() => /may or may not have happened/.test(document.querySelector('.mergebox')?.textContent), 'the doubt stays in the box')
  await new Promise((r) => setTimeout(r, 300))
  assert.equal(S.refreshes, before + 1, 'and GitHub is asked once')

  // off: a refused decision, another head
  await open({ judged: judged('rejected', 'too wide') })
  await wait(() => /You refused/.test(document.querySelector('article .verdict')?.textContent), 'read')
  assert.equal((await button('Merge')).off, true, 'a refused decision turns the merge off')
  await open()
  S.head = 'c'.repeat(40)
  await click('Refresh')
  await wait(() => /head moved since this report was read: read it again before merging/.test(document.querySelector('.mergebox')?.textContent), 'another head turns the merge off')
  assert.equal((await button('Merge')).off, true)

  // a summary that cannot be read claims nothing and can be read again
  S = { ...fresh(), down: true }
  await p.goto(SEL)
  await wait(() => /did not answer/.test(document.querySelector('.fr')?.textContent), 'a lost summary is said')
  assert.equal(await p.evaluate(() => document.querySelectorAll('.vcons').length), 0, 'and offers no verdict')
  S.down = false
  await click('Read the decision summary again')
  await wait(() => !!document.querySelector('.other'), 'the summary is read again')

  // a report whose answer is lost: unknown, asked again only by the pilot (ST-214)
  S = { ...fresh(), lostReport: true }
  await p.goto(SEL)
  await wait(() => /whether the report was built is unknown/.test(document.querySelector('.hero')?.textContent), 'the outcome is said as unknown')
  assert.doesNotMatch(await text('.hero'), /server does not answer/)
  await new Promise((r) => setTimeout(r, 1500))
  assert.equal(S.reports, 1, 'the page does not ask again by itself')
  S.lostReport = false
  await click('Read again')
  await wait(() => !!document.querySelector('.purpose a'), 'the report is read again')
  assert.equal(S.reports, 2)

  // ST-235: nothing moves when a source opens (R-1), an unreadable source never counts (R-2 to R-7)
  const e = dec.evidence[0]
  const TITLE = `${e.path}, lines ${e.range.start} to ${e.range.end}`
  const DRAFT = `source unreadable: ${e.path}, lines ${e.range.start}-${e.range.end}`
  const openSource = () => p.evaluate(() => { const b = document.querySelector('article .evb'); b.focus(); b.click() })
  const boxes = () => p.evaluate(() => ['.lp', '.fr', '.fr .dnav'].map((s) => { const r = document.querySelector(s).getBoundingClientRect(); return [r.x, r.width] }))
  const why = () => p.evaluate(() => { const b = document.querySelector('article [aria-label="Accept decision 1"]'); return document.getElementById(b.getAttribute('aria-describedby'))?.textContent })
  const field = () => p.evaluate(() => document.querySelector('article .verdict input')?.value)
  const toVerdict = () => p.evaluate(() => document.querySelector('article .verdict').scrollIntoView({ block: 'center' }))
  // R-9: the words of a disabled main button, sampled on what is really behind them
  const offContrast = async () => {
    await settled() // a closing panel cross-fades
    const at = await p.evaluate(() => { const b = document.querySelector('article [aria-label="Accept decision 1"]'); const c = getComputedStyle(b); const r = b.getBoundingClientRect(); const seen = { fill: c.backgroundColor + ' ' + c.backgroundImage, ink: c.color, border: c.borderTopColor, line: c.borderTopStyle, box: { x0: Math.ceil(r.left) + 3, x1: Math.floor(r.right) - 3, y0: Math.ceil(r.top) + 3, y1: Math.floor(r.bottom) - 3 } }; b.style.transition = 'none'; b.style.color = 'transparent'; return seen })
    const ground = darkest(decodePng(await p.screenshot()), at.box)
    await p.evaluate(() => (document.querySelector('article [aria-label="Accept decision 1"]').style.color = ''))
    await p.evaluate(() => (document.querySelector('article [aria-label="Accept decision 1"]').style.transition = ''))
    assert.equal(at.fill, 'rgba(0, 0, 0, 0) none', 'a disabled main button has no fill')
    assert.equal(at.line, 'dashed', 'its outline is drawn')
    assert.doesNotMatch(at.border, /rgba\(0, 0, 0, 0\)/, 'it keeps an outline')
    const got = ratio(luminance(at.ink.match(/[\d.]+/g).slice(0, 3).map((v) => v * (at.ink.startsWith('color(') ? 255 : 1))), ground)
    assert.ok(got >= 4.5, `disabled Accept: ${got.toFixed(2)}:1`)
    console.log(`disabled Accept ${got.toFixed(2)}:1 at ${await p.evaluate(() => innerWidth)}`)
  }
  for (const [w, h] of [[1440, 900], [1280, 800], [1100, 800], [390, 844]]) {
    await p.setViewport(w, h)
    await open({ noText: true })
    await toVerdict()
    assert.equal((await button('Refuse decision 1')).off, false, 'R-4: Refuse waits for no source')
    assert.equal((await button('Accept decision 1')).off, true)
    assert.equal(await why(), 'Open every source to accept: 0 of 1 opened.')
    await click('Refuse decision 1')
    assert.equal(await field(), '', 'no prefill while nothing failed')
    await click('Refuse decision 1')
    await p.evaluate(() => [...document.querySelectorAll('article .verdict button')].find((b) => b.textContent === 'Cancel').click())
    await p.evaluate(() => (document.querySelector('.fr').scrollTop = 0, scrollTo(0, 0)))
    await p.evaluate(() => document.querySelector('article .evb').scrollIntoView({ block: 'center' }))
    await shot('source-closed-' + w)
    const before = w > 900 ? await boxes() : null
    await openSource()
    await wait(() => /Source unreadable/.test(document.querySelector('.ins')?.textContent), 'R-5: an unreadable source says so')
    await wait(() => /object_not_local/.test(document.querySelector('.ins').textContent) && [...document.querySelectorAll('.ins button')].some((b) => b.textContent === 'Retry'), 'with its cause and a Retry')
    assert.equal(await p.evaluate(() => document.querySelector('.ins').getAttribute('aria-label')), TITLE, 'R-11')
    assert.equal(await text('.ins .stitle'), TITLE)
    assert.equal(await text('article .evb .where'), TITLE)
    await shot('unreadable-' + w)
    if (before) {
      assert.deepEqual(await boxes(), before, `R-1 at ${w}: the list and the text keep their place and width`)
      const ins = await p.evaluate(() => { const i = document.querySelector('.ins'); const r = i.getBoundingClientRect(); return { position: getComputedStyle(i).position, left: r.left, pageRight: document.querySelector('.fr').getBoundingClientRect().right, list: document.querySelector('.lp').checkVisibility(), focus: i.contains(document.activeElement) } })
      assert.equal(ins.focus, true, 'the focus goes into the source')
      assert.equal(ins.list, true, 'the list stays')
      if (w >= 1280) assert.ok(ins.left >= ins.pageRight - 1, 'its own column, beside the text')
      else assert.deepEqual([ins.position, ins.left < ins.pageRight], ['absolute', true], 'a drawer over the page')
    }
    await p.press('Escape')
    await wait(() => !document.querySelector('.ins') && document.activeElement?.classList.contains('evb'), 'Escape closes it and the focus goes back')
    assert.equal(await p.evaluate(() => !!document.querySelector('.nosource')?.checkVisibility()), w >= 1280, 'the column stays, with its hint, on a wide screen only')
    await toVerdict()
    assert.equal((await button('Accept decision 1')).off, true, 'R-2: a failed read never counts')
    assert.equal(await why(), `Accept is locked: 1 source could not be read. Retry it, or refuse. Unreadable: ${TITLE}.`)
    assert.equal(await p.evaluate(() => !!document.querySelector('article .verdict .gate.ok, .next.done')), false)
    assert.match(await text('.dock .next'), /1 source could not be read/)
    await offContrast()
    await shot('locked-' + w)
    await click('Refuse decision 1')
    assert.equal(await field(), DRAFT, 'R-6: the refusal is prepared')
    await new Promise((r) => setTimeout(r, 200))
    assert.deepEqual(S.sent, [], 'R-6, R-7: nothing is recorded before the click')
    await shot('prepared-' + w)
    await p.evaluate(() => [...document.querySelectorAll('article .verdict button')].find((b) => b.textContent === 'Record refusal').click())
    await wait(() => /You refused this decision/.test(document.querySelector('article .verdict')?.textContent), 'recorded on the click')
    assert.deepEqual(S.sent.map((x) => [x.verdict, x.reason]), [['rejected', DRAFT]])
    S.noText = false
    await openSource()
    await wait(() => !!document.querySelector('.ins .ln.hit') || [...document.querySelectorAll('.ins button')].some((b) => b.textContent === 'Retry'), 'opened again')
    await p.evaluate(() => [...document.querySelectorAll('.ins button')].find((b) => b.textContent === 'Retry')?.click())
    await wait(() => !!document.querySelector('.ins .ln.hit'), 'R-5: the source is read after all')
    await p.press('Escape')
    await wait(() => !document.querySelector('.ins'), 'reader closed')
    assert.equal((await button('Accept decision 1')).off, false, 'R-3: shown, so it counts and Accept unlocks')
    assert.equal(await why(), 'Every source opened.')
    assert.equal(S.sent.length, 1, 'R-7: reading records nothing')
    assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'no horizontal overflow')
  }
  await p.setViewport(1440, 900)
  // Retry in an open panel: the mark follows without closing it
  await open({ noText: true })
  await openSource()
  await wait(() => [...document.querySelectorAll('.ins button')].some((b) => b.textContent === 'Retry'), 'failed')
  await click('Refuse decision 1')
  assert.equal(await field(), DRAFT)
  await p.evaluate(() => [...document.querySelectorAll('article .verdict button')].find((b) => b.textContent === 'Cancel').click())
  S.noText = false
  await p.evaluate(() => [...document.querySelectorAll('.ins button')].find((b) => b.textContent === 'Retry').click())
  await wait(() => !!document.querySelector('.ins .ln.hit') && !document.querySelector('article [aria-label="Accept decision 1"]').disabled, 'the mark follows the retry')
  assert.equal(await p.evaluate(() => !!document.activeElement.closest('.ins')), true, 'the focus stays in the panel')
  await shot('retried-1440')
  await click('Refuse decision 1')
  assert.equal(await field(), '', 'no prefill once nothing fails')
  await p.evaluate(() => [...document.querySelectorAll('article .verdict button')].find((b) => b.textContent === 'Cancel').click())
  assert.equal(await text('.missing'), 'The report gives no earlier text and no reason.', 'R-10')
  assert.equal(await p.evaluate(() => document.querySelectorAll('.ba > div').length), 1)

  // R-5: it says it is reading at once, and gives up (the 20 s are shortened here)
  const slow = await openPage(started.cdp, started.server.url, dir)
  await slow.addInitScript('const st = window.setTimeout; window.setTimeout = (f, ms, ...a) => st(f, ms === 20000 ? 1500 : ms, ...a)')
  await slow.setViewport(1440, 900)
  S = { ...fresh(), hold: ['diff.excerpt:.config/nextest.toml'] } // one source only: six held reads would keep every connection
  await slow.goto(DEC)
  assert.ok(await slow.waitFor(() => !!document.querySelector('article .evb'), 5000), 'report read')
  await slow.evaluate(() => document.querySelector('article .evb').click())
  assert.ok(await slow.waitFor(() => /Reading lines/.test(document.querySelector('.ins')?.textContent), 500), 'reading is said at once')
  assert.ok(await slow.waitFor(() => /Source unreadable/.test(document.querySelector('.ins').textContent) && /no answer after 20 s/.test(document.querySelector('.ins').textContent), 5000), 'and given up, with that cause')
  assert.ok(await slow.waitFor(() => document.querySelector('article [aria-label="Accept decision 1"]')?.disabled === true, 5000), 'Accept is there and waits')
  S.hold = []
  parked.splice(0).forEach((r) => r.destroy())
  await slow.evaluate(() => [...document.querySelectorAll('.ins button')].find((b) => b.textContent === 'Retry').click())
  assert.ok(await slow.waitFor(() => !!document.querySelector('.ins .ln.hit') && !document.querySelector('article [aria-label="Accept decision 1"]').disabled, 5000), 'read on Retry')
  await slow.close()

  // ST-235 review findings
  const rv = async (name, run) => { await run(); console.log(`ok ST-235 ${name}`) }
  const unreadable = () => wait(() => !!document.querySelector('.ins .unreadable button'), 'the source failed')
  const retry = () => p.evaluate(() => document.querySelector('.ins .unreadable button').click())
  const press = (label) => p.evaluate((l) => [...document.querySelectorAll('article .verdict button')].find((b) => b.textContent === l).click(), label)
  const type = (value) => p.evaluate((v) => { const i = document.querySelector('article .verdict input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, v); i.dispatchEvent(new Event('input', { bubbles: true })) }, value)
  await p.setViewport(1440, 900)

  await rv('1 unmatched decisions take no verdict', async () => {
    const others = () => p.evaluate(() => [...document.querySelectorAll('.other')].map((o) => [o.querySelectorAll('button').length, /No verdict can be recorded here/.test(o.textContent)]))
    for (const [state, n, why] of [[{ base: 'b'.repeat(40) }, 2, 'nothing is linked on another base'], [{ twin: true }, 3, 'the same text twice, and one the report does not state'], [{ reworded: true }, 2, 'other words, the same base']]) {
      S = { ...fresh(), ...state }
      await p.goto('#/review')
      await p.goto(SEL)
      await wait((n) => document.querySelectorAll('.other').length === n, why, n)
      assert.deepEqual(await others(), Array(n).fill([0, true]), why)
    }
  })

  await rv('2 the drawer keeps the focus off the page', async () => {
    const reaches = async (shift) => {
      await p.evaluate(() => document.querySelector('.ins').focus())
      for (let i = 0; i < 14; i++) {
        await p.press('Tab', { shift })
        if (await p.evaluate(() => !!document.activeElement.closest('.fr'))) return true
      }
      return false
    }
    const onRow = (how) => wait(() => !document.querySelector('.ins') && document.activeElement?.classList.contains('evb'), `${how}: the focus is back on the source row`)
    const view = async () => {
      await openSource()
      await wait(() => !!document.querySelector('.ins .ln.hit'), 'read')
      await settled()
    }
    for (const w of [390, 901, 1100, 1279]) {
      await p.setViewport(w, 800)
      await open()
      await view()
      assert.deepEqual([await reaches(true), await reaches(false)], [false, false], `nothing behind the panel is reached at ${w}`)
      await p.evaluate(() => document.querySelector('.ins').focus()) // the Tabs left the focus in the shell's scope controls
      await p.press('Escape')
      await onRow(`Escape at ${w}`)
      await view()
      await click('Close the Inspect panel (Escape)')
      await onRow(`X at ${w}`)
      await view()
      await click('Back to decision 1')
      await onRow(`Back to decision at ${w}`)
    }
    await p.setViewport(1280, 800)
    await open()
    await view()
    assert.equal(await reaches(true), true, 'beside its column the page is reachable')
    await p.setViewport(1279, 800)
    await wait(() => document.querySelector('.fr').inert, 'narrowed under an open source')
    await p.setViewport(1280, 800)
    await wait(() => !document.querySelector('.fr').inert, 'widened again')
    await p.emulateMedia({ 'prefers-reduced-motion': 'reduce' })
    await p.setViewport(1100, 800)
    await open()
    await view()
    await p.press('Escape')
    await onRow('Escape with reduced motion')
    await p.emulateMedia({ 'prefers-reduced-motion': 'no-preference' })
  })
  await p.setViewport(1440, 900)

  await rv('3 the prepared reason follows the sources', async () => {
    await open({ noText: true })
    await click('Refuse decision 1')
    assert.equal(await field(), '')
    await openSource()
    await unreadable()
    await wait((d) => document.querySelector('article .verdict input').value === d, 'a failure under an open, untouched form prefills it', DRAFT)
    S.noText = false
    await retry()
    await wait(() => document.querySelector('article .verdict input').value === '', 'and takes it back once the source is read')
    await open({ noText: true })
    await openSource()
    await unreadable()
    await click('Refuse decision 1')
    await type(`${DRAFT}, seen elsewhere`)
    S.noText = false
    await retry()
    await wait(() => !!document.querySelector('.ins .ln.hit'), 'read')
    assert.equal(await field(), `${DRAFT}, seen elsewhere`, 'a typed text is never touched')
    await press('Record refusal')
    await wait(() => /You refused this decision/.test(document.querySelector('article .verdict')?.textContent), 'recorded')
    assert.deepEqual(S.sent.map((x) => x.reason), [`${DRAFT}, seen elsewhere`])
  })

  await rv('4 Retry under Unexplained changes keeps the focus', async () => {
    await openSummary({ noText: true })
    await p.evaluate(() => document.querySelector('[data-fold=unexplained] > summary').click())
    await wait(() => !!document.querySelector('[data-fold=unexplained] details[data-file]'), 'the files of the fold')
    await p.evaluate(() => document.querySelector('[data-fold=unexplained] details[data-file] > summary').click())
    await wait(() => !!document.querySelector('.unx .unreadable button'), 'an unexplained block failed')
    S.noText = false
    await p.evaluate(() => { const b = document.querySelector('.unx .unreadable button'); b.focus(); b.click() })
    assert.equal(await p.evaluate(() => document.activeElement.className), 'unx')
  })

  await rv('5 Retry on a refused list says it is reading', async () => {
    const panel = () => p.evaluate(() => { const i = document.querySelector('.ins'); return [/Reading lines/.test(i.textContent), /declared repositories could not be read/.test(i.textContent)] })
    for (const comes of [false, true]) {
      S = { ...fresh(), noProjects: true }
      await p.goto(DEC)
      await wait(() => !!document.querySelector('article .evb'), 'report read')
      await openSource()
      await unreadable()
      const held = (S.held = [])
      S.noProjects = !comes
      await retry()
      for (let i = 0; i < 100 && !held.length; i++) await new Promise((r) => setTimeout(r, 50))
      await new Promise((r) => setTimeout(r, 300))
      assert.deepEqual(await panel(), [true, false], 'reading until the list answers')
      S.held = null
      held.forEach((go) => go())
      if (comes) await wait(() => !!document.querySelector('.ins .ln.hit'), 'read with the list that came')
      else await wait(() => /declared repositories could not be read \(store_busy: no list\)/.test(document.querySelector('.ins').textContent), 'the same refusal again is said again')
    }
    const late = await openPage(started.cdp, started.server.url, dir)
    await late.addInitScript('const st = window.setTimeout; window.setTimeout = (f, ms, ...a) => st(f, ms === 20000 ? 1500 : ms, ...a)')
    S = { ...fresh(), noProjects: true }
    await late.goto(DEC)
    assert.ok(await late.waitFor(() => !!document.querySelector('article .evb'), 8000), 'report read')
    await late.evaluate(() => document.querySelector('article .evb').click())
    assert.ok(await late.waitFor(() => !!document.querySelector('.ins .unreadable button'), 5000), 'refused')
    const held = (S.held = [])
    await late.evaluate(() => document.querySelector('.ins .unreadable button').click())
    assert.ok(await late.waitFor(() => /no answer after 20 s/.test(document.querySelector('.ins').textContent), 5000), 'a list that does not answer is given up')
    S.held = null
    held.forEach((go) => go())
    await late.close()
  })

  await rv('6 the row of a failed source', async () => {
    await open({ noText: true })
    await openSource()
    await unreadable()
    assert.equal(await text('article .evb .state'), 'not readable')
  })

  await rv('8 the panel over the page repeats the decision, the pill holds its words', async () => {
    const said = () => p.evaluate(() => { const e = document.querySelector('.ins .idec'); return e?.getClientRects().length ? e.textContent : null })
    for (const [w, text] of [[1280, null], [1100, dec.after.text], [390, dec.after.text]]) {
      await p.setViewport(w, 800)
      await open()
      await openSource()
      await wait(() => !!document.querySelector('.ins .ln.hit'), 'read')
      assert.equal(await said(), text, `the decision in the panel at ${w}`)
    }
    for (const w of [1000, 1100, 1200, 1440]) {
      await p.setViewport(w, 800)
      await open({ noText: true })
      await openSource()
      await unreadable()
      const pill = await p.evaluate(() => { const e = document.querySelector('.dock .next'); return [e.textContent.trim(), e.scrollWidth <= e.clientWidth, document.querySelector('.dock').getBoundingClientRect().height <= 56] })
      assert.deepEqual(pill, ['1 source could not be read', true, true], `the pill at ${w}`)
    }
    await p.setViewport(1440, 900)
  })

  await rv('9 the old list sends the pilot to the decision, and accepts nothing', async () => {
    for (const [reworded, id] of [[false, `dec-${dec.id}`], [true, 'sum-config:.config/nextest.toml']]) {
      S = { ...fresh(), reworded }
      await p.goto(`#/review?m=live&sel=${encodeURIComponent(`pr:${LOC}`)}`)
      await wait(() => [...document.querySelectorAll('a')].some((a) => a.textContent === 'Read the sources and decide'), 'the old list links to the page')
      assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('main button')].map((b) => b.textContent.trim()).filter((t) => /accept/i.test(t))), [], 'no Accept in the old list')
      assert.equal(await p.evaluate(() => [...document.querySelectorAll('main button')].filter((b) => b.textContent.trim() === 'Reject').length), 0, 'no verdict from the old list: it links to the decision')
      await p.evaluate(() => [...document.querySelectorAll('a')].find((a) => a.textContent === 'Read the sources and decide').click())
      await wait((x) => document.activeElement?.id === x, 'the decision has the focus', id)
      assert.deepEqual(S.sent, [])
    }
  })

  await rv('10 another text under the same head is read anew', async () => {
    const opened = () => p.evaluate(() => document.querySelector('article .eh .ml')?.textContent)
    const readAgain = async (head) => {
      const n = S.reports
      S.head = head
      await click('Refresh')
      await wait(() => [...document.querySelectorAll('.callout')].some((c) => /The head moved since this report was built/.test(c.textContent)), `the list says ${head.slice(0, 4)}`)
      await p.evaluate(() => [...document.querySelectorAll('.callout button')].find((b) => b.textContent === 'Read again').click())
      await wait(() => document.querySelector('article') && ![...document.querySelectorAll('.callout')].some((c) => /The head moved since/.test(c.textContent)), 'read again')
      assert.equal(S.reports, n + 1)
    }
    await open()
    await openSource()
    await wait(() => !!document.querySelector('.ins .ln.hit'), 'read')
    assert.match(await opened(), /1 of 1 opened/)
    await readAgain('c'.repeat(40)) // the branch moves, then comes back
    await readAgain(fresh().head)
    assert.match(await opened(), /1 of 1 opened/, 'the same text stays read')
    await readAgain('c'.repeat(40))
    Object.assign(S, { moved: true, base: 'e'.repeat(40) })
    await readAgain(fresh().head)
    assert.match(await opened(), /0 of 1 opened/, 'the source shown before does not count for the new text')
    await wait(() => !!document.querySelector('article .verdict .vcons'), 'the summary is read again')
    assert.equal(await why(), 'Open every source to accept: 0 of 1 opened.')
  })

  await rv('11 the same decision asked again has the focus again', async () => {
    await open()
    const at = `${SEL}&g=${encodeURIComponent('module:apart')}`
    for (const again of ['first', 'again']) {
      await p.evaluate((h) => { location.hash = h }, at)
      await wait(() => document.activeElement?.id === 'sum-module:apart', again)
      await p.evaluate((h) => { document.activeElement.blur(); location.hash = h }, SEL)
      await settled()
    }
    // the summary fails, then comes back: the focus stays where the pilot put it
    await p.evaluate((h) => { location.hash = h }, at)
    await wait(() => document.activeElement?.id === 'sum-module:apart', 'once more')
    S.noSummary = true
    await click('Read the decision summary again')
    await wait(() => !document.querySelector('[id="sum-module:apart"]'), 'the summary is refused')
    await p.evaluate(() => document.querySelector('.purpose a').focus())
    S.noSummary = false
    await click('Read the decision summary again')
    await wait(() => !!document.querySelector('[id="sum-module:apart"]'), 'the summary is back')
    await settled()
    assert.ok(await p.evaluate(() => !!document.activeElement.closest('.purpose')), 'the focus is not taken')
  })

  await rv('12 a decision without any source is never accepted, and can be refused', async () => {
    S = { ...fresh(), noSource: true }
    await p.goto('#/review')
    await p.goto(DEC)
    await wait(() => !!document.querySelector('article .verdict .vcons'), 'the decision is matched')
    assert.deepEqual(await p.evaluate(() => { const v = document.querySelector('article .verdict'), [a, r] = v.querySelectorAll('.vcons button'); return [document.querySelectorAll('article .evb').length, a.textContent, a.disabled, r.textContent, r.disabled, v.querySelector('.gate').textContent, v.querySelector('.gate').classList.contains('ok')] }),
      [0, 'Accept', true, 'Refuse', false, 'Accept is locked: the report gives no source for this decision. You can refuse it.', false])
  })

  await rv('7 only Accept waits for the sources', async () => {
    await openSummary()
    await p.evaluate(() => document.querySelector('[data-fold=report] > summary').click())
    await wait(() => !!document.querySelector('.legend li'), 'the legend')
    assert.match(await text('.legend li:nth-child(4)'), /^You can refuse at any time, and accept once every source is open\. A decision without a source cannot be accepted\./)
    await p.goto('#/review?m=examples&sel=f476')
    await wait(() => document.querySelectorAll('.purpose a').length === 2, 'the example, not the page before it')
    await p.evaluate(() => document.querySelector('[data-fold=report] > summary').click())
    await wait(() => !!document.querySelector('.legend li'), 'the legend')
    assert.equal(await text('.legend li:nth-child(4)'), 'Accept waits for every source to be open; refuse and ask never do. Not on this sample data.')
    await p.evaluate(() => document.querySelector('.purpose a').click())
    await wait(() => !!document.querySelector('article .verdict .vcons'), 'its first decision')
    assert.deepEqual(await p.evaluate(() => [...document.querySelector('article .verdict').querySelectorAll('.vcons')].map((v) => /Waits for the evidence/.test(v.textContent))), [true, false, false])
  })

  await open({ head: 'c'.repeat(40) })
  await wait(() => /head moved/i.test(document.querySelector('article .verdict .gate')?.textContent), 'another head on the list turns the verdicts off')
  assert.equal((await button('Accept decision 1')).off, true)
  assert.match(await text('.ledger'), /cccccccc/, 'the checks of the other head are not claimed')
  await shot('moved')

  // the old list says it too, and offers to compute again (ST-225)
  S = { ...fresh(), oldSummary: true }
  await p.goto(`#/review?m=live&sel=${encodeURIComponent(`pr:${LOC}`)}&t=base`)
  await wait(() => /Base evaluation unknown/.test(document.body.innerText) && [...document.querySelectorAll('button')].some((b) => /Compute decision summary/.test(b.textContent)), 'the old list says the base evaluation is unknown')

  S = fresh()
  await p.goto(`#/review?m=live&sel=${encodeURIComponent(`pr:${LOC}`)}`)
  await wait(() => !!document.querySelector('button[aria-expanded="true"]') && [...document.querySelectorAll('button')].some((b) => b.textContent.trim() === 'Merge'), 'the old list opens on the pull request, with its merge')
  await click('Merge')
  await wait(() => /Merged/.test(document.body.innerText), 'the old list still merges')
  // what the old list says it saw (RG-22) is not settled here: the pilot read no report there
  assert.deepEqual(S.merges.map(({ report: _r, review_version: _v, ...m }) => m), [{ environment: 'personal', locator: LOC, head: HEAD, base: 'main', title: `Merge ${LOC}: Nextest configuration`, message: '' }])
  // the old list keeps the head that was refused: the next one is the pilot's to read
  S = { ...fresh(), mergeAnswer: 'pr_head_moved' }
  await p.goto(`#/review?m=live&sel=${encodeURIComponent(`pr:${LOC}`)}&t=moved`)
  await wait(() => [...document.querySelectorAll('button')].some((b) => b.textContent.trim() === 'Merge' && !b.disabled), 'the old list, again')
  const asked = S.refreshes
  S.head = 'c'.repeat(40)
  await click('Merge')
  await wait(() => /read it again/.test(document.querySelector('.mergebox')?.textContent), 'the refusal is in the box')
  await new Promise((r) => setTimeout(r, 400))
  assert.equal(S.refreshes, asked, 'the row does not move to a head nobody read')
  assert.match(await text('.mergebox'), /read it again/)
  // the same for a branch: the row stays where the pilot read it
  S = { ...fresh(), mergeAnswer: 'pr_target_moved' }
  await p.goto(`#/review?m=live&sel=${encodeURIComponent(`pr:${LOC}`)}&t=target`)
  await wait(() => /merges into main/.test(document.querySelector('.mergebox')?.textContent), 'the box names the branch')
  const atMain = S.refreshes
  S.into = 'release'
  await click('Merge')
  await wait(() => /another branch/.test(document.querySelector('.mergebox')?.textContent), 'the refusal is in the box')
  await new Promise((r) => setTimeout(r, 400))
  assert.equal(S.refreshes, atMain, 'the row does not move to a branch nobody read')
  // a refusal shown for one branch does not follow the pull request to another branch
  S = { ...fresh(), mergeAnswer: 'merge_refused' }
  await p.goto(`#/review?m=live&sel=${encodeURIComponent(`pr:${LOC}`)}&t=reason`)
  await wait(() => /merges into main/.test(document.querySelector('.mergebox')?.textContent), 'main again')
  await click('Merge')
  await wait(() => /The analysis is partial/.test(document.querySelector('.mergebox [role="alert"]')?.textContent), 'the refusal of the merge is shown')
  S.into = 'release'
  await click('Refresh')
  await wait(() => /merges into release/.test(document.querySelector('.mergebox')?.textContent), 'the box names the new branch')
  assert.equal(await p.evaluate(() => !!document.querySelector('.mergebox [role="alert"]')), false, 'what was refused for main is not shown for release')
  assert.equal(S.merges.length, 1)
  await p.close()
  console.log('PASS ST-220 live')
} finally { await cleanup(started) }
