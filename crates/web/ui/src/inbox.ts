// Read model of the friction inbox (`inbox.*`): what the server lists, and the context a capture carries.
import { list, num, str, type Obj } from './api.ts'
import type { Route } from './route.ts'

export const NEEDS = ['inbox.list', 'inbox.add', 'inbox.triage']
export const TRIAGE = [
  { to: 'story', label: 'To a story' },
  { to: 'backlog', label: 'To the backlog' },
  { to: 'drop', label: 'Drop' },
] as const

export const KINDS = ['friction', 'need'] as const
export type Kind = (typeof KINDS)[number]

export type Friction = { id: string; text: string; at: number; status: string; kind: Kind; project?: string; screen?: string; ref?: string; screenshot?: string }

export const toFrictions = (d: Obj): Friction[] =>
  list(d, 'frictions').flatMap((o) => {
    const id = str(o, 'id')
    const text = str(o, 'text')
    return id && text ? [{ id, text, at: num(o, 'at') ?? 0, status: str(o, 'status') ?? 'new', kind: str(o, 'kind') === 'need' ? 'need' : 'friction', project: str(o, 'project'), screen: str(o, 'screen'), ref: str(o, 'ref'), screenshot: str(o, 'screenshot') }] : []
  })

/** The F key opens the capture, unless the pilot is typing in a field. */
export const isCaptureKey = (e: { key: string; target: unknown; ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean }) => {
  const t = e.target as { tagName?: string; isContentEditable?: boolean } | null
  const typing = !!t && (t.isContentEditable === true || ['INPUT', 'TEXTAREA', 'SELECT'].includes(t.tagName ?? ''))
  return e.key.toLowerCase() === 'f' && !typing && !e.ctrlKey && !e.metaKey && !e.altKey
}

/** Where the pilot is when they note a friction: the screen, its project, the request open. */
export const contextOf = (r: Route): Obj => ({ screen: r.page, ...(r.project ? { project: r.project } : {}), ...(r.g ? { ref: r.g } : {}) })

/** Hand a friction to an agent (ST-67): the server checks the same limits again. */
export const DRAFT = 'agents.story.draft'
export const TEXT_MAX = 1000
const CLOSING = '-----END FRICTION-----'

/** What the agent would get: control characters removed, ends trimmed (as the server does). */
export const cleanText = (raw: string): string => raw.replace(/\p{Cc}/gu, '').trim()

export type Draft = { ok: true; text: string; repo: string } | { ok: false; why: string }

/** The request to send, or the reason it cannot go. */
export function checkDraft(raw: string, repo: string): Draft {
  const text = cleanText(raw)
  if (!text) return { ok: false, why: 'Write the friction first.' }
  if ([...text].length > TEXT_MAX) return { ok: false, why: `At most ${TEXT_MAX} characters.` }
  if (text.toLowerCase().includes(CLOSING.toLowerCase())) return { ok: false, why: `The text holds the closing marker ${CLOSING}: reword it.` }
  if (!repo.trim()) return { ok: false, why: 'Choose a repository.' }
  return { ok: true, text, repo: repo.trim() }
}

/** Absolute repository paths of the declared projects, the friction's project first (A-1). */
export const reposOf = (project: string | undefined, projects: { name: string; repos: string[] }[]): string[] =>
  [...new Set([...projects].sort((a, b) => Number(b.name === project) - Number(a.name === project)).flatMap((p) => p.repos.filter((r) => r.startsWith('/'))))]