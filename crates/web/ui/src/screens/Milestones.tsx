// Milestones and epics with dates and forecast (restored, ST-173): was the What's left tab of Progress.
import { useRef, useState } from 'react'
import { outcomeLine } from '../card.ts'
import { canReview } from '../progress.ts'
import { href } from '../route.ts'
import { countsLine, dayWords, FORECAST, forecastLine, LEFT, leftByProject, postable, SET, stepsText, toForecast, toLeft, type Forecast, type LeftStory } from '../left.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Card, Empty, Loading, Unoffered } from '../ui.tsx'
import { useStories } from './Story.tsx'

/** ST-86: one story left: what waits for the pilot, steps left, tasks left; finished work is not shown. */
function LeftStoryRow({ s, reviewable }: { s: LeftStory; reviewable: boolean }) {
  return (
    <li className="border-t border-line px-4 py-2.5 text-[13px]">
      <p className="flex items-center gap-2"><a href={href({ page: 'roadmap', g: s.id })} className="font-medium hover:underline">{s.id}</a><span className="truncate">{s.title}</span></p>
      <p className="text-soft"><span className="text-soft">Steps left: </span>{stepsText(s)}</p>
      {s.tasks.length > 0 && <p className="text-soft"><span className="text-soft">Tasks left: </span>{s.tasks.map((t) => (t.note ? `${t.id} ${t.note}` : t.id)).join(', ')}</p>}
      {s.gestures.length > 0 && (
        <p className="mt-1 flex flex-wrap items-center gap-2"><span className="text-soft">Waiting for you:</span>
          {s.gestures.map((g) => {
            const text = g.charAt(0).toUpperCase() + g.slice(1)
            const chip = 'rounded-md bg-attention/10 px-2 py-0.5 font-medium text-attention ring-1 ring-attention/40'
            // The story page can only act on a plan review; any other gesture has no screen here, so no link.
            return reviewable ? <a key={g} href={href({ page: 'roadmap', g: s.id })} className={`${chip} hover:bg-attention/15`}>{text}</a> : <span key={g} title="Nothing to do on this page: it is done in its session" className={chip}>{text}</span>
          })}
        </p>
      )}
    </li>
  )
}

const DATE_WINDOW = 'Open the Touch ID window to set a date.'

/** A day input that posts on blur or Enter, only a full day or empty; typing alone writes nothing. */
function DateInput({ label, value, input }: { label: string; value: string; input: Record<string, string> }) {
  const { presence, run, can, setSay } = useStore()
  const [v, setV] = useState(value)
  const sentDate = useRef<string | null>(null)
  const off = !can([SET]).real || !presence?.open
  const commit = async (leaving = false) => {
    if (!postable(v)) return setV(value)
    if (v === value || (leaving && v === sentDate.current)) return // Enter may send the same day again, leaving the field may not
    const before = sentDate.current
    sentDate.current = v
    const r = await run(SET, { ...input, [Object.keys(input)[0] === 'milestone' ? 'target' : 'end']: v })
    if (r) setSay(outcomeLine(r))
    else sentDate.current = before // nothing left
  }
  return <input type="date" aria-label={label} value={v} disabled={off} title={off ? DATE_WINDOW : undefined} onChange={(e) => setV(e.target.value)} onBlur={() => void commit(true)} onKeyDown={(e) => e.key === 'Enter' && void commit()} className="rounded border border-line-strong px-1.5 py-0.5 text-xs" />
}

/** The forecast words under a milestone's target; nothing when the forecast knows nothing of it. */
function ForecastLine({ fc, name }: { fc?: Forecast; name: string }) {
  const m = fc?.milestones.find((x) => x.milestone === name)
  const line = m ? forecastLine(m) : ''
  return line ? <p className="px-4 pb-2 text-xs text-soft">{line}</p> : null
}

/** ST-86 (RG-86-4): what is left by project, milestone, epic and story. */
export function Milestones() {
  const pr = useProjects()
  const { can } = useStore()
  const real = can([LEFT]).real
  const r = useRead(LEFT, {}, real)
  const fr = useRead(FORECAST, {}, can([FORECAST]).real)
  const fc = fr?.ok ? toForecast(fr.data) : undefined
  const stories = useStories((pr.data?.projects ?? []).flatMap((p) => p.repos))
  const reviewable = new Set((stories ?? []).filter(canReview).map((x) => x.story.toLowerCase()))
  if (!real) return <Unoffered what="What is left cannot be read" action={LEFT} />
  if (!r) return <Loading />
  if (!r.ok) return <p role="status" className="text-attention">{r.message}</p>
  const left = toLeft(r.data)
  if (!left.blocks.length) return <Empty title="No epic declared yet" sub="Orchestrating sessions declare them." />
  const groups = leftByProject(left.blocks, pr.data?.projects ?? [])
  return (
    <section aria-label="What's left" className="space-y-4">
      <p className="text-[13px] font-medium text-ink">{countsLine(left.totals)}{groups.length > 1 && ` · ${groups.length} projects`}</p>
      {groups.map((g) => (
        <div key={g.project} className="space-y-2">
          <h2 className="text-sm font-medium text-ink">{g.project} <span className="font-normal text-soft">{countsLine(g.counts)}</span></h2>
          {g.blocks.flatMap((b) => b.milestones).map((m, i) => (
            <Card key={`${m.milestone}-${i}`} className="overflow-hidden">
              <details open={!m.done}>
                <summary className="cursor-pointer px-4 py-2.5 font-medium">{m.milestone} <span className="font-normal text-soft">{m.done ? 'done' : countsLine(m)}</span></summary>
                <p className="flex flex-wrap items-center gap-2 px-4 pb-2 text-xs text-soft">
                  <span>{m.target ? `Target ${dayWords(m.target)}` : 'No target'}</span>
                  <DateInput key={m.target ?? ''} label={`Target of ${m.milestone}`} value={m.target ?? ''} input={{ milestone: m.milestone }} />
                </p>
                <ForecastLine fc={fc} name={m.milestone} />
                {m.done && <p className="px-4 pb-2.5 text-xs text-soft">Nothing left in this milestone.</p>}
                {m.epics.map((e) => (
                  <div key={e.name}>
                    <p className="flex flex-wrap items-center gap-2 bg-page px-4 py-2 text-xs text-soft">
                      <span className="font-medium text-ink">Epic: {e.title}</span>
                      <span>{e.end ? `Ends ${dayWords(e.end)}` : 'No end date'}</span>
                      <DateInput key={e.end ?? ''} label={`End of ${e.title}`} value={e.end ?? ''} input={{ epic: e.name }} />
                      {e.afterTarget && <span className="font-medium text-attention">after the milestone target</span>}
                      {e.overdue && <span className="font-medium text-attention">overdue</span>}
                      {fc?.epics.find((x) => x.name === e.name)?.alert === 'end_late' && <span className="font-medium text-attention">forecast after its end</span>}
                    </p>
                    <ul>{e.stories.map((s) => <LeftStoryRow key={s.id} s={s} reviewable={reviewable.has(s.id.toLowerCase())} />)}</ul>
                  </div>
                ))}
              </details>
            </Card>
          ))}
        </div>
      ))}
      {fc && fc.assumptions.length > 0 && <p className="text-xs text-soft">Forecast {fc.assumptions.join('; ')}.</p>}
      {left.reason && <p role="status" className="text-xs text-attention">Some progress is missing: {left.reason}.</p>}
    </section>
  )
}
