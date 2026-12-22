// What Review says about the sources of a decision: their titles, a prepared refusal, what the report does not give (ST-235).
import { spelled } from './renderDecision.ts'
import { reasonError } from './review.ts'

type Ref = { path: string; side: string; range: { start: number; end: number } }

const lines = ({ start, end }: Ref['range'], to: string) => (start === end ? `line ${start}` : `lines ${start}${to}${end}`)

/** `src/main.rs, lines 4 to 9`; the old side says so (R-11). */
export function sourceTitle(e: Ref): string {
  return `${spelled(e.path)}, ${lines(e.range, ' to ')}${e.side === 'old' ? ', before the change' : ''}`
}

/** The reason a refusal opens with when sources could not be read, within the 200 characters of a reason; empty when all were (R-6). */
export function refusalDraft(unreadable: Ref[]): string {
  if (!unreadable.length) return ''
  const head = unreadable.length === 1 ? 'source unreadable: ' : 'sources unreadable: '
  const parts = unreadable.map((e) => `${spelled(e.path).replace(/\p{Cc}/gu, ' ')}, ${lines(e.range, '-')}`)
  const more = (n: number) => (n < parts.length ? `; and ${parts.length - n} more` : '')
  for (let n = parts.length; n > 0; n--) {
    const s = head + parts.slice(0, n).join('; ') + more(n)
    if (!reasonError(s)) return s
  }
  // one path longer than a reason: its end is kept, where the file name and the lines are
  const room = 200 - head.length - more(1).length - 1
  return `${head}\u2026${[...parts[0]].slice(-room).join('')}${more(1)}`
}

/** One line for the parts the report does not give; empty when it gives them all (R-10). */
export function missingLine(d: { before: unknown; after: unknown; reason: unknown }): string {
  const no = [!d.before && 'no earlier text', !d.after && 'no later text', !d.reason && 'no reason'].filter(Boolean)
  if (!no.length) return ''
  return `The report gives ${no.length === 1 ? no[0] : `${no.slice(0, -1).join(', ')} and ${no.at(-1)}`}.`
}
