// Small shadcn-style primitives (Tailwind + Radix).
import * as Dialog from '@radix-ui/react-dialog'
import { AlertTriangle, CircleDot, Hand, HelpCircle, ShieldAlert, ShieldCheck, User, X } from 'lucide-react'
import type { ButtonHTMLAttributes, ReactNode } from 'react'
import { projectColor, type Risk, type SessionState } from './data'

export const cx = (...c: (string | false | null | undefined)[]) => c.filter(Boolean).join(' ')

type BV = 'primary' | 'secondary' | 'ghost' | 'danger' | 'outline' | 'risky'
const BTN: Record<BV, string> = {
  primary: 'bg-zinc-900 text-white hover:bg-zinc-800 shadow-sm',
  secondary: 'bg-zinc-100 text-zinc-900 hover:bg-zinc-200',
  outline: 'border border-zinc-200 bg-white hover:bg-zinc-50 shadow-xs',
  ghost: 'hover:bg-zinc-100 text-zinc-600 hover:text-zinc-900',
  risky: 'bg-rose-600 text-white hover:bg-rose-700 shadow-sm',
  danger: 'bg-white border border-rose-200 text-rose-700 hover:bg-rose-50',
}
export function Button({ v = 'outline', size = 'md', className, ...p }: ButtonHTMLAttributes<HTMLButtonElement> & { v?: BV; size?: 'sm' | 'md' | 'icon' }) {
  return <button {...p} className={cx('inline-flex items-center justify-center gap-1.5 whitespace-nowrap rounded-md font-medium transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-indigo-500 focus-visible:outline-offset-2',
    size === 'sm' ? 'h-7 px-2.5 text-xs' : size === 'icon' ? 'size-8' : 'h-8 px-3 text-sm', BTN[v], className)} />
}

export const Card = ({ className, children, ...p }: { className?: string; children: ReactNode } & React.HTMLAttributes<HTMLDivElement>) =>
  <div {...p} className={cx('rounded-xl border border-zinc-200 bg-white shadow-xs', className)}>{children}</div>

export const CardHead = ({ title, sub, right }: { title: ReactNode; sub?: ReactNode; right?: ReactNode }) => (
  <div className="flex items-center justify-between gap-3 px-4 pt-3.5 pb-2">
    <div><h3 className="text-sm font-semibold text-zinc-900">{title}</h3>{sub && <p className="text-xs text-zinc-500">{sub}</p>}</div>{right}
  </div>
)

export const Badge = ({ className, children }: { className?: string; children: ReactNode }) =>
  <span className={cx('inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[11px] font-medium whitespace-nowrap', className ?? 'bg-zinc-100 text-zinc-700')}>{children}</span>

export const RISK: Record<Risk, { label: string; cls: string; bar: string; icon: typeof ShieldAlert }> = {
  high: { label: 'High risk', cls: 'bg-rose-50 text-rose-700 ring-1 ring-rose-200', bar: 'bg-rose-500', icon: ShieldAlert },
  medium: { label: 'Medium risk', cls: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200', bar: 'bg-amber-500', icon: AlertTriangle },
  low: { label: 'Low risk', cls: 'bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200', bar: 'bg-emerald-500', icon: ShieldCheck },
  hands: { label: 'By hand', cls: 'bg-violet-50 text-violet-700 ring-1 ring-violet-200', bar: 'bg-violet-500', icon: Hand },
  choice: { label: 'Your choice', cls: 'bg-sky-50 text-sky-700 ring-1 ring-sky-200', bar: 'bg-sky-500', icon: HelpCircle },
  mine: { label: 'Your task', cls: 'bg-zinc-100 text-zinc-700 ring-1 ring-zinc-200', bar: 'bg-zinc-400', icon: User },
}
export function RiskBadge({ risk }: { risk: Risk }) {
  const r = RISK[risk]; const I = r.icon
  return <Badge className={r.cls}><I className="size-3" />{r.label}</Badge>
}

export const ProjectTag = ({ p }: { p: string | null }) => (
  <span className="inline-flex items-center gap-1.5 text-xs text-zinc-600 whitespace-nowrap"><span className={cx('size-2 rounded-sm', projectColor(p))} />{p ?? 'No project'}</span>
)

export const SESSION_STATE: Record<SessionState, { label: string; dot: string; cls: string }> = {
  permission: { label: 'Waiting for your permission', dot: 'bg-amber-500', cls: 'text-amber-800 bg-amber-50 ring-1 ring-amber-200' },
  silent: { label: 'Silent', dot: 'bg-rose-500', cls: 'text-rose-700 bg-rose-50 ring-1 ring-rose-200' },
  waiting: { label: 'Waiting for your answer', dot: 'bg-amber-500', cls: 'text-amber-800 bg-amber-50 ring-1 ring-amber-200' },
  working: { label: 'Working', dot: 'bg-emerald-500 animate-pulse', cls: 'text-emerald-700 bg-emerald-50 ring-1 ring-emerald-200' },
  idle: { label: 'Idle', dot: 'bg-zinc-400', cls: 'text-zinc-600 bg-zinc-100 ring-1 ring-zinc-200' },
  finished: { label: 'Finished', dot: 'bg-sky-500', cls: 'text-sky-700 bg-sky-50 ring-1 ring-sky-200' },
}
export const StateBadge = ({ s }: { s: SessionState }) => <Badge className={SESSION_STATE[s].cls}><span className={cx('size-1.5 rounded-full', SESSION_STATE[s].dot)} />{SESSION_STATE[s].label}</Badge>

export function Sheet({ open, onClose, title, children, width = 'w-[560px]' }: { open: boolean; onClose: () => void; title: string; children: ReactNode; width?: string }) {
  return (
    <Dialog.Root open={open} onOpenChange={(o) => !o && onClose()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-zinc-900/20 anim-fade" />
        <Dialog.Content aria-describedby={undefined} onOpenAutoFocus={(e) => e.preventDefault()} className={cx('fixed right-0 top-0 z-50 flex h-full max-w-[92vw] flex-col border-l border-zinc-200 bg-white shadow-2xl anim-slide outline-none', width)}>
          <div className="flex h-12 items-center justify-between border-b border-zinc-100 px-5">
            <Dialog.Title className="text-xs font-medium uppercase tracking-wide text-zinc-500">{title}</Dialog.Title>
            <Dialog.Close asChild><Button v="ghost" size="icon" aria-label="Close"><X className="size-4" /></Button></Dialog.Close>
          </div>
          <div className="flex-1 overflow-y-auto">{children}</div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}

export const Empty = ({ icon: I = CircleDot, title, sub }: { icon?: typeof CircleDot; title: string; sub?: string }) => (
  <div className="flex flex-col items-center gap-1 px-6 py-10 text-center"><I className="mb-1 size-6 text-zinc-300" /><p className="font-medium text-zinc-700">{title}</p>{sub && <p className="text-xs text-zinc-500">{sub}</p>}</div>
)

export const ago = (min: number) => min < 60 ? `${min} min ago` : `${Math.round(min / 60)} h ago`
export const hm = (h: number) => `${Math.floor(h)}:${String(Math.round((h % 1) * 60)).padStart(2, '0')}`
