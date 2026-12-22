// The setup read model, pages and call plan (ST-78 RG-78-6). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { UNKNOWN_OUTCOME, type Obj, type Result } from './api.ts'
import { canSetup, canValidate, groups, label, pending, startPlan, plan, staysTicked, toSetup, validate } from './setup.ts'

const k = (id: string, extra: Obj = {}): Obj => ({ id, kind: 'trap', class: 'trap', text: `text ${id}`, files: ['a.rs', 'b.rs'], state: 'pending', ...extra })
const e = (id: string, extra: Obj = {}): Obj => ({ id, name: 'login', title: 'Login', milestone: 'v1', stories: ['S-1=Form'], state: 'pending', exists: false, ...extra })
const show = (over: Obj = {}) => toSetup({ repos: [{ repo: '/r', name: 'rr', key: 'abc', trusted: true, state: 'ended', summary: 's', knowledge: [k('k1'), k('k2')], epics: [e('e1')], dropped: [], ...over }] })[0]

test('a row of the show answer is read with its items, knowledge first', () => {
  const r = show()
  assert.deepEqual(r.items.map((i) => i.id), ['k1', 'k2', 'e1'])
  assert.equal(r.items[0].cls, 'trap')
  assert.equal(r.items[2].text, 'Login')
  assert.equal(r.key, 'abc')
})

test('the ticked items give node.add, epic.open in order with their required empty lists and the edited text', () => {
  const r = show()
  const calls = plan('acme', r, pending(r), new Set(['k1', 'k2', 'e1']), { k2: 'edited' })
  assert.deepEqual(calls.map((c) => [c.action, c.id]), [['anvil.kg.node.add', 'k1'], ['anvil.kg.node.add', 'k2'], ['agents.epic.open', 'e1']])
  assert.deepEqual(calls[0].input, { class: 'finding', statement: 'text k1', polarity: 'negative', project: 'acme', links: ['concerns:file:rr:a.rs', 'concerns:file:rr:b.rs'] })
  assert.equal(calls[1].input.statement, 'edited')
  assert.deepEqual(calls[2].input, { name: 'login', title: 'Login', milestone: 'v1', repo: '/r', story: ['S-1=Form'], after: [] })
})

test('an unticked item, an applied item and an empty tick send nothing', () => {
  const r = show({ knowledge: [k('k1', { state: 'applied' }), k('k2')] })
  assert.deepEqual(pending(r).map((i) => i.id), ['k2', 'e1'])
  assert.deepEqual(plan('acme', r, r.items, new Set(['k1', 'e1']), {}).map((c) => c.id), ['e1'])
  assert.deepEqual(plan('acme', r, r.items, new Set(), {}), [])
})

test('validate writes each item, goes on after a failure, then marks the written ones once', async () => {
  const r = show()
  const seen: string[] = []
  const run = async (action: string, input: Obj): Promise<Result> => {
    seen.push(action === 'agents.setup.mark' ? `mark ${(input.applied as string[]).join()}` : `${action} ${input.statement ?? input.name}`)
    return action === 'anvil.kg.node.add' && input.statement === 'text k1' ? { ok: false, id: 'memory_refused', message: 'no' } : { ok: true, data: {} }
  }
  const out = await validate('acme', r, plan('acme', r, pending(r), new Set(['k1', 'k2', 'e1']), {}), run, run)
  assert.deepEqual(seen, ['anvil.kg.node.add text k1', 'anvil.kg.node.add text k2', 'agents.epic.open login', 'mark k2,e1'])
  assert.deepEqual(out, [{ id: 'k1', ok: false, why: 'memory_refused: no' }, { id: 'k2', ok: true, why: '' }, { id: 'e1', ok: true, why: '' }])
})

test('writes go on the write route and the mark on the pilot route; a failed mark is reported', async () => {
  const r = show()
  const routes: string[] = []
  const write = async (a: string): Promise<Result> => { routes.push(`write ${a}`); return { ok: true, data: {} } }
  const mark = async (a: string): Promise<Result> => { routes.push(`pilot ${a}`); return { ok: false, id: 'presence_required', message: '' } }
  const out = await validate('acme', r, plan('acme', r, r.items, new Set(['k1']), {}), write, mark)
  assert.deepEqual(routes, ['write anvil.kg.node.add', 'pilot agents.setup.mark'])
  assert.deepEqual(out, [{ id: 'k1', ok: true, why: 'written, but not marked' }])
})

test('pending items group by kind, epics last', () => {
  const r = show({ knowledge: [k('k1'), k('k2', { class: 'rule' }), k('k3'), k('k4', { state: 'applied' })] })
  assert.deepEqual(groups(r).map((g) => [g.kind, g.items.map((i) => i.id)]), [['trap', ['k1', 'k3']], ['rule', ['k2']], ['epic', ['e1']]])
})

test('one pass trusts the untrusted repositories first, then starts those not running', () => {
  const a = show({ trusted: false })
  const b = { ...show({ state: 'running' }), repo: '/b' }
  assert.deepEqual(startPlan('acme', [a, b]).map((c) => [c.action, c.input.repo]), [['agents.trust.set', '/r'], ['agents.setup.start', '/r']])
  assert.deepEqual(startPlan('acme', [a]).map((c) => c.input.trusted), ['yes', undefined])
})

test('an epic that exists reads "replaces <name>", another reads nothing', () => {
  const r = show({ epics: [e('e1', { exists: true }), e('e2', { name: 'x' })] })
  assert.equal(label(r.items[2]), 'replaces login')
  assert.equal(label(r.items[3]), '')
  assert.equal(label(r.items[0]), '')
})

test('Set up needs the trust and no running session; Validate needs the trust', () => {
  assert.equal(canSetup(show()), true)
  assert.equal(canSetup(show({ trusted: false })), false)
  assert.equal(canSetup(show({ state: 'running' })), false)
  assert.equal(canValidate(show({ state: 'running' })), true)
  assert.equal(canValidate(show({ trusted: false })), false)
})

const repo = { repo: '/r', name: 'r', key: '/r', trusted: true, state: 'none', summary: '', items: [], dropped: [] }
const one = [{ id: 'i1', action: 'a', input: {} }]

const lost: Result = { ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME }
const good = async (): Promise<Result> => ({ ok: true, data: {} })

test('ST-214 RG-11 an unknown write is said as such, not marked, and the others go on', async () => {
  const r = show()
  const marked: unknown[] = []
  const write = async (_a: string, input: Obj): Promise<Result> => (input.statement === 'text k1' ? lost : { ok: true, data: {} })
  const out = await validate('acme', r, plan('acme', r, pending(r), new Set(['k1', 'k2']), {}), write, async (_a, input) => (marked.push(input.applied), good()))
  assert.deepEqual(marked, [['k2']])
  assert.deepEqual(out, [{ id: 'k1', ok: false, why: UNKNOWN_OUTCOME, unknown: true }, { id: 'k2', ok: true, why: '' }])
})

test('ST-214 RG-11 only a refused item stays ticked', async () => {
  assert.equal(staysTicked({ id: 'a', ok: false, why: 'memory_refused: no' }), true)
  assert.equal(staysTicked({ id: 'a', ok: false, why: UNKNOWN_OUTCOME, unknown: true }), false)
  assert.equal(staysTicked({ id: 'a', ok: true, why: 'written, but not marked' }), false)
})

test('ST-214 RG-11 the mark: unknown, refused or not sent are three different words', async () => {
  const why = async (mark: Result | null) => (await validate('p', repo, one, good, async () => mark))[0]
  assert.deepEqual(await why(lost), { id: 'i1', ok: true, why: 'written, mark not confirmed' })
  assert.deepEqual(await why({ ok: false, id: 'presence_required', message: '' }), { id: 'i1', ok: true, why: 'written, but not marked' })
  assert.deepEqual(await why(null), { id: 'i1', ok: true, why: 'written, but not marked' })
})

test('a knowledge link names the repository as the registry does, not by its path (ST-193)', () => {
  const r = show({ name: 'anvil' })
  assert.equal(r.name, 'anvil')
  const calls = plan('acme', r, pending(r), new Set(['k1']), {})
  assert.deepEqual(calls[0].input.links, ['concerns:file:anvil:a.rs', 'concerns:file:anvil:b.rs'])
  // The epic keeps the path: `agents.epic.open` takes a repository path.
  const epic = plan('acme', r, pending(r), new Set(['e1']), {})
  assert.equal(epic[0].input.repo, '/r')
})

test('a knowledge item whose repository has no registry name sends no link rather than a path link (ST-193)', () => {
  const r = show({ name: '' })
  const calls = plan('acme', r, pending(r), new Set(['k1']), {})
  assert.deepEqual(calls[0].input, { class: 'hypothesis', statement: 'text k1', project: 'acme' })
})
