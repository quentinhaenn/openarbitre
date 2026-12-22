import { useEffect, useRef, useState } from 'react'
import { outcomeLine } from '../card.ts'
import { PUSHES, RESEND_WARNING, RESOLVE, resolvedLine, resolveInput, toUnsettled, type Outcome, type Unsettled } from '../orchestrator.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button } from '../ui.tsx'
import { stamp } from '../work.ts'
import { NOT_SERVING, WRAP } from './VerbBar.tsx'

/** The pilot says what became of an uncertain delivery; sent once, never retried. */
export function Settle({ id, fixture }: { id: string; fixture?: boolean }) {
  const st = useStore()
  const [confirm, setConfirm] = useState(false)
  const [busy, setBusy] = useState(false)
  const [said, setSaid] = useState<{ ok: boolean; text: string } | null>(null)
  const opener = useRef<HTMLButtonElement | null>(null)
  const status = useRef<HTMLParagraphElement>(null)
  useEffect(() => { if (said && (!document.activeElement || document.activeElement === document.body)) status.current?.focus() }, [said])
  const down = !fixture && st.conn !== 'live'

  const send = async (outcome: Outcome) => {
    setConfirm(false)
    setSaid(null)
    setBusy(true)
    const out = fixture
      ? { ok: false, text: 'Fixture: nothing was sent.' }
      : resolvedLine(await st.runInWindow(RESOLVE, resolveInput(id, outcome), 'Open the Touch ID window to settle this message.'))
    setBusy(false)
    setSaid(out)
    st.setSay(out) // the message may leave the list
    st.reload()
  }
  const cancel = () => {
    setConfirm(false)
    opener.current?.focus()
  }

  return (
    <div className="space-y-1 py-1 text-[13px] text-ink">
      <div className="flex flex-wrap items-center gap-2">
        <Button className={WRAP} disabled={busy || down} onClick={() => void send('delivered')}>It arrived</Button>
        <Button className={WRAP} disabled={busy || down} onClick={(e) => { opener.current = e.currentTarget; setSaid(null); setConfirm(true) }}>Send it again</Button>
      </div>
      {down && <p className="text-attention">{NOT_SERVING}</p>}
      {confirm && (
        <div role="group" aria-label="Send it again" className="space-y-2 rounded-md border border-line-strong p-3" onKeyDown={(e) => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cancel() } }}>
          <p>{RESEND_WARNING}</p>
          <div className="flex flex-wrap gap-2">
            <Button v="danger" className={WRAP} disabled={busy || down} onClick={() => void send('resend')}>Confirm: Send it again</Button>
            <Button v="ghost" autoFocus className={WRAP} onClick={cancel}>Cancel</Button>
          </div>
        </div>
      )}
      {said && <p ref={status} tabIndex={-1} role="status" className="break-words">{said.text}</p>}
    </div>
  )
}

const SAMPLE: Unsettled = { id: 'fixture', at: Date.now() - 480_000, from: 'You', text: 'Sample message: rebase on main before you go on.' }

/** The messages to one session whose delivery only the pilot can settle; reads only when mounted. */
export function UnsettledList({ session, fixture }: { session: string; fixture?: boolean }) {
  const st = useStore()
  const r = useRead(PUSHES, { session }, !fixture)
  if (!fixture && r && !r.ok) {
    return (
      <div className="space-y-1 py-1 text-[13px]">
        <p className="break-words text-attention">Not read: {outcomeLine(r).text}</p>
        {st.presence?.open !== true && <Button v="primary" className={WRAP} onClick={() => void st.reopenWindow('Open the Touch ID window to read the thread.').then((ok) => ok && st.reload())}>Open the Touch ID window</Button>}
      </div>
    )
  }
  const items = fixture ? [SAMPLE] : r?.ok ? toUnsettled(r.data) : []
  return (
    <ul className="space-y-2 empty:hidden">
      {items.map((u) => (
        <li key={u.id} className="min-w-0 text-[13px]">
          {fixture && <Badge>Fixture</Badge>}
          <p className="text-soft">{u.from} · {stamp(u.at, Date.now())}</p>
          <p className="break-words whitespace-pre-wrap">{u.text}</p>
          <Settle id={u.id} fixture={fixture} />
        </li>
      ))}
    </ul>
  )
}
