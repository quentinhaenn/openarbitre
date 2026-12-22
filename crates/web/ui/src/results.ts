// The results the pilot asked for (ST-224, `agents.result.*`): read model and words; no DOM, tested by results.test.ts.
import { list, num, str, type Obj, type Result } from './api.ts'
import { locatorOfSel, selOf } from './live.ts'
import { age } from './motion.ts'
import { ageWords } from './orchestrator.ts'
import { href } from './route.ts'

export const RESULTS = 'agents.result.list'
export const CLOSE_RESULT = 'agents.result.close'

export type Awaited = { project: string; key: string; what: string; chantier: string; state: 'awaited' | 'ready'; rev: number; askedBy: string; askedAt: number; result: string; where: string; decision: string; readyAt: number; readyBy: string }

/** The served rows, in their order; a row without project, key or a known state is dropped. */
export const toResults = (d: Obj): Awaited[] => list(d, 'results').flatMap((o) => {
  const text = (k: string) => str(o, k) ?? ''
  const state = text('state')
  if (!text('project') || !text('key') || (state !== 'awaited' && state !== 'ready')) return []
  return [{ project: text('project'), key: text('key'), what: text('what'), chantier: text('chantier'), state, rev: num(o, 'rev') ?? 0, askedBy: text('asked_by'), askedAt: num(o, 'asked_at') ?? 0, result: text('result'), where: text('where'), decision: text('decision'), readyAt: num(o, 'ready_at') ?? 0, readyBy: text('ready_by') }]
})
export const closeResultInput = (r: Pick<Awaited, 'project' | 'key' | 'rev'>): Obj => ({ project: r.project, key: r.key, rev: r.rev })
/** "you", "session s-1", or "a local command, not verified". */
export const byWords = (by: string): string =>
  by === 'pilot' ? 'you' : by === 'local' ? 'a local command, not verified' : by.startsWith('session:') ? `session ${by.slice(8)}` : 'an unknown caller'
/** Where a result is: a link for a pull request or a work item, a path to copy for a file, null for anything else. */
export const placeOf = (where: string): { label: string; href: string } | { path: string } | null => {
  const at = where.indexOf(':')
  const kind = where.slice(0, at)
  const to = where.slice(at + 1)
  if (kind === 'file') return to.startsWith('/') ? { path: to } : null
  if (kind === 'chantier') return to ? { label: `Open Work: ${to}`, href: href({ page: 'agents' }) } : null
  if (kind !== 'review' || !locatorOfSel(selOf(to))) return null
  return { label: `Open pull request #${to.slice(to.indexOf('#') + 1)}`, href: href({ page: 'review', sel: selOf(to) }) }
}
/** "Still awaited 2, oldest 3 h": empty when none. */
export const awaitedLine = (rs: Awaited[], now: number): string => {
  const waiting = rs.filter((r) => r.state === 'awaited')
  if (!waiting.length) return ''
  const old = ageWords((now - Math.min(...waiting.map((r) => r.askedAt))) / 1000)
  return `Still awaited ${waiting.length}, ${old ? `oldest ${old.replace(/ ago$/, '')}` : `asked ${age(0)}`}`
}
/** What the live region says of the ready results not in `known`, and the marks to keep; a corrected one is said as such, its revision makes each text new. */
export const announceNew = (rs: Awaited[], known: Set<string> | null): { text: string; known: Set<string> } => {
  const mark = (r: Awaited) => JSON.stringify([r.project, r.key, r.rev])
  const ready = rs.filter((r) => r.state === 'ready')
  const fresh = known ? ready.filter((r) => !known.has(mark(r))) : []
  const one = fresh[0]
  const text = fresh.length > 1 ? `${fresh.length} results ready` : !one ? '' : one.rev > 1 ? `Result corrected, version ${one.rev}: ${one.what}` : `Result ready: ${one.what}`
  return { text, known: new Set([...(known ?? []), ...ready.map(mark)]) }
}
export type Served = { real: boolean; rows: Awaited[] | null; note: string }
/** Whether no result waits to be read: false while the list is unread, or not whole. */
export const quiet = ({ real, rows, note }: Served): boolean => !real || (!!rows && !note && !rows.some((r) => r.state === 'ready'))
/** What the last read of the list could not give; empty when it gave all. `kept`: an older answer is on screen. */
export const unreadNote = (last: Result | null, kept: boolean): string => {
  if (!last) return ''
  if (!last.ok) return kept ? 'Not read again: this list may be out of date.' : 'Not read: the results you asked for. One may be ready.'
  const bad = list(last.data, 'unreadable').map((o) => `${str(o, 'record')} (${str(o, 'project') || 'unknown project'})`)
  return bad.length ? `Cannot be read: ${bad.join(', ')}.` : ''
}
const CLOSE_REFUSALS: Record<string, string> = { rev_stale: 'A newer result arrived. Read it, then close it.', result_unknown: 'This result is no longer listed.' }
/** What the page says after a close: the refusals in words, a moved result asks to read again. */
export const closedLine = (r: Result): { ok: boolean; text: string } =>
  r.ok ? { ok: true, text: 'Removed from the list.' } : { ok: false, text: Object.hasOwn(CLOSE_REFUSALS, r.id) ? CLOSE_REFUSALS[r.id] : r.message }
