// Gantt (ST-86 PR 4): one labelled SVG, its legend and the table that is its keyboard path. Layout: ../gantt.ts.
import { useState } from 'react'
import { buildGantt, type Gantt } from '../gantt.ts'
import { FORECAST, toForecast } from '../left.ts'
import { LIST, toEpics } from '../roadmap.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Card, Empty, Loading } from '../ui.tsx'

const COL = 22
const ROW = 26
const GUTTER = 190
const HEAD = 24

const hueVar = (h: number) => (h < 0 ? 'var(--color-zinc-500)' : `var(--hue-${h})`)
const fillOf = (h: number, shade: number) => `color-mix(in srgb, ${hueVar(h)} ${shade}%, var(--color-white))`

/** Local calendar day as `YYYY-MM-DD`. */
const localDay = (d = new Date()) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`

function Chart({ g }: { g: Gantt }) {
  const x = (col: number) => GUTTER + col * COL
  const rows = g.bands.flatMap((b) => [{ band: b, row: null }, ...b.rows.map((row) => ({ band: b, row }))])
  const top = HEAD + ROW
  const y = (i: number) => top + i * ROW
  const where = new Map<string, { x1: number; x2: number; y: number }>()
  rows.forEach((r, i) => r.row?.bars.forEach((b) => where.set(b.id, { x1: x(b.col), x2: x(b.col + b.span), y: y(i) + ROW / 2 })))
  const height = y(rows.length) + 4
  const summary = `Gantt from ${g.from}, ${g.days} days, ${g.bands.length} project${g.bands.length === 1 ? '' : 's'}, ${g.bands.reduce((n, b) => n + b.rows.length, 0)} epics; the table below has the same data`
  return (
    <div className="overflow-x-auto">
      <svg role="img" aria-label={summary} width={x(g.days) + 8} height={height} className="text-[11px]">
        <defs>
          <pattern id="gantt-hatch" width="6" height="6" patternUnits="userSpaceOnUse"><path d="M0 6 L6 0" stroke="currentColor" strokeWidth="1.5" /></pattern>
          <marker id="gantt-arrow" viewBox="0 0 6 6" refX="5" refY="3" markerWidth="5" markerHeight="5" orient="auto"><path d="M0 0 L6 3 L0 6 z" fill="var(--color-zinc-600)" /></marker>
        </defs>
        {Array.from({ length: g.days }, (_, c) => (
          <text key={c} x={x(c) + COL / 2} y={HEAD - 8} textAnchor="middle" className="fill-zinc-600">{c % 7 === 0 ? c : ''}</text>
        ))}
        <line x1={x(g.todayCol) + COL / 2} x2={x(g.todayCol) + COL / 2} y1={HEAD - 4} y2={height} stroke="var(--color-zinc-900)" strokeDasharray="3 3" />
        <text x={x(g.todayCol) + COL / 2 + 3} y={HEAD + 8} className="fill-zinc-900">today</text>
        {g.diamonds.map((d) => (
          <g key={d.label}>
            <rect x={x(d.col) + COL / 2 - 6} y={HEAD + 7} width="12" height="12" transform={`rotate(45 ${x(d.col) + COL / 2} ${HEAD + 13})`} fill={d.kind === 'target' ? 'none' : 'var(--color-zinc-900)'} stroke="var(--color-zinc-900)" strokeWidth="2" />
            <text x={x(d.col) + COL / 2 + 12} y={HEAD + 17} className="fill-zinc-900">{d.milestone} {d.kind}</text>
          </g>
        ))}
        <text x="0" y={HEAD + 17} className="fill-zinc-700">Milestones</text>
        {rows.map(({ band, row }, i) =>
          row ? (
            <g key={`${band.project}-${row.epic}`}>
              <text x="12" y={y(i) + 17} className="fill-zinc-800">{row.title}</text>
              {row.endCol !== undefined && (
                <g>
                  <line x1={x(row.endCol) + COL} x2={x(row.endCol) + COL} y1={y(i)} y2={y(i) + ROW} stroke="var(--color-zinc-700)" strokeDasharray="2 2" strokeWidth="2" />
                  <text x={x(row.endCol) + COL + 3} y={y(i) + 9} className="fill-zinc-700">end</text>
                </g>
              )}
              {row.bars.map((b) => (
                <g key={b.id}>
                  <rect className={`${b.kind}${b.critical ? ' critical' : ''}`} x={x(b.col)} y={y(i) + 4} width={b.span * COL} height={ROW - 8} rx="3" fill={fillOf(band.hue, row.shade)} stroke={b.critical ? 'var(--color-zinc-950)' : hueVar(band.hue)} strokeWidth={b.critical ? 3 : 1.5}>
                    <title>{b.label}</title>
                  </rect>
                  {b.kind === 'hatched' && <rect x={x(b.col)} y={y(i) + 4} width={b.span * COL} height={ROW - 8} rx="3" fill="url(#gantt-hatch)" style={{ color: hueVar(band.hue) }} opacity="0.55" />}
                  <text x={x(b.col + b.span) + 4} y={y(i) + 17} className="fill-zinc-900">{b.id}{b.critical ? ' critical' : ''}</text>
                </g>
              ))}
            </g>
          ) : (
            <g key={band.project}>
              <rect x="0" y={y(i) + 7} width="12" height="12" fill={hueVar(band.hue)} />
              <text x="18" y={y(i) + 17} className="fill-zinc-900 font-semibold">{band.project}</text>
            </g>
          ),
        )}
        {rows.flatMap(({ row }) => row?.bars ?? []).flatMap((b) => b.after.flatMap((a) => {
          const from = where.get(a)
          const to = where.get(b.id)
          return from && to ? [<line key={`${a}-${b.id}`} x1={from.x2} y1={from.y} x2={to.x1} y2={to.y} stroke="var(--color-zinc-600)" markerEnd="url(#gantt-arrow)" />] : []
        }))}
      </svg>
    </div>
  )
}

function Legend({ g }: { g: Gantt }) {
  return (
    <p className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-zinc-700">
      {g.bands.map((b) => <span key={b.project} className="flex items-center gap-1.5"><span className="size-3" style={{ background: hueVar(b.hue) }} aria-hidden />{b.project}</span>)}
      <span>Solid: done</span><span>Hatched: forecast</span><span>Thick outline and the word "critical": critical path</span><span>Hollow diamond: target, filled: forecast</span>
    </p>
  )
}

function Table({ g }: { g: Gantt }) {
  return (
    <div tabIndex={0} role="region" aria-label="Gantt as a table" className="overflow-x-auto">
      <table className="w-full text-left text-xs">
        <caption className="px-4 py-2 text-left text-zinc-600">The same data as the chart, from {g.from}</caption>
        <thead><tr>{['Project', 'Epic', 'Story', 'State', 'Start', 'Finish', 'Critical', 'Waits for'].map((h) => <th key={h} scope="col" className="px-3 py-1.5 font-medium">{h}</th>)}</tr></thead>
        <tbody>{g.table.map((r, i) => <tr key={i} className="border-t border-zinc-100">{r.map((c, j) => <td key={j} className="px-3 py-1.5">{c}</td>)}</tr>)}</tbody>
      </table>
    </div>
  )
}

/** The Gantt tab: global (meta-Gantt) or one project. */
export function GanttView() {
  const { can } = useStore()
  const pr = useProjects()
  const fr = useRead(FORECAST, {}, can([FORECAST]).real)
  const er = useRead(LIST, {}, can([LIST]).real)
  const [scope, setScope] = useState('')
  if (!can([FORECAST]).real) return <p className="text-zinc-600">This server does not offer {FORECAST}.</p>
  if (!fr || !er) return <Loading />
  if (!fr.ok) return <p role="status" className="text-amber-900">{fr.message}</p>
  const projects = pr.data?.projects ?? []
  const epics = er.ok ? toEpics(er.data).epics : []
  if (!epics.length) return <Empty title="No epic declared yet" sub="Orchestrating sessions declare them." />
  const all = buildGantt(toForecast(fr.data), epics, projects, localDay())
  const g = scope && all.bands.some((b) => b.project === scope) ? buildGantt(toForecast(fr.data), epics, projects, localDay(), scope) : all
  return (
    <section aria-label="Gantt" className="space-y-3">
      <label className="flex items-center gap-2 text-[13px]">Project
        <select value={scope} onChange={(e) => setScope(e.target.value)} className="rounded border border-zinc-300 px-1.5 py-0.5">
          <option value="">All projects</option>
          {all.bands.map((b) => <option key={b.project} value={b.project}>{b.project}</option>)}
        </select>
      </label>
      <Card className="p-3"><Chart g={g} /></Card>
      <Legend g={g} />
      <Card className="overflow-hidden"><Table g={g} /></Card>
    </section>
  )
}
