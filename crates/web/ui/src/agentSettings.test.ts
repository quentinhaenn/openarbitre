import assert from 'node:assert/strict'
import { test } from 'node:test'
import { canDeclare, declareInput, rolesOf } from './agentSettings.ts'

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
