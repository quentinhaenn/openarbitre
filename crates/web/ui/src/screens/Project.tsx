// Project home (frame 01b): the orchestrator line and chat, the sessions and the requests of one project, as the server groups them.
import { FolderGit2 } from 'lucide-react'
import { list } from '../api.ts'
import { toSession } from '../model.ts'
import { groupSessions } from '../orchestrator.ts'
import { idsOf, only, needsNow } from '../projects.ts'
import { useRoute } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { needsEntries, ofProject } from '../progress.ts'
import { Badge, Button, Card, CardHead, Empty, Loading } from '../ui.tsx'
import { openStory, ProjectProgress, useStories } from './Progress.tsx'
import { Pinned, Row } from './Needs.tsx'
import { OrchestratorLine, useOrchestrators } from './Orchestrator.tsx'
import { Placeholder } from './Placeholder.tsx'
import { SetupPanel } from './SetupPanel.tsx'
import { SessionRow, useSessionAct } from './Sessions.tsx'

export function Project() {
  const name = useRoute().project ?? ''
  const { cards, loaded } = useStore()
  const pr = useProjects()
  const sessions = useRead('agents.session.list')
  const act = useSessionAct()
  const orch = useOrchestrators().byProject?.get(name)
  const repos = pr.data?.projects.find((p) => p.name === name)?.repos ?? []
  const all = useStories(repos)
  const stories = all ? ofProject(all, repos) : null
  if (!pr.real) return <Placeholder title={name} part="projects" />
  const row = pr.data?.projects.find((p) => p.name === name)
  const mine = groupSessions(only(sessions?.ok ? list(sessions.data, 'sessions').flatMap((o) => toSession(o) ?? []) : [], idsOf(row, 'sessions')), orch?.session)
  const requests = only(cards, idsOf(row, 'requests'))
  const plans = needsEntries(stories ?? [])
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
          <OrchestratorLine project={name} repos={row.repos} />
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
          <Pinned cards={requests} />
          <Card className="overflow-hidden">
            <CardHead title={`${row.waiting + plans.length} waiting for you`} sub={requests.length < row.waiting ? `${row.waiting - requests.length} more are reports from agents, which this page does not list as requests yet.` : row.critical ? `${row.critical} critical` : 'Click a request for its full context.'} />
            <div className="divide-y divide-zinc-100 border-t border-zinc-100">
              {!loaded && <Loading />}
              {plans.map((e) => (
                <div key={e.id} role="button" tabIndex={0} onClick={() => openStory(e.story)} onKeyDown={(k) => k.key === 'Enter' && openStory(e.story)} className="flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50">
                  <span className="min-w-0 flex-1 truncate font-medium">{e.title}</span>
                  <Badge className="bg-amber-50 text-amber-900 ring-1 ring-amber-300">Plan review</Badge>
                  <Button size="sm" onClick={(ev) => { ev.stopPropagation(); openStory(e.story) }}>Review</Button>
                </div>
              ))}
              {requests.map((c, i) => (
                <Row key={c.id} c={c} rank={i + 1} basis={row.requests.find((r) => r.id === c.id)?.basis} />
              ))}
              {loaded && requests.length === 0 && plans.length === 0 && <Empty title="Nothing waits for you here" sub="Agents on this project ask here when they need you." />}
            </div>
          </Card>
          <SetupPanel project={name} />
          {stories ? <ProjectProgress stories={stories} /> : <Loading />}
        </>
      )}
    </div>
  )
}
