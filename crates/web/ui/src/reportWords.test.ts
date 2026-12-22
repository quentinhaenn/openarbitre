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

import { runWords } from './reportWords.ts'

test('before a run, the page tells extra context from changed lines and never promises a full exclusion (L-2, L-3)', () => {
  assert.equal(
    runWords(undefined),
    'No model was run for this report. A run starts only when you ask for it. It sends the changed lines not explained yet, those of cycle documents included, the lines around them, commit messages and code comments. Other text of cycle documents is extra context, sent only if you allowed it for this repository. Files are left out by name: their content is not searched for secrets. Deleting the request later keeps the quotes already stored in reports.',
  )
})

test('after a run, the page says what was sent and never reads an absent kind as an exclusion', () => {
  const run = { run: 'r1', trigger: 'explicit', sent: ['context_excerpt', 'declared_rationale', 'fragment'], cost: { microusd: 4200 } }
  assert.equal(
    runWords(run),
    'A model was run at your request. Sent: lines around the changes, commit messages and code comments, changed lines (those of cycle documents included, if there are any). No extra context from cycle documents. Cost: 0.0042 USD. Deleting the request keeps the quotes already stored in reports.',
  )
  const allowed = runWords({ ...run, sent: ['cycle_doc', 'fragment', 'new_kind'], cost: 'unknown' })
  assert.ok(allowed.includes('Sent: other text of cycle documents, changed lines (those of cycle documents included, if there are any), new_kind. Cost: unknown.'), allowed)
  assert.ok(!allowed.includes('No extra context'), allowed)
  assert.ok(runWords({ run: 'r2', trigger: 'explicit' }).includes('What was sent is not recorded. Cost: unknown.'))
})
