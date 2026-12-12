// Project home (frame 01b): the orchestrator line and chat, the sessions and the requests of one project, as the server groups them.
import { FolderGit2 } from 'lucide-react'
import { useState } from 'react'
import { list, post } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { projectHead, projectWaiting } from '../counters.ts'
import { hm, toDay, toSession } from '../model.ts'
import { groupSessions } from '../orchestrator.ts'
import { searchInput } from '../kg.ts'
import { addInput, idsOf, only, needsNow, PROJECT_ADD, removeInput, topNotes } from '../projects.ts'
import { locatorText, prsOfProject, roleWords } from '../prs.ts'
import { go, href, useRoute } from '../route.ts'
import { useCalendar, usePrLists, useProjects, useRead, useStore } from '../store.tsx'
import { needsEntries, ofProject } from '../progress.ts'
import { Badge, Button, Card, CardHead, ConfirmButton, Empty, Loading } from '../ui.tsx'
import { ProjectProgress, useStories } from './Story.tsx'
import { PlanRow, Pinned, Row } from './Requests.tsx'
import { RulesCard } from './Laws.tsx'
import { OrchestratorLine, useOrchestrators } from './Orchestrator.tsx'
import { Placeholder } from './Placeholder.tsx'
import { SetupPanel } from './SetupPanel.tsx'
import { canReplay, replayCalls, setupLine, SHOW, toSetup } from '../setup.ts'
import { SessionRow, useSessionAct } from './Sessions.tsx'

/** Remove the project record (confirmation, then Touch ID); files, notes and epics stay. */
function RemoveProject({ name }: { name: string }) {
  const { setting } = useStore()
  const input = removeInput(name)
  return (
    <ConfirmButton label="Remove this project" question={`Really remove ${name}?`} confirmLabel="Confirm removal" onConfirm={() => input && void setting('arbitre.memory.project.remove', input).then((ok) => ok && go({ page: 'projects' }))}>
      <span className="text-zinc-700">Removes only the project from this app. Files on disk, notes and epics are kept; requests and sessions become unassigned.</span>
    </ConfirmButton>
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

/** Per repository: its setup state, Replay setup, and the compiler status (rules and verdicts). */
function Repositories({ project, repos }: { project: string; repos: string[] }) {
  const s = useStore()
  const real = s.can([SHOW]).real
  const r = useRead(SHOW, { project }, real)
  const setup = r?.ok ? toSetup(r.data) : []
  // First call opens the Touch ID window, the others ride on it.
  const replay = async (repo: (typeof setup)[number]) => {
    let first = true
    for (const c of replayCalls(project, repo)) {
      const res = await (first ? ((first = false), s.runInWindow(c.action, c.input, `Open the Touch ID window to set up ${repo.repo} again.`)) : s.run(c.action, c.input))
      if (res === null) return s.setSay({ ok: false, text: 'Nothing was sent: the window closed or another action is running.' })
      if (!res.ok) return s.setSay(outcomeLine(res))
    }
    s.setSay({ ok: true, text: `Setup started on ${repo.repo}.` })
    s.reload()
  }
  if (repos.length === 0) return null
  return (
    <Card className="overflow-hidden">
      <CardHead title="Repositories" sub="Setup state and the compiler status of each." />
      <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
        {repos.map((repo) => {
          const x = setup.find((y) => y.repo === repo)
          return (
            <li key={repo} className="space-y-2 px-4 py-3">
              <div className="flex flex-wrap items-center gap-3">
                <code className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-xs text-zinc-800">{repo}</code>
                <span className="flex-1 text-[13px] text-zinc-600">{x ? setupLine(x) : real ? 'Setup state not read.' : 'This server does not offer setup.'}</span>
                {x && <Button size="sm" disabled={!canReplay(x)} title={canReplay(x) ? undefined : 'Replay needs an ended setup on a trusted repository.'} onClick={() => void replay(x)}>Replay setup</Button>}
              </div>
              <RulesCard repo={repo} />
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

export function Project() {
  const name = useRoute().project ?? ''
  const { cards, loaded } = useStore()
  const pr = useProjects()
  useCalendar()
  const sessions = useRead('agents.session.list')
  const act = useSessionAct()
  const orch = useOrchestrators().byProject?.get(name)
  const repos = pr.data?.projects.find((p) => p.name === name)?.repos ?? []
  const all = useStories(repos)
  const stories = all ? ofProject(all, repos) : null
  const prs = prsOfProject(usePrLists().flatMap((l) => l.prs), repos)
  const know = useRead('arbitre.kg.search', searchInput('', { mode: 'project', project: name }), useStore().can(['arbitre.kg.search']).real)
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
  const head = projectHead(row, plans.length)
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
            <CardHead title={head.plans ? `${head.title} · ${head.plans}` : head.title} sub={requests.length < projectWaiting(row) ? `${projectWaiting(row) - requests.length} more are reports from agents, which this page does not list as requests yet.` : row.critical ? `${row.critical} critical` : 'Click a request for its full context.'} />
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
              {notes && notes.length === 0 && (
                <>
                  <Empty title="No node yet" sub="Nodes appear as agents and you record what the project knows." />
                  <p className="pb-3 text-center text-xs"><a className="underline" href={href({ page: 'knowledge', project: name })}>Search it in Knowledge</a></p>
                </>
              )}
              {!notes && <p className="border-t border-zinc-100 px-4 py-3 text-xs text-zinc-600">Knowledge is not available: this server has no knowledge search.</p>}
            </Card>
          </div>
          <SetupPanel project={name} />
          <Repositories project={name} repos={row.repos} />
          {stories ? <ProjectProgress stories={stories} /> : <Loading />}
          <Card className="overflow-hidden" id="settings">
            <CardHead title="Project settings" sub="Declared on this device." />
            <div className="space-y-1 border-t border-zinc-100 px-4 py-3 text-[13px]">
              <p className="font-medium">Repositories</p>
              <ul className="flex flex-wrap gap-1.5">{row.repos.map((r) => <li key={r}><code className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-xs text-zinc-800">{r}</code></li>)}</ul>
              <p className="text-xs text-zinc-600">Project setup is above, under "Set up this project".</p>
            </div>
          </Card>
          <Card className="overflow-hidden border-rose-200">
            <CardHead title="Danger zone" sub="Irreversible from this page." />
            <div className="border-t border-rose-100 px-4 py-3"><RemoveProject name={name} /></div>
          </Card>
        </>
      )}
    </div>
  )
}
