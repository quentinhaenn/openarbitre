// New project: name, environment and repositories, saved through `arbitre.memory.project.set` (asks Touch ID).
import { useState } from 'react'
import { projectInput } from '../projects.ts'
import { useStore } from '../store.tsx'
import { Button, Card } from '../ui.tsx'

export function NewProject() {
  const s = useStore()
  const [v, setV] = useState({ name: '', environment: 'employer', repos: '' })
  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">New project</h1>
        <p className="text-zinc-600">Requests, sessions and knowledge are grouped per project. Creating one asks Touch ID.</p>
      </div>
      <Card className="max-w-2xl p-4">
        <form
          className="grid grid-cols-2 gap-3"
          onSubmit={(e) => {
            e.preventDefault()
            const input = projectInput(v.name, v.environment, v.repos)
            if (input) void s.setting('arbitre.memory.project.set', input)
          }}
        >
          <label className="text-[13px] text-zinc-700">Name<input required value={v.name} onChange={(e) => setV({ ...v, name: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2.5" /></label>
          <label className="text-[13px] text-zinc-700">Environment
            <select value={v.environment} onChange={(e) => setV({ ...v, environment: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2">
              <option value="employer">employer</option>
              <option value="personal">personal</option>
            </select>
          </label>
          <label className="col-span-2 text-[13px] text-zinc-700">Repositories, comma separated<input value={v.repos} onChange={(e) => setV({ ...v, repos: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2.5" /></label>
          <div className="col-span-2 flex justify-end"><Button type="submit" v="primary">Create project</Button></div>
        </form>
      </Card>
    </div>
  )
}
