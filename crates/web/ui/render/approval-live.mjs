// ST-239 T-4. The Full and Light cycles approved from the page, on a real server.
// ANVIL_BIN=<built anvil> node render/approval-live.mjs, after the UI build. Throwaway store, HOME and repositories; a fake `claude` on the launch boundary: no agent, no paid call, no network.
// REFUSED=1 also keeps, all along, a neighbour whose next launch the tool refused.
import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { chmodSync, cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { cleanup, connect, findChrome, launchChrome, openPage } from './check.mjs'

const BIN = process.env.ANVIL_BIN
if (!BIN) throw new Error('ANVIL_BIN names the anvil binary to run')
const root = realpathSync(mkdtempSync(join(tmpdir(), 'anvil-approval-live-')))
const at = (...p) => join(root, ...p)
const [store, fake] = [at('store', 'anvil.db'), at('fake')]
for (const d of ['home', 'fake', 'shots']) mkdirSync(at(d))
writeFileSync(join(fake, 'claude'), `#!/bin/sh
F="${fake}"
case "$1" in
  --bg)
    [ -e "$F/refuse" ] && { echo "this folder is not trusted" >&2; exit 1; }
    printf '%s\\n' "$*" | tr '\\n' ' ' >> "$F/args.log"; echo >> "$F/args.log"
    n=$(( $(cat "$F/agents" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"working"}\\n' "$n" "$3" >> "$F/agents"
    echo "backgrounded · fk$n · $3" ;;
  agents) printf '['; paste -sd, "$F/agents" 2>/dev/null; printf ']\\n' ;;
  stop) echo "stopped $2" ;;
esac
`)
chmodSync(join(fake, 'claude'), 0o755)
// Nothing of the caller's environment but the tools' path.
const env = { PATH: process.env.PATH, HOME: at('home'), ANVIL_STORE: store, ANVIL_CLAUDE: join(fake, 'claude'), ANVIL_CALENDAR_STORE: 'file', GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_SYSTEM: '/dev/null' }
const run = (cmd, args, o = {}) => execFileSync(cmd, args, { encoding: 'utf8', env, stdio: ['ignore', 'pipe', 'pipe'], ...o })
const git = (dir, ...args) => run('git', ['-C', dir, '-c', 'user.name=t', '-c', 'user.email=t@example.com', ...args]).trim()

const anvil = (args, as) => {
  try {
    const r = JSON.parse(run(BIN, [...args, '--json', '--store', store], { env: { ...env, ...as } }))
    return r.data ?? r
  } catch (e) { throw new Error(`anvil ${args.slice(0, 4).join(' ')}: ${e.stdout || e.stderr || e.message}`) }
}
/** The identity a launched session carries, from the settings file of its launch. */
const identity = (id) => {
  const words = readFileSync(join(fake, 'args.log'), 'utf8').split('\n').find((l) => l.includes(`--name an-${id} `)).split(' ')
  return { ANVIL_SESSION: id, ANVIL_SESSION_TOKEN: JSON.parse(readFileSync(words[words.indexOf('--settings') + 1], 'utf8')).env.ANVIL_SESSION_TOKEN }
}
/** The tool no longer runs `id`. */
const ended = (id) => {
  const f = join(fake, 'agents')
  writeFileSync(f, readFileSync(f, 'utf8').split('\n').map((l) => (l.includes(`"an-${id}"`) ? l.replace('"busy"', '"idle"').replace('"working"', '"stopped"') : l)).join('\n'))
  anvil(['agents', 'session', 'refresh']) // the server reads the tool every 10 s, this run goes faster
}
const show = (name, project) => anvil(['agents', 'chantier', 'show', '--chantier', name, '--project', project])
/** The session of the current attempt: names repeat across projects, so its copy tells the repository. */
const live = (name, repo) => anvil(['agents', 'session', 'list']).sessions
  .filter((s) => s.chantier === name && realpathSync(git(s.copy, 'rev-parse', '--path-format=absolute', '--git-common-dir')) === realpathSync(join(repo, '.git')))
  .sort((a, b) => a.attempt - b.attempt).at(-1)

const repoOf = (name) => {
  const dir = at(name)
  mkdirSync(join(dir, 'src'), { recursive: true })
  mkdirSync(join(dir, '.ctdd', 'stories', 'ST-1'), { recursive: true })
  writeFileSync(join(dir, 'src', 'a.txt'), 'one\ntwo\nthree\n')
  writeFileSync(join(dir, '.ctdd', 'stories', 'ST-1', 'zones.toml'), 'Gen = ["src/**"]\n')
  git(dir, 'init', '-q', '-b', 'main')
  git(dir, 'add', '-A')
  git(dir, 'commit', '-q', '-m', 'one')
  return dir
}

const SHEET = '# A story\n\nThe need, in words.\n\n**T-1 Change the text**\n- Rules:\n- Files: src/a.txt, src/red.txt\n- Reuse: nothing\n'
const DOCS = { sheet: ['sheet', SHEET], da: ['da', 'Objection: the text may be read twice.'], review: ['review', 'Finding: none left.'] }
/** What the agent of `phase` would do, then its hand-over. */
const handOver = (name, project, repo, round = 1) => {
  const phase = show(name, project).current
  const s = live(name, repo)
  const as = identity(s.id)
  const say = (...args) => anvil(['agents', ...args], as)
  if (DOCS[phase]) say('story', 'doc', 'submit', '--kind', DOCS[phase][0], '--text', `${DOCS[phase][1]}\nRound ${round}.\n`)
  if (phase === 'sheet') say('story', 'plan', 'set', '--task', 'T-1=Change the text|pr=1', '--effort', '1 h', '--delivery', 'one PR', '--watch', 'nothing')
  if (phase === 'sheet' || phase === 'skeleton') writeFileSync(join(s.copy, 'src', 'red.txt'), `expects four, ${phase} ${round}\n`)
  if (phase === 'code') {
    writeFileSync(join(s.copy, 'src', 'a.txt'), `one\ntwo\nfour, round ${round}\n`)
    for (const status of ['in_progress', 'done']) say('story', 'task', 'set', '--task', 'T-1', '--status', status)
  }
  if (git(s.copy, 'status', '--porcelain')) { git(s.copy, 'add', '-A'); git(s.copy, 'commit', '-q', '-m', `${phase} ${round}`) }
  say('chantier', 'submit', '--chantier', name)
  ended(s.id) // its process is over: it no longer counts as a live session
  return phase
}

let server, chrome, cdp
try {
  run(BIN, ['sandbox', 'init', '--store', at('store')])
  cpSync(join(fileURLToPath(import.meta.url), '..', '..', '..', 'dist'), at('store', 'web'), { recursive: true })
  anvil(['module', 'enable', '--module', 'agents'])
  const repos = { p: repoOf('p'), q: repoOf('q') }
  server = spawn(BIN, ['serve', '--port', '0', '--store', store], { env, stdio: ['ignore', 'pipe', 'pipe'] })
  const errors = []
  server.stderr.on('data', (d) => errors.push(String(d)))
  const port = await new Promise((ok, no) => {
    server.stdout.on('data', (d) => { const m = /127\.0\.0\.1:(\d+)/.exec(String(d)); if (m) ok(m[1]) })
    server.on('exit', () => no(new Error(`the server stopped: ${errors.join('')}`)))
  })
  const url = `http://localhost:${port}`
  chrome = await launchChrome(findChrome())
  cdp = await connect(chrome.wsUrl)
  const p = await openPage(cdp, url, at('shots'))
  await p.setViewport(1280, 1100)
  await p.goto('')
  // The pilot's setup, from the page: the server takes these writes from its own origin only.
  await p.evaluate(async (repos) => {
    const post = async (path, body, secret) => {
      const r = await (await fetch(`/api/${path}`, { method: 'POST', body: JSON.stringify(body), headers: { 'Content-Type': 'application/json', ...(secret && { 'X-Anvil-Presence': secret }) } })).json()
      if (!r.ok) throw new Error(`${path}: ${JSON.stringify(r.error)}`)
      return r.data
    }
    const { secret } = await post('presence/open-simulated', {})
    for (const [name, repo] of Object.entries(repos)) {
      await post('pilot/anvil.memory.project.set', { input: { name, environment: 'personal', repos: [repo] } }, secret)
      await post('pilot/agents.card.accept', { input: { project: name } }, secret)
    }
    await post('presence/close', {}, secret)
  }, repos)
  const text = () => p.evaluate(() => document.querySelector('main')?.innerText ?? '')
  const until = async (fn, arg, what) => assert.ok(await p.waitFor(fn, 15000, arg), `${what} was expected: ${(await text()).slice(0, 1500)}`)
  const click = async (label) => {
    await until((l) => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === l)?.disabled === false, label, `an enabled "${label}"`)
    await p.evaluate((l) => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === l).click(), label)
  }
  const pick = (label, value) => p.evaluate(([l, v]) => { const s = document.querySelector(`select[aria-label="${l}"]`); s.value = v; s.dispatchEvent(new Event('change', { bubbles: true })) }, [label, value])
  const DOC = { sheet: ['Open the sheet', 'The need, in words.'], da: ["Open the devil's advocate", 'the text may be read twice'], review: ['Open the review', 'none left'] }
  const CHANGE = 'Open the change'
  /** What the page must show of `phase` before Approve: its document, then the commits it carries (`carried` overrides). */
  const partsOf = (phase, round, carried) => {
    const own = { sheet: `expects four, sheet ${round}`, skeleton: `expects four, skeleton ${round}`, code: `four, round ${round}` }[phase]
    return [DOC[phase], (carried ?? own) && [CHANGE, carried ?? own]].filter(Boolean)
  }
  const approveOff = () => p.evaluate(() => [...document.querySelectorAll('main button')].find((b) => b.innerText.trim() === 'Approve')?.disabled)
  let switched = 0 // the module starts off: only the click turns it on
  /** The page asks for the evidence, shows it, then one button answers. */
  const answer = async (phase, project, { cycle, changes, round = 1, carried } = {}) => {
    const before = show('st-1', project)
    assert.deepEqual([before.current, before.phases.find((x) => x.name === phase).state], [phase, 'to_validate'])
    await until((r) => document.querySelector('[data-approval]')?.innerText.includes(`revision ${r}`), before.rev, `revision ${before.rev} of ${phase}`)
    if (changes) {
      await p.evaluate((v) => { const a = document.querySelector('[data-approval] textarea'); Object.getOwnPropertyDescriptor(Object.getPrototypeOf(a), 'value').set.call(a, v); a.dispatchEvent(new Event('input', { bubbles: true })) }, changes)
      await click('Request changes')
    } else {
      const reading = () => anvil(['module', 'list']).modules.find((m) => m.id === 'repo').enabled
      const parts = partsOf(phase, round, carried)
      if (parts.some(([button]) => button === CHANGE) && !reading()) {
        await click('Turn on repository reading')
        await until(() => ![...document.querySelectorAll('main button')].some((b) => b.innerText.trim() === 'Turn on repository reading'), null, 'the module turned on')
        assert.equal(reading(), true, 'the pilot turned it on')
        switched++
      }
      if (cycle) { await pick('Cycle', cycle); if (cycle === 'light') await pick('Size', 'S') }
      for (const [button, shown] of parts) {
        assert.equal(await approveOff(), true, `${phase}: Approve waits for "${button}"`)
        assert.ok(!(await text()).includes(shown), `${phase}: "${shown}" is not on screen before it is opened`)
        await click(button)
        await until((t) => document.querySelector('main').innerText.includes(t), shown, `the evidence of ${phase}`)
      }
      if (parts.length === 1 && DOC[phase]) assert.ok(!(await text()).includes(CHANGE), `${phase} carries no commit: no change to open`)
      p.save(`${project}-${phase}.png`, await p.screenshot())
      await click('Approve')
    }
    const t0 = Date.now()
    for (;;) {
      const now = show('st-1', project)
      if (now.rev !== before.rev) return now
      if (Date.now() - t0 > 15000) throw new Error(`${phase}: the engine recorded nothing. Page: ${(await text()).slice(0, 1500)}`)
      await new Promise((r) => setTimeout(r, 100))
    }
  }
  /** A pilot gesture the test needs without the page. */
  const gesture = (input) => p.evaluate(async (input) => {
    const post = async (path, body, secret) => (await fetch(`/api/${path}`, { method: 'POST', body: JSON.stringify(body), headers: { 'Content-Type': 'application/json', ...(secret && { 'X-Anvil-Presence': secret }) } })).json()
    const { data: { secret } } = await post('presence/open-simulated', {})
    const r = await post('pilot/agents.chantier.decide', { input: { cites: [], ...input } }, secret)
    if (!r.ok) throw new Error(JSON.stringify(r.error))
  }, input)
  /** One whole cycle of `st-1` in `project`; `back` names the phases sent back once. */
  const cycle = async (project, kind, phases, back, refused) => {
    const repo = repos[project]
    anvil(['agents', 'session', 'launch', '--chantier', 'st-1', '--repo', repo, '--role', 'planner'])
    await p.goto(`#/roadmap/${project}?g=st-1`)
    for (const phase of phases) {
      assert.equal(handOver('st-1', project, repo), phase)
      if (back.includes(phase)) {
        const after = await answer(phase, project, { changes: `again, ${phase}` })
        assert.deepEqual([after.current, after.history.at(-1).kind, after.history.at(-1).note], [phase, 'resumed', `again, ${phase}`])
        assert.equal(handOver('st-1', project, repo, 2), phase)
      }
      if (phase === refused?.at) {
        // refused work stays in the copy: the earlier phase carries it, and must show it
        await gesture({ chantier: 'st-1', project, rev: show('st-1', project).rev, option: `back-${refused.to}`, note: 'again from there' })
        assert.equal(handOver('st-1', project, repo, 2), refused.to)
        await answer(refused.to, project, { carried: 'four, round 1' })
        for (const between of phases.slice(phases.indexOf(refused.to) + 1, phases.indexOf(phase))) {
          assert.equal(handOver('st-1', project, repo, 2), between)
          await answer(between, project, { round: 2 })
        }
        assert.equal(handOver('st-1', project, repo, 2), phase)
        console.log(`ok   ${kind} ${project}: ${phase} refused back to ${refused.to}, its commit shown there before Approve`)
      }
      const head = show('st-1', project)
      const round = back.includes(phase) || phase === refused?.at ? 2 : 1
      const after = await answer(phase, project, { round, ...(phase === 'sheet' && { cycle: kind }) })
      const last = after.history.filter((e) => e.kind === 'validated').at(-1)
      assert.deepEqual([last.phase, last.by, after.phases.find((x) => x.name === phase).state], [phase, 'pilot', 'validated'])
      assert.equal(after.rev, head.rev + 1)
      console.log(`ok   ${kind} ${project}: ${phase}${back.includes(phase) ? ' sent back, handed over again,' : ''} approved from the page`)
    }
    const end = show('st-1', project)
    assert.deepEqual(end.phases.map((x) => [x.name, x.state]), phases.map((x) => [x, 'validated']), 'every phase of the cycle is validated')
    assert.equal(end.current, '')
  }
  if (process.env.REFUSED) {
    anvil(['agents', 'session', 'launch', '--chantier', 'st-9', '--repo', repos.p, '--role', 'planner'])
    handOver('st-9', 'p', repos.p)
    const { rev, digest } = show('st-9', 'p')
    writeFileSync(join(fake, 'refuse'), '')
    await gesture({ chantier: 'st-9', project: 'p', rev, digest, option: 'validate' })
    rmSync(join(fake, 'refuse'))
    assert.equal(show('st-9', 'p').launch_refused.id, 'repo_not_trusted', 'the refused launch is in the store')
    console.log('ok   a neighbour holds a refused launch')
  }
  // `p` and `q` hold the same name: every answer must reach its own project.
  await cycle('p', 'full', ['sheet', 'da', 'skeleton', 'code', 'review'], ['da'], { at: 'code', to: 'da' })
  const untouched = JSON.stringify(show('st-1', 'p'))
  await cycle('q', 'light', ['sheet', 'code', 'review'], ['sheet'])
  assert.equal(JSON.stringify(show('st-1', 'p')), untouched, 'the work item of the same name in the other project did not move')
  assert.equal(switched, 1, 'repository reading was offered once, and stayed on')
  await p.goto('#/roadmap?g=st-1')
  await until(() => document.querySelector('main').innerText.includes('Two projects hold this name'), null, 'the choice between the two projects')
  console.log(`PASS ST-239 on a real server (shots: ${at('shots')})`)
} catch (e) {
  console.log(`FAIL ${e.stack}\nkept: ${root}`)
  process.exitCode = 1
} finally {
  await cleanup({ chrome, cdp, server: null })
  server?.kill()
  if (!process.exitCode && !process.env.KEEP) rmSync(root, { recursive: true, force: true })
}
