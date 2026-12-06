import { Bot, CheckCircle2, CircleDashed, ExternalLink, GitMerge, GitPullRequest, XCircle } from 'lucide-react'
import { useState } from 'react'
import { SESSIONS } from '../data'
import { useStore } from '../store'
import { Badge, Button, Card, cx, Empty, ProjectTag } from '../ui'

const CHECKS = {
  passing: { icon: CheckCircle2, label: 'Checks pass', cls: 'text-emerald-700' },
  failing: { icon: XCircle, label: 'Checks fail', cls: 'text-rose-700' },
  running: { icon: CircleDashed, label: 'Checks running', cls: 'text-zinc-500' },
}

export function Prs() {
  const s = useStore()
  const [f, setF] = useState<'all' | 'Review requested' | 'Assigned to you'>('all')
  const list = s.prs.filter((p) => (!s.project || p.project === s.project) && (f === 'all' || p.reason === f))
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between">
        <div><h1 className="text-2xl font-semibold tracking-tight">Pull requests for you</h1>
          <p className="text-zinc-500">Where you are reviewer or assignee{s.project ? ` in ${s.project}` : ''}. Merging yourself is one click while you are present.</p></div>
        <div className="flex rounded-lg bg-zinc-100 p-0.5 text-[13px]">
          {(['all', 'Review requested', 'Assigned to you'] as const).map((x) => (
            <button key={x} onClick={() => setF(x)} className={cx('rounded-md px-3 py-1 cursor-pointer', f === x ? 'bg-white font-medium shadow-xs' : 'text-zinc-600')}>{x === 'all' ? 'All' : x}</button>))}
        </div>
      </div>
      <Card className="overflow-hidden">
        <table className="w-full text-left">
          <thead className="border-b border-zinc-100 bg-zinc-50/60 text-xs text-zinc-500">
            <tr><th className="px-4 py-2 font-medium">Pull request</th>{!s.project && <th className="px-3 font-medium">Project</th>}<th className="px-3 font-medium">Held by</th><th className="px-3 font-medium">Checks</th><th className="px-3 font-medium">Why you</th><th className="px-3 font-medium">Updated</th><th /></tr>
          </thead>
          <tbody className="divide-y divide-zinc-100">
            {list.map((p) => {
              const C = CHECKS[p.checks]; const ses = SESSIONS.find((x) => x.name === p.session)
              const url = `https://github.com/${p.repo}/pull/${p.n}`
              return (
                <tr key={p.n} className="group hover:bg-zinc-50/70">
                  <td className="px-4 py-3"><a href={url} target="_blank" className="flex items-start gap-2.5">
                    <GitPullRequest className="mt-0.5 size-4 text-emerald-600" />
                    <span><span className="block font-medium group-hover:text-indigo-700">{p.title}</span><span className="text-xs text-zinc-500">{p.repo} #{p.n} · <span className="font-mono">{p.size}</span></span></span></a></td>
                  {!s.project && <td className="px-3"><ProjectTag p={p.project} /></td>}
                  <td className="px-3">{ses ? <button onClick={() => s.openSessions(ses.id)} className="cursor-pointer"><Badge className="bg-indigo-50 text-indigo-700 ring-1 ring-indigo-200 hover:bg-indigo-100"><Bot className="size-3" />{p.session}</Badge></button> : <span className="text-xs text-zinc-500">No session</span>}</td>
                  <td className="px-3"><span className={cx('inline-flex items-center gap-1 text-xs', C.cls)}><C.icon className="size-3.5" />{C.label}</span></td>
                  <td className="px-3 text-xs text-zinc-600">{p.reason}</td>
                  <td className="px-3 text-xs text-zinc-500">{p.updated} ago</td>
                  <td className="px-4 py-3"><div className="flex justify-end gap-1.5">
                    <a href={url} target="_blank"><Button size="sm"><ExternalLink className="size-3.5" />Open on GitHub</Button></a>
                    <Button size="sm" v="primary" disabled={p.checks !== 'passing'} title={p.checks !== 'passing' ? 'Wait for the checks to pass' : `Merge #${p.n} into main`} onClick={() => s.mergePr(p.n)}><GitMerge className="size-3.5" />Merge</Button>
                  </div></td>
                </tr>
              )
            })}
          </tbody>
        </table>
        {list.length === 0 && <Empty icon={GitPullRequest} title="No pull request waits for you" sub="You will be notified when you are named reviewer." />}
      </Card>
      <p className="text-xs text-zinc-500">To let an agent merge instead, open its request and pick “Hand the merge to an agent”.</p>
    </div>
  )
}
