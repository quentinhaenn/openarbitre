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

// ---- ST-204 T-1: document reader (red tests) ----
import { readFileSync } from 'node:fs'
import { mdDoc, mdInline, outline, safeHref, slug, type DocBlock, type Span } from './markdown.ts'

const read = (rel: string) => readFileSync(new URL(rel, import.meta.url), 'utf8') // a missing file throws, never skips
const ST04 = '../../../../.ctdd/stories/ST-04/02_specs.md'
const KG = '../../../../.ctdd/cadre/kg-model/kg-model.md'
const ST37 = '../../../../docs/decisions/ST-37-executor.md'

const tables = (b: DocBlock[]) => b.filter((x): x is Extract<DocBlock, { t: 'table' }> => x.t === 'table')
const bodyRows = (b: DocBlock[]) => tables(b).reduce((n, t) => n + t.rows.length, 0)
const t = (text: string): Span => ({ k: 'text', text })
// every span of every text-bearing block, cells included, nested spans flattened
const flat = (spans: Span[]): Span[] => spans.flatMap((s) => (s.k === 'strong' || s.k === 'em' || s.k === 'link' ? [s, ...flat(s.spans)] : [s]))
const allSpans = (b: DocBlock[]): Span[] =>
  b.flatMap((x) => {
    if (x.t === 'p' || x.t === 'h' || x.t === 'quote') return flat(mdInline(x.text))
    if (x.t === 'ul' || x.t === 'ol') return x.items.flatMap((i) => flat(mdInline(i)))
    if (x.t === 'table') return [...x.head, ...x.rows.flat()].flatMap((c) => flat(mdInline(c)))
    return []
  })

test('table: head, alignment, rows, escaped pipe; after a paragraph and before a list', () => {
  const b = mdDoc('intro\n| a | b | c |\n|:---|:---:|---:|\n| 1 | x \\| y | 3 |\n| 4 | 5 | 6 |\n- item')
  assert.deepEqual(b, [
    { t: 'p', text: 'intro' },
    { t: 'table', align: ['left', 'center', 'right'], head: ['a', 'b', 'c'], rows: [['1', 'x | y', '3'], ['4', '5', '6']] },
    { t: 'ul', items: ['item'] },
  ])
})

test('table: no colon in the separator means no alignment; a table without a body has no rows', () => {
  assert.deepEqual(mdDoc('| a | b |\n|---|---|'), [{ t: 'table', align: [null, null], head: ['a', 'b'], rows: [] }])
})

test('table: a row longer or shorter than the header keeps its own cells', () => {
  const b = mdDoc('| a | b |\n|---|---|\n| 1 | 2 | 3 |\n| 4 |')
  assert.deepEqual(tables(b)[0].rows, [['1', '2', '3'], ['4']])
})

test('table: pipes without a separator row stay a paragraph', () => {
  assert.deepEqual(mdDoc('| a | b |\n| 1 | 2 |'), [{ t: 'p', text: '| a | b | | 1 | 2 |' }])
})

test('quote and hr blocks', () => {
  assert.deepEqual(mdDoc('> a\n> b\n\n---\n\nafter'), [{ t: 'quote', text: 'a b' }, { t: 'hr' }, { t: 'p', text: 'after' }])
})

test('real file ST-04 specs: 14 tables, 110 body rows, rectangular, one cell', () => {
  const text = read(ST04)
  const b = mdDoc(text)
  // update on purpose when the spec file changes
  assert.equal(tables(b).length, 14)
  assert.equal(bodyRows(b), 110)
  for (const tb of tables(b)) for (const r of tb.rows) assert.equal(r.length, tb.head.length)
  assert.deepEqual(tables(b)[0].head, ['Term', 'Definition'])
  assert.equal(tables(b)[0].rows[0][0], 'Module')
  assert.equal(text.split('\n').filter((l) => /^\|/.test(l)).length, 138) // second assertion only: header + separator + body lines
})

test('real file kg-model: 7 tables, 69 body rows, rectangular, front matter as hr, paragraph, hr', () => {
  const text = read(KG)
  const b = mdDoc(text)
  // draft file: update on purpose
  assert.equal(tables(b).length, 7)
  assert.equal(bodyRows(b), 69)
  for (const tb of tables(b)) for (const r of tb.rows) assert.equal(r.length, tb.head.length)
  const first = tables(b)[0]
  assert.deepEqual(first.head, ['Class', 'Kind', 'Source', 'Identifier'])
  assert.deepEqual(first.rows[0], ['`Decision`', 'stored', 'knowledge graph', 'generated id'])
  assert.equal(text.split('\n').filter((l) => /^\|/.test(l)).length, 83)
  assert.deepEqual(b[0], { t: 'hr' })
  assert.equal(b[1].t, 'p')
  assert.ok((b[1] as { text: string }).text.startsWith('title: "Knowledge graph v2: data model" subtitle: "Chantier 3'))
  assert.deepEqual(b[2], { t: 'hr' })
})

test('real file ST-37 record: no table, outline matches its # lines', () => {
  const text = read(ST37)
  const b = mdDoc(text)
  assert.equal(tables(b).length, 0)
  const lines = text.split('\n').filter((l) => /^#{1,6}\s/.test(l)).map((l) => /^(#+)\s+(.*)$/.exec(l)!)
  assert.deepEqual(outline(b).map((h) => [h.level, h.text]), lines.map((m) => [m[1].length, m[2].trim()]))
  assert.deepEqual(outline(b)[0], { level: 1, text: 'ST-37: executor and lease', id: 'st-37-executor-and-lease' })
  assert.deepEqual(outline(b).map((h) => h.id), ['st-37-executor-and-lease', 'what-it-does', 'decisions', 'ceilings'])
})

test('real files: spans read as data (kg-model images, ST-04 strong with code, no link, no image)', () => {
  const kg = allSpans(mdDoc(read(KG)))
  assert.deepEqual(kg.filter((s) => s.k === 'img').map((s) => (s as { src: string }).src), ['classes.png', 'relations.png', 'abox.png'])
  assert.equal(kg.filter((s) => s.k === 'link').length, 0)
  const st = allSpans(mdDoc(read(ST04)))
  assert.equal(st.filter((s) => s.k === 'img').length, 0)
  assert.equal(st.filter((s) => s.k === 'link').length, 0)
  const strong = st.filter((s) => s.k === 'strong') as { spans: Span[] }[]
  assert.equal(strong.length, 131)
  assert.equal(strong.filter((s) => s.spans.some((x) => x.k === 'code')).length, 14)
})

test('mdInline: link and image data', () => {
  assert.deepEqual(mdInline('see [t](a.md#x) now'), [t('see '), { k: 'link', spans: [t('t')], href: 'a.md#x', safe: true, external: false }, t(' now')])
  assert.deepEqual(mdInline('![alt](classes.png)'), [{ k: 'img', alt: 'alt', src: 'classes.png' }])
  assert.deepEqual(mdInline('![a](javascript:x)'), [{ k: 'img', alt: 'a', src: 'javascript:x' }]) // data only, never fetched
})

test('mdInline: code wins over links; no image in `#![no_std]`', () => {
  assert.deepEqual(mdInline('`[x](y)`'), [{ k: 'code', text: '[x](y)' }])
  assert.deepEqual(mdInline('`#![no_std]` here'), [{ k: 'code', text: '#![no_std]' }, t(' here')])
})

test('mdInline: strong, em and nesting', () => {
  assert.deepEqual(mdInline('**b**'), [{ k: 'strong', spans: [t('b')] }])
  assert.deepEqual(mdInline('*i*'), [{ k: 'em', spans: [t('i')] }])
  assert.deepEqual(mdInline('**`code` and [l](u)**'), [
    { k: 'strong', spans: [{ k: 'code', text: 'code' }, t(' and '), { k: 'link', spans: [t('l')], href: 'u', safe: true, external: false }] },
  ])
})

test('mdInline: underscores and dollars are text; unclosed markers stay text', () => {
  assert.deepEqual(mdInline('snake_case_name'), [t('snake_case_name')])
  assert.deepEqual(mdInline('_x_'), [t('_x_')])
  assert.deepEqual(mdInline('$a_b$ and $c_d$'), [t('$a_b$ and $c_d$')])
  assert.deepEqual(mdInline('[a]('), [t('[a](')])
  assert.deepEqual(mdInline('**a'), [t('**a')])
  assert.deepEqual(mdInline('`a'), [t('`a')])
})

test('html stays text tag for tag in a table cell, a quote and a link text', () => {
  const b = mdDoc('> <script>x</script>\n\n| <b>h</b> |\n|---|\n| <img src=x onerror=y> |')
  assert.deepEqual(b[0], { t: 'quote', text: '<script>x</script>' })
  assert.deepEqual(tables(b)[0].head, ['<b>h</b>'])
  assert.deepEqual(tables(b)[0].rows, [['<img src=x onerror=y>']])
  assert.deepEqual(mdInline('[<i>x</i>](a.md)'), [{ k: 'link', spans: [t('<i>x</i>')], href: 'a.md', safe: true, external: false }])
  assert.deepEqual(mdInline('<b>x</b>'), [t('<b>x</b>')])
})

test('safeHref refuses every scheme outside the allowlist', () => {
  for (const h of ['javascript:alert(1)', 'JaVa\tScript:x', ' javascript:x', 'java\nscript:x', 'java\u0000script:x', 'vbscript:x', 'data:text/html,x', 'file:///etc/passwd', '//evil', 'ftp://x']) assert.equal(safeHref(h), false, JSON.stringify(h))
})

test('safeHref accepts no scheme, anchors, http, https and mailto', () => {
  for (const h of ['./a.md', '../a.md#x', '#x', 'a.md', 'https://x', 'HTTP://x', 'http:', 'mailto:a@b']) assert.equal(safeHref(h), true, JSON.stringify(h))
})

test('a link span carries safe and external from safeHref', () => {
  assert.deepEqual(mdInline('[x](https://x)')[0], { k: 'link', spans: [t('x')], href: 'https://x', safe: true, external: true })
  assert.deepEqual(mdInline('[x](#a)')[0], { k: 'link', spans: [t('x')], href: '#a', safe: true, external: false })
  assert.deepEqual(mdInline('[x](JaVa\tScript:y)')[0], { k: 'link', spans: [t('x')], href: 'JaVa\tScript:y', safe: false, external: false })
  assert.deepEqual(mdInline('[x](//evil)')[0], { k: 'link', spans: [t('x')], href: '//evil', safe: false, external: false })
})

test('slug follows the GitHub rule', () => {
  assert.equal(slug('Cycle & plan'), 'cycle--plan') // lowercase, drop all but letters, digits, space, - and _, spaces to -
  assert.equal(slug('Hello, World_1'), 'hello-world_1')
  assert.equal(slug('A-B'), 'a-b')
})

test('headings carry ids from plain text; duplicates are suffixed; outline lists them', () => {
  const b = mdDoc('# Same\n\n## Same\n\n## Same\n\n### **Bold** and `code`\n\n```\n# not a heading\n```')
  assert.deepEqual(outline(b), [
    { level: 1, text: 'Same', id: 'same' },
    { level: 2, text: 'Same', id: 'same-1' },
    { level: 2, text: 'Same', id: 'same-2' },
    { level: 3, text: '**Bold** and `code`', id: 'bold-and-code' },
  ])
  assert.deepEqual(b[0], { t: 'h', level: 1, text: 'Same', id: 'same' })
})

test('mdDoc: empty text, unterminated fence and a bodiless table do not throw', () => {
  assert.deepEqual(mdDoc(''), [])
  assert.deepEqual(mdDoc('```\nx'), [{ t: 'code', text: 'x' }])
  assert.deepEqual(outline([]), [])
})

test('mdDoc agrees with mdBlocks on the four legacy inputs once heading ids are dropped', () => {
  const drop = (b: DocBlock[]) => b.map((x) => (x.t === 'h' ? { t: x.t, level: x.level, text: x.text } : x))
  for (const s of [
    '# Title\n\nfirst line\nsecond line\n\n- a\n- b\n\n1. one\n2. two\n',
    '```rust\n# not a heading\n- not a list\n```\nafter',
    '<script>alert(1)</script>\n\n- <img src=x onerror=alert(2)>\n\n## <b>bold</b>',
    '```\nx',
  ]) assert.deepEqual(drop(mdDoc(s)), mdBlocks(s))
})

test('no word of a fence is lost: the text after it is shown, a lone language name apart (ST-239)', () => {
  assert.deepEqual(mdBlocks('```rust\nlet a\n```'), [{ t: 'code', text: 'let a' }])
  assert.deepEqual(mdBlocks('```also drops the audit\nlet a\n```'), [{ t: 'code', text: 'also drops the audit\nlet a' }])
  assert.deepEqual(mdBlocks('```\nlet a\n``` and more\n```\nend'), [{ t: 'code', text: 'let a\n``` and more' }, { t: 'p', text: 'end' }])
  assert.deepEqual(mdBlocks('```DELETE_AUTH```\nafter'), [{ t: 'code', text: 'DELETE_AUTH```\nafter' }])
  assert.deepEqual(mdBlocks('````md\nlet a\n````\nend'), [{ t: 'code', text: 'let a' }, { t: 'p', text: 'end' }])
})
