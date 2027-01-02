// The phase that waits for the pilot: its evidence, then Approve or Request changes (.ctdd/stories/ST-239/01_story.md).
import { AlertTriangle, Check, ClipboardCheck } from 'lucide-react'
import { memo, useEffect, useId, useMemo, useRef, useState, type Dispatch, type ReactNode, type SetStateAction } from 'react'
import { read, str, strings, type Obj, type Result } from '../api.ts'
import { approveLock, changesInput, checkedLines, citedRules, docKind, fileInput, hunks, lineDiff, stillShown, toChanges, type Change, type Line, type Part, type Waiting } from '../approval.ts'
import { clearIf } from '../card.ts'
import { mdBlocks } from '../markdown.ts'
import { pausedLine, sendVerb, type Sent, type Verb } from '../pilotWrites.ts'
import { docHeading, DOCUMENTS, NOTE_MAX, NOTHING_SENT, noteTarget, stepWord, storyInput, toDocs, refusalLine, type Story } from '../progress.ts'
import { href } from '../route.ts'
import { useStore } from '../store.tsx'
import { Button, Card, cx } from '../ui.tsx'
import { useOrchestrators } from './Orchestrator.tsx'

/** A phase document as React text blocks (ST-173, R-UI-8): never HTML. */
export function Markdown({ text }: { text: string }) {
  return (
    <>
      {mdBlocks(text).map((b, i) =>
        b.t === 'h' ? <p key={i} className={cx('font-medium text-ink', b.level === 1 && 'text-sm')}>{b.text}</p>
        : b.t === 'p' ? <p key={i}>{b.text}</p>
        : b.t === 'ul' ? <ul key={i} className="list-disc pl-5">{b.items.map((x, j) => <li key={j}>{x}</li>)}</ul>
        : b.t === 'ol' ? <ol key={i} className="list-decimal pl-5">{b.items.map((x, j) => <li key={j}>{x}</li>)}</ol>
        : <pre key={i} className="overflow-auto whitespace-pre-wrap rounded bg-page p-2 font-mono">{b.text}</pre>,
      )}
    </>
  )
}

/** Sends a served gesture from this page, the window opening at the click; the result is said and returned. */
export function useSend() {
  const st = useStore()
  return async (v: Verb, project: string, o: { note?: string; extra?: Obj } = {}): Promise<Sent> => {
    const out = await sendVerb((name, input) => st.runInWindow(name, input, `Open the Touch ID window to ${v.label.toLowerCase()}: ${String(v.input.chantier)}.`), [v], v.action, { project, page: true, ...o })
    if (out.text !== NOTHING_SENT) st.setSay(out)
    st.reload()
    return out
  }
}

const PLAN_ROWS = [['Effort', 'effort'], ['Delivery', 'delivery'], ['Watch out', 'watch']] as const
const CYCLE_WORDS: Record<string, string> = { full: 'Full', light: 'Light' }
const REASON_WORDS = new Map([
  ['size_l', 'the size is L'],
  ['no_file', 'the plan names no file'],
  ['zone_not_on_base', 'a file has no zone on the base'],
  ['zone_full', 'a file is in the Full zone'],
  ['full_path', 'a file is on the Full-paths list'],
  ['frozen_contract', 'a file is part of the frozen contract'],
])
const LIST_REFUSALS = new Map([
  ['invalid_rev', 'one of the two commits is not in the repository'],
  ['list_too_large', 'too many files changed to list them all'],
  ['not_text', 'a changed path cannot be written as text'],
])
/** Refusals that name a file as not shown and lock nothing. */
const UNSHOWN = new Map([['not_text', 'it is not text'], ['too_large', 'it is too large']])
/** Why nothing can be decided on a work item whose project is not known (R-7). */
const NAMELESS = 'its repository belongs to no project. Add it to one in Projects, then decide here.'
const SUMMARY = 'cursor-pointer px-3 py-2 text-sm font-medium'

/** `gaps`: the unchanged lines left out before each hunk, then after the last. */
type File = { path: string; title: string; note: string; hunks: Line[][]; gaps: number[]; tagged: boolean }
/** The sides a change is read at: old, then new. */
const sidesOf = (c: Change, base: string, head: string) => [c.kind === 'added' ? null : { rev: base, path: c.old_path ?? c.path }, c.kind === 'deleted' ? null : { rev: head, path: c.path }]

/** One changed file from its reads; a string is why it locks. */
function fileOf(c: Change, reads: (Result | null)[]): File | string {
  const title = `${c.path} (${c.kind}${c.old_path ? ` from ${c.old_path}` : ''})`
  const mode = c.mode_changed ? 'It became executable, or stopped being so.' : ''
  const file = (note: string, lines: Line[][] = [], gaps: number[] = [], tagged = false): File => ({ path: c.path, title, note: [mode, note].filter(Boolean).join(' '), hunks: lines, gaps, tagged })
  const unshown = (why: string) => file(`Not shown here: ${why}.`)
  if (!c.file) return unshown('it is a link or a submodule')
  for (const r of reads) {
    if (!r) continue
    if (!r.ok) return UNSHOWN.has(r.id) ? unshown(UNSHOWN.get(r.id)!) : `${c.path} cannot be read: ${r.message || r.id}`
    if (str(r.data, 'kind') !== 'text') return unshown(str(r.data, 'kind') === 'image' ? 'it is an image' : 'it is not text')
  }
  const [before, after] = reads.map((r) => (r?.ok ? (str(r.data, 'text') ?? '') : ''))
  const all = lineDiff(before, after)
  const h = hunks(all, 3)
  let end = 0
  const gaps = h.map((x) => {
    const from = all.indexOf(x[0])
    const gap = from - end
    end = from + x.length
    return gap
  })
  gaps.push(all.length - end)
  const both = c.kind === 'modified' || c.kind === 'renamed'
  const note = both && before === after ? (c.kind === 'renamed' && !mode ? 'The content is the same: it was only renamed.' : mode ? 'The content is the same.' : 'The content is the same: the file mode changed.')
    : h.length ? '' : before === after ? 'No line differs.' : 'Only the final newline differs.'
  return file(note, h, gaps, /CTDD:/.test(after))
}

/** At most this many reads of the change at once: the page keeps a connection free. */
const AT_ONCE = 4
type Kept = { r: Result | null; gen: number; flying: boolean }

/** Reads of immutable content: each once while mounted, a failed one again on a later store change; `results` follows `inputs`, `null` until read. */
function useFixedReads(action: string, inputs: Obj[], enabled: boolean) {
  const { gen } = useStore()
  const kept = useRef(new Map<string, Kept>())
  const flying = useRef(0)
  const [answers, setAnswers] = useState(0)
  const keys = enabled ? inputs.map((i) => JSON.stringify(i)) : []
  useEffect(() => {
    for (const key of keys) {
      if (flying.current >= AT_ONCE) return
      const had = kept.current.get(key)
      // a file that is not text or too large stays so
      if (had && (had.flying || !had.r || had.r.ok || UNSHOWN.has(had.r.id) || had.gen >= gen)) continue
      kept.current.set(key, { r: had?.r ?? null, gen, flying: true })
      flying.current++
      void read(action, JSON.parse(key) as Obj)
        .catch((): Result => ({ ok: false, id: 'unreachable', message: 'the server cannot be reached.' }))
        .then((r) => {
          kept.current.set(key, { r, gen, flying: false })
          flying.current--
          setAnswers((n) => n + 1)
        })
    }
  })
  return { results: keys.map((k) => kept.current.get(k)?.r ?? null), answers }
}

type Compared = { files?: File[]; why: string; off?: boolean; done?: number; total?: number }

/** What changed between the two commits of a hand-over: the files once all read, else why not yet or why never. */
function useChange(s: Story, w: Waiting): Compared | null {
  const { can } = useStore()
  const reading = can(['repo.files', 'repo.file'])
  const wanted = !docKind(w.phase) || (!!w.head && w.head !== w.base)
  const enabled = wanted && reading.real && !!w.head && !!w.base && w.head !== w.base
  const listed = useFixedReads('repo.files', [changesInput(s.repo, w.base, w.head)], enabled).results[0]
  const changes = useMemo(() => (listed?.ok ? toChanges(listed.data, w.base, w.head) : null), [listed, w.base, w.head])
  const inputs = useMemo(() => (changes ?? []).filter((c) => c.file).flatMap((c) => sidesOf(c, w.base, w.head).flatMap((x) => (x ? [fileInput(s.repo, x.rev, x.path)] : []))), [changes])
  const { results, answers } = useFixedReads('repo.file', inputs, enabled)
  const done = results.filter(Boolean).length
  const compared = useMemo(() => {
    if (!changes || done < inputs.length) return null
    let at = 0
    const all = changes.map((c) => fileOf(c, c.file ? sidesOf(c, w.base, w.head).map((x) => (x ? results[at++] : null)) : []))
    const why = all.find((f) => typeof f === 'string')
    const files = all.filter((f) => typeof f !== 'string')
    if (w.phase === 'skeleton') files.sort((a, b) => Number(b.tagged) - Number(a.tagged))
    return { why, files }
  }, [changes, done === inputs.length, answers])
  if (!wanted) return null
  if (!w.head) return { why: 'this hand-over names no commit' }
  if (!w.base) return { why: 'no earlier commit is known to compare with' }
  if (w.head === w.base) return { files: NO_FILES, why: '' }
  if (!reading.real) return reading.moduleOff ? { why: 'the module that reads repositories is off', off: true } : { why: 'this server does not offer reading repositories' }
  if (listed && !listed.ok) return { why: LIST_REFUSALS.get(listed.id) ?? (listed.message || listed.id) }
  if (listed && !changes) return { why: 'the list of changes could not be read' }
  if (!compared) return { why: '', done, total: inputs.length }
  return compared.why ? { why: compared.why } : { files: compared.files, why: '' }
}
const NO_FILES: File[] = []

const leftOut = (n: number) => n > 0 && <p className="text-soft">{n} unchanged {n === 1 ? 'line' : 'lines'} not shown</p>

const Diff = ({ lines }: { lines: Line[] }) => (
  <pre className="overflow-auto rounded bg-page p-2 font-mono">
    {lines.map((l, i) => (
      <span key={i} className={cx('block', l.t === '+' && 'bg-success/10', l.t === '-' && 'bg-error/10')}>
        <span className="inline-block w-9 text-right text-soft">{l.a}</span>
        <span className="mr-2 inline-block w-9 text-right text-soft">{l.b}</span>
        {l.t} {l.text}
      </span>
    ))}
  </pre>
)

/** The files of a change; memoised so that typing the note does not render them again. */
const Files = memo(({ files, since }: { files: File[]; since: string }) =>
  files.length === 0 ? <p>No file differs {since}.</p> : files.map((f) => (
    <div key={f.path} className="space-y-1">
      <p className="font-medium break-all text-ink">{f.title}</p>
      {f.note && <p className="text-soft">{f.note}</p>}
      {f.hunks.map((h, i) => (
        <div key={i} className="space-y-1">
          {leftOut(f.gaps[i])}
          <Diff lines={h} />
        </div>
      ))}
      {f.hunks.length > 0 && leftOut(f.gaps[f.hunks.length])}
    </div>
  )))

type Props = {
  s: Story
  w: Waiting
  /** The answer of `agents.story.documents`, `null` while read; `false` when the server does not offer it. */
  docs: Result | null | false
  proposal: Obj
  /** A skeleton was validated: its red tests are sealed. */
  sealed: boolean
}

/** One hand-over: keyed by its identity, so that a new one is folded again. */
function Evidence({ s, w, docs, proposal, sealed, busy, setBusy, setSaid }: Props & { busy: boolean; setBusy: (b: boolean) => void; setSaid: (x: Sent | null) => void }) {
  const st = useStore()
  const send = useSend()
  const kind = docKind(w.phase)
  const change = useChange(s, w)
  // per part, the content it was opened with: another content folds it again
  const [seen, setSeen] = useState<Record<string, string>>({})
  const whyId = useId()
  const [cycle, setCycle] = useState('')
  const [size, setSize] = useState('')
  const [switching, setSwitching] = useState(false)
  const root = useRef<HTMLDivElement>(null)
  const texts = docs && docs.ok ? toDocs(docs.data) : null
  const doc = kind ? texts?.find((d) => d.name === kind) : undefined
  const why = !kind ? ''
    : docs === false ? 'the documents cannot be read here'
    : docs && !docs.ok ? `the document cannot be read: ${docs.message || docs.id}`
    : docs && !doc?.text.trim() ? 'no document was handed over for this phase'
    : ''
  /** What each part shows now; absent until it can be opened. */
  const content: Record<string, string | undefined> = { ...(kind && { [kind]: why ? undefined : doc?.text }), change: change?.files && `${w.base} ${w.head}` }
  const part = (name: string, title: string, locked: string): Part & { name: string } => ({ name, title, why: locked, state: locked ? 'missing' : content[name] === undefined ? 'reading' : seen[name] === content[name] ? 'shown' : 'folded' })
  const parts = [
    ...(kind ? [part(kind, { sheet: 'the sheet', da: "the devil's advocate", review: 'the review' }[kind], why)] : []),
    ...(change ? [part('change', 'the change', change.why)] : []),
  ]
  const next = parts.find((p) => p.state === 'folded')
  const lock = (w.project ? null : `Approve is locked: ${NAMELESS}`) ?? approveLock(parts) ?? (w.phase === 'sheet' && !cycle ? 'Approve waits: choose the Full or the Light cycle.' : null)
  const since = w.approved ? 'since the last commit you approved' : 'since the work started'
  const paused = pausedLine(st.conn)
  const planned = s.tasks.filter((t) => t.status !== 'abandoned')
  const proposed = str(proposal, 'cycle') ?? ''
  const reasons = strings(proposal, 'reasons').map((r) => REASON_WORDS.get(r) ?? r)

  const unfold = (name: string) => {
    const d = root.current?.querySelector<HTMLDetailsElement>(`details[data-part="${name}"]`)
    if (!d) return
    d.open = true
    d.querySelector('summary')?.focus()
  }
  const offered = !!change?.off
  const switchable = st.can(['anvil.module.switch']).real
  // ST-239 R-11: this click is the only thing that switches the module
  const turnOn = async () => {
    setSwitching(true)
    setSaid(null)
    try {
      const r = await st.switchModule('repo', true)
      if (r && !r.ok) setSaid({ ok: false, text: refusalLine(r) })
    } finally {
      setSwitching(false)
    }
  }
  const approve = async () => {
    setBusy(true)
    setSaid(null)
    try {
      if (kind) {
        const now = await read(DOCUMENTS, storyInput(s.story, w.project)).catch((): Result => ({ ok: false, id: 'unreachable', message: 'the server cannot be reached.' }))
        const moved = stillShown(kind, doc!.text, now)
        if (moved) {
          st.reload() // the new text folds by itself
          return setSaid({ ok: false, text: `Nothing was sent: ${moved.replace(/\.$/, '')}.` })
        }
      }
      setSaid(await send(w.approve!, w.project, w.phase === 'sheet' ? { extra: { cycle, ...(size && { size }) } } : {}))
    } finally {
      setBusy(false)
    }
  }
  const evidence = (name: string, summary: string, body: ReactNode) => (
    <details key={`${name} ${content[name]}`} data-part={name} className="rounded-md border border-line" onToggle={(e) => { if (e.currentTarget.open) setSeen((o) => ({ ...o, [name]: content[name]! })) }}>
      <summary className={SUMMARY}>{summary}</summary>
      <div className="max-h-[32rem] space-y-2 overflow-auto border-t border-line px-3 py-2 text-xs">{body}</div>
    </details>
  )

  return (
    <div ref={root} className="space-y-3">
      {w.phase === 'sheet' && (
        <dl className="grid grid-cols-[80px_1fr] gap-y-1 text-sm">
          <dt className="text-soft">Tasks</dt>
          <dd>{planned.length}</dd>
          {PLAN_ROWS.map(([label, key]) => (
            <div key={key} className="contents">
              <dt className="text-soft">{label}</dt>
              <dd className={key === 'watch' ? 'text-attention' : ''}>{s.plan[key] || 'not stated in the plan'}</dd>
            </div>
          ))}
        </dl>
      )}
      {w.phase === 'code' && <p className="text-sm">{planned.filter((t) => t.status === 'done').length} of {planned.length} tasks done</p>}
      {!kind && texts && (
        <ul className="list-disc pl-5 text-sm">
          {checkedLines({ chantier: w.chantier, phase: w.phase, head: w.head, sealed, cited: citedRules(texts.find((d) => d.name === 'sheet')?.text ?? '').length }).map((x) => <li key={x}>{x}</li>)}
        </ul>
      )}
      {doc && !why && evidence(kind!, docHeading(doc), <Markdown text={doc.text} />)}
      {change?.files && evidence('change', `Change ${since}: ${change.files.length} ${change.files.length === 1 ? 'file' : 'files'}, ${w.base.slice(0, 7)} to ${w.head.slice(0, 7)}`, <Files files={change.files} since={since} />)}
      {offered && !switchable && <a className="text-sm text-action underline" href={href({ page: 'settings', m: 'repo' })}>Turn it on in Settings</a>}
      {w.phase === 'sheet' && (
        <div className="space-y-1 text-sm">
          {proposed && <p>Anvil proposes {CYCLE_WORDS[proposed] ?? proposed}{reasons.length > 0 && `: ${reasons.join(', ')}`}.</p>}
          <div className="flex flex-wrap gap-4">
            <label className="flex items-center gap-2">Cycle
              <select aria-label="Cycle" value={cycle} onChange={(e) => setCycle(e.target.value)} className="rounded-md border border-line-strong bg-surface px-2 py-1">
                <option value="">Choose</option>
                <option value="full">Full</option>
                <option value="light">Light</option>
              </select>
            </label>
            <label className="flex items-center gap-2">Size
              <select aria-label="Size" value={size} onChange={(e) => setSize(e.target.value)} className="rounded-md border border-line-strong bg-surface px-2 py-1">
                <option value="">Not said</option>
                <option value="S">S</option>
                <option value="M">M</option>
                <option value="L">L</option>
              </select>
            </label>
          </div>
          {cycle === 'light' && proposed === 'full' && <p className="text-attention">You choose Light against the proposal: no devil's advocate and no test scaffold, so no sealed red tests; files of the Full zone only warn at submit.</p>}
        </div>
      )}
      {w.approve && (
        <div className="flex flex-wrap items-center gap-3">
          <Button v="primary" aria-describedby={whyId} disabled={busy || !!paused || !!lock} onClick={() => void approve()}><Check className="size-4" aria-hidden />Approve</Button>
          <p data-why id={whyId} role="status" className="text-sm text-attention">{lock ?? paused}</p>
          {!!change?.total && !change.files && !change.why && <span className="text-sm text-soft">{change.done} of {change.total} reads done</span>}
          {next && <Button onClick={() => unfold(next.name)}>Open {next.title}</Button>}
          {offered && switchable && <Button disabled={switching || !!paused} onClick={() => void turnOn()}>Turn on repository reading</Button>}
        </div>
      )}
    </div>
  )
}

/** The phase that waits; the note stays with the parent, through a new hand-over too. */
export function Approval({ note, setNote, ...p }: Props & { note: string; setNote: Dispatch<SetStateAction<string>> }) {
  const { w } = p
  const st = useStore()
  const send = useSend()
  const [busy, setBusy] = useState(false)
  const [said, setSaid] = useState<Sent | null>(null)
  const hasOrchestrator = !!useOrchestrators().byProject?.has(w.project)
  const paused = pausedLine(st.conn)
  const phase = w.phase === 'sheet' ? 'plan' : stepWord(w.phase)
  const changes = async () => {
    setBusy(true)
    setSaid(null)
    try {
      const out = await send(w.changes!, w.project, { note })
      if (out.ok) setNote(clearIf(note))
      setSaid(out)
    } finally {
      setBusy(false)
    }
  }
  return (
    <Card className="p-4">
      <section data-approval className="space-y-3">
        <h2 className="flex items-center gap-2 font-medium"><ClipboardCheck className="size-4 text-attention" aria-hidden />{phase[0].toUpperCase() + phase.slice(1)} waiting for your review</h2>
        <p className="text-xs text-soft">{[w.project, w.chantier, w.rev !== undefined && `revision ${w.rev}`, w.head && `commit ${w.head.slice(0, 7)}`].filter(Boolean).join(' · ')}</p>
        <p className="text-sm text-soft">Approving lets the orchestrator start the next step right away; it runs no command itself.</p>
        <Evidence key={JSON.stringify([w.project, w.chantier, w.rev, w.digest])} {...p} busy={busy} setBusy={setBusy} setSaid={setSaid} />
        {w.changes && (
          <div className="space-y-1 border-t border-line pt-3">
            <textarea
              aria-label="Note for the session that starts this phase again"
              rows={3}
              maxLength={NOTE_MAX}
              value={note}
              placeholder="Note for the session that starts this phase again (optional)"
              onChange={(e) => setNote(e.target.value)}
              className="w-full rounded-md border border-line-strong px-2.5 py-2 text-sm"
            />
            <p className="text-right text-xs text-soft">{note.length} / {NOTE_MAX}</p>
            <p className="text-xs text-soft">{w.project ? `${noteTarget(w.project, hasOrchestrator)} Sessions of this story can read it.` : `No change can be requested: ${NAMELESS}`}</p>
            <Button disabled={busy || !!paused || !w.project} onClick={() => void changes()}>Request changes</Button>
          </div>
        )}
        {said && <p role="status" className={cx('flex items-center gap-1.5 text-sm break-words', !said.ok && 'text-attention')}>{!said.ok && <AlertTriangle className="size-4 shrink-0" aria-hidden />}{said.text}</p>}
      </section>
    </Card>
  )
}
