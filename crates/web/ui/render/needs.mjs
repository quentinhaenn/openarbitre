// ST-232. Run after the UI build: Needs you on the labelled fixture. No engine, no network.
import assert from 'node:assert/strict'
import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { cleanup, connect, findChrome, launchChrome, openPage, serveDist } from './check.mjs'

// An engine that answers from `cfg`; `__stub.bump(patch)` changes it and wakes the page's long poll.
const engine = (cfg) => {
  let generation = 0
  let wake
  window.__stub = { asked: [], bump: (patch) => { Object.assign(cfg.answers, patch); generation++; wake?.() } }
  const reply = (body) => new Response(JSON.stringify(body))
  window.fetch = async (url) => {
    const action = String(url).split('?')[0].replace('/api/', '')
    if (action === 'changes') { await new Promise((r) => (wake = r)); return reply({ ok: true, data: { generation } }) }
    window.__stub.asked.push([action, new URL(url, location.href).searchParams.get('input')])
    if (cfg.hold.includes(action)) await new Promise(() => {})
    const said = new URL(url, location.href).searchParams.get('input') ?? ''
    const data = cfg.refuse.some((x) => x === action || (x.startsWith(`${action} `) && said.includes(x.split(' ')[1]))) ? undefined : cfg.answers[action]
    return reply(data ? { ok: true, data } : { ok: false, error: { id: 'refused', message: 'refused' } })
  }
}
const SOURCES = ['agents.session.list', 'agents.gesture.list', 'agents.gesture.show', 'agents.progress.list', 'anvil.kg.question.list', 'anvil.project.list', 'agents.chantier.list', 'agents.roadmap.left', 'agents.story.documents', 'agents.story.verdicts']
const EMPTY = { 'anvil.module.list': { modules: [] }, 'agents.session.list': { sessions: [] }, 'agents.gesture.list': { gestures: [] }, 'agents.progress.list': { stories: [] }, 'anvil.kg.question.list': { questions: [] }, 'anvil.project.list': { projects: [] }, 'agents.chantier.list': { chantiers: [] }, 'agents.roadmap.left': { blocks: [] } }

async function served({ hold = [], refuse = [], without = [], answers = {} } = {}) {
  const p = await openPage(cdp, server.url, out)
  await p.setViewport(1440, 900)
  const actions = { actions: SOURCES.filter((n) => !without.includes(n)).map((name) => ({ name })) }
  await p.addInitScript(`(${engine})(${JSON.stringify({ hold, refuse, answers: { ...EMPTY, actions, ...answers } })})`)
  await p.goto('#/cockpit')
  return p
}
const read = () => {
  const rows = document.querySelector('[data-rows]')
  return { text: rows.innerText, status: [...rows.querySelectorAll('[role=status]')].map((e) => e.innerText).join(' | '), head: rows.parentElement.innerText.split('\n')[0].toLowerCase() }
}
/** The page once `has` is said in the list. */
async function says(o, has) {
  const p = await served(o)
  await p.waitFor((t) => document.querySelector('[data-rows]')?.innerText.includes(t), 4000, has)
  await new Promise((r) => setTimeout(r, 300))
  const got = await p.evaluate(read)
  await p.close()
  assert.ok(got.text.includes(has), `${JSON.stringify(o)} does not say "${has}": ${got.text}`)
  return got
}

async function states() {
  const settled = await says({}, 'Nothing waits for you')
  assert.equal(settled.head, 'waiting for you · 0')
  assert.equal(settled.status, '')
  for (const [source, words] of [['agents.session.list', "the agents' sessions"], ['agents.gesture.list', 'the requests'], ['agents.progress.list', 'the stories'], ['anvil.kg.question.list', 'the knowledge questions'], ['anvil.project.list', 'the projects']]) {
    for (const [how, said] of [['hold', 'Reading…'], ['refuse', 'Not read:']]) {
      if (how === 'hold' && source === 'agents.gesture.list') continue // the whole page waits for it: <Loading />
      const got = await says({ [how]: [source] }, said)
      assert.ok(got.status.includes(said) && got.status.includes(words), `${how} ${source}: ${got.status}`)
      assert.ok(!got.text.includes('Nothing waits for you'), `${how} ${source} says nothing waits`)
      assert.match(got.head, /at least 0$/, `${how} ${source}`)
    }
  }
  await says({ hold: ['agents.roadmap.left'] }, 'Deadlines are being read: the order does not use them yet.')
  await says({ refuse: ['agents.roadmap.left'] }, 'Deadlines could not be read: the order does not use them.')
  await says({ without: ['agents.roadmap.left'] }, 'Deadlines could not be read: the order does not use them.')
}

// A request the list names but that cannot be shown: refused (no answer) or unreadable.
async function hiddenRequests() {
  const gestures = (...status) => ({ 'agents.gesture.list': { gestures: status.map((s, i) => ({ id: `g-${i}`, status: s })) } })
  for (const [o, words] of [
    [{ answers: gestures('active') }, 'Not read: 1 request.'],
    [{ answers: gestures('active', 'active') }, 'Not read: 2 requests.'],
    [{ answers: { ...gestures('active'), 'agents.gesture.show': {} } }, 'Not read: 1 request.'],
  ]) {
    const got = await says(o, words)
    assert.ok(!got.text.includes('Nothing waits for you'), 'a hidden request and nothing waits')
    assert.match(got.head, /at least 0$/)
  }
  assert.equal((await says({ answers: gestures('done') }, 'Nothing waits for you')).status, '')
}

// Two repositories hold a story of one name: the documents are asked for the one whose progress is shown (ST-233).
async function documents() {
  const row = (repo) => ({ story: 'ST-1', title: repo, repo, source: 'repo', steps: [{ name: '4_plan', state: 'to_validate' }], tasks: [] })
  const found = { found: true, source: '/a', digest: 'd', disagree: [], progress_source: '/a/.claude/worktrees/lead', docs: [], phases: [{ name: '4_plan', state: 'to_validate' }] }
  const p = await served({ answers: { 'anvil.project.list': { projects: [{ id: 'p', name: 'p', repos: ['/a', '/b'] }] }, 'agents.progress.list': { stories: [row('/a'), row('/b')] }, 'agents.story.documents': found, 'agents.story.verdicts': { verdicts: [] } } })
  await p.goto('#/roadmap?g=ST-1')
  assert.ok(await p.waitFor(() => [...document.querySelectorAll('button')].some((b) => /^Approve 4_plan/.test(b.innerText)), 5000), 'the verdict is offered')
  const got = await p.evaluate(() => ({ text: document.body.innerText, asked: window.__stub.asked.filter(([a]) => a.startsWith('agents.story.')).map(([a, i]) => `${a} ${JSON.parse(i).repo.join()}`) }))
  assert.deepEqual([...new Set(got.asked)].sort(), ['agents.story.documents /a', 'agents.story.verdicts /a'])
  const line = got.text.indexOf('The progress shown above comes from another copy of this story: /a/.claude/worktrees/lead.')
  assert.ok(line >= 0 && line < got.text.indexOf('Approve 4_plan'), 'another copy is said before the verdict')
  await p.close()
}

// One repository could not be read: every screen of stories keeps the others and names what is missing (ST-233).
async function hole() {
  const repos = [...Array.from({ length: 20 }, (_, i) => `/r${i}`), '/last']
  const story = { story: 'ST-1', title: 'readable', repo: '/r0', source: 'repo', current: '4_plan', steps: [{ name: '4_plan', state: 'in_progress' }], tasks: [] }
  const answers = { 'anvil.project.list': { projects: [{ id: 'p', name: 'p', repos }] }, 'agents.progress.list': { stories: [story], unread: [{ repo: '/last', reason: 'the folder does not exist' }] }, 'agents.roadmap.left': { blocks: [{ epic: 'e', title: 'e', repo: '/r0', stories: [] }] } }
  for (const [page, keeps] of [['#/cockpit'], ['#/agents'], ['#/roadmap', 'ST-1'], ['#/project/p', 'ST-1'], ['#/roadmap?g=ST-2', 'No such story']]) {
    const p = await served({ answers })
    await p.goto(page)
    const ok = await p.waitFor((k) => /Not read:[^.]*\/last: the folder does not exist/.test(document.body.innerText) && document.body.innerText.includes(k), 4000, keeps ?? '')
    assert.ok(ok, `${page} does not name the repository that was not read: ${(await p.evaluate(() => document.body.innerText)).slice(-500)}`)
    await p.close()
  }
}

// The scroll place comes back even when a source is refused.
async function scrolls() {
  const p = await served({ refuse: ['anvil.kg.question.list'] })
  await p.setViewport(1440, 300)
  assert.ok(await p.waitFor(() => document.querySelector('[data-rows]')?.innerText.includes('Not read:'), 4000), 'the refusal is said')
  const top = await p.evaluate(async () => {
    const wait = () => new Promise((r) => setTimeout(r, 500))
    const main = () => document.querySelector('main')
    main().dispatchEvent(new Event('pointerdown'))
    main().scrollTop = 80
    await wait()
    location.hash = '#/laws'
    await wait()
    main().scrollTop = 0
    location.hash = '#/cockpit'
    await wait()
    await wait()
    return main().scrollTop
  })
  assert.equal(top, 80)
  await p.close()
}

// R-8: an entry moves from one group to the other while its note is typed.
async function moves() {
  const session = (shown) => ({ sessions: [{ id: 's-1', chantier: 'st-1', role: 'coder', shown }] })
  const chantiers = [{ chantier: 'st-1', project: 'p', current: 'sheet', blocking: { condition: 'waiting_pilot', owner: 'pilot', detail: [] }, actions: [{ action: 'resume', label: 'Resume', name: 'agents.chantier.decide', expects: { chantier: 'st-1', rev: 1 }, option: 'resume', enabled: true, takes_note: true }] }]
  const p = await served({ answers: { 'agents.session.list': session('waiting_answer'), 'agents.chantier.list': { chantiers } } })
  assert.ok(await p.waitFor(() => [...document.querySelectorAll('[data-rows] button')].some((b) => b.innerText.trim() === 'Resume'), 4000), 'a Resume button')
  const got = await p.evaluate(async (next) => {
    const wait = () => new Promise((r) => setTimeout(r, 500))
    const group = () => [...document.querySelectorAll('[data-group]')].map((e) => e.dataset.group).join()
    ;[...document.querySelectorAll('[data-rows] button')].find((b) => b.innerText.trim() === 'Resume').click()
    await wait()
    const t = document.querySelector('[data-rows] textarea, [data-rows] input[type=text], [data-rows] input:not([type])')
    t.focus()
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(t), 'value').set.call(t, 'my note')
    t.dispatchEvent(new Event('input', { bubbles: true }))
    const before = group()
    window.__stub.bump({ 'agents.session.list': next })
    await wait()
    await wait()
    return { before, after: group(), note: document.contains(t) && t.value, focus: document.activeElement === t }
  }, session('idle'))
  assert.deepEqual(got, { before: 'now', after: 'you', note: 'my note', focus: true })
  await p.close()
}

const out = process.argv[2] ?? mkdtempSync(join(tmpdir(), 'anvil-needs-'))
const server = await serveDist(fileURLToPath(new URL('../../dist', import.meta.url)))
const chrome = await launchChrome(findChrome())
const cdp = await connect(chrome.wsUrl)
try {
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    const p = await openPage(cdp, server.url, out)
    await p.setViewport(w, h)
    await p.goto('#/cockpit?m=fixture')
    assert.ok(await p.waitFor(() => document.querySelectorAll('[data-group]').length === 3, 8000), 'three groups')
    const got = await p.evaluate(() => ({
      groups: [...document.querySelectorAll('[data-group]')].map((e) => [e.dataset.group, e.querySelector('h2').innerText.replace(/\s+/g, ' ').toLowerCase()]),
      order: [...document.querySelectorAll('[data-rows] > *')].filter((e) => e.matches('[data-group]') || e.querySelector('article')).map((e) => e.dataset.group ?? '.').join(''),
      why: [...document.querySelectorAll('article[data-nature]')].filter((e) => !e.querySelector('[data-why]')?.innerText.trim() && !e.querySelector('dl')).map((e) => e.innerText.slice(0, 80)),
      diagnoses: [...document.querySelectorAll('[data-diagnosis]')].map((e) => [e.dataset.diagnosis, [...e.querySelectorAll('li a')].map((a) => a.getAttribute('href')), !!e.querySelector('[data-clears]')?.innerText.trim()]),
      critical: document.querySelector('[data-rows] article')?.innerText.includes('Critical'),
      generic: /Your verdict is recorded for the session|It stays on this step\.(\s|$)/.test(document.querySelector('[data-rows]').innerText),
      over: document.documentElement.scrollWidth - innerWidth,
      title: document.querySelector('main h2, main h3')?.innerText,
    }))
    assert.deepEqual(got.groups, [['now', 'blocks work now · 7'], ['you', 'waits for you · 7'], ['tidy', 'records to tidy · 3']])
    assert.match(got.order, /^now\.+you\.+tidy\.+$/, 'each group is followed by its entries')
    assert.deepEqual(got.why, [], 'every entry says why it is there')
    assert.deepEqual(got.diagnoses, [
      ['passed', ['#/roadmap?g=FX-9'], true],
      ['unreadable', ['#/roadmap?g=FX-11', '#/roadmap?g=FX-12'], true],
    ])
    assert.equal(got.critical, true, 'the critical request comes first')
    assert.equal(got.generic, false, 'no generic line on a declared step')
    assert.equal(got.over, 0, 'no horizontal overflow')
    await new Promise((r) => setTimeout(r, 900)) // the entrance fade is over
    p.save(`needs-${w}.png`, await p.screenshot())
    await p.close()
  }
  await states()
  await hiddenRequests()
  await scrolls()
  await documents()
  await hole()
  await moves()
  console.log(`PASS ST-232 needs you\nscreenshots: ${out}`)
} finally {
  await cleanup({ chrome, cdp, server })
}
