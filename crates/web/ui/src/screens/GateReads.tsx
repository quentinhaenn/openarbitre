// What the merge gate reads, on the review page: the decision summary and its verdicts (.ctdd/stories/ST-220/04_plan.md, T-5a).
import { useEffect, useId, useRef, useState, useSyncExternalStore } from 'react'
import { read, type Obj } from '../api.ts'
import { clearIf, outcomeLine } from '../card.ts'
import { acceptWaits, BASE_UNKNOWN, freshWords, gateOf, short, verdictOff, type GateRead, type Listed } from '../gateReads.ts'
import { COVERAGE_WORDS, RISK_WORDS } from '../prs.ts'
import type { EvView } from '../renderDecision.ts'
import { reasonError, type RDecision } from '../review.ts'
import { refusalDraft, sourceTitle } from '../sources.ts'
import { useStore } from '../store.tsx'
import { askInput, owedLines, reviewsInput, reviewsOf, settleInput, verdictInput, type Allowed, type Judged, type Reviews, type Verdict } from '../verdicts.ts'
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

const STATE_WORDS: Record<Judged['state'], string> = {
  to_review: 'No verdict on this decision yet.',
  accepted: 'You accepted this decision.',
  rejected: 'You refused this decision',
  stale: 'Your verdict no longer applies: the decision changed since.',
  asked: 'You asked a question and wait for the answer.',
  answered: 'Your question was answered.',
}
/** The state of a decision, in words; a refusal says its reason. */
export const judgedWords = (j: Judged): string => (j.state === 'rejected' ? `${STATE_WORDS.rejected}${j.reason ? `: ${j.reason}` : '.'}` : STATE_WORDS[j.state])

/** `diff.reviews` of a live pull request; the last answer stays on screen while it is read again. A fixture reads nothing. */
export function useReviews(live: { locator: string } | undefined): { rv: Reviews | null; again: () => void } {
  const st = useStore()
  const can = st.can(['diff.reviews']).real
  const pr = live?.locator
  const [n, setN] = useState(0)
  const [got, setGot] = useState<{ pr: string; rv: Reviews } | null>(null)
  useEffect(() => {
    if (!pr || !can) return
    let alive = true
    read('diff.reviews', reviewsInput(pr))
      .then((r) => alive && setGot({ pr, rv: reviewsOf(r) }))
      .catch(() => alive && setGot({ pr, rv: { kind: 'refused', text: 'The service did not answer: your verdicts are not read.' } }))
    return () => { alive = false }
  }, [pr, can, n])
  return { rv: got && got.pr === pr ? got.rv : null, again: () => setN((x) => x + 1) }
}

/** A line with its field and its button, for a gesture that needs a written reason. The text typed stays while the page is left. */
function Why({ at, label, verb, ask, send, off, busy, cancel }: { at: string; label: string; verb: string; ask: string; send: (text: string) => void; off: string | null; busy: boolean; cancel: () => void }) {
  const [text, setText] = useKept(`${at} text`, '')
  const bad = reasonError(text)
  return (
    <form className="vwhy" onSubmit={(e) => { e.preventDefault(); if (!busy && !off && !bad) send(text) }}>
      <label>{label}
        <input autoFocus value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => { if (e.key === 'Escape') (e.preventDefault(), e.stopPropagation(), cancel()) }} />
      </label>
      {text && bad && <span role="alert">{bad}</span>}
      <button type="submit" className="btn" disabled={busy || !!off || !!bad} title={off ?? undefined} aria-label={ask}>{verb}</button>
      <button type="button" className="btn quiet" onClick={cancel}>Cancel</button>
    </form>
  )
}

/** The pilot's verdict on one decision of the report, as the engine serves it, and the gestures it allows. */
export function VerdictWell({ id, judged: j, reviews, locator, head, listed, open, total, unreadable, name, again }: Target & { id: string; judged: Judged | null; reviews: Reviews | null; open: number; total: number; unreadable: EvView[]; name: string }) {
  const st = useStore()
  const at = `${locator} ${head} ${id}`
  const [busy, setBusy] = useKept(`${at} busy`, false) // a call in flight too: never sent twice
  const [form, setForm] = useKept<'' | 'refuse' | 'ask' | 'acknowledge'>(`${at} form`, '')
  const [refusal, setRefusal] = useKept<{ id: string; text: string } | null>(`${at} failed`, null)
  const [text, setText] = useKept(`${at} text`, '')
  const [question, setQuestion] = useKept(`${at} question`, '')
  const back = useRef<HTMLButtonElement | null>(null)
  const well = useRef<HTMLElement>(null)
  const used = useRef<HTMLButtonElement | null>(null)
  useEffect(() => {
    if (busy || !back.current) return
    if (document.activeElement === document.body) (back.current.disabled ? well.current : back.current)?.focus({ preventScroll: true })
    back.current = null
  }, [busy])
  const off = verdictOff({ offered: st.can(['diff.verdict']).real, listed: listed && listed.pr, head })
  const wait = acceptWaits(open, total, unreadable.length)
  const draft = refusalDraft(unreadable)
  if (!kept.has(`${at} drafted`)) kept.set(`${at} drafted`, { current: '' })
  const drafted = kept.get(`${at} drafted`) as { current: string } // the last prefilled reason: a text the pilot typed is never replaced
  useEffect(() => {
    if (form === 'refuse' && text === drafted.current && draft !== text) setText((drafted.current = draft))
  }, [draft]) // eslint-disable-line react-hooks/exhaustive-deps
  const whyId = useId()
  const allowed = (v: Verdict) => j?.actions.find((a) => a.verdict === v)
  const done = (words: string) => (setForm(''), setText(clearIf(text)), setQuestion(clearIf(question)), st.setSay({ ok: true, text: `${words} on ${name}, head ${short(head)}.` }), again())
  const write = async (action: string, input: Obj, words: string, from: HTMLButtonElement | null) => {
    setBusy(true)
    setRefusal(null)
    back.current = from
    try {
      const r = await st.runInWindow(action, input, 'Open the Touch ID window to record your verdict.')
      if (!r) return
      if (!r.ok) {
        const o = outcomeLine(r)
        st.setSay(o) // still told when the pilot left the page
        return setRefusal({ id: r.id, text: o.text })
      }
      done(words)
    } finally {
      setBusy(false)
    }
  }
  const to = { id, revision: j?.revision ?? '' }
  const verdict = (v: Exclude<Verdict, 'clarification_requested'>, words: string, reason?: string) => write('diff.verdict', verdictInput(locator, head, to, v, reason), words, used.current)
  const toggle = (f: typeof form) => (from: HTMLButtonElement) => { used.current = from; if (f === 'refuse' && (!text || text === drafted.current)) setText((drafted.current = draft)); setForm(f) }
  const cancel = () => (setForm(''), used.current?.focus())
  const acc = allowed('accepted')
  const ref = allowed('rejected')
  const ask = allowed('clarification_requested')
  const ack = allowed('acknowledged')
  const bad = reasonError(question)
  const note = (a?: Allowed) => a?.note && <span className="t-meta">{a.note}</span>
  return (
    <section className="verdict" ref={well} tabIndex={-1} aria-label={`Verdict on ${name}`}>
      <h3 className="runhead">Verdict</h3>
      {reviews?.kind === 'refused' && <p role="alert">{reviews.text}</p>}
      {reviews === null && <p role="status">Reading your verdicts…</p>}
      {reviews?.kind === 'read' && reviews.unreadable !== null && <p role="alert">Your recorded verdicts cannot be read, so none is shown: {reviews.unreadable}</p>}
      {reviews?.kind === 'read' && reviews.unreadable === null && !j && <p role="status">The engine serves no verdict record for this decision.</p>}
      {j && (
        <div className="vnow" data-state={j.state}>
          <p>{judgedWords(j)}</p>
          {j.asked && <p>Your question: {j.asked.question}</p>}
          {j.asked?.answer != null && <p>Answer{j.asked.responder ? ` from ${j.asked.responder}` : ''}: {j.asked.answer}</p>}
        </div>
      )}
      {acc && (
        <div className="vcons">
          <button type="button" className="btn primary" disabled={busy || !!off || !!wait} title={off ?? wait ?? undefined} aria-label={`Accept ${name}`} aria-describedby={whyId} onClick={(e) => { used.current = e.currentTarget; void verdict('accepted', 'Acceptance recorded') }}>Accept</button>
          <p className={`gate${!off && !wait ? ' ok' : ''}`} id={whyId} role="status">{off ?? wait ?? 'Every source opened.'}{unreadable.length > 0 && ` Unreadable: ${unreadable.map(sourceTitle).join('; ')}.`}</p>
          {note(acc) || <span className="t-meta">Records your acceptance of this decision. It covers nothing else: not the other decisions, not the unexplained lines, not the merge.</span>}
        </div>
      )}
      {ref && (
        <div className="vcons">
          <button type="button" className="btn" disabled={busy || !!off} title={off ?? undefined} aria-label={`Refuse ${name}`} aria-expanded={form === 'refuse'} onClick={(e) => toggle('refuse')(e.currentTarget)}>Refuse</button>
          {note(ref) || <span className="t-meta">Records your refusal with its reason. Merge is off while this refusal stands.</span>}
          {form === 'refuse' && <Why at={at} label="Why you refuse" verb="Record refusal" ask={`Record refusal of ${name}`} off={off} busy={busy} cancel={cancel} send={(t) => void verdict('rejected', 'Refusal recorded', t)} />}
        </div>
      )}
      {ack && (
        <div className="vcons">
          <button type="button" className="btn" disabled={busy || !!off} title={off ?? undefined} aria-label={`Acknowledge ${name}`} onClick={(e) => ack.reasonRequired ? toggle('acknowledge')(e.currentTarget) : void verdict('acknowledged', 'Withdrawal acknowledged')}>Acknowledge</button>
          {note(ack)}
          {form === 'acknowledge' && <Why at={at} label="Why you acknowledge" verb="Record acknowledgement" ask={`Record acknowledgement of ${name}`} off={off} busy={busy} cancel={cancel} send={(t) => void verdict('acknowledged', 'Withdrawal acknowledged', t)} />}
        </div>
      )}
      {ask && (
        <div className="vcons">
          <button type="button" className="btn" disabled={busy || !!off} title={off ?? undefined} aria-label={`Ask about ${name}`} aria-expanded={form === 'ask'} onClick={(e) => toggle('ask')(e.currentTarget)}>Ask</button>
          {note(ask) || <span className="t-meta">Sends your question to the session that wrote this change. Nothing is decided by it.</span>}
          {form === 'ask' && (
            <form className="vwhy" onSubmit={(e) => { e.preventDefault(); if (!busy && !off && !bad) void write('diff.ask', askInput(locator, head, to, question), 'Question sent', used.current) }}>
              <label>Your question
                <input autoFocus value={question} onChange={(e) => setQuestion(e.target.value)} onKeyDown={(e) => { if (e.key === 'Escape') (e.preventDefault(), e.stopPropagation(), cancel()) }} />
              </label>
              {question && bad && <span role="alert">{bad}</span>}
              <button type="submit" className="btn" disabled={busy || !!off || !!bad} title={off ?? undefined} aria-label={`Send question on ${name}`}>Send question</button>
              <button type="button" className="btn quiet" onClick={cancel}>Cancel</button>
            </form>
          )}
        </div>
      )}
      {refusal && (
        <div className="vsay">
          <p role="alert">{refusal.text}</p>
          <button type="button" className="btn quiet" onClick={() => (setRefusal(null), again())}>Read the verdicts again</button>
        </div>
      )}
      <p className="hintl">A verdict here is kept on <span className="mono">{id}</span>, for head {short(head)}, and holds while the decision keeps the same content.</p>
    </section>
  )
}

/** The refusals still owed, with the gestures that clear them; `box` and `btn` are the classes of the page that shows them. */
export function OwedRows({ reviews, locator, head, listed, again, box = 'callout', btn = 'btn' }: Target & { reviews: Reviews | null; box?: string; btn?: string }) {
  const st = useStore()
  const [busy, setBusy] = useState(false)
  const [open, setOpen] = useState<string | null>(null)
  const off = verdictOff({ offered: st.can(['diff.verdict', 'diff.objection.resolve']).real, listed: listed && listed.pr, head })
  if (!reviews) return null
  if (reviews.kind === 'refused') return <p className={box} role="alert">{owedLines(reviews)[0]}</p>
  const send = async (action: string, input: Obj, words: string) => {
    setBusy(true)
    try {
      const r = await st.runInWindow(action, input, 'Open the Touch ID window to record your verdict.')
      if (!r) return
      st.setSay(r.ok ? { ok: true, text: `${words}, head ${short(head)}.` } : outcomeLine(r))
      if (r.ok) setOpen(null)
      again()
    } finally {
      setBusy(false)
    }
  }
  const lines = owedLines(reviews)
  return (
    <>
      {reviews.owedUnknown !== null && <p className={box} role="alert">{lines[0]}</p>}
      {(reviews.owed ?? []).map((o, i) => {
        const ack = o.actions.find((a) => a.verdict === 'acknowledged')
        return (
          <div key={`${o.kind} ${o.id}`} className={box} data-owed={o.id}>
            <p>{lines[i]}</p>
            {ack && <button type="button" className={btn} disabled={busy || !!off} title={off ?? undefined} aria-label={`Acknowledge ${o.id}`} onClick={() => !ack.reasonRequired ? void send('diff.verdict', verdictInput(locator, head, { id: o.id, revision: o.revision ?? '' }, 'acknowledged'), `Withdrawal of ${o.id} acknowledged`) : setOpen(o.id)}>Acknowledge</button>}
            {o.kind === 'objection' && <button type="button" className={btn} disabled={busy || !!off} title={off ?? undefined} aria-label={`Settle the refusal on ${o.id}`} onClick={() => setOpen(o.id)}>Settle</button>}
            {open === o.id && <Why at={`${locator} ${o.id}`} label={o.kind === 'objection' ? 'Why it is settled' : 'Why you acknowledge'} verb={o.kind === 'objection' ? 'Record settlement' : 'Record acknowledgement'} ask={o.kind === 'objection' ? `Record settlement of ${o.id}` : `Record acknowledgement of ${o.id}`} off={off} busy={busy} cancel={() => setOpen(null)}
              send={(t) => void (o.kind === 'objection' ? send('diff.objection.resolve', settleInput(locator, o.id, t), `Refusal on ${o.id} settled`) : send('diff.verdict', verdictInput(locator, head, { id: o.id, revision: o.revision ?? '' }, 'acknowledged', t), `Withdrawal of ${o.id} acknowledged`))} />}
          </div>
        )
      })}
    </>
  )
}

/** The summary decisions no report decision carries, and what stands in the way of reading them. */
export function GateSection({ gate, base, rest, locator, head, again }: Omit<Target, 'listed'> & { gate: GateRead; base: string; rest: RDecision[] }) {
  const compute = <ComputeSummary pr={locator} head={head} onDone={again} />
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
      {why.length > 0 && <div className="callout">{why.map((w) => <p key={w}>{w}</p>)}{compute}</div>}
      {gate.kind === 'refused' && <div className="callout"><p>{gate.text}</p>{gate.id === 'head_unavailable' && <><p>Computing the decision summary fetches this head into the clone.</p>{compute}</>}</div>}
      {gate.kind !== 'loading' && gate.kind !== 'off' && <p className="hintl">{gate.kind === 'down' && 'The service did not answer: the decision summary is not read. '}<button type="button" className="btn quiet" onClick={again}>Read the decision summary again</button></p>}
      {rest.map((d) => (
        <div key={d.id} id={`sum-${d.id}`} tabIndex={-1} className="other">
          <p className="claim">{d.summary}</p>
          {d.files.length > 0 && <p className="mono">{d.files.join(', ')}</p>}
          <p className="t-meta">{RISK_WORDS[d.risk]} · {COVERAGE_WORDS[d.coverage]} · No verdict can be recorded here: the report carries no such decision.</p>
        </div>
      ))}
    </>
  )
}
