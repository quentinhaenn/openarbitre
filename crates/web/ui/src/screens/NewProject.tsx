// New project: name, environment and repositories, saved through `arbitre.memory.project.set` (asks Touch ID).
import { useEffect, useState } from 'react'
import { pilot, Unreachable } from '../api.ts'
import { cleanRepo, dirsInput, projectInput, projectPage } from '../projects.ts'
import { go } from '../route.ts'
import { useStore } from '../store.tsx'
import { Button, Card, ChipInput } from '../ui.tsx'

const DIRS = 'arbitre.dirs.list'

export function NewProject() {
  const s = useStore()
  const [v, setV] = useState({ name: '', environment: 'employer' })
  const [repos, setRepos] = useState<string[]>([])
  const [typed, setTyped] = useState('')
  const [dirs, setDirs] = useState<string[]>([])
  // Suggestions: the directories of the typed absolute path, each offered with a trailing slash to go one level down.
  useEffect(() => {
    const input = dirsInput(typed)
    if (!input) return setDirs([])
    let live = true
    // Interface-only action: goes through the pilot route (needs the Touch ID window).
    pilot(DIRS, { input })
      .then((r) => live && setDirs(r.ok ? (Array.isArray(r.data.dirs) ? r.data.dirs.filter((d): d is string => typeof d === 'string').map((d) => `${d}/`) : []) : []))
      .catch((e) => { if (!(e instanceof Unreachable)) throw e })
    return () => { live = false }
  }, [typed])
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
            const input = projectInput(v.name, v.environment, repos)
            if (input) void s.setting('arbitre.memory.project.set', input).then((ok) => ok && go(projectPage(input.name)))
          }}
        >
          <label className="text-[13px] text-zinc-700">Name<input autoFocus required value={v.name} onChange={(e) => setV({ ...v, name: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2.5" /></label>
          <label className="text-[13px] text-zinc-700">Environment
            <select value={v.environment} onChange={(e) => setV({ ...v, environment: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2">
              <option value="employer">employer</option>
              <option value="personal">personal</option>
            </select>
          </label>
          <div className="col-span-2 text-[13px] text-zinc-700">
            Repositories
            <p className="text-xs text-zinc-600">Type an absolute path under your home directory; matching folders are suggested. Enter adds it.</p>
            <ChipInput label="Repository path" values={repos} onChange={setRepos} clean={cleanRepo} onType={setTyped} options={dirs} placeholder="/Users/you/code/repo" />
          </div>
          <div className="col-span-2 flex justify-end"><Button type="submit" v="primary">Create project</Button></div>
        </form>
      </Card>
    </div>
  )
}
