// Sync of the planned blocks to Google Calendar: pure mappers, no DOM (ST-15b). Tested by calendarSync.test.ts.
import { list, num, str, type Obj } from './api.ts'

/** Actions behind the button: the preview, then the pilot-only apply. */
export const SYNC_NEEDS = { preview: ['plan.blocks.preview'], apply: ['plan.blocks.preview', 'plan.blocks.apply'] } as const satisfies Record<string, string[]>

/** The window of the button: today only. */
export const SYNC_INPUT = { span: 1 } as const

export type SyncOp = { op: string; key: string; title: string; start: string; end: string; environment: string; kind: string; result: string }
export type Counts = { create: number; update: number; delete: number; applied: number; skipped: number; unresolved: number }
export type Sync = { counts: Counts; ops: SyncOp[]; unresolved: { key: string; reason: string }[]; stopped: string; written: boolean }

/** `plan.blocks.preview` or `.apply`; null when the answer is not one. */
export function toSync(o: Obj): Sync | null {
  const c = o.counts as Obj | undefined
  if (!c) return null
  const n = (k: string) => num(c, k) ?? 0
  const ops = list(o, 'operations').flatMap((x): SyncOp[] => {
    const f = (k: string) => str(x, k) ?? ''
    return f('op') ? [{ op: f('op'), key: f('key'), title: f('title'), start: f('start'), end: f('end'), environment: f('environment'), kind: f('kind'), result: f('result') }] : []
  })
  const unresolved = list(o, 'unresolved').map((u) => ({ key: str(u, 'key') ?? '', reason: str(u, 'reason') ?? '' }))
  return { counts: { create: n('create'), update: n('update'), delete: n('delete'), applied: n('applied'), skipped: n('skipped'), unresolved: n('unresolved') }, ops, unresolved, stopped: str(o, 'stopped') ?? '', written: o.written === true }
}

/** The operations grouped by environment, `employer` first. */
export function byEnvironment(ops: SyncOp[]): { environment: string; ops: SyncOp[] }[] {
  const names = [...new Set(ops.map((o) => o.environment))].sort((a, b) => (a === 'employer' ? -1 : b === 'employer' ? 1 : a.localeCompare(b)))
  return names.map((environment) => ({ environment, ops: ops.filter((o) => o.environment === environment) }))
}

const VERB: Record<string, string> = { create: 'Create', move: 'Move', retitle: 'Rename', delete: 'Delete' }
const KIND_WORD: Record<string, string> = { focusTime: 'focus time', plain: 'busy event' }
const RESULT: Record<string, string> = { written: 'written', skipped: 'skipped: changed on the calendar since the preview', not_tried: 'not tried: the run stopped', planned: '' }
const REASON: Record<string, string> = { unknown_environment: 'its tasks have no project with an environment', mixed_environments: 'its tasks belong to different environments' }

/** One line per operation: what, when, the kind written, the result once applied. */
export function opLine(o: SyncOp): string {
  const hm = (t: string) => t.slice(11, 16)
  const result = RESULT[o.result] ?? o.result
  return `${VERB[o.op] ?? o.op} ${o.title ? `"${o.title}" ` : ''}${hm(o.start)} to ${hm(o.end)}, ${KIND_WORD[o.kind] ?? o.kind}${result ? ` (${result})` : ''}`
}

export const unresolvedLine = (u: { key: string; reason: string }) => `${u.key}: left alone, ${REASON[u.reason] ?? u.reason}.`

/** The counts line of a preview, or of the result after an apply. */
export function countsLine(s: Sync): string {
  const c = s.counts
  if (!s.written) {
    const total = c.create + c.update + c.delete
    return total ? `${total} change${total === 1 ? '' : 's'} to write: ${c.create} to create, ${c.update} to move or rename, ${c.delete} to delete.` : 'The calendar already matches the plan.'
  }
  const stopped = s.stopped ? ` Stopped (${s.stopped}): the rest was not tried.` : ''
  return `${c.applied} written, ${c.skipped} skipped.${stopped}`
}
