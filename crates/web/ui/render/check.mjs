// Render runner plumbing (ST-203 R-68, archi 9): serves dist, drives Chrome over CDP, runs render/rules.mjs. No assertion literal here.
// Skeleton: signatures only; the coder fills the bodies. Known drift: the CSP and content_type() table mirror crates/cli/src/serve/{expose,routes}.rs by hand.
import { RULES } from './rules.mjs'

const todo = () => { throw new Error('todo ST-203 T-8') }

/** node:http server of `distDir` with the product CSP, nosniff, the routes.rs content_type() table, /api/* 404. Returns { url, close }. */
export const serveDist = async (distDir) => todo(distDir)
/** CHROME_BIN, CHROME, then the macOS path; throws if none exists. */
export const findChrome = () => todo()
/** Start headless Chrome (fresh mkdtemp profile), read DevToolsActivePort. Returns { pid, wsUrl, profileDir }. */
export const launchChrome = async (chromePath) => todo(chromePath)
/** Build the `page` API documented in rules.mjs over a CDP target (global WebSocket). */
export const openPage = async (browser, baseUrl, shotDir) => todo(browser, baseUrl, shotDir)
/** Poll `fn` until it returns truthy or `ms` elapse. */
export const pollUntil = async (fn, ms, everyMs = 25) => todo(fn, ms, everyMs)
/** Kill only the pids this run started, remove the profile dir and the unsaved temp dirs. */
export const cleanup = async (started) => todo(started)
/** Parse --url/--rule/--chrome, run RULES (first failure: `R-nn: reason`, exit 1; pass: `ok R-nn`), print the screenshot dir. */
export const main = async (argv) => { void RULES; todo(argv) }

await main(process.argv.slice(2))
