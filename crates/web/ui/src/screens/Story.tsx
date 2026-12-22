// Story page (frames 09 and 06) and the story list pieces: eight steps, plan review, phase documents, rules and verdicts.
import { AlertTriangle, ArrowLeft, Ban, Check, ClipboardCheck, GitPullRequest, Hourglass, Loader, Lock, Pause, SkipForward, X } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import { clearIf } from '../card.ts'
import { ACTION, absolute, ALERT_SHORT, alertWord, canReview, CELL_MARK, CELL_WORDS, cellWords, CHANTIER_LIST, CHANTIER_SHOW, warningsOf, warningWord, withAlerts, cells, COLUMNS, groups, kindWord, NOTE_MAX, NOTHING_SENT, joinStories, storiesNotRead, notDone, noteTarget, openTasks, openTasksLine, OPTION, repoGroups, sinceWords, stateOf, stateWord, summary, taskCounts, TASK_WORDS, titleOf, toDocs, twoCopiesLine, toVerdicts, DOCUMENTS, VERDICT, VERDICTS, verdictInput, verdictLine, waitingPhase, windowMessage, type Cell, type CellState, type Story } from '../progress.ts'
import { mdBlocks } from '../markdown.ts'
import { go, href } from '../route.ts'
import { projectOf } from '../roadmap.ts'
import { NO_PROJECT } from '../projects.ts'
import { setSelection } from '../selection.ts'
import { useOrchestrators } from './Orchestrator.tsx'
import { RulesCard } from './Laws.tsx'
import { useProjects, useRead, useReads, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, Unoffered } from '../ui.tsx'

/** The stories of the store plus those of `repos`; `null` until the first answer or when the server lacks the action. */
export function useStories(repos: string[]): Story[] | null {
  const { can } = useStore()
  const r = useReads(ACTION, repoGroups(repos).map((repo) => ({ repo })))
  const c = useRead(CHANTIER_LIST, {}, can([CHANTIER_LIST]).real)
  const stories = joinStories(r)
  return can([ACTION]).real && stories ? withAlerts(stories, c?.ok ? c.data : {}) : null
}

/** Above a list of stories: the repositories that could not be read; "Loading" while `waiting` and nothing was refused. */
export function StoriesNotRead({ repos, waiting = false }: { repos: string[]; waiting?: boolean }) {
  const lines = storiesNotRead(repos, useReads(ACTION, repoGroups(repos).map((repo) => ({ repo }))))
  if (!lines.length) return waiting ? <Loading /> : null
  return <p role="status" className="px-4 py-2 text-sm break-words text-attention">Not read: {lines.join('; ')}. Stories may be missing here.</p>
}

const CELL: Record<CellState, string> = {
  validated: 'bg-success text-on-status',
  done: 'border border-success bg-surface text-success',
  admin: 'bg-hover text-soft',
  deferred: 'bg-hover text-soft',
  abandoned: 'bg-hover text-soft',
  unknown: 'bg-attention/10 text-attention ring-1 ring-attention/40',
  progress: 'bg-action text-on-action',
  waiting: 'bg-attention text-ink',
  todo: 'border border-line-strong bg-surface',
  skipped: 'bg-hover text-soft',
  na: 'border border-dashed border-line-strong bg-surface',
}
const KIND_BADGE: Record<string, string> = { Critical: 'bg-error/10 text-error ring-1 ring-error/40', Normal: 'bg-hover text-ink ring-1 ring-line-strong', Generic: 'bg-hover text-ink' }
const STATE_BADGE: Record<string, string> = { waiting: 'bg-attention/10 text-attention ring-1 ring-attention/40', progress: 'bg-action/10 text-action ring-1 ring-action/40', done: 'bg-success/10 text-success ring-1 ring-success/40', deferred: 'bg-hover text-ink ring-1 ring-line-strong', abandoned: 'bg-hover text-ink ring-1 ring-line-strong', closed: 'bg-hover text-ink ring-1 ring-line-strong', inapplicable: 'bg-hover text-ink ring-1 ring-line-strong' }

const MARKS: Record<(typeof CELL_MARK)[CellState], ReactNode> = {
  check: <Check className="size-3" aria-hidden />,
  loader: <Loader className="size-3" aria-hidden />,
  bang: '!',
  question: '?',
  skip: <SkipForward className="size-3" aria-hidden />,
  lock: <Lock className="size-3" aria-hidden />,
  pause: <Pause className="size-3" aria-hidden />,
  ban: <Ban className="size-3" aria-hidden />,
  '': null,
}

function CellMark({ cell, n }: { cell: Cell; n: number }) {
  const { state, label } = cell
  return (
    <span title={`${n} ${label}: ${cellWords(cell)}`} className={cx('grid size-[18px] place-items-center rounded text-xs font-medium', CELL[state])}>
      <span className="sr-only">{`${n} ${label}: ${cellWords(cell)}`}</span>
      {MARKS[CELL_MARK[state]]}
    </span>
  )
}

const KindBadge = ({ kind }: { kind: string }) => (kindWord(kind) ? <Badge className={KIND_BADGE[kindWord(kind)]}>{kindWord(kind)}</Badge> : null)

/** Said next to the state of a story whose steps are over while tasks are not (ST-233). */
export function OpenTasks({ s }: { s: Story }) {
  const line = openTasksLine(openTasks(s))
  return line ? <Badge className="bg-attention/10 text-attention ring-1 ring-attention/40"><AlertTriangle className="mr-1 inline size-3" aria-hidden />{line}</Badge> : null
}

/** The story row of frame 09.2, shared by the flat list and the epic cards. */
export function StoryTable({ stories }: { stories: Story[] }) {
  return (
      <table className="w-full table-fixed border-t border-line text-sm">
        <thead>
          <tr className="text-left text-xs text-soft">
            <th className="px-4 py-2 font-medium">Story</th>
            <th className="w-[220px] px-2 py-2 font-medium">
              <span className="flex gap-[6px]">{COLUMNS.map((c, i) => <span key={c} title={c} className="w-[18px] text-center">{i + 1}</span>)}</span>
            </th>
            <th className="w-[170px] px-2 py-2 font-medium">State</th>
          </tr>
        </thead>
        <tbody>
          {stories.map((s) => (
            <tr key={s.story} className="border-t border-line hover:bg-page">
              <td className="px-4 py-2.5">
                <a href={href({ page: 'roadmap', g: s.story })} className="flex items-center gap-2 hover:underline">
                  <span className="shrink-0 font-medium">{s.story}</span>
                  <KindBadge kind={s.kind} />
                  <span className="truncate">{titleOf(s)}</span>
                </a>
              </td>
              <td className="px-2 py-2.5">
                <span className="flex gap-[6px]">{cells(s).map((c, i) => <CellMark key={c.label} cell={c} n={i + 1} />)}</span>
              </td>
              <td className="px-2 py-2.5">
                <Badge className={STATE_BADGE[stateOf(s)]}>{stateWord(s)}</Badge>
                <span className="ml-1"><OpenTasks s={s} /></span>
                {ALERT_SHORT[s.alert] && <span title={alertWord(s.alert)} className="ml-1"><Badge className="bg-attention/10 text-attention ring-1 ring-attention/40">{ALERT_SHORT[s.alert]}</Badge></span>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
  )
}

const TABS = [['Not done', notDone], ['Done', (s: Story) => !notDone(s)], ['All', () => true]] as const

/** Frame 09.2: every story, its kind of code and its eight steps. */
export function StoriesTable({ stories }: { stories: Story[] }) {
  const [tab, setTab] = useState(0)
  const shown = stories.filter(TABS[tab][1])
  const present = new Set(shown.flatMap((s) => cells(s).map((c) => c.state)))
  return (
    <Card className="overflow-hidden">
      <CardHead
        title="Stories"
        right={
          <div className="flex gap-1">
            {TABS.map(([l, f], i) => (
              <button key={l} aria-pressed={tab === i} onClick={() => setTab(i)} className={cx('cursor-pointer rounded-md px-2.5 py-1 text-xs', tab === i ? 'bg-action font-medium text-on-action' : 'text-soft hover:bg-hover')}>
                {l} <span className="tabular-nums">{stories.filter(f).length}</span>
              </button>
            ))}
          </div>
        }
      />
      <StoryTable stories={shown} />
      {shown.length === 0 && <Empty title="No story here" />}
      <p className="flex flex-wrap gap-x-4 gap-y-1 border-t border-line px-4 py-2.5 text-xs text-soft">
        {(Object.keys(CELL) as CellState[]).filter((k) => present.has(k)).map((k) => (
          <span key={k} className="flex items-center gap-1.5"><span className={cx('grid size-[18px] place-items-center rounded text-xs font-medium', CELL[k])} aria-hidden>{MARKS[CELL_MARK[k]]}</span>{CELL_WORDS[k]}</span>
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
      <div role="img" aria-label={`${sum.done} of ${sum.total} stories done`} className="flex h-1.5 overflow-hidden rounded-full bg-track">
        <span className="bg-success" style={{ width: w(sum.done) }} />
        <span className="bg-attention" style={{ width: w(sum.waiting) }} />
        <span className="bg-action" style={{ width: w(sum.running) }} />
      </div>
      <p className="mt-1 text-xs text-soft">{sum.done}/{sum.total} stories done · {sum.waiting} wait for you · {sum.running} running{link && <> · <a className="text-action hover:underline" href={href({ page: 'roadmap' })}>Open Roadmap</a></>}</p>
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

/** A phase document as React text blocks (ST-173, R-UI-8): never HTML. */
function Markdown({ text }: { text: string }) {
  return (
    <>
      {mdBlocks(text).map((b, i) =>
        b.t === 'h' ? <p key={i} className={cx('font-medium text-ink', b.level === 1 && 'text-sm')}>{b.text}</p>
        : b.t === 'p' ? <p key={i}>{b.text}</p>
        : b.t === 'ul' ? <ul key={i} className="list-disc pl-5">{b.items.map((x, j) => <li key={j}>{x}</li>)}</ul>
        : b.t === 'ol' ? <ol key={i} className="list-decimal pl-5">{b.items.map((x, j) => <li key={j}>{x}</li>)}</ol>
        : <pre key={i} className="overflow-auto whitespace-pre-wrap rounded bg-page p-2 font-mono">{b.text}</pre>,
      )}
    </>
  )
}

const PLAN_ROWS = [['Effort', 'effort'], ['Delivery', 'delivery'], ['Watch out', 'watch']] as const

/** Frame 06: steps, the plan waiting for review, its tasks grouped by planned pull request. */
/** Phase documents of a repo story as plain text, with Approve and Request changes bound to what was read (ST-88). */
function PhaseReview({ s }: { s: Story }) {
  const { presence, run, can } = useStore()
  const [note, setNote] = useState('')
  const [said, setSaid] = useState('')
  const repos = absolute([s.repo]) // the repository whose progress is shown, never one of the same story name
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
      setSaid(x === null ? NOTHING_SENT : x.ok ? '' : x.message || x.id)
      if (x?.ok) setNote(clearIf(note))
    })
  return (
    <Card className="space-y-3 p-4">
      <h2 className="flex items-center gap-2 font-medium"><ClipboardCheck className="size-4 text-attention" aria-hidden />Phase documents</h2>
      {twoCopiesLine(d) && <p role="alert" className="flex items-start gap-2 text-sm text-attention"><AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden />{twoCopiesLine(d)}</p>}
      {d.disagree.length > 0 && <p role="status" className="text-sm text-attention">Another copy of this story differs: {d.disagree.join(', ')}. You are reading {d.source}.</p>}
      {d.phases.some((p) => p.moved) && <p role="status" className="text-sm text-attention">Moved without your verdict: {d.phases.filter((p) => p.moved).map((p) => p.name).join(', ')}.</p>}
      {d.docs.map((x) => (
        <details key={x.name} className="rounded-md border border-line">
          <summary className="cursor-pointer px-3 py-2 text-sm font-medium">{x.name}</summary>
          <div className="max-h-96 space-y-2 overflow-auto border-t border-line px-3 py-2 text-xs"><Markdown text={x.text} /></div>
        </details>
      ))}
      {sent.map(([p, verdict, state]) => <p key={p} role="status" className="text-sm text-attention">{verdictLine(p, verdict, state)}</p>)}
      {phase && !sent.some(([p, , st]) => p === phase && st === 'pending') && (
        <div className="space-y-2">
          <p className="text-sm text-soft">The {phase} phase waits for you. The orchestrator applies your verdict; the tool writes no file.</p>
          <textarea aria-label="Note for the session" rows={3} maxLength={NOTE_MAX} value={note} placeholder="Note (required to request changes)" onChange={(e) => setNote(e.target.value)} className="w-full rounded-md border border-line-strong px-2.5 py-2 text-sm" />
          <div className="flex gap-2">
            <Button v="primary" disabled={!!msg} onClick={() => give('approve')}><Check className="size-4" aria-hidden />Approve {phase}</Button>
            <Button disabled={!!msg || !note.trim()} onClick={() => give('changes')}>Request changes</Button>
          </div>
          {(msg || said) && <p role="status" className="text-sm text-attention">{msg ?? said}</p>}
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
  useEffect(() => {
    setSelection('story', { id: s.story, project, phase: s.current || undefined })
    return () => setSelection('story', undefined)
  }, [s.story, project, s.current])
  const msg = windowMessage(presence?.open)
  const counts = taskCounts(s.tasks)
  // an abandoned task is in neither number (ST-233)
  const planned = s.tasks.filter((t) => t.status !== 'abandoned').length
  const { can } = useStore()
  const shown = useRead(CHANTIER_SHOW, { chantier: s.story.toLowerCase() }, can([CHANTIER_SHOW]).real && s.source === 'store')
  const warnings = shown?.ok ? warningsOf(shown.data) : []
  const shownTasks = s.tasks.filter((t) => filter === 'all' || t.status === filter)
  return (
    <div className="space-y-5">
      <div>
        <a href={href({ page: 'roadmap' })} className="mb-2 inline-flex items-center gap-1 text-sm text-soft hover:underline"><ArrowLeft className="size-3.5" aria-hidden />All stories</a>
        <p className="flex items-center gap-2 text-sm"><span className="font-medium">{s.story}</span><KindBadge kind={s.kind} /><Badge className={STATE_BADGE[stateOf(s)]}>{stateWord(s)}</Badge><OpenTasks s={s} /></p>
        <h1 className="text-2xl font-medium tracking-tight">{titleOf(s) || s.story}</h1>
      </div>
      <Card className="px-4 py-4">
        <ol className="flex justify-between">
          {cells(s).map((c, i) => (
            <li key={c.label} className="flex flex-col items-center gap-1.5 text-xs text-soft">
              <CellMark cell={c} n={i + 1} />
              <span className={cx(c.state === 'waiting' && 'font-medium text-attention', c.state === 'na' && 'text-soft')}>{c.label}</span>
            </li>
          ))}
        </ol>
      </Card>
      {alertWord(s.alert) && (
        <div role="status" className="flex items-center justify-between gap-4 rounded-md bg-attention/10 px-4 py-3 text-sm text-attention ring-1 ring-attention/40">
          <p>{alertWord(s.alert)}</p>
          {s.alert === 'cap_reached' && <Button disabled={!!msg} onClick={() => void decide(s.story, OPTION.changes, '', project, true, s.rev)}>Allow one more round</Button>}
        </div>
      )}
      {warnings.length > 0 && (
        <Card className="p-4">
          <h2 className="flex items-center gap-2 font-medium"><AlertTriangle className="size-4 text-attention" aria-hidden />Warnings from the last hand-over</h2>
          <ul className="mt-2 list-disc pl-5 text-sm text-attention">{warnings.map((w) => <li key={w}>{warningWord(w)}</li>)}</ul>
        </Card>
      )}
      {s.waiting === 'plan' && (
        <Card className="flex items-start justify-between gap-6 p-4">
          <div className="min-w-0">
            <h2 className="flex items-center gap-2 font-medium"><ClipboardCheck className="size-4 text-attention" aria-hidden />Plan waiting for your review</h2>
            <p className="mt-1 text-sm text-soft">Approving lets the orchestrator start the next step right away; it runs no command itself. The planned tasks are listed below.</p>
            <dl className="mt-3 grid grid-cols-[80px_1fr] gap-y-1 text-sm">
              <dt className="text-soft">Tasks</dt>
              <dd>{planned}</dd>
              {PLAN_ROWS.map(([label, key]) => (
                <div key={key} className="contents">
                  <dt className="text-soft">{label}</dt>
                  <dd className={key === 'watch' ? 'text-attention' : ''}>{s.plan[key] || 'not stated in the plan'}</dd>
                </div>
              ))}
            </dl>
          </div>
          <div className="w-[230px] shrink-0 space-y-2">
            {canReview(s) ? (
              <>
                <Button v="primary" className="w-full" disabled={!!msg} onClick={() => void decide(s.story, OPTION.approve, '', '', false, s.rev, s.digest)}><Check className="size-4" aria-hidden />Approve: next step</Button>
                <textarea
                  aria-label="Note for the session that wrote the plan"
                  rows={3}
                  maxLength={NOTE_MAX}
                  value={note}
                  placeholder="Note for the planner (optional)"
                  onChange={(e) => setNote(e.target.value)}
                  className="w-full rounded-md border border-line-strong px-2.5 py-2 text-sm"
                />
                <p className="text-right text-xs text-soft">{note.length} / {NOTE_MAX}</p>
                <p className="text-xs text-soft">{noteTarget(project, hasOrchestrator)}</p>
                <Button className="w-full" disabled={!!msg} onClick={() => void decide(s.story, OPTION.changes, note, project, false, s.rev).then((ok) => ok && setNote(clearIf(note)))}>Request changes</Button>
                {msg && <p role="status" className="text-sm text-attention">{msg}</p>}
                <p className="text-xs text-soft">Request changes sends the plan back to the planner. Sessions of this story can read your note.</p>
              </>
            ) : (
              <p className="text-xs text-soft">{s.source === 'repo' ? 'This story lives in a repository: decide in the phase documents below.' : 'Nothing to answer here.'}</p>
            )}
          </div>
        </Card>
      )}
      {s.source === 'repo' && <PhaseReview s={s} />}
      {s.repo.startsWith('/') && <RulesCard repo={s.repo} />}
      <Card className="overflow-hidden">
        <CardHead
          title="Implementation tasks"
          sub={s.waiting === 'plan' && planned === counts.todo ? `${planned} planned tasks, not started: waiting for your review of the plan` : `${counts.done} of ${planned} done`}
          right={
            <div className="flex gap-1 text-xs">
              {([['all', 'All'], ['in_progress', 'In progress'], ['blocked', 'Blocked'], ['todo', 'Not started'], ['done', 'Done']] as const).map(([k, l]) => (
                <button key={k} aria-pressed={filter === k} onClick={() => setFilter(k)} className={cx('cursor-pointer rounded-md px-2 py-1', filter === k ? 'bg-action text-on-action' : 'text-soft hover:bg-hover')}>{l} <span className="tabular-nums">{counts[k]}</span></button>
              ))}
            </div>
          }
        />
        {s.tasks.length === 0 && <Empty title="No planned tasks" sub="The agent writes them in the story's state.json." />}
        {groups(shownTasks).map((g) => (
          <div key={g.header} className="border-t border-line">
            <p className="bg-page px-4 py-2 text-xs font-medium text-ink">{g.header}</p>
            <div className="flex items-center gap-4 border-t border-line px-4 py-1.5 text-xs text-soft">
              <span className="w-10 shrink-0">Task</span>
              <span className="min-w-0 flex-1">Note</span>
              <span className="w-28">Status</span>
              <span className="w-24" title="Pull request this task lands in"><GitPullRequest className="size-3.5" aria-hidden /><span className="sr-only">Pull request</span></span>
              <span className="w-40 text-right">Last update</span>
            </div>
            {g.tasks.map((t) => (
              <div key={t.id} className="flex items-center gap-4 border-t border-line px-4 py-2.5 text-sm">
                <code className="w-10 shrink-0 font-mono text-xs text-soft">{t.id}</code>
                <span className="min-w-0 flex-1 truncate" title={t.note}>{t.note || 'no note'}</span>
                <span className={cx('flex w-28 items-center gap-1.5', t.status === 'blocked' && 'font-medium text-error')}>
                  {t.status === 'done' ? <Check className="size-3.5 text-success" aria-hidden /> : t.status === 'blocked' || t.status === 'abandoned' ? <X className="size-3.5" aria-hidden /> : <Hourglass className="size-3.5 text-soft" aria-hidden />}
                  {TASK_WORDS[t.status] ?? t.status}
                </span>
                <span className="w-24 text-xs text-soft">{t.pr ? `PR ${t.pr}` : 'PR not said'}</span>
                <span className="w-40 text-right text-xs text-soft" title={t.at || undefined}>{t.at ? sinceWords(t.at, Date.now()) : 'not started'}</span>
              </div>
            ))}
          </div>
        ))}
      </Card>
    </div>
  )
}

/** The page of one story (route `roadmap` with `g`). */
export function StoryPage({ id }: { id: string }) {
  const pr = useProjects()
  const { can, catalogue } = useStore()
  const repos = (pr.data?.projects ?? []).flatMap((p) => p.repos)
  const stories = useStories(repos)
  const one = stories?.find((s) => s.story.toLowerCase() === id.toLowerCase())
  if (!catalogue) return <Loading />
  if (!stories && can([ACTION]).real) return <StoriesNotRead repos={repos} waiting />
  if (!can([ACTION]).real) return <Unoffered what="This story cannot be read" action={ACTION} />
  return one ? <PlanReview key={one.story} s={one} /> : <div className="space-y-4"><a href={href({ page: 'roadmap' })} className="text-sm text-action hover:underline">All stories</a><StoriesNotRead repos={repos} /><Empty icon={AlertTriangle} title="No such story" sub="It is not in the store nor in the repositories of your projects." /></div>
}

export const openStory = (story: string) => go({ page: 'roadmap', g: story })
