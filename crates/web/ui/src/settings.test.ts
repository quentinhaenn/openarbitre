import assert from 'node:assert/strict'
import { test } from 'node:test'
import { canSave, readTargets, toList } from './settings.ts'

test('a successful read prefills the field, one target per line', () => {
  const r = readTargets({ ok: true, data: { critical_targets: ['prod', 'billing'] } })
  assert.deepEqual(r, { text: 'prod\nbilling' })
  assert.equal(canSave(r), true)
})

test('an empty stored list is a successful read: empty field, Save on', () => {
  const r = readTargets({ ok: true, data: { critical_targets: [] } })
  assert.deepEqual(r, { text: '' })
  assert.equal(canSave(r), true)
})

test('Save stays off before the read and after a failed read', () => {
  assert.equal(canSave(null), false)
  const failed = readTargets({ ok: false, id: 'settings_invalid', message: 'not a list' })
  assert.equal(failed, null)
  assert.equal(canSave(failed), false)
  assert.equal(canSave(readTargets(null)), false)
})

test('the saved list is trimmed and drops blank lines', () => {
  assert.deepEqual(toList(' prod \n\n billing\n'), ['prod', 'billing'])
})
