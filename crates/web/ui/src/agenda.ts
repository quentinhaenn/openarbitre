import { byEnvironment, type Sync, type SyncOp } from './calendarSync.ts'
import { blockInput, type Block, type WeekDay } from './week.ts'
import { hm, type Item } from './model.ts'
import { inScope, type Scope } from './scope.ts'

/** `plan.day` input: one environment's capacity when the scope narrows to it. */
export const dayInput = (scope: Scope): { environment?: string } => (scope.env === 'all' ? {} : { environment: scope.env })

/** Timeline window in minutes of the day. */
const START = 480
const END = 1200

/** Top and height of a slot in the 08:00-20:00 window, clipped; null when outside it. */
export function slot(from: number, to: number, hourPx: number): { top: number; height: number } | null {
  if (to <= START || from >= END) return null
  const a = Math.max(from, START)
  const b = Math.min(to, END)
  return { top: ((a - START) / 60) * hourPx, height: ((b - a) / 60) * hourPx }
}

/** Offset of the now line; null outside the window. */
export const nowTop = (now: number, hourPx: number): number | null => (now < START || now > END ? null : ((now - START) / 60) * hourPx)

/** A capacity as "net/base", flagged when overridden for the day; a day with none at all (weekend) reads "day off". */
export const capacityText = (c: { minutes: number; base: number; overridden: boolean }) => ({ text: c.minutes === 0 && c.base === 0 ? 'day off' : `${hm(c.minutes)}/${hm(c.base)}`, overridden: c.overridden })

/** The header's load line: "day off" when the day has no capacity, as the per-environment rows say. */
export const loadText = (load: number, capacity: number): string => (capacity === 0 ? (load === 0 ? 'day off' : `${hm(load)}, day off`) : `${hm(load)} of ${hm(capacity)}`)

/** A day's load against the summed capacities of the environments in scope. */
export function weekDayLoad(day: Pick<WeekDay, 'closed' | 'load'>, caps: number[]): { text: string; over: boolean } {
  if (day.closed) return { text: 'Closed', over: false }
  const sum = caps.reduce((a, b) => a + b, 0)
  return { text: `${hm(day.load)} of ${hm(sum)}`, over: day.load > sum }
}

/** The sync drawer for a scope: operations and unresolved keys of its environment, with the no-slot line. */
export function syncView(sync: Sync, env: Scope['env']): { groups: { environment: string; ops: SyncOp[] }[]; noSlot: string | null } {
  const ops = sync.ops.filter((o) => env === 'all' || o.environment === env)
  const keys = sync.unresolved.map((u) => u.key).filter((k) => env === 'all' || k.endsWith(`/${env}`))
  const noSlot = keys.length ? `No slot found for ${keys.length} ${keys.length === 1 ? 'item' : 'items'}: ${keys.join(', ')}.` : null
  return { groups: byEnvironment(ops), noSlot }
}

/** Recurring blocks of the scope's environment. */
export const blocksInScope = (blocks: Block[], env: Scope['env']): Block[] => blocks.filter((b) => env === 'all' || b.environment === env)

/** `plan.block.set` input with its environment; null while the form is not fillable. */
export const blockSetInput = (name: string, minutes: string, days: string, environment: string) => {
  const r = blockInput(name, minutes, days)
  return r && { ...r, environment }
}

/** The projects of the scope. */
export const projectsInScope = <P extends { name: string; environment: string }>(projects: P[], scope: Scope): P[] =>
  projects.filter((p) => inScope(scope, { env: p.environment, project: p.name }))

/** The project a new task goes to: the scope's, else the only project of its environment, else none. */
export const addDefaultProject = (scope: Scope, projects: { name: string; environment: string }[]): string => {
  if (scope.project !== null) return scope.project
  const inEnv = projectsInScope(projects, { env: scope.env, project: null })
  return inEnv.length === 1 ? inEnv[0].name : ''
}

/** The tasks in scope; a task with no known project stays unless a project is picked. */
export const itemsInScope = (items: Item[], ofItem: Map<string, { project: string; environment: string }>, scope: Scope): Item[] =>
  items.filter((i) => { const m = ofItem.get(i.id); return inScope(scope, m ? { env: m.environment, project: m.project } : {}) })
