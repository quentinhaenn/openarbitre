// Progress (frames 09 and 06): every story with its eight steps, what waits for the pilot, the plan review.
import { AlertTriangle, ArrowLeft, Check, ClipboardCheck, GitPullRequest, Hourglass, Loader, X } from 'lucide-react'
import { useState } from 'react'
import { ACTION, absolute, ALERT_SHORT, alertWord, canReview, CELL_WORDS, CHANTIER_LIST, CHANTIER_SHOW, warningsOf, warningWord, withAlerts, cells, COLUMNS, finished, groups, kindWord, NOTE_MAX, noteTarget, OPTION, sinceWords, stateOf, stateWord, summary, taskCounts, TASK_WORDS, titleOf, toStories, toDocs, toVerdicts, DOCUMENTS, VERDICT, VERDICTS, verdictInput, verdictLine, waitingPhase, waitingForPlan, windowMessage, type CellState, type Story } from '../progress.ts'
import { outcomeLine } from '../card.ts'
import { go, href, useRoute } from '../route.ts'
import { byProject, DROP, LIST, outsideEpics, projectOf, toEpics, type Epic } from '../roadmap.ts'
import { NO_PROJECT } from '../projects.ts'
import { countsLine, dayWords, FORECAST, forecastLine, LEFT, leftByProject, postable, SET, stepsText, toForecast, toLeft, type Forecast, type LeftStory } from '../left.ts'
import { useOrchestrators } from './Orchestrator.tsx'
import { GanttView } from './Gantt.tsx'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, cx, Empty, Loading } from '../ui.tsx'

/** The stories of the store plus those of `repos`; `null` until the first answer or when the server lacks the action. */
export function useStories(repos: string[]): Story[] | null {
  const { can } = useStore()
  const r = useRead(ACTION, { repo: absolute(repos) })
  const c = useRead(CHANTIER_LIST, {}, can([CHANTIER_LIST]).real)
  return can([ACTION]).real && r?.ok ? withAlerts(toStories(r.data), c?.ok ? c.data : {}) : null
}

const CELL: Record<CellState, string> = {
  done: 'bg-emerald-600 text-white',
  progress: 'bg-indigo-500 text-white',
  waiting: 'bg-amber-400 text-zinc-900',
  todo: 'border border-zinc-300 bg-white',
  skipped: 'bg-zinc-100 text-zinc-500',
  na: 'border border-dashed border-zinc-300 bg-white',
}
const KIND_BADGE: Record<string, string> = { Critical: 'bg-rose-50 text-rose-800 ring-1 ring-rose-200', Normal: 'bg-sky-50 text-sky-800 ring-1 ring-sky-200', Generic: 'bg-zinc-100 text-zinc-800' }
const STATE_BADGE: Record<string, string> = { waiting: 'bg-amber-50 text-amber-900 ring-1 ring-amber-300', progress: 'bg-indigo-50 text-indigo-800 ring-1 ring-indigo-200', done: 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200' }

function CellMark({ state, label, n }: { state: CellState; label: string; n: number }) {
  return (
    <span title={`${n} ${label}: ${CELL_WORDS[state]}`} className={cx('grid size-[18px] place-items-center rounded text-[10px] font-bold', CELL[state])}>
      <span className="sr-only">{`${n} ${label}: ${CELL_WORDS[state]}`}</span>
      {state === 'done' && <Check className="size-3" aria-hidden />}
      {state === 'progress' && <Loader className="size-3" aria-hidden />}
      {state === 'waiting' && '!'}
    </span>
  )
}

const KindBadge = ({ kind }: { kind: string }) => (kindWord(kind) ? <Badge className={KIND_BADGE[kindWord(kind)]}>{kindWord(kind)}</Badge> : null)

/** Frame 09.1: stories whose plan waits for the pilot. */
export function WaitingStrip({ stories }: { stories: Story[] }) {
  const w = waitingForPlan(stories)
  return (
    <Card className="overflow-hidden">
      <CardHead title={`${w.length} waiting for you`} sub={w.length ? 'Nothing moves on these until you decide.' : 'No plan waits for your review.'} />
      {w.map((s) => (
        <a key={s.story} href={href({ page: 'progress', g: s.story })} className="flex items-center gap-4 border-t border-zinc-100 px-4 py-2.5 hover:bg-zinc-50">
          <span className="w-16 shrink-0 font-medium">{s.story}</span>
          <span className="min-w-0 flex-1 truncate">{titleOf(s)}</span>
          <span className="font-medium text-amber-900">Plan review by you</span>
        </a>
      ))}
    </Card>
  )
}

/** The story row of frame 09.2, shared by the flat list and the epic cards. */
export function StoryTable({ stories }: { stories: Story[] }) {
  return (
      <table className="w-full table-fixed border-t border-zinc-100 text-[13px]">
        <thead>
          <tr className="text-left text-xs text-zinc-600">
            <th className="px-4 py-2 font-medium">Story</th>
            <th className="w-[220px] px-2 py-2 font-medium">
              <span className="flex gap-[6px]">{COLUMNS.map((c, i) => <span key={c} title={c} className="w-[18px] text-center">{i + 1}</span>)}</span>
            </th>
            <th className="w-[170px] px-2 py-2 font-medium">State</th>
          </tr>
        </thead>
        <tbody>
          {stories.map((s) => (
            <tr key={s.story} className="border-t border-zinc-100 hover:bg-zinc-50">
              <td className="px-4 py-2.5">
                <a href={href({ page: 'progress', g: s.story })} className="flex items-center gap-2 hover:underline">
                  <span className="shrink-0 font-medium">{s.story}</span>
                  <KindBadge kind={s.kind} />
                  <span className="truncate">{titleOf(s)}</span>
                </a>
              </td>
              <td className="px-2 py-2.5">
                <span className="flex gap-[6px]">{cells(s).map((c, i) => <CellMark key={c.label} state={c.state} label={c.label} n={i + 1} />)}</span>
              </td>
              <td className="px-2 py-2.5">
                <Badge className={STATE_BADGE[stateOf(s)]}>{stateWord(s)}</Badge>
                {ALERT_SHORT[s.alert] && <span title={alertWord(s.alert)} className="ml-1"><Badge className="bg-amber-50 text-amber-900 ring-1 ring-amber-300">{ALERT_SHORT[s.alert]}</Badge></span>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
  )
}

const TABS = [['Not done', (s: Story) => !finished(s)], ['Done', finished], ['All', () => true]] as const

/** Frame 09.2: every story, its kind of code and its eight steps. */
export function StoriesTable({ stories }: { stories: Story[] }) {
  const [tab, setTab] = useState(0)
  const shown = stories.filter(TABS[tab][1])
  return (
    <Card className="overflow-hidden">
      <CardHead
        title="Stories"
        right={
          <div className="flex gap-1">
            {TABS.map(([l, f], i) => (
              <button key={l} aria-pressed={tab === i} onClick={() => setTab(i)} className={cx('cursor-pointer rounded-md px-2.5 py-1 text-xs', tab === i ? 'bg-zinc-900 font-medium text-white' : 'text-zinc-700 hover:bg-zinc-100')}>
                {l} <span className="tabular-nums">{stories.filter(f).length}</span>
              </button>
            ))}
          </div>
        }
      />
      <StoryTable stories={shown} />
      {shown.length === 0 && <Empty title="No story here" />}
      <p className="flex flex-wrap gap-x-4 gap-y-1 border-t border-zinc-100 px-4 py-2.5 text-xs text-zinc-600">
        {(Object.keys(CELL) as CellState[]).map((k) => (
          <span key={k} className="flex items-center gap-1.5"><span className={cx('size-3 rounded', CELL[k])} aria-hidden />{CELL_WORDS[k]}</span>
        ))}
        <span className="ml-auto">Steps: {COLUMNS.map((c, i) => `${i + 1} ${c}`).join(' · ')}</span>
      </p>
    </Card>
  )
}

/** Frames 09 and 01b: done / waiting / running as one bar, and the count line. */
export function SummaryBar({ stories, link, card }: { stories: Story[]; link?: boolean; card?: boolean }) {
  const sum = summary(stories)
  const w = (n: number) => `${sum.total ? (n / sum.total) * 100 : 0}%`
  return (
    <div className={card ? '' : link ? 'max-w-md' : 'w-[320px]'}>
      <div role="img" aria-label={`${sum.done} of ${sum.total} stories done`} className="flex h-1.5 overflow-hidden rounded-full bg-zinc-200">
        <span className="bg-emerald-600" style={{ width: w(sum.done) }} />
        <span className="bg-amber-400" style={{ width: w(sum.waiting) }} />
        <span className="bg-indigo-500" style={{ width: w(sum.running) }} />
      </div>
      <p className="mt-1 text-xs text-zinc-600">{sum.done}/{sum.total} stories done · {sum.waiting} wait for you · {sum.running} running{link && <> · <a className="text-indigo-700 hover:underline" href={href({ page: 'progress' })}>Open Progress</a></>}</p>
    </div>
  )
}

/** Frame 01b: a project's stories as a compact section. */
export function ProjectProgress({ stories }: { stories: Story[] }) {
  return (
    <div className="space-y-3">
      <SummaryBar stories={stories} link />
      <StoriesTable stories={stories} />
    </div>
  )
}

const PLAN_ROWS = [['Effort', 'effort'], ['Delivery', 'delivery'], ['Watch out', 'watch']] as const

/** Frame 06: steps, the plan waiting for review, its tasks grouped by planned pull request. */
/** Phase documents of a repo story as plain text, with Approve and Request changes bound to what was read (ST-88). */
function PhaseReview({ s }: { s: Story }) {
  const { presence, run, can } = useStore()
  const [note, setNote] = useState('')
  const [said, setSaid] = useState('')
  const repos = absolute((useProjects().data?.projects ?? []).flatMap((p) => p.repos))
  const real = can([DOCUMENTS]).real
  const r = useRead(DOCUMENTS, { story: s.story, repo: repos }, real)
  const v = useRead(VERDICTS, { story: s.story, repo: repos }, real)
  if (!real || !r?.ok) return null
  const d = toDocs(r.data)
  if (!d.found) return null
  const phase = waitingPhase(d)
  const sent = v?.ok ? toVerdicts(v.data, s.story) : []
  const msg = windowMessage(presence?.open)
  const give = (verdict: 'approve' | 'changes') =>
    void run(VERDICT, verdictInput(s.story, repos, d, verdict, note)).then((x) => {
      setSaid(x === null ? 'Open the Touch ID window first.' : x.ok ? '' : x.message || x.id)
      if (x?.ok) setNote('')
    })
  return (
    <Card className="space-y-3 p-4">
      <h2 className="flex items-center gap-2 font-semibold"><ClipboardCheck className="size-4 text-amber-700" aria-hidden />Phase documents</h2>
      {d.disagree.length > 0 && <p role="status" className="text-[13px] text-amber-900">Another copy of this story differs: {d.disagree.join(', ')}. You are reading {d.source}.</p>}
      {d.phases.some((p) => p.moved) && <p role="status" className="text-[13px] text-amber-900">Moved without your verdict: {d.phases.filter((p) => p.moved).map((p) => p.name).join(', ')}.</p>}
      {d.docs.map((x) => (
        <details key={x.name} className="rounded-md border border-zinc-200">
          <summary className="cursor-pointer px-3 py-2 text-[13px] font-medium">{x.name}</summary>
          <pre className="max-h-96 overflow-auto whitespace-pre-wrap border-t border-zinc-100 px-3 py-2 text-xs">{x.text}</pre>
        </details>
      ))}
      {sent.map(([p, verdict, state]) => <p key={p} role="status" className="text-[13px] text-amber-900">{verdictLine(p, verdict, state)}</p>)}
      {phase && !sent.some(([p, , st]) => p === phase && st === 'pending') && (
        <div className="space-y-2">
          <p className="text-[13px] text-zinc-600">The {phase} phase waits for you. The orchestrator applies your verdict; the tool writes no file.</p>
          <textarea aria-label="Note for the session" rows={3} maxLength={NOTE_MAX} value={note} placeholder="Note (required to request changes)" onChange={(e) => setNote(e.target.value)} className="w-full rounded-md border border-zinc-300 px-2.5 py-2 text-[13px]" />
          <div className="flex gap-2">
            <Button v="primary" disabled={!!msg} onClick={() => give('approve')}><Check className="size-4" aria-hidden />Approve {phase}</Button>
            <Button disabled={!!msg || !note.trim()} onClick={() => give('changes')}>Request changes</Button>
          </div>
          {(msg || said) && <p role="status" className="text-xs text-amber-900">{msg ?? said}</p>}
        </div>
      )}
    </Card>
  )
}

function PlanReview({ s }: { s: Story }) {
  const { presence, decide } = useStore()
  const [filter, setFilter] = useState<string>('all')
  const [note, setNote] = useState('')
  const found = projectOf(s.repo, useProjects().data?.projects ?? [])
  const project = found === NO_PROJECT ? '' : found
  const hasOrchestrator = !!useOrchestrators().byProject?.has(project)
  const msg = windowMessage(presence?.open)
  const counts = taskCounts(s.tasks)
  const { can } = useStore()
  const shown = useRead(CHANTIER_SHOW, { chantier: s.story.toLowerCase() }, can([CHANTIER_SHOW]).real && s.source === 'store')
  const warnings = shown?.ok ? warningsOf(shown.data) : []
  const shownTasks = s.tasks.filter((t) => filter === 'all' || t.status === filter)
  return (
    <div className="space-y-5">
      <div>
        <a href={href({ page: 'progress' })} className="mb-2 inline-flex items-center gap-1 text-[13px] text-zinc-600 hover:underline"><ArrowLeft className="size-3.5" aria-hidden />All stories</a>
        <p className="flex items-center gap-2 text-sm"><span className="font-medium">{s.story}</span><KindBadge kind={s.kind} /><Badge className={STATE_BADGE[stateOf(s)]}>{stateWord(s)}</Badge></p>
        <h1 className="text-2xl font-semibold tracking-tight">{titleOf(s) || s.story}</h1>
      </div>
      <Card className="px-4 py-4">
        <ol className="flex justify-between">
          {cells(s).map((c, i) => (
            <li key={c.label} className="flex flex-col items-center gap-1.5 text-xs text-zinc-700">
              <CellMark state={c.state} label={c.label} n={i + 1} />
              <span className={cx(c.state === 'waiting' && 'font-semibold text-amber-900', c.state === 'na' && 'text-zinc-500')}>{c.label}</span>
            </li>
          ))}
        </ol>
      </Card>
      {alertWord(s.alert) && (
        <div role="status" className="flex items-center justify-between gap-4 rounded-md bg-amber-50 px-4 py-3 text-[13px] text-amber-900 ring-1 ring-amber-300">
          <p>{alertWord(s.alert)}</p>
          {s.alert === 'cap_reached' && <Button disabled={!!msg} onClick={() => void decide(s.story, OPTION.changes, '', project, true)}>Allow one more round</Button>}
        </div>
      )}
      {warnings.length > 0 && (
        <Card className="p-4">
          <h2 className="flex items-center gap-2 font-semibold"><AlertTriangle className="size-4 text-amber-700" aria-hidden />Warnings from the last hand-over</h2>
          <ul className="mt-2 list-disc pl-5 text-[13px] text-amber-900">{warnings.map((w) => <li key={w}>{warningWord(w)}</li>)}</ul>
        </Card>
      )}
      {s.waiting === 'plan' && (
        <Card className="flex items-start justify-between gap-6 p-4">
          <div className="min-w-0">
            <h2 className="flex items-center gap-2 font-semibold"><ClipboardCheck className="size-4 text-amber-700" aria-hidden />Plan waiting for your review</h2>
            <p className="mt-1 text-[13px] text-zinc-600">Approving lets the orchestrator start the next step right away; it runs no command itself. The planned tasks are listed below.</p>
            <dl className="mt-3 grid grid-cols-[80px_1fr] gap-y-1 text-[13px]">
              <dt className="text-zinc-600">Tasks</dt>
              <dd>{counts.all}</dd>
              {PLAN_ROWS.map(([label, key]) => (
                <div key={key} className="contents">
                  <dt className="text-zinc-600">{label}</dt>
                  <dd className={key === 'watch' ? 'text-amber-900' : ''}>{s.plan[key] || 'not stated in the plan'}</dd>
                </div>
              ))}
            </dl>
          </div>
          <div className="w-[230px] shrink-0 space-y-2">
            {canReview(s) ? (
              <>
                <Button v="primary" className="w-full" disabled={!!msg} onClick={() => void decide(s.story, OPTION.approve)}><Check className="size-4" aria-hidden />Approve: next step</Button>
                <textarea
                  aria-label="Note for the session that wrote the plan"
                  rows={3}
                  maxLength={NOTE_MAX}
                  value={note}
                  placeholder="Note for the planner (optional)"
                  onChange={(e) => setNote(e.target.value)}
                  className="w-full rounded-md border border-zinc-300 px-2.5 py-2 text-[13px]"
                />
                <p className="text-right text-xs text-zinc-600">{note.length} / {NOTE_MAX}</p>
                <p className="text-xs text-zinc-600">{noteTarget(project, hasOrchestrator)}</p>
                <Button className="w-full" disabled={!!msg} onClick={() => void decide(s.story, OPTION.changes, note, project).then((ok) => ok && setNote(''))}>Request changes</Button>
                {msg && <p role="status" className="text-xs text-amber-900">{msg}</p>}
                <p className="text-xs text-zinc-600">Request changes sends the plan back to the planner. Sessions of this story can read your note.</p>
              </>
            ) : (
              <p className="text-xs text-zinc-600">{s.source === 'repo' ? 'This story lives in a repository: decide in the phase documents below.' : 'Nothing to answer here.'}</p>
            )}
          </div>
        </Card>
      )}
      {s.source === 'repo' && <PhaseReview s={s} />}
      <Card className="overflow-hidden">
        <CardHead
          title="Implementation tasks"
          sub={s.waiting === 'plan' && counts.all === counts.todo ? `${counts.all} planned tasks, not started: waiting for your review of the plan` : `${counts.done} of ${counts.all} done`}
          right={
            <div className="flex gap-1 text-xs">
              {([['all', 'All'], ['in_progress', 'In progress'], ['blocked', 'Blocked'], ['todo', 'Not started'], ['done', 'Done']] as const).map(([k, l]) => (
                <button key={k} aria-pressed={filter === k} onClick={() => setFilter(k)} className={cx('cursor-pointer rounded-md px-2 py-1', filter === k ? 'bg-zinc-900 text-white' : 'text-zinc-700 hover:bg-zinc-100')}>{l} <span className="tabular-nums">{counts[k]}</span></button>
              ))}
            </div>
          }
        />
        {s.tasks.length === 0 && <Empty title="No planned tasks" sub="The agent writes them in the story's state.json." />}
        {groups(shownTasks).map((g) => (
          <div key={g.header} className="border-t border-zinc-100">
            <p className="bg-zinc-50 px-4 py-2 text-xs font-semibold text-zinc-800">{g.header}</p>
            <div className="flex items-center gap-4 border-t border-zinc-100 px-4 py-1.5 text-xs text-zinc-600">
              <span className="w-10 shrink-0">Task</span>
              <span className="min-w-0 flex-1">Note</span>
              <span className="w-28">Status</span>
              <span className="w-24" title="Pull request this task lands in"><GitPullRequest className="size-3.5" aria-hidden /><span className="sr-only">Pull request</span></span>
              <span className="w-40 text-right">Last update</span>
            </div>
            {g.tasks.map((t) => (
              <div key={t.id} className="flex items-center gap-4 border-t border-zinc-100 px-4 py-2.5 text-[13px]">
                <code className="w-10 shrink-0 font-mono text-xs text-zinc-700">{t.id}</code>
                <span className="min-w-0 flex-1 truncate" title={t.note}>{t.note || 'no note'}</span>
                <span className={cx('flex w-28 items-center gap-1.5', t.status === 'blocked' && 'font-medium text-rose-800')}>
                  {t.status === 'done' ? <Check className="size-3.5 text-emerald-700" aria-hidden /> : t.status === 'blocked' ? <X className="size-3.5" aria-hidden /> : <Hourglass className="size-3.5 text-zinc-500" aria-hidden />}
                  {TASK_WORDS[t.status] ?? t.status}
                </span>
                <span className="w-24 text-xs text-zinc-600">{t.pr ? `PR ${t.pr}` : 'PR not said'}</span>
                <span className="w-40 text-right text-xs text-zinc-600" title={t.at || undefined}>{t.at ? sinceWords(t.at, Date.now()) : 'not started'}</span>
              </div>
            ))}
          </div>
        ))}
      </Card>
    </div>
  )
}

/** The epics of the server; `null` until the first answer or when the server lacks the action. */
function useEpics() {
  const { can } = useStore()
  const real = can([LIST]).real
  const r = useRead(LIST, {}, real)
  return real && r?.ok ? toEpics(r.data) : null
}

const DROP_WINDOW = 'Open the Touch ID window to drop an epic.'

/** An epic: milestone, "n of m done", its stories as the usual rows, and the pilot's Drop with a confirmation. */
function EpicCard({ e }: { e: Epic }) {
  const { presence, run, setSay } = useStore()
  const [ask, setAsk] = useState(false)
  const open = !!presence?.open
  const drop = async () => {
    const r = await run(DROP, { epic: e.name })
    setAsk(false)
    if (r) setSay(outcomeLine(r))
  }
  return (
    <Card className="overflow-hidden">
      <CardHead
        title={<span className="flex items-center gap-2">{e.title}<Badge className="bg-zinc-100 text-zinc-800">{e.milestone}</Badge></span>}
        sub={<><span className="tabular-nums">{e.done} of {e.total}</span> stories done</>}
        right={
          ask ? (
            <div className="flex items-center gap-2 text-[13px]">
              <span>Drop {e.name}? Work items and story files stay.</span>
              <Button size="sm" disabled={!open} onClick={() => void drop()}>Drop</Button>
              <Button size="sm" onClick={() => setAsk(false)}>Cancel</Button>
            </div>
          ) : (
            <Button size="sm" disabled={!open} title={open ? undefined : DROP_WINDOW} onClick={() => setAsk(true)}>Drop this epic</Button>
          )
        }
      />
      {e.stories.length ? <StoryTable stories={e.stories.map((s) => s.story)} /> : <Empty title="No story declared" />}
    </Card>
  )
}

/** Journey 9: epics grouped by the project their repository belongs to. */
function Roadmap({ epics, projects }: { epics: ReturnType<typeof toEpics>; projects: { name: string; repos: string[] }[] }) {
  if (!epics.epics.length && !epics.unreadable.length) return null
  return (
    <section aria-label="Epics" className="space-y-4">
      {byProject(epics.epics, projects).map((g) => (
        <div key={g.project} className="space-y-3">
          <h2 className="text-sm font-semibold text-zinc-900">{g.project}</h2>
          {g.epics.map((e) => <EpicCard key={e.name} e={e} />)}
        </div>
      ))}
      {epics.reason && <p role="status" className="text-xs text-amber-900">Some progress is missing: {epics.reason}.</p>}
      {epics.unreadable.length > 0 && <p role="status" className="text-xs text-amber-900">{epics.unreadable.length} epic(s) cannot be read: {epics.unreadable.map((u) => u.record).join(', ')}.</p>}
    </section>
  )
}

/** ST-86: one story left: what waits for the pilot, steps left, tasks left; finished work is not shown. */
function LeftStoryRow({ s, reviewable }: { s: LeftStory; reviewable: boolean }) {
  return (
    <li className="border-t border-zinc-100 px-4 py-2.5 text-[13px]">
      <p className="flex items-center gap-2"><a href={href({ page: 'progress', g: s.id })} className="font-medium hover:underline">{s.id}</a><span className="truncate">{s.title}</span></p>
      <p className="text-zinc-700"><span className="text-zinc-600">Steps left: </span>{stepsText(s)}</p>
      {s.tasks.length > 0 && <p className="text-zinc-700"><span className="text-zinc-600">Tasks left: </span>{s.tasks.map((t) => (t.note ? `${t.id} ${t.note}` : t.id)).join(', ')}</p>}
      {s.gestures.length > 0 && (
        <p className="mt-1 flex flex-wrap items-center gap-2"><span className="text-zinc-600">Waiting for you:</span>
          {s.gestures.map((g) => {
            const text = g.charAt(0).toUpperCase() + g.slice(1)
            const chip = 'rounded-md bg-amber-50 px-2 py-0.5 font-medium text-amber-900 ring-1 ring-amber-300'
            // The story page can only act on a plan review; any other gesture has no screen here, so no link.
            return reviewable ? <a key={g} href={href({ page: 'progress', g: s.id })} className={`${chip} hover:bg-amber-100`}>{text}</a> : <span key={g} title="Nothing to do on this page: it is done in its session" className={chip}>{text}</span>
          })}
        </p>
      )}
    </li>
  )
}

const DATE_WINDOW = 'Open the Touch ID window to set a date.'

/** A day input that posts on blur or Enter, only a full day or empty; typing alone writes nothing. */
function DateInput({ label, value, input }: { label: string; value: string; input: Record<string, string> }) {
  const { presence, run, can } = useStore()
  const [v, setV] = useState(value)
  const off = !can([SET]).real || !presence?.open
  const commit = () => {
    if (!postable(v)) return setV(value)
    if (v !== value) void run(SET, { ...input, [Object.keys(input)[0] === 'milestone' ? 'target' : 'end']: v })
  }
  return <input type="date" aria-label={label} value={v} disabled={off} title={off ? DATE_WINDOW : undefined} onChange={(e) => setV(e.target.value)} onBlur={commit} onKeyDown={(e) => e.key === 'Enter' && commit()} className="rounded border border-zinc-300 px-1.5 py-0.5 text-xs" />
}

/** The forecast words under a milestone's target; nothing when the forecast knows nothing of it. */
function ForecastLine({ fc, name }: { fc?: Forecast; name: string }) {
  const m = fc?.milestones.find((x) => x.milestone === name)
  const line = m ? forecastLine(m) : ''
  return line ? <p className="px-4 pb-2 text-xs text-zinc-700">{line}</p> : null
}

/** ST-86 (RG-86-4): what is left by project, milestone, epic and story. */
function WhatsLeft() {
  const pr = useProjects()
  const { can } = useStore()
  const real = can([LEFT]).real
  const r = useRead(LEFT, {}, real)
  const fr = useRead(FORECAST, {}, can([FORECAST]).real)
  const fc = fr?.ok ? toForecast(fr.data) : undefined
  const stories = useStories((pr.data?.projects ?? []).flatMap((p) => p.repos))
  const reviewable = new Set((stories ?? []).filter(canReview).map((x) => x.story.toLowerCase()))
  if (!real) return <p className="text-zinc-600">This server does not offer {LEFT}.</p>
  if (!r) return <Loading />
  if (!r.ok) return <p role="status" className="text-amber-900">{r.message}</p>
  const left = toLeft(r.data)
  if (!left.blocks.length) return <Empty title="No epic declared yet" sub="Orchestrating sessions declare them." />
  const groups = leftByProject(left.blocks, pr.data?.projects ?? [])
  return (
    <section aria-label="What's left" className="space-y-4">
      <p className="text-[13px] font-medium text-zinc-800">{countsLine(left.totals)}{groups.length > 1 && ` · ${groups.length} projects`}</p>
      {groups.map((g) => (
        <div key={g.project} className="space-y-2">
          <h2 className="text-sm font-semibold text-zinc-900">{g.project} <span className="font-normal text-zinc-600">{countsLine(g.counts)}</span></h2>
          {g.blocks.flatMap((b) => b.milestones).map((m, i) => (
            <Card key={`${m.milestone}-${i}`} className="overflow-hidden">
              <details open={!m.done}>
                <summary className="cursor-pointer px-4 py-2.5 font-medium">{m.milestone} <span className="font-normal text-zinc-600">{m.done ? 'done' : countsLine(m)}</span></summary>
                <p className="flex flex-wrap items-center gap-2 px-4 pb-2 text-xs text-zinc-700">
                  <span>{m.target ? `Target ${dayWords(m.target)}` : 'No target'}</span>
                  <DateInput key={m.target ?? ''} label={`Target of ${m.milestone}`} value={m.target ?? ''} input={{ milestone: m.milestone }} />
                </p>
                <ForecastLine fc={fc} name={m.milestone} />
                {m.done && <p className="px-4 pb-2.5 text-xs text-zinc-600">Nothing left in this milestone.</p>}
                {m.epics.map((e) => (
                  <div key={e.name}>
                    <p className="flex flex-wrap items-center gap-2 bg-zinc-50 px-4 py-2 text-xs text-zinc-700">
                      <span className="font-semibold text-zinc-800">Epic: {e.title}</span>
                      <span>{e.end ? `Ends ${dayWords(e.end)}` : 'No end date'}</span>
                      <DateInput key={e.end ?? ''} label={`End of ${e.title}`} value={e.end ?? ''} input={{ epic: e.name }} />
                      {e.afterTarget && <span className="font-medium text-amber-900">after the milestone target</span>}
                      {e.overdue && <span className="font-medium text-amber-900">overdue</span>}
                      {fc?.epics.find((x) => x.name === e.name)?.alert === 'end_late' && <span className="font-medium text-amber-900">forecast after its end</span>}
                    </p>
                    <ul>{e.stories.map((s) => <LeftStoryRow key={s.id} s={s} reviewable={reviewable.has(s.id.toLowerCase())} />)}</ul>
                  </div>
                ))}
              </details>
            </Card>
          ))}
        </div>
      ))}
      {fc && fc.assumptions.length > 0 && <p className="text-xs text-zinc-600">Forecast {fc.assumptions.join('; ')}.</p>}
      {left.reason && <p role="status" className="text-xs text-amber-900">Some progress is missing: {left.reason}.</p>}
    </section>
  )
}

export function Progress() {
  const r = useRoute()
  const pr = useProjects()
  const { can, catalogue } = useStore()
  const stories = useStories((pr.data?.projects ?? []).flatMap((p) => p.repos))
  const epics = useEpics()
  const [tab, setTab] = useState<'left' | 'epics' | 'gantt'>('left')
  const one = r.g ? stories?.find((s) => s.story.toLowerCase() === r.g!.toLowerCase()) : undefined
  if (!catalogue) return <Loading />
  if (!can([ACTION]).real) return <p className="text-zinc-600">This server does not offer {ACTION}.</p>
  if (!stories) return <Loading />
  if (r.g) return one ? <PlanReview key={one.story} s={one} /> : <div className="space-y-4"><a href={href({ page: 'progress' })} className="text-[13px] text-indigo-700 hover:underline">All stories</a><Empty icon={AlertTriangle} title="No such story" sub="It is not in the store nor in the repositories of your projects." /></div>
  return (
    <div className="space-y-6">
      <div className="flex items-end justify-between">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Progress</h1>
          <p className="text-zinc-600">Stories of the store and of the story files in your projects' repositories.</p>
        </div>
        <SummaryBar stories={stories} />
      </div>
      <div role="tablist" aria-label="Progress views" className="flex gap-1 text-sm">
        {([['left', "What's left"], ['gantt', 'Gantt'], ['epics', 'Epics']] as const).map(([k, l]) => (
          <button key={k} role="tab" aria-selected={tab === k} onClick={() => setTab(k)} className={cx('cursor-pointer rounded-md px-3 py-1.5', tab === k ? 'bg-zinc-900 font-medium text-white' : 'text-zinc-700 hover:bg-zinc-100')}>{l}</button>
        ))}
      </div>
      {tab === 'left' ? <WhatsLeft /> : tab === 'gantt' ? <GanttView /> : (
        <>
          <WaitingStrip stories={stories} />
          {epics && <Roadmap epics={epics} projects={pr.data?.projects ?? []} />}
          <StoriesTable stories={outsideEpics(stories, epics?.epics ?? [])} />
        </>
      )}
    </div>
  )
}

export const openStory = (story: string) => go({ page: 'progress', g: story })
