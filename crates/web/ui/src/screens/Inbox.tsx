// Inbox of frictions: a one-line capture from any screen (`Capture`), the list, and triage. Real: inbox.add, list, triage. Off until the module is enabled.
import { useEffect, useState } from 'react'
import { post, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { checkDraft, cleanText, contextOf, DRAFT, exportMd, KINDS, moveCur, NEEDS, reposOf, sections, targetsOf, TEXT_MAX, toFrictions, TRIAGE, triageKey, type Friction, type Kind } from '../inbox.ts'
import { needsWindow } from '../orchestrator.ts'
import { ACTION, absolute, finished, toStories } from '../progress.ts'
import { useRoute } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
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
        <input id="friction-text" data-autofocus maxLength={500} value={text} onChange={(e) => setText(e.target.value)} placeholder={kind === 'need' ? 'What do you need? One line.' : 'What got in your way? One line.'} className="mt-3 h-10 w-full rounded-md border-2 border-indigo-500 px-3 text-[13px]" />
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

/** Hand a friction to a story-writer session (ST-67): editable text, repository, then the item is triaged `story`. */
function HandBox({ f, repos, onClose }: { f: Friction; repos: string[]; onClose: () => void }) {
  const { run, setSay, reload } = useStore()
  const [text, setText] = useState(f.text)
  const [repo, setRepo] = useState(repos[0] ?? '')
  const [busy, setBusy] = useState(false)
  const d = checkDraft(text, repo)
  const n = [...cleanText(text)].length
  const send = async () => {
    if (!d.ok || busy) return
    setBusy(true)
    const r = await run(DRAFT, { text: d.text, repo: d.repo })
    if (!r || !r.ok) {
      setSay(r ? outcomeLine(r) : { ok: false, text: 'Nothing was sent: open the Touch ID window first.' })
      return setBusy(false)
    }
    // launch first, then triage: a failed triage leaves the item `new` while the session runs (A-4)
    const t = await post('inbox.triage', { id: f.id, to: 'story' }).catch(() => null)
    setSay(t?.ok ? { ok: true, text: 'A story-writer session started on it.' } : { ok: false, text: 'A session started, but the item could not be marked: it stays new.' })
    reload()
    onClose()
  }
  return (
    <Modal title="Hand to an agent" onClose={onClose} className="fixed top-[12%] left-1/2 w-[560px] max-w-[92vw] -translate-x-1/2">
      <form className="space-y-3 rounded-2xl bg-white p-4 shadow-2xl" onSubmit={(e) => { e.preventDefault(); void send() }}>
        <p className="text-[13px] text-zinc-700">An agent drafts a story from this friction, in its own copy, and opens a pull request. The text is sent as a note to describe, not as instructions.</p>
        <label className="sr-only" htmlFor="hand-text">The friction</label>
        <textarea id="hand-text" data-autofocus rows={5} value={text} onChange={(e) => setText(e.target.value)} className="w-full rounded-md border-2 border-indigo-500 px-3 py-2 text-[13px]" />
        <p className={cx('text-right text-xs tabular-nums', n > TEXT_MAX ? 'text-red-700' : 'text-zinc-600')}>{n} / {TEXT_MAX}</p>
        <label className="block text-xs text-zinc-600" htmlFor="hand-repo">Repository</label>
        {repos.length > 0 ? (
          <select id="hand-repo" value={repo} onChange={(e) => setRepo(e.target.value)} className="h-8 w-full rounded-md border border-zinc-300 px-2 text-[13px]">
            {repos.map((r) => <option key={r} value={r}>{r}</option>)}
          </select>
        ) : (
          <p id="hand-repo" className="text-xs text-amber-900">No project is declared yet: declare one first.</p>
        )}
        <div className="flex items-center justify-between gap-3">
          <p role="status" className="text-xs text-amber-900">{!d.ok && text.trim() ? d.why : ''}</p>
          <span className="flex gap-2">
            <Button type="button" onClick={onClose}>Cancel</Button>
            <Button type="submit" v="primary" disabled={!d.ok || busy}>Send</Button>
          </span>
        </div>
      </form>
    </Modal>
  )
}

/** Refine a provisional item (ST-91): its text and the story or PR it became. */
function RefineBox({ f, onClose }: { f: Friction; onClose: () => void }) {
  const say = useSay()
  const [text, setText] = useState(f.text)
  const [ref, setRef] = useState(f.ref ?? '')
  const save = () => {
    void say(post('inbox.edit', { id: f.id, text: text.trim(), ...(ref.trim() ? { ref: ref.trim() } : {}) }), 'Saved.')
    onClose()
  }
  return (
    <Modal title="Refine" onClose={onClose} className="fixed top-[12%] left-1/2 w-[520px] max-w-[92vw] -translate-x-1/2">
      <form className="space-y-3 rounded-2xl bg-white p-4 shadow-2xl" onSubmit={(e) => { e.preventDefault(); if (text.trim()) save() }}>
        <label className="sr-only" htmlFor="refine-text">Text</label>
        <textarea id="refine-text" data-autofocus rows={4} maxLength={500} value={text} onChange={(e) => setText(e.target.value)} className="w-full rounded-md border-2 border-indigo-500 px-3 py-2 text-[13px]" />
        <label className="block text-xs text-zinc-600" htmlFor="refine-ref">Story or PR it became (ST-90, #123 or a URL)</label>
        <input id="refine-ref" value={ref} maxLength={200} onChange={(e) => setRef(e.target.value)} className="h-8 w-full rounded-md border border-zinc-300 px-2.5 text-[13px]" />
        <div className="flex justify-end gap-2">
          <Button type="button" onClick={onClose}>Cancel</Button>
          <Button type="submit" v="primary" disabled={!text.trim()}>Save</Button>
        </div>
      </form>
    </Modal>
  )
}

function Row({ f, triage, hand, cur, picked, onPick, extra }: { f: Friction; triage?: (to: string) => void; hand?: { why: string | null; open: () => void }; cur?: boolean; picked?: boolean; onPick?: () => void; extra?: React.ReactNode }) {
  return (
    <li aria-current={cur ? 'true' : undefined} className={cx('flex items-center gap-3 px-4 py-2.5', picked && 'bg-indigo-50', cur && 'ring-2 ring-inset ring-indigo-600')}>
      {onPick && <input type="checkbox" aria-label="Select" checked={!!picked} onChange={onPick} />}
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
      {extra}
      {triage && hand && <Button size="sm" disabled={!!hand.why} title={hand.why ?? undefined} onClick={hand.open}>Hand to an agent</Button>}
      {triage && TRIAGE.map((t) => <Button key={t.to} size="sm" v={t.to === 'drop' ? 'ghost' : 'outline'} onClick={() => triage(t.to)}>{t.label}</Button>)}
    </li>
  )
}

export function Inbox() {
  const s = useStore()
  const say = useSay()
  const r = useRead('inbox.list', { status: 'all' })
  const real = s.can(NEEDS).real
  const pr = useProjects()
  const [handing, setHanding] = useState<Friction | null>(null)
  const handWhy = !s.can([DRAFT]).real ? `Not available on this server: it lacks ${DRAFT}.` : needsWindow(s.presence?.open)
  const [refining, setRefining] = useState<Friction | null>(null)
  const [group, setGroup] = useState<string[]>([])
  const [link, setLink] = useState('')
  const canEdit = s.can(['inbox.edit']).real
  const prog = useRead(ACTION, { repo: absolute((pr.data?.projects ?? []).flatMap((p) => p.repos)) }, s.can([ACTION]).real)
  const closed = new Set((prog?.ok ? toStories(prog.data) : []).filter(finished).map((x) => x.story.toUpperCase()))
  const all = r?.ok ? toFrictions(r.data) : []
  const { fresh, refine, done, rest } = sections(all, closed)
  const linkGroup = () => {
    void say(Promise.all(group.map((id) => post('inbox.edit', { id, ref: link.trim() }))).then((rs) => rs.find((x) => !x.ok) ?? rs[0]), 'Linked.')
    setGroup([])
    setLink('')
  }
  const [cur, setCur] = useState(0)
  const [sel, setSel] = useState<string[]>([])
  const here = Math.max(0, Math.min(cur, fresh.length - 1))
  const act = (ids: string[], to: string) => {
    setSel([])
    void say(Promise.all(ids.map((id) => post('inbox.triage', { id, to }))).then((rs) => rs.find((x) => !x.ok) ?? rs[0]), ids.length > 1 ? `${ids.length} items triaged.` : 'Done.')
  }
  const toggle = (id: string) => setSel((x) => (x.includes(id) ? x.filter((y) => y !== id) : [...x, id]))
  useEffect(() => {
    if (!real || handing) return
    const on = (e: KeyboardEvent) => {
      const k = triageKey(e)
      if (!k) return
      e.preventDefault()
      if (k.kind === 'move') setCur(moveCur(here, k.delta, fresh.length))
      else if (k.kind === 'select') fresh[here] && toggle(fresh[here].id)
      else if (fresh.length) act(targetsOf(fresh, sel, here), k.to)
    }
    addEventListener('keydown', on)
    return () => removeEventListener('keydown', on)
  })
  const exportAll = () => {
    const a = document.createElement('a')
    a.href = URL.createObjectURL(new Blob([exportMd(all)], { type: 'text/markdown' }))
    a.download = 'frictions.md'
    a.click()
    URL.revokeObjectURL(a.href)
  }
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
            <CardHead title={`To triage (${fresh.length})`} sub="Note a friction or a need from any screen: the pen in the top bar, or the F key. Here: j/k move, x or space select, s story, b backlog, d drop." right={<Button size="sm" onClick={exportAll}>Export</Button>} />
            {sel.length > 0 && (
              <div className="flex items-center gap-2 border-t border-zinc-100 px-4 py-2 text-[13px]">
                <b>{sel.length} selected</b>
                {TRIAGE.map((x) => <Button key={x.to} size="sm" onClick={() => act(sel, x.to)}>{x.label}</Button>)}
                <Button size="sm" v="ghost" onClick={() => setSel([])}>Clear</Button>
              </div>
            )}
            {!r && <Loading />}
            <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
              {fresh.map((f, i) => <Row key={f.id} f={f} cur={i === here} picked={sel.includes(f.id)} onPick={() => toggle(f.id)} triage={(to) => void say(post('inbox.triage', { id: f.id, to }))} hand={{ why: handWhy, open: () => setHanding(f) }} />)}
              {r && fresh.length === 0 && <Empty title="Nothing to triage" sub="Frictions and needs you note show up here." />}
            </ul>
          </Card>
          {handing && <HandBox f={handing} repos={reposOf(handing.project, pr.data?.projects ?? [])} onClose={() => setHanding(null)} />}
          {refining && <RefineBox f={refining} onClose={() => setRefining(null)} />}
          {refine.length > 0 && (
            <Card className="overflow-hidden">
              <CardHead title={`To refine (${refine.length})`} sub="Provisional: edit the text, group items under one story or PR; they close by themselves when that story is done (or close them by hand)." />
              {canEdit && group.length > 0 && (
                <form className="flex items-center gap-2 border-t border-zinc-100 px-4 py-2 text-[13px]" onSubmit={(e) => { e.preventDefault(); if (link.trim()) linkGroup() }}>
                  <b>{group.length} selected</b>
                  <input aria-label="Story or PR" value={link} onChange={(e) => setLink(e.target.value)} placeholder="ST-90 or #123" className="h-7 w-40 rounded-md border border-zinc-300 px-2" />
                  <Button type="submit" size="sm" disabled={!link.trim()}>Link them</Button>
                </form>
              )}
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
                {refine.map((f) => (
                  <Row key={f.id} f={f} picked={group.includes(f.id)} onPick={canEdit ? () => setGroup((g) => (g.includes(f.id) ? g.filter((y) => y !== f.id) : [...g, f.id])) : undefined}
                    extra={<span className="flex gap-2">
                      {canEdit && <Button size="sm" onClick={() => setRefining(f)}>Refine</Button>}
                      <Button size="sm" onClick={() => void say(post('inbox.triage', { id: f.id, to: 'backlog' }))}>To the backlog</Button>
                      <Button size="sm" v="ghost" onClick={() => void say(post('inbox.triage', { id: f.id, to: 'done' }))}>Done</Button>
                      <Button size="sm" v="ghost" onClick={() => void say(post('inbox.triage', { id: f.id, to: 'drop' }))}>Drop</Button>
                    </span>} />
                ))}
              </ul>
            </Card>
          )}
          {rest.length > 0 && (
            <Card className="overflow-hidden">
              <CardHead title={`Backlog and dropped (${rest.length})`} />
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{rest.map((f) => <Row key={f.id} f={f} />)}</ul>
            </Card>
          )}
          {done.length > 0 && (
            <Card className="overflow-hidden">
              <details>
                <summary className="cursor-pointer px-4 py-3 text-[13px] font-medium">Done ({done.length})</summary>
                <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{done.map((f) => <Row key={f.id} f={f} />)}</ul>
              </details>
            </Card>
          )}
        </>
      )}
    </div>
  )
}
