// Overview (frame 01a): the numbers the API can state are real, the rest of the frame is greyed (ST-49, ST-50).
import type { ReactNode } from 'react'
import { list, num, str } from '../api.ts'
import { href } from '../route.ts'
import { useRead, useStore } from '../store.tsx'
import { Card, NotYet } from '../ui.tsx'
import { hm } from '../model.ts'

const Kpi = ({ label, value, sub, to }: { label: string; value: ReactNode; sub?: string; to?: string }) => (
  <Card className="px-4 py-3.5">
    <p className="text-xs font-medium text-zinc-600">{label}</p>
    <p className="mt-1 text-[28px] leading-none font-semibold tracking-tight tabular-nums">{to ? <a className="hover:underline" href={to}>{value}</a> : value}</p>
    {sub && <p className="mt-2 text-xs text-zinc-600">{sub}</p>}
  </Card>
)

export function Overview() {
  const { cards, loaded } = useStore()
  const sessions = useRead('agents.session.list')
  const plan = useRead('plan.list')
  const running = sessions?.ok ? list(sessions.data, 'sessions').filter((s) => !['stopped', 'not_found'].includes(str(s, 'state') ?? '')).length : '–'
  const minutes = plan?.ok ? hm(list(plan.data, 'items').reduce((n, i) => n + (num(i, 'duration') ?? 0), 0)) : '–'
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
      <NotYet part="overview" />
    </div>
  )
}
