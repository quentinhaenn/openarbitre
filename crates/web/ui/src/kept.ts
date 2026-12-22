import { useLayoutEffect, useRef } from 'react'

/** What Work and Needs you keep when left and come back to. */
// ponytail: memory only, lost on reload; move to history.state if that matters.
export const kept = { open: new Set<string>(), project: '', scroll: { work: 0, needs: 0 } }

/** Keeps the page scroller's place; put the ref on the screen's root. Restores once, when `ready`, unless the pilot moved first. */
export function useKeptScroll(page: keyof typeof kept.scroll, ready: boolean) {
  const ref = useRef<HTMLDivElement>(null)
  const restored = useRef(false)
  const touched = useRef(false)
  useLayoutEffect(() => {
    const main = ref.current?.closest('main')
    if (!main) return
    const touch = () => { touched.current = true }
    const save = () => { if (restored.current || touched.current) kept.scroll[page] = main.scrollTop }
    const moves = ['wheel', 'touchstart', 'pointerdown'] as const
    for (const e of moves) main.addEventListener(e, touch, { passive: true })
    addEventListener('keydown', touch)
    main.addEventListener('scroll', save, { passive: true })
    return () => {
      for (const e of moves) main.removeEventListener(e, touch)
      removeEventListener('keydown', touch)
      main.removeEventListener('scroll', save)
    }
  }, [page])
  useLayoutEffect(() => {
    const main = ref.current?.closest('main')
    if (!ready || restored.current || !main) return
    if (!touched.current) main.scrollTop = kept.scroll[page]
    restored.current = true
  }, [page, ready])
  return ref
}
