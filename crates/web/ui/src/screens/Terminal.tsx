// Terminal of a session (ST-51, frames 03a, 01c.7): `claude attach` drawn by xterm.js, read-only.
// Stream in, nothing typed out: the pilot answers by message (decision: docs/decisions/ST-51-terminals.md).
import { Terminal as Xterm } from '@xterm/xterm'
import '@xterm/xterm/css/xterm.css'
import { SquareTerminal, X } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { post } from '../api.ts'
import { readPresence } from '../presence.ts'
import { useStore } from '../store.tsx'
import { colsFor, decode, endSentence, OPEN_ACTION, refusalSentence, ROWS, streamError } from '../terminal.ts'
import { Button, GreyButton } from '../ui.tsx'
import { adoptStyles } from '../xtermCsp.ts'

const FONT = 13
const SIZE_DELAY_MS = 250

/** The panel: opens a terminal on `session`, shows it, closes it on Close, unmount and page exit. */
function TerminalPanel({ session, label, onClose }: { session: string; label: string; onClose: () => void }) {
  const host = useRef<HTMLDivElement>(null)
  const [note, setNote] = useState('Opening…')
  useEffect(() => {
    const el = host.current
    if (!el) return
    adoptStyles()
    const term = new Xterm({ rows: ROWS, cols: 80, fontSize: FONT, disableStdin: true, cursorBlink: false, scrollback: 2000, fontFamily: 'ui-monospace, Menlo, monospace' })
    term.open(el)
    const cell = FONT * 0.62
    const fit = () => colsFor(el.clientWidth - 24, cell)
    let id = ''
    let es: EventSource | null = null
    let gone = false
    let sized: ReturnType<typeof setTimeout> | undefined
    const leave = () => {
      if (id) navigator.sendBeacon(`/api/terminal/${id}/close`)
    }
    const ro = new ResizeObserver(() => {
      clearTimeout(sized)
      sized = setTimeout(() => {
        const cols = fit()
        term.resize(cols, ROWS)
        if (id) void post(`terminal/${id}/resize`, { cols, rows: ROWS })
      }, SIZE_DELAY_MS)
    })
    ro.observe(el)
    window.addEventListener('pagehide', leave)
    const cols = fit()
    term.resize(cols, ROWS)
    void (async () => {
      let r
      try {
        r = await post('terminal/open', { session, cols, rows: ROWS })
      } catch {
        return setNote('The server cannot be reached.')
      }
      if (gone) {
        if (r.ok) void post(`terminal/${String(r.data.terminal)}/close`)
        return
      }
      if (!r.ok) return setNote(refusalSentence(r.id, r.message))
      id = String(r.data.terminal)
      setNote('')
      es = new EventSource(`/api/terminal/${id}/out`)
      es.onmessage = (e: MessageEvent<string>) => {
        setNote('')
        term.write(decode(e.data))
      }
      es.addEventListener('reset', () => term.reset())
      es.addEventListener('closed', (e) => {
        es?.close()
        setNote(endSentence((e as MessageEvent<string>).data))
        id = ''
      })
      es.onerror = () => {
        const connecting = es?.readyState === EventSource.CONNECTING
        if (connecting) return setNote(streamError(true, null))
        void readPresence().then((p) => setNote(streamError(false, p ? p.open : null)))
      }
    })()
    return () => {
      gone = true
      clearTimeout(sized)
      ro.disconnect()
      window.removeEventListener('pagehide', leave)
      es?.close()
      leave()
      term.dispose()
    }
  }, [session])
  return (
    <section aria-label={label} className="space-y-2 rounded-lg bg-zinc-950 p-3">
      <div className="flex items-center justify-between gap-3">
        <Button size="sm" onClick={onClose}><X className="size-3.5" aria-hidden />Close</Button>
        <p className="text-xs text-zinc-400">Read-only: answer the session with a message.</p>
      </div>
      <div ref={host} role="img" aria-label="Screen of the session" className="overflow-hidden" />
      <p role="status" className="min-h-4 text-xs text-amber-200">{note}</p>
    </section>
  )
}

/** A terminal entry: the button (greyed with its story when the server lacks the action) and its panel. */
export function useTerminal(session: string, name = 'Terminal'): { button: ReactNode; panel: ReactNode } {
  const { can, presence } = useStore()
  const [open, setOpen] = useState(false)
  if (!can([OPEN_ACTION]).real) return { button: <GreyButton part="messages">{name}</GreyButton>, panel: null }
  const wait = presence?.open ? undefined : refusalSentence('presence_required', '')
  const button = (
    <Button size="sm" aria-expanded={open} disabled={!open && !!wait} title={open ? undefined : wait} onClick={() => setOpen(!open)}>
      <SquareTerminal className="size-3.5" aria-hidden />{name}
    </Button>
  )
  return { button, panel: open ? <TerminalPanel session={session} label={`Terminal of ${session}`} onClose={() => setOpen(false)} /> : null }
}
