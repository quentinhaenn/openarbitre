import { HelpCircle } from 'lucide-react'
import { useEffect, useState } from 'react'
import { pilot, Unreachable, type Obj, type Result } from '../api.ts'
import { sentence } from '../card.ts'
import { answerWait } from '../day.ts'
import { proposal, QUESTION_NEEDS, SIDES_UNKNOWN, sidesOf, toExamples, toQuestions, type Question } from '../questions.ts'
import { useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, Empty, ModuleOff } from '../ui.tsx'

const LIST = 'arbitre.memory.question.list'
const SHOW = 'arbitre.memory.question.show'
const ANSWERED = { accept: 'Accepted.', refuse: 'Refused.', keep_first: 'Kept the first.', keep_second: 'Kept the second.', both: 'Kept both.' }
const ENVIRONMENTS = ['employer', 'personal']

/** "Questions for you": `question.list` is pilot-only, so it is read only while the Touch ID window is open. */
export function Questions() {
  const st = useStore()
  const list = st.can(QUESTION_NEEDS.list)
  const answer = st.can(QUESTION_NEEDS.answer)
  const open = st.presence?.open === true
  const [r, setR] = useState<Result | null>(null)
  useEffect(() => {
    if (!list.real || !open) return
    let alive = true
    pilot(LIST, { input: { all: false } }).then((x) => alive && setR(x)).catch((e) => { if (!(e instanceof Unreachable)) throw e })
    return () => { alive = false }
  }, [list.real, open, st.gen])
  const answerIt = async (q: Question, option: 'accept' | 'refuse' | 'keep_first' | 'keep_second' | 'both') => {
    const x = await st.run('arbitre.memory.answer', { question: q.id, option })
    st.setSay(!x ? { ok: false, text: 'Nothing was sent: the window closed or another action is running.' } : x.ok ? { ok: true, text: ANSWERED[option] } : { ok: false, text: sentence(x.id, x.message) })
  }
  const qs = open && r?.ok ? toQuestions(r.data) : []
  const wait = answerWait(answer.real, open)
  return (
    <Card>
      <CardHead title="Questions for you" sub="The memory asks before it names something new or drops one side of a contradiction." />
      {!list.real && (list.moduleOff ? <ModuleOff module={list.moduleOff} className="px-4 py-3" /> : <p className="px-4 py-3 text-[13px] text-zinc-600">This server does not offer memory questions.</p>)}
      {list.real && !open && <p className="px-4 py-3 text-[13px] text-zinc-600">Open the Touch ID window to see and answer them: only you may decide.</p>}
      {list.real && open && r && !r.ok && <p className="px-4 py-3 text-[13px] text-rose-700">{sentence(r.id, r.message)}</p>}
      {list.real && open && r?.ok && qs.length === 0 && <Empty icon={HelpCircle} title="No open question" sub="The memory has nothing to ask." />}
      <ul>
        {qs.map((q) => (
          <li key={q.id} className="flex flex-wrap items-center gap-3 border-t border-zinc-100 px-4 py-2.5">
            <Badge>{q.kind}</Badge>
            <span className="min-w-0 flex-1">
              <span className="block truncate font-medium">{q.key}</span>
              <span className="text-xs text-zinc-600">{q.state}{proposal(q) && ` · ${proposal(q)}`}</span>
            </span>
            {q.kind === 'promotion' ? (
              <>
                <Button size="sm" disabled={!!wait} title={wait ?? undefined} onClick={() => void answerIt(q, 'accept')}>Accept</Button>
                <Button size="sm" disabled={!!wait} title={wait ?? undefined} onClick={() => void answerIt(q, 'refuse')}>Refuse</Button>
              </>
            ) : (
              <Contradiction q={q} wait={wait} show={st.can(QUESTION_NEEDS.show).real} answer={answerIt} />
            )}
          </li>
        ))}
      </ul>
    </Card>
  )
}

/** Statements of one environment, chosen by the pilot (never mixed), then the answer buttons. */
function Contradiction({ q, wait, show, answer }: { q: Question; wait: string | null; show: boolean; answer: (q: Question, o: 'keep_first' | 'keep_second' | 'both') => Promise<void> }) {
  const [shown, setShown] = useState<Result | null>(null)
  const look = (environment: string) => pilot(SHOW, { input: { question: q.id, environment } }).then(setShown).catch((e) => { if (!(e instanceof Unreachable)) throw e })
  const ex = shown?.ok ? toExamples(shown.data as Obj) : null
  const sides = ex && sidesOf(q, ex)
  const why = wait ?? (sides ? undefined : 'Show the statements of one environment first.')
  return (
    <div className="flex w-full flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2 text-xs text-zinc-600">
        Statements of
        {ENVIRONMENTS.map((e) => <Button key={e} size="sm" disabled={!!wait || !show} title={wait ?? undefined} onClick={() => void look(e)}>{e}</Button>)}
      </div>
      {shown && !shown.ok && <p className="text-[13px] text-rose-700">{sentence(shown.id, shown.message)}</p>}
      {ex && ex.length === 0 && <p className="text-[13px] text-zinc-600">No statement of this environment.</p>}
      {ex?.map((p) => (
        <div key={p.project} className="text-[13px]">
          <span className="font-medium">{p.project}</span>
          <ul className="list-disc pl-5">{p.statements.map((s) => <li key={s}>{s}</li>)}</ul>
        </div>
      ))}
      {ex && ex.length > 0 && !sides && <p className="text-xs text-zinc-600">{SIDES_UNKNOWN}</p>}
      <div className="flex gap-2">
        <Button size="sm" disabled={!sides || !!wait} title={why} onClick={() => void answer(q, 'keep_first')}>Keep first{sides && `: ${sides[0]}`}</Button>
        <Button size="sm" disabled={!sides || !!wait} title={why} onClick={() => void answer(q, 'keep_second')}>Keep second{sides && `: ${sides[1]}`}</Button>
        <Button size="sm" disabled={!!wait} title={wait ?? undefined} onClick={() => void answer(q, 'both')}>Both</Button>
      </div>
    </div>
  )
}
