// Roadmap (ST-173, ST-174): What's left (story cards), Epics and Gantt tabs, or one story page. Layout: .ctdd/cadre/ui-v2/wireframe.tsx.
import { useState } from 'react'
import { list } from '../api.ts'
import { ACTION, ALERT_SHORT, alertWord, notDone, titleOf } from '../progress.ts'
import { projectOf } from '../roadmap.ts'
import { phaseBar, tierLabel } from '../roadmapView.ts'
import { href, useRoute } from '../route.ts'
import { inScope, useScope } from '../scope.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Card, cx, Empty, Loading, PageHead, Unoffered } from '../ui.tsx'
import { EpicsView, useEpics } from './Epics.tsx'
import { Milestones } from './Milestones.tsx'
import { RoadmapGantt } from './RoadmapGantt.tsx'
import { OpenTasks, StoriesNotRead, StoryPage, SummaryBar, useStories } from './Story.tsx'

const SESSIONS = 'agents.session.list'
const SEG = { done: 'bg-success', current: 'bg-action', todo: 'bg-track' }
const TABS = [['left', "What's left"], ['epics', 'Epics'], ['gantt', 'Gantt']] as const

/** What's left: the stories of the global scope as cards with an 8-phase bar and the tier of their live session. */
function WhatsLeft() {
  const pr = useProjects()
  const { can } = useStore()
  const [scope] = useScope()
  const projects = pr.data?.projects ?? []
  const repos = projects.flatMap((p) => p.repos)
  const stories = useStories(repos)
  const sr = useRead(SESSIONS, {}, can([SESSIONS]).real)
  const rows = sr?.ok ? list(sr.data, 'sessions') : []
  if (!can([ACTION]).real) return <Unoffered what="Stories cannot be read" action={ACTION} />
  if (!stories) return <StoriesNotRead repos={repos} waiting />
  const mine = stories.filter((s) => {
    const p = projects.find((x) => x.name === projectOf(s.repo, projects))
    return inScope(scope, p ? { env: p.environment, project: p.name } : {})
  })
  const shown = [...mine.filter(notDone), ...mine.filter((s) => !notDone(s))]
  if (!shown.length) return <><StoriesNotRead repos={repos} /><Empty title="No story in this scope" /></>
  return (
    <section aria-label="What's left" className="space-y-2.5">
      <StoriesNotRead repos={repos} />
      <SummaryBar stories={mine} card />
      {shown.map((s) => {
        const bar = phaseBar(s)
        const tier = tierLabel(s.story, rows)
        return (
          <Card key={s.story} className="space-y-3 p-4">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <div className="min-w-0">
                <p className="flex items-center gap-2 text-xs"><a href={href({ page: 'roadmap', g: s.story })} className="font-medium text-action hover:underline">{s.story}</a><span className="text-soft">{projectOf(s.repo, projects)}</span></p>
                <h3 className="truncate text-sm font-medium"><a href={href({ page: 'roadmap', g: s.story })} className="hover:underline">{titleOf(s) || s.story}</a></h3>
              </div>
              <span className="flex items-center gap-1.5">
                {ALERT_SHORT[s.alert] && <span title={alertWord(s.alert)}><Badge className="bg-attention/10 text-attention ring-1 ring-attention/40">{ALERT_SHORT[s.alert]}</Badge></span>}
                <Badge className={tier === 'no live session' ? 'bg-hover text-soft' : 'bg-action/10 text-action ring-1 ring-action/40'}>{tier}</Badge>
              </span>
            </div>
            <div className="flex items-center gap-3">
              <div role="img" aria-label={`Phase: ${bar.name}`} className="flex gap-1">{bar.segments.map((g, i) => <span key={i} className={cx('h-1.5 w-7 rounded-full', SEG[g])} />)}</div>
              <span className="text-xs text-soft">{bar.name}</span>
              <OpenTasks s={s} />
            </div>
          </Card>
        )
      })}
    </section>
  )
}

function EpicsTab() {
  const epics = useEpics()
  const projects = useProjects().data?.projects ?? []
  if (!epics) return <Loading />
  return epics.epics.length || epics.unreadable.length ? <EpicsView epics={epics} projects={projects} /> : <Empty title="No epic declared yet" sub="Orchestrating sessions declare them." />
}

export function Roadmap() {
  const r = useRoute()
  const { catalogue, conn } = useStore()
  const [tab, setTab] = useState<(typeof TABS)[number][0]>('left')
  if (!catalogue && conn !== 'down') return <Loading /> // offline the catalogue never comes: each part says what it lacks
  if (r.g) return <StoryPage id={r.g} />
  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <PageHead title="Roadmap" sub="Story phases, tiers, milestone forecast and rules of the projects in scope." />
        <div role="tablist" aria-label="Roadmap views" className="flex gap-1 text-sm">
          {TABS.map(([k, l]) => (
            <button key={k} role="tab" aria-selected={tab === k} onClick={() => setTab(k)} className={cx('cursor-pointer rounded-md px-3 py-1.5', tab === k ? 'bg-action font-medium text-on-action' : 'text-soft hover:bg-hover')}>{l}</button>
          ))}
        </div>
      </div>
      {tab === 'left' ? <><WhatsLeft /><Milestones /></> : tab === 'epics' ? <EpicsTab /> : <RoadmapGantt />}
    </div>
  )
}
