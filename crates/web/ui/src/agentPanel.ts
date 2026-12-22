// Pure logic of the agent panel: target, reference line, message, thread, launch call to action (ST-177).
import type { Obj, Result } from './api.ts'
import type { ROLES } from './agentSettings.ts'
import type { Session } from './model.ts'
import { MY_AGENT, type Orchestrator, type ThreadRow } from './orchestrator.ts'
import { NOTHING_SENT } from './progress.ts'
import type { Selection } from './selection.ts'

export const MAX_TEXT = 1000
export const THREAD_CAP = 200

export type Target =
  | { kind: 'my-agent'; label: string; thread: string; session?: string }
  | { kind: 'orchestrator'; label: string; thread: string; session?: string }
  | { kind: 'story'; label: string; story: string; session: string }
  | { kind: 'story-discuss'; label: string; story: string; thread: string; session?: string; launch: true }

const isLive = (s: Session) => s.state !== 'stopped' && s.state !== 'not_found'

export const resolveTarget = (a: { project: string | null; story: { id: string; project: string } | null }, orchs: Map<string, Orchestrator>, sessions: Session[]): Target => {
  if (a.story) {
    const id = a.story.id
    const live = sessions.find((s) => s.chantier.toLowerCase() === id.toLowerCase() && isLive(s) && !s.orchestrates)
    if (live) return { kind: 'story', label: `Story ${id}`, story: id, session: live.id }
    return { kind: 'story-discuss', label: `Story ${id} (no session)`, story: id, thread: a.story.project, session: orchs.get(a.story.project)?.session, launch: true }
  }
  if (a.project) return { kind: 'orchestrator', label: `${a.project} orchestrator`, thread: a.project, session: orchs.get(a.project)?.session }
  return { kind: 'my-agent', label: 'My agent', thread: MY_AGENT, session: orchs.get(MY_AGENT)?.session }
}

export const referenceLine = (page: string, sel: Selection): string => {
  const parts = [page]
  if (page === 'knowledge' && sel.node) parts.push(`node=${sel.node}`)
  if (page === 'review' && sel.pr) parts.push(`pr=${sel.pr.locator}`, ...(sel.pr.head ? [`head=${sel.pr.head}`] : []), ...(sel.pr.decision ? [`decision=${sel.pr.decision}`] : []))
  if (page === 'roadmap' && sel.story) parts.push(`story=${sel.story.id}`, ...(sel.story.phase ? [`phase=${sel.story.phase}`] : []))
  return `[ref: ${parts.join(' ')}]`
}

export const composeMessage = (ref: string, text: string): { ok: true; text: string } | { ok: false; reason: 'empty' | 'too_long'; over?: number } => {
  const body = text.trim()
  if (!body) return { ok: false, reason: 'empty' }
  const full = `${ref}\n${body}`
  const over = Array.from(full).length - MAX_TEXT
  return over > 0 ? { ok: false, reason: 'too_long', over } : { ok: true, text: full }
}

/** Oldest first by time then id, one row per id, the last THREAD_CAP kept. */
export const mergeThread = (...lists: ThreadRow[][]): ThreadRow[] => {
  const byId = new Map<string, ThreadRow>()
  for (const r of lists.flat()) if (!byId.has(r.id)) byId.set(r.id, r)
  return [...byId.values()].sort((x, y) => x.at - y.at || (x.id < y.id ? -1 : x.id > y.id ? 1 : 0)).slice(-THREAD_CAP)
}

export type Launch = { state: 'idle' | 'launched' | 'blocked' | 'failed'; text: string }
export const launchState = (r: Result | null): Launch =>
  r === null ? { state: 'idle', text: NOTHING_SENT }
    : r.ok ? { state: 'launched', text: 'Launched.' }
    : { state: r.id === 'story_blocked' ? 'blocked' : 'failed', text: r.message }

export const launchInput = (story: string, repo: string, role: string): Obj => ({ chantier: story.toLowerCase(), repo, role })

/** Role pre-filled in the launch form (one of ROLES). */
export const DEFAULT_ROLE: (typeof ROLES)[number] = 'codeur'
