// Markdown as data blocks (ST-173, R-UI-8): plain strings only, never HTML.
export type Block = { t: 'h'; level: number; text: string } | { t: 'p'; text: string } | { t: 'ul'; items: string[] } | { t: 'ol'; items: string[] } | { t: 'code'; text: string }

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
      if (/^\s*```/.test(raw)) {
        out.push({ t: 'code', text: code.join('\n') })
        code = null
      } else code.push(raw)
      continue
    }
    const line = raw.trimEnd()
    let m: RegExpExecArray | null
    if (/^\s*```/.test(line)) {
      flush()
      code = []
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

const todo = (): never => {
  throw new Error('todo')
}

/** Blocks of a document, with tables, quotes, hr and heading ids. */
export const mdDoc = (_text: string): DocBlock[] => todo()
/** Inline spans of a text; never HTML. */
export const mdInline = (_text: string): Span[] => todo()
/** GitHub-style anchor of a plain heading text. */
export const slug = (_text: string): string => todo()
/** Headings of a document, in order. */
export const outline = (_blocks: DocBlock[]): OutlineEntry[] => todo()
/** Allowlist: no scheme, `#`, http, https, mailto. */
export const safeHref = (_href: string): boolean => todo()
