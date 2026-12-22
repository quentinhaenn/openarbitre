// ST-228 AC-8: a journey leaves no Chrome and no temp folder, however it ends.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { existsSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const until = async (fn, why) => {
  for (const end = Date.now() + 15000; !fn(); await new Promise((r) => setTimeout(r, 50))) assert.ok(Date.now() < end, why)
}
const running = (words) => execFileSync('ps', ['-axww', '-o', 'pid=,command='], { encoding: 'utf8', maxBuffer: 1e8 }).split('\n').filter((l) => l.includes(words)).map((l) => Number.parseInt(l, 10))
const using = (dir) => running(`user-data-dir=${dir}`).length
const system = () => (process.platform === 'darwin' ? execFileSync('getconf', ['DARWIN_USER_TEMP_DIR'], { encoding: 'utf8' }).trim() : '/tmp')

for (const [how, last, signal] of [['ends', 'await cleanup(started)'], ['throws', "throw new Error('no')"], ['is stopped', 'await new Promise((r) => setTimeout(r, 30000))', 'SIGTERM'], ['is killed', 'await new Promise((r) => setTimeout(r, 30000))', 'SIGKILL']]) {
  test(`a journey that ${how} leaves no Chrome and no folder`, { timeout: 40000 }, async () => {
    const base = mkdtempSync(join(tmpdir(), 'left (a+b) [c-')) // a name that a pattern would misread
    const root = join(base, 'anvil-tests')
    const left = () => (existsSync(root) ? readdirSync(root) : [])
    try {
      const journey = join(base, 'journey.mjs')
      writeFileSync(journey, `import { cleanup, findChrome, launchChrome } from ${JSON.stringify(new URL('./check.mjs', import.meta.url).href)}
const started = { chrome: await launchChrome(findChrome()) }
console.log(started.chrome.pid, (await import('node:fs')).readdirSync(process.env.TMPDIR).join())
${last}\n`)
      const run = (file) => spawn(process.execPath, [file], { env: { ...process.env, TMPDIR: `${base}/` }, stdio: ['ignore', 'pipe', 'ignore'] })
      const p = run(journey)
      const over = new Promise((r) => p.once('exit', (code, s) => r(s ?? code)))
      const said = String(await new Promise((r) => p.stdout.once('data', r)))
      assert.match(said, /^\d+ /, 'Chrome was started')
      if (process.platform === 'darwin') assert.match(said, /com\.google\.Chrome/, `Chrome's own temporary files are in the folder, not in ${system()}`)
      if (signal) p.kill(signal)
      assert.equal(await over, signal ?? (how === 'throws' ? 1 : 0))
      if (signal === 'SIGKILL') { // the journey outlives its killed runner, its folder is kept; then it is killed too
        const folder = left()
        assert.equal(folder.length, 1)
        running(journey).forEach((pid) => process.kill(pid, 'SIGKILL'))
      }
      await until(() => using(base) === 0, 'Chrome was expected to end with its journey')
      if (signal === 'SIGKILL') {
        writeFileSync(journey, `import ${JSON.stringify(new URL('./check.mjs', import.meta.url).href)}\n`)
        await new Promise((r) => run(journey).once('exit', r))
      }
      assert.deepEqual(left(), [])
      assert.deepEqual(readdirSync(base).filter((f) => f !== 'journey.mjs' && f !== 'anvil-tests'), [], 'nothing beside')
    } finally {
      running(base).forEach((pid) => { try { process.kill(pid, 'SIGKILL') } catch {} })
      rmSync(base, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
    }
  })
}
