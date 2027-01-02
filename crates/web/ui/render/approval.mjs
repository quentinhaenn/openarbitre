// ST-239. Run after the UI build: approving each phase on evidence that was shown. No engine, no network.
import assert from 'node:assert/strict'
import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { cleanup, connect, findChrome, launchChrome, openPage, serveDist } from './check.mjs'

const HEX = 'ab'.repeat(32)
const SHEET = '# ST-9\n**T-1 t**\n- Rules: RG-9-1\n- Files: a.rs, t.rs\n- Reuse: z\n'
const DECIDE = 'agents.chantier.decide'

/** An engine that answers from `S`; the page's writes are kept in `__sent`. */
const engine = (S) => {
  let generation = 0
  let wake
  window.__S = S
  window.__sent = []
  window.__bump = (patch) => { Object.assign(S, patch); generation++; wake?.() }
  const RESERVED = ['agents.chantier.decide', 'anvil.module.switch']
  const reply = (body) => new Response(JSON.stringify(body))
  const no = (message, id = 'refused') => reply({ ok: false, error: { id, message } })
  const item = (project) => ({ ...S.items[project], actions: ['validate', 'resume'].map((option) => ({ action: option, label: option, name: 'agents.chantier.decide', option, enabled: true, reason: '', takes_note: option === 'resume', confirm: false, expects: { chantier: 'st-9', rev: S.items[project].rev, ...(option === 'validate' ? { digest: S.items[project].digest } : {}) } })).concat(S.extend ? [{ action: 'resume_extend_cap', label: 'Resume with a higher cap', name: 'agents.chantier.decide', option: 'resume', enabled: true, reason: '', takes_note: true, confirm: false, expects: { chantier: 'st-9', rev: S.items[project].rev, extend_cap: 'true' } }] : []) })
  window.fetch = async (url, init) => {
    const u = new URL(url, location.href)
    const action = u.pathname.replace('/api/', '')
    if (action === 'changes') { await new Promise((r) => (wake = r)); return reply({ ok: true, data: { generation } }) }
    const input = init?.body ? JSON.parse(init.body) : JSON.parse(u.searchParams.get('input') ?? '{}')
    // like the server, an action sent by the other route is refused
    if (action.startsWith('pilot/') !== RESERVED.includes(action.replace('pilot/', ''))) return no('this action goes by the other route', 'not_pilot_action')
    if (action.startsWith('pilot/')) { window.__sent.push([action.slice(6), input.input]); if (action === 'pilot/anvil.module.switch' && !S.refuse) { S.off = !input.input.enabled; generation++; wake?.() } return S.refuse ? reply({ ok: false, error: S.refuse }) : reply({ ok: true, data: { sent_to: 'orchestrator' } }) }
    const projects = Object.keys(S.items)
    const of = (p) => (p ? S.items[p] && p : projects.length === 1 ? projects[0] : undefined)
    const data = {
      actions: () => ({ actions: S.actions.filter((n) => !S.off || !n.startsWith('repo.')).map((name) => ({ name, pilot_only: RESERVED.includes(name) })) }),
      presence: () => ({ open: true, remaining_s: 600, minutes: 15, sandbox: true, authenticators: [] }),
      'presence/open-simulated': () => ({ secret: 's' }),
      'anvil.module.list': () => ({ modules: [{ id: 'repo', enabled: !S.off }] }),
      'agents.gesture.list': () => ({ gestures: [] }),
      'agents.session.list': () => ({ sessions: S.sessions }),
      'agents.orchestrator.list': () => ({ orchestrators: [] }),
      'anvil.project.list': () => ({ projects: projects.filter((name) => name !== S.loose).map((name) => ({ name, environment: 'personal', repos: [`/${name}`] })) }),
      'agents.progress.list': () => ({ stories: projects.map((p) => ({ story: 'st-9', title: `Story of ${p}`, source: 'store', repo: `/${p}`, kind: 'std', waiting: S.items[p].current === 'sheet' ? 'plan' : '', current: S.items[p].current, decision: 'ph-1', end: '', steps: S.items[p].phases, tasks: [{ id: 'T-1', status: 'done', note: 'first task', pr: 1 }], plan: { effort: '1 h' } })), unread: [] }),
      'agents.chantier.list': () => ({ chantiers: projects.map(item) }),
      'agents.chantier.show': () => of(input.project) && item(of(input.project)),
      'agents.story.documents': () => of(input.project) && { found: true, digest: 'x', docs: Object.entries(S.docs).map(([name, text]) => ({ name, text, n: 1, at: '' })), phases: [] },
      'repo.files': () => S.trees[input.rev] && input.since && { rev: S.moved ?? input.rev, since: input.since, files: S.changes.map((c) => c.path), changes: S.changes },
      'repo.file': () => S.trees[input.rev]?.[input.path] !== undefined && { rev: input.rev, path: input.path, size: 1, ...(input.path.endsWith('.svg') ? { kind: 'image', mime: 'image/svg+xml', bytes: 'eA==' } : { kind: 'text', text: S.trees[input.rev][input.path] }) },
    }[action]?.()
    if (S.slow === action) await new Promise((r) => setTimeout(r, 700))
    if (action === 'repo.file') {
      window.__reads = (window.__reads ?? 0) + 1
      window.__most = Math.max(window.__most ?? 0, (window.__now = (window.__now ?? 0) + 1))
      await new Promise((r) => { const c = new MessageChannel(); c.port1.onmessage = r; c.port2.postMessage(0) }) // a timer is throttled in a background tab
      window.__now--
      if (S.hold === input.path) return new Promise(() => {})
    }
    if (S.unshown?.[input.path] && action === 'repo.file') return no('refused by the engine', S.unshown[input.path])
    if (S.unread === action) return no('it is busy')
    return data ? reply({ ok: true, data }) : no(action === 'agents.chantier.show' ? 'two projects hold this name' : `no ${action}`)
  }
}

const CYCLE = ['sheet', 'da', 'skeleton', 'code', 'review']
const [H1, H2] = ['1'.repeat(40), '2'.repeat(40)]
/** The work item with `phase` handed over. */
const at = (phase, o = {}) => ({
  chantier: 'st-9', project: 'p', current: phase, end: '', alert: '', review: '', rev: 7, digest: HEX, warnings: [], proposal: { cycle: 'full', reasons: ['size_l'] },
  phases: CYCLE.map((name, i) => ({ name, roles: ['r'], pilot: true, round: 1, state: i < CYCLE.indexOf(phase) ? 'validated' : name === phase ? 'to_validate' : 'closed' })),
  // a document phase commits nothing here; a scaffold and a build do
  history: CYCLE.slice(0, CYCLE.indexOf(phase) + 1).flatMap((p) => [{ at: 1, kind: 'submitted', phase: p, by: 's-1', note: '', head: p === phase && ['skeleton', 'code'].includes(p) ? H2 : H1, warnings: [] }, ...(p === phase ? [] : [{ at: 1, kind: 'validated', phase: p, by: 'pilot', note: '', head: '', warnings: [] }])]), ...o,
})
const state = (phase, o = {}) => ({
  items: { p: at(phase) }, sessions: [{ id: 's-1', chantier: 'st-9', project: 'p', repo: '/p', base: H1, lifecycle: 'released', state: 'stopped' }], docs: { sheet: SHEET, da: 'Objection one', review: 'Finding one' },
  trees: { [H1]: { 'a.rs': 'fn a() {}\n', 'old.rs': 'x\n', 'from.rs': 'moved\n' }, [H2]: { 'a.rs': 'fn a() { 1 }\n', 't.rs': '// CTDD: RG-9-1\n#[test]\nfn red() {}\n', 'to.rs': 'moved\n' } },
  changes: [{ path: 'a.rs', kind: 'modified', file: true, mode_changed: true }, { path: 'link', kind: 'added', file: false }, { path: 'old.rs', kind: 'deleted', file: true }, { path: 't.rs', kind: 'added', file: true }, { path: 'to.rs', kind: 'renamed', old_path: 'from.rs', file: true }],
  actions: ['agents.session.list', 'agents.gesture.list', 'agents.progress.list', 'anvil.project.list', 'agents.chantier.list', 'agents.chantier.show', 'agents.story.documents', 'agents.orchestrator.list', 'repo.files', 'repo.file', 'anvil.module.list', 'anvil.module.switch', DECIDE], ...o,
})

const out = mkdtempSync(join(tmpdir(), 'anvil-approval-'))
const server = await serveDist(join(fileURLToPath(import.meta.url), '..', '..', '..', 'dist'))
const chrome = await launchChrome(findChrome())
const cdp = await connect(chrome.wsUrl)

const open = async (S, hash = '#/roadmap/p?g=st-9') => {
  const p = await openPage(cdp, server.url, out)
  await p.setViewport(1280, 1000)
  await p.addInitScript(`(${engine})(${JSON.stringify(S)})`)
  await p.goto(hash)
  const it = {
    p,
    text: () => p.evaluate(() => document.querySelector('main').innerText),
    says: async (what) => assert.ok(await p.waitFor((t) => document.querySelector('main')?.innerText.includes(t), 5000, what), `"${what}" was expected: ${await it.text()}`),
    /** `null` when absent. */
    off: (label) => p.evaluate((l) => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === l)?.disabled ?? null, label),
    ready: (label) => p.waitFor((l) => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === l)?.disabled === false, 5000, label),
    click: async (label) => { assert.ok(await it.ready(label), `an enabled "${label}" was expected: ${await it.text()}`); await p.evaluate((l) => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === l).click(), label) },
    choose: (label, value) => p.evaluate(([l, v]) => { const s = document.querySelector(`select[aria-label="${l}"]`); s.value = v; s.dispatchEvent(new Event('change', { bubbles: true })) }, [label, value]),
    note: async (v) => { assert.ok(await p.waitFor(() => !!document.querySelector('[data-approval] textarea'), 5000), 'the note field was expected'); await p.evaluate((t) => { const a = document.querySelector('[data-approval] textarea'); Object.getOwnPropertyDescriptor(Object.getPrototypeOf(a), 'value').set.call(a, t); a.dispatchEvent(new Event('input', { bubbles: true })) }, v) },
    why: () => p.evaluate(() => document.querySelector('[data-approval] [data-why]')?.innerText ?? ''),
    sent: () => p.evaluate(() => window.__sent),
    sentOne: async () => { assert.ok(await p.waitFor(() => window.__sent.length > 0, 5000), 'one request was expected'); return it.sent() },
    opened: (part) => p.evaluate((n) => { const d = document.querySelector(`details[data-part="${n}"]`); return d && { open: d.open, focused: d.contains(document.activeElement) } }, part),
  }
  return it
}
const call = (option, more = {}) => ({ chantier: 'st-9', rev: 7, ...(option === 'validate' ? { digest: HEX } : {}), option, cites: [], project: 'p', ...more })

const CASES = {
  'each document phase waits for its document, then approves it': async () => {
    for (const [phase, words, body] of [['da', "Open the devil's advocate", 'Objection one'], ['review', 'Open the review', 'Finding one']]) {
      const t = await open(state(phase))
      await t.says('Approve waits: open')
      assert.deepEqual([await t.off('Approve'), await t.off('Request changes')], [true, false], phase)
      await t.click(words)
      await t.says(body)
      assert.deepEqual(await t.opened(phase), { open: true, focused: true })
      await t.click('Approve')
      assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate')]])
      await t.p.close()
    }
  },
  'the sheet needs an explicit cycle, said beside what Anvil proposes': async () => {
    const t = await open(state('sheet'))
    await t.click('Open the sheet')
    await t.p.waitFor(() => document.querySelector('[data-approval] [data-why]')?.innerText.includes('choose'), 5000)
    assert.match(await t.why(), /choose the Full or the Light cycle/)
    assert.equal(await t.off('Approve'), true)
    assert.match(await t.text(), /Anvil proposes Full/)
    await t.choose('Cycle', 'light')
    await t.says('You choose Light against the proposal: no devil\'s advocate and no test scaffold, so no sealed red tests; files of the Full zone only warn at submit.')
    await t.choose('Size', 'S')
    await t.click('Approve')
    assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate', { cycle: 'light', size: 'S' })]])
    await t.p.close()
  },
  'a scaffold and a build show what changed, and what was not checked': async () => {
    for (const phase of ['skeleton', 'code']) {
      const t = await open(state(phase))
      await t.says('Approve waits: open the change first.')
      await t.says(`p · st-9 · revision 7 · commit ${H2.slice(0, 7)}`)
      await t.click('Open the change')
      for (const words of ['a.rs', 't.rs', 'old.rs', 'link', 'from.rs', 'to.rs', 'executable', 'fn a() { 1 }', 'fn red() {}']) await t.says(words)
      const text = await t.text()
      assert.ok(text.indexOf('t.rs') < text.indexOf('fn a() { 1 }') || phase === 'code', 'red tests come first in the scaffold')
      assert.match(text, phase === 'code' ? /did not run the tests/ : /refused any that did not fail/)
      await t.click('Approve')
      assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate')]])
      await t.p.close()
    }
  },
  'commits made in a document phase are shown with the document': async () => {
    for (const phase of ['sheet', 'da', 'review']) {
      const S = state(phase)
      S.items.p.history.at(-1).head = H2
      const t = await open(S)
      if (phase === 'sheet') await t.p.waitFor(() => !!document.querySelector('select[aria-label="Cycle"]')).then(() => t.choose('Cycle', 'full'))
      const [button, part] = { sheet: ['Open the sheet', 'the sheet'], da: ["Open the devil's advocate", "the devil's advocate"], review: ['Open the review', 'the review'] }[phase]
      await t.says(`open ${part} first`)
      await t.click(button)
      await t.says('Approve waits: open the change first.')
      await t.click('Open the change')
      await t.says('fn a() { 1 }')
      await t.click('Approve')
      assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate', phase === 'sheet' ? { cycle: 'full' } : {})]])
      await t.p.close()
    }
    // the module is asked for as soon as there is a commit to show, and a start nobody recorded locks
    const S = state('review', { off: true })
    S.items.p.history.at(-1).head = H2
    const off = await open(S)
    assert.ok(await off.ready('Turn on repository reading'))
    assert.equal(await off.off('Approve'), true)
    const lost = await open(state('sheet', { sessions: [] }))
    await lost.says('Approve is locked')
    assert.ok(await lost.off('Approve'))
  },
  'a file that is not text or too large is named, and locks nothing': async () => {
    const t = await open(state('code', { unshown: { 'a.rs': 'too_large', 't.rs': 'not_text' } }))
    await t.click('Open the change')
    await t.says('it is too large')
    await t.says('it is not text')
    await t.click('Approve')
    assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate')]])
  },
  'one more round is offered at the launch cap, and sent as served': async () => {
    const S = state('code')
    Object.assign(S.items.p, { alert: 'cap_reached', phases: S.items.p.phases.map((x) => ({ ...x, state: x.name === 'code' ? 'in_progress' : x.state })) })
    S.extend = true
    const t = await open(S)
    await t.click('Allow one more round')
    assert.deepEqual(await t.sentOne(), [[DECIDE, call('resume', { extend_cap: 'true' })]])
  },
  'a hand-over that changes no file says so, and is opened like any other': async () => {
    const same = state('code', { off: true }) // the same commit: nothing to read
    same.items.p.history.at(-1).head = H1
    for (const S of [same, state('code', { changes: [] })]) {
      const t = await open(S)
      await t.says('Approve waits: open the change first.')
      await t.click('Open the change')
      await t.says('No file differs')
      await t.click('Approve')
      assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate')]])
      await t.p.close()
    }
  },
  'evidence that cannot be read locks Approve and never Request changes': async () => {
    for (const [phase, unread, docs, more] of [['da', 'agents.story.documents'], ['review', '', {}], ['code', 'repo.files'], ['code', 'repo.file'], ['skeleton', '', null, { moved: H1 }], ['code', '', null, { off: true }], ['skeleton', '', null, { off: true }]]) {
      const t = await open(state(phase, { unread, ...(docs && { docs }), ...more }))
      await t.says('Approve is locked')
      assert.equal(await t.off('Approve'), true)
      await t.note(' look again ')
      await t.click('Request changes')
      assert.deepEqual(await t.sentOne(), [[DECIDE, call('resume', { note: 'look again' })]])
      await t.p.close()
    }
  },
  'the module that reads repositories is offered when off, and switched by its own click only': async () => {
    const SWITCH = ['anvil.module.switch', { module: 'repo', enabled: true }]
    for (const phase of ['skeleton', 'code']) {
      const t = await open(state(phase, { off: true }))
      await t.says('Approve is locked')
      assert.match(await t.why(), /the module that reads repositories is off/)
      assert.ok(await t.ready('Turn on repository reading'))
      // a locked Approve does nothing, and nothing was switched by opening the page
      await t.p.evaluate(() => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === 'Approve').click())
      await new Promise((r) => setTimeout(r, 300))
      assert.deepEqual(await t.sent(), [])
      await t.click('Turn on repository reading')
      await t.says('Approve waits: open the change first.')
      assert.deepEqual(await t.sent(), [SWITCH], 'the switch, and no approval with it')
      assert.equal(await t.off('Turn on repository reading'), null)
      await t.click('Open the change')
      await t.says('fn red() {}')
      await t.click('Approve')
      assert.ok(await t.p.waitFor(() => window.__sent.length > 1, 5000))
      assert.deepEqual(await t.sent(), [SWITCH, [DECIDE, call('validate')]])
      await t.p.close()
    }
    const refused = await open(state('code', { off: true, refuse: { id: 'refused', message: 'not now' } }))
    await refused.click('Turn on repository reading')
    await refused.sentOne()
    assert.equal(await refused.off('Approve'), true, 'a refused switch leaves Approve locked')
    assert.ok(await refused.ready('Turn on repository reading'), 'and can be asked again')
    // a document handed over without a commit needs no repository reading
    const da = await open(state('da', { off: true }))
    await da.says("open the devil's advocate first")
    assert.equal(await da.off('Turn on repository reading'), null)
  },
  'two projects holding the name: a choice, then the right one': async () => {
    const two = () => state('da', { items: { p: at('da'), q: at('da', { project: 'q', rev: 12, digest: 'cd'.repeat(32) }) } })
    const t = await open(two(), '#/roadmap?g=st-9')
    await t.says('Two projects hold this name')
    assert.equal(await t.off('Approve'), null)
    assert.deepEqual(await t.p.evaluate(() => [...document.querySelectorAll('main a')].map((a) => a.getAttribute('href')).filter((h) => h.includes('g=st-9'))), ['#/roadmap/p?g=st-9', '#/roadmap/q?g=st-9'])
    await t.p.close()
    const q = await open(two(), '#/roadmap/q?g=st-9')
    await q.says('Story of q')
    await q.click("Open the devil's advocate")
    await q.click('Approve')
    assert.deepEqual(await q.sentOne(), [[DECIDE, call('validate', { rev: 12, digest: 'cd'.repeat(32), project: 'q' })]])
    await q.p.close()
  },
  'a name held by a project and by a repository of no project: both can be reached': async () => {
    const t = await open(state('da', { loose: 'q', items: { p: at('da'), q: at('da', { project: 'q' }) } }), '#/roadmap?g=st-9')
    await t.says('st-9 in p')
    const links = await t.p.evaluate(() => [...document.querySelectorAll('main li a')].map((a) => a.getAttribute('href')))
    assert.equal(new Set(links).size, 2, links.join(' '))
    assert.ok(!(await t.text()).includes('Two projects hold this name'), 'one of them is no project')
    await t.p.goto(links.find((h) => !h.startsWith('#/roadmap/p?')))
    await t.says('Story of q')
    await t.p.close()
  },
  'a new hand-over folds everything, asks again, and keeps the note': async () => {
    const t = await open(state('da'))
    await t.note('keep me')
    await t.click("Open the devil's advocate")
    assert.ok(await t.ready('Approve'))
    await t.p.evaluate((items) => window.__bump({ items, docs: { da: 'Objection two' } }), { p: at('da', { rev: 9, digest: 'ef'.repeat(32) }) })
    await t.says('Approve waits: open')
    assert.equal(await t.off('Approve'), true)
    assert.equal(await t.p.evaluate(() => document.querySelector('[data-approval] textarea').value), 'keep me')
    await t.click("Open the devil's advocate")
    await t.says('Objection two')
    await t.click('Approve')
    assert.deepEqual(await t.sentOne(), [[DECIDE, call('validate', { rev: 9, digest: 'ef'.repeat(32) })]])
    await t.p.close()
  },
  'a document changed without the page knowing is not approved': async () => {
    const t = await open(state('da'))
    await t.click("Open the devil's advocate")
    await t.p.evaluate(() => { window.__S.docs = { da: 'Objection two' } })
    await t.click('Approve')
    await t.says('Nothing was sent: the document changed since you read it')
    assert.deepEqual(await t.sent(), [])
    await t.says("Approve waits: open the devil's advocate first.")
    assert.equal(await t.off('Approve'), true)
    await t.click("Open the devil's advocate")
    await t.says('Objection two')
    await t.p.close()
  },
  'a text that arrives after its hand-over folds what was opened before it': async () => {
    const t = await open(state('da'))
    await t.says('open the devil')
    await t.p.evaluate((items) => window.__bump({ items, slow: 'agents.story.documents', docs: { da: 'Objection two' } }), { p: at('da', { rev: 9, digest: 'ef'.repeat(32) }) })
    await t.says('revision 9')
    // whatever is on screen before the new text lands is opened, then folded
    await t.p.evaluate(() => { const d = document.querySelector('details[data-part="da"]'); if (d) d.open = true })
    await new Promise((r) => setTimeout(r, 100))
    await t.p.evaluate(() => { const d = document.querySelector('details[data-part="da"]'); if (d) d.open = false })
    assert.ok(await t.p.waitFor(() => document.querySelector('details[data-part="da"]')?.textContent.includes('Objection two'), 5000), 'the new text')
    await t.says("Approve waits: open the devil's advocate first.")
    assert.equal(await t.off('Approve'), true, 'the new text was never on screen')
    await t.p.close()
  },
  'the files of an earlier hand-over never stand for the new ones': async () => {
    const one = [{ path: 'a.rs', kind: 'modified', file: true }]
    const S = state('code', { changes: one })
    const t = await open(S)
    await t.click('Open the change')
    await t.says('fn a() { 1 }')
    const H3 = '3'.repeat(40)
    const next = at('code', { rev: 9, digest: 'ef'.repeat(32) })
    next.history.at(-1).head = H3
    await t.p.evaluate((o) => window.__bump(o), { items: { p: next }, slow: 'repo.file', trees: { ...S.trees, [H3]: { 'a.rs': 'fn a() { 3 }\n' } } })
    await t.says('commit 3333333')
    assert.equal(await t.off('Approve'), true)
    await t.click('Open the change')
    await t.says('fn a() { 3 }')
    assert.ok(!(await t.text()).includes('fn a() { 1 }'))
    await t.p.close()
  },
  'a change half read cannot be opened, and a failed read is tried again': async () => {
    const t = await open(state('code', { hold: 't.rs' }))
    await t.says('reads done')
    await new Promise((r) => setTimeout(r, 300))
    assert.equal(await t.opened('change'), null, 'nothing to open while a side is missing')
    assert.equal(await t.off('Approve'), true)
    await t.p.close()
    const f = await open(state('code', { unread: 'repo.file' }))
    await f.says('Approve is locked')
    await f.p.evaluate(() => window.__bump({ unread: '' }))
    await f.click('Open the change')
    await f.says('fn a() { 1 }')
    await f.p.close()
  },
  'a new hand-over of the same text is read again': async () => {
    const t = await open(state('da'))
    await t.click("Open the devil's advocate")
    assert.ok(await t.ready('Approve'))
    await t.p.evaluate((items) => window.__bump({ items }), { p: at('da', { rev: 9, digest: 'ef'.repeat(32) }) })
    await t.says('revision 9')
    await t.says("Approve waits: open the devil's advocate first.")
    assert.equal(await t.off('Approve'), true)
    await t.p.close()
  },
  'a work item of no project says so before any click': async () => {
    const t = await open(state('da', { loose: 'q', items: { q: at('da', { project: '' }) } }), '#/roadmap?g=st-9')
    await t.says('its repository belongs to no project')
    assert.deepEqual([await t.off('Approve'), await t.off('Request changes')], [true, true])
    assert.ok(!(await t.text()).includes('Sessions of this story can read it'))
    await t.p.close()
  },
  'a large change is read once, a few files at a time, whatever moves in the store': async () => {
    const names = Array.from({ length: 200 }, (_, i) => `f${String(i).padStart(3, '0')}.rs`)
    const tree = (x) => Object.fromEntries(names.map((n) => [n, `${n} ${x}\n`]))
    const t = await open(state('code', { trees: { [H1]: tree('old'), [H2]: tree('new') }, changes: names.map((path) => ({ path, kind: 'modified', file: true })) }))
    await t.click('Open the change')
    await t.says('f199.rs new')
    for (let i = 0; i < 3; i++) {
      await t.p.evaluate(() => window.__bump({}))
      await new Promise((r) => setTimeout(r, 200))
    }
    const { reads, most } = await t.p.evaluate(() => ({ reads: window.__reads, most: window.__most }))
    assert.equal(reads, 400, 'both sides of each file, once')
    assert.ok(most <= 4, `${most} reads at once: the decision needs a free connection`)
    await t.click('Approve')
    await t.sentOne()
    await t.p.close()
  },
  'the lines left out are counted, and an image is called an image': async () => {
    const lines = Array.from({ length: 60 }, (_, i) => `line ${i + 1}`)
    const after = lines.map((l, i) => (i === 9 || i === 49 ? `${l} changed` : l))
    const t = await open(state('code', { trees: { [H1]: { 'l.rs': `${lines.join('\n')}\n`, 'p.svg': 'x' }, [H2]: { 'l.rs': `${after.join('\n')}\n`, 'p.svg': 'y' } }, changes: [{ path: 'l.rs', kind: 'modified', file: true }, { path: 'p.svg', kind: 'modified', file: true }] }))
    await t.click('Open the change')
    for (const n of [6, 33, 7]) await t.says(`${n} unchanged lines not shown`)
    await t.says('it is an image')
    await t.p.close()
  },
  'a revision that moved is refused by the engine and said': async () => {
    const t = await open(state('da', { refuse: { id: 'rev_stale', message: 'moved', data: { rev: 8, state: { current: 'da' } } } }))
    await t.click("Open the devil's advocate")
    await t.click('Approve')
    await t.says('This story moved since you read it (now at revision 8, phase da)')
    assert.equal((await t.sent()).length, 1)
    await t.p.close()
  },
  'a work item with no digest sends no approval': async () => {
    const t = await open(state('da', { items: { p: at('da', { digest: '' }) } }))
    await t.click("Open the devil's advocate")
    await t.click('Approve')
    await t.says('Nothing was sent: what was handed over has no digest')
    assert.deepEqual(await t.sent(), [])
    await t.p.close()
  },
  'a running phase offers nothing': async () => {
    const running = at('code')
    running.phases[3].state = 'in_progress'
    const t = await open(state('code', { items: { p: running } }))
    await t.says('Story of p')
    await new Promise((r) => setTimeout(r, 400))
    assert.deepEqual([await t.off('Approve'), await t.off('Request changes')], [null, null])
    await t.p.close()
  },
}

let failed = 0
const only = process.argv[2]
try {
  await Promise.all(Object.entries(CASES).filter(([name]) => !only || name.includes(only)).map(async ([name, run]) => {
    try { await run(); console.log(`ok   ${name}`) } catch (e) { failed++; console.log(`FAIL ${name}: ${String(e.message).slice(0, 600)}`) }
  }))
} finally {
  await cleanup({ chrome, cdp, server })
}
console.log(failed ? `${failed} case(s) failed` : 'PASS ST-239 approval')
process.exitCode = failed ? 1 : 0
