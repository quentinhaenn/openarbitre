// Knowledge (what a project knows): real search and read (`arbitre.memory.*`), one scope at a time, a project or a global scope; the notes of a request are in its panel.
import { BookOpen, Search } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, num, str, strings, type Obj } from '../api.ts'
import { useRead, useStore } from '../store.tsx'
import { GLOBAL_SCOPES } from '../projects.ts'
import { Badge, Button, Card, cx, Empty } from '../ui.tsx'

type Note = { id: string; statement: string; kinds: string[]; author?: string; verified: boolean; withdrawn: boolean }
const toNote = (o: Obj): Note | null =>
  str(o, 'id') ? { id: str(o, 'id')!, statement: str(o, 'statement') ?? '', kinds: strings(o, 'kinds'), author: str(o, 'author'), verified: o.verified === true, withdrawn: o.withdrawn === true } : null

function DeclareProject() {
  const s = useStore()
  const [v, setV] = useState({ name: '', environment: 'employer', repos: '' })
  return (
    <Card className="p-4">
      <p className="font-medium">Declare a project</p>
      <p className="text-xs text-zinc-600">Knowledge is kept per project. Declaring one asks Touch ID.</p>
      <form
        className="mt-3 grid grid-cols-3 gap-3"
        onSubmit={(e) => {
          e.preventDefault()
          void s.setting('arbitre.memory.project.set', { name: v.name.trim(), environment: v.environment, repos: v.repos.split(',').map((r) => r.trim()).filter(Boolean) })
        }}
      >
        <label className="text-[13px] text-zinc-700">Name<input required value={v.name} onChange={(e) => setV({ ...v, name: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2.5" /></label>
        <label className="text-[13px] text-zinc-700">Environment
          <select value={v.environment} onChange={(e) => setV({ ...v, environment: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2">
            <option value="employer">employer</option>
            <option value="personal">personal</option>
          </select>
        </label>
        <label className="text-[13px] text-zinc-700">Repositories, comma separated<input value={v.repos} onChange={(e) => setV({ ...v, repos: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2.5" /></label>
        <div className="col-span-3 flex justify-end"><Button type="submit" size="sm" v="primary">Declare</Button></div>
      </form>
    </Card>
  )
}

export function Knowledge() {
  const projects = useRead('arbitre.memory.project.list')
  const declared = projects?.ok ? list(projects.data, 'projects').flatMap((p) => str(p, 'name') ?? []) : []
  const names = projects?.ok ? [...declared, ...GLOBAL_SCOPES] : []
  const [project, setProject] = useState('')
  const [q, setQ] = useState('')
  const [words, setWords] = useState('')
  const [open, setOpen] = useState<string | null>(null)
  useEffect(() => {
    if (!project && names[0]) setProject(names[0])
  }, [project, names])
  const search = useRead('arbitre.memory.search', { project, words, kinds: [], include_withdrawn: false })
  const notes = project && search?.ok ? list(search.data, 'results').flatMap((o) => toNote(o) ?? []) : []
  const cur = notes.find((n) => n.id === open) ?? notes[0]
  const detail = useRead('arbitre.memory.read', { project, id: cur?.id ?? '' })
  const atts = detail?.ok && cur ? list(detail.data, 'attestations') : []
  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{project ? `What ${project} knows` : 'Knowledge'}</h1>
        <p className="text-zinc-600">Notes of one project, or global notes (`global:employer`, `global:personal`) that hold across projects. One scope is searched at a time.</p>
      </div>
      {projects?.ok && declared.length === 0 && <Empty icon={BookOpen} title="No project declared" sub="Knowledge is kept per project: declare one below." />}
      {projects?.ok &&
        (declared.length === 0 ? (
          <DeclareProject />
        ) : (
          <details>
            <summary className="cursor-pointer text-[13px] text-indigo-700">Declare another project</summary>
            <div className="mt-2"><DeclareProject /></div>
          </details>
        ))}
      {names.length > 0 && (
        <form className="flex items-center gap-3" onSubmit={(e) => { e.preventDefault(); setWords(q) }}>
          <select aria-label="Project" value={project} onChange={(e) => setProject(e.target.value)} className="h-10 rounded-lg border border-zinc-300 bg-white px-2">
            {names.map((n) => <option key={n}>{n}</option>)}
          </select>
          <div className="flex h-10 max-w-xl flex-1 items-center gap-2 rounded-lg border border-zinc-300 bg-white px-3">
            <Search className="size-4 text-zinc-600" aria-hidden />
            <input aria-label="Search" value={q} onChange={(e) => setQ(e.target.value)} placeholder={`Search ${project}…`} className="flex-1 bg-transparent outline-none" />
          </div>
          <Button type="submit">Search</Button>
        </form>
      )}
      {names.length > 0 && (
        <div className="grid grid-cols-12 gap-6">
          <Card className="col-span-4 self-start py-1">
            {notes.map((n) => (
              <button key={n.id} onClick={() => setOpen(n.id)} aria-pressed={cur?.id === n.id} className={cx('flex w-full cursor-pointer items-start gap-2.5 px-4 py-2.5 text-left', cur?.id === n.id ? 'bg-indigo-50' : 'hover:bg-zinc-50')}>
                <BookOpen className="mt-0.5 size-4 shrink-0 text-zinc-600" aria-hidden />
                <span className="min-w-0 flex-1"><span className="block truncate font-medium">{n.statement}</span><span className="text-xs text-zinc-600">{n.kinds.join(', ')}</span></span>
              </button>
            ))}
            {search?.ok && notes.length === 0 && <Empty title="Nothing found" sub="Try another word." />}
          </Card>
          {cur && (
            <Card className="col-span-8 px-8 py-7">
              <div className="flex flex-wrap gap-1.5">{cur.kinds.map((k) => <Badge key={k}>{k}</Badge>)}{cur.verified && <Badge className="bg-emerald-50 text-emerald-800">Verified author</Badge>}</div>
              <p className="mt-3 max-w-prose text-[15px] leading-relaxed text-zinc-900">{cur.statement}</p>
              <h2 className="mt-5 text-[11px] font-medium tracking-wider text-zinc-600 uppercase">Last confirmed by</h2>
              <ul className="mt-1 space-y-0.5 text-[13px] text-zinc-700">
                {atts.map((a) => <li key={str(a, 'id')}>{str(a, 'author')}{num(a, 'at') !== undefined && ` · ${new Date(num(a, 'at')!).toLocaleString('en-GB')}`}</li>)}
              </ul>
            </Card>
          )}
        </div>
      )}
    </div>
  )
}
