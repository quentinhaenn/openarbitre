import { BookOpen, Search } from 'lucide-react'
import { useState } from 'react'
import { NOTES } from '../data'
import { useStore } from '../store'
import { Card, cx, Empty, ProjectTag } from '../ui'

export function Knowledge() {
  const s = useStore()
  const [q, setQ] = useState('')
  const notes = NOTES.filter((n) => (!s.project || n.project === s.project) && (n.title + n.body + n.tags.join(' ')).toLowerCase().includes(q.toLowerCase()))
  const cur = notes.find((n) => n.id === s.noteFocus) ?? notes[0]
  return (
    <div className="space-y-5">
      <div><h1 className="text-2xl font-semibold tracking-tight">What {s.project ?? 'your projects'} know{s.project ? 's' : ''}</h1>
        <p className="text-zinc-500">{s.project ? `Notes written by the sessions of ${s.project}. Other projects are not searched.` : 'Notes of every project.'}</p></div>
      <div className="flex h-10 max-w-xl items-center gap-2 rounded-lg border border-zinc-200 bg-white px-3 focus-within:border-indigo-400 focus-within:ring-2 focus-within:ring-indigo-100">
        <Search className="size-4 text-zinc-400" /><input value={q} onChange={(e) => setQ(e.target.value)} placeholder={`Search ${s.project ?? 'all projects'}…`} className="flex-1 bg-transparent outline-none" />
      </div>
      <div className="grid grid-cols-12 gap-6">
        <Card className="col-span-4 self-start py-1">
          {notes.map((n) => (
            <button key={n.id} onClick={() => s.setNoteFocus(n.id)} className={cx('flex w-full items-start gap-2.5 px-4 py-2.5 text-left cursor-pointer', cur?.id === n.id ? 'bg-indigo-50/70' : 'hover:bg-zinc-50')}>
              <BookOpen className="mt-0.5 size-4 shrink-0 text-zinc-400" /><span className="min-w-0"><span className="block font-medium">{n.title}</span><span className="block truncate text-xs text-zinc-500">{n.body}</span></span>
            </button>))}
          {notes.length === 0 && <Empty title="Nothing found" sub="Try another word." />}
        </Card>
        {cur && <Card className="col-span-8 px-8 py-7">
          <ProjectTag p={cur.project} />
          <h2 className="mt-2 text-xl font-semibold tracking-tight">{cur.title}</h2>
          <p className="mt-1 text-xs text-zinc-500">Updated {cur.updated} ago · tags: {cur.tags.join(', ')}</p>
          <p className="mt-5 max-w-prose text-[15px] leading-relaxed text-zinc-800">{cur.body}</p>
        </Card>}
      </div>
    </div>
  )
}
