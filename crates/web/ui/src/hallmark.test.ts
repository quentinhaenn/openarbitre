// Hallmarks (ST-203 R-06 to R-09): the seal of a verdict; nothing reads as success unless it passed.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { hallmarkOf } from './hallmark.ts'

type Row = [result: string, shape: string, word: string, rim: string, struck: boolean]
const TABLE: Row[] = [
  ['pass', 'struck', 'pass', 'bronze', true],
  ['passed', 'struck', 'passed', 'bronze', true],
  ['fail', 'broken', 'fail', 'error', false],
  ['failed', 'broken', 'failed', 'error', false],
  ['violated', 'broken', 'violated', 'error', false],
  ['vacuous', 'unstruck', 'vacuous', 'ink', false],
  ['none', 'unstruck', 'none', 'ink', false],
  ['not_run', 'unstruck', 'not run', 'ink', false],
  ['missing', 'unstruck', 'missing', 'ink', false],
  ['unknown', 'unstruck', 'unknown', 'ink', false],
  ['stale', 'tarnished', 'stale', 'ink', false],
  ['drift', 'tarnished', 'drift', 'ink', false],
]
const KINDS = ['L', 'T', 'I', 'P']
const FALLBACK = { shape: 'unstruck', word: 'unknown', rim: 'ink', struck: false }
const part = (kind: unknown, result: unknown) => { const { shape, word, rim, struck } = hallmarkOf(kind, result); return { shape, word, rim, struck } }

for (const [result, shape, word, rim, struck] of TABLE)
  test(`hallmarkOf(L, "${result}") is ${shape} with the word "${word}" (R-06)`, () => assert.deepEqual(part('L', result), { shape, word, rim, struck }))

test('the kind is echoed back and never changes the shape (R-06)', () => {
  for (const k of KINDS) {
    assert.equal(hallmarkOf(k, 'pass').kind, k)
    for (const [result, shape] of TABLE) assert.equal(hallmarkOf(k, result).shape, shape, `${k} ${result}`)
  }
})

const BAD: unknown[] = ['', 'PASS', 'Pass', ' pass', 'pass ', 'passes', 'not_pass', 'pass_with_warnings', 'ok', 'success', 'holds', 'true', null, undefined, 1, true, {}, 'constructor', '__proto__']
for (const input of BAD) test(`hallmarkOf(L, ${JSON.stringify(input) ?? String(input)}) is the unstruck fallback (R-08)`, () => assert.deepEqual(part('L', input), FALLBACK))

test('a kind outside L T I P does not throw and does not change the shape (R-08)', () => {
  for (const k of ['X', '', undefined]) {
    assert.deepEqual(part(k, 'pass'), part('L', 'pass'), String(k))
    assert.equal(hallmarkOf(k, 'fail').shape, 'broken', String(k))
    assert.deepEqual(part(k, 'nope'), FALLBACK, String(k))
  }
})

test('only pass and passed are struck; nothing else reads as success, whatever the kind (R-07)', () => {
  const NOT_SUCCESS = /pass|ok|success|verified|safe|holds|green/
  const inputs = [...TABLE.map(([r]) => r), ...BAD]
  for (const k of KINDS)
    for (const input of inputs) {
      const h = hallmarkOf(k, input)
      if (input === 'pass' || input === 'passed') { assert.equal(h.struck, true); continue }
      assert.notEqual(h.shape, 'struck', `${k} ${String(input)}`)
      assert.equal(h.struck, false, `${k} ${String(input)}`)
      assert.equal(NOT_SUCCESS.test(h.word.toLowerCase()), false, `${k} ${String(input)}: word "${h.word}"`)
    }
  assert.deepEqual(TABLE.filter(([r]) => hallmarkOf('L', r).struck).map(([r]) => r), ['pass', 'passed'])
})

test('broken is for failures only, with the error rim (R-09)', () => {
  const inputs = [...TABLE.map(([r]) => r), ...BAD]
  const broken = inputs.filter((i) => hallmarkOf('L', i).shape === 'broken')
  assert.deepEqual(broken, ['fail', 'failed', 'violated'])
  for (const b of broken) assert.equal(hallmarkOf('L', b).rim, 'error')
})
