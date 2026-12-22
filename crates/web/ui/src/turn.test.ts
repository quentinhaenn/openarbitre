// Which answers of a re-asked question reach the screen (ST-225, ST-233). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { ask, newTurn } from './turn.ts'

test('an answer arriving after the store changed is kept, an older one than the screen or of another question is not', () => {
  const turn = { current: newTurn() }
  const first = ask(turn, 'q')
  const second = ask(turn, 'q') // the store changed before the first answer
  assert.equal(first(), true)
  assert.equal(second(), true)
  assert.equal(first(), false)
  const other = ask(turn, 'other')
  assert.equal(second(), false)
  assert.equal(other(), true)
})
