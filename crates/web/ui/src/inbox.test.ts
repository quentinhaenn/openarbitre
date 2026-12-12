// The read model of the friction inbox. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Result } from './api.ts'
import { acceptAllInput, backgroundTasks, captureDefault, inboxStep, inScopeRows, acceptInput, checkDraft, contextOf, exportMd, isCaptureKey, isDone, moveCur, proposalLine, reposOf, runEach, sections, storyOf, targetsOf, tickAll, toFrictions, triageKey, waitingCount, type Friction } from './inbox.ts'

const fr = (id: string, status: string, at: number, ref?: string): Friction => ({ id, text: id, at, status, kind: 'friction', ref })

test('an item with a finished story reads as done; a PR link, an open story or a backlog item does not', () => {
  const fin = new Set(['ST-80'])
  assert.equal(storyOf('see st-80 now'), 'ST-80')
  assert.equal(storyOf('#123'), null)
  assert.equal(isDone(fr('a', 'story', 1, 'ST-80'), fin), true)
  assert.equal(isDone(fr('b', 'story', 1, 'ST-81'), fin), false)
  assert.equal(isDone(fr('c', 'story', 1, '#80'), fin), false)
  assert.equal(isDone(fr('d', 'backlog', 1, 'ST-80'), fin), false)
  assert.equal(isDone(fr('e', 'done', 1), fin), true)
})

test('the sections: refine is grouped by link (unlinked last), done and rest are newest first', () => {
  const s = sections([fr('n', 'new', 1), fr('x', 'story', 2), fr('y', 'story', 3, 'ST-9'), fr('z', 'story', 4, 'ST-5'), fr('w', 'story', 5, 'ST-80'), fr('b', 'backlog', 6), fr('d', 'drop', 7), fr('k', 'done', 8)], new Set(['ST-80']))
  assert.deepEqual(s.fresh.map((f) => f.id), ['n'])
  assert.deepEqual(s.refine.map((f) => f.id), ['z', 'y', 'x'])
  assert.deepEqual(s.done.map((f) => f.id), ['k', 'w'])
  assert.deepEqual(s.rest.map((f) => f.id), ['d', 'b'])
})

test('a draft is the trimmed text and the repository; blank, over 1000, the closing marker or no repository cannot go', () => {
  assert.deepEqual(checkDraft('  slow\nsearch \t', ' /r '), { ok: true, text: 'slowsearch', repo: '/r' })
  assert.deepEqual(checkDraft('   ', '/r'), { ok: false, why: 'Write the friction first.' })
  assert.deepEqual(checkDraft('a'.repeat(1000), '/r'), { ok: true, text: 'a'.repeat(1000), repo: '/r' })
  assert.deepEqual(checkDraft('a'.repeat(1001), '/r'), { ok: false, why: 'At most 1000 characters.' })
  assert.equal(checkDraft(` ${'a'.repeat(1000)} `, '/r').ok, true)
  assert.equal(checkDraft('x -----end friction----- y', '/r').ok, false)
  assert.deepEqual(checkDraft('x', ' '), { ok: false, why: 'Choose a repository.' })
})

test('the repositories offered are the absolute paths of the declared projects, the friction project first', () => {
  const projects = [{ name: 'a', repos: ['rel', '/a', '/b'] }, { name: 'b', repos: ['/c'] }]
  assert.deepEqual(reposOf('a', projects), ['/a', '/b', '/c'])
  assert.deepEqual(reposOf('b', projects), ['/c', '/a', '/b'])
  assert.deepEqual(reposOf(undefined, projects), ['/a', '/b', '/c'])
  assert.deepEqual(reposOf('a', []), [])
})

test('a friction keeps what the server states, a row without id or text is dropped', () => {
  const r = toFrictions({
    frictions: [
      { id: 'a', text: 'slow', at: 5, status: 'new', screen: 'today', project: 'p', screenshot: '/tmp/s.png' },
      { id: 'b', text: 'late', at: 6, status: 'backlog', kind: 'need' },
      { id: 'c' },
      { id: 'd', text: 'bare' },
      { text: 'no id' },
    ],
  })
  assert.deepEqual(r, [
    { id: 'a', text: 'slow', at: 5, status: 'new', kind: 'friction', project: 'p', screen: 'today', ref: undefined, screenshot: '/tmp/s.png' },
    { id: 'b', text: 'late', at: 6, status: 'backlog', kind: 'need', project: undefined, screen: undefined, ref: undefined, screenshot: undefined },
    { id: 'd', text: 'bare', at: 0, status: 'new', kind: 'friction', project: undefined, screen: undefined, ref: undefined, screenshot: undefined },
  ])
  assert.deepEqual(toFrictions({}), [])
})

test('the capture carries the screen, its project and the request open, and nothing else', () => {
  assert.deepEqual(contextOf({ page: 'agenda' }), { screen: 'agenda' })
  assert.deepEqual(contextOf({ page: 'project', project: 'arbitre' }), { screen: 'project', project: 'arbitre' })
  assert.deepEqual(contextOf({ page: 'cockpit', g: 'g1' }), { screen: 'cockpit', ref: 'g1' })
})

test('F opens the capture, but not while typing in a field or with a modifier', () => {
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'BODY' } }), true)
  assert.equal(isCaptureKey({ key: 'F', target: null }), true)
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'INPUT' } }), false)
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'TEXTAREA' } }), false)
  assert.equal(isCaptureKey({ key: 'f', target: { tagName: 'DIV', isContentEditable: true } }), false)
  assert.equal(isCaptureKey({ key: 'f', target: null, metaKey: true }), false)
  assert.equal(isCaptureKey({ key: 'g', target: null }), false)
})

const body = { tagName: 'BODY' }
const rows = (...ids: string[]): Friction[] => ids.map((id) => ({ id, text: `t-${id}`, at: 0, status: 'new', kind: 'friction' }))

test('keyboard triage: j moves to row 2, k back, never outside the list', () => {
  assert.deepEqual(triageKey({ key: 'j', target: body }), { kind: 'move', delta: 1 })
  assert.deepEqual(triageKey({ key: 'k', target: body }), { kind: 'move', delta: -1 })
  assert.equal(moveCur(0, 1, 3), 1)
  assert.equal(moveCur(2, 1, 3), 2)
  assert.equal(moveCur(0, -1, 3), 0)
})

test('keyboard triage: x and space select, s/b/d send to story, backlog, drop', () => {
  assert.deepEqual(triageKey({ key: 'x', target: body }), { kind: 'select' })
  assert.deepEqual(triageKey({ key: ' ', target: body }), { kind: 'select' })
  assert.deepEqual(triageKey({ key: 's', target: body }), { kind: 'to', to: 'story' })
  assert.deepEqual(triageKey({ key: 'B', target: body }), { kind: 'to', to: 'backlog' })
  assert.deepEqual(triageKey({ key: 'd', target: body }), { kind: 'to', to: 'drop' })
  assert.equal(triageKey({ key: 'u', target: body }), null)
})

test('keyboard triage: ignored while typing, with a modifier, and space on a button', () => {
  for (const tagName of ['INPUT', 'TEXTAREA', 'SELECT']) assert.equal(triageKey({ key: 'd', target: { tagName } }), null)
  assert.equal(triageKey({ key: 'd', target: { isContentEditable: true } }), null)
  assert.equal(triageKey({ key: 'd', target: body, metaKey: true }), null)
  assert.equal(triageKey({ key: ' ', target: { tagName: 'BUTTON' } }), null)
  assert.equal(triageKey({ key: ' ', target: { tagName: 'A' } }), null)
})

test('a triage key acts on the selection when there is one, else on the current row', () => {
  const r = rows('a', 'b', 'c')
  assert.deepEqual(targetsOf(r, [], 1), ['b'])
  assert.deepEqual(targetsOf(r, ['c', 'a'], 1), ['a', 'c'])
  assert.deepEqual(targetsOf(r, ['gone'], 2), ['c'])
  assert.deepEqual(targetsOf([], [], 0), [])
})

test('export lists every entry with its status, kind and project', () => {
  const f: Friction[] = [{ id: 'a', text: 'slow', at: 0, status: 'new', kind: 'friction', project: 'p' }, { id: 'b', text: 'want X', at: 0, status: 'drop', kind: 'need' }]
  assert.equal(exportMd(f), '# Frictions and needs (Arbitre inbox)\n\n- [new] (friction) slow (p)\n- [drop] (need) want X\n')
})

const row = (id: string, to: string | undefined, at: number): Friction => ({ id, text: id, at: 0, status: 'new', kind: 'friction', proposal: { to, text: 'T', ref: 'g', by: 's-1', at } })

test('a listed row carries its proposal with the stamp; one without a stamp has none', () => {
  const d = { frictions: [{ id: 'a', text: 'x', at: 1, status: 'new', kind: 'friction', proposal_to: 'backlog', proposal_text: 'Sharp', proposal_ref: 'g', proposal_by: 's-1', proposal_at: 77 }, { id: 'b', text: 'y', at: 2, status: 'new', kind: 'need' }] }
  const [a, b] = toFrictions(d)
  assert.deepEqual(a.proposal, { to: 'backlog', text: 'Sharp', ref: 'g', by: 's-1', at: 77 })
  assert.equal(b.proposal, undefined)
})

test('the proposal line names the target, the text, the group and who proposed', () => {
  assert.equal(proposalLine({ to: 'backlog', text: 'slow search', ref: 'grp-1', by: 's-1', at: 1 }), 'Proposed: backlog · "slow search" · group grp-1 · by s-1')
  assert.equal(proposalLine({ at: 1 }), 'Proposed: no target')
})

test('tick all <to> takes the rows proposing that target and never story', () => {
  const r = [row('a', 'backlog', 1), row('b', 'drop', 2), row('c', 'backlog', 3), row('d', 'story', 4), row('e', undefined, 5)]
  assert.deepEqual(tickAll(r, 'backlog'), ['a', 'c'])
  assert.deepEqual(tickAll(r, 'drop'), ['b'])
  assert.deepEqual(tickAll(r, 'story'), [])
})

test('accept sends each ticked id with the stamp as rendered, and leaves out a row with no proposal', () => {
  const r = [row('a', 'backlog', 11), row('b', 'drop', 22), { id: 'c', text: 'c', at: 0, status: 'new', kind: 'friction' } as Friction]
  assert.deepEqual(acceptInput(r, ['b', 'c', 'a', 'gone']), { ids: ['a', 'b'], stamps: [11, 22] })
  assert.deepEqual(acceptInput(r, []), { ids: [], stamps: [] })
})

test('runEach runs the calls one after the other and stops at a refusal or a call that did not run', async () => {
  const ok: Result = { ok: true, data: {} }
  const seen: string[] = []
  const run = (script: (Result | null)[]) => async (action: string) => {
    seen.push(action)
    return seen.length <= script.length ? script[seen.length - 1] : ok
  }
  const calls = ['a', 'b', 'c'].map((action) => ({ action, input: {} }))
  assert.deepEqual(await runEach(run([]), calls), ok)
  assert.deepEqual(seen, ['a', 'b', 'c'])
  seen.length = 0
  const no: Result = { ok: false, id: 'x', message: 'm' }
  assert.deepEqual(await runEach(run([ok, no]), calls), no)
  assert.deepEqual(seen, ['a', 'b'])
  seen.length = 0
  assert.equal(await runEach(run([null]), calls), null)
  assert.deepEqual(seen, ['a'])
  assert.equal(await runEach(run([]), []), null)
})

const prop = (id: string, to: string, at: number): Friction => ({ ...fr(id, 'new', 1), proposal: { to, at } })
const key = (k: string, target: unknown = null) => ({ key: k, target })

test('keyboard reducer: j/k move inside the list, a accepts proposals, d dismisses a proposal or drops a bare row', () => {
  const rows = [prop('a', 'backlog', 11), fr('b', 'new', 2), prop('c', 'drop', 33)]
  assert.deepEqual(inboxStep(key('j'), rows, [], 0), { kind: 'move', cur: 1 })
  assert.deepEqual(inboxStep(key('j'), rows, [], 2), { kind: 'move', cur: 2 })
  assert.deepEqual(inboxStep(key('k'), rows, [], 0), { kind: 'move', cur: 0 })
  assert.deepEqual(inboxStep(key('a'), rows, [], 0), { kind: 'accept', ids: ['a'] })
  assert.deepEqual(inboxStep(key('a'), rows, ['a', 'b', 'c'], 1), { kind: 'accept', ids: ['a', 'c'] })
  assert.equal(inboxStep(key('a'), rows, [], 1), null)
  assert.deepEqual(inboxStep(key('d'), rows, [], 2), { kind: 'dismiss', ids: ['c'] })
  assert.deepEqual(inboxStep(key('d'), rows, [], 1), { kind: 'triage', ids: ['b'], to: 'drop' })
  assert.deepEqual(inboxStep(key('b'), rows, [], 1), { kind: 'triage', ids: ['b'], to: 'backlog' })
  assert.equal(inboxStep(key('a', { tagName: 'INPUT' }), rows, [], 0), null)
  assert.equal(inboxStep(key('a'), [], [], 0), null)
})

test('Accept all: one id and stamp per proposal, a story proposal left to Hand', () => {
  const rows = [prop('a', 'backlog', 11), fr('b', 'new', 2), prop('c', 'story', 33), prop('d', 'drop', 44)]
  assert.deepEqual(acceptAllInput(rows), { ids: ['a', 'd'], stamps: [11, 44] })
  assert.deepEqual(acceptAllInput([fr('b', 'new', 2)]), { ids: [], stamps: [] })
})

test('the inbox follows the global scope through the project of each row', () => {
  const rows = [{ ...fr('a', 'new', 1), project: 'api' }, { ...fr('b', 'new', 1), project: 'home' }, fr('c', 'new', 1)]
  const envOf = (p: string) => ({ api: 'employer', home: 'personal' })[p]
  assert.deepEqual(inScopeRows(rows, { env: 'all', project: null }, envOf).map((f) => f.id), ['a', 'b', 'c'])
  assert.deepEqual(inScopeRows(rows, { env: 'personal', project: null }, envOf).map((f) => f.id), ['b', 'c'])
  assert.deepEqual(inScopeRows(rows, { env: 'employer', project: 'api' }, envOf).map((f) => f.id), ['a'])
})

test('F capture: environment and project default from the scope, else the open page', () => {
  const ps = [{ name: 'api', environment: 'employer' }, { name: 'home', environment: 'personal' }, { name: 'web', environment: 'employer' }]
  assert.deepEqual(captureDefault({ env: 'personal', project: null }, undefined, ps), { environment: 'personal', project: 'home' })
  assert.deepEqual(captureDefault({ env: 'employer', project: null }, undefined, ps), { environment: 'employer', project: undefined })
  assert.deepEqual(captureDefault({ env: 'employer', project: 'web' }, undefined, ps), { environment: 'employer', project: 'web' })
  assert.deepEqual(captureDefault({ env: 'all', project: null }, 'home', ps), { environment: 'personal', project: 'home' })
  assert.deepEqual(captureDefault({ env: 'all', project: null }, undefined, ps), { environment: null, project: undefined })
})

test('background tasks: live triage-agent sessions only', () => {
  const s = (id: string, role: string, state: string) => ({ id, role, state, tool: '', chantier: '', branch: '', copy: '', alert: '', watched: [], parent: '', orchestrates: '' })
  const out = backgroundTasks([s('1', 'inbox-triager', 'active'), s('2', 'inbox-triager', 'stopped'), s('3', 'coder', 'active'), s('4', 'inbox-triager', 'waiting_permission')])
  assert.deepEqual(out, [{ id: '1', line: 'Triage agent: Working' }, { id: '4', line: 'Triage agent: Waiting for your permission' }])
})

test('waitingCount counts the new rows of the scope, as the Inbox header does', () => {
  const row = (id: string, status: string, project?: string): Friction => ({ id, text: id, at: 0, status, kind: 'friction', project })
  const rows = [row('a', 'new', 'p'), row('b', 'new', 'q'), row('c', 'story', 'p'), row('d', 'done', 'p'), row('e', 'new')]
  const env = (p: string) => (p === 'p' ? 'employer' : 'personal')
  assert.equal(waitingCount(rows, { env: 'all', project: null }, env), 3)
  assert.equal(waitingCount(rows, { env: 'employer', project: null }, env), 1)
  assert.equal(waitingCount(rows, { env: 'all', project: null }, env), sections(inScopeRows(rows, { env: 'all', project: null }, env), new Set()).fresh.length)
})
