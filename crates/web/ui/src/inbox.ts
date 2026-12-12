// Read model of the friction inbox (`inbox.*`): what the server lists, and the context a capture carries.
import { list, num, str, type Obj, type Result } from './api.ts'
import type { Route } from './route.ts'
import { inScope, type Scope } from './scope.ts'
import { shownOf, SHOWN, type Session } from './model.ts'

export const NEEDS = ['inbox.list', 'inbox.add', 'inbox.triage']
export const TRIAGE = [
  { to: 'story', label: 'To a story' },
  { to: 'backlog', label: 'To the backlog' },
  { to: 'drop', label: 'Drop' },
] as const

/** Start the triage agent (ST-94). */
export const TRIAGE_AGENT = 'agents.inbox.triage'

export const KINDS = ['friction', 'need'] as const
export type Kind = (typeof KINDS)[number]

/** What the triage agent proposed (ST-94): `at` is the stamp `inbox.accept` must send back. */
export type Proposal = { to?: string; text?: string; ref?: string; by?: string; at: number }
export type Friction = { id: string; text: string; at: number; status: string; kind: Kind; project?: string; screen?: string; ref?: string; screenshot?: string; proposal?: Proposal }

const proposalOf = (o: Obj): Proposal | undefined => {
  const at = num(o, 'proposal_at')
  return at === undefined ? undefined : { to: str(o, 'proposal_to'), text: str(o, 'proposal_text'), ref: str(o, 'proposal_ref'), by: str(o, 'proposal_by'), at }
}

export const toFrictions = (d: Obj): Friction[] =>
  list(d, 'frictions').flatMap((o) => {
    const id = str(o, 'id')
    const text = str(o, 'text')
    return id && text ? [{ id, text, at: num(o, 'at') ?? 0, status: str(o, 'status') ?? 'new', kind: str(o, 'kind') === 'need' ? 'need' : 'friction', project: str(o, 'project'), screen: str(o, 'screen'), ref: str(o, 'ref'), screenshot: str(o, 'screenshot'), ...proposalOf(o) && { proposal: proposalOf(o) } }] : []
  })

/** `Proposed: backlog · "text" · group ref · by who`. */
export const proposalLine = (p: Proposal): string => [`Proposed: ${p.to ?? 'no target'}`, p.text && `"${p.text}"`, p.ref && `group ${p.ref}`, p.by && `by ${p.by}`].filter(Boolean).join(' · ')

/** Ids to tick for "Tick all <to>": `story` is never ticked in bulk (a story goes through Hand). */
export const tickAll = (rows: Friction[], to: string): string[] => (to === 'story' ? [] : rows.filter((f) => f.proposal?.to === to).map((f) => f.id))

/** The `inbox.accept` input for `ids`: each id with the stamp of the proposal as rendered; rows without a proposal are left out. */
export const acceptInput = (rows: Friction[], ids: string[]): Obj => {
  const r = rows.filter((f) => f.proposal && ids.includes(f.id))
  return { ids: r.map((f) => f.id), stamps: r.map((f) => f.proposal!.at) }
}

type Run = (action: string, input: Obj) => Promise<Result | null>

/** One call after the other (the page runs one pilot call at a time); stops at the first one that did not run or was refused. */
export async function runEach(run: Run, calls: { action: string; input: Obj }[]): Promise<Result | null> {
  let last: Result | null = null
  for (const c of calls) {
    last = await run(c.action, c.input)
    if (!last || !last.ok) return last
  }
  return last
}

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
export type InboxStep =
  | { kind: 'move'; cur: number }
  | { kind: 'accept'; ids: string[] }
  | { kind: 'dismiss'; ids: string[] }
  | { kind: 'triage'; ids: string[]; to: (typeof TRIAGE)[number]['to'] }
  | { kind: 'select'; id: string }

/** The keyboard action on the list: j/k move, a accepts proposals, d dismisses them or drops the rows, s/b/x as triageKey. */
export function inboxStep(e: KeyEvent, rows: Friction[], sel: string[], cur: number): InboxStep | null {
  if (!rows.length || typingIn(e.target as Target) || !plain(e)) return null
  const k = e.key.toLowerCase()
  const targets = targetsOf(rows, sel, cur)
  const proposed = targets.filter((id) => rows.find((f) => f.id === id)?.proposal)
  if (k === 'a') return proposed.length ? { kind: 'accept', ids: proposed } : null
  if (k === 'd') return !targets.length ? null : proposed.length ? { kind: 'dismiss', ids: proposed } : { kind: 'triage', ids: targets, to: 'drop' }
  const tk = triageKey(e)
  if (!tk) return null
  if (tk.kind === 'move') return { kind: 'move', cur: moveCur(cur, tk.delta, rows.length) }
  if (tk.kind === 'select') return rows[cur] ? { kind: 'select', id: rows[cur].id } : null
  return targets.length ? { kind: 'triage', ids: targets, to: tk.to } : null
}

/** The `inbox.accept` input for every proposal except the stories (those go through Hand). */
export const acceptAllInput = (rows: Friction[]): Obj => acceptInput(rows, rows.filter((f) => f.proposal && f.proposal.to !== 'story').map((f) => f.id))

/** The rows of the global scope; a row's environment comes from its project. */
export const inScopeRows = (rows: Friction[], scope: Scope, envOf: (project: string) => string | undefined): Friction[] =>
  rows.filter((f) => inScope(scope, { env: envOf(f.project ?? ''), project: f.project }))

/** Rows waiting for triage in the scope: the one count behind the Inbox header and the sidebar badge. */
export const waitingCount = (rows: Friction[], scope: Scope, envOf: (project: string) => string | undefined): number => inScopeRows(rows, scope, envOf).filter((f) => f.status === 'new').length

export type CaptureDefault = { environment: 'employer' | 'personal' | null; project?: string }

/** The capture's environment and project: the route, then the scope, then the only project of the scope's environment. */
export function captureDefault(scope: Scope, routeProject: string | undefined, projects: { name: string; environment: string }[]): CaptureDefault {
  const inEnv = projects.filter((p) => scope.env === 'all' || p.environment === scope.env)
  const project = routeProject ?? scope.project ?? (inEnv.length === 1 ? inEnv[0].name : undefined)
  const environment = scope.env !== 'all' ? scope.env : (projects.find((p) => p.name === project)?.environment ?? null)
  return { environment: environment as CaptureDefault['environment'], project }
}

/** The triage agents still running, with the words of the Sessions panel. */
export const backgroundTasks = (sessions: Session[]): { id: string; line: string }[] =>
  sessions
    .filter((s) => s.role === 'inbox-triager' && !['finished', 'idle', 'not_found', 'unknown'].includes(shownOf(s)))
    .map((s) => ({ id: s.id, line: `Triage agent: ${SHOWN[shownOf(s)].label}` }))
