// What the merge gate reads, on the review page: the decision summary and its verdicts (.ctdd/stories/ST-220/04_plan.md, T-5a).
import { useEffect, useId, useRef, useState, useSyncExternalStore } from 'react'
import { read } from '../api.ts'
import { clearIf, outcomeLine } from '../card.ts'
import { acceptWaits, BASE_UNKNOWN, freshWords, gateOf, recordedWords, short, unlinkedLock, verdictOff, type GateRead, type Listed } from '../gateReads.ts'
import { COVERAGE_WORDS, RISK_WORDS } from '../prs.ts'
import type { EvView } from '../renderDecision.ts'
import { diffReviewInput, heldOf, reasonError, staleBanner, type RDecision, type ReviewState, type Stale } from '../review.ts'
import { refusalDraft, sourceTitle } from '../sources.ts'
import { useStore } from '../store.tsx'
import { ComputeSummary } from './ComputeSummary.tsx'

/** `diff.summary` of a live pull request head; re-read only on `again()`. A fixture reads nothing. */
export function useGate(live: { locator: string } | undefined, head: string): { gate: GateRead; again: () => void } {
  const st = useStore()
  const can = st.can(['diff.summary']).real
  const pr = live?.locator
  const key = `${pr}@${head}`
  const [n, setN] = useState(0)
  const [got, setGot] = useState<{ key: string; gate: GateRead } | null>(null)
  useEffect(() => {
    if (!pr || !can) return
    let alive = true
    read('diff.summary', { pr, head })
      .then((r) => alive && setGot({ key, gate: gateOf(r) }))
      .catch(() => alive && setGot({ key, gate: { kind: 'down' } }))
    return () => { alive = false }
  }, [pr, head, can, n]) // eslint-disable-line react-hooks/exhaustive-deps
  const gate: GateRead = !pr ? { kind: 'off' }
    : can && got?.key === key ? got.gate // the previous answer stays on screen while it is read again
    : can || st.conn === 'loading' ? { kind: 'loading' } : { kind: 'off' }
  return { gate, again: () => setN((x) => x + 1) }
}

type Target = { locator: string; head: string; listed: Listed; again: () => void }

// what a verdict well holds outlives it: a refusal typed or refused is there on return (ST-242)
const kept = new Map<string, unknown>()
const keptSubs = new Set<() => void>()
const onKept = (f: () => void) => (keptSubs.add(f), () => void keptSubs.delete(f))
function useKept<T>(key: string, initial: T): [T, (v: T | ((now: T) => T)) => void] {
  const now = () => (kept.has(key) ? (kept.get(key) as T) : initial)
  return [useSyncExternalStore(onKept, now), (x) => (kept.set(key, typeof x === 'function' ? (x as (v: T) => T)(now()) : x), keptSubs.forEach((f) => f()))]
}

/** The verdict recorded on one decision of the summary, and the gestures that change it. */
export function VerdictWell({ item, locator, head, listed, open, total, unreadable, lock, name, again }: Target & { item: RDecision; open: number; total: number; unreadable: EvView[]; lock?: string | null; name: string }) {
  const st = useStore()
  const at = `${locator} ${head} ${item.id}`
  const [busy, setBusy] = useKept(`${at} busy`, false) // a call in flight too: never sent twice
  const [refusing, setRefusing] = useKept(`${at} refusing`, false)
  const [reason, setReason] = useKept(`${at} reason`, '')
  if (!kept.has(`${at} drafted`)) kept.set(`${at} drafted`, { current: '' })
  const drafted = kept.get(`${at} drafted`) as { current: string } // the last prefilled reason: a text the pilot typed is never replaced
  const whyId = useId()
  const [refusal, setRefusal] = useKept<{ id: string; text: string } | null>(`${at} failed`, null)
  const acceptRef = useRef<HTMLButtonElement>(null)
  const refuseRef = useRef<HTMLButtonElement>(null)
  const back = useRef<HTMLButtonElement | null>(null)
  const well = useRef<HTMLElement>(null)
  // a disabled button drops the focus: it comes back once the call is over
  useEffect(() => {
    if (busy || !back.current) return
    if (document.activeElement === document.body) (back.current.disabled ? well.current : back.current)?.focus({ preventScroll: true })
    back.current = null
  }, [busy])
  const off = verdictOff({ offered: st.can(['diff.review']).real, listed: listed && listed.pr, head })
  const wait = lock ?? acceptWaits(open, total, unreadable.length)
  const draft = refusalDraft(unreadable)
  // an open, untouched prefilled reason follows the sources (ST-235 R-6)
  useEffect(() => {
    if (refusing && reason === drafted.current && draft !== reason) setReason((drafted.current = draft))
  }, [draft]) // eslint-disable-line react-hooks/exhaustive-deps
  const why = off ?? wait ?? 'Every source opened.'
  const send = async (state: ReviewState, from: HTMLButtonElement | null, text?: string) => {
    setBusy(true)
    setRefusal(null)
    back.current = from
    try {
      const r = await st.runInWindow('diff.review', diffReviewInput(locator, head, item, state, text), 'Open the Touch ID window to record your verdict.')
      if (!r) return
      if (!r.ok) {
        const o = outcomeLine(r)
        st.setSay(o) // still told when the pilot left the page
        return setRefusal({ id: r.id, text: o.text })
      }
      setRefusing(false)
      setReason(clearIf(reason))
      st.setSay({ ok: true, text: `${{ accepted: 'Acceptance recorded', rejected: 'Refusal recorded', to_review: 'Verdict taken back' }[state]} on ${name}, head ${short(head)}.` })
      again()
    } finally {
      setBusy(false)
    }
  }
  const cancel = () => (setRefusing(false), refuseRef.current?.focus())
  const bad = reasonError(reason)
  return (
    <section className="verdict" ref={well} tabIndex={-1} aria-label={`Verdict on ${name}`}>
      <h3 className="runhead">Verdict</h3>
      {item.review !== 'to_review' && (
        <p className="vnow">
          <span>{recordedWords(item, head)}</span>
          <button type="button" className="btn quiet" disabled={busy || !!off} title={off ?? undefined} aria-label={`Take back your verdict on ${name}`} onClick={() => void send('to_review', acceptRef.current)}>Take back</button>
        </p>
      )}
      <div className="vcons">
        <button ref={acceptRef} type="button" className="btn primary" disabled={busy || !!off || !!wait} title={off ?? wait ?? undefined} aria-label={`Accept ${name}`} aria-describedby={whyId} onClick={() => void send('accepted', acceptRef.current)}>Accept</button>
        <p className={`gate${!off && !wait ? ' ok' : ''}`} id={whyId} role="status">{why}{unreadable.length > 0 && ` Unreadable: ${unreadable.map(sourceTitle).join('; ')}.`}</p>
        <span className="t-meta">Records your acceptance of this decision in the decision summary the merge gate reads. It covers nothing else: not the other decisions, not the unexplained lines, not the merge.</span>
      </div>
      <div className="vcons">
        <button ref={refuseRef} type="button" className="btn" disabled={busy || !!off} title={off ?? undefined} aria-label={`Refuse ${name}`} aria-describedby={off ? whyId : undefined} aria-expanded={refusing} onClick={() => {
          if (!reason || reason === drafted.current) setReason((drafted.current = draft))
          setRefusing(true)
        }}>Refuse</button>
        <span className="t-meta">Records your refusal with its reason. Merge is off here while this refusal stands in the summary.</span>
        {refusing && (
          <form className="vwhy" onSubmit={(e) => { e.preventDefault(); if (!busy && !off && !bad) void send('rejected', refuseRef.current, reason) }}>
            <label>Why you refuse
              <input autoFocus value={reason} onChange={(e) => setReason(e.target.value)} onKeyDown={(e) => { if (e.key === 'Escape') (e.preventDefault(), e.stopPropagation(), cancel()) }} />
            </label>
            {reason && bad && <span role="alert">{bad}</span>}
            <button type="submit" className="btn" disabled={busy || !!off || !!bad} title={off ?? undefined} aria-label={`Record refusal of ${name}`}>Record refusal</button>
            <button type="button" className="btn quiet" onClick={cancel}>Cancel</button>
          </form>
        )}
      </div>
      <div className="vcons">
        <button type="button" className="btn" disabled title="Not available yet: questions to the session are not served." aria-label={`Ask about ${name}`}>Ask</button>
        <span className="t-meta">Not available yet: questions to the session are not served.</span>
      </div>
      {refusal && (
        <div className="vsay">
          <p role="alert">{refusal.text}</p>
          {refusal.id !== 'review_stale' && <button type="button" className="btn quiet" onClick={() => (setRefusal(null), again())}>Read the verdict again</button>}
          {refusal.id === 'review_stale' && (
            <>
              <p>The decision summary is not stored for this head, or the decision changed. Compute it, read it again, then judge.</p>
              <ComputeSummary pr={locator} head={head} onDone={() => (setRefusal(null), again())} />
            </>
          )}
        </div>
      )}
      <p className="hintl">A verdict here is kept on <span className="mono">{item.id}</span>, for head {short(head)}. It follows the decision to later heads while its sentence and list of files stay the same, even if the content of those files changes.</p>
    </section>
  )
}

/** The refusals that still block with no decision to carry them (ST-225); `box` and `btn` are the classes of the page that shows them. */
export function HeldRows({ stale, items, locator, head, listed, again, box = 'callout', btn = 'btn' }: Target & { stale: Stale[]; items: RDecision[]; box?: string; btn?: string }) {
  const st = useStore()
  const [busy, setBusy] = useState(false)
  const off = verdictOff({ offered: st.can(['diff.review']).real, listed: listed && listed.pr, head })
  const takeBack = async (s: Stale) => {
    setBusy(true)
    try {
      const r = await st.runInWindow('diff.review', diffReviewInput(locator, head, { id: s.decision, digest: s.digest }, 'to_review'), 'Open the Touch ID window to record your verdict.')
      if (!r) return
      st.setSay(r.ok ? { ok: true, text: `Verdict taken back on ${s.decision}, head ${short(head)}.` } : outcomeLine(r))
      again()
    } finally {
      setBusy(false)
    }
  }
  return heldOf(stale).map((s) => {
    const now = items.find((i) => i.id === s.decision)
    return (
      <div key={`${s.decision} ${s.digest}`} className={box} data-held={s.decision}>
        {s.state === 'unreadable' ? <p>A recorded verdict on {s.decision} cannot be read: it blocks the merge until you take it back.</p> : (
          <>
            <p>A refusal from an earlier analysis still blocks the merge.</p>
            <p>Refused on {s.decision}: {s.summary}</p>
            <p>{s.reason ? `Reason: ${s.reason}` : 'No reason recorded.'} Given at head {short(s.head)}.</p>
            <p>{now ? `The current analysis says under the same name: ${now.summary}` : 'The current analysis lists no decision under this name.'}</p>
          </>
        )}
        <button type="button" className={btn} disabled={busy || !!off} title={off ?? undefined} aria-label={`Take back this refusal on ${s.decision}`} onClick={() => void takeBack(s)}>Take back this refusal</button>
      </div>
    )
  })
}

/** The summary decisions no report decision carries, and what stands in the way of reading them. */
export function GateSection({ gate, base, rest, ...target }: Target & { gate: GateRead; base: string; rest: RDecision[] }) {
  const { locator, head, again } = target
  const compute = <ComputeSummary pr={locator} head={head} onDone={again} />
  const stale = gate.kind === 'read' ? staleBanner(gate.review.stale) : null
  // why the summary is to be computed again: one button for all of it
  const why = gate.kind !== 'read' ? [] : [
    gate.base !== base && `The decision summary compares this head with another base (${short(gate.base)}) than this report (${short(base)}). Compute it again before you judge.`,
    freshWords(gate.freshness, gate.staleBecause),
    gate.baseRefused === null && BASE_UNKNOWN,
    gate.review.kind === 'absent' && (gate.error ? 'The decisions of this head could not be extracted: review the full diff.' : 'The decision summary holds no decision list for this head.'),
  ].filter((w): w is string => !!w)
  return (
    <>
      {rest.length > 0 && <h2 className="dh"><span className="runhead">Other decisions the merge gate reads</span><span className="dt">In the decision summary, matched to no decision above</span></h2>}
      {stale && <p className="callout">{stale}</p>}
      {gate.kind === 'read' && <HeldRows stale={gate.review.stale} items={gate.review.items} {...target} />}
      {why.length > 0 && <div className="callout">{why.map((w) => <p key={w}>{w}</p>)}{compute}</div>}
      {gate.kind === 'refused' && <div className="callout"><p>{gate.text}</p>{gate.id === 'head_unavailable' && <><p>Computing the decision summary fetches this head into the clone.</p>{compute}</>}</div>}
      {gate.kind !== 'loading' && gate.kind !== 'off' && <p className="hintl">{gate.kind === 'down' && 'The service did not answer: the decision summary is not read. '}<button type="button" className="btn quiet" onClick={again}>Read the decision summary again</button></p>}
      {rest.map((d) => (
        <div key={d.id} id={`sum-${d.id}`} tabIndex={-1} className="other">
          <p className="claim">{d.summary}</p>
          {d.files.length > 0 && <p className="mono">{d.files.join(', ')}</p>}
          <p className="t-meta">{RISK_WORDS[d.risk]} · {COVERAGE_WORDS[d.coverage]}</p>
          <VerdictWell item={d} open={0} total={0} unreadable={[]} lock={unlinkedLock(gate, base)} name={d.summary} {...target} />
        </div>
      ))}
    </>
  )
}
