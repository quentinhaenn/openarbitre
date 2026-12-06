// One story: its steps and planned implementation tasks, the shared source of truth with the orchestrator.
import { ArrowLeft, Bot, GitPullRequest, Workflow } from 'lucide-react'
import { useState } from 'react'
import { storyState, type TaskState } from '../data'
import { useStore } from '../store'
import { Badge, Card, cx, Empty } from '../ui'
import { NoteLink } from './NoteCard'
import { PrBadge, STATE_LABEL, Steps, TASK, ZoneBadge } from './Progress'

const ORDER: TaskState[] = ['progress', 'blocked', 'todo', 'done']

export function StoryScreen() {
  const s = useStore()
  const p = s.project!
  const x = s.storiesOf(p).find((y) => y.id === s.storyId)
  const [f, setF] = useState<TaskState | 'all'>('all')
  if (!x) return <Empty title="Story not found" sub="It may belong to another project." />
  const st = storyState(x)
  const count = (k: TaskState) => x.tasks.filter((t) => t.state === k).length
  const tasks = x.tasks.filter((t) => f === 'all' || t.state === f).sort((a, b) => ORDER.indexOf(a.state) - ORDER.indexOf(b.state))
  const ask = s.open.find((g) => g.orch === x.id)
  const orch = s.orchestratorOf(p)
  const withNotes = x.tasks.some((t) => t.notes?.length)
  return (
    <div className="space-y-6">
      <div className="flex items-start justify-between gap-6">
        <div>
          <button onClick={() => s.go('progress')} className="mb-2 inline-flex items-center gap-1 text-xs text-zinc-500 hover:text-zinc-900 cursor-pointer"><ArrowLeft className="size-3" />All stories</button>
          <p className="flex items-center gap-2 text-xs text-zinc-500"><span className="font-mono">{x.id}</span><ZoneBadge x={x} /><Badge className={STATE_LABEL[st][1]}>{STATE_LABEL[st][0]}</Badge></p>
          <h1 className="mt-1 text-2xl font-semibold tracking-tight">{x.title}</h1>
          {x.wait && <p className="mt-1 text-[13px] text-amber-800">Waiting for you: {x.wait}{ask && <> · <button className="font-medium text-indigo-600 hover:underline cursor-pointer" onClick={() => s.openGesture(ask.id)}>Open the request</button></>}</p>}
        </div>
        <div className="flex flex-col items-end gap-2"><PrBadge project={p} pr={x.pr} />
          {orch && <span className="inline-flex items-center gap-1 text-xs text-zinc-500"><Workflow className="size-3.5 text-indigo-600" />Followed by the {p} orchestrator</span>}</div>
      </div>

      <Card className="px-3 pt-5 pb-3"><Steps x={x} big /></Card>

      <Card className="overflow-hidden">
        <div className="flex items-center justify-between px-4 pt-3.5 pb-2">
          <div><h3 className="text-sm font-semibold">Implementation tasks</h3>
            <p className="text-xs text-zinc-500">{x.tasks.length ? `${count('done')} of ${x.tasks.length} done · from the story's plan; agents update it as they work` : 'No plan yet: tasks appear at step 4 (Plan).'}</p></div>
          {x.tasks.length > 0 && <div className="flex rounded-lg bg-zinc-100 p-0.5 text-xs">{(['all', ...ORDER] as const).map((k) => (
            <button key={k} onClick={() => setF(k)} className={cx('rounded-md px-2.5 py-1 cursor-pointer', f === k ? 'bg-white font-medium shadow-xs' : 'text-zinc-600')}>
              {k === 'all' ? 'All' : TASK[k][2]} <span className="text-zinc-400 tabular-nums">{k === 'all' ? x.tasks.length : count(k)}</span></button>))}</div>}
        </div>
        {x.tasks.length > 0 && <table className="w-full text-left">
          <thead className="border-y border-zinc-100 bg-zinc-50/60 text-xs text-zinc-500"><tr>
            <th className="py-2 pl-4 font-medium">Task</th><th className="px-3 font-medium">Status</th><th className="px-3 font-medium">Pull request</th><th className="px-3 font-medium">Session</th>{withNotes && <th className="px-3 font-medium">Knowledge</th>}<th className="px-4 font-medium">Last update</th></tr></thead>
          <tbody className="divide-y divide-zinc-100">{tasks.map((t) => {
            const [I, cls, label] = TASK[t.state]
            const ses = s.sessions.find((y) => y.name === t.session)
            return (
              <tr key={t.id} className={cx('hover:bg-zinc-50/70', t.state === 'progress' && 'bg-indigo-50/30', t.state === 'blocked' && 'bg-amber-50/40')}>
                <td className="py-2.5 pl-4"><span className="mr-2.5 font-mono text-xs text-zinc-400">{t.id}</span><span className={cx(t.state === 'done' && 'text-zinc-500')}>{t.title}</span></td>
                <td className="px-3"><span className="inline-flex items-center gap-1.5 text-xs whitespace-nowrap"><I className={cx('size-3.5', cls)} />{label}{t.state === 'blocked' && (() => {
                  const g = s.open.find((y) => y.project === p && t.title.toLowerCase().split(/\W+/).filter((w) => w.length > 3).some((w) => y.title.toLowerCase().includes(w)))
                  return g ? <button onClick={() => s.openGesture(g.id)} className="cursor-pointer"><Badge className="bg-amber-100 text-amber-900 ring-1 ring-amber-300 hover:bg-amber-200">needs you: open the request</Badge></button> : <Badge className="bg-amber-50 text-amber-800">needs you</Badge>
                })()}</span></td>
                <td className="px-3">{t.pr ? <a href={p === 'openarbitre' ? `https://github.com/quentinhaenn/openarbitre/pull/${t.pr}` : `https://github.com/acme/${p}/pull/${t.pr}`} target="_blank" className="inline-flex items-center gap-1 text-xs text-zinc-600 hover:text-indigo-700"><GitPullRequest className="size-3" />#{t.pr}</a> : <span className="text-xs text-zinc-400">none yet</span>}</td>
                <td className="px-3">{t.session ? ses ? <button onClick={() => s.openSessions(ses.id)} className="cursor-pointer"><Badge className="bg-indigo-50 text-indigo-700 ring-1 ring-indigo-200 hover:bg-indigo-100"><Bot className="size-3" />{t.session}</Badge></button>
                  : <span className="inline-flex items-center gap-1 text-xs text-zinc-500"><Bot className="size-3" />{t.session}</span> : <span className="text-xs text-zinc-400">nobody yet</span>}</td>
                {withNotes && <td className="px-3"><span className="flex flex-wrap gap-1">{(t.notes ?? []).map((id) => <NoteLink key={id} id={id} />)}</span></td>}
                <td className="px-4 text-xs whitespace-nowrap text-zinc-500">{t.updated && /^\d{4}-/.test(t.updated) ? new Date(t.updated).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' }) : t.updated ?? '–'}</td>
              </tr>)
          })}</tbody>
        </table>}
      </Card>
    </div>
  )
}
