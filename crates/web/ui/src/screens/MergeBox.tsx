import { Bot, GitMerge } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { list, read, str } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { toSession } from '../model.ts'
import { agentRequest, confirmText, defaultTitle, holder, locatorText, mergeAnywayOffered, mergedText, mergeInput } from '../prs.ts'
import type { ReviewRow } from '../review.ts'
import { go } from '../route.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button } from '../ui.tsx'
import { mergeRefusal, overrideInput } from '../verdicts.ts'

type Props = { pr: ReviewRow; off: string | null; blocked: string[]; note?: string | null; seen?: { head: string; report: string; version: number } | null; onMerged?: () => void; onRefused: (id: string) => void }

/** The merge of a whole pull request, shared by the old list and the review page. Another target branch starts a new box. */
export const MergeBox = (p: Props) => <Box key={p.pr.base} {...p} />

function Box({ pr, off, blocked, note, seen, onMerged, onRefused }: Props) {
  const st = useStore()
  const [refusal, setRefusal] = useState('') // answered by "Merge anyway"
  const [refused, setRefused] = useState<{ lines: string[]; codes: string[] } | null>(null) // the engine's refusal of the merge, with what it lets the pilot override
  const [overWhy, setOverWhy] = useState('')
  const [said, setSaid] = useState('') // any other refusal, or a lost answer: stays until the next try
  const [why, setWhy] = useState('')
  const [title, setTitle] = useState(defaultTitle(pr))
  const [message, setMessage] = useState('')
  const [asking, setAsking] = useState(false)
  const [phase, setPhase] = useState('')
  const [busy, setBusy] = useState(false)
  const [done, setDone] = useState(false) // merged: the list may be late to say it
  const box = useRef<HTMLElement>(null)
  const offReason = off ?? (pr.base ? null : 'The target branch is unknown: read the list again.')
  const stop = busy || done || blocked.length > 0 || !!offReason
  // a disabled or removed button drops the focus: it stays in the box
  useEffect(() => { if (!busy && (refusal || said) && document.activeElement === document.body) (box.current?.querySelector<HTMLElement>('[role="alert"] input') ?? box.current)?.focus({ preventScroll: true }) }, [busy, refusal, said])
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
  const merge = async (reasonText = '') => {
    setAsking(false)
    if (stop) return
    setBusy(true)
    setSaid('')
    const r = await st.runInWindow('prs.merge', mergeInput(pr.environment, pr, title, message, reasonText), `Open the Touch ID window to merge ${locatorText(pr.locator)}.`).finally(() => setBusy(false))
    if (!r) return
    if (r.ok) {
      setDone(true)
      st.setSay({ ok: true, text: mergedText(pr.locator, str(r.data, 'decision_check') ?? '') })
      st.reload()
      return onMerged?.()
    }
    const o = outcomeLine(r)
    const m = mergeRefusal(r)
    if (m) return (setRefused(m), setSaid(''), setRefusal(''), st.setSay(o), onRefused(r.id))
    if (mergeAnywayOffered(r.id) || r.id === 'pr_override_reason_invalid') return setRefusal(o.text)
    setSaid(o.text)
    setRefusal('')
    st.setSay(o) // still told when the pilot left the page
    onRefused(r.id)
  }
  const override = async () => {
    if (!refused || !seen) return
    setBusy(true)
    const r = await st.runInWindow('diff.override', overrideInput(pr.locator, seen, refused.codes, overWhy.trim()), `Open the Touch ID window to override the refusal of ${locatorText(pr.locator)}.`).finally(() => setBusy(false))
    if (!r) return
    if (!r.ok) return setSaid(outcomeLine(r).text)
    setRefused(null)
    setOverWhy('')
    st.setSay({ ok: true, text: 'Override recorded for this head and this version of the review. Merge again.' })
  }
  const ask = confirmText(holding, phase, pr.base)
  return (
    <section ref={box} tabIndex={-1} aria-label={`Merge ${locatorText(pr.locator)}`} className="mergebox border-t border-line pt-3 outline-none">
      {blocked.length > 0 && <ul className="mb-2 text-sm text-error">{blocked.map((l) => <li key={l}>{l}</li>)}</ul>}
      {blocked.length === 0 && offReason && <p className="mb-2 text-sm text-attention">{offReason}</p>}
      {refused && (
        <div role="alert" className="mb-2 rounded-lg bg-error/10 px-3 py-2.5 text-sm text-error ring-1 ring-error/40">
          <ul>{refused.lines.map((l) => <li key={l}>{l}</li>)}</ul>
          {refused.codes.length > 0 && seen && (
            <>
              <input value={overWhy} onChange={(e) => setOverWhy(e.target.value)} maxLength={500} aria-label="Reason to override" className="mt-2 h-8 w-full rounded-md border border-error/40 bg-surface px-2 text-sm" />
              <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={busy || !overWhy.trim()} onClick={() => void override()}>Record override</Button><Button size="sm" onClick={() => (setRefused(null), setOverWhy(''))}>Cancel</Button></div>
            </>
          )}
        </div>
      )}
      {refusal && (
        <div role="alert" className="mb-2 rounded-lg bg-error/10 px-3 py-2.5 text-sm text-error ring-1 ring-error/40">
          <p>{refusal}</p>
          <input value={why} onChange={(e) => setWhy(e.target.value)} maxLength={500} aria-label="Reason to merge anyway" className="mt-2 h-8 w-full rounded-md border border-error/40 bg-surface px-2 text-sm" />
          <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={stop || !why.trim()} onClick={() => void merge(why)}>Merge anyway</Button><Button size="sm" onClick={() => (setRefusal(''), setWhy(''))}>Cancel</Button></div>
        </div>
      )}
      {req ? (
        <div className="flex flex-wrap items-center gap-2">
          <Badge className="bg-action/10 text-action ring-1 ring-action/40"><Bot className="size-3" aria-hidden />Agent merge requested · #{req.id.slice(0, 4)}</Badge>
          <Button v="primary" onClick={() => go({ page: 'cockpit', g: req.id })}><Bot className="size-4" aria-hidden />Open the agent’s request</Button>
        </div>
      ) : (
        <>
          <details className="mb-2 text-sm">
            <summary className="cursor-pointer text-soft">Merge commit message</summary>
            <label className="mt-2 block">Title<input value={title} onChange={(e) => setTitle(e.target.value)} className="mt-1 h-8 w-full rounded-md border border-line-strong px-2 text-sm" /></label>
            <label className="mt-2 block">Message<textarea value={message} onChange={(e) => setMessage(e.target.value)} rows={3} className="mt-1 w-full rounded-md border border-line-strong px-2 py-1 text-sm" /></label>
          </details>
          {asking && ask && (
            <div role="alert" className="mb-2 rounded-lg bg-attention/10 px-3 py-2.5 text-sm text-attention ring-1 ring-attention/40">
              <p>{ask}</p>
              <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={stop} onClick={() => void merge()}>Yes, merge</Button><Button size="sm" onClick={() => setAsking(false)}>Cancel</Button></div>
            </div>
          )}
          {said && <p role="alert" className="mb-2 text-sm text-error">{said}</p>}
          {note && <p className="mb-2 text-sm text-soft">{note}</p>}
          {pr.base && <p className="mb-2 text-sm text-soft">This merges into <b className="font-medium text-ink">{pr.base}</b>.</p>}
          <Button v="primary" disabled={stop} title={offReason ?? undefined} onClick={() => (ask ? setAsking(true) : void merge())}><GitMerge className="size-4" aria-hidden />Merge</Button>
        </>
      )}
      <p className="mt-2 text-xs text-soft">Merges with the {pr.environment} GitHub account. Touch ID is asked unless its window is already open on this page.</p>
    </section>
  )
}
