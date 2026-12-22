// "Ready for you": the results the pilot asked for, above what waits for him (ST-224 RG-224-9).
import { PackageCheck } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import type { Result } from '../api.ts'
import { lastOk } from '../counters.ts'
import { pausedLine } from '../pilotWrites.ts'
import { age } from '../motion.ts'
import { NOTHING_SENT } from '../progress.ts'
import { awaitedLine, byWords, CLOSE_RESULT, closedLine, closeResultInput, placeOf, RESULTS, toResults, unreadNote, type Awaited } from '../results.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead } from '../ui.tsx'
import { WRAP } from './VerbBar.tsx'

/** The served results; `rows` is null until read, `note` says what the last read could not give, `real` when the server offers the list. */
export function useResults(): { real: boolean; rows: Awaited[] | null; note: string } {
  const real = useStore().can([RESULTS]).real
  const r = useRead(RESULTS, {}, real)
  const last = useRef<Result | null>(null)
  last.current = lastOk(last.current, r)
  const kept = last.current
  return { real, rows: real && kept?.ok ? toResults(kept.data) : null, note: real ? unreadNote(r, kept?.ok === true) : '' }
}

/** "Got it" or "No longer awaited": sent once with the revision read, never retried. */
function Close({ r, label, fixture }: { r: Awaited; label: string; fixture: boolean }) {
  const st = useStore()
  const [busy, setBusy] = useState(false)
  const [said, setSaid] = useState<{ ok: boolean; text: string; rev: number } | null>(null)
  const status = useRef<HTMLParagraphElement>(null)
  const closed = useRef(false)
  const paused = pausedLine(st.conn, fixture)
  const done = said?.ok && said.rev === r.rev
  useEffect(() => { if (said && (!document.activeElement || document.activeElement === document.body)) status.current?.focus() }, [said])
  useEffect(() => () => { // the entry leaves with the focus in it: the page title takes it
    const h = document.querySelector<HTMLElement>('main h1')
    if (closed.current && h && (!document.activeElement || document.activeElement === document.body)) (h.tabIndex = -1, h.focus({ preventScroll: true }))
  }, [])

  const send = async () => {
    setSaid(null)
    setBusy(true)
    const x = fixture ? null : await st.runInWindow(CLOSE_RESULT, closeResultInput(r), 'Open the Touch ID window to close this result.')
    const out = x ? closedLine(x) : { ok: false, text: fixture ? 'Fixture: nothing was sent.' : NOTHING_SENT }
    closed.current = out.ok
    setBusy(false)
    setSaid({ ...out, rev: r.rev })
    if (x || fixture) st.setSay(out) // the entry may leave the list
    st.reload()
  }

  return (
    <div className="mt-2 space-y-1 text-[13px]">
      {!done && <Button className={WRAP} aria-label={`${label}: ${r.what}`} disabled={busy || !!paused} onClick={() => void send()}>{label}</Button>}
      {paused && <p className="text-attention">{paused}</p>}
      {said && (!said.ok || done) && <p ref={status} tabIndex={-1} role="status" className="break-words">{said.text}</p>}
    </div>
  )
}

function Ready({ r, fixture }: { r: Awaited; fixture: boolean }) {
  const st = useStore()
  const place = placeOf(r.where)
  const copy = (path: string) => navigator.clipboard.writeText(path).then(
    () => st.setSay({ ok: true, text: 'Path copied.' }),
    () => st.setSay({ ok: false, text: 'Not copied: select the path.' }),
  )
  return (
    <article className="px-4 py-3">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div className="min-w-0 flex-1 basis-72">
          <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px] text-soft">
            <Badge className="bg-success/10 text-success ring-1 ring-success/40"><PackageCheck className="size-3.5" aria-hidden />Result ready</Badge>
            <span className="min-w-0 break-words">{r.project}{r.chantier && ` · ${r.chantier}`}</span>
          </p>
          <h3 className="mt-1.5 text-[15px] font-medium break-words text-ink">{r.what}</h3>
          <p className="mt-0.5 text-[13px] break-words whitespace-pre-wrap text-soft">{r.result}</p>
          {r.decision && <p className="mt-1 text-[13px] break-words text-ink">Decision expected: {r.decision}</p>}
          <p className="mt-1 text-[13px] break-words text-soft">Delivered by {byWords(r.readyBy)} · {age((Date.now() - r.readyAt) / 1000)}</p>
          <p className="text-[13px] break-words text-soft">Request recorded by {byWords(r.askedBy)}</p>
          {place && 'path' in place && (
            <div className="mt-1 flex flex-wrap items-center gap-2 text-[13px]">
              <code className="min-w-0 break-all">{place.path}</code>
              <Button className={WRAP} onClick={() => void copy(place.path)}>Copy path</Button>
            </div>
          )}
        </div>
        {place && 'href' in place && <a className="inline-flex min-h-11 shrink-0 items-center rounded-md border border-line-strong bg-surface px-3 text-sm font-medium hover:bg-page md:min-h-8" href={place.href}>{place.label}</a>}
      </div>
      <Close r={r} label="Got it" fixture={fixture} />
    </article>
  )
}

/** Nothing when nothing is ready or awaited, but what was not read is said; `fixture` rows stand in for the served ones. */
export function Results({ fixture }: { fixture?: Awaited[] }) {
  const served = useResults()
  const rows = fixture ?? served.rows ?? []
  const note = fixture ? '' : served.note
  if (rows.length === 0 && !note) return null
  const ready = rows.filter((r) => r.state === 'ready')
  const waiting = rows.filter((r) => r.state === 'awaited')
  const now = Date.now()
  return (
    <Card className="overflow-hidden">
      <CardHead title={`Ready for you${rows.length ? ` · ${ready.length}` : ''}`} sub="Announced by whoever delivers it: available to read, neither checked nor approved." />
      <div className="divide-y divide-line border-t border-line">
        {fixture && <p className="px-4 py-2 text-[13px] text-soft"><Badge>Fixture</Badge> The results below are fixtures.</p>}
        {note && <p className="px-4 py-2 text-[13px] break-words">{note}</p>}
        {ready.map((r) => <Ready key={JSON.stringify([r.project, r.key])} r={r} fixture={!!fixture} />)}
        {waiting.length > 0 && (
          <details className="px-4">
            <summary className="flex min-h-11 cursor-pointer items-center text-[13px] text-soft md:min-h-9">{awaitedLine(rows, now)}</summary>
            <ul className="divide-y divide-line">
              {waiting.map((r) => (
                <li key={JSON.stringify([r.project, r.key])} className="py-2">
                  <p className="text-sm break-words text-ink">{r.what}</p>
                  <p className="text-[13px] break-words text-soft">{r.project} · recorded by {byWords(r.askedBy)} · {age((now - r.askedAt) / 1000)}</p>
                  <Close r={r} label="No longer awaited" fixture={!!fixture} />
                </li>
              ))}
            </ul>
          </details>
        )}
      </div>
    </Card>
  )
}
