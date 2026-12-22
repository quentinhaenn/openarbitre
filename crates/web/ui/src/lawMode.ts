// The words of a `.law` file (ST-205 LW-01 to LW-04, LW-100): colouring and rule blocks only. The compiler decides; its lexer is crates/ctdd/src/lex.rs.
export type Cls = 'comment' | 'keyword' | 'invalid' | 'title' | 'id' | 'value' | 'builtin' | 'term' | 'literal' | 'operator'
export type Token = { from: number; to: number; cls: Cls }
/** A rule of the text; lines are 1-based and inclusive. */
export type Rule = { id: string; title: string; start: number; end: number; twice: boolean }

/** The compiler's keywords, without the backslash (kept equal by lawMode.test.ts). */
export const KEYWORDS: readonly string[] = [
  'domain', 'rigor', 'bound', 'invariant', 'refusal', 'policy', 'transition', 'temporal', 'property', 'degraded',
  'forall', 'exists', 'unique', 'except', 'unless', 'given', 'when', 'initial', 'and', 'or', 'not', 'implies', 'in', 'precedes',
  'only', 'may', 'forbid', 'from', 'within', 'expires_in', 'after', 'cooldown', 'at', 'allow', 'was', 'becomes', 'changes',
  'created', 'then', 'ensure', 'reject', 'with', 'unavailable', 'times_out', 'full',
]
// ponytail: units and builtins are copied from lex.rs and not checked against it (a fractional duration is not refused)
const UNITS = ['', '%', 'ms', 's', 'min', 'h', 'd']
const BUILTINS = ['count', 'first', 'length', 'empty']
/** The keywords that start a rule, as `is_primitive` of crates/ctdd/src/parse.rs. */
export const RULES: readonly string[] = ['invariant', 'refusal', 'policy', 'transition', 'temporal', 'property', 'degraded']

/** Tokens of one line, UTF-16 offsets; every non-space character is covered once. */
export const lexLine = (line: string): Token[] => {
  if (line.startsWith('%')) return [{ from: 0, to: line.length, cls: 'comment' }]
  const out: Token[] = []
  let i = 0
  const eat = (re: RegExp): string | undefined => {
    re.lastIndex = i
    const s = re.exec(line)?.[0]
    if (s !== undefined) i += s.length
    return s
  }
  while (i < line.length) {
    if (eat(/\p{White_Space}+/uy)) continue
    const from = i
    let cls: Cls = 'invalid'
    let s: string | undefined
    if ((s = eat(/\\[A-Za-z_]*/y))) {
      if (KEYWORDS.includes(s.slice(1))) cls = 'keyword'
    } else if (line[i] === '"') {
      const end = line.indexOf('"', i + 1)
      if (end >= 0) cls = 'title'
      i = end < 0 ? line.length : end + 1
    } else if (eat(/[0-9]+(\.[0-9]+)?/y)) {
      if (UNITS.includes(eat(/%|[a-z]*/y)!)) cls = 'literal'
    } else if ((s = eat(/[a-z][A-Za-z0-9_]*/y))) {
      cls = BUILTINS.includes(s) ? 'builtin' : 'term'
    } else if ((s = eat(/[A-Z][A-Za-z0-9_]*/y))) {
      cls = /^[A-Z]+$/.test(s) && eat(/-[0-9]+/y) ? 'id' : 'value'
    } else if (eat(/!=|<=|>=|[=<>\-:,.()[\]]/y)) {
      cls = 'operator'
    } else i += String.fromCodePoint(line.codePointAt(i)!).length
    out.push({ from, to: i, cls })
  }
  return out
}

/** The line cut for display: tokens and the spaces between them, in order; `text` is made safe to show. */
export const segments = (line: string): { text: string; cls: Cls | null }[] => {
  const out: { text: string; cls: Cls | null }[] = []
  let at = 0
  const cut = (to: number, cls: Cls | null) => {
    if (to > at) out.push({ text: shown(line.slice(at, to)), cls })
    at = to
  }
  for (const t of lexLine(line)) {
    cut(t.from, null)
    cut(t.to, t.cls)
  }
  cut(line.length, null)
  return out
}

/** Control and direction characters written out, as `⟨U+202E⟩`; tabs stay. */
export const shown = (s: string): string =>
  s.replace(/[\p{Cc}\p{Cf}]/gu, (c) => (c === '\t' ? c : `⟨U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}⟩`))

/** Lines of a law as the compiler counts them: no line after a final newline, no trailing `\r`. */
export const linesOf = (law: string): string[] => {
  const ls = law.split('\n')
  if (ls.at(-1) === '') ls.pop()
  return ls.map((l) => l.replace(/\r$/, ''))
}

export const rulesOf = (lines: string[]): Rule[] => {
  const heads = lines.flatMap((l, i) => {
    const [kw, id, title] = lexLine(l).filter((t) => t.cls !== 'invalid') // the compiler skips a bad character
    const text = (t: Token) => l.slice(t.from, t.to)
    if (kw?.cls !== 'keyword' || !RULES.includes(text(kw).slice(1)) || id?.cls !== 'id') return []
    return [{ id: text(id), title: title?.cls === 'title' ? text(title).slice(1, -1) : '', start: i + 1 }]
  })
  return heads.map((h, n) => {
    let end = (heads[n + 1]?.start ?? lines.length + 1) - 1
    while (end > h.start && lexLine(lines[end - 1]).every((t) => t.cls === 'comment')) end--
    return { ...h, end, twice: heads.filter((o) => o.id === h.id).length > 1 }
  })
}
