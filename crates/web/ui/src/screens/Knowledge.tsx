// Knowledge (what a project knows): real search and read (`arbitre.memory.*`), one scope at a time, a project or a global scope; the notes of a request are in its panel.
import { BookOpen, Search } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, num, post, str, strings, Unreachable, type Obj, type Result } from '../api.ts'
import { sentence } from '../card.ts'
import { answerWait } from '../day.ts'
import { GLOBAL_SCOPES, scopeLabel } from '../projects.ts'
import { alertOf, assertInput, CONFIRM_NOTE, NOTE_KINDS, NOTE_MAX, QUESTION_NEEDS, statementOf } from '../questions.ts'
import { useRoute } from '../route.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, cx, Empty } from '../ui.tsx'
import { Questions } from './Questions.tsx'

type Note = { id: string; statement: string; kinds: string[]; author?: string; verified: boolean; withdrawn: boolean }
const toNote = (o: Obj): Note | null =>
  str(o, 'id') ? { id: str(o, 'id')!, statement: str(o, 'statement') ?? '', kinds: strings(o, 'kinds'), author: str(o, 'author'), verified: o.verified === true, withdrawn: o.withdrawn === true } : null

export function Knowledge() {
  const st = useStore()
  const [typed, setTyped] = useState('')
  const projects = useRead('arbitre.memory.project.list')
  const declared = projects?.ok ? list(projects.data, 'projects').flatMap((p) => str(p, 'name') ?? []) : []
  const names = projects?.ok ? [...declared, ...GLOBAL_SCOPES] : []
  const route = useRoute()
  const [project, setProject] = useState(route.project ?? '')
  useEffect(() => { if (route.project) setProject(route.project) }, [route.project])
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
  const alerted = useRead('arbitre.memory.search', { project, words: '', kinds: [], include_withdrawn: false, states: ['alerted'] }, !!project)
  const alerts = project && alerted?.ok ? list(alerted.data, 'results').flatMap((o) => { const a = alertOf(o); return a && str(o, 'id') ? [{ id: str(o, 'id')!, statement: str(o, 'statement') ?? '', ...a }] : [] }) : []
  const winOpen = st.presence?.open === true
  const seenWait = answerWait(st.can(QUESTION_NEEDS.seen).real, winOpen)
  const said = (x: Result | null, ok: string) => st.setSay(!x ? { ok: false, text: 'Nothing was sent: the window closed or another action is running.' } : x.ok ? { ok: true, text: ok } : { ok: false, text: sentence(x.id, x.message) })
  const markSeen = async (id: string) => said(await st.run('arbitre.memory.seen', { id }), 'Marked as seen.')
  const attest = async (action: 'confirm' | 'correct', input: Obj, ok: string) => {
    try {
      said(await post(`arbitre.memory.${action}`, { project, ...input }), ok)
      if (action === 'correct') setTyped('')
      st.reload()
    } catch (e) {
      if (!(e instanceof Unreachable)) throw e
      st.setSay({ ok: false, text: 'The server cannot be reached. Nothing was sent.' })
    }
  }
  const newStatement = statementOf(typed)
  const [note, setNote] = useState({ kind: 'finding', text: '', files: '' })
  const noteInput = project ? assertInput(project, note.kind, note.text, note.files) : null
  const addNote = async () => {
    if (!noteInput) return
    try {
      const r = await post('arbitre.memory.assert', noteInput)
      said(r, 'Note added.')
      if (r.ok) setNote({ ...note, text: '', files: '' })
      st.reload()
    } catch (e) {
      if (!(e instanceof Unreachable)) throw e
      st.setSay({ ok: false, text: 'The server cannot be reached. Nothing was sent.' })
    }
  }
  const atts = detail?.ok && cur ? list(detail.data, 'attestations') : []
  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{project ? `What ${project} knows` : 'Knowledge'}</h1>
        <p className="text-zinc-600">Notes of one project, or the Employer and Personal notes that hold across projects. One scope is searched at a time.</p>
      </div>
      {projects?.ok && declared.length === 0 && <Empty icon={BookOpen} title="No project declared" sub="Knowledge is kept per project." />}
      <Questions />
      {names.length > 0 && project && (
        <details className="rounded-xl border border-zinc-200 bg-white px-4 py-2.5">
          <summary className="cursor-pointer text-[13px] font-medium">Add a note to {project}</summary>
          <form className="mt-3 space-y-2" onSubmit={(e) => { e.preventDefault(); void addNote() }}>
            <div className="flex items-center gap-3">
              <select aria-label="Kind" value={note.kind} onChange={(e) => setNote({ ...note, kind: e.target.value })} className="h-9 rounded-lg border border-zinc-300 bg-white px-2">
                {NOTE_KINDS.map((k) => <option key={k}>{k}</option>)}
              </select>
              <span className="text-xs text-zinc-600 tabular-nums">{[...note.text].length} / {NOTE_MAX}</span>
            </div>
            <textarea aria-label="Note" rows={3} value={note.text} onChange={(e) => setNote({ ...note, text: e.target.value })} placeholder="What is known" className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2" />
            <textarea aria-label="Files it concerns" rows={2} value={note.files} onChange={(e) => setNote({ ...note, files: e.target.value })} placeholder="Optional, one per line: <repo>:<path>" className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 font-mono text-xs" />
            <Button size="sm" type="submit" disabled={!noteInput}>Add note</Button>
          </form>
        </details>
      )}
      {alerts.length > 0 && (
        <Card>
          <CardHead title="Alerted notes" sub="A session undid something you confirmed." />
          <ul>
            {alerts.map((a) => (
              <li key={a.id} className="flex items-center gap-3 border-t border-zinc-100 px-4 py-2.5">
                <span className="min-w-0 flex-1"><span className="block truncate font-medium">{a.statement}</span><span className="text-xs text-zinc-600">{a.text}{a.seen && ' (seen)'}</span></span>
                {!a.seen && <Button size="sm" disabled={!!seenWait} title={seenWait ?? undefined} onClick={() => void markSeen(a.id)}>Mark as seen</Button>}
              </li>
            ))}
          </ul>
        </Card>
      )}
      {names.length > 0 && (
        <form className="flex items-center gap-3" onSubmit={(e) => { e.preventDefault(); setWords(q) }}>
          <select aria-label="Project" value={project} onChange={(e) => setProject(e.target.value)} className="h-10 rounded-lg border border-zinc-300 bg-white px-2">
            {names.map((n) => <option key={n} value={n}>{scopeLabel(n)}</option>)}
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
              <div className="mt-5 flex flex-wrap items-center gap-3">
                <Button size="sm" disabled={!st.can(QUESTION_NEEDS.confirm).real} onClick={() => void attest('confirm', { id: cur.id }, 'Confirmed.')}>Confirm</Button>
                <span className="text-xs text-zinc-600">{CONFIRM_NOTE}</span>
              </div>
              <form className="mt-3 flex items-center gap-3" onSubmit={(e) => { e.preventDefault(); if (newStatement) void attest('correct', { id: cur.id, statement: newStatement }, 'Corrected.') }}>
                <input aria-label="Corrected statement" value={typed} onChange={(e) => setTyped(e.target.value)} placeholder="New statement" className="h-9 flex-1 rounded-lg border border-zinc-300 bg-white px-3" />
                <Button size="sm" type="submit" disabled={!newStatement || !st.can(QUESTION_NEEDS.correct).real} title={newStatement ? undefined : 'Write the new statement first.'}>Correct</Button>
              </form>
            </Card>
          )}
        </div>
      )}
    </div>
  )
}
