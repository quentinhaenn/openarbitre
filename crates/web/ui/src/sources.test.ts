import assert from 'node:assert/strict'
import { test } from 'node:test'
import { reasonError } from './review.ts'
import { missingLine, refusalDraft, sourceTitle } from './sources.ts'

const ref = (path: string, start: number, end: number, side = 'new') => ({ path, side, range: { start, end } })

test('a source is titled by its file and lines, and says when it is the old side (R-11)', () => {
  assert.equal(sourceTitle(ref('src/main.rs', 4, 9)), 'src/main.rs, lines 4 to 9')
  assert.equal(sourceTitle(ref('src/main.rs', 4, 4)), 'src/main.rs, line 4')
  assert.equal(sourceTitle(ref('src/main.rs', 4, 9, 'old')), 'src/main.rs, lines 4 to 9, before the change')
  assert.ok(!sourceTitle(ref('src/\u202Emain.rs', 1, 1)).includes('\u202E'), 'a hidden direction mark is shown, not applied')
})

test('a refusal opens with the sources that could not be read, always a valid reason (R-6)', () => {
  assert.equal(refusalDraft([]), '')
  assert.equal(refusalDraft([ref('src/a.rs', 3, 9)]), 'source unreadable: src/a.rs, lines 3-9')
  assert.equal(refusalDraft([ref('src/a.rs', 3, 3)]), 'source unreadable: src/a.rs, line 3')
  assert.equal(refusalDraft([ref('src/a.rs', 3, 9), ref('b.rs', 1, 2)]), 'sources unreadable: src/a.rs, lines 3-9; b.rs, lines 1-2')
  const many = Array.from({ length: 12 }, (_, i) => ref(`src/a-rather-long-name-${i}.rs`, 10, 20))
  assert.equal(reasonError(refusalDraft(many)), null)
  assert.match(refusalDraft(many), /; and \d+ more$/)
  assert.equal(reasonError(refusalDraft([ref(`${'x'.repeat(300)}.rs`, 1, 2)])), null)
  assert.equal(reasonError(refusalDraft([ref('src/a\nb.rs', 1, 2)])), null)
})

test('what the report does not give is one line, and nothing when it gives all (R-10)', () => {
  const s = { text: 'x' }
  assert.equal(missingLine({ before: s, after: s, reason: s }), '')
  assert.equal(missingLine({ before: null, after: s, reason: s }), 'The report gives no earlier text.')
  assert.equal(missingLine({ before: null, after: s, reason: null }), 'The report gives no earlier text and no reason.')
  assert.equal(missingLine({ before: null, after: null, reason: null }), 'The report gives no earlier text, no later text and no reason.')
})
