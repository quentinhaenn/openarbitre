// Small primitives (Tailwind, native <dialog>). Contrast is verified for the Light theme only (other themes: ST-77, ported as is).
import { CircleDot, Hand, HelpCircle, Lock, ShieldAlert, X, Zap, GitMerge, FlaskConical } from 'lucide-react'
import { useEffect, useId, useRef, useState, type ButtonHTMLAttributes, type ReactNode } from 'react'
import { loadPhase } from './loading.ts'
import { useStore } from './store.tsx'
import { levelOf, type Card as RequestCard } from './card.ts'
import { GREYED, type GreyedId } from './greyed.ts'
import { levelSplit } from './levels.ts'
import { offSentence } from './modules.ts'
import { href } from './route.ts'
import { addTarget, removeTarget } from './settings.ts'

export const cx = (...c: (string | false | null | undefined)[]) => c.filter(Boolean).join(' ')

type BV = 'primary' | 'outline' | 'ghost' | 'danger' | 'risky'
const BTN: Record<BV, string> = {
  primary: 'bg-zinc-900 text-white hover:bg-zinc-800',
  outline: 'border border-zinc-300 bg-white hover:bg-zinc-50',
  ghost: 'text-zinc-700 hover:bg-zinc-100',
  risky: 'bg-rose-700 text-white hover:bg-rose-800',
  danger: 'border border-rose-300 bg-white text-rose-800 hover:bg-rose-50',
}
export function Button({ v = 'outline', size = 'md', className, ...p }: ButtonHTMLAttributes<HTMLButtonElement> & { v?: BV; size?: 'sm' | 'md' | 'icon' }) {
  return (
    <button
      {...p}
      className={cx(
        'inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-md font-medium whitespace-nowrap transition-colors disabled:cursor-not-allowed disabled:opacity-50',
        size === 'sm' ? 'h-7 px-2.5 text-xs' : size === 'icon' ? 'size-8' : 'h-8 px-3 text-sm',
        BTN[v],
        className,
      )}
    />
  )
}

export const Card = ({ className, children, ...p }: { className?: string; children: ReactNode } & React.HTMLAttributes<HTMLDivElement>) => (
  <div {...p} className={cx('rounded-xl border border-zinc-200 bg-white', className)}>
    {children}
  </div>
)

export const CardHead = ({ title, sub, right }: { title: ReactNode; sub?: ReactNode; right?: ReactNode }) => (
  <div className="flex items-center justify-between gap-3 px-4 pt-3.5 pb-2">
    <div>
      <h2 className="text-sm font-semibold text-zinc-900">{title}</h2>
      {sub && <p className="text-xs text-zinc-600">{sub}</p>}
    </div>
    {right}
  </div>
)

/** Sidebar count: red for critical, grey for the rest (levels.ts). Nothing when empty. */
export function LevelCount({ critical, total }: { critical: number; total: number }) {
  const { urgent, rest, label } = levelSplit(critical, total)
  if (!urgent && !rest) return null
  return (
    <span aria-label={label} title={label} className="inline-flex items-center gap-1 text-[11px] font-semibold tabular-nums">
      {urgent > 0 && <span className="inline-flex items-center gap-1 rounded-full bg-rose-600 py-px pr-1.5 pl-1 text-white"><span className="size-1.5 rounded-full bg-white" />{urgent}</span>}
      {rest > 0 && <span className="rounded-full bg-white px-1.5 py-px ring-1 ring-zinc-300">{rest}</span>}
    </span>
  )
}

export const Badge = ({ className, children }: { className?: string; children: ReactNode }) => (
  <span className={cx('inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[11px] font-medium whitespace-nowrap', className ?? 'bg-zinc-100 text-zinc-800')}>{children}</span>
)

const LEVEL = {
  critical: ['bg-rose-700 text-white', ShieldAlert],
  live: ['bg-rose-50 text-rose-800 ring-1 ring-rose-200', Zap],
  merge: ['bg-amber-50 text-amber-900 ring-1 ring-amber-300', GitMerge],
  test: ['bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200', FlaskConical],
  hands: ['bg-violet-50 text-violet-800 ring-1 ring-violet-200', Hand],
  choice: ['bg-sky-50 text-sky-800 ring-1 ring-sky-200', HelpCircle],
} as const
/** Colour never carries the meaning alone: icon and word beside it. */
export function LevelBadge({ c, full }: { c: Pick<RequestCard, 'kind' | 'scope' | 'critical'>; full?: boolean }) {
  const l = levelOf(c)
  const [cls, I] = LEVEL[l.tone]
  return (
    <Badge className={cls}>
      <I className="size-3" aria-hidden />
      {full && l.tone === 'critical' ? 'Critical · Touch ID on every go' : l.label}
    </Badge>
  )
}

/** A modal on the native <dialog>: focus trap, Escape and inert background come with the platform. */
export function Modal({ title, onClose, className, children }: { title: string; onClose: () => void; className?: string; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null)
  const id = useId()
  useEffect(() => {
    const d = ref.current
    d?.showModal()
    // React's autoFocus runs before showModal and is lost: focus the marked field once open.
    d?.querySelector<HTMLElement>('[data-autofocus]')?.focus()
    return () => d?.close()
  }, [])
  return (
    <dialog
      ref={ref}
      aria-labelledby={id}
      onCancel={(e) => {
        e.preventDefault()
        onClose()
      }}
      onClick={(e) => e.target === ref.current && onClose()}
      className={cx('m-0 border-0 bg-transparent p-0 backdrop:bg-zinc-900/30', className)}
    >
      <h2 id={id} className="sr-only">{title}</h2>
      {children}
    </dialog>
  )
}

export function Sheet({ open, onClose, title, children }: { open: boolean; onClose: () => void; title: string; children: ReactNode }) {
  if (!open) return null
  return (
    <Modal title={title} onClose={onClose} className="fixed inset-y-0 right-0 left-auto h-full max-h-none w-[620px] max-w-[92vw]">
      <div className="flex h-full flex-col border-l border-zinc-200 bg-white shadow-2xl">
        <div className="flex h-12 shrink-0 items-center justify-between border-b border-zinc-100 px-5">
          <span className="text-xs font-medium tracking-wide text-zinc-600 uppercase">{title}</span>
          <Button v="ghost" size="icon" aria-label="Close" onClick={onClose}>
            <X className="size-4" />
          </Button>
        </div>
        <div className="flex-1 overflow-y-auto">{children}</div>
      </div>
    </Modal>
  )
}

export const Empty = ({ icon: I = CircleDot, title, sub }: { icon?: typeof CircleDot; title: string; sub?: string }) => (
  <div className="flex flex-col items-center gap-1 px-6 py-10 text-center">
    <I className="mb-1 size-6 text-zinc-500" aria-hidden />
    <p className="font-medium text-zinc-800">{title}</p>
    {sub && <p className="text-xs text-zinc-600">{sub}</p>}
  </div>
)

/** Skeleton while a read is pending; after 20 s a short message and "Retry" (re-reads everything). */
export function Loading() {
  const { reload } = useStore()
  const [stalled, setStalled] = useState(false)
  const [round, setRound] = useState(0)
  useEffect(() => {
    setStalled(false)
    const start = Date.now()
    const t = setInterval(() => setStalled(loadPhase(Date.now() - start) === 'stalled'), 1000)
    return () => clearInterval(t)
  }, [round])
  if (stalled)
    return (
      <div role="alert" className="flex items-center gap-3 px-4 py-4 text-[13px] text-zinc-700">
        <span>This did not load: the server did not answer in time.</span>
        <Button size="sm" onClick={() => (reload(), setRound((n) => n + 1))}>Retry</Button>
      </div>
    )
  return (
    <div aria-busy="true" aria-label="Loading">
      {[0, 1, 2].map((i) => (
        <div key={i} className="mx-4 my-3 h-10 animate-pulse rounded bg-zinc-100" />
      ))}
    </div>
  )
}

/** A compact "⋯" menu: Escape or an outside click closes it, arrows move between items. */
export function MoreMenu({ label, items }: { label: string; items: { label: string; onClick: () => void; disabled?: boolean; title?: string }[] }) {
  const [open, setOpen] = useState(false)
  const box = useRef<HTMLSpanElement>(null)
  useEffect(() => {
    if (!open) return
    const out = (e: MouseEvent) => !box.current?.contains(e.target as Node) && setOpen(false)
    addEventListener('mousedown', out)
    return () => removeEventListener('mousedown', out)
  }, [open])
  const key = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') return setOpen(false)
    const all = [...(box.current?.querySelectorAll<HTMLButtonElement>('[role=menuitem]:not(:disabled)') ?? [])]
    const i = all.indexOf(document.activeElement as HTMLButtonElement)
    if (e.key === 'ArrowDown') (e.preventDefault(), all[(i + 1) % all.length]?.focus())
    if (e.key === 'ArrowUp') (e.preventDefault(), all[(i - 1 + all.length) % all.length]?.focus())
  }
  return (
    <span ref={box} className="relative" onKeyDown={key}>
      <Button size="sm" v="ghost" aria-label={label} aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>⋯</Button>
      {open && (
        <div role="menu" aria-label={label} className="absolute right-0 z-20 mt-1 flex min-w-44 flex-col rounded-md border border-zinc-200 bg-white py-1 shadow-lg">
          {items.map((it) => (
            <button key={it.label} type="button" role="menuitem" disabled={it.disabled} title={it.title} onClick={() => (setOpen(false), it.onClick())} className="cursor-pointer px-3 py-1.5 text-left text-[13px] hover:bg-zinc-100 disabled:cursor-not-allowed disabled:opacity-50">
              {it.label}
            </button>
          ))}
        </div>
      )}
    </span>
  )
}

/** A destructive button that first asks "Really <what>?" inline; `onConfirm` runs on the second click. */
export function ConfirmButton({ label, question, confirmLabel = 'Yes, remove', onConfirm, children }: { label: string; question: string; confirmLabel?: string; onConfirm: () => void; children?: ReactNode }) {
  const [ask, setAsk] = useState(false)
  if (!ask) return <Button size="sm" v="danger" onClick={() => setAsk(true)}>{label}</Button>
  return (
    <span role="group" aria-label={question} className="flex flex-wrap items-center gap-2 text-[13px]">
      <b>{question}</b>
      {children}
      <Button size="sm" v="risky" onClick={() => (setAsk(false), onConfirm())}>{confirmLabel}</Button>
      <Button size="sm" onClick={() => setAsk(false)}>Cancel</Button>
    </span>
  )
}

/** A part with no API yet: greyed, says so, names the story that makes it real. */
export function NotYet({ part, inline, children }: { part: GreyedId; inline?: boolean; children?: ReactNode }) {
  const g = GREYED[part]
  return (
    <div aria-disabled="true" className={cx('rounded-lg border border-dashed border-zinc-300 bg-zinc-50 text-zinc-600 select-none', inline ? 'px-3 py-2 text-[13px]' : 'px-5 py-5')}>
      <p className="flex items-center gap-2 font-medium text-zinc-700">
        <Lock className="size-3.5" aria-hidden />
        {g.title}
        <Badge className="bg-zinc-200 text-zinc-700">Not implemented yet</Badge>
      </p>
      <p className="mt-1 text-xs">
        {g.what} Made real by {g.story}.
      </p>
      {children}
    </div>
  )
}

/** A part whose module is off: says so and links to Settings › Modules; the link never flips by itself (ST-65). */
export const ModuleOff = ({ module, className }: { module: string; className?: string }) => (
  <p className={cx('text-[13px] text-zinc-700', className)}>
    {offSentence(module)} <a className="font-medium text-indigo-700 underline" href={href({ page: 'settings', m: module })}>Turn on</a>
  </p>
)

/** A control that exists in the frame but not in the API: disabled, with the story in its tooltip. */
export const GreyButton = ({ part, children }: { part: GreyedId; children: ReactNode }) => (
  <Button size="sm" disabled title={`Not implemented yet: ${GREYED[part].story}`}>
    {children}
  </Button>
)

export const ago = (ms: number, now = Date.now()) => {
  const m = Math.max(0, Math.round((now - ms) / 60000))
  return m < 1 ? 'just now' : m < 60 ? `${m} min ago` : m < 1440 ? `${Math.round(m / 60)} h ago` : `${Math.round(m / 1440)} d ago`
}

/** A list of unique labels as chips: Enter (or leaving the field) adds the typed text, × removes one. `options` feed a native suggestion list. */
export function ChipInput({ label, values, onChange, tone, clean = (t) => t, onType, options = [], disabled, placeholder }: { label: string; values: string[]; onChange: (v: string[]) => void; tone?: (v: string) => string; clean?: (t: string) => string; onType?: (t: string) => void; options?: string[]; disabled?: boolean; placeholder?: string }) {
  const [draft, setDraft] = useState('')
  const list = useId()
  const add = () => {
    onChange(addTarget(values, clean(draft)))
    setDraft('')
  }
  return (
    <div className="mt-2 flex flex-wrap items-center gap-1.5 rounded-md border border-zinc-300 bg-white p-1.5">
      {values.map((v) => (
        <span key={v} className={cx('inline-flex items-center gap-1 rounded-full py-0.5 pr-1 pl-2.5 text-[13px] ring-1', tone?.(v) ?? 'bg-zinc-100 text-zinc-800 ring-zinc-200')}>
          {v}
          <button type="button" aria-label={`Remove ${v}`} disabled={disabled} onClick={() => onChange(removeTarget(values, v))} className="cursor-pointer rounded-full p-0.5 hover:bg-black/10 disabled:cursor-not-allowed"><X className="size-3" aria-hidden /></button>
        </span>
      ))}
      <input
        aria-label={label}
        list={list}
        value={draft}
        disabled={disabled}
        placeholder={placeholder}
        onChange={(e) => { setDraft(e.target.value); onType?.(e.target.value) }}
        onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); add() } }}
        onBlur={add}
        className="h-7 min-w-40 flex-1 bg-transparent px-1 text-[13px] outline-none"
      />
      <datalist id={list}>{options.map((o) => <option key={o} value={o} />)}</datalist>
    </div>
  )
}

export const Field = ({ label, effect, children }: { label: string; effect: string; children: ReactNode }) => (
  <div className="flex items-center justify-between gap-8 border-t border-zinc-100 px-5 py-4 first:border-t-0">
    <div>
      <p className="font-medium">{label}</p>
      <p className="text-xs text-zinc-600">{effect}</p>
    </div>
    {children}
  </div>
)
