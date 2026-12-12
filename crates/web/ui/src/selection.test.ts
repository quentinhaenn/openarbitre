import assert from 'node:assert/strict'
import { test } from 'node:test'
import { getSelection, setSelection, subscribeSelection } from './selection.ts'

test('set_and_clear_a_selection_key', () => {
  setSelection('node', 'D1')
  assert.deepEqual(getSelection(), { node: 'D1' })
  setSelection('pr', { locator: 'o/r#7' })
  assert.deepEqual(getSelection(), { node: 'D1', pr: { locator: 'o/r#7' } })
  setSelection('node', undefined)
  assert.deepEqual(getSelection(), { pr: { locator: 'o/r#7' } })
  setSelection('pr', undefined)
  assert.deepEqual(getSelection(), {})
})

test('subscribers_are_told_only_on_change', () => {
  let n = 0
  const off = subscribeSelection(() => n++)
  setSelection('node', 'D2')
  setSelection('node', 'D2')
  assert.equal(n, 1)
  setSelection('node', undefined)
  setSelection('node', undefined)
  assert.equal(n, 2)
  off()
  setSelection('node', 'D3')
  assert.equal(n, 2)
  setSelection('node', undefined)
})

test('a_changed_snapshot_is_a_new_object', () => {
  const before = getSelection()
  setSelection('node', 'D4')
  assert.notEqual(getSelection(), before)
  setSelection('node', undefined)
})
