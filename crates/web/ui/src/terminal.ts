// Terminal dock (ST-51): pure parts. Where a shell may open, one sentence per server id, the output encoding. No DOM.
import { list, str, strings, type Obj } from './api.ts'

const COLS = [20, 400] as const
export const ROWS = 24

/** A directory the pilot may open a shell in: a declared repository or a session's copy. */
export type Dir = { path: string; label: string }

/** Repositories of the projects, then copies of the sessions; the server accepts only these. */
export function dirsOf(projects: Obj, sessions: Obj): Dir[] {
  const seen = new Set<string>()
  const all: Dir[] = [
    ...list(projects, 'projects').flatMap((p) => strings(p, 'repos').map((path) => ({ path, label: `${str(p, 'name') ?? ''} · ${path.split('/').pop()}` }))),
    ...list(sessions, 'sessions').flatMap((s) => (str(s, 'copy') ? [{ path: str(s, 'copy')!, label: `session ${str(s, 'id') ?? ''} · ${str(s, 'copy')!.split('/').pop()}` }] : [])),
  ]
  return all.filter((d) => d.path && !seen.has(d.path) && !!seen.add(d.path))
}

const REFUSED: Record<string, string> = {
  presence_required: 'Open the Touch ID window to use a terminal.',
  presence_secret: 'Open the Touch ID window to use a terminal.',
  terminal_dir_invalid: 'A shell opens only in a project repository or a session copy.',
  terminal_unknown: 'This terminal has ended.',
}

/** The sentence for a refusal id, else the server's own words. */
export const refusalSentence = (id: string, message: string): string => REFUSED[id] ?? message

const ENDED: Record<string, string> = {
  exited: 'The shell ended.',
  window: 'The Touch ID window closed: the shell was closed.',
  idle: 'The shell was closed after 2 minutes without a page.',
}

/** The sentence for the reason of an end (a close by the pilot needs none). */
export const endSentence = (reason: string): string => ENDED[reason] ?? ''

/** Columns that fit `widthPx` for a cell `cellPx` wide, within the server's bounds. */
export const colsFor = (widthPx: number, cellPx: number): number => Math.max(COLS[0], Math.min(COLS[1], Math.floor(widthPx / Math.max(1, cellPx))))

/** Rows that fit `heightPx` for a line `linePx` high, within the server's bounds (5 to 200). */
export const rowsFor = (heightPx: number, linePx: number): number => Math.max(5, Math.min(200, Math.floor(heightPx / Math.max(1, linePx))))

/** The bytes of an `out` reply (base64url, no padding). */
export function decode(data: string): Uint8Array {
  const s = data.replace(/-/g, '+').replace(/_/g, '/')
  const bin = atob(s + '='.repeat((4 - (s.length % 4)) % 4))
  return Uint8Array.from(bin, (c) => c.charCodeAt(0))
}

/** Server wait of one `terminal/<id>/out` long poll (ms). */
export const OUT_WAIT_MS = 25000
export const outBody = (from: number) => ({ from, wait: OUT_WAIT_MS })
/** Pause before the next poll: none after an answer, a second after an error (ms). */
export const nextPause = (failed: boolean): number => (failed ? 1000 : 0)

/** What a session row needs to attach a terminal (ST-191). */
export type Attachable = { id: string; state: string; copy: string; tool: string }

/** The first input of an attached shell, or `null` when the session cannot be attached (ST-191 AC-1, AC-3). */
export function attachCommand(s: Attachable): string | null {
  if (s.state === 'stopped' || s.state === 'not_found' || !s.copy || s.tool !== 'claude' || !/^[a-z0-9-]+$/.test(s.id)) return null
  return `claude attach an-${s.id}\r`
}

/** A tab to open in the dock; `run` is sent once as the shell's first input. */
export type OpenRequest = { dir: string; label: string; run?: string }

const bus = new EventTarget()
const OPEN = 'open'

/** Asks the dock to show and open `req` (ST-191 AC-2). */
export function openTerminal(req: OpenRequest): void {
  bus.dispatchEvent(new CustomEvent<OpenRequest>(OPEN, { detail: req }))
}

/** Calls `fn` on each `openTerminal`; returns the unsubscribe. */
export function onOpenTerminal(fn: (req: OpenRequest) => void): () => void {
  const listener = (e: Event) => fn((e as CustomEvent<OpenRequest>).detail)
  bus.addEventListener(OPEN, listener)
  return () => bus.removeEventListener(OPEN, listener)
}
