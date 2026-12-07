// Overview (frame 01a): the numbers and the project cards the API can state are real; "My agent", story progress and the ranking by risk stay greyed.
import type { ReactNode } from 'react'
import { list, num, str } from '../api.ts'
import { needsNow, only, idsOf, type ProjectRow } from '../projects.ts'
import { href } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Card, Empty, NotYet } from '../ui.tsx'
import { hm } from '../model.ts'
import type { Orchestrator } from '../orchestrator.ts'
import { OrchestratorCardLine, useOrchestrators } from './Orchestrator.tsx'

const Kpi = ({ label, value, sub, to }: { label: string; value: ReactNode; sub?: string; to?: string }) => (
  <Card className="px-4 py-3.5">
    <p className="text-xs font-medium text-zinc-600">{label}</p>
    <p className="mt-1 text-[28px] leading-none font-semibold tracking-tight tabular-nums">{to ? <a className="hover:underline" href={to}>{value}</a> : value}</p>
    {sub && <p className="mt-2 text-xs text-zinc-600">{sub}</p>}
  </Card>
)

function ProjectCard({ p, o }: { p: ProjectRow; o?: Orchestrator }) {
  const { cards } = useStore()
  const top = only(cards, idsOf(p, 'requests')).slice(0, 2)
  return (
    <Card className="flex flex-col gap-3 px-4 py-3.5">
      <div className="flex items-center justify-between gap-2">
        <a className="truncate font-semibold hover:underline" href={href({ page: 'project', project: p.name })}>{p.name}</a>
        {needsNow(p) && <Badge className="bg-rose-700 text-white">Needs you now</Badge>}
      </div>
      <p className="text-xs text-zinc-600">
        <span className="tabular-nums">{p.waiting}</span> waiting{p.critical > 0 && <> ({p.critical} critical)</>} · <span className="tabular-nums">{p.live}</span> running
      </p>
      {o && <OrchestratorCardLine o={o} />}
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
  const pr = useProjects()
  const orch = useOrchestrators().byProject
  const running = sessions?.ok ? list(sessions.data, 'sessions').filter((s) => !['stopped', 'not_found'].includes(str(s, 'state') ?? '')).length : '–'
  const minutes = plan?.ok ? hm(list(plan.data, 'items').reduce((n, i) => n + (num(i, 'duration') ?? 0), 0)) : '–'
  const rows = [...(pr.data?.projects ?? [])].sort((a, b) => Number(needsNow(b)) - Number(needsNow(a)))
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Overview</h1>
        <p className="mt-0.5 text-zinc-600">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
      </div>
      <div className="grid grid-cols-4 gap-4">
        <Kpi label="Waiting for you" value={loaded ? cards.length : '–'} sub="requests, all projects" to={href({ page: 'needs' })} />
        <Kpi label="Sessions running" value={running} to={href({ page: 'sessions' })} />
        <Kpi label="Planned today" value={minutes} to={href({ page: 'today' })} />
        <Card className="border-dashed bg-zinc-50 px-4 py-3.5 text-zinc-600" aria-disabled="true"><p className="text-xs font-medium">Pull requests for you</p><p className="mt-1 text-[28px] leading-none font-semibold">–</p><p className="mt-2 text-xs">Not implemented yet (ST-53)</p></Card>
      </div>
      {pr.real ? (
        <section aria-label="Projects" className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-zinc-900">Projects</h2>
            <a className="text-[13px] text-indigo-700 hover:underline" href={href({ page: 'new-project' })}>New project</a>
          </div>
          {pr.data && rows.length === 0 && <Card><Empty title="No project declared" sub="Create one with New project." /></Card>}
          <div className="grid grid-cols-3 gap-4">
            {rows.map((p) => (
              <ProjectCard key={p.name} p={p} o={orch?.get(p.name)} />
            ))}
          </div>
          {pr.data?.unassigned && (
            <p className="text-xs text-zinc-600">
              {pr.data.unassigned.waiting} waiting request{pr.data.unassigned.waiting === 1 ? '' : 's'} and {pr.data.unassigned.sessions.length} session{pr.data.unassigned.sessions.length === 1 ? '' : 's'} belong to no project.
            </p>
          )}
        </section>
      ) : (
        <NotYet part="projects" />
      )}
      <NotYet part="overview" />
    </div>
  )
}
