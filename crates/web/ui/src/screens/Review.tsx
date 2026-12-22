import { AlertTriangle, Bot, ChevronRight, CheckCircle2, CircleDashed, GitMerge, GitPullRequest, GitPullRequestClosed, GitPullRequestDraft, XCircle } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { list, read, str } from '../api.ts'
import { toSession } from '../model.ts'
import { locatorOfSel } from '../live.ts'
import { go, useRoute } from '../route.ts'
import { outcomeLine } from '../card.ts'
import { agentRequest, confirmText, defaultTitle, footerText, holder, ENVIRONMENTS, locatorText, mergeAnywayOffered, mergedText, mergeInput, mergeOff, checksWords, COVERAGE_WORDS, RISK_WORDS } from '../prs.ts'
import { checkKind, decisionCounts, diffReviewInput, kgSeeds, memoryNotes, mergeBlockedLines, prState, reasonError, reviewRows, ruleCoverage, staleBanner, toReview, type RDecision, type Review as Rv, type ReviewRow } from '../review.ts'
import { ageWords, groupRows, rowKey, scoreWords, SORT_MODES, toggleOpen, type SortMode } from '../review.ts'
import { useScope } from '../scope.ts'
import { setSelection } from '../selection.ts'
import { PR_NEEDS, snapshotLabel } from '../snapshot.ts'
import { usePrSnapshots, useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, Empty, Loading, ModuleOff } from '../ui.tsx'
import { ComputeSummary } from './ComputeSummary.tsx'

const STATE_ICON = { open: [GitPullRequest, 'text-success'], draft: [GitPullRequestDraft, 'text-soft'], merged: [GitMerge, 'text-action'], closed: [GitPullRequestClosed, 'text-error'] } as const
const CHECK_ICON = { pass: [CheckCircle2, 'text-soft'], fail: [XCircle, 'text-error'], running: [CircleDashed, 'text-attention'], none: [CircleDashed, 'text-soft'] } as const
const REVIEW_TONE = { accepted: 'bg-success/10 text-success', rejected: 'bg-error/10 text-error', to_review: 'bg-hover text-ink' }

export function Review() {
  const st = useStore()
  const real = st.can([...PR_NEEDS, 'prs.merge']).real
  const { envs, now, answered } = usePrSnapshots()
  const projects = useProjects()
  const [scope] = useScope()
  const [openKey, setOpenKey] = useState<string | null>(null)
  const [mode, setMode] = useState<SortMode>('triage')
  // open each environment on mount and when its controller appears
  const opens = ENVIRONMENTS.map((e) => envs.find((x) => x.environment === e)?.open)
  useEffect(() => opens.forEach((open) => void open?.()), opens) // eslint-disable-line react-hooks/exhaustive-deps
  const shown = reviewRows(envs.flatMap((x) => x.state.list ?? []), scope, (p) => projects.data?.projects.find((q) => q.name === p)?.repos ?? [])
  const old = envs.some((x) => x.state.old)
  const refreshing = envs.some((x) => x.state.refreshing)
  const problems = [...new Set(envs.flatMap((x) => [x.state.refreshError, x.state.old ? x.state.error : '']).filter(Boolean))]
  const problem = problems.map((t) => (/[.!?]$/.test(t) ? t : `${t}.`)).join(' ')
  const loading = !answered || (shown.length === 0 && (refreshing || envs.some((x) => !x.state.list && !x.state.error)))
  // the pull request named by the route opens once, when the list first holds it
  const wanted = locatorOfSel(useRoute().sel)
  const hit = shown.find((p) => p.locator === wanted)
  const hitKey = hit && rowKey(hit)
  const opened = useRef<string | null>(null)
  useEffect(() => {
    if (!hitKey || opened.current === wanted) return
    opened.current = wanted
    setOpenKey(hitKey)
  }, [wanted, hitKey])
  if (!real) return <Card className="px-5 py-5"><ModuleOff module="prs" /></Card>
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <h1 className="text-2xl font-medium tracking-tight">Review</h1>
        <Button size="sm" disabled={refreshing} onClick={() => envs.forEach((x) => void x.refresh())}>Refresh</Button>
        <label className="flex items-center gap-1.5 text-xs text-soft">
          Sort
          <select value={mode} onChange={(e) => setMode(e.target.value as SortMode)} className="h-7 rounded-md border border-line-strong bg-surface px-1.5 text-xs">
            {SORT_MODES.map((m) => <option key={m.mode} value={m.mode}>{m.label}</option>)}
          </select>
        </label>
        {envs.map((x) => x.state.meta && <span key={x.environment} className="text-xs text-soft">{x.environment}: {snapshotLabel(x.state.meta, now)}</span>)}
      </div>
      {(old || problem) && (
        <p role="alert" className="flex items-center gap-2 rounded-lg border border-attention/40 bg-attention/10 px-3 py-2 text-[13px] text-attention">
          <AlertTriangle className="size-4" aria-hidden />
          {problem}{old && ' This list is old: Merge is off until a refresh succeeds.'}
        </p>
      )}
      <Card>
        {loading ? <Loading /> : shown.length === 0 ? (
          <Empty icon={GitPullRequest} title="Nothing to review here" sub={envs.length === 0 ? 'No GitHub account is set: add one in Environments.' : 'No pull request matches the scope.'} />
        ) : (
          <ul className="divide-y divide-line">
            {/* one flat keyed list, so an open row keeps its state when it moves */}
            {groupRows(shown, mode).flatMap(({ heading, rows }) => [
              ...(heading ? [<li key={heading} className="px-4 py-1.5 text-[11px] font-medium tracking-wider text-soft uppercase"><h2>{heading}</h2></li>] : []),
              ...rows.map((p) => {
                const key = rowKey(p)
                const on = key === openKey
                return (
                  <li key={key}>
                    <Row p={p} on={on} onPick={() => setOpenKey(toggleOpen(openKey, key))} />
                    {on && <Detail pr={p} old={old} onMerged={() => setOpenKey(null)} />}
                  </li>
                )
              }),
            ])}
          </ul>
        )}
      </Card>
    </div>
  )
}

function Row({ p, on, onPick }: { p: ReviewRow; on: boolean; onPick: () => void }) {
  const [SI, st] = STATE_ICON[prState(p)]
  const [CI, ct] = CHECK_ICON[checkKind(p)]
  const age = ageWords(p.updatedAt, Date.now())
  const score = scoreWords(p)
  return (
    <button onClick={onPick} aria-expanded={on} className={`flex w-full cursor-pointer items-center gap-3 px-4 py-2.5 text-left hover:bg-page ${on ? 'bg-hover' : ''}`}>
      <ChevronRight className={`size-4 shrink-0 text-soft ${on ? 'rotate-90' : ''}`} aria-hidden />
      <SI className={`size-4 shrink-0 ${st}`} aria-label={prState(p)} />
      <span className="min-w-0 flex-1">
        <span className="block truncate font-medium">{p.title}</span>
        <span className="flex items-center gap-1.5 text-xs text-soft">
          <span className={`size-2 shrink-0 rounded-full ${p.environment === 'employer' ? 'bg-action' : 'bg-success'}`} title={p.environment} />
          <span className="truncate">{locatorText(p.locator)} · {p.author}</span>
        </span>
      </span>
      {p.reviewRequested && <Badge className="bg-action/10 text-action">review requested</Badge>}
      {score && <span className="text-xs whitespace-nowrap text-soft">{score}</span>}
      <span className="text-xs whitespace-nowrap text-soft tabular-nums">+{p.additions} -{p.deletions}</span>
      {age && <span className="w-8 text-right text-xs text-soft tabular-nums" title={p.updatedAt}>{age}</span>}
      <span title={checksWords(p)}><CI className={`size-4 shrink-0 ${ct}`} aria-label={checksWords(p)} /></span>
    </button>
  )
}

function Detail({ pr, old, onMerged }: { pr: ReviewRow; old: boolean; onMerged: () => void }) {
  const st = useStore()
  const [rv, setRv] = useState<Rv | null>(null)
  const [n, setN] = useState(0)
  const [rejecting, setRejecting] = useState<string | null>(null)
  const [reason, setReason] = useState('')
  const [notes, setNotes] = useState<ReturnType<typeof memoryNotes>>([])
  const [refusal, setRefusal] = useState<{ id: string; text: string } | null>(null)
  const [why, setWhy] = useState('')
  const [title, setTitle] = useState(defaultTitle(pr))
  const [message, setMessage] = useState('')
  const [asking, setAsking] = useState(false)
  const [phase, setPhase] = useState('')
  const sess = useRead('agents.session.list')
  const sessions = sess?.ok ? list(sess.data, 'sessions').flatMap((o) => toSession(o) ?? []) : null
  const holding = holder(pr, sessions)
  const req = agentRequest(pr, st.cards)
  useEffect(() => {
    setPhase('')
    if (!holding?.chantier) return
    let alive = true
    read('agents.chantier.show', { chantier: holding.chantier })
      .then((r) => alive && r.ok && setPhase(str(r.data, 'current') ?? ''))
      .catch(() => undefined)
    return () => {
      alive = false
    }
  }, [holding?.chantier])
  useEffect(() => {
    setSelection('pr', { locator: pr.locator, head: pr.head || undefined, decision: rejecting ?? undefined })
    return () => setSelection('pr', undefined)
  }, [pr.locator, pr.head, rejecting])
  const canSummary = st.can(['diff.summary']).real
  useEffect(() => {
    if (!canSummary) return
    let alive = true
    read('diff.summary', { pr: pr.locator, head: pr.head })
      .then((r) => alive && setRv(r.ok ? toReview(r.data) : toReview({})))
      .catch(() => alive && setRv(toReview({})))
    return () => {
      alive = false
    }
  }, [pr.locator, pr.head, canSummary, n])
  const seeds = rv ? kgSeeds(pr.locator, rv.items) : []
  const seedKey = seeds.join('\n')
  useEffect(() => {
    setNotes([])
    if (!seedKey) return
    let alive = true
    read('anvil.kg.context-for', { files: seedKey.split('\n'), k: 10 })
      .then((r) => alive && r.ok && setNotes(memoryNotes(r.data)))
      .catch(() => undefined)
    return () => {
      alive = false
    }
  }, [seedKey])
  const send = async (d: RDecision, state: 'accepted' | 'rejected', text?: string) => {
    const r = await st.runInWindow('diff.review', diffReviewInput(pr.locator, pr.head, d, state, text), `Open the Touch ID window to record your review of ${d.id}.`)
    if (!r) return
    if (!r.ok) st.setSay(outcomeLine(r))
    else (setRejecting(null), setReason(''))
    setN((x) => x + 1)
  }
  const merge = async (reasonText = '') => {
    setAsking(false)
    const r = await st.runInWindow('prs.merge', mergeInput(pr.environment, pr, title, message, reasonText), `Open the Touch ID window to merge ${locatorText(pr.locator)}.`)
    if (!r) return
    if (r.ok) {
      st.setSay({ ok: true, text: mergedText(pr.locator, str(r.data, 'decision_check') ?? '') })
      st.reload()
      return onMerged()
    }
    const o = outcomeLine(r)
    if (mergeAnywayOffered(r.id) || r.id === 'pr_override_reason_invalid') return setRefusal({ id: r.id, text: o.text })
    st.setSay(o)
    setN((x) => x + 1)
  }
  const items = rv?.items ?? []
  const counts = decisionCounts(items)
  const cov = ruleCoverage(items)
  const banner = rv ? staleBanner(rv.stale) : null
  const blocked = mergeBlockedLines(items)
  const off = mergeOff(pr, old)
  const ask = confirmText(holding, phase)
  return (
    <div className="space-y-4 border-t border-line bg-page px-5 py-4">
      <div>
        <p className="text-xs text-soft">{locatorText(pr.locator)} · +{pr.additions} -{pr.deletions} · {pr.author}</p>
        <h2 className="text-xl font-medium">{pr.title}</h2>
        <p className="mt-1 flex flex-wrap gap-2 text-xs">
          {rv?.impact && <><Badge className="bg-hover text-ink">{rv.impact.untouchedCallers} untouched callers</Badge><Badge className="bg-hover text-ink">{rv.impact.tests} tests</Badge></>}
          {rv && rv.kind === 'list' && <span className="text-soft">{counts.total} decisions: {counts.accepted} accepted, {counts.rejected} rejected, {counts.toReview} to review</span>}
        </p>
      </div>
      {!canSummary && <p className="text-[13px] text-soft">Decision check not available yet.</p>}
      {rv?.kind === 'absent' && <p className="text-[13px] text-soft">Decisions: not computed yet.</p>}
      {rv?.kind === 'absent' && <ComputeSummary pr={pr.locator} head={pr.head} onDone={() => setN((x) => x + 1)} />}
      {rv?.kind === 'too_large' && <p className="text-[13px] text-soft">Change too large to list its decisions.</p>}
      {banner && <p role="alert" className="rounded-lg bg-attention/10 px-3 py-2 text-[13px] text-attention ring-1 ring-attention/40">{banner}</p>}
      <ul className="space-y-3">
        {items.map((d) => (
          <li key={d.id} className="rounded-lg border border-line px-3 py-2.5 text-[13px]">
            <p className="flex flex-wrap items-center gap-2">
              <b className="font-mono text-xs">{d.id}</b>
              <Badge className={REVIEW_TONE[d.review]}>{d.review.replace('_', ' ')}</Badge>
              <span className="text-xs text-soft">{RISK_WORDS[d.risk]} · {COVERAGE_WORDS[d.coverage]}{d.digest8 && ` · ${d.digest8}`}</span>
            </p>
            <p className="mt-1">{d.summary}</p>
            {d.files.length > 0 && <p className="truncate text-xs text-soft">{d.files.join(', ')}</p>}
            {d.reason && <p className="mt-1 text-xs text-soft">Reason: {d.reason}</p>}
            {rejecting === d.id ? (
              <div className="mt-2 space-y-1">
                <input value={reason} onChange={(e) => setReason(e.target.value)} aria-label="Reason" placeholder="Why (one line, 200 characters)" className="h-8 w-full rounded-md border border-line-strong px-2 text-[13px]" />
                {reason && reasonError(reason) && <p className="text-xs text-error">{reasonError(reason)}</p>}
                <div className="flex gap-2"><Button v="risky" size="sm" disabled={reasonError(reason) !== null} onClick={() => void send(d, 'rejected', reason)}>Reject</Button><Button size="sm" onClick={() => setRejecting(null)}>Cancel</Button></div>
              </div>
            ) : (
              <div className="mt-2 flex gap-2"><Button size="sm" onClick={() => void send(d, 'accepted')}>Accept</Button><Button v="danger" size="sm" onClick={() => (setRejecting(d.id), setReason(''))}>Reject</Button></div>
            )}
          </li>
        ))}
      </ul>
      {items.length > 0 && <p className="text-xs text-soft">Decisions by the rules that read their files: {cov.respects} without a violation, {cov.violates} with a violation, {cov.uncovered} read by no rule{cov.unknown > 0 && `, ${cov.unknown} unknown`}.</p>}
      {notes.length > 0 && (
        <section>
          <h3 className="mb-1 text-[11px] font-medium tracking-wider text-soft uppercase">Memory notes</h3>
          <ul className="space-y-1 text-[13px]">{notes.map((m) => <li key={m.id}>{m.statement}{m.stale && <Badge className="ml-2 bg-attention/10 text-attention">to recheck</Badge>}</li>)}</ul>
        </section>
      )}
      <section className="border-t border-line pt-3">
        {blocked.length > 0 && <ul className="mb-2 text-[13px] text-error">{blocked.map((l) => <li key={l}>{l}</li>)}</ul>}
        {blocked.length === 0 && off && <p className="mb-2 text-[13px] text-attention">{off}</p>}
        {refusal && (
          <div role="alert" className="mb-2 rounded-lg bg-error/10 px-3 py-2.5 text-[13px] text-error ring-1 ring-error/40">
            <p>{refusal.text}</p>
            <input value={why} onChange={(e) => setWhy(e.target.value)} maxLength={500} aria-label="Reason to merge anyway" className="mt-2 h-8 w-full rounded-md border border-error/40 bg-surface px-2 text-[13px]" />
            <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={!why.trim()} onClick={() => void merge(why)}>Merge anyway</Button><Button size="sm" onClick={() => setRefusal(null)}>Cancel</Button></div>
          </div>
        )}
        {req ? (
          <div className="flex flex-wrap items-center gap-2">
            <Badge className="bg-action/10 text-action ring-1 ring-action/40"><Bot className="size-3" aria-hidden />Agent merge requested · #{req.id.slice(0, 4)}</Badge>
            <Button v="primary" onClick={() => go({ page: 'cockpit', g: req.id })}><Bot className="size-4" aria-hidden />Open the agent’s request</Button>
          </div>
        ) : (
          <>
            <details className="mb-2 text-[13px]">
              <summary className="cursor-pointer text-soft">Merge commit message</summary>
              <label className="mt-2 block">Title<input value={title} onChange={(e) => setTitle(e.target.value)} className="mt-1 h-8 w-full rounded-md border border-line-strong px-2 text-[13px]" /></label>
              <label className="mt-2 block">Message<textarea value={message} onChange={(e) => setMessage(e.target.value)} rows={3} className="mt-1 w-full rounded-md border border-line-strong px-2 py-1 text-[13px]" /></label>
            </details>
            {asking && ask && (
              <div role="alert" className="mb-2 rounded-lg bg-attention/10 px-3 py-2.5 text-[13px] text-attention ring-1 ring-attention/40">
                <p>{ask}</p>
                <div className="mt-2 flex gap-2"><Button v="risky" size="sm" onClick={() => void merge()}>Yes, merge</Button><Button size="sm" onClick={() => setAsking(false)}>Cancel</Button></div>
              </div>
            )}
            <Button v="primary" disabled={blocked.length > 0 || !!off} title={off ?? undefined} onClick={() => (ask ? setAsking(true) : void merge())}><GitMerge className="size-4" aria-hidden />Merge</Button>
          </>
        )}
        <p className="mt-2 text-xs text-soft">{footerText(st.presence?.open === true)}</p>
      </section>
    </div>
  )
}
