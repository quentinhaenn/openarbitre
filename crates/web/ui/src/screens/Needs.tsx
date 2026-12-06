// Needs you (frame 01b): the requests waiting for the pilot, in the server's order, top 5 above the fold.
import { AlertTriangle, CheckCircle2, ChevronRight, PartyPopper } from 'lucide-react'
import { useState } from 'react'
import type { Card as RequestCard } from '../card.ts'
import { go, useRoute } from '../route.ts'
import { useStore } from '../store.tsx'
import { ago, Button, Card, CardHead, cx, Empty, LevelBadge, Loading } from '../ui.tsx'
import { Panel } from './Panel.tsx'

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

export const folder = (p?: string) => p?.replace(/\/+$/, '').split('/').pop() || undefined

/** Review opens the panel; only a plain authorize outside production, merge and critical targets goes from the row. */
export const rowVerb = (c: RequestCard) =>
  c.state === 'stale' ? 'Re-check' : c.kind !== 'authorize' ? 'Open' : c.critical || c.scope === 'production' || c.scope === 'merge' || c.state !== 'waiting' ? 'Review' : 'Authorize'

function Row({ c, rank }: { c: RequestCard; rank: number }) {
  const s = useStore()
  const stale = c.state === 'stale'
  const open = () => go({ page: 'needs', g: c.id })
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
          {!c.verified && <span>· unverified depositor</span>}
        </div>
        {c.state === 'executing' && <p className="mt-1 text-xs font-medium text-indigo-800">{c.status}</p>}
        {c.kind === 'authorize' && c.command && <code className={cx('mt-1.5 block truncate font-mono text-xs', stale ? 'text-zinc-600 line-through' : 'text-zinc-700')}>{c.command}</code>}
      </div>
      <LevelBadge c={c} />
      <div className="flex w-[110px] items-center justify-end" onClick={(e) => e.stopPropagation()}>
        <Button
          size="sm"
          v={verb === 'Authorize' ? 'primary' : 'outline'}
          onClick={() => (verb === 'Authorize' ? void s.act(c, { t: 'go' }) : verb === 'Re-check' ? void s.recheck() : open())}
        >
          {verb}
        </Button>
      </div>
      <ChevronRight className="size-4 text-zinc-500" aria-hidden />
    </div>
  )
}

export function Needs() {
  const { cards, recent, loaded, can } = useStore()
  const r = useRoute()
  const [all, setAll] = useState(false)
  const [f, setF] = useState<Filter>('all')
  const shown = all ? cards.filter(FILTERS[f][1]) : cards.slice(0, 5)
  const noAgents = !can(['agents.gesture.list']).real
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Needs you</h1>
        <p className="text-zinc-600">Every request waiting for you, most urgent first (the order of your list). Requests are not grouped by project yet: that comes with ST-49.</p>
      </div>
      <Card className="overflow-hidden">
        <CardHead
          title={`${cards.length} waiting`}
          sub="Click a request for its full context."
          right={cards.length > 5 && <button className="cursor-pointer text-xs font-medium text-indigo-700 hover:underline" onClick={() => setAll(!all)}>{all ? 'Top 5 only' : `See all ${cards.length}`}</button>}
        />
        {all && (
          <div className="flex flex-wrap gap-1.5 px-4 pb-2.5">
            {(Object.keys(FILTERS) as Filter[]).map((k) => (
              <button key={k} aria-pressed={f === k} onClick={() => setF(k)} className={cx('cursor-pointer rounded-full px-2.5 py-0.5 text-xs ring-1', f === k ? 'bg-zinc-900 text-white ring-zinc-900' : 'text-zinc-800 ring-zinc-300 hover:bg-zinc-50')}>
                {FILTERS[k][0]} <span className="tabular-nums opacity-80">{cards.filter(FILTERS[k][1]).length}</span>
              </button>
            ))}
          </div>
        )}
        <div className="divide-y divide-zinc-100 border-t border-zinc-100">
          {!loaded && <Loading />}
          {shown.map((c, i) => (
            <Row key={c.id} c={c} rank={i + 1} />
          ))}
          {!all && cards.length > 5 && (
            <button onClick={() => setAll(true)} className="w-full cursor-pointer px-4 py-2 text-left text-xs font-medium text-indigo-700 hover:bg-zinc-50">
              See all {cards.length} requests, with filters
            </button>
          )}
          {loaded && cards.length === 0 && <Empty icon={noAgents ? AlertTriangle : PartyPopper} title={noAgents ? 'The agents module is off' : 'Nothing waits for you'} sub={noAgents ? 'Turn it on to receive requests from agents.' : 'Agents ask here when they need you.'} />}
        </div>
      </Card>
      {recent.length > 0 && (
        <Card>
          <CardHead title="Done in this visit" />
          <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
            {recent.map((c) => (
              <li key={c.id} className="flex items-center gap-3 px-4 py-2.5">
                <CheckCircle2 className="size-4 text-zinc-500" aria-hidden />
                <button className="flex-1 cursor-pointer text-left text-zinc-800 hover:underline" onClick={() => go({ page: 'needs', g: c.id })}>{c.title}</button>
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
