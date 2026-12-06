import { ArrowUpRight, BookOpen, CheckCircle2, GitPullRequest, PartyPopper } from 'lucide-react'
import { NOTES, PROJECTS } from '../data'
import { useStore } from '../store'
import { Card, CardHead, cx, Empty, SESSION_STATE } from '../ui'
import { GestureRow, RunLine } from './GestureRow'
import { Kpi } from './Overview'

export function ProjectHome() {
  const s = useStore()
  const p = PROJECTS.find((x) => x.id === s.project)!
  const gs = s.open.filter((g) => g.project === p.id)
  const done = s.all.filter((g) => g.project === p.id && s.runs[g.id] && s.runs[g.id].state !== 'running')
  const ses = s.sessions.filter((x) => x.project === p.id)
  const prs = s.prs.filter((x) => x.project === p.id)
  return (
    <div className="space-y-6">
      <div className="flex items-center gap-3">
        <span className={cx('grid size-10 place-items-center rounded-xl text-lg font-semibold text-white', p.color)}>{p.name[0].toUpperCase()}</span>
        <div><h1 className="text-2xl font-semibold tracking-tight">{p.name}</h1><p className="text-zinc-500">{p.blurb}</p></div>
      </div>

      <div className="grid grid-cols-4 gap-4">
        <Kpi label="Waiting for you" value={gs.length} sub={`${gs.filter((g) => g.risk === 'high').length} high risk`} />
        <Kpi label="Sessions" value={ses.length} sub={`${ses.filter((x) => x.state === 'waiting').length} waiting for you`} onClick={() => s.openSessions()} />
        <Kpi label="Pull requests for you" value={prs.length} onClick={() => s.go('prs')} />
        <Kpi label="Done today" value={done.length + 4} sub="4 before this visit" />
      </div>

      <Card className="flex items-center gap-2 overflow-x-auto px-3 py-2">
        <span className="shrink-0 px-1 text-xs font-medium text-zinc-500">Sessions</span>
        {ses.map((x) => (
          <button key={x.id} onClick={() => s.openSessions(x.id)} title={x.note}
            className="flex shrink-0 items-center gap-2 rounded-full border border-zinc-200 py-1 pr-3 pl-2.5 text-xs hover:border-zinc-300 hover:bg-zinc-50 cursor-pointer">
            <span className={cx('size-2 rounded-full', SESSION_STATE[x.state].dot)} /><span className="font-medium">{x.name}</span><span className="text-zinc-500">{SESSION_STATE[x.state].label.toLowerCase()}</span>
          </button>
        ))}
        <button onClick={() => s.openSessions()} className="ml-auto shrink-0 px-2 text-xs font-medium text-indigo-600 hover:underline cursor-pointer">Manage</button>
      </Card>

      <div className="grid grid-cols-12 gap-6">
        <div className="col-span-8 space-y-6">
          <Card className="overflow-hidden">
            <CardHead title="Needs you now" sub="Most urgent first. Click a request for its full context." right={gs.length > 5 && <button className="text-xs font-medium text-indigo-600 hover:underline cursor-pointer" onClick={() => s.go('today')}>All {gs.length} in Today</button>} />
            <div className="divide-y divide-zinc-100 border-t border-zinc-100">
              {!s.loaded && [0, 1, 2].map((i) => <div key={i} className="mx-4 my-3 h-10 animate-pulse rounded bg-zinc-100" />)}
              {gs.slice(0, 5).map((g, i) => <GestureRow key={g.id} g={g} rank={i + 1} />)}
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
              <li key={x.n}><a href={`https://github.com/${x.repo}/pull/${x.n}`} target="_blank" className="group flex items-start gap-2.5 px-4 py-2.5 hover:bg-zinc-50">
                <GitPullRequest className={cx('mt-0.5 size-4', x.checks === 'failing' ? 'text-rose-500' : 'text-emerald-600')} />
                <span className="min-w-0 flex-1"><span className="block truncate font-medium">{x.title}</span><span className="text-xs text-zinc-500">#{x.n}{x.session && ` · held by ${x.session}`}</span></span>
                <ArrowUpRight className="size-3.5 text-zinc-300 group-hover:text-zinc-600" /></a></li>))}
              {prs.length === 0 && <li className="px-4 py-3 text-[13px] text-zinc-500">None assigned to you.</li>}</ul>
          </Card>
          <Card>
            <CardHead title="What this project knows" right={<button className="text-xs font-medium text-indigo-600 hover:underline cursor-pointer" onClick={() => s.go('knowledge')}>Search</button>} />
            <ul className="border-t border-zinc-100 py-1">{NOTES.filter((n) => n.project === p.id).map((n) => (
              <li key={n.id}><button onClick={() => { s.setNoteFocus(n.id); s.go('knowledge') }} className="flex w-full items-center gap-2.5 px-4 py-1.5 text-left hover:bg-zinc-50 cursor-pointer">
                <BookOpen className="size-3.5 text-zinc-400" /><span className="flex-1 truncate">{n.title}</span><span className="text-xs text-zinc-400">{n.updated}</span></button></li>))}</ul>
          </Card>
        </div>
      </div>
    </div>
  )
}
