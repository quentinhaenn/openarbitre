import { BookOpen, Globe, Plus, Search } from 'lucide-react'
import { useState } from 'react'
import { globalFor, NOTES, type Note } from '../data'
import { useStore } from '../store'
import { Badge, Button, Card, cx, Empty, ProjectTag } from '../ui'

export const NoteTag = ({ n }: { n: Note }) => n.project ? <ProjectTag p={n.project} /> : <Badge className="bg-sky-50 text-sky-700 ring-1 ring-sky-200"><Globe className="size-3" />Global</Badge>

export function Knowledge() {
  const s = useStore()
  const [q, setQ] = useState('')
  const [every, setEvery] = useState(false)
  const [withGlobal, setWithGlobal] = useState(false)
  const match = (n: Note) => (n.title + n.body + n.tags.join(' ')).toLowerCase().includes(q.toLowerCase())
  const p = s.project
  const extra = p ? globalFor(p) : []
  const notes = NOTES.filter((n) => match(n) && (p ? n.project === p || (withGlobal && extra.includes(n)) : every || !n.project))
  const cur = notes.find((n) => n.id === s.noteFocus) ?? notes[0]
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between">
        <div><h1 className="text-2xl font-semibold tracking-tight">{p ? `What ${p} knows` : 'Knowledge'}</h1>
          <p className="text-zinc-500">{p ? `Notes written by the sessions of ${p}. Other projects are not searched.` : 'Your own know-how and the conventions shared by every project.'}</p></div>
        {!p && <Button onClick={() => s.say('New global note: to come')}><Plus className="size-4" />New note</Button>}
      </div>
      <div className="flex items-center gap-3">
        <div className="flex h-10 max-w-xl flex-1 items-center gap-2 rounded-lg border border-zinc-200 bg-white px-3 focus-within:border-indigo-400 focus-within:ring-2 focus-within:ring-indigo-100">
          <Search className="size-4 text-zinc-400" /><input value={q} onChange={(e) => setQ(e.target.value)} placeholder={p ? `Search ${p}…` : every ? 'Search global notes and every project…' : 'Search global notes…'} className="flex-1 bg-transparent outline-none" />
        </div>
        {!p && <div className="flex rounded-lg bg-zinc-100 p-0.5 text-[13px]">{[['Global only', false], ['Also every project', true]].map(([l, v]) => (
          <button key={String(l)} onClick={() => setEvery(v as boolean)} className={cx('rounded-md px-3 py-1 cursor-pointer', every === v ? 'bg-white font-medium shadow-xs' : 'text-zinc-600')}>{l}</button>))}</div>}
        {p && extra.length > 0 && <button onClick={() => setWithGlobal(!withGlobal)} className="inline-flex items-center gap-1.5 text-[13px] text-sky-700 hover:underline cursor-pointer">
          <Globe className="size-3.5" />{withGlobal ? 'Hide' : 'Also relevant:'} {extra.length} global notes</button>}
      </div>
      <div className="grid grid-cols-12 gap-6">
        <Card className="col-span-4 self-start py-1">
          {notes.map((n) => (
            <button key={n.id} onClick={() => s.setNoteFocus(n.id)} className={cx('flex w-full items-start gap-2.5 px-4 py-2.5 text-left cursor-pointer', cur?.id === n.id ? 'bg-indigo-50/70' : 'hover:bg-zinc-50')}>
              {n.project ? <BookOpen className="mt-0.5 size-4 shrink-0 text-zinc-400" /> : <Globe className="mt-0.5 size-4 shrink-0 text-sky-500" />}
              <span className="min-w-0 flex-1"><span className="block font-medium">{n.title}</span><span className="block truncate text-xs text-zinc-500">{n.body}</span>
                {((!p && every) || (p && !n.project)) && <span className="mt-1 block"><NoteTag n={n} /></span>}</span>
            </button>))}
          {notes.length === 0 && <Empty title="Nothing found" sub={p ? 'Try another word.' : every ? 'Try another word.' : 'Try “Also every project”.'} />}
        </Card>
        {cur && <Card className="col-span-8 px-8 py-7">
          <NoteTag n={cur} />
          <h2 className="mt-2 text-xl font-semibold tracking-tight">{cur.title}</h2>
          <p className="mt-1 text-xs text-zinc-500">Updated {cur.updated} ago · tags: {cur.tags.join(', ')}{cur.relevant && ` · relevant to ${cur.relevant.join(', ')}`}</p>
          <p className="mt-5 max-w-prose text-[15px] leading-relaxed text-zinc-800">{cur.body}</p>
        </Card>}
      </div>
    </div>
  )
}
