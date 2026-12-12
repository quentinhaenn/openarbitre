// Roadmap (ST-173, ST-174): What's left (story cards), Gantt and Laws tabs, or one story page. Layout: .ctdd/cadre/ui-v2/wireframe.tsx.
import { useState } from 'react'
import { list } from '../api.ts'
import { ACTION, ALERT_SHORT, alertWord, finished, titleOf } from '../progress.ts'
import { projectOf } from '../roadmap.ts'
import { phaseBar, tierLabel } from '../roadmapView.ts'
import { href, useRoute } from '../route.ts'
import { inScope, useScope } from '../scope.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Card, cx, Empty, Loading } from '../ui.tsx'
import { EpicsView, useEpics } from './Epics.tsx'
import { Laws } from './Laws.tsx'
import { Milestones } from './Milestones.tsx'
import { RoadmapGantt } from './RoadmapGantt.tsx'
import { StoryPage, SummaryBar, useStories } from './Story.tsx'

const SESSIONS = 'agents.session.list'
const SEG = { done: 'bg-emerald-500', current: 'bg-indigo-500', todo: 'bg-zinc-200' }
const TABS = [['left', "What's left"], ['epics', 'Epics'], ['gantt', 'Gantt'], ['laws', 'Laws']] as const

/** What's left: the stories of the global scope as cards with an 8-phase bar and the tier of their live session. */
function WhatsLeft() {
  const pr = useProjects()
  const { can } = useStore()
  const [scope] = useScope()
  const projects = pr.data?.projects ?? []
  const stories = useStories(projects.flatMap((p) => p.repos))
  const sr = useRead(SESSIONS, {}, can([SESSIONS]).real)
  const rows = sr?.ok ? list(sr.data, 'sessions') : []
  if (!can([ACTION]).real) return <p className="text-zinc-600">This server does not offer {ACTION}.</p>
  if (!stories) return <Loading />
  const mine = stories.filter((s) => {
    const p = projects.find((x) => x.name === projectOf(s.repo, projects))
    return inScope(scope, p ? { env: p.environment, project: p.name } : {})
  })
  const shown = [...mine.filter((s) => !finished(s)), ...mine.filter(finished)]
  if (!shown.length) return <Empty title="No story in this scope" />
  return (
    <section aria-label="What's left" className="space-y-2.5">
      <SummaryBar stories={mine} card />
      {shown.map((s) => {
        const bar = phaseBar(s)
        const tier = tierLabel(s.story, rows)
        return (
          <Card key={s.story} className="space-y-3 p-4">
            <div className="flex flex-wrap items-start justify-between gap-3">
              <div className="min-w-0">
                <p className="flex items-center gap-2 text-xs"><a href={href({ page: 'roadmap', g: s.story })} className="font-semibold text-indigo-700 hover:underline">{s.story}</a><span className="text-zinc-600">{projectOf(s.repo, projects)}</span></p>
                <h3 className="truncate text-sm font-medium"><a href={href({ page: 'roadmap', g: s.story })} className="hover:underline">{titleOf(s) || s.story}</a></h3>
              </div>
              <span className="flex items-center gap-1.5">
                {ALERT_SHORT[s.alert] && <span title={alertWord(s.alert)}><Badge className="bg-amber-50 text-amber-900 ring-1 ring-amber-300">{ALERT_SHORT[s.alert]}</Badge></span>}
                <Badge className={tier === 'no live session' ? 'bg-zinc-100 text-zinc-700' : 'bg-indigo-50 text-indigo-800 ring-1 ring-indigo-200'}>{tier}</Badge>
              </span>
            </div>
            <div className="flex items-center gap-3">
              <div role="img" aria-label={`Phase: ${bar.name}`} className="flex gap-1">{bar.segments.map((g, i) => <span key={i} className={cx('h-1.5 w-7 rounded-full', SEG[g])} />)}</div>
              <span className="text-xs text-zinc-700">{bar.name}</span>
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
  const { catalogue } = useStore()
  const [tab, setTab] = useState<(typeof TABS)[number][0]>('left')
  if (!catalogue) return <Loading />
  if (r.g) return <StoryPage id={r.g} />
  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Roadmap</h1>
          <p className="text-zinc-600">Story phases, tiers, milestone forecast and rules of the projects in scope.</p>
        </div>
        <div role="tablist" aria-label="Roadmap views" className="flex gap-1 text-sm">
          {TABS.map(([k, l]) => (
            <button key={k} role="tab" aria-selected={tab === k} onClick={() => setTab(k)} className={cx('cursor-pointer rounded-md px-3 py-1.5', tab === k ? 'bg-zinc-900 font-medium text-white' : 'text-zinc-700 hover:bg-zinc-100')}>{l}</button>
          ))}
        </div>
      </div>
      {tab === 'left' ? <><WhatsLeft /><Milestones /></> : tab === 'epics' ? <EpicsTab /> : tab === 'gantt' ? <RoadmapGantt /> : <Laws />}
    </div>
  )
}
