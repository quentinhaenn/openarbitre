import assert from 'node:assert/strict'
import { test } from 'node:test'
import { addTarget, canSave, presenceMinutesInput, readTargets, removeTarget, toneOf, TONES } from './settings.ts'

test('a successful read gives the stored targets, without duplicates', () => {
  const r = readTargets({ ok: true, data: { critical_targets: ['prod', 'billing', 'prod'] } })
  assert.deepEqual(r, { targets: ['prod', 'billing'] })
  assert.equal(canSave(r), true)
})

test('an empty stored list is a successful read: no chips, Save on', () => {
  const r = readTargets({ ok: true, data: { critical_targets: [] } })
  assert.deepEqual(r, { targets: [] })
  assert.equal(canSave(r), true)
})

test('Save stays off before the read and after a failed read', () => {
  assert.equal(canSave(null), false)
  const failed = readTargets({ ok: false, id: 'settings_invalid', message: 'not a list' })
  assert.equal(failed, null)
  assert.equal(canSave(failed), false)
  assert.equal(canSave(readTargets(null)), false)
})

test('adding trims, appends, and ignores blank or already listed labels', () => {
  assert.deepEqual(addTarget(['prod'], ' billing '), ['prod', 'billing'])
  assert.deepEqual(addTarget(['prod'], 'prod'), ['prod'])
  assert.deepEqual(addTarget(['prod'], '   '), ['prod'])
})

test('removing drops only that label', () => {
  assert.deepEqual(removeTarget(['prod', 'billing', 'db'], 'billing'), ['prod', 'db'])
  assert.deepEqual(removeTarget(['prod'], 'other'), ['prod'])
})

test('a label always gets the same tone, and different labels spread over the palette', () => {
  assert.equal(toneOf('prod'), toneOf('prod'))
  assert.equal(toneOf('b'), TONES[98 % TONES.length])
  assert.notEqual(toneOf('a'), toneOf('b'))
})

test('the window length is sent under the key the server reads, as text', () => {
  assert.deepEqual(presenceMinutesInput(30), { key: 'arbitre.presence_minutes', value: '30' })
})
