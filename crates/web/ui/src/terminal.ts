// Terminal of a session (ST-51): pure parts. Server ids in, one sentence out; the stream's wire format. No DOM.

export const OPEN_ACTION = 'agents.terminal.open'
export const ROWS = 24
const COLS = [20, 400] as const

const REFUSED: Record<string, string> = {
  presence_required: 'Open the Touch ID window to use a terminal.',
  terminal_session_invalid: 'This session is not running.',
  terminal_limit: 'A terminal is open on this session already, or two are open: close one first.',
  terminal_input_invalid: 'The terminal could not take that size.',
  terminal_unknown: 'This terminal has ended.',
}

const ENDED: Record<string, string> = {
  window: 'The Touch ID window closed: the terminal was closed.',
  exited: 'The program in the terminal ended.',
  idle: 'The terminal was closed after 2 minutes without a page.',
  replaced: 'This terminal was opened in another panel.',
  shutdown: 'OpenArbitre stopped: the terminal was closed.',
  failed: 'The terminal could not start.',
}

/** The sentence for a refusal id, else the server's own words. */
export const refusalSentence = (id: string, message: string): string => REFUSED[id] ?? message

/** The sentence for the reason of a `closed` event (a close by the pilot needs none). */
export const endSentence = (reason: string): string => ENDED[reason] ?? ''

/** `EventSource` error: still reconnecting, or refused for good (then the window decides the words). */
export function streamError(connecting: boolean, windowOpen: boolean | null): string {
  if (connecting) return 'Reconnecting…'
  return windowOpen === false ? REFUSED.presence_required : 'Connection lost.'
}

/** Columns that fit `widthPx` for a cell `cellPx` wide, within the server's bounds. */
export const colsFor = (widthPx: number, cellPx: number): number =>
  Math.max(COLS[0], Math.min(COLS[1], Math.floor(widthPx / Math.max(1, cellPx))))

/** The bytes of a stream event's `data:` (base64url, no padding). */
export function decode(data: string): Uint8Array {
  const s = data.replace(/-/g, '+').replace(/_/g, '/')
  const bin = atob(s + '='.repeat((4 - (s.length % 4)) % 4))
  return Uint8Array.from(bin, (c) => c.charCodeAt(0))
}
