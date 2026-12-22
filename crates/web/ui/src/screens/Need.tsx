// One entry of Needs you: what it is, what it asks, on what, what acting and waiting do, how to act (ST-226).
import { ClipboardCheck, FileText, GitPullRequest, Hand, KeyRound, ListChecks, MailQuestion, Scale, Unplug, type LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import { NATURE_WORDS, type Nature, type Need } from '../needs.ts'
import { Badge, cx } from '../ui.tsx'

const UNBLOCK = 'bg-attention/10 text-attention ring-1 ring-attention/40'
const READ = 'bg-action/10 text-action ring-1 ring-action/40'
const CHOOSE = 'bg-hover text-ink ring-1 ring-line-strong'
const LOOK: Record<Nature, [LucideIcon, string]> = {
  authorization: [KeyRound, UNBLOCK],
  pr_review: [GitPullRequest, READ],
  spec: [FileText, READ],
  plan: [ListChecks, READ],
  step: [ClipboardCheck, READ],
  arbitration: [Scale, CHOOSE],
  intervention: [Unplug, 'bg-error/10 text-error ring-1 ring-error/40'],
  delivery: [MailQuestion, UNBLOCK],
  by_hand: [Hand, CHOOSE],
}

export function NeedEntry({ need, critical, production, reasons, project, item, link, children }: { need: Need; critical?: boolean; production?: boolean; reasons?: string[]; project: string; item?: { text: string; href?: string }; link?: { label: string; href: string } | null; children?: ReactNode }) {
  const [Icon, tone] = LOOK[need.nature]
  // Why the entry is there: its reasons, else the served fact (ST-232 R-3).
  const why = reasons?.length ? reasons.join(' · ') : need.fact
  // A fact of several lines (one per blocked task) is shown whole.
  const clamp = (text: string) => (text.includes('\n') ? 'whitespace-pre-line' : 'line-clamp-3')
  return (
    <article data-nature={need.nature} className="px-4 py-3">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div className="min-w-0 flex-1 basis-72">
          <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-soft">
            <Badge className={tone}><Icon className="size-3.5" aria-hidden />{NATURE_WORDS[need.nature]}</Badge>
            {critical && <Badge className="bg-error text-on-status">Critical</Badge>}
            {production && <Badge className={UNBLOCK}>Production</Badge>}
            <span className="min-w-0 break-words">
              {project}
              {item && <> · {item.href ? <a className="inline-flex min-h-11 items-center underline md:min-h-0" href={item.href}>{item.text}</a> : item.text}</>}
            </span>
          </p>
          <h3 className="mt-1.5 line-clamp-4 text-base font-medium break-words text-ink">{need.question}</h3>
          {why && <p data-why className={cx('mt-0.5 text-sm break-words text-ink', clamp(why))}>{why}</p>}
          {need.fact && why !== need.fact && <p className={cx('mt-0.5 text-sm break-words text-soft', clamp(need.fact))}>{need.fact}</p>}
          {(need.act || need.wait) && (
            <dl className="mt-1 grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 text-sm">
              {need.act && <><dt className="text-soft">If you act</dt><dd>{need.act}</dd></>}
              {need.wait && <><dt className="text-soft">If you wait</dt><dd>{need.wait}</dd></>}
            </dl>
          )}
        </div>
        {link && <a className="inline-flex min-h-11 shrink-0 items-center rounded-md border border-line-strong bg-surface px-3 text-sm font-medium hover:bg-page md:min-h-8" href={link.href}>{link.label}</a>}
      </div>
      {children}
    </article>
  )
}
