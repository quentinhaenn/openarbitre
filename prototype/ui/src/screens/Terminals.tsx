// Terminal dock: xterm.js with a fake shell (no real PTY; prototype only).
import { FitAddon } from '@xterm/addon-fit'
import { Terminal } from '@xterm/xterm'
import '@xterm/xterm/css/xterm.css'
import { CheckCircle2, ChevronDown, Link2, Plus, SquareTerminal, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useStore, type Term } from '../store'
import { projectColor } from '../data'
import { cx } from '../ui'

const FILES = ['Cargo.toml', 'README.md', 'src/', 'tests/', '.env.example']

function fake(cmd: string, t: Term, out: (l: string) => void, clear: () => void) {
  const [head, ...rest] = cmd.trim().split(/\s+/)
  const arg = rest.join(' ')
  if (!head) return
  if (head === 'clear') return clear()
  if (head === 'pwd') return out(t.cwd)
  if (head === 'ls') return out(FILES.join('  '))
  if (head === 'help') return out('\x1b[2mSimulated shell. Try: ls, pwd, open <url>, vault kv put <path> key=value, gh auth status, clear\x1b[0m')
  if (head === 'open' && arg) { window.open(arg, '_blank'); return out(`Opening ${arg} in your browser…`) }
  if (head === 'vault') return out(`\x1b[32m✓\x1b[0m Secret written to ${rest.find((x) => x.includes('/')) ?? 'the vault'} (simulated)`)
  if (head === 'gh') return out('\x1b[32m✓\x1b[0m Logged in to github.com as quentinhaenn (simulated)')
  out(`\x1b[2m(simulated) ${cmd}\x1b[0m`)
}

function XTerm({ t, visible }: { t: Term; visible: boolean }) {
  const el = useRef<HTMLDivElement>(null)
  const fit = useRef<FitAddon | null>(null)
  const term = useRef<Terminal | null>(null)
  useEffect(() => {
    const x = new Terminal({
      fontFamily: '"JetBrains Mono Variable", "SF Mono", Menlo, monospace', fontSize: 12.5, lineHeight: 1.3, cursorBlink: true, convertEol: true,
      theme: { background: '#0a0a0b', foreground: '#e4e4e7', cursor: '#a5b4fc', selectionBackground: '#3f3f46', green: '#4ade80', magenta: '#c4b5fd', brightBlack: '#71717a' },
    })
    const f = new FitAddon(); x.loadAddon(f); x.open(el.current!); f.fit()
    fit.current = f; term.current = x
    const short = t.cwd.replace(/^\/Users\/[^/]+/, '~')
    const prompt = () => x.write(`\r\n\x1b[90m${short}\x1b[0m \x1b[35m❯\x1b[0m `)
    x.writeln(`\x1b[90mLast login: today on this Mac · ${t.cwd}\x1b[0m`)
    t.intro?.forEach((l) => x.writeln(`\x1b[90m# ${l}\x1b[0m`))
    prompt()
    let buf = t.prefill ?? ''
    x.write(buf)
    x.onData((d) => {
      for (const ch of d) {
        if (ch === '\r') {
          x.write('\r\n'); fake(buf, t, (l) => x.writeln(l), () => x.clear())
          if (buf.trim() && t.gestureId) x.writeln('\x1b[90m# When the step is done, click “Mark as done” above.\x1b[0m')
          buf = ''; prompt()
        } else if (ch === '\x7f') { if (buf) { buf = buf.slice(0, -1); x.write('\b \b') } }
        else if (ch === '\x03') { x.write('^C'); buf = ''; prompt() }
        else if (ch >= ' ') { buf += ch; x.write(ch) }
      }
    })
    const ro = new ResizeObserver(() => { try { f.fit() } catch { /* hidden */ } })
    ro.observe(el.current!)
    return () => { ro.disconnect(); x.dispose() }
  }, [t])
  useEffect(() => { if (visible) { fit.current?.fit(); term.current?.focus() } }, [visible])
  return <div ref={el} className={cx('h-full w-full px-3 pt-2', !visible && 'hidden')} />
}

export function TerminalDock() {
  const s = useStore()
  const [h, setH] = useState(320)
  const [done, setDone] = useState<string[]>([])
  if (!s.terms.length) return null
  const cur = s.terms.find((x) => x.id === s.activeTerm) ?? s.terms[0]
  const g = cur.gestureId ? s.all.find((x) => x.id === cur.gestureId) : undefined
  const startResize = (e: React.PointerEvent) => {
    const y0 = e.clientY, h0 = h
    const move = (ev: PointerEvent) => setH(Math.min(window.innerHeight * 0.75, Math.max(160, h0 + y0 - ev.clientY)))
    const up = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up) }
    window.addEventListener('pointermove', move); window.addEventListener('pointerup', up)
  }
  return (
    <div className={cx('relative shrink-0 border-t border-zinc-800 bg-[#0a0a0b] text-zinc-300', !s.dockOpen && 'hidden')} style={{ height: h }}>
      <div onPointerDown={startResize} title="Drag to resize" className="absolute -top-1 right-0 left-0 z-10 h-2 cursor-row-resize hover:bg-indigo-500/40" />
      <div className="flex h-9 items-center gap-1 border-b border-zinc-800 bg-zinc-900 px-2">
        <SquareTerminal className="mx-1 size-4 text-zinc-500" />
        {s.terms.map((t) => (
          <div key={t.id} onClick={() => s.setActiveTerm(t.id)} className={cx('group flex h-7 cursor-pointer items-center gap-2 rounded-md pr-1 pl-2.5 text-xs', t.id === cur.id ? 'bg-zinc-800 text-white' : 'text-zinc-400 hover:bg-zinc-800/60')}>
            <span className={cx('size-1.5 rounded-full', projectColor(t.project))} />{t.title}
            {t.gestureId && <Link2 className="size-3 text-amber-400" aria-label="Attached to a request" />}
            <button aria-label={`Close ${t.title}`} onClick={(e) => { e.stopPropagation(); s.closeTerminal(t.id) }} className="rounded p-0.5 text-zinc-500 opacity-60 hover:bg-zinc-700 hover:text-white group-hover:opacity-100 cursor-pointer"><X className="size-3" /></button>
          </div>
        ))}
        <button aria-label="New terminal" onClick={() => s.openTerminal({ title: s.project ?? 'home', cwd: s.project ? `~/work/${s.project}` : '~', project: s.project })} className="grid size-7 place-items-center rounded-md text-zinc-400 hover:bg-zinc-800 hover:text-white cursor-pointer"><Plus className="size-3.5" /></button>
        <button aria-label="Hide terminals" onClick={() => s.setDockOpen(false)} className="ml-auto grid size-7 place-items-center rounded-md text-zinc-400 hover:bg-zinc-800 hover:text-white cursor-pointer"><ChevronDown className="size-4" /></button>
      </div>
      {g && (
        <div className="flex h-9 items-center gap-3 border-b border-zinc-800 bg-amber-500/10 px-3 text-xs">
          <Link2 className="size-3.5 text-amber-400" /><span className="text-zinc-400">For the request</span>
          <button onClick={() => s.openGesture(g.id)} className="truncate font-medium text-amber-200 hover:underline cursor-pointer">{g.title}</button>
          <span className="text-zinc-500">· {g.project}</span>
          <span className="ml-auto" />
          {done.includes(g.id) || s.runs[g.id]?.state === 'success'
            ? <span className="flex items-center gap-1.5 font-medium text-emerald-400"><CheckCircle2 className="size-3.5" />Request done and closed</span>
            : <button onClick={() => { s.act(g, 'done'); setDone([...done, g.id]) }} className="inline-flex h-6 items-center gap-1.5 rounded-md bg-emerald-500 px-2.5 font-medium text-emerald-950 hover:bg-emerald-400 cursor-pointer"><CheckCircle2 className="size-3.5" />Mark as done</button>}
        </div>
      )}
      <div className="absolute right-0 bottom-0 left-0" style={{ top: g ? 72 : 36 }}>
        {s.terms.map((t) => <XTerm key={t.id} t={t} visible={t.id === cur.id} />)}
      </div>
    </div>
  )
}
