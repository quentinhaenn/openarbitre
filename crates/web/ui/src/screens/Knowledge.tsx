// Knowledge v2 (ST-175): a navigable list of graph nodes, an inspector with neighbours and lineage, and the open questions. Logic: ../kg.ts.
import { BookOpen, HelpCircle, Search } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { list, pilot, post, read, str, Unreachable, type Obj, type Result } from '../api.ts'
import { sentence } from '../card.ts'
import { answerWait } from '../day.ts'
import { addNodeInput, answerInput, byClass, CLASSES, classLabel, classPills, clsText, inScope, inspect, lineageOf, linkInput, mergePage, neighbours, NODE_MAX, readInput, scopeOf, searchInput, supersedeInput, toNode, toPage, toQuestions, toQuestionShow, traceInput, type KgNode, type KgScope, type NodeForm } from '../kg.ts'
import { useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { setSelection } from '../selection.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, cx, Empty, ModuleOff } from '../ui.tsx'

const SEARCH = 'arbitre.kg.search'
const QLIST = 'arbitre.kg.question.list'
const QSHOW = 'arbitre.kg.question.show'
const QANSWER = 'arbitre.kg.question.answer'
const FIELD = 'h-9 rounded-lg border border-zinc-300 bg-white px-2'
const NOT_SENT = 'Nothing was sent: the window closed or another action is running.'
const DOWN = 'The server cannot be reached. Nothing was sent.'

const modeKey = (m: KgScope) => (m.mode === 'project' ? `project:${m.project}` : m.mode)
const modeOf = (k: string): KgScope => (k.startsWith('project:') ? { mode: 'project', project: k.slice(8) } : { mode: k === 'env' ? 'env' : 'all' })

/** Sends one action on the plain route (the catalogue routes pilot-only ones) and says the outcome. */
function useSend() {
  const st = useStore()
  return async (action: string, input: Obj, ok: string): Promise<boolean> => {
    try {
      const r = await post(action, input)
      st.setSay(r.ok ? { ok: true, text: ok } : { ok: false, text: sentence(r.id, r.message) })
      if (r.ok) st.reload()
      return r.ok
    } catch (e) {
      if (!(e instanceof Unreachable)) throw e
      st.setSay({ ok: false, text: DOWN })
      return false
    }
  }
}

function AddNode({ declared, mode }: { declared: string[]; mode: KgScope }) {
  const send = useSend()
  const [f, setF] = useState<NodeForm>({ cls: 'decision', statement: '', polarity: 'positive', name: '', level: 'project', project: '', environment: 'employer', concerns: [] })
  const [files, setFiles] = useState('')
  const project = f.project || (mode.mode === 'project' ? mode.project : (declared[0] ?? ''))
  const input = addNodeInput({ ...f, project, concerns: files.split('\n') })
  const set = (p: Partial<NodeForm>) => setF({ ...f, ...p })
  const add = async () => {
    if (input && (await send('arbitre.kg.node.add', input, 'Node added.'))) {
      setF({ ...f, statement: '', name: '' })
      setFiles('')
    }
  }
  return (
    <details className="rounded-xl border border-zinc-200 bg-white px-4 py-2.5">
      <summary className="cursor-pointer text-[13px] font-medium">Add a node</summary>
      <form className="mt-3 space-y-2" onSubmit={(e) => { e.preventDefault(); void add() }}>
        <div className="flex flex-wrap items-center gap-3">
          <select aria-label="Class" value={f.cls} onChange={(e) => set({ cls: e.target.value })} className={FIELD}>
            {CLASSES.filter((c) => c !== 'question').map((c) => <option key={c} value={c}>{clsText(c)}</option>)}
          </select>
          {f.cls === 'finding' && (
            <select aria-label="Polarity" value={f.polarity} onChange={(e) => set({ polarity: e.target.value })} className={FIELD}>
              <option value="positive">positive</option>
              <option value="negative">negative</option>
            </select>
          )}
          {f.cls === 'concept' && <input aria-label="Concept name" value={f.name} onChange={(e) => set({ name: e.target.value })} placeholder="Name" className={cx(FIELD, 'w-40')} />}
          <select aria-label="Level" value={f.level} onChange={(e) => set({ level: e.target.value as NodeForm['level'] })} className={FIELD}>
            <option value="project">Project level</option>
            <option value="environment">Environment level</option>
          </select>
          {f.level === 'project' ? (
            <select aria-label="Project" value={project} onChange={(e) => set({ project: e.target.value })} className={FIELD}>
              {declared.map((p) => <option key={p}>{p}</option>)}
            </select>
          ) : (
            <select aria-label="Environment" value={f.environment} onChange={(e) => set({ environment: e.target.value })} className={FIELD}>
              <option>employer</option>
              <option>personal</option>
            </select>
          )}
          <span className="text-xs text-zinc-600 tabular-nums">{[...f.statement].length} / {NODE_MAX}</span>
        </div>
        <textarea aria-label="Statement" rows={3} value={f.statement} onChange={(e) => set({ statement: e.target.value })} placeholder="What is known" className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2" />
        <textarea aria-label="Concerns" rows={2} value={files} onChange={(e) => setFiles(e.target.value)} placeholder={f.cls === 'finding' ? 'Required, one per line: file:<repo>:<path>' : 'Optional, one per line: file:<repo>:<path>'} className="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 font-mono text-xs" />
        <Button size="sm" type="submit" disabled={!input}>Add node</Button>
      </form>
    </details>
  )
}

function Inspector({ id, onOpen }: { id: string; onOpen: (id: string) => void }) {
  const send = useSend()
  const [hops, setHops] = useState(1)
  const [better, setBetter] = useState('')
  const [rel, setRel] = useState('')
  const [other, setOther] = useState('')
  const r = useRead('arbitre.kg.read', readInput(id, hops))
  const lin = useRead('arbitre.kg.lineage', { id })
  const ins = r?.ok ? inspect(r.data) : null
  if (!r) return <Card className="col-span-7 px-8 py-7"><p className="text-[13px] text-zinc-600">Reading…</p></Card>
  if (!r.ok || !ins) return <Card className="col-span-7 px-8 py-7"><p className="text-[13px] text-rose-700">{r.ok ? 'This node cannot be read.' : sentence(r.id, r.message)}</p></Card>
  const near = neighbours(r.data)
  const lineage = lin?.ok ? lineageOf(lin.data) : []
  const link = linkInput(id, rel, other)
  const fix = supersedeInput(id, better)
  const trace = (action: 'withdraw' | 'restore') => void send(`arbitre.kg.${action}`, traceInput(id), action === 'withdraw' ? 'Withdrawn.' : 'Restored.').then((ok) => ok && onOpen(id))
  return (
    <Card className="col-span-7 px-8 py-7">
      <div className="flex flex-wrap items-center gap-1.5">
        <Badge>{classLabel(ins.node)}</Badge>
        <Badge className={ins.freshness === 'fresh' ? 'bg-emerald-50 text-emerald-800' : 'bg-amber-50 text-amber-900'}>{ins.freshness}</Badge>
        {ins.node.name && <Badge>{ins.node.name}</Badge>}
      </div>
      <p className="mt-3 max-w-prose text-[15px] leading-relaxed text-zinc-900">{ins.node.statement}</p>
      <dl className="mt-4 grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-[13px]">
        <dt className="text-zinc-600">Written by</dt>
        <dd>{ins.provenance}</dd>
        <dt className="text-zinc-600">Scope</dt>
        <dd>{ins.scope}</dd>
        <dt className="text-zinc-600">Id</dt>
        <dd className="font-mono text-xs">{ins.node.id}</dd>
      </dl>
      <div className="mt-4 flex flex-wrap items-center gap-2">
        {ins.node.withdrawn ? <Button size="sm" onClick={() => trace('restore')}>Restore</Button> : <Button size="sm" v="danger" onClick={() => trace('withdraw')}>Withdraw</Button>}
      </div>

      <h2 className="mt-5 text-[11px] font-medium tracking-wider text-zinc-600 uppercase">Where it comes from</h2>
      {lineage.length === 0 ? <p className="mt-1 text-[13px] text-zinc-600">No ancestor, question or motive.</p> : (
        <ul className="mt-1 space-y-0.5 text-[13px]">
          {lineage.map((l) => (
            <li key={l.node.id}><button className="cursor-pointer text-left text-indigo-800 hover:underline" onClick={() => onOpen(l.node.id)}>{l.node.statement}</button> <span className="text-xs text-zinc-600">({l.reason}, {clsText(l.node.cls)})</span></li>
          ))}
        </ul>
      )}

      <div className="mt-5 flex items-center gap-3">
        <h2 className="text-[11px] font-medium tracking-wider text-zinc-600 uppercase">Neighbours</h2>
        <label className="flex items-center gap-1.5 text-xs text-zinc-700">
          Hops
          <select aria-label="Hops" value={hops} onChange={(e) => setHops(Number(e.target.value))} className="h-7 rounded-md border border-zinc-300 bg-white px-1.5 text-xs">
            {[1, 2, 3].map((h) => <option key={h}>{h}</option>)}
          </select>
        </label>
      </div>
      {near.length === 0 ? <p className="mt-1 text-[13px] text-zinc-600">No neighbour within {hops} hop{hops > 1 ? 's' : ''}.</p> : (
        <ul className="mt-1 space-y-0.5 text-[13px]">
          {near.map((n) => (
            <li key={n.node.id}><button className="cursor-pointer text-left text-indigo-800 hover:underline" onClick={() => onOpen(n.node.id)}>{n.node.statement}</button> <span className="text-xs text-zinc-600">({clsText(n.node.cls)}, hop {n.hop})</span></li>
          ))}
        </ul>
      )}

      <form className="mt-5 flex items-center gap-3" onSubmit={(e) => { e.preventDefault(); if (fix && !ins.node.withdrawn) void send('arbitre.kg.supersede', fix, 'Superseded.').then((ok) => ok && setBetter('')) }}>
        <input aria-label="Corrected statement" value={better} onChange={(e) => setBetter(e.target.value)} placeholder="Corrected statement" className="h-9 flex-1 rounded-lg border border-zinc-300 bg-white px-3" />
        <Button size="sm" type="submit" disabled={!fix || ins.node.withdrawn} title={fix ? undefined : 'Write the corrected statement first.'}>Supersede</Button>
      </form>
      <div className="mt-3 flex flex-wrap items-center gap-2">
        <input aria-label="Relation" value={rel} onChange={(e) => setRel(e.target.value)} placeholder="relation (motivates)" className={cx(FIELD, 'w-44')} />
        <input aria-label="Other node id" value={other} onChange={(e) => setOther(e.target.value)} placeholder="other node id" className={cx(FIELD, 'w-44 font-mono text-xs')} />
        <Button size="sm" disabled={!link} onClick={() => link && void send('arbitre.kg.link', link, 'Linked.')}>Link</Button>
        <Button size="sm" disabled={!link} onClick={() => link && void send('arbitre.kg.unlink', link, 'Unlinked.')}>Unlink</Button>
        <span className="text-xs text-zinc-600">This node is the subject.</span>
      </div>
    </Card>
  )
}

/** The open questions: read and answered by the pilot alone, while the Touch ID window is open. */
function QuestionsCard({ onOpen }: { onOpen: (id: string) => void }) {
  const st = useStore()
  const need = st.can([QLIST])
  const answerable = st.can([QANSWER]).real
  const open = st.presence?.open === true
  const [r, setR] = useState<Result | null>(null)
  const [shown, setShown] = useState<{ id: string; r: Result } | null>(null)
  const [typed, setTyped] = useState<Record<string, string>>({})
  useEffect(() => {
    if (!need.real || !open) return
    let alive = true
    pilot(QLIST, { input: { state: 'open' } }).then((x) => alive && setR(x)).catch((e) => { if (!(e instanceof Unreachable)) throw e })
    return () => { alive = false }
  }, [need.real, open, st.gen])
  const qs = open && r?.ok ? toQuestions(r.data) : []
  const wait = answerWait(answerable, open)
  const look = (id: string) => pilot(QSHOW, { input: { id } }).then((x) => setShown({ id, r: x })).catch((e) => { if (!(e instanceof Unreachable)) throw e })
  const answer = async (id: string) => {
    const input = answerInput(id, typed[id] ?? '')
    if (!input) return
    const x = await st.run(QANSWER, input)
    st.setSay(!x ? { ok: false, text: NOT_SENT } : x.ok ? { ok: true, text: 'Answered.' } : { ok: false, text: sentence(x.id, x.message) })
    if (x?.ok) setTyped({ ...typed, [id]: '' })
  }
  const ids = (xs: string[]) => xs.map((x) => <button key={x} className="mr-1 cursor-pointer text-indigo-800 underline" onClick={() => onOpen(x)}>{x}</button>)
  return (
    <Card>
      <CardHead title="Questions for you" sub="Decisions agents are waiting on. Answering writes a Decision." />
      {!need.real && (need.moduleOff ? <ModuleOff module={need.moduleOff} className="px-4 py-3" /> : <p className="px-4 py-3 text-[13px] text-zinc-600">This server does not offer knowledge questions.</p>)}
      {need.real && !open && <p className="px-4 py-3 text-[13px] text-zinc-600">Open the Touch ID window to see and answer them: only you may decide.</p>}
      {need.real && open && r && !r.ok && <p className="px-4 py-3 text-[13px] text-rose-700">{sentence(r.id, r.message)}</p>}
      {need.real && open && r?.ok && qs.length === 0 && <Empty icon={HelpCircle} title="No open question" sub="Nothing to decide." />}
      <ul>
        {qs.map((q) => {
          const sh = shown?.id === q.id && shown.r.ok ? toQuestionShow(shown.r.data) : null
          return (
            <li key={q.id} className="space-y-2 border-t border-zinc-100 px-4 py-2.5">
              <div className="flex items-center gap-3">
                <button className="min-w-0 flex-1 cursor-pointer truncate text-left font-medium hover:underline" onClick={() => onOpen(q.id)}>{q.statement}</button>
                <Button size="sm" onClick={() => void look(q.id)}>Show</Button>
              </div>
              {shown?.id === q.id && !shown.r.ok && <p className="text-[13px] text-rose-700">{sentence(shown.r.id, shown.r.message)}</p>}
              {sh && <p className="text-xs text-zinc-600">Raises {sh.raises.length ? ids(sh.raises) : 'nothing'} · Answered by {sh.answers.length ? ids(sh.answers) : 'nobody yet'}</p>}
              <form className="flex items-center gap-2" onSubmit={(e) => { e.preventDefault(); void answer(q.id) }}>
                <input aria-label={`Decision for ${q.id}`} value={typed[q.id] ?? ''} onChange={(e) => setTyped({ ...typed, [q.id]: e.target.value })} placeholder="Your decision" className="h-8 flex-1 rounded-md border border-zinc-300 bg-white px-2.5 text-[13px]" />
                <Button size="sm" type="submit" disabled={!!wait || !answerInput(q.id, typed[q.id] ?? '')} title={wait ?? undefined}>Answer</Button>
              </form>
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

export function Knowledge() {
  const st = useStore()
  const route = useRoute()
  const [global] = useScope()
  const projects = useRead('arbitre.memory.project.list')
  const declared = projects?.ok ? list(projects.data, 'projects').flatMap((p) => str(p, 'name') ?? []) : []
  const start = (): KgScope => (route.project ? { mode: 'project', project: route.project } : scopeOf(global))
  const [mode, setMode] = useState<KgScope>(start)
  useEffect(() => setMode(start()), [route.project, global.project])
  const [q, setQ] = useState('')
  const [words, setWords] = useState('')
  const [cls, setCls] = useState('All')
  const [sel, setSel] = useState<string | null>(null)
  const [nodes, setNodes] = useState<KgNode[]>([])
  const [next, setNext] = useState<string | undefined>()
  const [failed, setFailed] = useState<Result | null>(null)
  const [meta, setMeta] = useState<Record<string, KgNode>>({})
  const asked = useRef(new Set<string>())
  const real = st.can([SEARCH]).real
  const key = JSON.stringify(searchInput(words, mode))
  useEffect(() => {
    if (!real) return
    let alive = true
    read(SEARCH, JSON.parse(key) as Obj).then((x) => {
      if (!alive) return
      setFailed(x.ok ? null : x)
      if (x.ok) {
        const p = toPage(x.data)
        setNodes(p.nodes)
        setNext(p.next)
      }
    }).catch(() => undefined)
    return () => { alive = false }
  }, [real, key, st.gen])
  const more = () => {
    if (!next) return
    void read(SEARCH, searchInput(words, mode, next)).then((x) => {
      if (!x.ok) return setFailed(x)
      const m = mergePage(nodes, toPage(x.data))
      setNodes(m.nodes)
      setNext(m.next)
    }).catch(() => undefined)
  }
  // The scope of a listed node is read once (`read`, no hop) so the scope filters can apply.
  useEffect(() => {
    for (const n of nodes) {
      if (asked.current.has(n.id)) continue
      asked.current.add(n.id)
      void read('arbitre.kg.read', readInput(n.id, 0)).then((x) => {
        const o = x.ok ? toNode(x.data) : null
        if (o) setMeta((m) => ({ ...m, [o.id]: o }))
      }).catch(() => asked.current.delete(n.id))
    }
  }, [nodes])
  const scoped = nodes.map((n) => meta[n.id] ?? n).filter((n) => inScope(mode, global.env, n))
  const pills = classPills(scoped)
  const shown = byClass(scoped, cls)
  const cur = sel ?? shown[0]?.id ?? null
  useEffect(() => {
    setSelection('node', cur ?? undefined)
    return () => setSelection('node', undefined)
  }, [cur])
  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{mode.mode === 'project' ? `What ${mode.project} knows` : 'Knowledge'}</h1>
        <p className="text-zinc-600">Decisions, findings, conventions and concepts: search by words, then follow them from node to node.</p>
      </div>
      {projects?.ok && declared.length === 0 && <Empty icon={BookOpen} title="No project declared" sub="Project knowledge needs a declared project; environment-level nodes still work." />}
      <QuestionsCard onOpen={setSel} />
      <AddNode declared={declared} mode={mode} />
      {!real ? <p className="text-[13px] text-zinc-600">This server does not offer {SEARCH}.</p> : (
        <>
          <form className="flex flex-wrap items-center gap-3" onSubmit={(e) => { e.preventDefault(); setWords(q); setSel(null) }}>
            <select aria-label="Scope" value={modeKey(mode)} onChange={(e) => { setMode(modeOf(e.target.value)); setSel(null) }} className="h-10 rounded-lg border border-zinc-300 bg-white px-2">
              <option value="all">All in environment</option>
              <option value="env">Environment-level only</option>
              {declared.map((p) => <option key={p} value={`project:${p}`}>{p}</option>)}
            </select>
            <div className="flex h-10 max-w-xl flex-1 items-center gap-2 rounded-lg border border-zinc-300 bg-white px-3">
              <Search className="size-4 text-zinc-600" aria-hidden />
              <input aria-label="Search" value={q} onChange={(e) => setQ(e.target.value)} placeholder="Search the statements…" className="flex-1 bg-transparent outline-none" />
            </div>
            <Button type="submit">Search</Button>
          </form>
          <div className="flex flex-wrap gap-1.5">
            {pills.map((p) => (
              <button key={p.cls} aria-pressed={cls === p.cls} onClick={() => setCls(p.cls)} className={cx('cursor-pointer rounded-full px-2.5 py-0.5 text-xs ring-1', cls === p.cls ? 'bg-zinc-900 text-white ring-zinc-900' : 'text-zinc-800 ring-zinc-300 hover:bg-zinc-50')}>
                {clsText(p.cls)} <span className="tabular-nums opacity-80">{p.count}</span>
              </button>
            ))}
          </div>
          {failed && !failed.ok && <p className="text-[13px] text-rose-700">{sentence(failed.id, failed.message)}</p>}
          <div className="grid grid-cols-12 gap-6">
            <Card className="col-span-5 self-start py-1">
              {shown.map((n) => (
                <button key={n.id} onClick={() => setSel(n.id)} aria-pressed={cur === n.id} className={cx('flex w-full cursor-pointer items-start gap-2.5 px-4 py-2.5 text-left', cur === n.id ? 'bg-indigo-50' : 'hover:bg-zinc-50')}>
                  <BookOpen className="mt-0.5 size-4 shrink-0 text-zinc-600" aria-hidden />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-medium">{n.statement}</span>
                    <span className="text-xs text-zinc-600">{classLabel(n)}{n.environment && ` · ${n.environment} / ${n.project ?? 'environment'}`}</span>
                  </span>
                </button>
              ))}
              {!failed && shown.length === 0 && <Empty title="Nothing found" sub="Try other words, or another scope." />}
              {next && <div className="border-t border-zinc-100 px-4 py-2"><Button size="sm" onClick={more}>More</Button></div>}
            </Card>
            {cur && <Inspector key={cur} id={cur} onOpen={setSel} />}
          </div>
        </>
      )}
    </div>
  )
}
