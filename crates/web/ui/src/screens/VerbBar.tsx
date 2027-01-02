// The served gestures of one row, sent through `sendVerb` only (docs/contract/ST-217.md, `VerbRow`).
import { useEffect, useRef, useState } from 'react'
import { pausedLine, confirmWords, groupVerbs, reasonWords, sendVerb, stillServed, wayOf, type Sent, type Verb } from '../pilotWrites.ts'
import { budgetInput } from '../agentSettings.ts'
import { clearIf } from '../card.ts'
import { NOTE_MAX, NOTHING_SENT, refusalLine } from '../progress.ts'
import { href } from '../route.ts'
import { useStore } from '../store.tsx'
import { Button } from '../ui.tsx'

const TARGET = 'min-h-11 md:min-h-8'
export const WRAP = `${TARGET} h-auto py-1.5 whitespace-normal!`
const SUMMARY = 'min-h-11 cursor-pointer py-3 text-sm md:min-h-8 md:py-1.5'

export function VerbBar({ verbs, project, what, fixture }: { verbs: Verb[]; project: string; what: string; fixture?: boolean }) {
  const st = useStore()
  const [open, setOpen] = useState<Verb | null>(null)
  const [note, setNote] = useState('')
  const noted = useRef('') // the gesture the note was typed for
  const [busy, setBusy] = useState(false)
  const [said, setSaid] = useState<Sent | null>(null)
  const [tokens, setTokens] = useState('')
  const opener = useRef<HTMLButtonElement | null>(null)
  const { main, more, off } = groupVerbs(verbs)
  const paused = pausedLine(st.conn, fixture)
  const moved = open !== null && !stillServed(open, verbs)
  const status = useRef<HTMLParagraphElement>(null)
  // Only when the button that had focus is gone: the pilot may be typing elsewhere.
  useEffect(() => { if (said && (!document.activeElement || document.activeElement === document.body)) status.current?.focus() }, [said])
  const panel = useRef<HTMLDivElement>(null)
  useEffect(() => { if (moved && document.activeElement === document.body) panel.current?.focus() }, [moved])

  const send = async (v: Verb) => {
    setOpen(null)
    setBusy(true)
    const out = fixture
      ? { ok: false, text: 'Fixture: nothing was sent.' }
      : await sendVerb((name, input) => st.runInWindow(name, input, `Open the Touch ID window to ${v.label.toLowerCase()}: ${what}.`), [v], v.action, { project, note, confirmed: v.confirm })
    if (out.ok && v.action === noted.current) setNote(clearIf(note))
    report(out)
  }
  const report = (out: Sent) => {
    setBusy(false)
    setSaid(out)
    if (out.text !== NOTHING_SENT) st.setSay(out) // the row may leave the list; the store already says why nothing left
    st.reload()
  }
  const budgeted = budgetInput(verbs, project, '1') !== null
  const budget = budgetInput(verbs, project, tokens)
  const setBudget = async () => {
    if (!budget) return
    setSaid(null)
    setBusy(true)
    const r = await st.runInWindow('agents.chantier.budget', budget, `Open the Touch ID window to set the budget: ${what}.`)
    if (r?.ok) setTokens('')
    report(r === null ? { ok: false, text: NOTHING_SENT } : r.ok ? { ok: true, text: 'Done: Set the budget.' } : { ok: false, text: refusalLine(r, `Refused: ${r.id}`) })
  }
  const cancel = () => {
    setOpen(null)
    opener.current?.focus()
  }
  const button = (v: Verb) => {
    if (wayOf(v) === 'page') return <a key={v.action} className={`inline-flex items-center text-sm font-medium underline ${TARGET}`} href={href({ page: 'roadmap', project: project || undefined, g: String(v.input.chantier ?? '') })}>Review and decide</a>
    if (wayOf(v) === 'cli') return <p key={v.action} className="text-sm">{v.label}: from the command line, it needs a phase list.</p>
    return (
      <Button key={v.action} className={WRAP} disabled={busy || !!paused} onClick={(e) => {
        setSaid(null)
        if (!v.takesNote && !v.confirm) return void send(v)
        opener.current = e.currentTarget
        if (noted.current !== v.action) setNote('')
        noted.current = v.action
        setOpen(v)
      }}>{v.label}</Button>
    )
  }

  if (verbs.length === 0 && !said && !open) return null
  return (
    <div className="space-y-1 py-1">
      <div className="flex flex-wrap items-center gap-2">{main.map(button)}</div>
      {(more.length > 0 || budgeted) && (
        <details>
          <summary className={SUMMARY}>More actions{more.length > 0 && ` (${more.length})`}</summary>
          <div className="flex flex-wrap items-center gap-2 pb-1">
            {more.map(button)}
            {budgeted && (
              <>
                <input aria-label="Token budget" type="number" min={1} placeholder="Token budget" value={tokens} onChange={(e) => setTokens(e.target.value)} className={`${TARGET} w-36 rounded-md border border-line-strong px-2 text-right text-sm tabular-nums`} />
                <Button className={WRAP} disabled={busy || !!paused || !!fixture || !budget} onClick={() => void setBudget()}>Set the budget</Button>
              </>
            )}
          </div>
        </details>
      )}
      {off.length > 0 && (
        <details>
          <summary className={SUMMARY}>Not available now ({off.length})</summary>
          <ul className="text-sm text-soft">{off.map((v) => <li key={v.action}>{v.label}: {reasonWords(v.reason)}</li>)}</ul>
        </details>
      )}
      {open && (
        <div key={open.action} ref={panel} tabIndex={-1} role="group" aria-label={open.label} className="space-y-2 rounded-md border border-line-strong p-3 text-sm" onKeyDown={(e) => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cancel() } }}>
          {open.takesNote && (
            <label className="block">
              Note (optional)
              <textarea autoFocus readOnly={moved} value={note} maxLength={NOTE_MAX} onChange={(e) => setNote(e.target.value)} className="mt-1 block w-full rounded-md border border-line-strong px-2.5 py-1.5" />
            </label>
          )}
          {moved ? <p role="status">This moved since you opened it. Nothing was sent: close this and read it again.</p> : open.confirm && <p>{confirmWords(open)}</p>}
          <div className="flex flex-wrap gap-2">
            {!moved && <Button v={open.confirm ? 'danger' : 'primary'} className={WRAP} disabled={busy || !!paused} onClick={() => void send(open)}>{open.confirm ? `Confirm: ${open.label}` : open.label}</Button>}
            <Button v="ghost" autoFocus={!open.takesNote} className={WRAP} onClick={cancel}>{moved ? 'Close' : 'Cancel'}</Button>
          </div>
        </div>
      )}
      {paused && (main.length > 0 || more.length > 0 || budgeted || open) && <p className="text-sm text-attention">{paused}</p>}
      {said && <p ref={status} tabIndex={-1} role="status" className="text-sm break-words">{said.text}</p>}
    </div>
  )
}
