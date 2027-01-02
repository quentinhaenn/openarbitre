import assert from 'node:assert/strict'
import { test } from 'node:test'
import { budgetInput, canDeclare, declareInput, limitsInput, limitsOf, rolesOf, runLimitsInput } from './agentSettings.ts'

test('every role has a row; a stored declaration fills it, the others stay empty', () => {
  const rows = rolesOf({ ok: true, data: { roles: [{ role: 'reviewer', model: 'opus', effort: 'high' }] } })!
  assert.equal(rows.length, 11)
  assert.deepEqual(rows.slice(-2).map((r) => r.role), ['setup', 'inbox-triager'])
  assert.deepEqual(rows.find((r) => r.role === 'reviewer'), { role: 'reviewer', model: 'opus', effort: 'high' })
  assert.deepEqual(rows.find((r) => r.role === 'codeur'), { role: 'codeur', model: '', effort: '' })
})

test('a role declared on the server and not in the list is added last', () => {
  const rows = rolesOf({ ok: true, data: { roles: [{ role: 'qa', model: 'haiku', effort: '' }] } })!
  assert.deepEqual(rows[rows.length - 1], { role: 'qa', model: 'haiku', effort: '' })
})

test('a failed or missing read gives no rows', () => {
  assert.equal(rolesOf(null), null)
  assert.equal(rolesOf({ ok: false, id: 'x', message: 'm' }), null)
})

test('a declaration needs a model; the input carries role, model and effort', () => {
  assert.equal(canDeclare({ role: 'codeur', model: '', effort: 'low' }), false)
  const row = { role: 'codeur', model: 'sonnet', effort: '' }
  assert.equal(canDeclare(row), true)
  assert.deepEqual(declareInput(row), { role: 'codeur', model: 'sonnet', effort: '' })
})

const limits = { memory_share_pct: 50, session_memory_gb: 4, disk_free_floor_gb: 20, load_per_core_max: '1.5', pressure_max: 'high' }
const shown = { memoryShare: '50', sessionGb: '4', diskGb: '20', load: '1.5', pressure: 'high' }

test('the limits of the machine are read as served and sent back whole (RG-254-20)', () => {
  assert.deepEqual(limitsOf({ ok: true, data: { limits } }), shown)
  assert.equal(limitsOf(null), null)
  assert.equal(limitsOf({ ok: false, error: { id: 'x', message: 'y' } } as never), null)
  assert.equal(limitsOf({ ok: true, data: {} }), null)
  assert.deepEqual(limitsInput(shown), limits)
  assert.deepEqual(limitsInput({ ...shown, memoryShare: '60', load: ' 2 ' }), { ...limits, memory_share_pct: 60, load_per_core_max: '2' })
})

test('a limit the server would ignore, or that would hold every start, is not sent', () => {
  for (const bad of [{ memoryShare: '0' }, { memoryShare: '101' }, { memoryShare: '' }, { sessionGb: '0' }, { sessionGb: '1.5' }, { diskGb: '-1' }, { diskGb: '' }, { load: '0' }, { load: 'x' }, { load: '' }, { pressure: 'low' }])
    assert.equal(limitsInput({ ...shown, ...bad }), null, JSON.stringify(bad))
  assert.equal(limitsInput({ ...shown, memoryShare: '100', diskGb: '0' })?.disk_free_floor_gb, 0)
})

test('a budget names the work item its verbs name, at the revision they were served for', () => {
  const verbs = [{ input: { id: 's-1' } }, { input: { chantier: 'st-9', rev: 3, option: 'validate' } }]
  assert.deepEqual(budgetInput(verbs, 'acme', '12000000'), { chantier: 'st-9', rev: 3, tokens: 12000000, project: 'acme' })
  assert.deepEqual(budgetInput(verbs, '', ' 5 '), { chantier: 'st-9', rev: 3, tokens: 5 })
  for (const t of ['', '0', '-1', '1.5', '12k']) assert.equal(budgetInput(verbs, 'acme', t), null, t)
  assert.equal(budgetInput([{ input: { id: 's-1' } }], 'acme', '5'), null)
  assert.equal(budgetInput([], 'acme', '5'), null)
})

test('the limits of a run go together, minutes on the page and seconds on the wire (RG-253-1)', () => {
  assert.deepEqual(runLimitsInput('60000000', '90'), { max_tokens: 60000000, time_limit_secs: 5400 })
  for (const [t, m] of [['', '90'], ['0', '90'], ['5', '0'], ['5', ''], ['1.5', '90']]) assert.equal(runLimitsInput(t, m), null, `${t} ${m}`)
})
