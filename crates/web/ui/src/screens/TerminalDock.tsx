// Terminal dock (ST-51): shells of the pilot's `$SHELL` in a project repository or a session copy, drawn by xterm.js.
// Several tabs; the dock stays mounted so a tab survives a page change. Server: docs/decisions/ST-51-terminals.md.
import { Terminal as Xterm } from '@xterm/xterm'
import '@xterm/xterm/css/xterm.css'
import { Plus, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { isPresenceLost, post } from '../api.ts'
import { useRead, useStore } from '../store.tsx'
import { colsFor, decode, dirsOf, endSentence, nextPause, onOpenTerminal, outBody, refusalSentence, ROWS, rowsFor } from '../terminal.ts'
import { Button, cx } from '../ui.tsx'
import { adoptStyles, restoreStyles } from '../xtermCsp.ts'

const FONT = 13
const SIZE_DELAY_MS = 250

type Tab = { key: number; label: string; dir: string; run?: string }

/** One shell: opens on mount, polls its output, sends keys, closes on unmount. */
function Shell({ dir, run, shown, onGone }: { dir: string; run?: string; shown: boolean; onGone: () => void }) {
  const { reopenWindow } = useStore()
  const [lost, setLost] = useState(false)
  const host = useRef<HTMLDivElement>(null)
  const [note, setNote] = useState('Opening…')
  const refit = useRef<() => void>(() => undefined)
  useEffect(() => {
    const el = host.current
    if (!el) return
    adoptStyles()
    const term = new Xterm({ rows: ROWS, cols: 80, fontSize: FONT, cursorBlink: true, scrollback: 5000, fontFamily: 'ui-monospace, Menlo, monospace' })
    term.open(el)
    const cell = FONT * 0.62
    const fit = () => (el.clientWidth > 0 ? colsFor(el.clientWidth - 24, cell) : 0)
    const rowsNow = () => (el.clientHeight > 0 ? rowsFor(el.clientHeight - 8, FONT * 1.25) : ROWS)
    let id = ''
    let gone = false
    let sized: ReturnType<typeof setTimeout> | undefined
    let queue: Promise<unknown> = Promise.resolve() // keys go out in order
    let refused = false // after a presence refusal keys are dropped: one line, not a stream
    refit.current = () => {
      clearTimeout(sized)
      sized = setTimeout(() => {
        const cols = fit()
        if (!cols) return
        const rows = rowsNow()
        term.resize(cols, rows)
        if (id) void post(`terminal/${id}/size`, { cols, rows }, true)
      }, SIZE_DELAY_MS)
    }
    const ro = new ResizeObserver(() => refit.current())
    ro.observe(el)
    term.onData((data) => {
      if (id && !refused) queue = queue.then(() => post(`terminal/${id}/in`, { data }, true).then((r) => { if (r.ok) return; refused = isPresenceLost(r.id); setLost(refused); setNote(refusalSentence(r.id, r.message)) }, () => undefined))
    })
    void (async () => {
      const cols = fit() || 80
      const rows = rowsNow()
      term.resize(cols, rows)
      let r
      try {
        r = await post('terminal/open', { dir, cols, rows }, true)
      } catch {
        return setNote('The server cannot be reached.')
      }
      if (!r.ok) {
        setLost(isPresenceLost(r.id))
        return setNote(refusalSentence(r.id, r.message))
      }
      id = String(r.data.terminal)
      if (gone) return void post(`terminal/${id}/close`, {}, true)
      if (run) queue = queue.then(() => post(`terminal/${id}/in`, { data: run }, true)).catch(() => undefined)
      setNote('')
      let from = 0
      let failed = false
      while (!gone) {
        try {
          const o = await post(`terminal/${id}/out`, outBody(from), true)
          failed = false
          if (!o.ok) {
            refused = isPresenceLost(o.id)
            setLost(refused)
            return setNote(refusalSentence(o.id, o.message))
          }
          if (o.data.reset === true) term.reset()
          const bytes = decode(String(o.data.data))
          if (bytes.length) term.write(bytes)
          from = Number(o.data.next)
          const ended = String(o.data.ended)
          if (ended && !bytes.length) {
            id = ''
            return setNote(endSentence(ended) || 'The shell ended.')
          }
        } catch {
          failed = true
          setNote('Connection lost, retrying…')
        }
        await new Promise((ok) => setTimeout(ok, nextPause(failed)))
      }
    })()
    term.focus()
    return () => {
      gone = true
      clearTimeout(sized)
      ro.disconnect()
      if (id) void post(`terminal/${id}/close`, {}, true)
      term.dispose()
    }
  }, [dir])
  useEffect(() => {
    if (shown) refit.current()
  }, [shown])
  return (
    <div className="flex h-full min-h-0 flex-col">
      <div ref={host} aria-label={`Shell in ${dir}`} className="min-h-0 flex-1 overflow-hidden px-3 py-1" />
      <p role="status" className="flex min-h-5 items-center gap-2 px-3 text-xs text-attention">
        {note}
        {lost && <button onClick={() => void reopenWindow('Open the Touch ID window to use a terminal.').then((ok) => ok && (setLost(false), setNote('The window is open: close this tab and open a new shell.')))} className="cursor-pointer underline">Reopen the Touch ID window</button>}
        {note && !note.startsWith('Opening') && <button onClick={onGone} className="cursor-pointer underline">Close the tab</button>}
      </p>
    </div>
  )
}

/** The dock: tabs, a directory picker, and the shells (hidden, not unmounted, when `show` is false). */
export function TerminalDock({ show, onHide }: { show: boolean; onHide: () => void }) {
  const { presence } = useStore()
  const pr = useRead('anvil.project.list')
  const ses = useRead('agents.session.list')
  const dirs = dirsOf(pr?.ok ? pr.data : {}, ses?.ok ? ses.data : {})
  const [tabs, setTabs] = useState<Tab[]>([])
  const [active, setActive] = useState(0)
  const [pick, setPick] = useState('')
  const next = useRef(1)
  useEffect(() => restoreStyles, [])
  useEffect(() => onOpenTerminal((req) => {
    const key = next.current++
    setTabs((t) => [...t, { key, label: req.label, dir: req.dir, run: req.run }])
    setActive(key)
  }), [])
  const [height, setHeight] = useState(320)
  // Drag the top edge: the height is kept for this visit; shells refit their rows.
  const drag = (e: React.PointerEvent) => {
    const y0 = e.clientY
    const h0 = height
    const move = (m: PointerEvent) => setHeight(Math.max(160, Math.min(Math.round(innerHeight * 0.8), h0 + y0 - m.clientY)))
    const up = () => (removeEventListener('pointermove', move), removeEventListener('pointerup', up))
    addEventListener('pointermove', move)
    addEventListener('pointerup', up)
  }
  const windowOpen = presence?.open === true
  const dir = dirs.find((d) => d.path === pick) ?? dirs[0]
  const add = () => {
    if (!dir) return
    const key = next.current++
    setTabs([...tabs, { key, label: dir.label, dir: dir.path }])
    setActive(key)
  }
  const drop = (key: number) => {
    const left = tabs.filter((t) => t.key !== key)
    setTabs(left)
    if (active === key) setActive(left.at(-1)?.key ?? 0)
  }
  return (
    <section aria-label="Terminals" style={{ height }} className={cx('shrink-0 flex-col border-t border-term-line bg-term text-term-text', show ? 'flex' : 'hidden')}>
      <div role="separator" aria-label="Resize the terminals" onPointerDown={drag} className="h-1.5 shrink-0 cursor-row-resize bg-term-raised hover:bg-term-line" />
      <div className="flex items-center gap-1 border-b border-term-line px-2 py-1">
        {tabs.map((t) => (
          <span key={t.key} className={cx('flex h-7 items-center gap-1 rounded-md px-2 text-xs', t.key === active ? 'bg-term-raised' : 'text-term-text hover:bg-term-raised')}>
            <button className="max-w-48 cursor-pointer truncate" onClick={() => setActive(t.key)}>{t.label}</button>
            <button aria-label={`Close ${t.label}`} className="cursor-pointer rounded hover:bg-term-line" onClick={() => drop(t.key)}><X className="size-3" /></button>
          </span>
        ))}
        <select aria-label="Directory" value={dir?.path ?? ''} onChange={(e) => setPick(e.target.value)} className="h-7 max-w-64 rounded-md border border-term-line bg-term px-1.5 text-xs">
          {dirs.map((d) => <option key={d.path} value={d.path}>{d.label}</option>)}
        </select>
        <Button size="sm" onClick={add} disabled={!dir || !windowOpen} title={windowOpen ? 'Open a shell here' : refusalSentence('presence_required', '')}>
          <Plus className="size-3.5" aria-hidden />New shell
        </Button>
        <span className="flex-1" />
        <button aria-label="Hide the terminals" className="grid size-6 cursor-pointer place-items-center rounded hover:bg-term-raised" onClick={onHide}><X className="size-3.5" /></button>
      </div>
      <div className="min-h-0 flex-1">
        {tabs.length === 0 && <p className="p-3 text-xs text-term-text">{dirs.length ? 'Open a shell in a project repository or a session copy.' : 'No project repository or session copy yet.'}</p>}
        {tabs.map((t) => (
          <div key={t.key} className={cx('h-full', t.key !== active && 'hidden')}>
            <Shell dir={t.dir} run={t.run} shown={show && t.key === active} onGone={() => drop(t.key)} />
          </div>
        ))}
      </div>
    </section>
  )
}
