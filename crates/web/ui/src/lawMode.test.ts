import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { KEYWORDS, RULES, lexLine, linesOf, rulesOf, segments, shown } from './lawMode.ts'

const repo = (p: string) => readFileSync(new URL(`../../../../${p}`, import.meta.url), 'utf8')
/** `class:text` of every token. */
const read = (line: string) => lexLine(line).map((t) => `${t.cls}:${line.slice(t.from, t.to)}`)

test('LW-01 the words of a line, with their offsets', () => {
  assert.deepEqual(lexLine('% a comment'), [{ from: 0, to: 11, cls: 'comment' }])
  assert.deepEqual(lexLine('\\refusal REF-01 "No page"'), [{ from: 0, to: 8, cls: 'keyword' }, { from: 9, to: 15, cls: 'id' }, { from: 16, to: 25, cls: 'title' }])
  assert.deepEqual(read('\\when link.status = Expired'), ['keyword:\\when', 'term:link', 'operator:.', 'term:status', 'operator:=', 'value:Expired'])
  assert.deepEqual(read('count(x) <= 30d'), ['builtin:count', 'operator:(', 'term:x', 'operator:)', 'operator:<=', 'literal:30d'])
  assert.deepEqual(read('50% 0.50 10min 12'), ['literal:50%', 'literal:0.50', 'literal:10min', 'literal:12'])
  assert.deepEqual(read('\\forall2'), ['keyword:\\forall', 'literal:2'])
  assert.deepEqual(read('link.grace_ends'), ['term:link', 'operator:.', 'term:grace_ends'])
  assert.deepEqual(read('INV-12 DontAsk INV- Inv-1'), ['id:INV-12', 'value:DontAsk', 'value:INV', 'operator:-', 'value:Inv', 'operator:-', 'literal:1'])
  assert.deepEqual(read('  a != b'), ['term:a', 'operator:!=', 'term:b'])
  assert.deepEqual(lexLine(''), [])
})

test('LW-02 what the compiler does not know is never coloured as a keyword', () => {
  for (const w of ['\\whenever', '\\When', '\\']) assert.deepEqual(read(w), [`invalid:${w}`])
  assert.deepEqual(read('\\ when'), ['invalid:\\', 'term:when'])
  assert.deepEqual(read('\\123'), ['invalid:\\', 'literal:123'])
  assert.deepEqual(read('\\expires_in2'), ['keyword:\\expires_in', 'literal:2'])
  assert.deepEqual(read('a % b'), ['term:a', 'invalid:%', 'term:b'])
  assert.deepEqual(read(' % b'), ['invalid:%', 'term:b'], 'a comment starts at the first character')
  for (const c of ['@', '#', ';', '!', '😀']) assert.deepEqual(read(c), [`invalid:${c}`])
  assert.deepEqual(read('5xyz'), ['invalid:5xyz'])
  assert.deepEqual(read('5ms 5s 5min 5h 5d'), ['literal:5ms', 'literal:5s', 'literal:5min', 'literal:5h', 'literal:5d'])
  assert.deepEqual(read('first length empty other'), ['builtin:first', 'builtin:length', 'builtin:empty', 'term:other'])
  assert.deepEqual(read('a "bc d'), ['term:a', 'invalid:"bc d'], 'an unclosed title runs to the end')
})

/** The words of `KEYWORDS` in a `lex.rs` text; throws when the list cannot be read. */
function keywordsOf(rust: string): string[] {
  const m = /const KEYWORDS: \[\(&str, Kw\); (\d+)\] = \[([\s\S]*?)\n\];/.exec(rust)
  const words = m ? [...m[2].matchAll(/\("([a-z_]+)", Kw::\w+\)/g)].map((x) => x[1]) : []
  if (!m || words.length !== Number(m[1])) throw new Error('the keyword list of the compiler could not be read')
  return words
}
/** Differences between the page and the compiler, by name. */
const drift = (page: readonly string[], rust: string): string[] => {
  const c = keywordsOf(rust)
  return [...c.filter((w) => !page.includes(w)).map((w) => `missing here: ${w}`), ...page.filter((w) => !c.includes(w)).map((w) => `extra here: ${w}`)]
}

test('LW-03 the keywords are the compiler\'s, both ways', () => {
  const lex = repo('crates/ctdd/src/lex.rs')
  assert.deepEqual(drift(KEYWORDS, lex), [])
  assert.equal(KEYWORDS.length, 45)
  assert.equal(new Set(KEYWORDS).size, 45)
  assert.deepEqual(drift(KEYWORDS, lex.replace('Kw); 45]', 'Kw); 46]').replace('("domain", Kw::Domain),', '("domain", Kw::Domain),\n    ("until", Kw::Until),')), ['missing here: until'])
  assert.deepEqual(drift(KEYWORDS, lex.replace('Kw); 45]', 'Kw); 44]').replace('    ("domain", Kw::Domain),\n', '')), ['extra here: domain'])
  assert.throws(() => keywordsOf(lex.replace('    ("domain", Kw::Domain),\n', '')), /could not be read/)
  assert.throws(() => keywordsOf('fn main() {}'), /could not be read/)
})

test('LW-100 what starts a rule is what the compiler says, the seven of them', () => {
  const m = /fn is_primitive[\s\S]*?matches!\(\s*k,\s*([\w\s|]+?)\s*\)/.exec(repo('crates/ctdd/src/parse.rs'))
  assert.deepEqual([...RULES].sort(), m![1].split('|').map((x) => x.trim().toLowerCase()).sort())
  assert.equal(RULES.length, 7)
  for (const w of RULES) assert.deepEqual(rulesOf([`\\${w} XX-01 "t"`]).map((r) => r.id), ['XX-01'], w)
  assert.deepEqual(rulesOf(linesOf(repo('crates/ctdd/tests/laws/pricing.law'))).filter((r) => r.id === 'DEG-01').map((r) => r.title), ['Stock service down'])
})

test('LW-04 hostile lines are read in bounded time, each character once', () => {
  const lines = ['a'.repeat(100_000), '"'.repeat(100_000), '\\'.repeat(100_000), '1.'.repeat(50_000), '😀'.repeat(50_000), 'a\u0000b', 'a \u202e b \u2066', 'x \ud800 y', '\\refusal REF-01 "a 😀 b"\r']
  for (const l of lines) {
    const t0 = performance.now()
    const ts = lexLine(l)
    assert.ok(performance.now() - t0 < 200, `${l.slice(0, 12)}… took ${performance.now() - t0} ms`)
    let at = 0
    for (const t of ts) {
      assert.ok(t.from >= at && t.to > t.from, 'in order, no overlap')
      assert.equal(l.slice(at, t.from).trim(), '', 'only spaces are left out')
      at = t.to
    }
    assert.equal(l.slice(at).trim(), '')
  }
  assert.deepEqual(read('\\refusal REF-01 "a 😀 b"').at(-1), 'title:"a 😀 b"')
})

test('LW-04 control and direction characters are written out', () => {
  assert.equal(shown('a\u202eb\u2066c\u0000\u200f'), 'a⟨U+202E⟩b⟨U+2066⟩c⟨U+0000⟩⟨U+200F⟩')
  for (const c of ['\u061c', '\u200b', '\u200e', '\u202a', '\u2069', '\ufeff', '\u0085', '\u007f']) assert.match(shown(c), /^⟨U\+[0-9A-F]{4}⟩$/)
  assert.equal(shown('\ta é 😀 <b>'), '\ta é 😀 <b>')
})

test('a line cut for display gives back the line', () => {
  assert.deepEqual(segments(' \\when  a'), [{ text: ' ', cls: null }, { text: '\\when', cls: 'keyword' }, { text: '  ', cls: null }, { text: 'a', cls: 'term' }])
  for (const l of repo('laws/agents.law').split('\n')) assert.equal(segments(l).map((s) => s.text).join(''), l)
  assert.equal(segments('"\u202e"')[0].text, '"⟨U+202E⟩"')
})

test('lines are counted as the compiler counts them', () => {
  assert.deepEqual(linesOf(''), [])
  assert.deepEqual(linesOf('a'), ['a'])
  assert.deepEqual(linesOf('a\n'), ['a'])
  assert.deepEqual(linesOf('a\r\n\nb\n\n'), ['a', '', 'b', ''])
})

test('LW-100 the rules of a law, without the comment that introduces the next one', () => {
  const rs = rulesOf(linesOf(repo('laws/agents.law')))
  assert.deepEqual(rs.map((r) => [r.id, r.start, r.end]), [['INV-01', 6, 8], ['INV-02', 10, 12], ['INV-03', 14, 16], ['REF-01', 18, 20], ['REF-02', 22, 24], ['REF-03', 27, 29]])
  assert.equal(rs[3].title, 'No launch for a role without a card')
  assert.deepEqual(rulesOf(linesOf(repo('laws/cycle.law'))).map((r) => r.id), ['TR-04', 'TR-05'])
  assert.deepEqual(rulesOf(['% \\refusal REF-01 "a comment"', '\\domain x', '\\when REF-02']), [])
  assert.deepEqual(rulesOf(['\\refusal Expired "a value is not an id"']), [])
  assert.deepEqual(rulesOf(['\ufeff@\\refusal REF-01 "after characters the compiler skips"']).map((r) => r.id), ['REF-01'])
  assert.deepEqual(rulesOf([]), [])
})

test('LW-100 an id used twice is flagged on both, a rule without a title has none', () => {
  const rs = rulesOf(['\\refusal REF-01 "a"', '\\invariant INV-01', '\\refusal REF-01 "b"', '', ''])
  assert.deepEqual(rs, [{ id: 'REF-01', title: 'a', start: 1, end: 1, twice: true }, { id: 'INV-01', title: '', start: 2, end: 2, twice: false }, { id: 'REF-01', title: 'b', start: 3, end: 3, twice: true }])
})
