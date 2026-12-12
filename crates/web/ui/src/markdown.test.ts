import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mdBlocks } from './markdown.ts'

test('headings, paragraphs and lists become blocks', () => {
  const b = mdBlocks('# Title\n\nfirst line\nsecond line\n\n- a\n- b\n\n1. one\n2. two\n')
  assert.deepEqual(b, [
    { t: 'h', level: 1, text: 'Title' },
    { t: 'p', text: 'first line second line' },
    { t: 'ul', items: ['a', 'b'] },
    { t: 'ol', items: ['one', 'two'] },
  ])
})

test('a fenced block keeps its lines and ignores markdown inside', () => {
  assert.deepEqual(mdBlocks('```rust\n# not a heading\n- not a list\n```\nafter'), [{ t: 'code', text: '# not a heading\n- not a list' }, { t: 'p', text: 'after' }])
})

test('html in a document stays text, tag for tag', () => {
  const b = mdBlocks('<script>alert(1)</script>\n\n- <img src=x onerror=alert(2)>\n\n## <b>bold</b>')
  assert.deepEqual(b, [
    { t: 'p', text: '<script>alert(1)</script>' },
    { t: 'ul', items: ['<img src=x onerror=alert(2)>'] },
    { t: 'h', level: 2, text: '<b>bold</b>' },
  ])
})

test('an unterminated fence and an empty text do not throw', () => {
  assert.deepEqual(mdBlocks(''), [])
  assert.deepEqual(mdBlocks('```\nx'), [{ t: 'code', text: 'x' }])
})
