// Pure mappers from API data to what the screens show; no DOM, tested by model.test.ts.
import { num, str, strings, type Obj } from './api.ts'

export type Item = { id: string; title: string; type: string; position: number; priority: string; urgent: boolean; overdue: boolean; due?: string; minutes: number; proposed: boolean; creator: string }

export const toItem = (o: Obj): Item | null => {
  const id = str(o, 'id')
  const title = str(o, 'title')
  const position = num(o, 'position')
  if (!id || !title || position === undefined) return null
  return { id, title, type: str(o, 'type') ?? '', position, priority: str(o, 'priority') ?? 'normal', urgent: o.urgent === true, overdue: o.overdue === true, due: str(o, 'due'), minutes: num(o, 'duration') ?? 0, proposed: str(o, 'duration_origin') === 'proposed', creator: str(o, 'creator') ?? '' }
}

/** Minutes as "1 h 05". */
export const hm = (m: number) => `${Math.floor(m / 60)} h${m % 60 ? ` ${String(m % 60).padStart(2, '0')}` : ''}`

export type Session = { id: string; role: string; state: string; tool: string; chantier: string; branch: string; copy: string; alert: string; watched: string[] }

export const toSession = (o: Obj): Session | null => {
  const id = str(o, 'id')
  return id ? { id, role: str(o, 'role') ?? '', state: str(o, 'state') ?? 'unknown', tool: str(o, 'tool') ?? '', chantier: str(o, 'chantier') ?? '', branch: str(o, 'branch') ?? '', copy: str(o, 'copy') ?? '', alert: str(o, 'alert') ?? '', watched: strings(o, 'watched') } : null
}

// The states the server reports (agents session.rs); "waiting for your answer" and "silent" are not server states yet.
export const STATE: Record<string, { label: string; dot: string }> = {
  active: { label: 'Working', dot: 'bg-emerald-600' },
  waiting_permission: { label: 'Waiting for your permission', dot: 'bg-amber-600' },
  inactive: { label: 'Idle', dot: 'bg-zinc-500' },
  stopped: { label: 'Stopped', dot: 'bg-sky-600' },
  not_found: { label: 'Not found', dot: 'bg-rose-600' },
  unknown: { label: 'Unknown: no recent report', dot: 'bg-rose-600' },
}
