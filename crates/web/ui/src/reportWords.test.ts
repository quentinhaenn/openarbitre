import assert from 'node:assert/strict'
import { test } from 'node:test'
import { evidenceMark, qualWords, roleWord, singular, statusWords, VERDICT_WORDS } from './reportWords.ts'

test('status words follow RC-R1', () => {
  assert.equal(statusWords('complete'), 'All analyzers ran')
  assert.equal(statusWords('partial', [{ code: 'interpret_failed', text: 'interpret: failed (offline)' }]), 'Partial: interpret: failed (offline)')
  assert.equal(statusWords('unavailable', [{ code: 'change_too_large', text: '301 sections in the canonical diff, cap 300' }]), 'Unavailable: 301 sections in the canonical diff, cap 300')
  assert.equal(statusWords('unavailable'), 'Unavailable: no reason given')
  assert.equal(statusWords('partial'), 'Partial: no reason given')
  assert.equal(statusWords('nonsense'), 'Unknown status: nonsense')
})

test('no wording ever claims coverage or safety', () => {
  const all = [statusWords('complete'), statusWords('partial'), statusWords('unavailable'), ...Object.values(VERDICT_WORDS).map((v) => v.consequence)].join(' ').toLowerCase()
  for (const w of ['complete review', 'fully covered', ' safe']) assert.ok(!all.includes(w), w)
})

test('roles read in plain words and unknown roles stay unclassified', () => {
  assert.equal(roleWord('contradicts'), 'contradicts')
  assert.equal(roleWord('supports'), 'supports')
  assert.equal(roleWord('context'), 'context')
  assert.equal(roleWord('weird'), 'unclassified')
})

test('a resolved excerpt is never a fact; observed is; model-only reads as Anvil reads', () => {
  assert.equal(evidenceMark([{ kind: 'resolved', scope: 'excerpt' }]), null)
  assert.equal(evidenceMark([{ kind: 'resolved', scope: 'excerpt' }, { kind: 'observed', scope: 'x' }])?.register, 'fact')
  assert.equal(evidenceMark([{ kind: 'inferred', scope: 'consequence' }])?.word, 'Anvil reads')
  assert.equal(evidenceMark([])?.register, 'unknown')
  assert.equal(evidenceMark([{ kind: 'novel', scope: 'x' }])?.register, 'unknown')
})

test('every qualification is listed with its scope', () => {
  assert.deepEqual(qualWords([{ kind: 'resolved', scope: 'excerpt' }, { kind: 'observed', scope: 'rule id removed' }]), ['resolved: excerpt', 'observed: rule id removed'])
})

test('verdict words say what they cover', () => {
  assert.match(VERDICT_WORDS.accept.consequence, /exactly this decision/)
  assert.match(VERDICT_WORDS.refuse.consequence, /stays owed/)
  assert.match(VERDICT_WORDS.ask.consequence, /not a verdict/)
})

import { mechanicalWords, readWords, unexplainedWords } from './reportWords.ts'
test('mechanical words give the counts as reported, singular and plural', () => {
  assert.equal(mechanicalWords({ lines: { mechanical: 0 }, blocks: { mechanical: 0 } }), '0 lines · 0 blocks classified mechanical')
  assert.equal(mechanicalWords({ lines: { mechanical: 1 }, blocks: { mechanical: 2 } }), '1 line · 2 blocks classified mechanical')
})

test('singular: one untouched caller, counts above one stay plural', () => {
  assert.equal(singular('f changed: 1 untouched callers'), 'f changed: 1 untouched caller')
  assert.equal(singular('g: 1 untouched tests, 12 untouched callers'), 'g: 1 untouched test, 12 untouched callers')
  assert.equal(singular('1 callers'), '1 caller')
  assert.equal(singular('21 callers'), '21 callers')
})

test('a read report is not a complete review', () => {
  assert.equal(readWords('complete'), 'report read')
  assert.equal(readWords('partial'), 'partial report')
  assert.equal(readWords('unavailable'), 'no report')
  assert.equal(readWords('odd'), 'unknown status')
})

test('unexplained changes: "none" needs the accounting to say so', () => {
  const acc = (o = {}) => ({ lines: { total: 4, cited: 4, mechanical: 0, uncited: 0 }, blocks: { explained: 1, partial: 0, unexplained: 0, mechanical: 0 }, ...o })
  assert.equal(unexplainedWords(0, acc()), 'Every changed line is cited by a decision')
  assert.equal(unexplainedWords(0, acc({ lines: { total: 4, cited: 1, mechanical: 3, uncited: 0 } })), 'No unexplained line: 1 cited, 3 classified mechanical')
  assert.equal(unexplainedWords(0, acc({ lines: { total: 4, cited: 1, mechanical: 0, uncited: 3 } })), '3 lines are not cited; the report does not name their blocks')
  assert.equal(unexplainedWords(0, acc({ lines: { total: 0, cited: 0, mechanical: 0, uncited: 0 } })), 'No changed line in this report')
  assert.equal(unexplainedWords(0, null), 'Unknown: the report carries no line accounting')
  assert.equal(unexplainedWords(1, null), '1 block is not fully explained by any decision')
  assert.equal(unexplainedWords(2, acc()), '2 blocks are not fully explained by any decision')
})
