import { useState } from 'react'
import { post } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { summarizeInput } from '../summarize.ts'
import { useStore } from '../store.tsx'
import { Button } from '../ui.tsx'

/** Stores the decision summary of a pull request head (`diff.summarize`), then asks the page to re-read it. */
export function ComputeSummary({ pr, head, onDone }: { pr: string; head: string; onDone: () => void }) {
  const st = useStore()
  const [busy, setBusy] = useState(false)
  const [refusal, setRefusal] = useState('')
  if (!st.can(['diff.summarize']).real) return null
  const run = async () => {
    setBusy(true)
    setRefusal('')
    try {
      const r = await post('diff.summarize', summarizeInput(pr, head))
      if (r.ok) onDone()
      else setRefusal(outcomeLine(r).text)
    } catch {
      setRefusal('The server cannot be reached. Nothing was sent.')
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Button size="sm" disabled={busy} onClick={() => void run()}>{busy ? 'Computing…' : 'Compute decision summary'}</Button>
      {refusal && <p role="alert" className="text-[13px] text-rose-800">{refusal}</p>}
    </div>
  )
}
