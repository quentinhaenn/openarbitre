import { AlertTriangle, ShieldAlert, ShieldCheck, FileCode, Bot, CheckCircle2, CircleDashed, ExternalLink, GitMerge, GitPullRequest, XCircle } from 'lucide-react'
import { useState } from 'react'
import { PR_DETAIL, SESSIONS } from '../data'
import { useStore } from '../store'
import { Badge, Button, Card, cx, Empty, ProjectTag, Sheet } from '../ui'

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
            <tr><th className="px-4 py-2 font-medium">Pull request</th>{!s.project && <th className="px-3 font-medium">Project</th>}<th className="px-3 font-medium">Session</th><th className="px-3 font-medium">Checks</th><th className="px-3 font-medium">Why you</th><th className="px-3 font-medium">Updated</th><th /></tr>
          </thead>
          <tbody className="divide-y divide-zinc-100">
            {list.map((p) => {
              const C = CHECKS[p.checks]; const ses = SESSIONS.find((x) => x.name === p.session)
              const url = `https://github.com/${p.repo}/pull/${p.n}`
              return (
                <tr key={p.n} tabIndex={0} aria-label={`Pull request #${p.n}: ${p.title}. Open its summary`} onClick={() => s.openPr(p.n)} onKeyDown={(e) => { if (e.target === e.currentTarget && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); s.openPr(p.n) } }} className="group cursor-pointer hover:bg-zinc-50/70 focus-visible:bg-indigo-50/40 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-indigo-500">
                  <td className="px-4 py-3"><span className="flex items-start gap-2.5">
                    <GitPullRequest className="mt-0.5 size-4 text-emerald-600" />
                    <span><span className="block font-medium group-hover:text-indigo-700">{p.title}</span><span className="text-xs whitespace-nowrap text-zinc-500">{p.repo} #{p.n} · <span className="font-mono">{p.size}</span> · {PR_DETAIL[p.n]?.decisions.length ?? 0} decision{PR_DETAIL[p.n]?.decisions.length === 1 ? '' : 's'}</span></span></span></td>
                  {!s.project && <td className="px-3"><ProjectTag p={p.project} /></td>}
                  <td className="px-3" onClick={(e) => e.stopPropagation()}>{ses ? <button onClick={() => s.openSessions(ses.id)} className="cursor-pointer"><Badge className="bg-indigo-50 text-indigo-700 ring-1 ring-indigo-200 hover:bg-indigo-100"><Bot className="size-3" />{p.session}</Badge></button> : <span className="text-xs text-zinc-500">No session</span>}</td>
                  <td className="px-3"><span className={cx('inline-flex items-center gap-1 text-xs', C.cls)}><C.icon className="size-3.5" />{C.label}</span></td>
                  <td className="px-3 text-xs text-zinc-600">{p.reason}</td>
                  <td className="px-3 text-xs text-zinc-500">{p.updated} ago</td>
                  <td className="px-4 py-3" onClick={(e) => e.stopPropagation()}><div className="flex justify-end gap-1.5">
                    <a href={url} target="_blank"><Button size="sm"><ExternalLink className="size-3.5" />Open on GitHub</Button></a>
                    {s.open.some((g) => g.object?.locator === `${p.repo}#${p.n}` && !g.stale)
                      ? <Button size="sm" onClick={() => s.openPr(p.n)} title="An agent merge is requested; direct merge is off"><Bot className="size-3.5" />Agent merge requested</Button>
                      : <Button size="sm" v="primary" disabled={p.checks !== 'passing'} onClick={() => s.mergePr(p.n)}><GitMerge className="size-3.5" />{p.checks !== 'passing' ? `Checks ${p.checks === 'failing' ? 'fail' : 'running'}` : 'Merge into main'}</Button>}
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

const DRISK = { high: [ShieldAlert, 'High risk', 'bg-rose-50 text-rose-700 ring-1 ring-rose-200'], medium: [AlertTriangle, 'Medium risk', 'bg-amber-50 text-amber-800 ring-1 ring-amber-200'], low: [ShieldCheck, 'Low risk', 'bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200'] } as const

export function PrSheet() {
  const s = useStore()
  const p = s.prs.find((x) => x.n === s.prId)
  const d = p && PR_DETAIL[p.n]
  const ses = p && SESSIONS.find((x) => x.name === p.session)
  const agentReq = p && s.open.find((g) => g.object?.locator === `${p.repo}#${p.n}` && !g.stale)
  const blocked = !!p && !!d && (p.checks !== 'passing' || d.invariants.some(([, ok]) => !ok))
  const H = ({ t }: { t: string }) => <h4 className="mb-2 text-[11px] font-medium uppercase tracking-wider text-zinc-500">{t}</h4>
  return (
    <Sheet open={!!p} onClose={() => s.openPr(null)} title="Pull request" width="w-[620px]">
      {p && d && <>
        <div className="px-6 pt-5 pb-4">
          <div className="mb-2 flex items-center gap-2"><ProjectTag p={p.project} /><span className="text-xs whitespace-nowrap text-zinc-500">{p.repo} #{p.n} · <span className="font-mono">{p.size}</span> · {p.reason}</span></div>
          <h2 className="text-xl font-semibold tracking-tight">{p.title}</h2>
          {ses && <p className="mt-1 text-[13px] text-zinc-500">Worked on by the session <button onClick={() => s.openSessions(ses.id)} className="font-medium text-indigo-700 hover:underline cursor-pointer">{ses.name}</button> · updated {p.updated} ago</p>}
        </div>
        <section className="border-t border-zinc-100 px-6 py-4">
          <span data-ann="decisions" /><H t={`What it decides · ${d.decisions.length} decision${d.decisions.length > 1 ? 's' : ''}`} />
          <ol className="space-y-3">{d.decisions.map((x, i) => { const [I, l, cls] = DRISK[x.risk]; return (
            <li key={i} className="rounded-lg border border-zinc-200 p-3">
              <div className="flex items-start gap-3"><span className="mt-0.5 font-mono text-xs text-zinc-500">{i + 1}</span><p className="flex-1 font-medium">{x.text}</p><Badge className={cls}><I className="size-3" />{l}</Badge></div>
              <p className="mt-1.5 ml-6 flex flex-wrap gap-x-3 gap-y-1">{x.files.map((f) => <span key={f} className="inline-flex items-center gap-1 font-mono text-[11px] text-zinc-500"><FileCode className="size-3" />{f}</span>)}</p>
            </li>) })}</ol>
        </section>
        <section className="border-t border-zinc-100 px-6 py-4">
          <span data-ann="rules" /><H t="Rules that must hold" />
          <ul className="space-y-1.5">{d.invariants.map(([t, ok]) => <li key={t} className={cx('flex items-center gap-2 text-[13px]', !ok && 'font-medium text-rose-700')}>{ok ? <CheckCircle2 className="size-4 text-emerald-600" /> : <XCircle className="size-4 text-rose-600" />}{t}{!ok && <span className="text-xs font-normal">· violated</span>}</li>)}</ul>
        </section>
        <section className="border-t border-zinc-100 px-6 py-4">
          <span data-ann="checks" /><H t="Checks" />
          <ul className="space-y-1.5">{d.checks.map(([t, st]) => { const C = CHECKS[st]; return <li key={t} className="flex items-center gap-2 text-[13px]"><C.icon className={cx('size-4', C.cls)} />{t}<span className={cx('text-xs', C.cls)}>· {st === 'passing' ? 'pass' : st === 'failing' ? 'fail' : 'running'}</span></li> })}</ul>
        </section>
        <div className="sticky bottom-0 space-y-2 border-t border-zinc-200 bg-white/95 px-6 py-4 backdrop-blur">
          {/* exclusive merge state: either I merge directly, or an agent merge is requested (never both) */}
          <p data-ann="mergestate" className="flex items-center gap-2 text-[13px]"><span className="text-zinc-500">Merge state:</span>
            {agentReq ? <Badge className="bg-indigo-50 text-indigo-800 ring-1 ring-indigo-200"><Bot className="size-3" />Agent merge requested · #{agentReq.id.slice(-4)}</Badge>
              : <Badge className="bg-zinc-100 text-zinc-800 ring-1 ring-zinc-300"><GitMerge className="size-3" />Direct merge (by you)</Badge>}</p>
          <div className="flex items-center gap-2">
          {agentReq ? <Button v="primary" onClick={() => { s.openPr(null); s.openGesture(agentReq.id) }}><Bot className="size-4" />Open the agent's request</Button> : <>
            <Button data-ann="merge" v="primary" disabled={blocked} onClick={() => { s.mergePr(p.n); s.openPr(null) }}><GitMerge className="size-4" />Merge now</Button>
            <Button data-ann="hand" disabled={blocked} onClick={() => { s.handMerge(p); s.openPr(null) }}><Bot className="size-4" />Hand to an agent</Button></>}
          <a href={`https://github.com/${p.repo}/pull/${p.n}`} target="_blank"><Button v="ghost"><ExternalLink className="size-4" />GitHub</Button></a>
          </div>
          <p className="text-xs text-zinc-500">{p.checks !== 'passing' || d.invariants.some(([, ok]) => !ok) ? `Merge blocked: ${[p.checks !== 'passing' && 'checks not passing', d.invariants.some(([, ok]) => !ok) && 'an invariant is violated'].filter(Boolean).join(' and ')}.` : s.presence ? 'No Touch ID needed (window open).' : 'Touch ID once, then the window stays open.'} Merge now and Hand to an agent exclude each other: handing it adds one request in Needs you, authorized once.</p>
        </div>
      </>}
    </Sheet>
  )
}
