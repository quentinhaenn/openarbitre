// View transitions (ST-220): panels move to their new place instead of jumping. Skipped without browser support, with reduced motion or html.no-anim.
import { flushSync } from 'react-dom'

const still = () => !('startViewTransition' in document) || matchMedia('(prefers-reduced-motion: reduce)').matches || document.documentElement.classList.contains('no-anim')

/** Runs a state change inside a view transition; `after` runs once the new state is on screen. */
export function morph(update: () => void, after?: () => void): void {
  if (still()) return (flushSync(update), after?.())
  void document.startViewTransition(() => flushSync(update)).updateCallbackDone.then(after, after)
}

/** Follows a hash link inside a view transition. A plain click on the same route, or a modified click, is left to the browser. */
export function morphTo(e: { preventDefault(): void; metaKey: boolean; ctrlKey: boolean; shiftKey: boolean; button: number }, hash: string): void {
  if (still() || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || location.hash === hash) return
  e.preventDefault()
  // the route store re-renders on hashchange; the next task sees it committed
  void document.startViewTransition(() => new Promise<void>((done) => {
    addEventListener('hashchange', () => setTimeout(done, 0), { once: true })
    location.hash = hash
  }))
}
