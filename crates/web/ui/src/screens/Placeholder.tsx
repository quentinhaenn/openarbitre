// A whole screen with no API yet: its title, what the frame shows, and the story that makes it real.
import { NotYet, PageHead } from '../ui.tsx'
import type { GreyedId } from '../greyed.ts'

export function Placeholder({ title, part, also = [] }: { title: string; part: GreyedId; also?: GreyedId[] }) {
  return (
    <div className="space-y-5">
      <PageHead title={title} />
      <NotYet part={part} />
      {also.map((p) => (
        <NotYet key={p} part={p} />
      ))}
    </div>
  )
}
