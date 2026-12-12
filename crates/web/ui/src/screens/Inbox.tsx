// Inbox of frictions: a one-line capture from any screen (`Capture`), the list, triage, and the proposals of the triage agent. Real: inbox.add, list; the gestures (triage, edit, accept, dismiss, delete) are pilot actions. Off until the module is enabled.
import { useEffect, useState } from 'react'
import { list, post, type Obj, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { inboxNew } from '../counters.ts'
import { acceptAllInput, acceptInput, backgroundTasks, captureDefault, checkDraft, cleanText, contextOf, DRAFT, exportMd, inboxStep, inScopeRows, KINDS, type Kind, NEEDS, proposalLine, reposOf, runEach, sections, TEXT_MAX, tickAll, toFrictions, TRIAGE, TRIAGE_AGENT, type Friction } from '../inbox.ts'
import { needsWindow } from '../orchestrator.ts'
import { NO_PROJECT } from '../projects.ts'
import { ACTION, absolute, finished, toStories } from '../progress.ts'
import { toSession } from '../model.ts'
import { useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useLastRead, useProjects, useRead, useStore } from '../store.tsx'
import { ago, Badge, Button, Card, CardHead, cx, Empty, Loading, Modal, MoreMenu } from '../ui.tsx'

/** Runs a call, shows its outcome line, re-reads the store. */
function useSay() {
  const s = useStore()
  return async (p: Promise<Result | null>, ok = 'Done.') => {
    try {
      const x = await p
      s.setSay(!x ? { ok: false, text: 'Nothing was sent: open the Touch ID window first.' } : x.ok ? { ok: true, text: ok } : outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
  }
}

const ENVS = ['employer', 'personal'] as const

/** The one-line capture, opened from the top bar or the F key on any screen. */
export function Capture({ onClose }: { onClose: () => void }) {
  const route = useRoute()
  const say = useSay()
  const [scope] = useScope()
  const projects = useProjects().data?.projects ?? []
  const def = captureDefault(scope, route.project, projects)
  const [env, setEnv] = useState<(typeof ENVS)[number] | null>(def.environment)
  const [project, setProject] = useState(def.project ?? '')
  const [kind, setKind] = useState<Kind>('friction')
  const [text, setText] = useState('')
  const [shot, setShot] = useState<string | null>(null)
  const where = [String(contextOf(route).screen), route.project, route.g && `request ${route.g}`].filter(Boolean).join(' · ')
  const pickEnv = (next: (typeof ENVS)[number]) => {
    const e = env === next ? null : next
    setEnv(e)
    if (!projects.some((p) => p.name === project && (!e || p.environment === e))) setProject('')
  }
  const send = () => {
    const screenshot = shot?.trim()
    void say(post('inbox.add', { text: text.trim(), kind, ...contextOf(route), project: project || undefined, ...(screenshot ? { screenshot } : {}) }), 'Noted in the inbox.')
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
        <div className="mt-2 flex items-center gap-2 text-[13px]">
          <div role="group" aria-label="Environment" className="flex rounded-lg bg-zinc-100 p-0.5">
            {ENVS.map((e) => (
              <button key={e} type="button" aria-pressed={env === e} onClick={() => pickEnv(e)} className={cx('cursor-pointer rounded-md px-3 py-1 font-medium capitalize', env === e ? 'bg-white shadow-sm' : 'text-zinc-600')}>{e}</button>
            ))}
          </div>
          <select aria-label="Project" value={project} onChange={(e) => setProject(e.target.value)} className="h-8 min-w-0 flex-1 rounded-md border border-zinc-300 px-2 text-[13px]">
            <option value="">{NO_PROJECT}</option>
            {projects.filter((p) => !env || p.environment === env).map((p) => <option key={p.name} value={p.name}>{p.name}</option>)}
          </select>
        </div>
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
    const t = await run('inbox.triage', { id: f.id, to: 'story' })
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
  const { run } = useStore()
  const [text, setText] = useState(f.text)
  const [ref, setRef] = useState(f.ref ?? '')
  const save = () => {
    void say(run('inbox.edit', { id: f.id, text: text.trim(), ...(ref.trim() ? { ref: ref.trim() } : {}) }), 'Saved.')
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

/** Rewrite the proposal of an item (ST-94): target, text and group, through `inbox.propose`. */
function ProposeBox({ f, onClose }: { f: Friction; onClose: () => void }) {
  const say = useSay()
  const [to, setTo] = useState(f.proposal?.to ?? 'backlog')
  const [text, setText] = useState(f.proposal?.text ?? f.text)
  const [ref, setRef] = useState(f.proposal?.ref ?? '')
  const save = () => {
    void say(post('inbox.propose', { id: f.id, to, text: text.trim(), ...(ref.trim() ? { ref: ref.trim() } : {}) }), 'Proposal saved.')
    onClose()
  }
  return (
    <Modal title="Edit the proposal" onClose={onClose} className="fixed top-[12%] left-1/2 w-[520px] max-w-[92vw] -translate-x-1/2">
      <form className="space-y-3 rounded-2xl bg-white p-4 shadow-2xl" onSubmit={(e) => { e.preventDefault(); if (text.trim()) save() }}>
        <label className="block text-xs text-zinc-600" htmlFor="propose-to">Target</label>
        <select id="propose-to" value={to} onChange={(e) => setTo(e.target.value)} className="h-8 w-full rounded-md border border-zinc-300 px-2 text-[13px]">
          {TRIAGE.map((x) => <option key={x.to} value={x.to}>{x.label}</option>)}
        </select>
        <label className="sr-only" htmlFor="propose-text">Text</label>
        <textarea id="propose-text" data-autofocus rows={4} maxLength={500} value={text} onChange={(e) => setText(e.target.value)} className="w-full rounded-md border-2 border-indigo-500 px-3 py-2 text-[13px]" />
        <label className="block text-xs text-zinc-600" htmlFor="propose-ref">Group (same label for duplicates)</label>
        <input id="propose-ref" value={ref} maxLength={200} onChange={(e) => setRef(e.target.value)} className="h-8 w-full rounded-md border border-zinc-300 px-2.5 text-[13px]" />
        <div className="flex justify-end gap-2">
          <Button type="button" onClick={onClose}>Cancel</Button>
          <Button type="submit" v="primary" disabled={!text.trim()}>Save</Button>
        </div>
      </form>
    </Modal>
  )
}

function Row({ f, triage, hand, why, proposal, cur, picked, onPick, extra }: { f: Friction; triage?: (to: string) => void; hand?: { why: string | null; open: () => void }; why?: string | null; proposal?: { accept: () => void; edit: () => void; dismiss: () => void }; cur?: boolean; picked?: boolean; onPick?: () => void; extra?: React.ReactNode }) {
  const accept = f.proposal ? proposal : undefined
  const items = [
    ...(accept ? [{ label: 'Edit', onClick: accept.edit }, { label: 'Dismiss', onClick: accept.dismiss, disabled: !!why, title: why ?? undefined }] : []),
    ...(triage && hand ? [{ label: 'Hand to an agent', onClick: hand.open, disabled: !!hand.why, title: hand.why ?? undefined }] : []),
    ...(triage ? TRIAGE.filter((t) => accept || t.to !== 'story').map((t) => ({ label: t.label, onClick: () => triage(t.to), disabled: !!why, title: why ?? undefined })) : []),
  ]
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
        {f.proposal && <p className="mt-0.5 text-xs text-indigo-800">{proposalLine(f.proposal)}</p>}
      </div>
      <span className="flex items-center gap-2">
        {accept ? (
          <Button size="sm" v="primary" disabled={!!why} title={why ?? undefined} onClick={accept.accept}>Accept</Button>
        ) : (
          triage && <Button size="sm" disabled={!!why} title={why ?? undefined} onClick={() => triage('story')}>{TRIAGE[0].label}</Button>
        )}
        {extra}
        {items.length > 0 && <MoreMenu label="More actions" items={items} />}
      </span>
    </li>
  )
}

export function Inbox() {
  const s = useStore()
  const say = useSay()
  const r = useLastRead('inbox.list', { status: 'all' })
  const real = s.can(NEEDS).real
  const pr = useProjects()
  const [scope] = useScope()
  const projects = pr.data?.projects ?? []
  const envOf = (p: string) => projects.find((x) => x.name === p)?.environment || undefined
  const sessions = useRead('agents.session.list', {}, s.can(['agents.session.list']).real)
  const background = backgroundTasks(sessions?.ok ? list(sessions.data, 'sessions').flatMap((o) => toSession(o) ?? []) : [])
  const [handing, setHanding] = useState<Friction | null>(null)
  const handWhy = !s.can([DRAFT]).real ? `Not available on this server: it lacks ${DRAFT}.` : needsWindow(s.presence?.open)
  const [refining, setRefining] = useState<Friction | null>(null)
  const [proposing, setProposing] = useState<Friction | null>(null)
  const [group, setGroup] = useState<string[]>([])
  const [link, setLink] = useState('')
  const canEdit = s.can(['inbox.edit']).real
  const win = needsWindow(s.presence?.open)
  const prog = useRead(ACTION, { repo: absolute(projects.flatMap((p) => p.repos)) }, s.can([ACTION]).real)
  const closed = new Set((prog?.ok ? toStories(prog.data) : []).filter(finished).map((x) => x.story.toUpperCase()))
  const every = r?.ok ? toFrictions(r.data) : []
  const { fresh, refine, done, rest } = sections(inScopeRows(every, scope, envOf), closed)
  const linkGroup = () => {
    void say(runEach(s.run, group.map((id) => ({ action: 'inbox.edit', input: { id, ref: link.trim() } }))), 'Linked.')
    setGroup([])
    setLink('')
  }
  const removeGroup = () => {
    void say(s.run('inbox.delete', { ids: group }), `${group.length} item(s) deleted.`)
    setGroup([])
  }
  const [cur, setCur] = useState(0)
  const [sel, setSel] = useState<string[]>([])
  const here = Math.max(0, Math.min(cur, fresh.length - 1))
  const act = (ids: string[], to: string) => {
    setSel([])
    void say(runEach(s.run, ids.map((id) => ({ action: 'inbox.triage', input: { id, to } }))), ids.length > 1 ? `${ids.length} items triaged.` : 'Done.')
  }
  const applyAccept = (body: Obj) => {
    setSel([])
    void say(s.run('inbox.accept', body), 'Proposals applied: text, group and the proposed status are updated.')
  }
  const accept = (ids: string[]) => applyAccept(acceptInput(fresh, ids))
  const dismiss = (ids: string[]) => {
    setSel([])
    void say(s.run('inbox.dismiss', { ids }), 'Proposals dismissed.')
  }
  const proposed = fresh.filter((f) => f.proposal)
  const picked = proposed.filter((f) => sel.includes(f.id)).map((f) => f.id)
  const acceptable = (acceptAllInput(fresh).ids as string[]).length
  const canGesture = s.can(['inbox.accept', 'inbox.dismiss']).real
  const repo = reposOf(undefined, projects)[0]
  const agentWhy = !s.can([TRIAGE_AGENT]).real ? `Not available on this server: it lacks ${TRIAGE_AGENT}.` : win ?? (repo ? null : 'No project is declared yet: declare one first.')
  const startAgent = () => void say(s.run(TRIAGE_AGENT, { repo }), 'A triage agent started: its proposals appear on the rows.')
  const toggle = (id: string) => setSel((x) => (x.includes(id) ? x.filter((y) => y !== id) : [...x, id]))
  useEffect(() => {
    if (!real || handing) return
    const on = (e: KeyboardEvent) => {
      const k = inboxStep(e, fresh, sel, here)
      if (!k) return
      e.preventDefault()
      if (k.kind === 'move') setCur(k.cur)
      else if (k.kind === 'select') toggle(k.id)
      else if (k.kind === 'accept') { if (canGesture) accept(k.ids) }
      else if (k.kind === 'dismiss') { if (canGesture) dismiss(k.ids) }
      else act(k.ids, k.to)
    }
    addEventListener('keydown', on)
    return () => removeEventListener('keydown', on)
  })
  const exportAll = () => {
    const a = document.createElement('a')
    a.href = URL.createObjectURL(new Blob([exportMd(every)], { type: 'text/markdown' }))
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
            <CardHead title={`To triage (${inboxNew(every, scope, envOf)})`} sub="Note a friction or a need from any screen: the pen in the top bar, or the F key. Here: j/k move, a accept, d dismiss or drop, s story, b backlog, x select." right={<span className="flex gap-2"><Button size="sm" disabled={!!agentWhy} title={agentWhy ?? undefined} onClick={startAgent}>Triage with an agent</Button><Button size="sm" onClick={exportAll}>Export</Button></span>} />
            {background.length > 0 && (
              <section aria-label="Background tasks" className="border-t border-zinc-100 px-4 py-2 text-[13px] text-zinc-700">
                <h3 className="text-xs font-medium text-zinc-600">Background tasks</h3>
                <ul>{background.map((t) => <li key={t.id}>{t.line}</li>)}</ul>
              </section>
            )}
            {sel.length > 0 && (
              <div className="flex items-center gap-2 border-t border-zinc-100 px-4 py-2 text-[13px]">
                <b>{sel.length} selected</b>
                {TRIAGE.map((x) => <Button key={x.to} size="sm" disabled={!!win} title={win ?? undefined} onClick={() => act(sel, x.to)}>{x.label}</Button>)}
                {canGesture && picked.length > 0 && <Button size="sm" v="primary" disabled={!!win} title={win ?? undefined} onClick={() => accept(picked)}>Accept ticked</Button>}
                {canGesture && picked.length > 0 && <Button size="sm" disabled={!!win} title={win ?? undefined} onClick={() => dismiss(picked)}>Dismiss ticked</Button>}
                <Button size="sm" v="ghost" onClick={() => setSel([])}>Clear</Button>
              </div>
            )}
            {canGesture && proposed.length > 0 && (
              <div className="flex items-center gap-2 border-t border-zinc-100 px-4 py-2 text-[13px]">
                <b>{proposed.length} proposed</b>
                <Button size="sm" v="primary" disabled={!!win || acceptable === 0} title={win ?? undefined} onClick={() => applyAccept(acceptAllInput(fresh))}>Accept all ({acceptable})</Button>
                {TRIAGE.filter((x) => tickAll(proposed, x.to).length > 0).map((x) => <Button key={x.to} size="sm" onClick={() => setSel(tickAll(proposed, x.to))}>Tick all {x.to} ({tickAll(proposed, x.to).length})</Button>)}
              </div>
            )}
            {!r && <Loading />}
            <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
              {fresh.map((f, i) => <Row key={f.id} f={f} cur={i === here} picked={sel.includes(f.id)} onPick={() => toggle(f.id)} triage={(to) => void say(s.run('inbox.triage', { id: f.id, to }))} why={win} proposal={canGesture ? { accept: () => accept([f.id]), edit: () => setProposing(f), dismiss: () => dismiss([f.id]) } : undefined} hand={{ why: handWhy, open: () => setHanding(f) }} />)}
              {r && fresh.length === 0 && <Empty title="Nothing to triage" sub="Frictions and needs you note show up here." />}
            </ul>
          </Card>
          {handing && <HandBox f={handing} repos={reposOf(handing.project, projects)} onClose={() => setHanding(null)} />}
          {refining && <RefineBox f={refining} onClose={() => setRefining(null)} />}
          {proposing && <ProposeBox f={proposing} onClose={() => setProposing(null)} />}
          {refine.length > 0 && (
            <Card className="overflow-hidden">
              <CardHead title={`To refine (${refine.length})`} sub="Provisional: edit the text, group items under one story or PR; they close by themselves when that story is done (or close them by hand)." />
              {canEdit && group.length > 0 && (
                <form className="flex items-center gap-2 border-t border-zinc-100 px-4 py-2 text-[13px]" onSubmit={(e) => { e.preventDefault(); if (link.trim()) linkGroup() }}>
                  <b>{group.length} selected</b>
                  <input aria-label="Story or PR" value={link} onChange={(e) => setLink(e.target.value)} placeholder="ST-90 or #123" className="h-7 w-40 rounded-md border border-zinc-300 px-2" />
                  <Button type="submit" size="sm" disabled={!link.trim() || !!win} title={win ?? undefined}>Link them</Button>
                  <Button type="button" size="sm" v="ghost" disabled={!!win} title={win ?? undefined} onClick={removeGroup}>Delete ticked</Button>
                </form>
              )}
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
                {refine.map((f) => (
                  <Row key={f.id} f={f} picked={group.includes(f.id)} onPick={canEdit ? () => setGroup((g) => (g.includes(f.id) ? g.filter((y) => y !== f.id) : [...g, f.id])) : undefined}
                    extra={<span className="flex gap-2">
                      {canEdit && <Button size="sm" disabled={!!win} title={win ?? undefined} onClick={() => setRefining(f)}>Refine</Button>}
                      <Button size="sm" disabled={!!win} title={win ?? undefined} onClick={() => void say(s.run('inbox.triage', { id: f.id, to: 'backlog' }))}>To the backlog</Button>
                      <Button size="sm" v="ghost" disabled={!!win} title={win ?? undefined} onClick={() => void say(s.run('inbox.triage', { id: f.id, to: 'done' }))}>Done</Button>
                      <Button size="sm" v="ghost" disabled={!!win} title={win ?? undefined} onClick={() => void say(s.run('inbox.triage', { id: f.id, to: 'drop' }))}>Drop</Button>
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
