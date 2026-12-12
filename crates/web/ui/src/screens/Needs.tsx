// Needs you (frame 01b): the requests waiting for the pilot, in the server's order, top 5 above the fold.
import { AlertTriangle, CheckCircle2, ChevronRight, PartyPopper } from 'lucide-react'
import { useEffect, useState } from 'react'
import { deferredLine, folder, isDeferred, isPinned, rowVerb, subsCount, type Card as RequestCard } from '../card.ts'
import { go, useRoute } from '../route.ts'
import { DECLARED_NOTE, NO_PROJECT, placement, type Basis } from '../projects.ts'
import { needsEntries, ofProject, type PlanEntry } from '../progress.ts'
import { useProjects, useStore } from '../store.tsx'
import { ago, Badge, Button, Card, CardHead, cx, Empty, LevelBadge, Loading, ModuleOff } from '../ui.tsx'
import { Panel } from './Panel.tsx'
import { openStory, useStories } from './Progress.tsx'

const FILTERS = {
  all: ['All', () => true],
  critical: ['Critical', (c: RequestCard) => c.critical],
  live: ['Live product', (c: RequestCard) => c.scope === 'production'],
  merges: ['Merges', (c: RequestCard) => c.scope === 'merge'],
  hands: ['By hand', (c: RequestCard) => c.kind === 'by_hand'],
  choices: ['Your choice', (c: RequestCard) => c.kind === 'decision'],
  stale: ['Source changed', (c: RequestCard) => c.state === 'stale'],
} as const
type Filter = keyof typeof FILTERS

/** `project` names where the request sits when the list mixes projects; `basis` says how the server placed it. */
export function Row({ c, rank, project, basis }: { c: RequestCard; rank: number; project?: string; basis?: Basis }) {
  const s = useStore()
  const stale = c.state === 'stale'
  const open = () => go({ page: 'cockpit', g: c.id })
  const verb = rowVerb(c)
  return (
    <div
      role="button"
      tabIndex={0}
      aria-label={`${c.title}${stale ? ', source changed' : ''}. Open details`}
      onClick={open}
      onKeyDown={(e) => {
        if (e.target === e.currentTarget && (e.key === 'Enter' || e.key === ' ')) {
          e.preventDefault()
          open()
        }
      }}
      className={cx('group flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-indigo-600', stale && 'bg-zinc-50')}
    >
      <span className="w-4 text-right text-xs font-medium text-zinc-600 tabular-nums">{rank}</span>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <p className={cx('truncate font-medium', stale ? 'text-zinc-600 line-through' : 'text-zinc-900')}>{c.title}</p>
          {stale && <span className="shrink-0 rounded-md bg-amber-100 px-1.5 py-0.5 text-[11px] font-medium text-amber-900">Source changed: not to do as is</span>}
        </div>
        <div className="mt-0.5 flex items-center gap-2 text-xs whitespace-nowrap text-zinc-600">
          {folder(c.copy) && <span title={c.copy}>{folder(c.copy)}</span>}
          <span>· asked {ago(c.modifiedAt)}</span>
          {isDeferred(c, Date.now()) && <span>· {deferredLine(c).toLowerCase()}</span>}
          {project && <span>· {project}</span>}
          {basis === 'declared' && <span>· {DECLARED_NOTE}</span>}
          {!c.verified && <span>· unverified depositor</span>}
        </div>
        {c.run === 'unknown' ? (
          <p className="mt-1 text-xs font-medium text-amber-900">{c.unknownLine}</p>
        ) : c.run === 'failed' ? (
          <p className="mt-1 text-xs font-medium text-rose-800">{c.status}</p>
        ) : (
          c.state === 'executing' && <p className="mt-1 text-xs font-medium text-indigo-800">{c.status}</p>
        )}
        {c.kind === 'authorize' && c.command && <code className={cx('mt-1.5 block truncate font-mono text-xs', stale ? 'text-zinc-600 line-through' : 'text-zinc-700')}>{c.command}</code>}
      </div>
      <LevelBadge c={c} />
      <div className="flex w-[130px] items-center justify-end" onClick={(e) => e.stopPropagation()}>
        <Button
          size="sm"
          v={verb === 'Authorize' ? 'primary' : 'outline'}
          onClick={() => (verb === 'Authorize' ? void s.act(c, { t: 'go' }) : verb === 'Re-check' ? void s.recheck() : verb === 'Check live state' ? void s.checkLive() : open())}
        >
          {verb}
        </Button>
      </div>
      <ChevronRight className="size-4 text-zinc-500" aria-hidden />
    </div>
  )
}

/** "In progress for you" (frame 10a): requests with sub-steps still open, above the ranked list. */
export function Pinned({ cards }: { cards: RequestCard[] }) {
  const pinned = cards.filter(isPinned)
  if (pinned.length === 0) return null
  return (
    <Card className="overflow-hidden">
      <CardHead title="In progress for you" sub="Requests with sub-steps you have not ticked all." />
      <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
        {pinned.map((c) => {
          const { done, total } = subsCount(c)
          return (
            <li key={c.id}>
              <button className="flex w-full cursor-pointer items-center gap-4 px-4 py-3 text-left hover:bg-zinc-50" onClick={() => go({ page: 'cockpit', g: c.id })}>
                <span className="min-w-0 flex-1 truncate font-medium">{c.title}</span>
                <span className="h-1.5 w-24 overflow-hidden rounded-full bg-zinc-100" aria-hidden><span className="block h-full bg-indigo-600" style={{ width: `${(done / total) * 100}%` }} /></span>
                <span className="w-10 text-right text-xs text-zinc-700 tabular-nums">{done}/{total}</span>
              </button>
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

/** A story whose plan waits for the pilot, listed with the requests (one count with the project page). */
export function PlanRow({ e }: { e: PlanEntry }) {
  return (
    <div role="button" tabIndex={0} onClick={() => openStory(e.story)} onKeyDown={(k) => k.key === 'Enter' && openStory(e.story)} className="flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50">
      <span className="min-w-0 flex-1 truncate font-medium">{e.title}</span>
      <Badge className="bg-amber-50 text-amber-900 ring-1 ring-amber-300">Plan review</Badge>
      <Button size="sm" onClick={(ev) => { ev.stopPropagation(); openStory(e.story) }}>Review</Button>
    </div>
  )
}

export function Needs() {
  const { cards, recent, loaded, can } = useStore()
  const r = useRoute()
  const [all, setAll] = useState(false)
  const [f, setF] = useState<Filter>('all')
  const [proj, setProj] = useState(r.project ?? '')
  useEffect(() => setProj(r.project ?? ''), [r.project])
  const pr = useProjects()
  const at = placement(pr.data)
  const mine = proj ? cards.filter((c) => at.request(c.id).project === proj) : cards
  const shown = all ? mine.filter(FILTERS[f][1]) : mine.slice(0, 5)
  const rows = (proj === NO_PROJECT ? [] : (pr.data?.projects ?? []).filter((p) => !proj || p.name === proj)).flatMap((p) => p.repos)
  const stories = useStories(rows)
  const plans = needsEntries(stories ? ofProject(stories, rows) : [])
  const need = can(['agents.gesture.list'])
  const noAgents = !need.real
  const moduleOff = need.real ? undefined : need.moduleOff
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Needs you</h1>
        <p className="text-zinc-600">Every request waiting for you, most urgent first (the order of your list).</p>
      </div>
      <Pinned cards={mine} />
      <Card className="overflow-hidden">
        <CardHead
          title={`${mine.length + plans.length} waiting`}
          sub="Click a request for its full context."
          right={<div className="flex items-center gap-3">
            {pr.data && (
              <label className="flex items-center gap-1.5 text-xs text-zinc-700">
                Project
                <select value={proj} onChange={(e) => setProj(e.target.value)} className="h-7 rounded-md border border-zinc-300 bg-white px-1.5 text-xs">
                  <option value="">All ({cards.length})</option>
                  {pr.data.projects.map((p) => <option key={p.name} value={p.name}>{p.name} ({p.waiting})</option>)}
                  {pr.data.unassigned && <option value={NO_PROJECT}>{NO_PROJECT} ({pr.data.unassigned.waiting})</option>}
                </select>
              </label>
            )}
            {mine.length > 5 && <button className="cursor-pointer text-xs font-medium text-indigo-700 hover:underline" onClick={() => setAll(!all)}>{all ? 'Top 5 only' : `See all ${mine.length}`}</button>}
          </div>}
        />
        {all && (
          <div className="flex flex-wrap gap-1.5 px-4 pb-2.5">
            {(Object.keys(FILTERS) as Filter[]).map((k) => (
              <button key={k} aria-pressed={f === k} onClick={() => setF(k)} className={cx('cursor-pointer rounded-full px-2.5 py-0.5 text-xs ring-1', f === k ? 'bg-zinc-900 text-white ring-zinc-900' : 'text-zinc-800 ring-zinc-300 hover:bg-zinc-50')}>
                {FILTERS[k][0]} <span className="tabular-nums opacity-80">{mine.filter(FILTERS[k][1]).length}</span>
              </button>
            ))}
          </div>
        )}
        <div className="divide-y divide-zinc-100 border-t border-zinc-100">
          {!loaded && <Loading />}
          {plans.map((e) => <PlanRow key={e.id} e={e} />)}
          {shown.map((c, i) => (
            <Row key={c.id} c={c} rank={i + 1} project={pr.data ? at.request(c.id).project : undefined} basis={pr.data && at.request(c.id).project !== NO_PROJECT ? at.request(c.id).basis : undefined} />
          ))}
          {!all && mine.length > 5 && (
            <button onClick={() => setAll(true)} className="w-full cursor-pointer px-4 py-2 text-left text-xs font-medium text-indigo-700 hover:bg-zinc-50">
              See all {mine.length} requests, with filters
            </button>
          )}
          {loaded && mine.length === 0 && plans.length === 0 && <Empty icon={noAgents ? AlertTriangle : PartyPopper} title={noAgents ? 'The agents module is off' : cards.length ? 'No request in this project' : 'Nothing waits for you'} sub={noAgents ? undefined : 'Agents ask here when they need you.'} />}
          {loaded && mine.length === 0 && moduleOff && <ModuleOff module={moduleOff} className="px-5 pb-5 text-center" />}
        </div>
      </Card>
      {recent.length > 0 && (
        <Card>
          <CardHead title="Done in this visit" />
          <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
            {recent.map((c) => (
              <li key={c.id} className="flex items-center gap-3 px-4 py-2.5">
                <CheckCircle2 className="size-4 text-zinc-500" aria-hidden />
                <button className="flex-1 cursor-pointer text-left text-zinc-800 hover:underline" onClick={() => go({ page: 'cockpit', g: c.id })}>{c.title}</button>
                <span className="text-xs text-zinc-600">{c.status}</span>
              </li>
            ))}
          </ul>
        </Card>
      )}
      <Panel id={r.g} />
    </div>
  )
}
