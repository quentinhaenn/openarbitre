// Overview (frame 01a): numbers, project cards with story progress, ranked by critical + high; "My agent" chat (ST-71).
import type { ReactNode } from 'react'
import { list, num, str, type Obj } from '../api.ts'
import { only, idsOf, type ProjectRow } from '../projects.ts'
import { needsEntries, ofProject } from '../progress.ts'
import { fold, urgency } from '../roadmap.ts'
import { href } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Card, Empty, NotYet } from '../ui.tsx'
import { hm } from '../model.ts'
import { GetStarted } from './GetStarted.tsx'
import { ACTION as LIMITS, blockedText } from '../usage.ts'
import type { Orchestrator } from '../orchestrator.ts'
import { MyAgent } from './MyAgent.tsx'
import { OrchestratorCardLine, useOrchestrators } from './Orchestrator.tsx'
import { SummaryBar, useStories } from './Progress.tsx'

const Kpi = ({ label, value, sub, to }: { label: string; value: ReactNode; sub?: string; to?: string }) => (
  <Card className="px-4 py-3.5">
    <p className="text-xs font-medium text-zinc-600">{label}</p>
    <p className="mt-1 text-[28px] leading-none font-semibold tracking-tight tabular-nums">{to ? <a className="hover:underline" href={to}>{value}</a> : value}</p>
    {sub && <p className="mt-2 text-xs text-zinc-600">{sub}</p>}
  </Card>
)

function ProjectCard({ p, o, high }: { p: ProjectRow; o?: Orchestrator; high: number }) {
  const { cards } = useStore()
  const all = useStories(p.repos) // ponytail: one read per card; one batched read when projects pass ~10
  const mine = all ? ofProject(all, p.repos) : []
  const top = only(cards, idsOf(p, 'requests')).slice(0, 2)
  return (
    <Card className="flex flex-col gap-3 px-4 py-3.5">
      <div className="flex items-center justify-between gap-2">
        <a className="truncate font-semibold hover:underline" href={href({ page: 'project', project: p.name })}>{p.name}</a>
        <Badge className="bg-rose-700 text-white">Needs you now</Badge>
      </div>
      <p className="text-xs text-zinc-600">
        <span className="tabular-nums">{p.waiting + needsEntries(mine).length}</span> waiting{p.critical + high > 0 && <> ({p.critical} critical, {high} high)</>} · <span className="tabular-nums">{p.live}</span> running
      </p>
      {o && <OrchestratorCardLine o={o} />}
      {mine.length > 0 && <SummaryBar stories={mine} card />}
      {top.length > 0 && (
        <ul className="space-y-1 text-[13px]">
          {top.map((c) => (
            <li key={c.id} className="truncate">
              <a className="hover:underline" href={href({ page: 'needs', g: c.id })}>{c.title}</a>
            </li>
          ))}
        </ul>
      )}
    </Card>
  )
}

export function Overview() {
  const { cards, loaded } = useStore()
  const sessions = useRead('agents.session.list')
  const plan = useRead('plan.list')
  const limits = useRead(LIMITS)
  const pr = useProjects()
  const orch = useOrchestrators().byProject
  const running = sessions?.ok ? list(sessions.data, 'sessions').filter((s) => !['stopped', 'not_found'].includes(str(s, 'state') ?? '')).length : '–'
  const minutes = plan?.ok ? hm(list(plan.data, 'items').reduce((n, i) => n + (num(i, 'duration') ?? 0), 0)) : '–'
  const urgent = (p: ProjectRow) => urgency(p, cards)
  const need = (p: ProjectRow) => Object.values(urgent(p)).reduce((a, b) => a + b)
  const { first, rest, label } = fold(pr.data?.projects ?? [], need)
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Overview</h1>
        <p className="mt-0.5 text-zinc-600">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
      </div>
      <div className="grid grid-cols-4 gap-4">
        <Kpi label="Waiting for you" value={loaded ? cards.length : '–'} sub="requests, all projects" to={href({ page: 'needs' })} />
        <Kpi label="Sessions running" value={running} sub={limits?.ok ? blockedText(limits.data as Obj) : undefined} to={href({ page: 'sessions' })} />
        <Kpi label="Planned today" value={minutes} to={href({ page: 'today' })} />
        <Card className="border-dashed bg-zinc-50 px-4 py-3.5 text-zinc-600" aria-disabled="true"><p className="text-xs font-medium">Pull requests for you</p><p className="mt-1 text-[28px] leading-none font-semibold">–</p><p className="mt-2 text-xs">Not implemented yet (ST-53)</p></Card>
      </div>
      <GetStarted />
      <MyAgent />
      {pr.real ? (
        <section aria-label="Projects" className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-zinc-900">Projects</h2>
            <a className="text-[13px] text-indigo-700 hover:underline" href={href({ page: 'new-project' })}>New project</a>
          </div>
          {pr.data && first.length + rest.length === 0 && <Card><Empty title="No project declared" sub="Create one with New project." /></Card>}
          <div className="space-y-3">
            {first.map((p) => (
              <ProjectCard key={p.name} p={p} o={orch?.get(p.name)} high={urgent(p).high} />
            ))}
          </div>
          {rest.length > 0 && (
            <details open={first.length === 0} className="rounded-xl border border-zinc-200 bg-white">
              <summary className="cursor-pointer px-4 py-3 text-sm font-medium">{label}</summary>
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
                {rest.map((p) => (
                  <li key={p.name} className="flex items-center gap-3 px-4 py-2 text-[13px]">
                    <a className="min-w-0 flex-1 truncate hover:underline" href={href({ page: 'project', project: p.name })}>{p.name}</a>
                    <span className="text-zinc-600">waiting, nothing urgent</span>
                    <span className="grid min-w-6 place-items-center rounded-full bg-zinc-100 px-1.5 text-xs tabular-nums">{p.waiting}</span>
                  </li>
                ))}
              </ul>
            </details>
          )}
          {pr.data?.unassigned && (
            <p className="text-xs text-zinc-600">
              {pr.data.unassigned.waiting} waiting request{pr.data.unassigned.waiting === 1 ? '' : 's'} and {pr.data.unassigned.sessions.length} session{pr.data.unassigned.sessions.length === 1 ? '' : 's'} belong to no project.
            </p>
          )}
        </section>
      ) : (
        <NotYet part="projects" />
      )}
    </div>
  )
}
