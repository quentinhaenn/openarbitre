// Registers (ST-203 R-01 to R-04): the word and rune of a basis; anything unrecognised is `unknown`, never a fact.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { registerOf } from './registers.ts'

const UNKNOWN = { register: 'unknown', word: 'unknown', rune: 'perthro' }
const TABLE: [string, { register: string; word: string; rune: string }][] = [
  ['observed', { register: 'fact', word: 'observed', rune: 'struck-block' }],
  ['executed', { register: 'fact', word: 'ran', rune: 'struck-block' }],
  ['declared', { register: 'intent', word: 'declared', rune: 'ansuz' }],
  ['confirmed', { register: 'intent', word: 'confirmed', rune: 'ansuz' }],
  ['inferred', { register: 'reading', word: 'Anvil reads', rune: 'kenaz' }],
  ['unknown', UNKNOWN],
]

for (const [basis, want] of TABLE)
  test(`registerOf("${basis}") is ${want.register} with the word "${want.word}" (R-01)`, () => assert.deepEqual(registerOf(basis), want))

const BAD: [string, unknown][] = [
  ['empty', ''], ['leading space', ' observed'], ['uppercase', 'OBSERVED'], ['capitalised', 'Observed'], ['an excerpt qualification, not a basis', 'resolved'], ['trailing space', 'observed '],
  ['null', null], ['undefined', undefined], ['zero', 0], ['an object', {}],
  ['constructor', 'constructor'], ['toString', 'toString'], ['__proto__', '__proto__'], ['hasOwnProperty', 'hasOwnProperty'],
]
for (const [name, input] of BAD) test(`registerOf(${name}) falls back to unknown, never fact (R-02)`, () => assert.deepEqual(registerOf(input), UNKNOWN))

test('word and rune are always non-empty, and the four registers have four distinct runes and six distinct words (R-03)', () => {
  for (const [basis] of TABLE) for (const r of [registerOf(basis), ...BAD.map(([, i]) => registerOf(i))]) assert.ok(r.word.length > 0 && r.rune.length > 0, basis)
  const runeOf = (b: string) => registerOf(b).rune
  assert.deepEqual(new Set(['observed', 'declared', 'inferred', 'unknown'].map(runeOf)).size, 4)
  assert.equal(new Set(TABLE.map(([b]) => registerOf(b).word)).size, 6)
})

test('the six bases cover the four registers; only the string "unknown" is an unknown row, the rest is the fallback (R-04)', () => {
  assert.deepEqual([...new Set(TABLE.map(([b]) => registerOf(b).register))].sort(), ['fact', 'intent', 'reading', 'unknown'])
  assert.deepEqual(registerOf('unknown'), UNKNOWN)
  assert.equal(TABLE.filter(([b]) => registerOf(b).register === 'unknown').length, 1)
})
