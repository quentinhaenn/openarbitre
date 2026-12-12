// The loading timeout. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { LOAD_TIMEOUT_MS, loadPhase } from './loading.ts'

test('a read is loading until 20 s, stalled from 20 s', () => {
  assert.equal(LOAD_TIMEOUT_MS, 20_000)
  assert.equal(loadPhase(0), 'loading')
  assert.equal(loadPhase(19_999), 'loading')
  assert.equal(loadPhase(20_000), 'stalled')
  assert.equal(loadPhase(90_000), 'stalled')
})
