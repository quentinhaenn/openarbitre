// Pure logic of the agent panel: target, reference line, message, thread, launch call to action (ST-177).
import type { Obj, Result } from './api.ts'
import type { Session } from './model.ts'
import type { Orchestrator, ThreadRow } from './orchestrator.ts'
import type { Selection } from './selection.ts'

export const MAX_TEXT = 1000
export const THREAD_CAP = 200

export type Target =
  | { kind: 'my-agent'; label: string; thread: string; session?: string }
  | { kind: 'orchestrator'; label: string; thread: string; session?: string }
  | { kind: 'story'; label: string; story: string; session: string }
  | { kind: 'story-discuss'; label: string; story: string; thread: string; session?: string; launch: true }

export const resolveTarget = (_a: { project: string | null; story: { id: string; project: string } | null }, _orchs: Map<string, Orchestrator>, _sessions: Session[]): Target => {
  throw new Error('todo')
}
export const referenceLine = (_page: string, _sel: Selection): string => {
  throw new Error('todo')
}
export const composeMessage = (_ref: string, _text: string): { ok: true; text: string } | { ok: false; reason: 'empty' | 'too_long'; over?: number } => {
  throw new Error('todo')
}
export const mergeThread = (..._lists: ThreadRow[][]): ThreadRow[] => {
  throw new Error('todo')
}
export type Launch = { state: 'idle' | 'launched' | 'blocked' | 'failed'; text: string }
export const launchState = (_r: Result | null): Launch => {
  throw new Error('todo')
}
export const launchInput = (_story: string, _repo: string, _role: string): Obj => {
  throw new Error('todo')
}
