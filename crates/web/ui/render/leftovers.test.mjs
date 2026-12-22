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
const using = (dir) => { try { return execFileSync('pgrep', ['-f', `user-data-dir=${dir}`], { encoding: 'utf8' }).trim().split('\n').length } catch { return 0 } }

for (const [how, last, signal] of [['ends', 'await cleanup(started)'], ['throws', "throw new Error('no')"], ['is stopped', 'await new Promise((r) => setTimeout(r, 30000))', 'SIGTERM'], ['is killed', 'await new Promise((r) => setTimeout(r, 30000))', 'SIGKILL']]) {
  test(`a journey that ${how} leaves no Chrome and no folder`, { timeout: 40000 }, async () => {
    const base = mkdtempSync(join(tmpdir(), 'leftovers-'))
    const root = join(base, 'anvil-tests')
    const left = () => (existsSync(root) ? readdirSync(root) : [])
    try {
      const journey = join(base, 'journey.mjs')
      writeFileSync(journey, `import { cleanup, findChrome, launchChrome } from ${JSON.stringify(new URL('./check.mjs', import.meta.url).href)}
const started = { chrome: await launchChrome(findChrome()) }
console.log(started.chrome.pid)
${last}\n`)
      const run = (file) => spawn(process.execPath, [file], { env: { ...process.env, TMPDIR: `${base}/` }, stdio: ['ignore', 'pipe', 'ignore'] })
      const p = run(journey)
      const over = new Promise((r) => p.once('exit', (code, s) => r(s ?? code)))
      assert.match(String(await new Promise((r) => p.stdout.once('data', r))), /^\d+$/m, 'Chrome was started')
      if (signal) p.kill(signal)
      assert.equal(await over, signal ?? (how === 'throws' ? 1 : 0))
      if (signal === 'SIGKILL') { // the journey outlives its killed runner, its folder is kept; then it is killed too
        const folder = left()
        assert.equal(folder.length, 1)
        process.kill(Number(execFileSync('pgrep', ['-f', journey], { encoding: 'utf8' })), 'SIGKILL')
      }
      await until(() => using(base) === 0, 'Chrome was expected to end with its journey')
      if (signal === 'SIGKILL') {
        writeFileSync(journey, `import ${JSON.stringify(new URL('./check.mjs', import.meta.url).href)}\n`)
        await new Promise((r) => run(journey).once('exit', r))
      }
      assert.deepEqual(left(), [])
      assert.deepEqual(readdirSync(base).filter((f) => f !== 'journey.mjs' && f !== 'anvil-tests'), [], 'nothing beside')
    } finally {
      try { execFileSync('pkill', ['-KILL', '-f', base]) } catch {}
      rmSync(base, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
    }
  })
}
