// Epics tab (restored, ST-173): epics by project with the pilot's Drop.
import { useState } from 'react'
import { outcomeLine } from '../card.ts'
import { byProject, DROP, LIST, toEpics, type Epic } from '../roadmap.ts'
import { useStore, useRead } from '../store.tsx'
import { Badge, Button, Card, CardHead, Empty } from '../ui.tsx'
import { StoryTable } from './Story.tsx'

/** The epics of the server; `null` until the first answer or when the server lacks the action. */
export function useEpics() {
  const { can } = useStore()
  const real = can([LIST]).real
  const r = useRead(LIST, {}, real)
  return real && r?.ok ? toEpics(r.data) : null
}

const DROP_WINDOW = 'Open the Touch ID window to drop an epic.'

/** An epic: milestone, "n of m done", its stories as the usual rows, and the pilot's Drop with a confirmation. */
function EpicCard({ e }: { e: Epic }) {
  const { presence, run, setSay } = useStore()
  const [ask, setAsk] = useState(false)
  const open = !!presence?.open
  const drop = async () => {
    const r = await run(DROP, { epic: e.name })
    setAsk(false)
    if (r) setSay(outcomeLine(r))
  }
  return (
    <Card className="overflow-hidden">
      <CardHead
        title={<span className="flex items-center gap-2">{e.title}<Badge className="bg-zinc-100 text-zinc-800">{e.milestone}</Badge></span>}
        sub={<><span className="tabular-nums">{e.done} of {e.total}</span> stories done</>}
        right={
          ask ? (
            <div className="flex items-center gap-2 text-[13px]">
              <span>Drop {e.name}? Work items and story files stay.</span>
              <Button size="sm" disabled={!open} onClick={() => void drop()}>Drop</Button>
              <Button size="sm" onClick={() => setAsk(false)}>Cancel</Button>
            </div>
          ) : (
            <Button size="sm" disabled={!open} title={open ? undefined : DROP_WINDOW} onClick={() => setAsk(true)}>Drop this epic</Button>
          )
        }
      />
      {e.stories.length ? <StoryTable stories={e.stories.map((s) => s.story)} /> : <Empty title="No story declared" />}
    </Card>
  )
}

/** Journey 9: epics grouped by the project their repository belongs to. */
export function EpicsView({ epics, projects }: { epics: ReturnType<typeof toEpics>; projects: { name: string; repos: string[] }[] }) {
  if (!epics.epics.length && !epics.unreadable.length) return null
  return (
    <section aria-label="Epics" className="space-y-4">
      {byProject(epics.epics, projects).map((g) => (
        <div key={g.project} className="space-y-3">
          <h2 className="text-sm font-semibold text-zinc-900">{g.project}</h2>
          {g.epics.map((e) => <EpicCard key={e.name} e={e} />)}
        </div>
      ))}
      {epics.reason && <p role="status" className="text-xs text-amber-900">Some progress is missing: {epics.reason}.</p>}
      {epics.unreadable.length > 0 && <p role="status" className="text-xs text-amber-900">{epics.unreadable.length} epic(s) cannot be read: {epics.unreadable.map((u) => u.record).join(', ')}.</p>}
    </section>
  )
}
