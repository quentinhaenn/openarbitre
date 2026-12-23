// Markdown as data blocks (ST-173, R-UI-8): plain strings only, never HTML.
export type Block = { t: 'h'; level: number; text: string } | { t: 'p'; text: string } | { t: 'ul'; items: string[] } | { t: 'ol'; items: string[] } | { t: 'code'; text: string }

const FENCE_END = /^\s*`{3,}\s*$/
/** The first lines of a block: what follows its fence, unless a language name. */
const fenced = (opening: string): string[] => {
  const rest = opening.trim().replace(/^`+/, '').trim()
  return !rest || /^[a-z][a-z0-9+#.-]*$/.test(rest) ? [] : [rest]
}

/** Blocks of a markdown text; every text is plain (never HTML). */
export const mdBlocks = (text: string): Block[] => {
  const out: Block[] = []
  let para: string[] = []
  let code: string[] | null = null
  const flush = () => {
    if (para.length) out.push({ t: 'p', text: para.join(' ') })
    para = []
  }
  const item = (t: 'ul' | 'ol', s: string) => {
    flush()
    const last = out[out.length - 1]
    if (last && last.t === t) last.items.push(s)
    else out.push({ t, items: [s] })
  }
  for (const raw of text.split('\n')) {
    if (code) {
      if (FENCE_END.test(raw)) {
        out.push({ t: 'code', text: code.join('\n') })
        code = null
      } else code.push(raw)
      continue
    }
    const line = raw.trimEnd()
    let m: RegExpExecArray | null
    if (/^\s*```/.test(line)) {
      flush()
      code = fenced(line)
    } else if (line.trim() === '') {
      flush()
    } else if ((m = /^(#{1,6})\s+(.*)$/.exec(line))) {
      flush()
      out.push({ t: 'h', level: m[1].length, text: m[2].trim() })
    } else if ((m = /^\s*[-*]\s+(.*)$/.exec(line))) item('ul', m[1])
    else if ((m = /^\s*\d+\.\s+(.*)$/.exec(line))) item('ol', m[1])
    else para.push(line.trim())
  }
  if (code) out.push({ t: 'code', text: code.join('\n') })
  flush()
  return out
}

// ST-204 T-1: document reader (tables, quotes, hr, heading ids, inline spans). Skeleton: stubs only.
export type Align = 'left' | 'center' | 'right' | null
export type DocBlock =
  | Exclude<Block, { t: 'h' }>
  | { t: 'h'; level: number; text: string; id: string }
  | { t: 'table'; align: Align[]; head: string[]; rows: string[][] }
  | { t: 'quote'; text: string }
  | { t: 'hr' }
export type Span =
  | { k: 'text'; text: string }
  | { k: 'code'; text: string }
  | { k: 'strong' | 'em'; spans: Span[] }
  | { k: 'link'; spans: Span[]; href: string; safe: boolean; external: boolean }
  | { k: 'img'; alt: string; src: string }
export type OutlineEntry = { level: number; text: string; id: string }

/** Allowlist: no scheme, `#`, http, https, mailto. */
export const safeHref = (href: string): boolean => {
  const h = href.replace(/[\s\u0000-\u001f]/g, '')
  if (/^[/\\]{2}/.test(h)) return false
  const m = /^([a-z][a-z0-9+.-]*):/i.exec(h)
  return !m || ['http', 'https', 'mailto'].includes(m[1].toLowerCase())
}

const SPANS: [RegExp, (m: RegExpExecArray) => Span][] = [
  [/^`([^`]+)`/, (m) => ({ k: 'code', text: m[1] })],
  [/^!\[([^\]]*)\]\(([^)]*)\)/, (m) => ({ k: 'img', alt: m[1], src: m[2] })],
  [/^\[([^\]]*)\]\(([^)]*)\)/, (m) => ({ k: 'link', spans: mdInline(m[1]), href: m[2], safe: safeHref(m[2]), external: /^https?:/i.test(m[2].trim()) })],
  [/^\*\*(.+?)\*\*/, (m) => ({ k: 'strong', spans: mdInline(m[1]) })],
  [/^\*(?=\S)([^*]+?)\*/, (m) => ({ k: 'em', spans: mdInline(m[1]) })],
]

/** Inline spans of a text; never HTML. */
export const mdInline = (text: string): Span[] => {
  const out: Span[] = []
  let buf = ''
  for (let i = 0; i < text.length; ) {
    const rest = text.slice(i)
    const hit = SPANS.map(([re, f]) => [re.exec(rest), f] as const).find(([m]) => m)
    if (!hit) buf += text[i++]
    else {
      if (buf) out.push({ k: 'text', text: buf })
      buf = ''
      out.push(hit[1](hit[0]!))
      i += hit[0]![0].length
    }
  }
  if (buf) out.push({ k: 'text', text: buf })
  return out
}

/** GitHub-style anchor of a plain heading text. */
export const slug = (text: string): string => text.toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, '').replace(/ /g, '-')

const plain = (spans: Span[]): string => spans.map((s) => (s.k === 'text' || s.k === 'code' ? s.text : s.k === 'img' ? s.alt : plain(s.spans))).join('')
const cells = (line: string): string[] =>
  line.trim().replace(/^\|/, '').replace(/(?<!\\)\|$/, '').split(/(?<!\\)\|/).map((c) => c.replace(/\\\|/g, '|').trim())
const SEP = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/

/** Blocks of a document, with tables, quotes, hr and heading ids. */
export const mdDoc = (text: string): DocBlock[] => {
  // ponytail: line loop copied from mdBlocks while Story.tsx uses it; removed in T-6 with mdBlocks.
  const out: DocBlock[] = []
  const seen = new Map<string, number>()
  let buf: string[] = []
  let kind: 'p' | 'quote' = 'p'
  let code: string[] | null = null
  const flush = () => {
    if (buf.length) out.push({ t: kind, text: buf.join(' ') })
    buf = []
    kind = 'p'
  }
  const text_ = (k: 'p' | 'quote', s: string) => {
    if (kind !== k) flush()
    kind = k
    buf.push(s)
  }
  const item = (t: 'ul' | 'ol', s: string) => {
    flush()
    const last = out[out.length - 1]
    if (last && last.t === t) last.items.push(s)
    else out.push({ t, items: [s] })
  }
  const lines = text.split('\n')
  for (let i = 0; i < lines.length; i++) {
    const raw = lines[i]
    if (code) {
      if (FENCE_END.test(raw)) {
        out.push({ t: 'code', text: code.join('\n') })
        code = null
      } else code.push(raw)
      continue
    }
    const line = raw.trimEnd()
    let m: RegExpExecArray | null
    if (/^\s*```/.test(line)) {
      flush()
      code = fenced(line)
    } else if (line.trim() === '') flush()
    else if (line.includes('|') && lines[i + 1]?.includes('|') && SEP.test(lines[i + 1])) {
      flush()
      const align = cells(lines[i + 1]).map((c): Align => (c.startsWith(':') ? (c.endsWith(':') ? 'center' : 'left') : c.endsWith(':') ? 'right' : null))
      const rows: string[][] = []
      for (i += 2; i < lines.length && lines[i].trim().startsWith('|'); i++) rows.push(cells(lines[i]))
      i--
      out.push({ t: 'table', align, head: cells(line), rows })
    } else if (/^\s*([-*_])\1{2,}\s*$/.test(line)) {
      flush()
      out.push({ t: 'hr' })
    } else if ((m = /^(#{1,6})\s+(.*)$/.exec(line))) {
      flush()
      const t = m[2].trim()
      const base = slug(plain(mdInline(t)))
      const n = seen.get(base) ?? 0
      seen.set(base, n + 1)
      out.push({ t: 'h', level: m[1].length, text: t, id: n ? `${base}-${n}` : base })
    } else if ((m = /^\s*>\s?(.*)$/.exec(line))) text_('quote', m[1].trim())
    else if ((m = /^\s*[-*]\s+(.*)$/.exec(line))) item('ul', m[1])
    else if ((m = /^\s*\d+\.\s+(.*)$/.exec(line))) item('ol', m[1])
    else text_('p', line.trim())
  }
  if (code) out.push({ t: 'code', text: code.join('\n') })
  flush()
  return out
}

/** Headings of a document, in order. */
export const outline = (blocks: DocBlock[]): OutlineEntry[] => blocks.flatMap((b) => (b.t === 'h' ? [{ level: b.level, text: b.text, id: b.id }] : []))
