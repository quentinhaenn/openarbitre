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
