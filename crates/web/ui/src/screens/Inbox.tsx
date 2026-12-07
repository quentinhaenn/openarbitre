// Inbox of frictions: a one-line capture from any screen (`Capture`), the list, and triage. Real: inbox.add, list, triage. Off until the module is enabled.
import { useState } from 'react'
import { post, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { contextOf, KINDS, NEEDS, toFrictions, TRIAGE, type Friction, type Kind } from '../inbox.ts'
import { useRoute } from '../route.ts'
import { useRead, useStore } from '../store.tsx'
import { ago, Badge, Button, Card, CardHead, cx, Empty, Loading, Modal } from '../ui.tsx'

/** Runs a call, shows its outcome line, re-reads the store. */
function useSay() {
  const s = useStore()
  return async (p: Promise<Result>, ok = 'Done.') => {
    try {
      const x = await p
      s.setSay(x.ok ? { ok: true, text: ok } : outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
  }
}

/** The one-line capture, opened from the top bar or the F key on any screen. */
export function Capture({ onClose }: { onClose: () => void }) {
  const route = useRoute()
  const say = useSay()
  const [kind, setKind] = useState<Kind>('friction')
  const [text, setText] = useState('')
  const [shot, setShot] = useState<string | null>(null)
  const where = [String(contextOf(route).screen), route.project, route.g && `request ${route.g}`].filter(Boolean).join(' · ')
  const send = () => {
    const screenshot = shot?.trim()
    void say(post('inbox.add', { text: text.trim(), kind, ...contextOf(route), ...(screenshot ? { screenshot } : {}) }), 'Noted in the inbox.')
    onClose()
  }
  return (
    <Modal title="Note a friction or a need" onClose={onClose} className="fixed top-[12%] left-1/2 w-[520px] max-w-[92vw] -translate-x-1/2">
      <form className="rounded-2xl bg-white p-4 shadow-2xl" onSubmit={(e) => { e.preventDefault(); if (text.trim()) send() }}>
        <div className="flex items-center justify-between gap-3">
          <div role="group" aria-label="Kind" className="flex rounded-lg bg-zinc-100 p-0.5 text-[13px]">
            {KINDS.map((k) => (
              <button key={k} type="button" aria-pressed={kind === k} onClick={() => setKind(k)} className={cx('cursor-pointer rounded-md px-3 py-1 font-medium capitalize', kind === k ? 'bg-white shadow-sm' : 'text-zinc-600')}>{k}</button>
            ))}
          </div>
          <p className="truncate text-xs text-zinc-600" title="Kept with where you are">{where}</p>
        </div>
        <label className="sr-only" htmlFor="friction-text">What got in your way</label>
        <input id="friction-text" autoFocus maxLength={500} value={text} onChange={(e) => setText(e.target.value)} placeholder={kind === 'need' ? 'What do you need? One line.' : 'What got in your way? One line.'} className="mt-3 h-10 w-full rounded-md border-2 border-indigo-500 px-3 text-[13px]" />
        <div className="mt-3 flex items-center justify-between gap-3 text-xs text-zinc-600">
          <label className="flex items-center gap-2">
            <input type="checkbox" checked={shot !== null} onChange={(e) => setShot(e.target.checked ? '' : null)} />
            Attach a screenshot file (stays on this machine)
          </label>
          <span className="flex items-center gap-3">
            Enter to save · Esc to cancel
            <Button type="submit" v="primary" size="sm" disabled={!text.trim()}>Save</Button>
          </span>
        </div>
        {shot !== null && <input aria-label="Screenshot file path" value={shot} onChange={(e) => setShot(e.target.value)} placeholder="/Users/me/Desktop/screenshot.png" className="mt-2 h-8 w-full rounded-md border border-zinc-300 px-2.5 text-[13px]" />}
      </form>
    </Modal>
  )
}

function Row({ f, triage }: { f: Friction; triage?: (to: string) => void }) {
  return (
    <li className="flex items-center gap-3 px-4 py-2.5">
      <div className="min-w-0 flex-1">
        <p className="font-medium">{f.text}</p>
        <p className="flex flex-wrap items-center gap-1.5 text-xs text-zinc-600">
          {ago(f.at)}
          <Badge className={f.kind === 'need' ? 'bg-sky-50 text-sky-800' : undefined}>{f.kind}</Badge>
          {f.screen && <Badge>{f.screen}</Badge>}
          {f.project && <Badge>{f.project}</Badge>}
          {f.ref && <Badge>{f.ref}</Badge>}
          {f.screenshot && <span title="Local file, kept as a path">screenshot: {f.screenshot}</span>}
          {!triage && <Badge className="bg-zinc-200 text-zinc-700">{f.status}</Badge>}
        </p>
      </div>
      {triage && TRIAGE.map((t) => <Button key={t.to} size="sm" v={t.to === 'drop' ? 'ghost' : 'outline'} onClick={() => triage(t.to)}>{t.label}</Button>)}
    </li>
  )
}

export function Inbox() {
  const s = useStore()
  const say = useSay()
  const r = useRead('inbox.list', { status: 'all' })
  const real = s.can(NEEDS).real
  const all = r?.ok ? toFrictions(r.data) : []
  const fresh = all.filter((f) => f.status === 'new')
  const done = all.filter((f) => f.status !== 'new').reverse()
  const canEnable = !real && s.can(['arbitre.module.enable']).real
  return (
    <div className="space-y-5">
      <h1 className="text-2xl font-semibold tracking-tight">Inbox</h1>
      {canEnable && (
        <Card className="flex items-center justify-between gap-4 px-4 py-3">
          <p className="text-[13px] text-zinc-700">The inbox is off. Turn it on to note frictions and needs from any screen and triage them here.</p>
          <Button v="primary" onClick={() => void say(post('arbitre.module.enable', { module: 'inbox' }), 'Inbox enabled.')}>Enable the inbox</Button>
        </Card>
      )}
      {!real && !canEnable && <p role="status" className="text-[13px] text-zinc-600">The inbox needs a server that offers {NEEDS.join(', ')}.</p>}
      {real && (
        <>
          <Card className="overflow-hidden">
            <CardHead title={`To triage (${fresh.length})`} sub="Note a friction or a need from any screen: the pen in the top bar, or the F key." />
            {!r && <Loading />}
            <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
              {fresh.map((f) => <Row key={f.id} f={f} triage={(to) => void say(post('inbox.triage', { id: f.id, to }))} />)}
              {r && fresh.length === 0 && <Empty title="Nothing to triage" sub="Frictions and needs you note show up here." />}
            </ul>
          </Card>
          {done.length > 0 && (
            <Card className="overflow-hidden">
              <CardHead title={`Triaged (${done.length})`} />
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{done.map((f) => <Row key={f.id} f={f} />)}</ul>
            </Card>
          )}
        </>
      )}
    </div>
  )
}
