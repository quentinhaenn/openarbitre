import { useEffect, useRef, useState, type ReactNode } from 'react'
import { FIXTURE, type Fixture, type Statement as Stmt } from '../frameFixture.ts'
import { outputInfo, provenanceOf, age, type Layer } from '../frame.ts'
import { Glyph, Hallmark, Moment, Statement } from '../marks.tsx'
import { MOMENTS, type MomentId } from '../motion.ts'
import { registerOf } from '../registers.ts'
import { hashOf, useRoute } from '../route.ts'
import { useAnnounce } from '../shell.tsx'
import { Button } from '../ui.tsx'
import { Frame, useShowInSource } from './Frame.tsx'

const SAID: Partial<Record<MomentId, (f: Fixture) => string>> = {
  'new-ask': (f) => `New ask: ${f.title}`,
  strike: (f) => `Verification finished: ${f.ref} pass`,
  broken: (f) => `Verification finished: ${f.ref} fail`,
}
const SENT = 'Fixture: nothing was sent'

function Say({ s }: { s: Stmt }): ReactNode {
  const show = useShowInSource()
  return <Statement basis={s.basis} by={s.by} onSource={s.range ? () => show(s.range!) : undefined}>{s.text}</Statement>
}

const Gist = ({ f }: { f: Fixture }): ReactNode => (
  <div className="flex flex-col gap-4">
    <h2 tabIndex={-1} className="t-title">Gist</h2>
    <Say s={f.statements[0]} />
    <Say s={f.statements[1]} />
    <Say s={f.unknown} />
    <p>{f.question}</p>
    <section className="flex flex-col gap-2">
      <h3 className="t-title">Revisions</h3>
      <ul className="flex flex-col gap-2">
        {f.history.map((h) => <li key={h.rev} className="flex flex-wrap gap-x-3 py-3"><span>{h.rev}</span><span>{h.note}</span></li>)}
      </ul>
    </section>
  </div>
)

function Behaviour({ f }: { f: Fixture }): ReactNode {
  const m = registerOf('declared')
  return (
    <div className="flex flex-col gap-4">
      <h2 tabIndex={-1} className="t-title">Behaviour</h2>
      <ul className="flex flex-col gap-4">
        {f.rows.map((row) => (
          <li key={row.when} className="flex flex-col gap-1.5">
            <p>{row.when}</p>
            <dl className="flex flex-wrap gap-x-6 gap-y-1 text-[13px]">
              <div className="flex gap-1.5"><dt>now</dt><dd>{row.now}</dd></div>
              <div className="flex gap-1.5"><dt>proposed</dt><dd>{row.proposed}</dd></div>
            </dl>
            <span className="inline-flex items-center gap-1.5 text-[13px]"><Glyph id={m.rune} />{m.word}</span>
          </li>
        ))}
      </ul>
    </div>
  )
}

function Grounds({ f, onRefresh }: { f: Fixture; onRefresh: () => void }): ReactNode {
  return (
    <div className="flex flex-col gap-4">
      <h2 tabIndex={-1} className="t-title">Grounds</h2>
      <section className="flex flex-col gap-2">
        <h3 className="t-title">Contradicts</h3>
        <ul>{f.contradicts.map((c) => <li key={c}>{c}</li>)}</ul>
      </section>
      <section className="flex flex-col gap-2">
        <h3 className="t-title">Supports</h3>
        <ul className="flex flex-col gap-2">{f.hallmarks.map((h) => <li key={h.kind + h.result}><Hallmark kind={h.kind} result={h.result} /></li>)}</ul>
        <Say s={f.statements[2]} />
      </section>
      <section className="flex flex-col gap-2">
        <h3 className="t-title">Outputs</h3>
        <ul className="flex flex-col gap-3">
          {f.outputs.map((o) => {
            const info = outputInfo(o)
            return (
              <li key={o.id} className="flex flex-wrap items-center gap-3">
                <span>{o.label}</span>
                <span>{info.words}</span>
                {info.action && <Button onClick={onRefresh}>{info.action.label}</Button>}
              </li>
            )
          })}
        </ul>
      </section>
      <section className="flex flex-col gap-2">
        <h3 className="t-title">Read in</h3>
        <ul className="flex flex-col gap-2">{f.reads.map((x) => <li key={x} className="py-2">{x}</li>)}</ul>
      </section>
    </div>
  )
}

function Source({ f }: { f: Fixture }): ReactNode {
  const r = useRoute()
  const range = r.at ?? { start: f.source.start, end: f.source.start + f.source.lines.length - 1 }
  const first = useRef<HTMLSpanElement>(null)
  useEffect(() => {
    void first.current?.scrollIntoView({ block: 'nearest' })
  }, [range.start, range.end])
  const seen = f.source.lines.find((l) => l.n >= range.start && l.n <= range.end)
  return (
    <div className="flex flex-col gap-3">
      <h2 tabIndex={-1} className="t-title">Source</h2>
      <p>{f.source.file}</p>
      <div data-scroll className="overflow-x-auto">
        <pre>
          {f.source.lines.map((l) => {
            const hl = l.n >= range.start && l.n <= range.end
            return (
              <span key={l.n} ref={l === seen ? first : undefined} {...(hl && { 'data-hl': '' })} {...(!l.sign && { 'data-context': '' })} className="flex gap-3">
                <span data-gutter className="w-12 shrink-0 text-right">{l.sign ?? ' '} {l.n}</span>
                <code>{l.text}</code>
              </span>
            )
          })}
        </pre>
      </div>
    </div>
  )
}

function Inspect({ f }: { f: Fixture }): ReactNode {
  const p = provenanceOf(f.provenance)
  return (
    <div className="flex flex-col gap-2 text-[13px]">
      <h2 className="t-title">Inspect</h2>
      <p>{p.raisedBy}</p>
      <p>{p.resultFrom}</p>
      <p>{outputInfo(f.outputs[1]).words}</p>
    </div>
  )
}

/** The seven moments, fired by hand; each replays once and leaves its still words (R-43, R-44). */
function Controls({ f }: { f: Fixture }): ReactNode {
  const announce = useAnnounce()
  const [fired, setFired] = useState<Partial<Record<MomentId, number>>>({})
  const fire = (id: MomentId) => {
    setFired((x) => ({ ...x, [id]: (x[id] ?? 0) + 1 }))
    const say = SAID[id]
    if (say) announce(say(f))
  }
  return (
    <div role="group" aria-label="Fixture controls" className="flex flex-col gap-2 px-4 py-3">
      <ul className="flex flex-col gap-2">
        {MOMENTS.map(({ id }) => (
          <li key={id} className="flex flex-wrap items-center gap-3">
            <Button onClick={() => fire(id)}>Simulate: {id}</Button>
            {fired[id] && <Moment key={fired[id]} id={id} data={f.moments[id]} />}
          </li>
        ))}
      </ul>
    </div>
  )
}

/** The scenarios place: a list of invented objects and, for one selected, a frame (R-51). */
export function Scenarios(): ReactNode {
  const r = useRoute()
  const announce = useAnnounce()
  const f = FIXTURE
  const found = r.sel === f.id
  const prev = useRef<string | undefined>(undefined)
  useEffect(() => {
    if (prev.current && !r.sel) document.querySelector<HTMLElement>(`[data-sel="${CSS.escape(prev.current)}"]`)?.focus()
    prev.current = r.sel
  }, [r.sel])
  const body: Record<Layer, ReactNode> = { 1: <Gist f={f} />, 2: <Behaviour f={f} />, 3: <Grounds f={f} onRefresh={() => announce('Fixture: nothing was refreshed')} />, 4: <Source f={f} /> }
  return (
    <div data-has-sel={!!r.sel} className="flex flex-col gap-4">
      <p className="runhead">Fixture</p>
      <h1 className="t-title">Scenarios</h1>
      <p>Fixture data: nothing here is real</p>
      <div className="flex min-w-0 items-start gap-4 max-md:flex-col max-md:items-stretch">
        <nav data-list aria-label="Scenario list" className={r.sel ? 'w-72 shrink-0 max-md:hidden' : 'w-72 shrink-0 max-md:w-auto'}>
          <a data-sel={f.id} href={hashOf({ page: 'scenarios', sel: f.id })} aria-current={r.sel === f.id ? 'true' : undefined} className="flex flex-col gap-1 px-3 py-2">
            <span>{f.title}</span>
            <span className="flex flex-wrap items-center gap-2 text-[13px]">
              <span>{f.kind}</span>
              <code>{f.id}</code>
              <span className="inline-flex items-center gap-1"><Glyph id="open-frame" />{f.status}</span>
              <span>{age(f.ageSecs)}</span>
            </span>
          </a>
        </nav>
        {found ? (
          <Frame
            id={f.id}
            title={f.title}
            fixture
            status={<><Glyph id="open-frame" />{f.status}</>}
            actions={['Accept this decision', 'Refuse this decision', 'Ask for an explanation'].map((t) => <Button key={t} onClick={() => announce(SENT)}>{t}</Button>)}
            layers={body}
            inspect={<Inspect f={f} />}
          />
        ) : r.sel ? (
          <p>This object was not found. <a className="underline" href={hashOf({ page: 'scenarios' })}>Back to the list</a></p>
        ) : (
          <p className="max-md:hidden">Open a scenario to see its frame.</p>
        )}
      </div>
      <Controls f={f} />
    </div>
  )
}
