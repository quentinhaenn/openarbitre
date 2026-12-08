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

type KeyEvent = { key: string; target: unknown; ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean }
type Target = { tagName?: string; isContentEditable?: boolean } | null
const plain = (e: KeyEvent) => !e.ctrlKey && !e.metaKey && !e.altKey
const typingIn = (t: Target) => !!t && (t.isContentEditable === true || ['INPUT', 'TEXTAREA', 'SELECT'].includes(t.tagName ?? ''))

/** The F key opens the capture, unless the pilot is typing in a field. */
export const isCaptureKey = (e: KeyEvent) => e.key.toLowerCase() === 'f' && !typingIn(e.target as Target) && plain(e)

export type TriageKey = { kind: 'move'; delta: 1 | -1 } | { kind: 'select' } | { kind: 'to'; to: (typeof TRIAGE)[number]['to'] }

/** Keyboard triage (ST-77): j/k move, x or space select, s/b/d send to story/backlog/drop. Ignored while typing; space leaves buttons and links alone. */
export function triageKey(e: KeyEvent): TriageKey | null {
  const t = e.target as Target
  if (typingIn(t) || !plain(e)) return null
  const k = e.key.toLowerCase()
  if (k === 'j') return { kind: 'move', delta: 1 }
  if (k === 'k') return { kind: 'move', delta: -1 }
  if (k === 'x') return { kind: 'select' }
  if (k === ' ') return ['BUTTON', 'A'].includes(t?.tagName ?? '') ? null : { kind: 'select' }
  const to = { s: 'story', b: 'backlog', d: 'drop' }[k]
  return to ? { kind: 'to', to: to as 'story' | 'backlog' | 'drop' } : null
}

/** The row after moving `delta` from `cur`, kept inside a list of `n` rows. */
export const moveCur = (cur: number, delta: number, n: number) => Math.max(0, Math.min(n - 1, cur + delta))

/** The ids a triage key acts on: the selection, else the current row. */
export const targetsOf = (rows: Friction[], sel: string[], cur: number): string[] => {
  const picked = rows.filter((f) => sel.includes(f.id)).map((f) => f.id)
  return picked.length ? picked : rows[cur] ? [rows[cur].id] : []
}

/** The story id a `ref` names (`ST-90`, `st-90 fix`), else null: a PR or free text has none. */
export const storyOf = (ref: string | undefined): string | null => ref?.match(/\bST-\d+\b/i)?.[0].toUpperCase() ?? null

/** Done: closed by hand, or the linked story is finished (`finished` = ids of finished stories, from Progress). */
export const isDone = (f: Friction, finished: ReadonlySet<string>): boolean => f.status === 'done' || (f.status === 'story' && finished.has(storyOf(f.ref) ?? ''))

/** The inbox in four places: to triage, to refine (provisional `story`, grouped by link), done (collapsed), the rest (backlog, dropped). */
export function sections(all: Friction[], finished: ReadonlySet<string>) {
  const done = all.filter((f) => isDone(f, finished))
  const open = all.filter((f) => !done.includes(f))
  const refine = open.filter((f) => f.status === 'story').sort((a, b) => (a.ref ?? '￿').localeCompare(b.ref ?? '￿') || a.at - b.at)
  return { fresh: open.filter((f) => f.status === 'new'), refine, done: done.reverse(), rest: open.filter((f) => f.status === 'backlog' || f.status === 'drop').reverse() }
}

/** The whole inbox as Markdown, for the Export button. */
export const exportMd = (fs: Friction[]) => ['# Frictions and needs (Arbitre inbox)', '', ...fs.map((f) => `- [${f.status}] (${f.kind}) ${f.text}${f.project ? ` (${f.project})` : ''}`), ''].join('\n')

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