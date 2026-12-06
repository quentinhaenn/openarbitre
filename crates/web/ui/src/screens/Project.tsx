// Project home (frame 01b, sections 2 and 3): the sessions and the requests of one project, as the server groups them.
// Section 1 (the orchestrator) stays greyed.
import { FolderGit2 } from 'lucide-react'
import { list } from '../api.ts'
import { toSession } from '../model.ts'
import { idsOf, only, needsNow } from '../projects.ts'
import { useRoute } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Card, CardHead, Empty, Loading, NotYet } from '../ui.tsx'
import { Row } from './Needs.tsx'
import { Placeholder } from './Placeholder.tsx'
import { SessionRow, useSessionAct } from './Sessions.tsx'

export function Project() {
  const name = useRoute().project ?? ''
  const { cards, loaded } = useStore()
  const pr = useProjects()
  const sessions = useRead('agents.session.list')
  const act = useSessionAct()
  if (!pr.real) return <Placeholder title={name} part="orchestrator" also={['overview', 'messages']} />
  const row = pr.data?.projects.find((p) => p.name === name)
  const mine = only(sessions?.ok ? list(sessions.data, 'sessions').flatMap((o) => toSession(o) ?? []) : [], idsOf(row, 'sessions'))
  const requests = only(cards, idsOf(row, 'requests'))
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{name}</h1>
        {row && (
          <p className="flex flex-wrap items-center gap-2 text-zinc-600">
            <FolderGit2 className="size-4" aria-hidden />
            {row.environment}
            {row.repos.map((r) => (
              <code key={r} className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-xs text-zinc-800">{r}</code>
            ))}
            {needsNow(row) && <Badge className="bg-rose-700 text-white">Needs you now</Badge>}
          </p>
        )}
      </div>
      {!pr.data && <Loading />}
      {pr.data && !row &&<Empty title="No such project" sub="It is not declared on this device." />}
      {row && (
        <>
          <NotYet part="orchestrator" />
          <Card className="overflow-hidden">
            <CardHead title={`${row.live} running of ${row.sessions.length} sessions`} sub="Sessions started on this project's repositories." />
            {!sessions && <Loading />}
            <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
              {mine.map((s) => (
                <SessionRow key={s.id} s={s} onStop={act} />
              ))}
            </ul>
            {sessions && mine.length === 0 && <Empty title="No session on this project" sub="Sessions appear as soon as an agent starts working here." />}
          </Card>
          <Card className="overflow-hidden">
            <CardHead title={`${row.waiting} waiting for you`} sub={requests.length < row.waiting ? `${row.waiting - requests.length} more are reports from agents, which this page does not list as requests yet.` : row.critical ? `${row.critical} critical` : 'Click a request for its full context.'} />
            <div className="divide-y divide-zinc-100 border-t border-zinc-100">
              {!loaded && <Loading />}
              {requests.map((c, i) => (
                <Row key={c.id} c={c} rank={i + 1} basis={row.requests.find((r) => r.id === c.id)?.basis} />
              ))}
              {loaded && requests.length === 0 && <Empty title="Nothing waits for you here" sub="Agents on this project ask here when they need you." />}
            </div>
          </Card>
          <NotYet part="progress" inline />
        </>
      )}
    </div>
  )
}
