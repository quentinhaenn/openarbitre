import { HelpCircle } from 'lucide-react'
import { useEffect, useState } from 'react'
import { pilot, Unreachable, type Result } from '../api.ts'
import { sentence } from '../card.ts'
import { answerWait } from '../day.ts'
import { proposal, QUESTION_NEEDS, toQuestions, type Question } from '../questions.ts'
import { useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, Empty, GreyButton, ModuleOff } from '../ui.tsx'

const LIST = 'arbitre.memory.question.list'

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
    pilot(LIST, { input: {} }).then((x) => alive && setR(x)).catch((e) => { if (!(e instanceof Unreachable)) throw e })
    return () => { alive = false }
  }, [list.real, open, st.gen])
  const answerIt = async (q: Question, option: 'accept' | 'refuse') => {
    const x = await st.run('arbitre.memory.answer', { question: q.id, option })
    st.setSay(!x ? { ok: false, text: 'Nothing was sent: the window closed or another action is running.' } : x.ok ? { ok: true, text: option === 'accept' ? 'Accepted.' : 'Refused.' } : { ok: false, text: sentence(x.id, x.message) })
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
              <>
                <GreyButton part="contradiction">Keep first</GreyButton>
                <GreyButton part="contradiction">Keep second</GreyButton>
                <GreyButton part="contradiction">Both</GreyButton>
              </>
            )}
          </li>
        ))}
      </ul>
    </Card>
  )
}
