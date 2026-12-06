import { Pin, ArrowUp, BookOpen, CheckCircle2, ChevronRight, GitPullRequest, ListChecks, PartyPopper, Play, Workflow } from 'lucide-react'
import { useState } from 'react'
import { NOTES, PROJECTS } from '../data'
import { useStore } from '../store'
import { Button, Card, CardHead, cx, Empty, SESSION_STATE, StateBadge } from '../ui'
import { GestureRow, RunLine } from './GestureRow'
import { ProgressBar } from './Progress'
import { useLevels } from './Levels'
import type { Gesture } from '../data'

export function ProjectHome() {
  const s = useStore()
  const p = PROJECTS.find((x) => x.id === s.project)!
  const lv = useLevels()
  const [all, setAll] = useState(false)
  const [f, setF] = useState<keyof typeof FILTER>('all')
  const FILTER = { all: () => true, urgent: (g: Gesture) => ['critical', 'high'].includes(lv.ofGesture(g)), merges: (g: Gesture) => g.scope === 'merge', hands: (g: Gesture) => g.form === 'by_hand' || g.form === 'checklist', choices: (g: Gesture) => g.form === 'decision', stale: (g: Gesture) => g.stale }
  const FILTERS: [keyof typeof FILTER, string][] = [['all', 'All'], ['urgent', 'Critical or high'], ['merges', 'Merges'], ['hands', 'By hand'], ['choices', 'Choices'], ['stale', 'Source changed']]
  const pins = s.pinned.filter((g) => g.project === p.id)
  const gs = s.open.filter((g) => g.project === p.id && !pins.includes(g))
  const done = s.all.filter((g) => g.project === p.id && s.runs[g.id] && s.runs[g.id].state !== 'running' && s.runs[g.id].state !== 'unknown')
  const ses = s.sessions.filter((x) => x.project === p.id)
  const prs = s.prs.filter((x) => x.project === p.id)
  return (
    <div className="space-y-6">
      <div className="flex items-center gap-3">
        <span className={cx('grid size-10 place-items-center rounded-xl text-lg font-semibold text-white', p.color)}>{p.name[0].toUpperCase()}</span>
        <div className="flex-1"><h1 className="text-2xl font-semibold tracking-tight">{p.name}</h1><p className="text-zinc-500">{p.blurb}</p></div>
        <div className="w-80"><ProgressBar project={p.id} onClick={() => s.go('progress')} /></div>
      </div>

      <Orchestrator project={p.id} />

      <Card data-ann="strip" className="flex flex-wrap items-center gap-2 px-3 py-2">
        <span className="shrink-0 px-1 text-xs font-medium text-zinc-500">Sessions</span>
        {[...ses].sort((a, b) => (a.orchestrator ? 0 : a.parent ? 1 : 2) - (b.orchestrator ? 0 : b.parent ? 1 : 2)).map((x, i, arr) => (<span key={x.id} className="flex shrink-0 items-center gap-2">
          {x.parent && arr[i - 1]?.orchestrator && <ChevronRight className="size-3.5 text-zinc-300" />}
          {!x.parent && !x.orchestrator && arr[i - 1]?.parent && <span className="mx-1 h-4 w-px bg-zinc-200" />}
          <button onClick={() => s.openSessions(x.id)} title={x.note}
            className="flex shrink-0 items-center gap-2 rounded-full border border-zinc-200 py-1 pr-3 pl-2.5 text-xs hover:border-zinc-300 hover:bg-zinc-50 cursor-pointer">
            {x.orchestrator ? <Workflow className="size-3.5 text-indigo-600" /> : <span className={cx('size-2 rounded-full', SESSION_STATE[x.state].dot)} />}<span className="font-medium">{x.name}</span><span className="text-zinc-500">{SESSION_STATE[x.state].label.toLowerCase()}</span>
          </button></span>
        ))}
        <button onClick={() => s.openSessions()} className="ml-auto shrink-0 px-2 text-xs font-medium text-indigo-600 hover:underline cursor-pointer">Manage</button>
      </Card>

      <div className="grid grid-cols-12 gap-6">
        <div className="col-span-8 space-y-6">
          {pins.length > 0 && <Card data-ann="pinned" className="overflow-hidden border-violet-200">
            <CardHead title={<span className="flex items-center gap-2"><Pin className="size-4 text-violet-600" />In progress for you</span>} sub="Stays here until every sub-step is ticked or you close it." />
            <div className="divide-y divide-zinc-100 border-t border-zinc-100">{pins.map((g) => <GestureRow key={g.id} g={g} />)}</div>
          </Card>}
          <Card className="overflow-hidden">
            <span data-ann="needs" /><CardHead title="Needs you now" sub="Most urgent first. Click a request for its full context." right={gs.length > 5 && <button className="text-xs font-medium text-indigo-600 hover:underline cursor-pointer" onClick={() => setAll(!all)}>{all ? 'Top 5 only' : `See all ${gs.length}`}</button>} />
            {all && <div className="flex flex-wrap gap-1.5 px-4 pb-2.5">{FILTERS.map(([k, l]) => (
              <button key={k} onClick={() => setF(k)} className={cx('rounded-full px-2.5 py-0.5 text-xs ring-1 cursor-pointer', f === k ? 'bg-zinc-900 text-white ring-zinc-900' : 'text-zinc-700 ring-zinc-300 hover:bg-zinc-50')}>
                {l} <span className="tabular-nums opacity-70">{gs.filter(FILTER[k]).length}</span></button>))}</div>}
            <div className="divide-y divide-zinc-100 border-t border-zinc-100">
              {!s.loaded && [0, 1, 2].map((i) => <div key={i} className="mx-4 my-3 h-10 animate-pulse rounded bg-zinc-100" />)}
              {(all ? gs.filter(FILTER[f]) : gs.slice(0, 5)).map((g, i) => <GestureRow key={g.id} g={g} rank={i + 1} />)}
              {!all && gs.length > 5 && <button onClick={() => setAll(true)} className="w-full px-4 py-2 text-left text-xs font-medium text-indigo-600 hover:bg-zinc-50 cursor-pointer">See all {gs.length} requests, with filters</button>}
              {s.loaded && gs.length === 0 && <Empty icon={PartyPopper} title="Nothing waits for you in this project" sub="Its sessions are working on their own." />}
            </div>
          </Card>
          {done.length > 0 && (
            <Card>
              <CardHead title="Done in this visit" />
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{done.map((g) => (
                <li key={g.id} className="flex items-center gap-3 px-4 py-2.5"><CheckCircle2 className="size-4 text-zinc-300" /><span className="flex-1 text-zinc-600">{g.title}</span><RunLine r={s.runs[g.id]} /></li>))}</ul>
            </Card>
          )}
        </div>
        <div className="col-span-4 space-y-6">
          <Card>
            <CardHead title="Pull requests for you" right={<button className="text-xs font-medium text-indigo-600 hover:underline cursor-pointer" onClick={() => s.go('prs')}>All</button>} />
            <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{prs.map((x) => (
              <li key={x.n}><button onClick={() => s.openPr(x.n)} className="group flex w-full items-start gap-2.5 px-4 py-2.5 text-left hover:bg-zinc-50 cursor-pointer">
                <GitPullRequest className={cx('mt-0.5 size-4', x.checks === 'failing' ? 'text-rose-500' : 'text-emerald-600')} />
                <span className="min-w-0 flex-1"><span className="block truncate font-medium">{x.title}</span><span className="text-xs text-zinc-500">#{x.n}{x.session && ` · worked on by ${x.session}`}</span></span>
                <ChevronRight className="size-3.5 text-zinc-300 group-hover:text-zinc-600" /></button></li>))}
              {prs.length === 0 && <li className="px-4 py-3 text-[13px] text-zinc-500">None assigned to you.</li>}</ul>
          </Card>
          <Card>
            <CardHead title="What this project knows" right={<button className="text-xs font-medium text-indigo-600 hover:underline cursor-pointer" onClick={() => s.go('knowledge')}>Search</button>} />
            <ul className="border-t border-zinc-100 py-1">{NOTES.filter((n) => n.project === p.id).map((n) => (
              <li key={n.id}><button onClick={() => { s.setNoteFocus(n.id); s.go('knowledge') }} className="flex w-full items-center gap-2.5 px-4 py-1.5 text-left hover:bg-zinc-50 cursor-pointer">
                <BookOpen className="size-3.5 text-zinc-500" /><span className="flex-1 truncate">{n.title}</span><span className="text-xs text-zinc-500">{n.updated}</span></button></li>))}</ul>
          </Card>
        </div>
      </div>
    </div>
  )
}

function Orchestrator({ project }: { project: string }) {
  const s = useStore()
  const o = s.orchestratorOf(project)
  const [v, setV] = useState('')
  const [open, setOpen] = useState(false)
  if (!o) return (
    <Card className="flex items-center gap-3 border-dashed px-4 py-2.5">
      <Workflow className="size-4 text-zinc-500" />
      <p className="flex-1 text-[13px]"><b className="font-semibold">No orchestrator running.</b> <span className="text-zinc-500">It runs this project's stories step by step and asks you the decisions.</span></p>
      <Button size="sm" v="primary" onClick={() => s.startOrch(project)}><Play className="size-3.5" />Start the orchestrator</Button>
    </Card>
  )
  const kids = s.sessions.filter((x) => x.parent === o.id)
  const chat = s.orchChat[project] ?? []
  const send = () => { if (!v.trim()) return; if (/^(new story|new task|start|do|add)\b/i.test(v.trim())) s.setNewTask({ project, title: v.replace(/^(new story:?|new task:?|start|do|add)\s*/i, '') }); else s.tellOrch(project, v); setV('') }
  if (!open) return (
    <Card data-ann="orch" className="flex items-center gap-3 px-4 py-2.5">
      <span className="grid size-7 place-items-center rounded-lg bg-indigo-600 text-white"><Workflow className="size-4" /></span>
      <p className="min-w-0 flex-1 truncate text-[13px]"><b className="font-semibold">Orchestrator</b> <span className="text-zinc-500">· {o.note}</span></p>
      <StateBadge s={o.state} />
      <Button size="sm" onClick={() => setOpen(true)}>Talk to it</Button>
    </Card>
  )
  return (
    <Card className="grid grid-cols-12 overflow-hidden">
      <div className="col-span-5 border-r border-zinc-100 px-5 py-4">
        <div className="flex items-center gap-3">
          <span className="grid size-10 place-items-center rounded-xl bg-indigo-600 text-white"><Workflow className="size-5" /></span>
          <div className="flex-1"><p className="font-semibold">Orchestrator</p><p className="text-xs text-zinc-500">Runs this project's stories step by step and asks you the decisions · {kids.length} agents under it</p></div>
          <StateBadge s={o.state} />
        </div>
        <p className="mt-4 text-[11px] font-medium uppercase tracking-wider text-zinc-500">Doing now</p>
        <p className="mt-1 font-medium">{o.note}</p>
        <ol className="mt-3 space-y-1 border-l border-zinc-200 pl-3">{o.log.map((l) => <li key={l} className="text-xs text-zinc-600">{l}</li>)}</ol>
        <div className="mt-4 flex gap-2">
          <Button size="sm" onClick={() => s.go('progress')}><ListChecks className="size-3.5" />Progress</Button>
          <Button size="sm" onClick={() => s.setNewTask({ project })}>New story</Button>
          <Button size="sm" v="ghost" onClick={() => s.openSessions(o.id)}>Its sessions</Button>
          <Button size="sm" v="ghost" onClick={() => setOpen(false)}>Fold</Button>
        </div>
      </div>
      <div className="col-span-7 flex h-[240px] flex-col bg-zinc-50/50">
        <div className="flex-1 space-y-2.5 overflow-y-auto px-4 py-3">
          {chat.map((m, i) => <div key={i} className={cx('max-w-[85%] rounded-2xl px-3.5 py-2 text-[13px] leading-relaxed', m.me ? 'ml-auto bg-zinc-900 text-white' : 'bg-zinc-100 text-zinc-800')}>{m.t}</div>)}
        </div>
        <div className="m-3 mt-0 flex items-center gap-2 rounded-lg border border-zinc-200 px-2 focus-within:border-indigo-400 focus-within:ring-2 focus-within:ring-indigo-100">
          <input value={v} onChange={(e) => setV(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && send()} placeholder={`Talk to the ${project} orchestrator… (“new story: …” starts one)`} className="h-9 flex-1 bg-transparent text-[13px] outline-none" />
          <button aria-label="Send" disabled={!v} onClick={send} className="grid size-7 place-items-center rounded-md bg-zinc-900 text-white disabled:opacity-30 cursor-pointer"><ArrowUp className="size-4" /></button>
        </div>
      </div>
    </Card>
  )
}
