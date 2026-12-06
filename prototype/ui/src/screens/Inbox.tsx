// Friction inbox: one-line captures tagged with where they happened, then triage.
import * as Dialog from '@radix-ui/react-dialog'
import { Download, Camera, ImageIcon, Lightbulb, MapPin, NotebookPen, Trash2, Undo2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import type { Friction } from '../data'
import { useStore } from '../store'
import { Badge, Button, Card, cx, Empty } from '../ui'

const STATUS: [Friction['status'], string][] = [['new', 'New'], ['triaged', 'In backlog'], ['story', 'Turned into a story'], ['dropped', 'Dropped']]

export function CaptureDialog() {
  const s = useStore()
  const [text, setText] = useState('')
  const [kind, setKind] = useState<Friction['kind']>('friction')
  const [shot, setShot] = useState(false)
  // always mounted: keeps the inbox in localStorage on every change (read back by the store at start)
  useEffect(() => { localStorage.setItem('frictions', JSON.stringify(s.frictions)) }, [s.frictions])
  if (!s.capture) return null
  const where = s.whereLabel()
  const save = () => {
    if (!text.trim()) return
    s.setFrictions((f) => [{ id: 'f' + Date.now(), text, kind, where, nav: s.navKey, when: 'just now', shot, status: 'new' }, ...f])
    s.setCapture(false); setText(''); setShot(false); s.say('Noted in your inbox. Carry on.', 'ok')
  }
  return (
    <Dialog.Root open onOpenChange={(o) => !o && s.setCapture(false)}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-[80] bg-zinc-900/20 anim-fade" />
        <Dialog.Content aria-describedby={undefined} className="fixed top-24 left-1/2 z-[81] w-[520px] -translate-x-1/2 rounded-2xl border border-zinc-200 bg-white p-4 shadow-2xl anim-fade">
          <Dialog.Title className="sr-only">Note a friction or a need</Dialog.Title>
          <div className="flex items-center gap-2">
            <div className="flex rounded-lg bg-zinc-100 p-0.5 text-xs">{(['friction', 'need'] as const).map((k) => (
              <button key={k} onClick={() => setKind(k)} className={cx('rounded-md px-2.5 py-1 capitalize cursor-pointer', kind === k ? 'bg-white font-medium shadow-xs' : 'text-zinc-600')}>{k === 'friction' ? 'Friction' : 'Need'}</button>))}</div>
            <span data-ann="where" className="ml-auto inline-flex min-w-0 items-center gap-1 text-xs text-zinc-500"><MapPin className="size-3 shrink-0" /><span className="truncate">{where}</span></span>
          </div>
          <input data-ann="capture" autoFocus value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && save()}
            placeholder={kind === 'friction' ? 'What got in your way? One line.' : 'What do you need here? One line.'}
            className="mt-3 h-11 w-full rounded-lg border border-zinc-200 bg-white px-3 text-[15px] outline-none focus:border-indigo-400 focus:ring-2 focus:ring-indigo-100" />
          <div className="mt-3 flex items-center gap-3">
            <label className="inline-flex cursor-pointer items-center gap-2 text-xs text-zinc-600"><input type="checkbox" checked={shot} onChange={(e) => setShot(e.target.checked)} className="accent-indigo-600" /><Camera className="size-3.5" />Attach a screenshot of this screen <span className="text-zinc-500">(stays on this machine)</span></label>
            <span className="ml-auto text-[11px] text-zinc-500">Enter to save · Esc to cancel</span>
            <Button v="primary" size="sm" disabled={!text.trim()} onClick={save}>Save</Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}

export function Inbox() {
  const s = useStore()
  const [tab, setTab] = useState<Friction['status']>('new')
  const [sel, setSel] = useState<string[]>([])
  const [cur, setCur] = useState(0)
  const rows = useRef<(HTMLDivElement | null)[]>([])
  const setMany = (ids: string[], status: Friction['status']) => s.setFrictions((f) => f.map((x) => ids.includes(x.id) ? { ...x, status } : x))
  const list = s.frictions.filter((f) => f.status === tab)
  const goBack = (nav: string) => { location.hash = nav }
  const projectOf = (f: Friction) => f.nav.match(/p=([^&]+)/)?.[1] ?? 'openarbitre'
  const story = (f: Friction) => { setMany([f.id], 'story'); s.setNewTask({ project: projectOf(f), title: f.text }) }
  const focus = (i: number) => { const j = Math.max(0, Math.min(list.length - 1, i)); setCur(j); rows.current[j]?.focus() }
  const onKey = (e: React.KeyboardEvent, f: Friction, i: number) => {
    const k = e.key.toLowerCase()
    if (e.metaKey || e.ctrlKey || e.altKey) return
    if (k === 'arrowdown' || k === 'j') { e.preventDefault(); return focus(i + 1) }
    if (k === 'arrowup' || k === 'k') { e.preventDefault(); return focus(i - 1) }
    if (k === 'x' || k === ' ') { e.preventDefault(); return setSel((x) => x.includes(f.id) ? x.filter((y) => y !== f.id) : [...x, f.id]) }
    const to = ({ s: 'story', b: 'triaged', d: 'dropped', u: 'new' } as Record<string, Friction['status']>)[k]
    if (!to || to === f.status) return
    e.preventDefault(); e.stopPropagation()
    if (to === 'story') story(f); else setMany([f.id], to)
    s.say(`Moved to “${STATUS.find(([v]) => v === to)![1]}”`)
    setTimeout(() => focus(i), 0)
  }
  const bulk = (to: Friction['status']) => { setMany(sel, to); s.say(`${sel.length} moved to “${STATUS.find(([v]) => v === to)![1]}”`); setSel([]) }
  const exportAll = async () => {
    const md = ['# Frictions and needs (Arbitre inbox)', '', ...s.frictions.map((f) => `- [${STATUS.find(([v]) => v === f.status)![1]}] (${f.kind}) ${f.text} — where: ${f.where} — ${f.when}`), ''].join('\n')
    try { await navigator.clipboard.writeText(md) } catch { /* clipboard refused: the download still works */ }
    const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([md], { type: 'text/markdown' })); a.download = 'frictions.md'; a.click(); URL.revokeObjectURL(a.href)
    s.say(`${s.frictions.length} entries copied and downloaded as frictions.md`, 'ok')
  }
  const Kbd = ({ k }: { k: string }) => <kbd className="rounded border border-zinc-300 bg-white px-1 font-mono text-[11px] text-zinc-700">{k}</kbd>
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between">
        <div><h1 className="text-2xl font-semibold tracking-tight">Inbox</h1><p className="text-zinc-500">Frictions and needs you noted while using Arbitre. Press <Kbd k="F" /> anywhere to add one.</p></div>
        <div className="flex gap-2">
          <Button onClick={exportAll}><Download className="size-4" />Export</Button>
          <Button onClick={() => s.setCapture(true)}><NotebookPen className="size-4" />Note one</Button>
        </div>
      </div>
      <div className="flex gap-1 border-b border-zinc-200">{STATUS.map(([k, l]) => (
        <button key={k} onClick={() => { setTab(k); setSel([]); setCur(0) }} className={cx('-mb-px border-b-2 px-3 pb-2 text-[13px] cursor-pointer', tab === k ? 'border-zinc-900 font-medium' : 'border-transparent text-zinc-500 hover:text-zinc-800')}>
          {l} <span className="text-zinc-500 tabular-nums">{s.frictions.filter((f) => f.status === k).length}</span></button>))}</div>
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-zinc-500">
        <span>Keys on the focused row:</span><span><Kbd k="↑" /> <Kbd k="↓" /> move</span><span><Kbd k="S" /> story</span><span><Kbd k="B" /> backlog</span><span><Kbd k="D" /> drop</span><span><Kbd k="U" /> back to new</span><span><Kbd k="X" /> select</span>
        {sel.length > 0 && <span className="ml-auto flex items-center gap-1.5 text-zinc-700"><b>{sel.length} selected</b>
          {tab !== 'story' && <Button size="sm" onClick={() => bulk('story')}>Mark as story</Button>}
          {tab !== 'triaged' && <Button size="sm" onClick={() => bulk('triaged')}>Backlog</Button>}
          {tab !== 'dropped' && <Button size="sm" onClick={() => bulk('dropped')}>Drop</Button>}
          {tab !== 'new' && <Button size="sm" onClick={() => bulk('new')}>Back to new</Button>}
          <Button size="sm" v="ghost" onClick={() => setSel([])}>Clear</Button></span>}
      </div>
      <Card className="divide-y divide-zinc-100">
        {list.length > 0 && <label className="flex cursor-pointer items-center gap-2 px-4 py-2 text-xs text-zinc-500"><input type="checkbox" className="accent-indigo-600" checked={sel.length === list.length} onChange={(e) => setSel(e.target.checked ? list.map((f) => f.id) : [])} />Select all {list.length}</label>}
        {list.map((f, i) => (
          <div key={f.id} ref={(el) => { rows.current[i] = el }} tabIndex={0} onFocus={() => setCur(i)} onKeyDown={(e) => onKey(e, f, i)}
            aria-label={`${f.text}. ${f.kind}. Keys: S story, B backlog, D drop, U back to new`}
            className={cx('group flex items-start gap-4 px-4 py-3.5 outline-none focus-visible:bg-indigo-50/50 focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-indigo-400', sel.includes(f.id) && 'bg-indigo-50/40', cur === i && 'bg-zinc-50/60')}>
            <input type="checkbox" aria-label="Select" checked={sel.includes(f.id)} onChange={() => setSel((x) => x.includes(f.id) ? x.filter((y) => y !== f.id) : [...x, f.id])} className="mt-1 accent-indigo-600" tabIndex={-1} />
            {f.shot ? <div className="grid h-12 w-20 shrink-0 place-items-center rounded-md border border-zinc-200 bg-zinc-50 text-zinc-500" title="Screenshot (placeholder)"><ImageIcon className="size-4" /></div>
              : <div className="grid h-12 w-12 shrink-0 place-items-center">{f.kind === 'need' ? <Lightbulb className="size-5 text-sky-500" /> : <NotebookPen className="size-5 text-amber-500" />}</div>}
            <div className="min-w-0 flex-1">
              <p className="font-medium">{f.text}</p>
              <p className="mt-1 flex flex-wrap items-center gap-2 text-xs text-zinc-500">
                <Badge className={f.kind === 'need' ? 'bg-sky-50 text-sky-700 ring-1 ring-sky-200' : 'bg-amber-50 text-amber-800 ring-1 ring-amber-200'}>{f.kind === 'need' ? 'Need' : 'Friction'}</Badge>
                <button tabIndex={-1} onClick={() => goBack(f.nav)} className="inline-flex items-center gap-1 hover:text-indigo-700 hover:underline cursor-pointer" title="Go back where it happened"><MapPin className="size-3" />{f.where}</button>· {f.when}</p>
            </div>
            <div className="flex shrink-0 gap-1.5">
              {f.status !== 'story' && <Button tabIndex={-1} size="sm" v={f.status === 'new' ? 'primary' : 'outline'} onClick={() => story(f)}>Make it a story</Button>}
              {f.status === 'new' && <Button tabIndex={-1} size="sm" onClick={() => { setMany([f.id], 'triaged'); s.say('Added to the backlog') }}>Add to backlog</Button>}
              {f.status === 'new' && <Button tabIndex={-1} size="sm" v="ghost" aria-label="Drop" title="Drop (D)" onClick={() => setMany([f.id], 'dropped')}><Trash2 className="size-3.5" /></Button>}
              {f.status !== 'new' && <Button tabIndex={-1} size="sm" v="ghost" onClick={() => setMany([f.id], 'new')}><Undo2 className="size-3.5" />Back to new</Button>}
            </div>
          </div>))}
        {list.length === 0 && <Empty title={tab === 'new' ? 'Nothing new' : 'Nothing here'} sub={tab === 'new' ? 'Press F on any screen to note a friction.' : undefined} />}
      </Card>
    </div>
  )
}
