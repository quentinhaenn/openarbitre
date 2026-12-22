import { Bot, GitMerge } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, read, str } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { toSession } from '../model.ts'
import { agentRequest, confirmText, defaultTitle, footerText, holder, locatorText, mergeAnywayOffered, mergedText, mergeInput } from '../prs.ts'
import type { ReviewRow } from '../review.ts'
import { go } from '../route.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button } from '../ui.tsx'

/** The merge of a whole pull request, shared by the old list and the review page. */
export function MergeBox({ pr, off, blocked, note, onMerged, onRefused }: { pr: ReviewRow; off: string | null; blocked: string[]; note?: string | null; onMerged: () => void; onRefused: () => void }) {
  const st = useStore()
  const [refusal, setRefusal] = useState<{ id: string; text: string } | null>(null)
  const [why, setWhy] = useState('')
  const [title, setTitle] = useState(defaultTitle(pr))
  const [message, setMessage] = useState('')
  const [asking, setAsking] = useState(false)
  const [phase, setPhase] = useState('')
  const [busy, setBusy] = useState(false)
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
    setBusy(true)
    const r = await st.runInWindow('prs.merge', mergeInput(pr.environment, pr, title, message, reasonText), `Open the Touch ID window to merge ${locatorText(pr.locator)}.`).finally(() => setBusy(false))
    if (!r) return
    if (r.ok) {
      st.setSay({ ok: true, text: mergedText(pr.locator, str(r.data, 'decision_check') ?? '') })
      st.reload()
      return onMerged()
    }
    const o = outcomeLine(r)
    if (mergeAnywayOffered(r.id) || r.id === 'pr_override_reason_invalid') return setRefusal({ id: r.id, text: o.text })
    st.setSay(o)
    st.reload() // a lost answer may be a merge: the list says it
    onRefused()
  }
  const ask = confirmText(holding, phase)
  return (
    <section className="mergebox border-t border-line pt-3">
      {blocked.length > 0 && <ul className="mb-2 text-[13px] text-error">{blocked.map((l) => <li key={l}>{l}</li>)}</ul>}
      {blocked.length === 0 && off && <p className="mb-2 text-[13px] text-attention">{off}</p>}
      {refusal && (
        <div role="alert" className="mb-2 rounded-lg bg-error/10 px-3 py-2.5 text-[13px] text-error ring-1 ring-error/40">
          <p>{refusal.text}</p>
          <input value={why} onChange={(e) => setWhy(e.target.value)} maxLength={500} aria-label="Reason to merge anyway" className="mt-2 h-8 w-full rounded-md border border-error/40 bg-surface px-2 text-[13px]" />
          <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={busy || !why.trim() || blocked.length > 0 || !!off} onClick={() => void merge(why)}>Merge anyway</Button><Button size="sm" onClick={() => setRefusal(null)}>Cancel</Button></div>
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
              <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={busy} onClick={() => void merge()}>Yes, merge</Button><Button size="sm" onClick={() => setAsking(false)}>Cancel</Button></div>
            </div>
          )}
          {note && <p className="mb-2 text-[13px] text-soft">{note}</p>}
          <Button v="primary" disabled={busy || blocked.length > 0 || !!off} title={off ?? undefined} onClick={() => (ask ? setAsking(true) : void merge())}><GitMerge className="size-4" aria-hidden />Merge</Button>
        </>
      )}
      <p className="mt-2 text-xs text-soft">{footerText(st.presence?.open === true)}</p>
    </section>
  )
}
