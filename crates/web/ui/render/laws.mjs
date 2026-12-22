// ST-205 T-1. Run after the UI build: the Laws page against a stubbed service (LW-81, LW-102, LW-111, LW-112). No engine, no network. An argument names the folder of the captures.
import { cleanup, connect, findChrome, launchChrome, openPage } from './check.mjs'
import { existsSync, mkdirSync, mkdtempSync, readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const DIST = fileURLToPath(new URL('../../dist/', import.meta.url))
const ATLAS = new URL('../../../../fixtures/mvp/atlas/tree/base/laws/', import.meta.url)
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.png': 'image/png' }
const HEAD = 'f52a19c0'.repeat(5)
const A = '/r/atlas'
const B = '/r/beta'

const LAW = `% Temporary share links.
\\domain sharing
\\rigor Full

\\temporal TMP-01 "A share link expires at its end time"
\\when link \\created
\\at link.ends_at
\\then link.status \\becomes Expired

% The grace period ends the reading.
\\refusal REF-01 "No new page <img src=x onerror=document.title='owned'> through an expired link"
\\when link.status = Expired
\\unless request.opened_at < link.ends_at \\and request.at < link.grace_ends
\\reject \\with link_expired

\\invariant INV-01 "A page is served only to the link's \u202eaudience"
\\forall page_request
\\ensure page_request.reader \\in page_request.link.audience
`
const pass = (id, o = {}) => ({ id, verdict: 'PASS', detail: '14 of 10 activations', at: 1766404800, head: HEAD, ...o })
const sharing = () => ({
  domain: 'sharing', law: LAW, spec: readFileSync(new URL('sharing.spec', ATLAS), 'utf8'), skeleton_lock: 'locked', locked_by: ['AT-12'],
  diagnostics: [
    { line: 13, col: 59, code: 'missing', kind: 'resolve', message: 'no Rust item resolves `link.grace_ends`' },
    { line: 40, col: 1, code: 'syntax', kind: 'syntax', message: 'a line that is not here' },
    { line: 9, col: 1, code: 'spec_drift', kind: 'resolve', message: 'the spec is older' },
  ],
  verdicts: [pass('REF-01'), { ...pass('TMP-01'), verdict: 'FAIL', detail: 'expired_at_noon failed' }, pass('OLD-07')],
})
const empty = (domain, law) => ({ domain, law, spec: '', skeleton_lock: 'free', locked_by: [], diagnostics: [], verdicts: [] })
const fresh = () => ({ open: true, sent: [], warns: [], slow: {}, refused: [], verify: null, repos: { [A]: () => [sharing()], [B]: () => [empty('other', '\\domain other\n\\refusal REF-01 "Another refusal"\n\\when a = B\n\\reject \\with no\n\\refusal REF-09 "Only here"\n'), empty('bare', '\\domain bare\n')] } })
/** A law with a used-twice id that has a result, and enough rules to scroll. */
const long = () => ({ ...empty('long', `\\domain long\n${Array.from({ length: 40 }, (_, i) => `\\invariant INV-${i + 10} "Rule ${i + 10}"\n`).join('')}\\refusal REF-01 "first"\n\\refusal REF-01 "second"\n`), verdicts: [pass('REF-01')] })
let S = fresh()

const refuse = (id, message) => ({ ok: false, error: { id, message } })
const answer = (action, input) => {
  switch (action) {
    case 'actions': return { actions: ['law.status', 'law.compile', 'law.verify', 'anvil.project.list', 'anvil.module.list'].map((name) => ({ name, pilot_only: false })) }
    case 'anvil.module.list': return { modules: ['ctdd', 'anvil'].map((id) => ({ id, enabled: true })) }
    case 'presence': return { open: S.open, remaining_s: S.open ? 600 : 0, authenticators: [], minutes: 15, sandbox: true }
    case 'presence/open-simulated': return { secret: 's' }
    case 'anvil.project.list': return { projects: [{ name: 'p', environment: 'personal', repos: Object.keys(S.repos) }] }
    case 'law.status': return S.refused.includes(input.repo) ? refuse('repo_unreadable', 'the repository could not be read') : { domains: S.repos[input.repo]() }
    case 'law.compile': S.sent.push(['law.compile', input]); return { diagnostics: S.warns }
    case 'law.verify': S.sent.push(['law.verify', input]); return S.verify ?? refuse('verify_failed', 'TMP-01 FAIL expired_at_noon failed')
    // as the server does (serve/gate.rs): neither action is pilot-only
    case 'pilot/law.compile': case 'pilot/law.verify': S.sent.push(action); return refuse('not_pilot_action', 'not a pilot action')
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
      const input = JSON.parse(body || url.searchParams.get('input') || '{}')
      const action = url.pathname.slice(5)
      const late = S.slow[action] ?? S.slow[input.repo]
      if (late) await new Promise((r) => setTimeout(r, late))
      const d = answer(action, input)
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

const at = (g, sel) => `#/laws?g=${encodeURIComponent(g)}&sel=${encodeURIComponent(sel)}`
const started = {}
const dir = process.argv[2] ?? mkdtempSync(join(tmpdir(), 'anvil-laws-'))
mkdirSync(dir, { recursive: true })
console.log(dir)
try {
  started.server = await serve()
  started.chrome = await launchChrome(findChrome())
  started.cdp = await connect(started.chrome.wsUrl)
  const p = await openPage(started.cdp, started.server.url, dir)
  const text = (sel) => p.evaluate((s) => document.querySelector(s)?.textContent ?? '', sel)
  const wait = async (fn, why, arg) => assert.ok(await p.waitFor(fn, 5000, arg), `${why} | page: ${(await p.evaluate(() => document.querySelector('main')?.innerText ?? document.body.innerText)).slice(0, 700)}`)
  const shot = async (name) => (await p.waitFor(() => document.getAnimations().every((a) => a.playState !== 'running' || a.effect.getTiming().iterations === Infinity), 3000), p.save(name + '.png', await p.screenshot()))
  const box = (sel) => p.evaluate((s) => { const r = document.querySelector(s)?.getBoundingClientRect(); return r && { l: r.left, r: r.right, t: r.top, w: r.width, h: r.height } }, sel)
  const noSideways = () => p.evaluate(() => document.documentElement.scrollWidth <= innerWidth && [...document.querySelectorAll('main, .fr, .lp')].every((e) => e.scrollWidth <= e.clientWidth + 1))
  const button = (repo, label) => p.evaluate(([r, l]) => { const b = [...document.querySelectorAll(`section[aria-label="Laws of ${r}"] button`)].find((x) => x.textContent.trim() === l); return b ? { off: b.disabled } : null }, [repo, label])
  const click = (repo, label) => p.evaluate(([r, l]) => [...document.querySelectorAll(`section[aria-label="Laws of ${r}"] button`)].find((x) => x.textContent.trim() === l).click(), [repo, label])
  const rule = () => wait(() => /REF-01/.test(document.querySelector('.fr h1')?.textContent), 'the rule is open')

  for (const [w, h] of [[1440, 900], [390, 844]]) {
    // the list
    S = fresh()
    await p.setViewport(w, h)
    await p.goto('#/laws')
    await wait(() => document.querySelectorAll('.lp a.li .num').length === 5, 'the five rules of two repositories')
    assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('.lp a.li .num')].map((x) => x.textContent)), ['TMP-01', 'REF-01', 'INV-01', 'REF-01', 'REF-09'])
    assert.match(await text(`section[aria-label="Laws of ${B}"]`), /bare[\s\S]*No rule/, 'a law without a rule says so')
    assert.equal(await p.evaluate(() => document.title.includes('owned') || !!document.querySelector('main img[src="x"]')), false, 'a law is text, never markup')
    assert.ok(await noSideways(), 'the list never goes sideways')
    assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('.lp a.li .sub')].slice(0, 3).map((x) => x.textContent)), ['fail · may be old', 'pass · may be old', 'no result'], 'the list says no more than the page')
    if (w === 390) assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('.lp a, .lp button')].filter((e) => e.getBoundingClientRect().height < 44).map((e) => e.textContent)), [], 'touch targets of 44 px')
    await shot('list-' + w)

    // one rule
    await p.evaluate(() => [...document.querySelectorAll('.lp a.li')].find((x) => x.querySelector('.num')?.textContent === 'REF-01').click())
    await rule()
    assert.equal(await p.evaluate(() => location.hash), at(A, 'sharing/REF-01'))
    const page = await text('.fr')
    assert.match(page, /pass at f52a19c, 2025-12-22\. Whether it still holds is not known\./)
    assert.match(page, /14 of 10 activations/, 'the detail the engine gives is shown')
    assert.match(page, /The compiled spec is older than this law/)
    assert.match(page, /Generated by the compiler/)
    assert.match(page, /OLD-07/, 'a result whose rule is gone is listed')
    assert.doesNotMatch(page, /the spec is older/, 'an old spec is no finding and no name')
    assert.match(page, /Skeleton locked by AT-12/)
    assert.doesNotMatch(page, /every name resolves|model check: passed|\b(safe|valid|correct|verified|proven)\b/i)
    assert.equal(await p.evaluate(() => document.querySelectorAll('.laws .seal.struck').length), 0, 'nothing is struck without the word of the engine')
    assert.equal(await p.evaluate(() => document.querySelectorAll('.src .ln[data-line]').length), 18, 'the whole law, as the compiler counts its lines')
    assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('.src .ln.hit')].map((x) => Number(x.dataset.line))), [11, 12, 13, 14], 'the lines of the rule are marked')
    assert.match(await text('.src .ln[data-line="16"]'), /⟨U\+202E⟩audience/, 'a direction character is written out')
    assert.equal(await p.evaluate(() => document.querySelector('.src .ln[data-line="13"]').nextElementSibling?.matches('.fnd') && /missing/.test(document.querySelector('.src .fnd').textContent)), true, 'a finding sits under its line, with its code')
    assert.match(await text('.finds'), /2 findings when this law was read/)
    assert.match(await text('.finds'), /line 40 is not in this text/)
    assert.equal(await p.evaluate(() => document.querySelectorAll('.finds svg').length >= 2), true, 'a finding has a mark, not only a colour')
    await p.evaluate(() => [...document.querySelectorAll('.finds button')].find((b) => /missing/.test(b.textContent)).click())
    await wait(() => document.activeElement?.dataset.line === '13', 'an entry of the list moves the focus to its line')
    assert.ok(await noSideways(), 'the page never goes sideways')
    const [leaf, src] = [await box('.fr .folio'), await box('.src')]
    if (w === 1440) {
      const list = await box('.lp')
      assert.ok(list.r <= leaf.l + 1 && leaf.r <= src.l + 1 && src.r <= w, 'list, rule and source side by side')
      assert.ok(leaf.w >= 380 && src.w >= 480, `room to read: rule ${leaf.w}, source ${src.w}`)
    } else {
      assert.equal(await p.evaluate(() => getComputedStyle(document.querySelector('.lp')).display), 'none', 'one thing at a time on a phone')
      assert.ok(await p.evaluate(() => { const c = document.querySelector('.src .code'); return c.scrollWidth > c.clientWidth && getComputedStyle(c).overflowX !== 'visible' }), 'the source scrolls in its own box')
      assert.deepEqual(await p.evaluate(() => [...document.querySelectorAll('.fr a, .fr button, .fr summary')].filter((e) => e.checkVisibility() && e.getBoundingClientRect().height < 44).map((e) => e.textContent)), [], 'touch targets of 44 px')
    }
    await p.evaluate(() => (document.activeElement?.blur(), document.querySelectorAll('.fr, main, .src .code').forEach((e) => (e.scrollTop = e.scrollLeft = 0))))
    await shot('rule-' + w)
    if (w === 390) {
      await p.evaluate(() => document.querySelector('.src').scrollIntoView())
      await shot('source-390')
      await p.evaluate(() => document.querySelector('.fr .backb').click())
      await wait(() => getComputedStyle(document.querySelector('.lp')).display !== 'none', 'the way back opens the list')
    }

    // a rule nobody checked, a rule that failed
    await p.goto(at(A, 'sharing/INV-01'))
    await wait(() => /No result recorded\. This does not mean it holds\./.test(document.querySelector('.fr')?.textContent), 'no result is said as such')
    await p.goto(at(A, 'sharing/TMP-01'))
    await wait(() => !!document.querySelector('.fr .seal.broken'), 'a failure is broken, however old')
    await shot('failed-' + w)
  }
  await p.setViewport(1440, 900)

  // an id used twice, and a rule opened from the bottom of a long list
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    S = { ...fresh(), repos: { [A]: () => [long()] } }
    await p.setViewport(w, h)
    await p.goto('#/laws')
    await wait(() => document.querySelectorAll('.lp a.li .num').length === 42, 'a long list')
    assert.match(await p.evaluate(() => [...document.querySelectorAll('.lp a.li .sub')].at(-1).textContent), /id used twice/)
    await p.evaluate(() => { const a = [...document.querySelectorAll('.lp a.li')].at(-1); a.scrollIntoView(); a.click() })
    await rule()
    assert.match(await text('.fr'), /This id is used twice in this law: no result can be attached to it\./)
    assert.doesNotMatch(await text('.fr'), /No result recorded/, 'and no result is denied')
    assert.match(await text('.fr'), /Results attached to no rule[\s\S]*REF-01 pass/, 'its result is shown apart')
    assert.equal(await p.evaluate(() => document.querySelectorAll('.src .ln.hit').length), 2)
    await wait(() => { const b = document.querySelector('.fr h1').getBoundingClientRect(); return b.top >= 0 && b.bottom <= innerHeight }, 'the rule opens at its title')
    if (w === 390) await wait(() => document.activeElement === document.querySelector('.fr h1'), 'the focus follows on a phone')
    await shot('twice-' + w)
    if (w === 390) {
      await p.evaluate(() => document.querySelector('.fr .backb').click())
      await wait(() => { const a = document.activeElement; const b = a?.getBoundingClientRect(); return a?.matches('.lp a.li') && /REF-01/.test(a.textContent) && b.top >= 0 && b.bottom <= innerHeight }, 'the way back returns to the rule just left')
    }
  }

  // a window between the two: the source goes under the rule
  S = fresh()
  await p.setViewport(1000, 800)
  await p.goto(at(A, 'sharing/REF-01'))
  await rule()
  assert.ok((await box('.fr .folio')).w >= 560 && (await box('.src')).w >= 560 && (await box('.src')).h >= 250, 'room for both')
  assert.ok(await noSideways())
  await shot('rule-1000')
  await p.setViewport(1440, 900)

  // the whole file, and an empty spec
  await p.goto(at(B, 'bare/'))
  await wait(() => /bare/.test(document.querySelector('.fr h1')?.textContent), 'a file without a rule opens')
  assert.match(await text('.fr'), /No finding when this law was read\. This is not a test result and not a proof\./)
  assert.match(await text('.fr'), /No spec is generated yet/)

  // addresses
  await p.goto('#/laws?sel=REF-09')
  await wait(() => /Only here/.test(document.querySelector('.fr h1')?.textContent), 'an id that one law has opens it')
  await p.goto('#/laws?sel=REF-01')
  await wait(() => /REF-01 names 2 rules: sharing in \/r\/atlas, other in \/r\/beta/.test(document.querySelector('[role=status].say')?.textContent), 'an id that two laws have says which')
  await p.goto(at(A, 'sharing/REF-77'))
  await wait(() => /sharing\/REF-77 is not in the laws of this scope/.test(document.querySelector('[role=status].say')?.textContent), 'an unknown rule says so')
  await p.setViewport(390, 844)
  assert.ok((await box('.say')).h > 0, 'on a phone too, over the list')
  await p.setViewport(1440, 900)

  // an address is not judged before every law is read
  S = { ...fresh(), slow: { [B]: 1200 } }
  await p.goto('#/laws?sel=REF-09')
  await wait(() => document.querySelectorAll('.lp a.li .num').length === 3, 'the first repository is read')
  assert.equal(await p.evaluate(() => !!document.querySelector('.say')), false, 'nothing is said missing while a repository is still read')
  assert.match(await text(`section[aria-label="Laws of ${B}"]`), /Reading/)
  await wait(() => /Only here/.test(document.querySelector('.fr h1')?.textContent), 'then the rule opens')

  // a repository that cannot be read
  S = { ...fresh(), refused: [A, B] }
  await p.goto('#/laws')
  await wait(() => /the repository could not be read/.test(document.querySelector('.lp')?.textContent), 'a refused read says why')

  // an address and a repository that cannot be read: neither missing nor the only one
  S = { ...fresh(), refused: [A] }
  await p.goto(at(A, 'sharing/REF-01'))
  await wait(() => /\/r\/atlas could not be read, so sharing\/REF-01 cannot be looked up\./.test(document.querySelector('.say')?.textContent), 'the read failed, not the rule')
  await p.goto('#/laws?sel=REF-01')
  await wait(() => /\/r\/atlas could not be read, so REF-01 cannot be looked up\./.test(document.querySelector('.say')?.textContent), 'the rule of the other repository does not open as the only one')
  assert.equal(await p.evaluate(() => !!document.querySelector('.fr h1')), false)

  // a short id waits for every repository before it opens
  S = { ...fresh(), slow: { [B]: 1200 } }
  await p.goto('#/laws?sel=REF-01')
  await wait(() => document.querySelectorAll('.lp a.li .num').length === 3, 'the first repository is read')
  assert.equal(await p.evaluate(() => !!document.querySelector('.fr h1')), false, 'nothing opens while a repository is still read')
  assert.match(await text('.fr'), /Reading/)
  await wait(() => /REF-01 names 2 rules/.test(document.querySelector('.say')?.textContent), 'then both are named')

  // compile and verify: same calls, main checkout, one Touch ID window
  S = fresh()
  await p.goto('#/laws')
  await wait(() => document.querySelectorAll('.lp a.li .num').length === 5, 'read')
  assert.match(await text(`section[aria-label="Laws of ${A}"]`), /main checkout/i)
  await wait(() => [...document.querySelectorAll('.lp button')].some((b) => b.textContent.trim() === 'Verify' && !b.disabled), 'on in an open window')
  await click(A, 'Compile (check)')
  await wait(() => /no finding/i.test(document.querySelector('section[aria-label="Laws of /r/atlas"] [role=status]')?.textContent), 'compiled')
  await click(A, 'Verify')
  await wait(() => /TMP-01 FAIL/.test(document.querySelector('section[aria-label="Laws of /r/atlas"]')?.textContent), 'the answer of the verification is shown')
  assert.deepEqual(S.sent, [['law.compile', { check: true, repo: A }], ['law.verify', { repo: A }]])
  await shot('verify')
  S.warns = ['laws/sharing.law:5:1: a warning']
  await click(A, 'Compile (check)')
  await wait(() => /a warning/.test(document.querySelector('section[aria-label="Laws of /r/atlas"]')?.textContent), 'a good compilation may still say something')
  assert.doesNotMatch(await text(`section[aria-label="Laws of ${A}"] [role=status]`), /no finding/i)
  S.verify = { verdicts: ['REF-01 PASS 14 of 10 activations'], diagnostics: ['hits.txt:3:1: record_malformed'] }
  await click(A, 'Verify')
  await wait(() => /record_malformed/.test(document.querySelector('section[aria-label="Laws of /r/atlas"]')?.textContent), 'what a good verification still says is shown')
  assert.match(await text(`section[aria-label="Laws of ${A}"]`), /Answer of \d\d:\d\d UTC[\s\S]*REF-01 PASS 14 of 10/, 'an answer carries its time')
  assert.equal(await p.evaluate(() => document.querySelectorAll('.lp .acts .good').length), 0, 'and is not drawn as a lasting success')

  // ST-238 P-0: Verify and the other actions do not wait for each other; a second Verify is told so
  const said = (repo, what) => p.waitFor(([r, w]) => document.querySelector(`section[aria-label="Laws of ${r}"]`)?.textContent.includes(w), 5000, [repo, what])
  const again = async (slow) => {
    S = { ...fresh(), slow }
    await p.goto('#/laws')
    await wait(() => [...document.querySelectorAll('.lp button')].some((b) => b.textContent.trim() === 'Verify' && !b.disabled), 'on in an open window')
  }
  await again({ 'law.verify': 2500 })
  await click(A, 'Verify')
  assert.ok(await said(A, 'Verify running'), 'the verification is shown')
  await click(A, 'Compile (check)')
  assert.ok(await said(A, 'Compiled, no finding.'), 'another action is answered during a verification')
  assert.ok((await text(`section[aria-label="Laws of ${A}"]`)).includes('Verify running'), 'which is still running')
  assert.ok(await said(A, 'TMP-01 FAIL'), 'and gives its answer at its end')
  assert.deepEqual(S.sent.map((x) => x[0]), ['law.compile', 'law.verify'], 'both were sent')

  await again({ 'law.compile': 2500 })
  await click(A, 'Compile (check)')
  await click(A, 'Verify')
  assert.ok(await said(A, 'TMP-01 FAIL'), 'a verification does not wait for another action')
  assert.ok(await said(A, 'Compiled, no finding.'), 'which ends too')
  assert.deepEqual(S.sent.map((x) => x[0]), ['law.verify', 'law.compile'], 'the verification ended first')

  await again({})
  S.verify = refuse('law_verify_running', 'law.verify is already running on /r/beta since 2026-12-22 21:27 UTC.')
  await click(A, 'Verify')
  assert.ok(await said(A, 'already running on /r/beta'), 'the run in progress is named')
  assert.ok(!(await text(`section[aria-label="Laws of ${A}"]`)).includes('No verdict was recorded'), 'it may still record one')
  assert.deepEqual(await button(A, 'Verify'), { off: false }, 'and Verify can be asked again')

  S = { ...fresh(), open: false }
  await p.goto('#/laws')
  await wait(() => document.querySelectorAll('.lp a.li .num').length === 5, 'read, window closed')
  assert.deepEqual([await button(A, 'Compile (check)'), await button(A, 'Verify')], [{ off: true }, { off: true }])
  assert.match(await text(`section[aria-label="Laws of ${A}"]`), /Open the Touch ID window first/)
  await p.close()
  console.log('PASS ST-205 laws')
} finally { await cleanup(started) }
