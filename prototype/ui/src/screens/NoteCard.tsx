// Knowledge link: opens a card in place; "Open in Knowledge" navigates.
import * as Popover from '@radix-ui/react-popover'
import { ArrowUpRight, BookOpen, Globe } from 'lucide-react'
import { useRef, useState, type ReactNode } from 'react'
import { NOTES } from '../data'
import { useStore } from '../store'
import { Badge, cx } from '../ui'

const FRESH = { fresh: ['Fresh', 'bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200'], aging: ['Getting old', 'bg-amber-50 text-amber-800 ring-1 ring-amber-200'], stale: ['Stale: check it', 'bg-rose-50 text-rose-700 ring-1 ring-rose-200'] } as const

export function NoteLink({ id, children, onNavigate }: { id: string; children?: ReactNode; onNavigate?: () => void }) {
  const s = useStore()
  const n = NOTES.find((x) => x.id === id)!
  const [open, setOpen] = useState(false)
  const t = useRef(0)
  const hover = (v: boolean) => { clearTimeout(t.current); t.current = window.setTimeout(() => setOpen(v), v ? 250 : 150) }
  const f = FRESH[n.fresh ?? 'fresh']
  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild onMouseEnter={() => hover(true)} onMouseLeave={() => hover(false)}>
        {children ?? <button className="inline-flex items-center gap-1 rounded-md bg-white px-1.5 py-0.5 text-[11px] text-zinc-600 ring-1 ring-zinc-200 hover:text-indigo-700 cursor-pointer">
          {n.project ? <BookOpen className="size-3" /> : <Globe className="size-3 text-sky-600" />}{n.title}</button>}
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content side="top" align="start" sideOffset={6} onMouseEnter={() => hover(true)} onMouseLeave={() => hover(false)} onOpenAutoFocus={(e) => e.preventDefault()}
          className="z-[70] w-80 rounded-xl border border-zinc-200 bg-white p-3.5 text-[13px] shadow-xl anim-fade">
          <div className="flex flex-wrap items-center gap-1.5">
            <Badge className={n.project ? 'bg-zinc-100 text-zinc-700' : 'bg-sky-50 text-sky-700 ring-1 ring-sky-200'}>{n.project ?? 'Global'}</Badge>
            <Badge className="bg-indigo-50 text-indigo-700">{n.kind}</Badge>
            <Badge className={f[1]}>{f[0]}</Badge>
          </div>
          <p className="mt-2 font-semibold">{n.title}</p>
          <p className="mt-1 leading-relaxed text-zinc-700">{n.body}</p>
          <p className="mt-2 text-xs text-zinc-500">Last confirmed {n.attested}</p>
          <button onClick={() => { setOpen(false); onNavigate?.(); s.setNoteFocus(n.id); s.go('knowledge', n.project) }}
            className={cx('mt-3 inline-flex items-center gap-1 text-xs font-medium text-indigo-600 hover:underline cursor-pointer')}>Open in Knowledge<ArrowUpRight className="size-3" /></button>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}
