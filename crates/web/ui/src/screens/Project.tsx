// Project home (frame 01b): the orchestrator line and chat, the sessions and the requests of one project, as the server groups them.
import { FolderGit2 } from 'lucide-react'
import { useState } from 'react'
import { list, post } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { hm, toDay, toSession } from '../model.ts'
import { groupSessions } from '../orchestrator.ts'
import { addInput, idsOf, only, needsNow, PROJECT_ADD, topNotes } from '../projects.ts'
import { locatorText, prsOfProject, roleWords } from '../prs.ts'
import { go, href, useRoute } from '../route.ts'
import { usePrLists, useProjects, useRead, useStore } from '../store.tsx'
import { needsEntries, ofProject } from '../progress.ts'
import { Badge, Button, Card, CardHead, Empty, Loading } from '../ui.tsx'
import { ProjectProgress, useStories } from './Progress.tsx'
import { PlanRow, Pinned, Row } from './Needs.tsx'
import { OrchestratorLine, useOrchestrators } from './Orchestrator.tsx'
import { Placeholder } from './Placeholder.tsx'
import { SetupPanel } from './SetupPanel.tsx'
import { SessionRow, useSessionAct } from './Sessions.tsx'

/** Remove the project record (two clicks, then Touch ID); files, notes and epics stay. */
function RemoveProject({ name }: { name: string }) {
  const { setting } = useStore()
  const [sure, setSure] = useState(false)
  if (!sure) return <Button size="sm" v="danger" onClick={() => setSure(true)}>Remove this project</Button>
  return (
    <div className="flex flex-wrap items-center gap-2 text-[13px]">
      <span>Removes only the project from this app. Files on disk, notes and epics are kept; requests and sessions become unassigned.</span>
      <Button size="sm" v="danger" onClick={() => void setting('arbitre.memory.project.remove', { name }).then((ok) => ok && go({ page: 'projects' }))}>Confirm removal</Button>
      <Button size="sm" onClick={() => setSure(false)}>Cancel</Button>
    </div>
  )
}

/** Adds a task already filed under this project (`plan.add` with `project`). */
function AddTask({ project }: { project: string }) {
  const s = useStore()
  const [title, setTitle] = useState('')
  const real = s.can(['plan.add', PROJECT_ADD]).real
  const add = async () => {
    try {
      s.setSay(outcomeLine(await post('plan.add', addInput(title, '', project))))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    setTitle('')
    s.reload()
  }
  return (
    <form className="flex gap-2" onSubmit={(e) => { e.preventDefault(); if (title.trim()) void add() }}>
      <input aria-label="New task" placeholder="Add a task" value={title} disabled={!real} title={real ? undefined : 'This server cannot file a task under a project yet.'} onChange={(e) => setTitle(e.target.value)} className="h-8 flex-1 rounded-md border border-zinc-300 px-2.5 text-[13px] disabled:opacity-50" />
      <Button type="submit" size="sm" disabled={!title.trim() || !real}>Add</Button>
    </form>
  )
}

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
  const prs = prsOfProject(usePrLists().flatMap((l) => l.prs), repos)
  const know = useRead('arbitre.memory.search', { project: name, words: '', kinds: [], include_withdrawn: false }, useStore().can(['arbitre.memory.search']).real)
  const notes = know?.ok ? topNotes(know.data) : null
  const env = pr.data?.projects.find((p) => p.name === name)?.environment
  const dayReal = useStore().can(['plan.day']).real
  const dayRead = useRead('plan.day', { environment: env }, !!env && dayReal)
  const day = dayRead?.ok ? toDay(dayRead.data) : null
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
        {day && <p className="text-sm text-zinc-600">{row?.environment} capacity today: {hm(day.load)} planned of {hm(day.capacity)}</p>}
      </div>
      {!pr.data && <Loading />}
      {pr.data && !row &&<Empty title="No such project" sub="It is not declared on this device." />}
      {row && (
        <>
          <AddTask project={name} />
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
              {plans.map((e) => <PlanRow key={e.id} e={e} />)}
              {requests.map((c, i) => (
                <Row key={c.id} c={c} rank={i + 1} basis={row.requests.find((r) => r.id === c.id)?.basis} />
              ))}
              {loaded && requests.length === 0 && plans.length === 0 && <Empty title="Nothing waits for you here" sub="Agents on this project ask here when they need you." />}
            </div>
          </Card>
          <div className="grid gap-6 md:grid-cols-2">
            <Card className="overflow-hidden">
              <CardHead title="Pull requests for you" sub="Matched to this project by repository name." />
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
                {prs.map((p) => (
                  <li key={p.locator} className="px-4 py-2.5">
                    <a className="block truncate font-medium hover:underline" href={href({ page: 'review', project: name })}>{p.title}</a>
                    <span className="block truncate text-xs text-zinc-600">{locatorText(p.locator)} · {roleWords(p.roles)}{p.draft && ' · Draft'}</span>
                  </li>
                ))}
              </ul>
              {prs.length === 0 && <Empty title="No pull request here" sub="None assigned to you or asking your review on this project's repositories." />}
            </Card>
            <Card className="overflow-hidden">
              <CardHead title="What this project knows" sub={<a className="underline" href={href({ page: 'knowledge', project: name })}>Open Knowledge</a>} />
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
                {(notes ?? []).map((n) => <li key={n.id} className="px-4 py-2.5 text-[13px]">{n.statement}</li>)}
              </ul>
              {notes && notes.length === 0 && <Empty title="No note yet" sub="Notes appear as agents and you record what the project knows." />}
              {!notes && <p className="border-t border-zinc-100 px-4 py-3 text-xs text-zinc-600">Notes are not available: this server has no memory search.</p>}
            </Card>
          </div>
          <SetupPanel project={name} />
          {stories ? <ProjectProgress stories={stories} /> : <Loading />}
          <Card className="overflow-hidden" id="settings">
            <CardHead title="Project settings" sub="Declared on this device." />
            <div className="space-y-1 border-t border-zinc-100 px-4 py-3 text-[13px]">
              <p className="font-medium">Repositories</p>
              <ul className="flex flex-wrap gap-1.5">{row.repos.map((r) => <li key={r}><code className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-xs text-zinc-800">{r}</code></li>)}</ul>
              <p className="text-xs text-zinc-600">Project setup is above, under "Set up this project".</p>
            </div>
            <div className="space-y-2 border-t border-rose-200 bg-rose-50 px-4 py-3">
              <p className="text-sm font-semibold text-rose-900">Danger zone</p>
              <RemoveProject name={name} />
            </div>
          </Card>
        </>
      )}
    </div>
  )
}
