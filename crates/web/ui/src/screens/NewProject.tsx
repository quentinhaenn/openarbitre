// New project: name, environment and repositories, saved through `arbitre.memory.project.set` (asks Touch ID).
import { useEffect, useState } from 'react'
import { hasSecret, pilot, Unreachable } from '../api.ts'
import { cleanRepo, dirsInput, filterRepos, projectInput, projectPage, suggestionsOf } from '../projects.ts'
import { go } from '../route.ts'
import { useStore } from '../store.tsx'
import { Button, Card, ChipInput } from '../ui.tsx'

const DIRS = 'arbitre.dirs.list'
const SUGGEST = 'arbitre.repos.suggest'
let cached: ReturnType<typeof suggestionsOf> | null = null // one scan per page session

export function NewProject() {
  const s = useStore()
  const [v, setV] = useState({ name: '', environment: 'employer' })
  const [repos, setRepos] = useState<string[]>([])
  const [typed, setTyped] = useState('')
  const [dirs, setDirs] = useState<string[]>([])
  const [found, setFound] = useState(cached)
  const [q, setQ] = useState('')
  const open = !!s.presence?.open && hasSecret()
  useEffect(() => {
    if (cached || !open) return
    pilot(SUGGEST, {})
      .then((r) => r.ok && setFound((cached = suggestionsOf(r.data))))
      .catch((e) => { if (!(e instanceof Unreachable)) throw e })
  }, [open])
  // Suggestions: the directories of the typed absolute path, each offered with a trailing slash to go one level down.
  useEffect(() => {
    const input = dirsInput(typed || (found?.home ? `${found.home}/` : ''))
    if (!input) return setDirs([])
    let live = true
    // Interface-only action: goes through the pilot route (needs the Touch ID window).
    pilot(DIRS, { input })
      .then((r) => live && setDirs(r.ok ? (Array.isArray(r.data.dirs) ? r.data.dirs.filter((d): d is string => typeof d === 'string').map((d) => `${d}/`) : []) : []))
      .catch((e) => { if (!(e instanceof Unreachable)) throw e })
    return () => { live = false }
  }, [typed, found?.home])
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
            {!open && <p className="text-xs text-zinc-600">The Touch ID window is not open on this page, so no repositories can be suggested. <button type="button" onClick={() => void s.reopenWindow('Open the Touch ID window to suggest repositories.')} className="cursor-pointer underline">Reopen the Touch ID window</button></p>}
            {found && (
              <div className="mt-2">
                <input aria-label="Filter repositories" value={q} onChange={(e) => setQ(e.target.value)} placeholder="Filter the repositories found" className="h-8 w-full rounded-md border border-zinc-300 px-2.5" />
                <ul className="mt-1 max-h-48 overflow-auto rounded-md border border-zinc-200">
                  {filterRepos(found.repos, repos, q).map((r) => (
                    <li key={r}><button type="button" onClick={() => setRepos([...repos, r])} className="w-full cursor-pointer px-2.5 py-1 text-left text-[13px] hover:bg-zinc-100">{r.startsWith(found.home) ? `~${r.slice(found.home.length)}` : r}</button></li>
                  ))}
                  {filterRepos(found.repos, repos, q).length === 0 && <li className="px-2.5 py-1 text-xs text-zinc-600">No repository found{q ? ' for this filter' : ''}.</li>}
                </ul>
              </div>
            )}
            <p className="mt-2 text-xs text-zinc-600">Or browse: type an absolute path under your home directory (the list opens on it); Enter adds it.</p>
            <ChipInput label="Repository path" values={repos} onChange={setRepos} clean={cleanRepo} onType={setTyped} options={dirs} placeholder={`${found?.home ?? '/Users/you'}/`} />
          </div>
          <div className="col-span-2 flex justify-end"><Button type="submit" v="primary">Create project</Button></div>
        </form>
      </Card>
    </div>
  )
}
