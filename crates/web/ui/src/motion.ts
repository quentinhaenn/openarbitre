// Motion catalogue and age words (ST-203 R-22, R-41): seven moments, each with a still equivalent built from its data.
import { ageWords } from './orchestrator.ts'

export type MomentId = 'revision' | 'strike' | 'broken' | 'unblocked' | 'new-ask' | 'agent-active' | 'phase'
export type Moment = { id: MomentId; event: string; motion: string; maxMs: number }
/** Event data of a moment; times are shown as HH:MM, 24 h, on the reader's clock. */
export type StillData = { ageSecs?: number; rev?: string; at?: Date; by?: string; phase?: string; since?: Date }

export const MOMENTS: readonly Moment[] = [
  { id: 'revision', event: 'new revision of a decision or rule', motion: 'quench', maxMs: 600 },
  { id: 'strike', event: 'verification finished, pass', motion: 'hallmark-strike', maxMs: 400 },
  { id: 'broken', event: 'verification finished, fail', motion: 'none', maxMs: 0 },
  { id: 'unblocked', event: 'dependency unblocked', motion: 'line-draw', maxMs: 400 },
  { id: 'new-ask', event: 'new ask in Yours', motion: 'row-slide', maxMs: 400 },
  { id: 'agent-active', event: 'agent active', motion: 'none', maxMs: 0 },
  { id: 'phase', event: 'phase changed', motion: 'phase-fade', maxMs: 400 },
]

/** `ageWords(secs) ?? 'just now'`, reusing orchestrator.ts. */
export function age(secs: number): string {
  return ageWords(secs) ?? 'just now'
}

const hhmm = (d: Date) => `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`
const short = (rev: string) => (rev.length > 4 ? `${rev.slice(0, 4)}…` : rev)

/** The still equivalent of a moment, or undefined when the id is unknown or the data is missing. */
export function stillOf(id: string, d: StillData): string | undefined {
  if (!MOMENTS.some((m) => m.id === id)) return undefined
  switch (id as MomentId) {
    case 'revision': return d.ageSecs === undefined ? undefined : `new · ${age(d.ageSecs)}`
    case 'strike': return d.rev && d.at ? `verified ${hhmm(d.at)} at ${short(d.rev)}` : undefined
    case 'broken': return d.rev && d.at ? `failed ${hhmm(d.at)} at ${short(d.rev)}` : undefined
    case 'unblocked': return d.by && d.at ? `unblocked by ${d.by} (${hhmm(d.at)})` : undefined
    case 'new-ask': return d.ageSecs !== undefined && d.ageSecs < 600 ? 'new' : undefined
    case 'agent-active': return d.ageSecs === undefined ? undefined : `working · last event ${age(d.ageSecs)}`
    case 'phase': return d.phase && d.since ? `Phase: ${d.phase} · since ${hhmm(d.since)}` : undefined
  }
}
