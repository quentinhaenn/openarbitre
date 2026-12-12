import React, { useState, useEffect, useMemo } from 'react';
import {
  ShieldAlert,
  Fingerprint,
  GitPullRequest,
  GitMerge,
  Network,
  Inbox,
  LayoutDashboard,
  Map as MapIcon,
  Settings,
  Terminal,
  Search,
  Plus,
  Check,
  X,
  AlertTriangle,
  ChevronRight,
  ChevronDown,
  Command,
  Sun,
  Moon,
  Calendar,
  FileCode,
  CheckCircle2,
  XCircle,
  FolderGit2,
  RefreshCw,
  Bell,
  List,
  Share2,
  CheckCheck,
  Sparkles,
} from 'lucide-react';

// ============================================================================
// MOCK DATA (Arbitre v2 Domain)
// ============================================================================

const PROJECTS = [
  { id: 'openarbitre', name: 'openarbitre', env: 'personal', repo: 'me/openarbitre', stories: 4 },
  { id: 'acme-billing', name: 'acme-billing', env: 'employer', repo: 'acme/billing', stories: 3 },
  { id: 'acme-auth', name: 'acme-auth', env: 'employer', repo: 'acme/auth', stories: 2 },
];

const INITIAL_NEEDS = [
  {
    id: 'g-prod-01',
    kind: 'authorize',
    critical: true,
    env: 'employer',
    project: 'acme-billing',
    title: 'Deploy billing-worker v2.14 to production',
    subtitle: 'agents.gesture.grant · target: Production · by agent:sess-8a2f',
    detail: 'All 14 C-TDD checks PASS. 0 untouched callers outside crate.',
    status: 'open',
  },
  {
    id: 'q-d6de3944',
    kind: 'kg_question',
    critical: false,
    env: 'personal',
    project: 'openarbitre',
    title: 'Merge conflict: cycle on derives_from (d1 ↔ d2)',
    subtitle: 'arbitre.kg.question · raised by system · 2 devices merged',
    detail: 'd1 ("diff consumes codegraph index") and d2 ("read git trees in memory") form a cycle after sync.',
    status: 'open',
  },
  {
    id: 'ph-st151',
    kind: 'plan_review',
    critical: false,
    env: 'personal',
    project: 'openarbitre',
    title: 'ST-151 — Review Decision-Diff UI plan ready',
    subtitle: 'agents.chantier.decide · phase: plan · zone: Std',
    detail: '3 tasks covering Prs.tsx decision cards, diff.review inline reason, and stale_reviews banner.',
    status: 'open',
  },
  {
    id: 'g-dec-09',
    kind: 'decision',
    critical: false,
    env: 'employer',
    project: 'acme-auth',
    title: 'Token rotation strategy for legacy OAuth clients',
    subtitle: 'arbitre.item.choose · options: Graceful 24h | Hard cutoff',
    detail: 'Agent reviewer flagged 2 active clients still using v1 refresh flow.',
    status: 'open',
  },
];

const INITIAL_PRS = [
  {
    id: 'acme/billing#142',
    title: 'Enforce margin floor & discount refusal rules (ST-149)',
    env: 'employer',
    project: 'acme-billing',
    author: 'agent:codeur-3',
    head: '8f3a91c',
    checks: 'pass',
    impact: { untouched_callers: 3, tests: 5 },
    stale_reviews: [
      {
        decision: 'public_api:src/pricing.rs',
        state: 'accepted',
        digest: '4a19e80b',
        head: '6c10d2a',
        reason: 'Looks good on v1 signature',
      },
    ],
    decisions: [
      {
        id: 'public_api:src/pricing.rs',
        category: 'public_api',
        summary: 'Changes `quote_price()` return type to `Result<Money, PricingError>`',
        risk: 'High',
        coverage: 'Respects',
        digest: 'c25d1cac7605eae7',
        files: ['src/pricing.rs', 'src/api.rs'],
        review: 'to_review',
        reason: '',
      },
      {
        id: 'dependency:Cargo.toml:rust_decimal',
        category: 'dependency',
        summary: 'Adds `rust_decimal = "1.36"` (no IEEE floats for margin math)',
        risk: 'Medium',
        coverage: 'Uncovered',
        digest: 'fb44358cbd9f53b5',
        files: ['Cargo.toml'],
        review: 'accepted',
        reason: '',
      },
      {
        id: 'config:zones.toml',
        category: 'config',
        summary: 'Adds `src/pricing.rs` to zone `Full`',
        risk: 'Low',
        coverage: 'Respects',
        digest: '91ab0021f44c8e12',
        files: ['.ctdd/stories/ST-149/zones.toml'],
        review: 'accepted',
        reason: '',
      },
    ],
  },
  {
    id: 'me/openarbitre#412',
    title: 'ST-144: Terminal long-poll (25s) and zombie reaping',
    env: 'personal',
    project: 'openarbitre',
    author: 'agent:codeur-1',
    head: '436e034',
    checks: 'pass',
    impact: { untouched_callers: 1, tests: 12 },
    stale_reviews: [],
    decisions: [
      {
        id: 'public_api:crates/cli/src/serve/terminal.rs',
        category: 'public_api',
        summary: 'Adds `Term::park(from, wait, respond)` using self-pipe wake',
        risk: 'Medium',
        coverage: 'Respects',
        digest: 'a2ea8669f64e94ea',
        files: ['crates/cli/src/serve/terminal.rs'],
        review: 'accepted',
        reason: '',
      },
      {
        id: 'behavior:crates/cli/src/serve/terminal_route.rs',
        category: 'behavior',
        summary: 'Accepts `wait` 0..=25000ms on `/api/terminal/<id>/out`',
        risk: 'Low',
        coverage: 'Respects',
        digest: '6c3550574c7376d1',
        files: ['crates/cli/src/serve/terminal_route.rs'],
        review: 'to_review',
        reason: '',
      },
    ],
  },
];

const STORIES = [
  {
    id: 'ST-150',
    title: 'Cockpit shell, Touch ID presence & daily override',
    env: 'personal',
    project: 'openarbitre',
    phaseIndex: 6,
    phaseName: 'code',
    tier: { level: 1, model: 'Haiku', note: 'Tier 1 · Haiku' },
    verdicts: [
      { id: 'INV-01', status: 'PASS', detail: '14/10' },
      { id: 'REF-04', status: 'PASS', detail: '12/10' },
    ],
    gantt: { start: 10, done: 35, forecast: 15, milestone: 'v2 Cockpit' },
  },
  {
    id: 'ST-151',
    title: 'Review Decision-Diff UI & inline diff.review',
    env: 'personal',
    project: 'openarbitre',
    phaseIndex: 4,
    phaseName: 'plan',
    tier: { level: 2, model: 'Sonnet', note: 'Tier 2 · Sonnet' },
    verdicts: [{ id: 'TR-01', status: 'VACUOUS', detail: '2/10' }],
    gantt: { start: 30, done: 15, forecast: 30, milestone: 'v2 Cockpit' },
  },
  {
    id: 'BILL-88',
    title: 'Multi-currency margin floor & refusal codes',
    env: 'employer',
    project: 'acme-billing',
    phaseIndex: 6,
    phaseName: 'code',
    tier: { level: 3, model: 'Opus', note: 'Tier 3 · Opus · Escalated 3/9' },
    verdicts: [
      { id: 'INV-01', status: 'PASS', detail: '18/10' },
      { id: 'POL-01', status: 'DRIFT', detail: 'law changed' },
    ],
    gantt: { start: 5, done: 45, forecast: 20, milestone: 'Q4 Billing' },
  },
  {
    id: 'AUTH-19',
    title: 'WebAuthn signCount replay guard',
    env: 'employer',
    project: 'acme-auth',
    phaseIndex: 7,
    phaseName: 'review',
    tier: { level: 2, model: 'Sonnet', note: 'Tier 2 · Sonnet' },
    verdicts: [
      { id: 'REF-01', status: 'PASS', detail: '11/10' },
      { id: 'TMP-01', status: 'PASS', detail: '10/10' },
    ],
    gantt: { start: 15, done: 55, forecast: 10, milestone: 'Q4 Security' },
  },
];

const LAWS_SUMMARY = [
  {
    domain: 'pricing',
    env: 'employer',
    project: 'acme-billing',
    rigor: 'Full',
    hash: 'c95f9174',
    rules: [
      { id: 'INV-01', title: 'Margin floor', status: 'PASS', hits: '18/10' },
      { id: 'REF-01', title: 'No discount above half', status: 'PASS', hits: '12/10' },
      { id: 'POL-01', title: 'Pilot rules production', status: 'DRIFT', hits: 'compile needed' },
    ],
  },
  {
    domain: 'chantier',
    env: 'personal',
    project: 'openarbitre',
    rigor: 'Full',
    hash: 'a2ea8669',
    rules: [
      { id: 'TR-01', title: 'Life of the phases of a work item', status: 'VACUOUS', hits: '2/10' },
      { id: 'REF-04', title: 'Note at most 500 characters', status: 'PASS', hits: '12/10' },
    ],
  },
];

const KG_NODES = [
  {
    id: 'd1',
    cls: 'Decision',
    polarity: null,
    env: 'personal',
    project: 'openarbitre',
    statement: 'Decision-Diff consumes the persistent codegraph index keyed by Git blob SHA.',
    by: 'pilot',
    freshness: 'fresh',
    anchors: ['sym:core:rust:arbitre_diff::zones::Zones::union'],
    relations: [
      { dir: 'in', rel: 'derives_from', target: 'd2', targetTitle: 'Read git trees in memory, no temp worktrees' },
      { dir: 'out', rel: 'concerns', target: 'c1', targetTitle: 'One source of truth per fact' },
    ],
  },
  {
    id: 'd2',
    cls: 'Decision',
    polarity: null,
    env: 'personal',
    project: 'openarbitre',
    statement: 'Read git trees in memory; never spawn temporary worktrees during diff.summarize.',
    by: 'pilot',
    freshness: 'fresh',
    anchors: ['file:core:crates/diff/src/checkout.rs'],
    relations: [
      { dir: 'out', rel: 'derives_from', target: 'd1', targetTitle: 'Decision-Diff consumes codegraph index' },
      { dir: 'in', rel: 'motivates', target: 'f1', targetTitle: 'with_checkout leaves orphan worktrees on crash' },
    ],
  },
  {
    id: 'f1',
    cls: 'Finding',
    polarity: 'negative',
    env: 'personal',
    project: 'openarbitre',
    statement: 'with_checkout leaves temporary worktrees on disk when a worker times out.',
    by: 'agent:sess-4',
    freshness: 'to_recheck',
    anchors: ['sym:core:rust:arbitre_diff::checkout::with_checkout'],
    relations: [
      { dir: 'out', rel: 'motivates', target: 'd2', targetTitle: 'Read git trees in memory, no temp worktrees' },
    ],
  },
  {
    id: 'c1',
    cls: 'Convention',
    polarity: null,
    env: 'personal',
    project: null,
    statement: 'One source of truth per fact: referenced entities (code, plan, specs) are never copied into KG.',
    by: 'pilot',
    freshness: 'fresh',
    anchors: ['file:core:crates/cli/src/serve/gate.rs'],
    relations: [
      { dir: 'in', rel: 'concerns', target: 'd1', targetTitle: 'Decision-Diff consumes codegraph index' },
    ],
  },
  {
    id: 'h1',
    cls: 'Hypothesis',
    polarity: 'negative',
    env: 'employer',
    project: 'acme-billing',
    statement: 'Hub nodes in billing graph could make naive 2-hop reads blow the 20k byte prompt budget.',
    by: 'agent:sess-9',
    freshness: 'unresolved',
    anchors: ['file:billing:src/pricing.rs'],
    relations: [
      { dir: 'out', rel: 'about', target: 'd3', targetTitle: 'Use lazy cursor best-first search for context_for' },
    ],
  },
  {
    id: 'd3',
    cls: 'Decision',
    polarity: null,
    env: 'employer',
    project: 'acme-billing',
    statement: 'Use lazy cursor best-first search so high-degree nodes only pay for the top-k budget.',
    by: 'pilot',
    freshness: 'fresh',
    anchors: ['file:billing:src/pricing.rs'],
    relations: [
      { dir: 'in', rel: 'about', target: 'h1', targetTitle: 'Hub nodes could blow prompt budget' },
    ],
  },
  {
    id: 'q-d6de3944',
    cls: 'Question',
    polarity: null,
    env: 'personal',
    project: 'openarbitre',
    statement: 'Merged writes broke acyclic constraint of derives_from: d1 -> d2 and d2 -> d1.',
    by: 'system',
    freshness: 'fresh',
    anchors: [],
    relations: [
      { dir: 'out', rel: 'raises', target: 'd1', targetTitle: 'Decision-Diff consumes codegraph index' },
      { dir: 'out', rel: 'raises', target: 'd2', targetTitle: 'Read git trees in memory' },
    ],
  },
  {
    id: 'con1',
    cls: 'Concept',
    polarity: null,
    env: 'personal',
    project: null,
    statement: 'Presence Window: short-lived Touch ID authenticated session carrying X-Arbitre-Presence.',
    by: 'pilot',
    freshness: 'fresh',
    anchors: ['file:core:crates/cli/src/serve/presence.rs'],
    relations: [
      { dir: 'in', rel: 'defines', target: 'c1', targetTitle: 'One source of truth per fact' },
    ],
  },
  {
    id: 'd4',
    cls: 'Decision',
    polarity: null,
    env: 'personal',
    project: 'openarbitre',
    statement: 'Legacy v1 memory asserted notes via flat FTS5 without typed relations.',
    by: 'pilot',
    freshness: 'fresh',
    anchors: [],
    relations: [
      { dir: 'in', rel: 'supersedes', target: 'd1', targetTitle: 'Decision-Diff consumes codegraph index' },
      { dir: 'out', rel: 'contradicts', target: 'c1', targetTitle: 'One source of truth per fact' },
    ],
  },
];

const INITIAL_INBOX = [
  {
    id: 'in-1',
    env: 'personal',
    text: 'Terminal dock polls every 80ms even when hidden',
    proposedText: 'Switch TerminalDock to ST-144 long-poll (wait: 25000ms) and pause when collapsed',
    proposedStatus: 'story',
    proposedGroup: 'ui-polish',
    status: 'new',
  },
  {
    id: 'in-2',
    env: 'employer',
    text: 'Add retry jitter on Stripe webhook timeout',
    proposedText: 'Add exponential backoff + jitter on Stripe webhook handler',
    proposedStatus: 'backlog',
    proposedGroup: 'billing-resilience',
    status: 'new',
  },
  {
    id: 'in-3',
    env: 'personal',
    text: 'Duplicate CSSStyleSheet leak in xtermCsp.ts',
    proposedText: 'Clean up adoptedStyleSheets on unmount in xtermCsp.ts',
    proposedStatus: 'backlog',
    proposedGroup: 'ui-polish',
    status: 'new',
  },
];

const TIMELINE_EVENTS = [
  { id: 't1', startH: 9.5, durH: 1.0, time: '09:30', dur: '1h', title: 'Architecture Sync (Google Cal)', kind: 'meeting', env: 'employer' },
  { id: 't2', startH: 10.5, durH: 2.0, time: '10:30', dur: '2h', title: 'Deep Work: BILL-88 Margin Floor', kind: 'focus', env: 'employer' },
  { id: 't3', startH: 14.0, durH: 0.75, time: '14:00', dur: '45m', title: '1:1 Staff Eng (Google Cal)', kind: 'meeting', env: 'employer' },
  { id: 't4', startH: 15.0, durH: 1.5, time: '15:00', dur: '1h30', title: 'PR Review: acme/billing#142', kind: 'focus', env: 'employer' },
  { id: 't5', startH: 18.5, durH: 1.5, time: '18:30', dur: '1h30', title: 'Focus: OpenArbitre Cockpit v2', kind: 'focus', env: 'personal' },
];

const WEEK_DAYS = [
  { day: 'Mon', date: 'Dec 7', empCap: 360, empUsed: 330, perCap: 120, perUsed: 90 },
  { day: 'Tue', date: 'Dec 8', empCap: 360, empUsed: 300, perCap: 120, perUsed: 120 },
  { day: 'Wed', date: 'Dec 9', empCap: 360, empUsed: 240, perCap: 120, perUsed: 60 },
  { day: 'Thu', date: 'Dec 10', empCap: 360, empUsed: 360, perCap: 120, perUsed: 90 },
  { day: 'Fri', date: 'Dec 11', empCap: 270, empUsed: 210, perCap: 90, perUsed: 90, today: true },
  { day: 'Sat', date: 'Dec 12', empCap: 0, empUsed: 0, perCap: 180, perUsed: 60 },
  { day: 'Sun', date: 'Dec 13', empCap: 0, empUsed: 0, perCap: 180, perUsed: 0 },
];

const INITIAL_RECURRING_BLOCKS = [
  { id: 'rb-1', name: 'lunch', title: 'Lunch break', minutes: 60, days: 'weekdays', env: 'employer' },
  { id: 'rb-2', name: 'standup-buffer', title: 'Morning triage', minutes: 30, days: 'weekdays', env: 'employer' },
  { id: 'rb-3', name: 'run', title: 'Evening run', minutes: 45, days: 'mon,wed,fri', env: 'personal' },
];

const SYNC_PREVIEW_OPS = [
  { op: 'create', env: 'employer', key: '2026-12-11/bill-88/employer', title: 'Deep Work: BILL-88 Margin Floor', window: '10:30–12:30' },
  { op: 'update', env: 'employer', key: '2026-12-11/daily/employer', title: 'Small tasks (employer)', window: '15:00–16:30' },
  { op: 'create', env: 'personal', key: '2026-12-11/st-150/personal', title: 'Focus: OpenArbitre Cockpit v2', window: '18:30–20:00' },
  { op: 'delete', env: 'personal', key: '2026-12-11/daily', title: 'Legacy unscoped daily block', window: '18:00–18:30' },
];

const INITIAL_NOTIFICATIONS = [
  {
    id: 'n-1',
    severity: 'critical',
    title: 'Critical target waiting',
    detail: 'Deploy billing-worker v2.14 to production needs Touch ID.',
    time: '2m ago',
    unread: true,
    targetView: 'cockpit',
  },
  {
    id: 'n-2',
    severity: 'warn',
    title: 'Escalation exhausted (cap_reached)',
    detail: 'BILL-88 codeur reached Tier 3 (3/9 failed passes). Arbitration needed.',
    time: '14m ago',
    unread: true,
    targetView: 'roadmap',
  },
  {
    id: 'n-3',
    severity: 'warn',
    title: 'Merge conflict Question raised by system',
    detail: 'Cycle on derives_from between d1 and d2 after multi-device sync.',
    time: '41m ago',
    unread: true,
    targetView: 'knowledge',
    targetKgId: 'q-d6de3944',
  },
  {
    id: 'n-4',
    severity: 'warn',
    title: 'C-TDD SPEC_DRIFT / VACUOUS',
    detail: 'POL-01 drifted in acme-billing; TR-01 has 2/10 activations.',
    time: '1h ago',
    unread: false,
    targetView: 'roadmap',
  },
  {
    id: 'n-5',
    severity: 'info',
    title: 'Quota entered Economy mode',
    detail: '5h window crossed 75% — closed codeur tasks lowered to Tier 1.',
    time: '2h ago',
    unread: false,
    targetView: 'settings',
  },
];

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

const fmtMins = (m) => {
  const h = Math.floor(m / 60);
  const r = m % 60;
  return r === 0 ? `${h}h` : `${h}h${String(r).padStart(2, '0')}`;
};

export default function App() {
  // Global Shell State
  const [dark, setDark] = useState(true);
  const [envFilter, setEnvFilter] = useState('all'); // 'all' | 'employer' | 'personal'
  const [projectFilter, setProjectFilter] = useState(null);
  const [quotaIdx, setQuotaIdx] = useState(0); // 0: Normal, 1: Economy, 2: Reserve
  const [pilotUnlocked, setPilotUnlocked] = useState(true);
  const [activeView, setActiveView] = useState('cockpit');
  const [projectsExpanded, setProjectsExpanded] = useState(true);
  const [terminalOpen, setTerminalOpen] = useState(false);
  const [captureOpen, setCaptureOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [toast, setToast] = useState(null);

  // Notifications State
  const [notifOpen, setNotifOpen] = useState(false);
  const [notifUnreadOnly, setNotifUnreadOnly] = useState(false);
  const [notifications, setNotifications] = useState(INITIAL_NOTIFICATIONS);

  // Domain Interactive State
  const [needs, setNeeds] = useState(INITIAL_NEEDS);
  const [capacity, setCapacity] = useState({
    employer: { base: 360, today: 270, overridden: true },
    personal: { base: 120, today: 90, overridden: false },
  });

  // Agenda State
  const [agendaMode, setAgendaMode] = useState('day'); // 'day' | 'week'
  const [syncDrawerOpen, setSyncDrawerOpen] = useState(false);
  const [recurringBlocks] = useState(INITIAL_RECURRING_BLOCKS);

  // Review State
  const [prs, setPrs] = useState(INITIAL_PRS);
  const [selectedPrId, setSelectedPrId] = useState(INITIAL_PRS[0].id);
  const [rejectingId, setRejectingId] = useState(null);
  const [rejectReason, setRejectReason] = useState('');

  // Roadmap State
  const [roadmapTab, setRoadmapTab] = useState('left'); // 'left' | 'gantt' | 'laws'

  // Knowledge State
  const [kgSearch, setKgSearch] = useState('');
  const [kgClass, setKgClass] = useState('All');
  const [kgScope, setKgScope] = useState('all'); // 'all' | 'env_only' | project id
  const [kgViewMode, setKgViewMode] = useState('graph'); // 'graph' | 'list'
  const [selectedKgId, setSelectedKgId] = useState('d1');

  // Inbox State
  const [inbox, setInbox] = useState(INITIAL_INBOX);
  const [selectedInboxIdx, setSelectedInboxIdx] = useState(0);
  const [captureText, setCaptureText] = useState('');

  // Settings (Router & Tiers) State
  const [tiers, setTiers] = useState({
    1: { model: 'haiku', effort: 'medium' },
    2: { model: 'sonnet', effort: 'medium' },
    3: { model: 'opus', effort: 'medium' },
  });
  const [pins, setPins] = useState([
    { role: 'devil-advocate', model: 'opus', effort: 'medium' },
    { role: 'setup', model: 'sonnet', effort: 'medium' },
  ]);

  // Terminal State
  const [termLines, setTermLines] = useState([
    '$ arbitre law verify --domain pricing',
    'INV-01 PASS (14 hits, 2/2 examples)',
    'REF-01 PASS (12 hits, 2/2 examples)',
    '$ _',
  ]);
  const [termInput, setTermInput] = useState('');

  const quotaPresets = [
    { h5: 68, d7: 42, mode: 'Normal' },
    { h5: 78, d7: 42, mode: 'Economy' },
    { h5: 92, d7: 42, mode: 'Reserve' },
  ];
  const quota = quotaPresets[quotaIdx];

  const notify = (msg, tone = 'info') => {
    setToast({ msg, tone });
  };

  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => setToast(null), 3200);
    return () => clearTimeout(t);
  }, [toast]);

  // Filtering helpers
  const matchesScope = (item) => {
    if (envFilter !== 'all' && item.env && item.env !== envFilter) return false;
    if (projectFilter && item.project && item.project !== projectFilter) return false;
    return true;
  };

  const filteredNeeds = useMemo(
    () => needs.filter((n) => n.status === 'open' && matchesScope(n)),
    [needs, envFilter, projectFilter]
  );

  const filteredPrs = useMemo(
    () => prs.filter(matchesScope),
    [prs, envFilter, projectFilter]
  );

  const filteredStories = useMemo(
    () => STORIES.filter(matchesScope),
    [envFilter, projectFilter]
  );

  const filteredLaws = useMemo(
    () => LAWS_SUMMARY.filter(matchesScope),
    [envFilter, projectFilter]
  );

  const filteredInbox = useMemo(
    () => inbox.filter((i) => i.status === 'new' && (envFilter === 'all' || i.env === envFilter)),
    [inbox, envFilter]
  );

  const filteredTimeline = useMemo(
    () => TIMELINE_EVENTS.filter((e) => envFilter === 'all' || e.env === envFilter),
    [envFilter]
  );

  const filteredKg = useMemo(() => {
    return KG_NODES.filter((n) => {
      if (envFilter !== 'all' && n.env !== envFilter) return false;
      if (projectFilter && n.project && n.project !== projectFilter) return false;
      if (kgScope === 'env_only' && n.project !== null) return false;
      if (kgScope !== 'all' && kgScope !== 'env_only') {
        const proj = PROJECTS.find((p) => p.id === kgScope);
        if (proj) {
          const sameProj = n.project === proj.id;
          const inheritedEnv = n.project === null && n.env === proj.env;
          if (!sameProj && !inheritedEnv) return false;
        }
      }
      if (kgClass !== 'All' && n.cls !== kgClass) return false;
      if (kgSearch.trim()) {
        const q = kgSearch.toLowerCase();
        return (
          n.statement.toLowerCase().includes(q) ||
          n.id.toLowerCase().includes(q) ||
          n.cls.toLowerCase().includes(q)
        );
      }
      return true;
    });
  }, [envFilter, projectFilter, kgScope, kgClass, kgSearch]);

  // Global keyboard shortcuts (Cmd+K, F, j/k in Inbox)
  useEffect(() => {
    const onKey = (e) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((v) => !v);
        return;
      }
      if (e.key === 'Escape') {
        setPaletteOpen(false);
        setCaptureOpen(false);
        setNotifOpen(false);
        setSyncDrawerOpen(false);
        setRejectingId(null);
        return;
      }
      const tag = e.target?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select') return;

      if (e.key.toLowerCase() === 'f') {
        e.preventDefault();
        setCaptureOpen(true);
      } else if (activeView === 'inbox') {
        if (e.key === 'j') {
          setSelectedInboxIdx((i) => Math.min(i + 1, Math.max(0, filteredInbox.length - 1)));
        } else if (e.key === 'k') {
          setSelectedInboxIdx((i) => Math.max(0, i - 1));
        }
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [activeView, filteredInbox.length]);

  const selectedPr = filteredPrs.find((p) => p.id === selectedPrId) || filteredPrs[0] || prs[0];
  const selectedKg = KG_NODES.find((n) => n.id === selectedKgId) || filteredKg[0] || KG_NODES[0];

  const unreadNotifs = notifications.filter((n) => n.unread).length;
  const visibleNotifs = notifUnreadOnly
    ? notifications.filter((n) => n.unread)
    : notifications;

  // Build ego-graph data (center + hop-1 + hop-2) for SVG visualization
  const egoGraph = useMemo(() => {
    if (!selectedKg) return { center: null, hop1: [], hop2: [], edges: [] };
    const byId = Object.fromEntries(KG_NODES.map((n) => [n.id, n]));
    const hop1ById = {};
    const edges = [];

    selectedKg.relations.forEach((r) => {
      if (byId[r.target]) {
        hop1ById[r.target] = byId[r.target];
        edges.push({
          from: r.dir === 'out' ? selectedKg.id : r.target,
          to: r.dir === 'out' ? r.target : selectedKg.id,
          rel: r.rel,
        });
      }
    });
    KG_NODES.forEach((n) => {
      if (n.id === selectedKg.id) return;
      n.relations.forEach((r) => {
        if (r.target === selectedKg.id) {
          hop1ById[n.id] = n;
          const from = r.dir === 'out' ? n.id : selectedKg.id;
          const to = r.dir === 'out' ? selectedKg.id : n.id;
          if (!edges.some((e) => e.from === from && e.to === to && e.rel === r.rel)) {
            edges.push({ from, to, rel: r.rel });
          }
        }
      });
    });

    const hop1 = Object.values(hop1ById);
    const hop2ById = {};
    hop1.forEach((h1) => {
      h1.relations.forEach((r) => {
        if (r.target !== selectedKg.id && !hop1ById[r.target] && byId[r.target]) {
          hop2ById[r.target] = byId[r.target];
          const from = r.dir === 'out' ? h1.id : r.target;
          const to = r.dir === 'out' ? r.target : h1.id;
          if (!edges.some((e) => e.from === from && e.to === to && e.rel === r.rel)) {
            edges.push({ from, to, rel: r.rel });
          }
        }
      });
    });

    return {
      center: selectedKg,
      hop1,
      hop2: Object.values(hop2ById),
      edges,
    };
  }, [selectedKg]);

  // Actions
  const requirePilot = (actionLabel) => {
    if (!pilotUnlocked) {
      notify(`Touch ID required for "${actionLabel}" — click the Presence chip to unlock.`, 'warn');
      return false;
    }
    return true;
  };

  const handleNeedAction = (id, verb) => {
    if (!requirePilot(verb)) return;
    setNeeds((prev) => prev.map((n) => (n.id === id ? { ...n, status: 'done' } : n)));
    notify(`${verb} applied on ${id} (X-Arbitre-Presence verified).`, 'ok');
  };

  const adjustTodayCapacity = (env, delta) => {
    setCapacity((prev) => {
      const cur = prev[env];
      const next = Math.max(0, Math.min(720, cur.today + delta));
      return {
        ...prev,
        [env]: { ...cur, today: next, overridden: next !== cur.base },
      };
    });
    notify(`Updated 2026-12-11 override for ${env} (weekly base untouched).`, 'info');
  };

  const updateDecisionReview = (prId, decId, state, reason = '') => {
    if (!requirePilot('diff.review')) return;
    setPrs((prev) =>
      prev.map((p) =>
        p.id !== prId
          ? p
          : {
              ...p,
              decisions: p.decisions.map((d) =>
                d.id === decId ? { ...d, review: state, reason } : d
              ),
            }
      )
    );
    setRejectingId(null);
    setRejectReason('');
    notify(`Recorded diff.review: ${decId} → ${state}`, state === 'rejected' ? 'warn' : 'ok');
  };

  const handleInboxAction = (id, accept) => {
    if (accept && !requirePilot('inbox.accept')) return;
    setInbox((prev) =>
      prev.map((item) =>
        item.id === id
          ? {
              ...item,
              status: accept ? item.proposedStatus : 'dismissed',
            }
          : item
      )
    );
    notify(
      accept ? 'Accepted proposal (text, ref & status applied).' : 'Dismissed friction item.',
      'ok'
    );
  };

  const handleCaptureSubmit = (e) => {
    e.preventDefault();
    if (!captureText.trim()) return;
    const newEnv = envFilter === 'personal' ? 'personal' : 'employer';
    const item = {
      id: `in-${Date.now()}`,
      env: newEnv,
      text: captureText.trim(),
      proposedText: captureText.trim(),
      proposedStatus: 'backlog',
      proposedGroup: 'triage',
      status: 'new',
    };
    setInbox((prev) => [item, ...prev]);
    setCaptureText('');
    setCaptureOpen(false);
    notify('Friction captured into Inbox.', 'ok');
  };

  const handleTermSubmit = (e) => {
    e.preventDefault();
    if (!termInput.trim()) return;
    const cmd = termInput.trim();
    setTermLines((prev) => [
      ...prev.slice(0, -1),
      `$ ${cmd}`,
      `[arbitre] executed "${cmd}" (0.04s)`,
      '$ _',
    ]);
    setTermInput('');
  };

  // Theme classes (Tokyo Night vs Crisp Light)
  const th = dark
    ? {
        app: 'bg-[#1a1b26] text-[#c0caf5]',
        surface: 'bg-[#1f2335]',
        card: 'bg-[#24283b]',
        border: 'border-[#292e42]',
        muted: 'text-[#787c99]',
        subtle: 'text-[#a9b1d6]',
        hover: 'hover:bg-[#292e42]',
        activeNav: 'bg-[#292e42] text-[#c0caf5]',
        input: 'bg-[#16161e] border-[#292e42] text-[#c0caf5] placeholder-[#565f89]',
        pillBg: 'bg-[#16161e]',
      }
    : {
        app: 'bg-zinc-50 text-zinc-900',
        surface: 'bg-white',
        card: 'bg-white',
        border: 'border-zinc-200',
        muted: 'text-zinc-500',
        subtle: 'text-zinc-600',
        hover: 'hover:bg-zinc-100',
        activeNav: 'bg-zinc-200/70 text-zinc-950',
        input: 'bg-white border-zinc-200 text-zinc-900 placeholder-zinc-400',
        pillBg: 'bg-zinc-100',
      };

  const criticalCount = filteredNeeds.filter((n) => n.critical).length;
  const normalCount = filteredNeeds.length - criticalCount;

  const rejectedDecisions = selectedPr
    ? selectedPr.decisions.filter((d) => d.review === 'rejected')
    : [];
  const mergeBlocked = rejectedDecisions.length > 0;

  return (
    <div
      className={`h-screen w-full flex flex-col overflow-hidden select-none transition-colors duration-150 ${th.app}`}
      style={{ fontFamily: "'Inter', system-ui, -apple-system, sans-serif" }}
    >
      {/* ===================================================================== */}
      {/* TOP BAR                                                               */}
      {/* ===================================================================== */}
      <header
        className={`h-12 shrink-0 border-b ${th.border} ${th.surface} px-3 flex items-center justify-between gap-3 z-20`}
      >
        {/* Left: Brand & Environment Switcher */}
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-2 pr-2">
            <div className="w-6 h-6 rounded-md bg-indigo-500 text-white font-mono font-bold text-xs flex items-center justify-center shadow-sm">
              A
            </div>
            <span className="font-semibold text-sm tracking-tight hidden sm:inline">
              Arbitre <span className={`font-mono text-[11px] ${th.muted}`}>v2</span>
            </span>
          </div>

          <div className={`flex items-center p-0.5 rounded-lg border ${th.border} ${th.pillBg} text-xs`}>
            {[
              { id: 'all', label: 'All', dot: null },
              { id: 'employer', label: 'Employer', dot: 'bg-blue-500' },
              { id: 'personal', label: 'Personal', dot: 'bg-emerald-500' },
            ].map((e) => (
              <button
                key={e.id}
                onClick={() => {
                  setEnvFilter(e.id);
                  setProjectFilter(null);
                }}
                className={`px-2.5 py-1 rounded-md flex items-center gap-1.5 font-medium transition-colors ${
                  envFilter === e.id
                    ? dark
                      ? 'bg-[#292e42] text-white shadow-xs'
                      : 'bg-white text-zinc-900 shadow-xs'
                    : `${th.muted} ${th.hover}`
                }`}
              >
                {e.dot && <span className={`w-1.5 h-1.5 rounded-full ${e.dot}`} />}
                {e.label}
              </button>
            ))}
          </div>

          {projectFilter && (
            <button
              onClick={() => setProjectFilter(null)}
              className={`text-xs px-2 py-1 rounded-md border ${th.border} flex items-center gap-1 font-mono ${th.subtle} ${th.hover}`}
            >
              <FolderGit2 className="w-3 h-3" />
              {projectFilter}
              <X className="w-3 h-3 ml-0.5" />
            </button>
          )}
        </div>

        {/* Right: Quota + Touch ID + Quick Actions + Notifications + Theme */}
        <div className="flex items-center gap-2">
          <button
            onClick={() => setQuotaIdx((i) => (i + 1) % 3)}
            title="Click to cycle demo quota modes (Normal / Economy / Reserve)"
            className={`hidden md:flex items-center gap-2.5 px-2.5 py-1 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} transition-colors`}
          >
            <div className="flex items-center gap-2 text-[11px] font-mono">
              <div className="flex items-center gap-1">
                <span className={th.muted}>5h</span>
                <div className="w-10 h-1.5 rounded-full bg-zinc-700/30 overflow-hidden">
                  <div
                    className={`h-full rounded-full ${
                      quota.mode === 'Reserve'
                        ? 'bg-rose-500'
                        : quota.mode === 'Economy'
                        ? 'bg-amber-500'
                        : 'bg-indigo-400'
                    }`}
                    style={{ width: `${quota.h5}%` }}
                  />
                </div>
                <span>{quota.h5}%</span>
              </div>
              <div className="flex items-center gap-1">
                <span className={th.muted}>7d</span>
                <div className="w-8 h-1.5 rounded-full bg-zinc-700/30 overflow-hidden">
                  <div className="h-full rounded-full bg-sky-400" style={{ width: `${quota.d7}%` }} />
                </div>
                <span>{quota.d7}%</span>
              </div>
            </div>
            <span
              className={`text-[10px] font-semibold uppercase tracking-wider px-1.5 py-0.5 rounded ${
                quota.mode === 'Reserve'
                  ? 'bg-rose-500/15 text-rose-400 border border-rose-500/30'
                  : quota.mode === 'Economy'
                  ? 'bg-amber-500/15 text-amber-400 border border-amber-500/30'
                  : 'bg-emerald-500/15 text-emerald-400 border border-emerald-500/30'
              }`}
            >
              {quota.mode}
            </span>
          </button>

          <button
            onClick={() => {
              setPilotUnlocked((v) => !v);
              notify(
                !pilotUnlocked
                  ? 'Touch ID verified — Pilot window open (14m).'
                  : 'Presence window closed — reverted to LocalCli.',
                'info'
              );
            }}
            className={`px-2.5 py-1 rounded-lg border text-xs font-medium flex items-center gap-1.5 transition-colors ${
              pilotUnlocked
                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400 hover:bg-emerald-500/20'
                : `${th.border} ${th.pillBg} ${th.muted} ${th.hover}`
            }`}
          >
            <Fingerprint className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">
              {pilotUnlocked ? 'Pilot · 14m left' : 'Local · Read/CLI'}
            </span>
          </button>

          <button
            onClick={() => setCaptureOpen(true)}
            className={`px-2 py-1 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} text-xs flex items-center gap-1.5 ${th.subtle}`}
            title="Quick friction capture (F)"
          >
            <Plus className="w-3.5 h-3.5" />
            <kbd className={`font-mono text-[10px] px-1 rounded ${dark ? 'bg-[#292e42]' : 'bg-zinc-200'}`}>
              F
            </kbd>
          </button>

          <button
            onClick={() => setPaletteOpen(true)}
            className={`px-2 py-1 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} text-xs flex items-center gap-1 ${th.subtle}`}
            title="Command Palette (⌘K)"
          >
            <Command className="w-3 h-3" />
            <span className="font-mono text-[10px]">K</span>
          </button>

          {/* Notifications Bell */}
          <div className="relative">
            <button
              onClick={() => setNotifOpen((v) => !v)}
              className={`p-1.5 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} ${th.subtle} relative`}
              title="Engine notifications"
            >
              <Bell className="w-3.5 h-3.5" />
              {unreadNotifs > 0 && (
                <span className="absolute -top-1 -right-1 min-w-[15px] h-[15px] px-1 rounded-full bg-rose-500 text-white text-[9px] font-mono font-bold flex items-center justify-center">
                  {unreadNotifs}
                </span>
              )}
            </button>

            {notifOpen && (
              <div
                className={`absolute right-0 mt-2 w-80 sm:w-96 rounded-xl border ${th.border} ${th.card} shadow-2xl z-50 overflow-hidden`}
              >
                <div className={`px-3 py-2.5 border-b ${th.border} flex items-center justify-between`}>
                  <span className="text-xs font-semibold flex items-center gap-1.5">
                    Notifications
                    <span className={`font-mono text-[10px] ${th.muted}`}>({unreadNotifs} unread)</span>
                  </span>
                  <div className="flex items-center gap-2">
                    <button
                      onClick={() => setNotifUnreadOnly((v) => !v)}
                      className={`text-[10px] px-1.5 py-0.5 rounded border ${
                        notifUnreadOnly
                          ? 'border-indigo-500 bg-indigo-500/15 text-indigo-400'
                          : `${th.border} ${th.muted}`
                      }`}
                    >
                      Unread only
                    </button>
                    <button
                      onClick={() =>
                        setNotifications((prev) => prev.map((n) => ({ ...n, unread: false })))
                      }
                      className={`text-[10px] flex items-center gap-0.5 ${th.muted} hover:text-indigo-400`}
                      title="Mark all read"
                    >
                      <CheckCheck className="w-3 h-3" /> All read
                    </button>
                  </div>
                </div>
                <div className="max-h-80 overflow-y-auto divide-y divide-zinc-500/10">
                  {visibleNotifs.length === 0 ? (
                    <div className={`p-6 text-center text-xs ${th.muted}`}>No notifications</div>
                  ) : (
                    visibleNotifs.map((n) => (
                      <button
                        key={n.id}
                        onClick={() => {
                          setNotifications((prev) =>
                            prev.map((x) => (x.id === n.id ? { ...x, unread: false } : x))
                          );
                          setActiveView(n.targetView);
                          if (n.targetKgId) {
                            setSelectedKgId(n.targetKgId);
                            setKgViewMode('graph');
                          }
                          setNotifOpen(false);
                        }}
                        className={`w-full text-left p-3 ${th.hover} transition-colors flex items-start gap-2.5 ${
                          n.unread ? (dark ? 'bg-indigo-500/5' : 'bg-indigo-50/50') : ''
                        }`}
                      >
                        <span
                          className={`w-2 h-2 rounded-full mt-1.5 shrink-0 ${
                            n.severity === 'critical'
                              ? 'bg-rose-500'
                              : n.severity === 'warn'
                              ? 'bg-amber-400'
                              : 'bg-sky-400'
                          }`}
                        />
                        <div className="min-w-0 flex-1 space-y-0.5">
                          <div className="flex items-center justify-between gap-2">
                            <span className="text-xs font-medium truncate">{n.title}</span>
                            <span className={`text-[10px] font-mono shrink-0 ${th.muted}`}>{n.time}</span>
                          </div>
                          <p className={`text-[11px] leading-snug ${th.subtle}`}>{n.detail}</p>
                        </div>
                      </button>
                    ))
                  )}
                </div>
              </div>
            )}
          </div>

          <button
            onClick={() => setDark((d) => !d)}
            className={`p-1.5 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} ${th.subtle}`}
            title="Toggle Light / Tokyo Night"
          >
            {dark ? <Sun className="w-3.5 h-3.5" /> : <Moon className="w-3.5 h-3.5" />}
          </button>
        </div>
      </header>

      {/* ===================================================================== */}
      {/* BODY: SIDEBAR + MAIN                                                  */}
      {/* ===================================================================== */}
      <div className="flex-1 flex min-h-0 overflow-hidden">
        {/* LEFT SIDEBAR */}
        <aside
          className={`w-56 shrink-0 border-r ${th.border} ${th.surface} flex flex-col justify-between p-2.5 overflow-y-auto`}
        >
          <div className="space-y-5">
            {/* Core Views */}
            <nav className="space-y-0.5">
              {[
                {
                  id: 'cockpit',
                  label: 'Cockpit',
                  icon: LayoutDashboard,
                  badge: (
                    <div className="flex items-center gap-1">
                      {criticalCount > 0 && (
                        <span className="px-1.5 py-0.5 text-[10px] font-mono font-semibold rounded bg-rose-500/20 text-rose-400">
                          {criticalCount}
                        </span>
                      )}
                      {normalCount > 0 && (
                        <span className={`px-1.5 py-0.5 text-[10px] font-mono rounded ${th.pillBg} ${th.muted}`}>
                          {normalCount}
                        </span>
                      )}
                    </div>
                  ),
                },
                {
                  id: 'agenda',
                  label: 'Agenda',
                  icon: Calendar,
                },
                {
                  id: 'review',
                  label: 'Review',
                  icon: GitPullRequest,
                  badge:
                    filteredPrs.length > 0 ? (
                      <span className={`px-1.5 py-0.5 text-[10px] font-mono rounded ${th.pillBg} ${th.muted}`}>
                        {filteredPrs.length}
                      </span>
                    ) : null,
                },
                { id: 'roadmap', label: 'Roadmap & C-TDD', icon: MapIcon },
                { id: 'knowledge', label: 'Knowledge v2', icon: Network },
                {
                  id: 'inbox',
                  label: 'Inbox',
                  icon: Inbox,
                  badge:
                    filteredInbox.length > 0 ? (
                      <span className={`px-1.5 py-0.5 text-[10px] font-mono rounded ${th.pillBg} ${th.muted}`}>
                        {filteredInbox.length}
                      </span>
                    ) : null,
                },
              ].map((item) => {
                const Icon = item.icon;
                const active = activeView === item.id;
                return (
                  <button
                    key={item.id}
                    onClick={() => setActiveView(item.id)}
                    className={`w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs font-medium transition-colors ${
                      active ? th.activeNav : `${th.subtle} ${th.hover}`
                    }`}
                  >
                    <span className="flex items-center gap-2">
                      <Icon className="w-4 h-4 opacity-80" />
                      {item.label}
                    </span>
                    {item.badge}
                  </button>
                );
              })}
            </nav>

            {/* Projects Section */}
            <div>
              <button
                onClick={() => setProjectsExpanded((v) => !v)}
                className={`w-full flex items-center justify-between px-2 py-1 text-[11px] font-semibold uppercase tracking-wider ${th.muted}`}
              >
                <span>Projects</span>
                {projectsExpanded ? (
                  <ChevronDown className="w-3 h-3" />
                ) : (
                  <ChevronRight className="w-3 h-3" />
                )}
              </button>
              {projectsExpanded && (
                <div className="mt-1 space-y-0.5">
                  {PROJECTS.filter((p) => envFilter === 'all' || p.env === envFilter).map((p) => {
                    const active = projectFilter === p.id;
                    return (
                      <button
                        key={p.id}
                        onClick={() => setProjectFilter(active ? null : p.id)}
                        className={`w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs transition-colors ${
                          active ? th.activeNav : `${th.subtle} ${th.hover}`
                        }`}
                      >
                        <span className="flex items-center gap-2 truncate">
                          <span
                            className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                              p.env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                            }`}
                          />
                          <span className="truncate font-mono text-[11px]">{p.name}</span>
                        </span>
                        <span className={`text-[10px] font-mono ${th.muted}`}>{p.stories}</span>
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          </div>

          {/* Sidebar Footer */}
          <div className={`pt-2 border-t ${th.border} space-y-0.5`}>
            <button
              onClick={() => setTerminalOpen((v) => !v)}
              className={`w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs font-medium ${
                terminalOpen ? th.activeNav : `${th.subtle} ${th.hover}`
              }`}
            >
              <span className="flex items-center gap-2">
                <Terminal className="w-4 h-4 opacity-80" />
                Terminals
              </span>
              <span className="w-1.5 h-1.5 rounded-full bg-emerald-400" />
            </button>
            <button
              onClick={() => setActiveView('settings')}
              className={`w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg text-xs font-medium ${
                activeView === 'settings' ? th.activeNav : `${th.subtle} ${th.hover}`
              }`}
            >
              <Settings className="w-4 h-4 opacity-80" />
              Settings & Router
            </button>
          </div>
        </aside>

        {/* MAIN WORKSPACE */}
        <main className="flex-1 flex flex-col min-w-0 overflow-hidden relative">
          <div className="flex-1 overflow-y-auto p-5">
            {/* =============================================================== */}
            {/* VIEW 1: COCKPIT                                                 */}
            {/* =============================================================== */}
            {activeView === 'cockpit' && (
              <div className="max-w-6xl mx-auto grid grid-cols-1 lg:grid-cols-12 gap-5">
                {/* Left Column: Unified Needs You Queue */}
                <div className="lg:col-span-7 space-y-3">
                  <div className="flex items-center justify-between">
                    <div>
                      <h1 className="text-base font-semibold tracking-tight">Needs you</h1>
                      <p className={`text-xs ${th.muted}`}>
                        Unified arbitration queue: Touch ID gestures, KG merge conflicts & CTDD phase gates
                      </p>
                    </div>
                    <span className={`text-xs font-mono ${th.muted}`}>
                      {filteredNeeds.length} waiting
                    </span>
                  </div>

                  {filteredNeeds.length === 0 ? (
                    <div className={`p-8 rounded-xl border ${th.border} ${th.card} text-center space-y-1.5`}>
                      <CheckCircle2 className="w-6 h-6 text-emerald-400 mx-auto" />
                      <p className="text-sm font-medium">All clear</p>
                      <p className={`text-xs ${th.muted}`}>
                        No gesture, decision, or merge conflict waiting for your arbitration.
                      </p>
                    </div>
                  ) : (
                    <div className="space-y-2.5">
                      {filteredNeeds.map((n) => (
                        <div
                          key={n.id}
                          className={`p-4 rounded-xl border ${
                            n.critical ? 'border-rose-500/40' : th.border
                          } ${th.card} space-y-2.5`}
                        >
                          <div className="flex items-start justify-between gap-3">
                            <div className="space-y-1 min-w-0">
                              <div className="flex items-center gap-2 flex-wrap">
                                {n.critical && (
                                  <span className="px-1.5 py-0.5 text-[10px] font-mono font-semibold uppercase rounded bg-rose-500/15 text-rose-400 flex items-center gap-1">
                                    <ShieldAlert className="w-3 h-3" /> Critical
                                  </span>
                                )}
                                <span
                                  className={`w-1.5 h-1.5 rounded-full ${
                                    n.env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                                  }`}
                                />
                                <span className={`text-[11px] font-mono ${th.muted}`}>{n.project}</span>
                              </div>
                              <h3 className="text-sm font-medium leading-snug">{n.title}</h3>
                              <p className={`text-[11px] font-mono ${th.muted}`}>{n.subtitle}</p>
                            </div>
                          </div>
                          <p className={`text-xs ${th.subtle}`}>{n.detail}</p>
                          <div className="flex items-center gap-2 pt-1">
                            {n.kind === 'authorize' && (
                              <>
                                <button
                                  onClick={() => handleNeedAction(n.id, 'Authorize')}
                                  className="px-3 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium flex items-center gap-1.5"
                                >
                                  <Fingerprint className="w-3.5 h-3.5" /> Authorize
                                </button>
                                <button
                                  onClick={() => handleNeedAction(n.id, 'Send back')}
                                  className={`px-3 py-1.5 rounded-lg border ${th.border} ${th.hover} text-xs ${th.subtle}`}
                                >
                                  Send back
                                </button>
                              </>
                            )}
                            {n.kind === 'kg_question' && (
                              <>
                                <button
                                  onClick={() => {
                                    setSelectedKgId(n.id);
                                    setKgViewMode('graph');
                                    setActiveView('knowledge');
                                  }}
                                  className="px-3 py-1.5 rounded-lg bg-amber-500/20 hover:bg-amber-500/30 text-amber-300 border border-amber-500/30 text-xs font-medium"
                                >
                                  Inspect in Graph
                                </button>
                                <button
                                  onClick={() => handleNeedAction(n.id, 'Answer Question')}
                                  className={`px-3 py-1.5 rounded-lg border ${th.border} ${th.hover} text-xs ${th.subtle}`}
                                >
                                  Resolve & Answer
                                </button>
                              </>
                            )}
                            {n.kind === 'plan_review' && (
                              <button
                                onClick={() => handleNeedAction(n.id, 'Validate plan')}
                                className="px-3 py-1.5 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 text-emerald-300 border border-emerald-500/30 text-xs font-medium"
                              >
                                Validate & start Skeleton
                              </button>
                            )}
                            {n.kind === 'decision' && (
                              <>
                                <button
                                  onClick={() => handleNeedAction(n.id, 'Choose Graceful 24h')}
                                  className="px-3 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium"
                                >
                                  Graceful 24h
                                </button>
                                <button
                                  onClick={() => handleNeedAction(n.id, 'Choose Hard cutoff')}
                                  className={`px-3 py-1.5 rounded-lg border ${th.border} ${th.hover} text-xs ${th.subtle}`}
                                >
                                  Hard cutoff
                                </button>
                              </>
                            )}
                          </div>
                        </div>
                      ))}
                    </div>
                  )}
                </div>

                {/* Right Column: Today's Capacity + Next on Agenda */}
                <div className="lg:col-span-5 space-y-4">
                  <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                    <div className="flex items-center justify-between">
                      <div>
                        <h2 className="text-sm font-semibold">Today's Capacity</h2>
                        <p className={`text-[11px] ${th.muted}`}>
                          Date override (`plan.capacity.set --date`) — base unchanged
                        </p>
                      </div>
                      <button
                        onClick={() => setSyncDrawerOpen(true)}
                        className={`text-xs px-2.5 py-1 rounded-lg border ${th.border} ${th.hover} flex items-center gap-1.5`}
                      >
                        <RefreshCw className="w-3 h-3" /> Sync
                      </button>
                    </div>

                    {(['employer', 'personal']).map((env) => {
                      if (envFilter !== 'all' && envFilter !== env) return null;
                      const c = capacity[env];
                      const pct = Math.min(100, Math.round((c.today / Math.max(1, c.base)) * 100));
                      return (
                        <div key={env} className={`p-3 rounded-lg border ${th.border} ${th.pillBg} space-y-2`}>
                          <div className="flex items-center justify-between text-xs">
                            <span className="capitalize font-medium flex items-center gap-1.5">
                              <span
                                className={`w-1.5 h-1.5 rounded-full ${
                                  env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                                }`}
                              />
                              {env}
                              {c.overridden && (
                                <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-amber-500/15 text-amber-400">
                                  override
                                </span>
                              )}
                            </span>
                            <span className="font-mono">
                              {fmtMins(c.today)}{' '}
                              <span className={th.muted}>/ {fmtMins(c.base)}</span>
                            </span>
                          </div>
                          <div className="h-1.5 rounded-full bg-zinc-700/30 overflow-hidden">
                            <div
                              className={`h-full rounded-full ${
                                env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                              }`}
                              style={{ width: `${pct}%` }}
                            />
                          </div>
                          <div className="flex items-center justify-end gap-1.5">
                            <button
                              onClick={() => adjustTodayCapacity(env, -30)}
                              className={`px-2 py-0.5 rounded border ${th.border} ${th.hover} text-[11px] font-mono`}
                            >
                              -30m
                            </button>
                            <button
                              onClick={() => adjustTodayCapacity(env, 30)}
                              className={`px-2 py-0.5 rounded border ${th.border} ${th.hover} text-[11px] font-mono`}
                            >
                              +30m
                            </button>
                          </div>
                        </div>
                      );
                    })}
                  </div>

                  {/* Next on Agenda */}
                  <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                    <div className="flex items-center justify-between">
                      <h2 className="text-sm font-semibold">Next on Agenda</h2>
                      <button
                        onClick={() => setActiveView('agenda')}
                        className={`text-xs px-2 py-1 rounded-lg border ${th.border} ${th.hover} flex items-center gap-1 ${th.subtle}`}
                      >
                        Full Agenda <ChevronRight className="w-3 h-3" />
                      </button>
                    </div>
                    <div className="space-y-2">
                      {filteredTimeline.slice(0, 3).map((ev) => (
                        <div
                          key={ev.id}
                          className={`flex items-center gap-3 p-2 rounded-lg border ${th.border} ${th.pillBg}`}
                        >
                          <span className={`text-[11px] font-mono w-11 shrink-0 ${th.muted}`}>
                            {ev.time}
                          </span>
                          <div
                            className={`w-1 h-7 rounded-full shrink-0 ${
                              ev.kind === 'meeting' ? 'bg-sky-400' : 'bg-indigo-500'
                            }`}
                          />
                          <div className="min-w-0 flex-1">
                            <p className="text-xs font-medium truncate">{ev.title}</p>
                            <p className={`text-[10px] font-mono ${th.muted}`}>
                              {ev.dur} · {ev.env}
                            </p>
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                </div>
              </div>
            )}

            {/* =============================================================== */}
            {/* VIEW 1B: DEDICATED AGENDA (DAY/WEEK + RECURRING + SYNC DRAWER)  */}
            {/* =============================================================== */}
            {activeView === 'agenda' && (
              <div className="max-w-6xl mx-auto space-y-4">
                <div className="flex items-center justify-between flex-wrap gap-3">
                  <div>
                    <h1 className="text-base font-semibold tracking-tight">Agenda & Capacity</h1>
                    <p className={`text-xs ${th.muted}`}>
                      Environment-isolated Google Calendar sync (`plan.blocks.preview` / `.apply`) & daily overrides
                    </p>
                  </div>
                  <div className="flex items-center gap-2">
                    <div className={`flex items-center p-0.5 rounded-lg border ${th.border} ${th.pillBg} text-xs`}>
                      {['day', 'week'].map((m) => (
                        <button
                          key={m}
                          onClick={() => setAgendaMode(m)}
                          className={`px-3 py-1 rounded-md capitalize font-medium transition-colors ${
                            agendaMode === m
                              ? dark
                                ? 'bg-[#292e42] text-white'
                                : 'bg-white text-zinc-900 shadow-xs'
                              : `${th.muted} ${th.hover}`
                          }`}
                        >
                          {m}
                        </button>
                      ))}
                    </div>
                    <button
                      onClick={() => setSyncDrawerOpen(true)}
                      className="px-3 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium flex items-center gap-1.5"
                    >
                      <RefreshCw className="w-3.5 h-3.5" />
                      Sync to calendar
                    </button>
                  </div>
                </div>

                <div className="grid grid-cols-1 lg:grid-cols-12 gap-5">
                  <div className="lg:col-span-8">
                    {agendaMode === 'day' ? (
                      <div className={`p-4 rounded-xl border ${th.border} ${th.card}`}>
                        <div className="flex items-center justify-between mb-3">
                          <span className="text-xs font-semibold">Friday, Dec 11, 2026</span>
                          <span className="text-[11px] font-mono text-rose-400 flex items-center gap-1">
                            <span className="w-2 h-2 rounded-full bg-rose-500" /> Now · 11:45
                          </span>
                        </div>
                        <div className="relative" style={{ height: '480px' }}>
                          {Array.from({ length: 13 }).map((_, idx) => {
                            const h = 8 + idx;
                            return (
                              <div
                                key={h}
                                className="absolute left-0 right-0 flex items-center"
                                style={{ top: `${idx * 40}px` }}
                              >
                                <span className={`w-12 text-[10px] font-mono ${th.muted}`}>
                                  {String(h).padStart(2, '0')}:00
                                </span>
                                <div className={`flex-1 border-t ${th.border}`} />
                              </div>
                            );
                          })}

                          <div
                            className="absolute left-12 right-0 border-t-2 border-rose-500 z-20 flex items-center"
                            style={{ top: '150px' }}
                          >
                            <span className="w-2 h-2 rounded-full bg-rose-500 -ml-1 -mt-0.5" />
                          </div>

                          {filteredTimeline.map((ev) => {
                            const top = (ev.startH - 8) * 40;
                            const height = Math.max(26, ev.durH * 40 - 4);
                            const isEmp = ev.env === 'employer';
                            return (
                              <div
                                key={ev.id}
                                style={{ top: `${top}px`, height: `${height}px` }}
                                className={`absolute left-14 right-2 rounded-lg px-3 py-1.5 border text-xs flex flex-col justify-center overflow-hidden z-10 ${
                                  ev.kind === 'meeting'
                                    ? isEmp
                                      ? 'bg-blue-500/15 border-blue-500/40 text-blue-300'
                                      : 'bg-emerald-500/15 border-emerald-500/40 text-emerald-300'
                                    : isEmp
                                    ? 'bg-indigo-500/20 border-indigo-500/40'
                                    : 'bg-teal-500/20 border-teal-500/40'
                                }`}
                              >
                                <div className="flex items-center justify-between gap-2">
                                  <span className="font-medium truncate">{ev.title}</span>
                                  <span className="font-mono text-[10px] opacity-80 shrink-0">
                                    {ev.time} · {ev.dur}
                                  </span>
                                </div>
                              </div>
                            );
                          })}
                        </div>
                      </div>
                    ) : (
                      <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                        <h2 className="text-xs font-semibold">Week of Dec 7 – Dec 13</h2>
                        <div className="grid grid-cols-7 gap-2">
                          {WEEK_DAYS.map((d) => (
                            <div
                              key={d.day}
                              className={`p-2.5 rounded-lg border flex flex-col justify-between h-44 ${
                                d.today
                                  ? 'border-indigo-500/60 bg-indigo-500/10'
                                  : `${th.border} ${th.pillBg}`
                              }`}
                            >
                              <div>
                                <div className="text-xs font-semibold">{d.day}</div>
                                <div className={`text-[10px] font-mono ${th.muted}`}>{d.date}</div>
                              </div>
                              <div className="space-y-2">
                                {(envFilter === 'all' || envFilter === 'employer') && (
                                  <div className="space-y-0.5">
                                    <div className="flex justify-between text-[10px] font-mono">
                                      <span className="text-blue-400">Emp</span>
                                      <span>{fmtMins(d.empUsed)}</span>
                                    </div>
                                    <div className="h-1.5 rounded-full bg-zinc-700/30 overflow-hidden">
                                      <div
                                        className="h-full bg-blue-500"
                                        style={{
                                          width: d.empCap ? `${(d.empUsed / d.empCap) * 100}%` : '0%',
                                        }}
                                      />
                                    </div>
                                  </div>
                                )}
                                {(envFilter === 'all' || envFilter === 'personal') && (
                                  <div className="space-y-0.5">
                                    <div className="flex justify-between text-[10px] font-mono">
                                      <span className="text-emerald-400">Per</span>
                                      <span>{fmtMins(d.perUsed)}</span>
                                    </div>
                                    <div className="h-1.5 rounded-full bg-zinc-700/30 overflow-hidden">
                                      <div
                                        className="h-full bg-emerald-500"
                                        style={{
                                          width: d.perCap ? `${(d.perUsed / d.perCap) * 100}%` : '0%',
                                        }}
                                      />
                                    </div>
                                  </div>
                                )}
                              </div>
                            </div>
                          ))}
                        </div>
                      </div>
                    )}
                  </div>

                  <div className="lg:col-span-4 space-y-4">
                    <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                      <h2 className="text-sm font-semibold">Today's Override (Dec 11)</h2>
                      {(['employer', 'personal']).map((env) => {
                        if (envFilter !== 'all' && envFilter !== env) return null;
                        const c = capacity[env];
                        return (
                          <div key={env} className={`p-2.5 rounded-lg border ${th.border} ${th.pillBg} space-y-2`}>
                            <div className="flex items-center justify-between text-xs">
                              <span className="capitalize font-medium">{env}</span>
                              <span className="font-mono">
                                {fmtMins(c.today)}{' '}
                                <span className={th.muted}>/ {fmtMins(c.base)}</span>
                              </span>
                            </div>
                            <div className="flex items-center justify-end gap-1.5">
                              <button
                                onClick={() => adjustTodayCapacity(env, -30)}
                                className={`px-2 py-0.5 rounded border ${th.border} ${th.hover} text-[11px] font-mono`}
                              >
                                -30m
                              </button>
                              <button
                                onClick={() => adjustTodayCapacity(env, 30)}
                                className={`px-2 py-0.5 rounded border ${th.border} ${th.hover} text-[11px] font-mono`}
                              >
                                +30m
                              </button>
                            </div>
                          </div>
                        );
                      })}
                    </div>

                    <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-2.5`}>
                      <h2 className="text-sm font-semibold">Recurring Blocks</h2>
                      <p className={`text-[11px] ${th.muted}`}>
                        Deducted only from their own environment pool (ST-147)
                      </p>
                      <div className="space-y-1.5">
                        {recurringBlocks
                          .filter((b) => envFilter === 'all' || b.env === envFilter)
                          .map((b) => (
                            <div
                              key={b.id}
                              className={`p-2.5 rounded-lg border ${th.border} ${th.pillBg} flex items-center justify-between text-xs`}
                            >
                              <div>
                                <div className="font-medium flex items-center gap-1.5">
                                  <span
                                    className={`w-1.5 h-1.5 rounded-full ${
                                      b.env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                                    }`}
                                  />
                                  {b.title}
                                </div>
                                <div className={`text-[10px] font-mono ${th.muted}`}>
                                  {b.days} · {b.env}
                                </div>
                              </div>
                              <span className="font-mono text-xs">{b.minutes}m</span>
                            </div>
                          ))}
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            )}

            {/* =============================================================== */}
            {/* VIEW 2: REVIEW (PRs & DECISION-DIFF)                            */}
            {/* =============================================================== */}
            {activeView === 'review' && (
              <div className="max-w-6xl mx-auto grid grid-cols-1 lg:grid-cols-12 gap-5">
                {/* Left: PR List */}
                <div className="lg:col-span-4 space-y-2.5">
                  <h1 className="text-base font-semibold tracking-tight">Pull Requests</h1>
                  {filteredPrs.map((pr) => {
                    const active = selectedPr?.id === pr.id;
                    const rej = pr.decisions.filter((d) => d.review === 'rejected').length;
                    return (
                      <button
                        key={pr.id}
                        onClick={() => {
                          setSelectedPrId(pr.id);
                          setRejectingId(null);
                        }}
                        className={`w-full text-left p-3.5 rounded-xl border transition-colors space-y-1.5 ${
                          active
                            ? `${th.card} border-indigo-500/60`
                            : `${th.surface} ${th.border} ${th.hover}`
                        }`}
                      >
                        <div className="flex items-center justify-between text-[11px] font-mono">
                          <span className="flex items-center gap-1.5">
                            <span
                              className={`w-1.5 h-1.5 rounded-full ${
                                pr.env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                              }`}
                            />
                            {pr.id}
                          </span>
                          {rej > 0 ? (
                            <span className="text-rose-400">{rej} rejected</span>
                          ) : (
                            <span className="text-emerald-400">{pr.decisions.length} decisions</span>
                          )}
                        </div>
                        <p className="text-xs font-medium leading-snug">{pr.title}</p>
                        <p className={`text-[10px] font-mono ${th.muted}`}>
                          {pr.author} · {pr.head}
                        </p>
                      </button>
                    );
                  })}
                </div>

                {/* Right: Decision-Diff Cards & Merge Gate */}
                {selectedPr && (
                  <div className="lg:col-span-8 space-y-4">
                    <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                      <div className="flex items-start justify-between gap-3">
                        <div>
                          <div className="flex items-center gap-2 text-xs font-mono">
                            <span className="text-indigo-400">{selectedPr.id}</span>
                            <span className={th.muted}>head {selectedPr.head}</span>
                          </div>
                          <h2 className="text-base font-semibold mt-0.5">{selectedPr.title}</h2>
                        </div>
                        <div className="flex items-center gap-2 text-[11px] font-mono shrink-0">
                          <span className={`px-2 py-1 rounded-md border ${th.border} ${th.pillBg}`}>
                            untouched_callers={selectedPr.impact.untouched_callers}
                          </span>
                          <span className={`px-2 py-1 rounded-md border ${th.border} ${th.pillBg}`}>
                            tests={selectedPr.impact.tests}
                          </span>
                        </div>
                      </div>

                      {selectedPr.stale_reviews.length > 0 && (
                        <div className="p-2.5 rounded-lg border border-amber-500/30 bg-amber-500/10 text-xs text-amber-300 flex items-start gap-2">
                          <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
                          <div>
                            <span className="font-semibold">Stale review detected: </span>
                            <span className="font-mono text-[11px]">
                              {selectedPr.stale_reviews[0].decision}
                            </span>{' '}
                            changed since head {selectedPr.stale_reviews[0].head} (digest{' '}
                            <span className="font-mono">{selectedPr.stale_reviews[0].digest}</span>).
                          </div>
                        </div>
                      )}
                    </div>

                    {/* Decisions */}
                    <div className="space-y-3">
                      {selectedPr.decisions.map((d) => (
                        <div
                          key={d.id}
                          className={`p-4 rounded-xl border ${
                            d.review === 'rejected'
                              ? 'border-rose-500/50'
                              : d.review === 'accepted'
                              ? 'border-emerald-500/30'
                              : th.border
                          } ${th.card} space-y-2.5`}
                        >
                          <div className="flex items-center justify-between gap-2 flex-wrap">
                            <div className="flex items-center gap-2 font-mono text-xs">
                              <span className="font-semibold text-indigo-400">{d.id}</span>
                              <span
                                className={`text-[10px] px-1.5 py-0.5 rounded ${
                                  d.risk === 'High'
                                    ? 'bg-rose-500/15 text-rose-400'
                                    : d.risk === 'Medium'
                                    ? 'bg-amber-500/15 text-amber-400'
                                    : 'bg-zinc-500/15 text-zinc-400'
                                }`}
                              >
                                {d.risk}
                              </span>
                              <span className={`text-[10px] px-1.5 py-0.5 rounded ${th.pillBg} ${th.muted}`}>
                                {d.coverage}
                              </span>
                            </div>
                            <span className={`text-[10px] font-mono ${th.muted}`}>
                              digest: {d.digest.slice(0, 8)}
                            </span>
                          </div>

                          <p className="text-sm">{d.summary}</p>
                          <div className="flex flex-wrap gap-1.5">
                            {d.files.map((f) => (
                              <span
                                key={f}
                                className={`text-[10px] font-mono px-1.5 py-0.5 rounded border ${th.border} ${th.pillBg} ${th.subtle}`}
                              >
                                {f}
                              </span>
                            ))}
                          </div>

                          {d.review === 'rejected' && d.reason && (
                            <div className="text-xs font-mono text-rose-400 bg-rose-500/10 border border-rose-500/20 px-2.5 py-1.5 rounded-lg">
                              Rejected: {d.reason}
                            </div>
                          )}

                          {rejectingId === d.id ? (
                            <div className="flex items-center gap-2 pt-1">
                              <input
                                value={rejectReason}
                                onChange={(e) => setRejectReason(e.target.value)}
                                placeholder="One-line reason (max 200 chars)..."
                                autoFocus
                                className={`flex-1 px-2.5 py-1.5 rounded-lg border text-xs ${th.input}`}
                              />
                              <button
                                onClick={() =>
                                  updateDecisionReview(
                                    selectedPr.id,
                                    d.id,
                                    'rejected',
                                    rejectReason.trim() || 'needs changes'
                                  )
                                }
                                className="px-3 py-1.5 rounded-lg bg-rose-500 hover:bg-rose-600 text-white text-xs font-medium"
                              >
                                Confirm reject
                              </button>
                              <button
                                onClick={() => setRejectingId(null)}
                                className={`px-2 py-1.5 text-xs ${th.muted}`}
                              >
                                Cancel
                              </button>
                            </div>
                          ) : (
                            <div className="flex items-center gap-2 pt-1">
                              <button
                                onClick={() => updateDecisionReview(selectedPr.id, d.id, 'accepted')}
                                className={`px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border transition-colors ${
                                  d.review === 'accepted'
                                    ? 'bg-emerald-500/20 border-emerald-500/40 text-emerald-400'
                                    : `${th.border} ${th.hover} ${th.subtle}`
                                }`}
                              >
                                <Check className="w-3.5 h-3.5" /> Accept
                              </button>
                              <button
                                onClick={() => {
                                  setRejectingId(d.id);
                                  setRejectReason(d.reason || '');
                                }}
                                className={`px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border transition-colors ${
                                  d.review === 'rejected'
                                    ? 'bg-rose-500/20 border-rose-500/40 text-rose-400'
                                    : `${th.border} ${th.hover} ${th.subtle}`
                                }`}
                              >
                                <X className="w-3.5 h-3.5" /> Reject
                              </button>
                            </div>
                          )}
                        </div>
                      ))}
                    </div>

                    {/* Merge Gate Bar */}
                    <div
                      className={`p-4 rounded-xl border flex items-center justify-between gap-4 flex-wrap ${
                        mergeBlocked
                          ? 'border-rose-500/40 bg-rose-500/10'
                          : 'border-emerald-500/30 bg-emerald-500/10'
                      }`}
                    >
                      <div className="text-xs space-y-0.5">
                        {mergeBlocked ? (
                          <>
                            <div className="font-semibold text-rose-400 flex items-center gap-1.5">
                              <XCircle className="w-4 h-4" /> Merge blocked by Decision-Diff gate
                            </div>
                            <div className="font-mono text-[11px] text-rose-300">
                              {rejectedDecisions
                                .map((d) => `decision ${d.id}: ${d.reason}`)
                                .join(' · ')}
                            </div>
                          </>
                        ) : (
                          <>
                            <div className="font-semibold text-emerald-400 flex items-center gap-1.5">
                              <CheckCircle2 className="w-4 h-4" /> Gate pass — ready to merge
                            </div>
                            <div className={`font-mono text-[11px] ${th.muted}`}>
                              Recomputed via diff.summarize on head {selectedPr.head}
                            </div>
                          </>
                        )}
                      </div>
                      <button
                        disabled={mergeBlocked}
                        onClick={() => {
                          if (!requirePilot('prs.merge')) return;
                          notify(`Merged ${selectedPr.id} via Touch ID gate.`, 'ok');
                        }}
                        className={`px-4 py-2 rounded-lg text-xs font-semibold flex items-center gap-1.5 ${
                          mergeBlocked
                            ? 'bg-zinc-700/40 text-zinc-500 cursor-not-allowed'
                            : 'bg-emerald-500 hover:bg-emerald-600 text-white'
                        }`}
                      >
                        <GitMerge className="w-4 h-4" /> Merge now
                      </button>
                    </div>
                  </div>
                )}
              </div>
            )}

            {/* =============================================================== */}
            {/* VIEW 3: ROADMAP & C-TDD                                         */}
            {/* =============================================================== */}
            {activeView === 'roadmap' && (
              <div className="max-w-6xl mx-auto space-y-4">
                <div className="flex items-center justify-between flex-wrap gap-3">
                  <div>
                    <h1 className="text-base font-semibold tracking-tight">Roadmap & C-TDD</h1>
                    <p className={`text-xs ${th.muted}`}>
                      Story phases, router tiers, compiled `.law` verdicts & milestone forecast
                    </p>
                  </div>
                  <div className={`flex items-center p-0.5 rounded-lg border ${th.border} ${th.pillBg} text-xs`}>
                    {[
                      { id: 'left', label: "What's left" },
                      { id: 'gantt', label: 'Gantt' },
                      { id: 'laws', label: 'Laws & Specs' },
                    ].map((t) => (
                      <button
                        key={t.id}
                        onClick={() => setRoadmapTab(t.id)}
                        className={`px-3 py-1 rounded-md font-medium transition-colors ${
                          roadmapTab === t.id
                            ? dark
                              ? 'bg-[#292e42] text-white'
                              : 'bg-white text-zinc-900 shadow-xs'
                            : `${th.muted} ${th.hover}`
                        }`}
                      >
                        {t.label}
                      </button>
                    ))}
                  </div>
                </div>

                {roadmapTab === 'left' && (
                  <div className="space-y-2.5">
                    {filteredStories.map((st) => (
                      <div key={st.id} className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                        <div className="flex items-start justify-between gap-3 flex-wrap">
                          <div>
                            <div className="flex items-center gap-2 text-xs font-mono">
                              <span className="font-semibold text-indigo-400">{st.id}</span>
                              <span
                                className={`w-1.5 h-1.5 rounded-full ${
                                  st.env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                                }`}
                              />
                              <span className={th.muted}>{st.project}</span>
                              <span className={`px-1.5 py-0.5 rounded ${th.pillBg} ${th.subtle}`}>
                                phase: {st.phaseName}
                              </span>
                            </div>
                            <h3 className="text-sm font-medium mt-1">{st.title}</h3>
                          </div>

                          <span
                            className={`text-[11px] font-mono px-2 py-1 rounded-lg border ${
                              st.tier.level === 3
                                ? 'border-rose-500/30 bg-rose-500/10 text-rose-400'
                                : st.tier.level === 1
                                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400'
                                : 'border-indigo-500/30 bg-indigo-500/10 text-indigo-400'
                            }`}
                          >
                            {st.tier.note}
                          </span>
                        </div>

                        <div className="flex items-center justify-between gap-4 flex-wrap">
                          <div className="flex items-center gap-1">
                            {Array.from({ length: 8 }).map((_, i) => (
                              <div
                                key={i}
                                className={`h-1.5 w-7 rounded-full ${
                                  i < st.phaseIndex
                                    ? 'bg-emerald-500'
                                    : i === st.phaseIndex
                                    ? 'bg-indigo-400'
                                    : 'bg-zinc-700/30'
                                }`}
                              />
                            ))}
                          </div>
                          <div className="flex items-center gap-1.5 flex-wrap">
                            {st.verdicts.map((v) => (
                              <span
                                key={v.id}
                                className={`text-[10px] font-mono px-2 py-0.5 rounded border ${
                                  v.status === 'PASS'
                                    ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400'
                                    : v.status === 'DRIFT'
                                    ? 'border-rose-500/30 bg-rose-500/10 text-rose-400'
                                    : 'border-amber-500/30 bg-amber-500/10 text-amber-400'
                                }`}
                              >
                                {v.id} {v.status} ({v.detail})
                              </span>
                            ))}
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                )}

                {roadmapTab === 'gantt' && (
                  <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-4`}>
                    <div className="flex items-center justify-between text-xs font-mono">
                      <span className={th.muted}>
                        Milestones keyed by (repo, milestone) · filtered by active scope
                      </span>
                      <div className="flex items-center gap-3 text-[11px]">
                        <span className="flex items-center gap-1">
                          <span className="w-2.5 h-2 rounded bg-indigo-500 inline-block" /> Done
                        </span>
                        <span className="flex items-center gap-1">
                          <span className="w-2.5 h-2 rounded bg-indigo-500/35 inline-block" /> Forecast
                        </span>
                      </div>
                    </div>
                    <div className="space-y-3">
                      {filteredStories.map((st) => (
                        <div key={st.id} className="grid grid-cols-12 items-center gap-3 text-xs">
                          <div className="col-span-4 truncate">
                            <span className="font-mono font-semibold text-indigo-400 mr-2">{st.id}</span>
                            <span className={th.subtle}>{st.gantt.milestone}</span>
                          </div>
                          <div className={`col-span-8 h-6 rounded-lg ${th.pillBg} relative overflow-hidden`}>
                            <div
                              className="absolute top-1 bottom-1 bg-indigo-500 rounded-l"
                              style={{ left: `${st.gantt.start}%`, width: `${st.gantt.done}%` }}
                            />
                            <div
                              className="absolute top-1 bottom-1 bg-indigo-500/35 rounded-r"
                              style={{
                                left: `${st.gantt.start + st.gantt.done}%`,
                                width: `${st.gantt.forecast}%`,
                              }}
                            />
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}

                {roadmapTab === 'laws' && (
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                    {filteredLaws.map((law) => (
                      <div key={law.domain} className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                        <div className="flex items-center justify-between">
                          <span className="font-mono text-sm font-semibold">
                            laws/{law.domain}.law
                          </span>
                          <span className={`text-[10px] font-mono px-2 py-0.5 rounded ${th.pillBg} ${th.muted}`}>
                            rigor: {law.rigor} · #{law.hash}
                          </span>
                        </div>
                        <div className="space-y-1.5">
                          {law.rules.map((r) => (
                            <div
                              key={r.id}
                              className={`p-2 rounded-lg border ${th.border} ${th.pillBg} flex items-center justify-between text-xs`}
                            >
                              <div className="truncate">
                                <span className="font-mono font-semibold mr-2">{r.id}</span>
                                <span className={th.subtle}>{r.title}</span>
                              </div>
                              <span
                                className={`font-mono text-[10px] shrink-0 px-1.5 py-0.5 rounded ${
                                  r.status === 'PASS'
                                    ? 'bg-emerald-500/15 text-emerald-400'
                                    : r.status === 'DRIFT'
                                    ? 'bg-rose-500/15 text-rose-400'
                                    : 'bg-amber-500/15 text-amber-400'
                                }`}
                              >
                                {r.status} · {r.hits}
                              </span>
                            </div>
                          ))}
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}

            {/* =============================================================== */}
            {/* VIEW 4: KNOWLEDGE v2 (SCOPED LIST + INTERACTIVE SVG EGO-GRAPH)  */}
            {/* =============================================================== */}
            {activeView === 'knowledge' && (
              <div className="max-w-6xl mx-auto space-y-4">
                <div className="flex items-center justify-between flex-wrap gap-3">
                  <div className="flex items-center gap-2 flex-wrap">
                    <select
                      value={kgScope}
                      onChange={(e) => setKgScope(e.target.value)}
                      className={`px-2.5 py-1.5 rounded-lg border text-xs font-mono ${th.input}`}
                    >
                      <option value="all">Scope: All in environment</option>
                      <option value="env_only">Scope: Environment-level only</option>
                      {PROJECTS.map((p) => (
                        <option key={p.id} value={p.id}>
                          Project: {p.name} (+ env inherited)
                        </option>
                      ))}
                    </select>

                    <div className="flex flex-wrap gap-1">
                      {['All', 'Decision', 'Finding', 'Hypothesis', 'Convention', 'Concept', 'Question'].map(
                        (c) => (
                          <button
                            key={c}
                            onClick={() => setKgClass(c)}
                            className={`px-2 py-1 rounded-md text-[11px] font-medium border transition-colors ${
                              kgClass === c
                                ? 'border-indigo-500 bg-indigo-500/15 text-indigo-400'
                                : `${th.border} ${th.pillBg} ${th.muted} ${th.hover}`
                            }`}
                          >
                            {c}
                          </button>
                        )
                      )}
                    </div>
                  </div>

                  <div className={`flex items-center p-0.5 rounded-lg border ${th.border} ${th.pillBg} text-xs`}>
                    <button
                      onClick={() => setKgViewMode('graph')}
                      className={`px-2.5 py-1 rounded-md flex items-center gap-1.5 font-medium ${
                        kgViewMode === 'graph'
                          ? dark
                            ? 'bg-[#292e42] text-white'
                            : 'bg-white text-zinc-900 shadow-xs'
                          : `${th.muted} ${th.hover}`
                      }`}
                    >
                      <Share2 className="w-3.5 h-3.5" /> Graph
                    </button>
                    <button
                      onClick={() => setKgViewMode('list')}
                      className={`px-2.5 py-1 rounded-md flex items-center gap-1.5 font-medium ${
                        kgViewMode === 'list'
                          ? dark
                            ? 'bg-[#292e42] text-white'
                            : 'bg-white text-zinc-900 shadow-xs'
                          : `${th.muted} ${th.hover}`
                      }`}
                    >
                      <List className="w-3.5 h-3.5" /> List
                    </button>
                  </div>
                </div>

                {kgViewMode === 'graph' ? (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-4">
                    <div className={`lg:col-span-8 rounded-xl border ${th.border} ${th.card} p-3 flex flex-col`}>
                      <div className="flex items-center justify-between px-1 pb-2 text-[11px] font-mono flex-wrap gap-2">
                        <span className={th.muted}>
                          Ego-graph centered on <strong className="text-indigo-400">{selectedKg?.id}</strong> · click any node to re-center
                        </span>
                        <div className="flex items-center gap-3 text-[10px]">
                          <span className="flex items-center gap-1">
                            <span className="w-3 h-0.5 bg-indigo-400 inline-block" /> derives/motivates
                          </span>
                          <span className="flex items-center gap-1">
                            <span className="w-3 h-0.5 border-t border-dashed border-rose-400 inline-block" /> contradicts
                          </span>
                          <span className="flex items-center gap-1">
                            <span className="w-3 h-0.5 bg-teal-400 inline-block" /> concerns
                          </span>
                        </div>
                      </div>

                      {(() => {
                        const W = 680;
                        const H = 420;
                        const cx = W / 2;
                        const cy = H / 2;
                        const pos = {};
                        if (egoGraph.center) pos[egoGraph.center.id] = { x: cx, y: cy };
                        egoGraph.hop1.forEach((n, i) => {
                          const angle =
                            (2 * Math.PI * i) / Math.max(1, egoGraph.hop1.length) - Math.PI / 2;
                          pos[n.id] = {
                            x: cx + Math.cos(angle) * 145,
                            y: cy + Math.sin(angle) * 120,
                          };
                        });
                        egoGraph.hop2.forEach((n, i) => {
                          const angle =
                            (2 * Math.PI * i) / Math.max(1, egoGraph.hop2.length) - Math.PI / 4;
                          pos[n.id] = {
                            x: cx + Math.cos(angle) * 260,
                            y: cy + Math.sin(angle) * 175,
                          };
                        });

                        const edgeColor = (rel) => {
                          if (rel === 'contradicts' || rel === 'violates') return '#f43f5e';
                          if (rel === 'concerns') return '#14b8a6';
                          if (rel === 'supersedes') return '#64748b';
                          return '#818cf8';
                        };

                        const nodeColor = (cls) => {
                          if (cls === 'Decision') return '#6366f1';
                          if (cls === 'Finding') return '#f43f5e';
                          if (cls === 'Convention') return '#10b981';
                          if (cls === 'Question') return '#f59e0b';
                          if (cls === 'Concept') return '#06b6d4';
                          return '#a855f7';
                        };

                        const allNodes = [
                          ...(egoGraph.center ? [egoGraph.center] : []),
                          ...egoGraph.hop1,
                          ...egoGraph.hop2,
                        ];

                        return (
                          <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-[400px] select-none">
                            <defs>
                              <marker
                                id="arrow"
                                viewBox="0 0 10 10"
                                refX="26"
                                refY="5"
                                markerWidth="6"
                                markerHeight="6"
                                orient="auto-start-reverse"
                              >
                                <path d="M 0 1 L 10 5 L 0 9 z" fill="#818cf8" opacity="0.8" />
                              </marker>
                            </defs>
                            <circle
                              cx={cx}
                              cy={cy}
                              r={132}
                              fill="none"
                              stroke={dark ? '#292e42' : '#e4e4e7'}
                              strokeDasharray="3 4"
                            />
                            <circle
                              cx={cx}
                              cy={cy}
                              r={220}
                              fill="none"
                              stroke={dark ? '#292e42' : '#e4e4e7'}
                              strokeDasharray="3 4"
                              opacity="0.6"
                            />

                            {egoGraph.edges.map((e, idx) => {
                              const a = pos[e.from];
                              const b = pos[e.to];
                              if (!a || !b) return null;
                              const dashed =
                                e.rel === 'contradicts' ||
                                e.rel === 'violates' ||
                                e.rel === 'supersedes';
                              const mx = (a.x + b.x) / 2;
                              const my = (a.y + b.y) / 2;
                              return (
                                <g key={idx}>
                                  <line
                                    x1={a.x}
                                    y1={a.y}
                                    x2={b.x}
                                    y2={b.y}
                                    stroke={edgeColor(e.rel)}
                                    strokeWidth="1.6"
                                    strokeDasharray={dashed ? '5 4' : undefined}
                                    opacity="0.75"
                                    markerEnd="url(#arrow)"
                                  />
                                  <rect
                                    x={mx - 32}
                                    y={my - 8}
                                    width="64"
                                    height="16"
                                    rx="4"
                                    fill={dark ? '#1a1b26' : '#ffffff'}
                                    opacity="0.9"
                                  />
                                  <text
                                    x={mx}
                                    y={my + 3}
                                    textAnchor="middle"
                                    fontSize="9"
                                    fontFamily="monospace"
                                    fill={edgeColor(e.rel)}
                                  >
                                    {e.rel}
                                  </text>
                                </g>
                              );
                            })}

                            {allNodes.map((n) => {
                              const p = pos[n.id];
                              if (!p) return null;
                              const isCenter = n.id === egoGraph.center?.id;
                              const col = nodeColor(n.cls);
                              return (
                                <g
                                  key={n.id}
                                  transform={`translate(${p.x}, ${p.y})`}
                                  onClick={() => setSelectedKgId(n.id)}
                                  className="cursor-pointer transition-transform"
                                >
                                  {isCenter && <circle r="30" fill={col} opacity="0.18" />}
                                  <circle
                                    r={isCenter ? 22 : 17}
                                    fill={dark ? '#1f2335' : '#ffffff'}
                                    stroke={col}
                                    strokeWidth={isCenter ? 2.5 : 1.8}
                                  />
                                  <text
                                    y="3"
                                    textAnchor="middle"
                                    fontSize={isCenter ? '11' : '10'}
                                    fontWeight="600"
                                    fontFamily="monospace"
                                    fill={dark ? '#c0caf5' : '#18181b'}
                                  >
                                    {n.id}
                                  </text>
                                  <text
                                    y={isCenter ? 36 : 30}
                                    textAnchor="middle"
                                    fontSize="9"
                                    fontFamily="sans-serif"
                                    fill={dark ? '#a9b1d6' : '#52525b'}
                                  >
                                    {n.cls}
                                    {n.polarity === 'negative' ? ' (−)' : ''}
                                  </text>
                                </g>
                              );
                            })}
                          </svg>
                        );
                      })()}
                    </div>

                    {selectedKg && (
                      <div className={`lg:col-span-4 p-4 rounded-xl border ${th.border} ${th.card} space-y-4 h-fit`}>
                        <div className="flex items-center justify-between">
                          <span className="font-mono text-xs font-semibold text-indigo-400">
                            {selectedKg.id} · {selectedKg.cls}
                          </span>
                          <span
                            className={`text-[10px] font-mono px-2 py-0.5 rounded-full border ${
                              selectedKg.freshness === 'fresh'
                                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400'
                                : selectedKg.freshness === 'to_recheck'
                                ? 'border-amber-500/30 bg-amber-500/10 text-amber-400'
                                : 'border-rose-500/30 bg-rose-500/10 text-rose-400'
                            }`}
                          >
                            {selectedKg.freshness}
                          </span>
                        </div>
                        <p className="text-sm leading-relaxed">{selectedKg.statement}</p>
                        <div className={`pt-3 border-t ${th.border} space-y-2 text-xs`}>
                          <div className="flex items-center justify-between">
                            <span className={th.muted}>Provenance</span>
                            <span className="font-mono">by: {selectedKg.by}</span>
                          </div>
                          <div className="flex items-center justify-between">
                            <span className={th.muted}>Scope</span>
                            <span className="font-mono">
                              {selectedKg.env} / {selectedKg.project || 'environment'}
                            </span>
                          </div>
                        </div>
                        {selectedKg.anchors.length > 0 && (
                          <div className={`pt-3 border-t ${th.border} space-y-1.5`}>
                            <p className={`text-[11px] font-semibold uppercase tracking-wider ${th.muted}`}>
                              Code Anchors
                            </p>
                            {selectedKg.anchors.map((a) => (
                              <div
                                key={a}
                                onClick={() => notify(`Copied anchor ${a}`, 'info')}
                                className={`p-2 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} cursor-pointer font-mono text-[11px] flex items-center gap-1.5 break-all`}
                              >
                                <FileCode className="w-3.5 h-3.5 shrink-0 text-teal-400" />
                                {a}
                              </div>
                            ))}
                          </div>
                        )}
                      </div>
                    )}
                  </div>
                ) : (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-4">
                    <div className="lg:col-span-4 space-y-3">
                      <div className="relative">
                        <Search className={`w-3.5 h-3.5 absolute left-2.5 top-2.5 ${th.muted}`} />
                        <input
                          value={kgSearch}
                          onChange={(e) => setKgSearch(e.target.value)}
                          placeholder="Search statements (FTS5)..."
                          className={`w-full pl-8 pr-3 py-1.5 rounded-lg border text-xs focus:outline-none focus:border-indigo-500 ${th.input}`}
                        />
                      </div>
                      <div className="space-y-1.5">
                        {filteredKg.map((n) => (
                          <button
                            key={n.id}
                            onClick={() => setSelectedKgId(n.id)}
                            className={`w-full text-left p-2.5 rounded-lg border transition-colors ${
                              selectedKg?.id === n.id
                                ? `${th.card} border-indigo-500/50`
                                : `${th.surface} ${th.border} ${th.hover}`
                            }`}
                          >
                            <div className="flex items-center justify-between text-[10px] font-mono">
                              <span className="font-semibold text-indigo-400">{n.cls}</span>
                              <span className={th.muted}>
                                {n.project ? n.project : `env:${n.env}`}
                              </span>
                            </div>
                            <p className="text-xs mt-1 line-clamp-2 leading-snug">{n.statement}</p>
                          </button>
                        ))}
                      </div>
                    </div>
                    {selectedKg && (
                      <div className={`lg:col-span-8 p-4 rounded-xl border ${th.border} ${th.card} space-y-4 h-fit`}>
                        <div className="flex items-center justify-between">
                          <span className="font-mono text-xs font-semibold text-indigo-400">
                            {selectedKg.id} · {selectedKg.cls}
                          </span>
                          <span className={`text-[10px] font-mono ${th.muted}`}>
                            {selectedKg.freshness} · by {selectedKg.by}
                          </span>
                        </div>
                        <p className="text-sm leading-relaxed">{selectedKg.statement}</p>
                        <div className="space-y-1.5">
                          <p className={`text-[11px] font-semibold uppercase tracking-wider ${th.muted}`}>
                            Direct Relations
                          </p>
                          {selectedKg.relations.map((r, idx) => (
                            <button
                              key={idx}
                              onClick={() => setSelectedKgId(r.target)}
                              className={`w-full text-left p-2 rounded-lg border ${th.border} ${th.pillBg} ${th.hover} text-xs flex items-center gap-2`}
                            >
                              <span className="font-mono text-indigo-400">{r.rel}</span>
                              <span className="truncate">{r.targetTitle}</span>
                            </button>
                          ))}
                        </div>
                      </div>
                    )}
                  </div>
                )}
              </div>
            )}

            {/* =============================================================== */}
            {/* VIEW 5: INBOX (FAST KEYBOARD TRIAGE)                            */}
            {/* =============================================================== */}
            {activeView === 'inbox' && (
              <div className="max-w-4xl mx-auto space-y-4">
                <div className="flex items-center justify-between">
                  <div>
                    <h1 className="text-base font-semibold tracking-tight">Inbox & Triage</h1>
                    <p className={`text-xs ${th.muted}`}>
                      Use <kbd className="font-mono px-1 rounded bg-zinc-500/20">j</kbd>/
                      <kbd className="font-mono px-1 rounded bg-zinc-500/20">k</kbd> to navigate · `inbox.accept` applies proposed status (ST-145)
                    </p>
                  </div>
                  <button
                    onClick={() => setCaptureOpen(true)}
                    className="px-3 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium flex items-center gap-1.5"
                  >
                    <Plus className="w-3.5 h-3.5" /> Capture (F)
                  </button>
                </div>

                {filteredInbox.length === 0 ? (
                  <div className={`p-8 rounded-xl border ${th.border} ${th.card} text-center space-y-1`}>
                    <CheckCircle2 className="w-6 h-6 text-emerald-400 mx-auto" />
                    <p className="text-sm font-medium">Inbox zero</p>
                  </div>
                ) : (
                  <div className="space-y-2.5">
                    {filteredInbox.map((item, idx) => (
                      <div
                        key={item.id}
                        onClick={() => setSelectedInboxIdx(idx)}
                        className={`p-4 rounded-xl border transition-colors space-y-2.5 ${
                          idx === selectedInboxIdx
                            ? `${th.card} border-indigo-500/60`
                            : `${th.card} ${th.border}`
                        }`}
                      >
                        <div className="flex items-center justify-between text-xs">
                          <span className="font-medium">{item.text}</span>
                          <span
                            className={`text-[10px] font-mono px-2 py-0.5 rounded ${th.pillBg} ${th.muted}`}
                          >
                            {item.env}
                          </span>
                        </div>
                        <div className={`p-2.5 rounded-lg border ${th.border} ${th.pillBg} text-xs space-y-1`}>
                          <div className="flex items-center gap-1.5 text-[11px] font-mono text-indigo-400">
                            <Sparkles className="w-3 h-3" /> Triager proposal → status: {item.proposedStatus} · ref: {item.proposedGroup}
                          </div>
                          <p className={th.subtle}>{item.proposedText}</p>
                        </div>
                        <div className="flex items-center gap-2">
                          <button
                            onClick={() => handleInboxAction(item.id, true)}
                            className="px-3 py-1 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 text-emerald-400 border border-emerald-500/30 text-xs font-medium flex items-center gap-1"
                          >
                            <Check className="w-3.5 h-3.5" /> Accept proposal
                          </button>
                          <button
                            onClick={() => handleInboxAction(item.id, false)}
                            className={`px-3 py-1 rounded-lg border ${th.border} ${th.hover} text-xs ${th.muted}`}
                          >
                            Dismiss
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}

            {/* =============================================================== */}
            {/* VIEW 6: SETTINGS (ROUTER & TIERS + ENVIRONMENTS)                */}
            {/* =============================================================== */}
            {activeView === 'settings' && (
              <div className="max-w-4xl mx-auto space-y-5">
                <div>
                  <h1 className="text-base font-semibold tracking-tight">Settings, Environments & Router</h1>
                  <p className={`text-xs ${th.muted}`}>
                    Environment isolation (`employer` / `personal`), `agents.settings.tier` & role pins
                  </p>
                </div>

                <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                  {[
                    { env: 'employer', dot: 'bg-blue-500', gh: 'alice-corp', cal: 'alice@acme.com', base: '6h/day (Mon–Fri)' },
                    { env: 'personal', dot: 'bg-emerald-500', gh: 'me-dev', cal: 'me@gmail.com', base: '2h/day (Mon–Fri)' },
                  ].map((e) => (
                    <div key={e.env} className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-2`}>
                      <div className="flex items-center justify-between">
                        <span className="text-sm font-semibold capitalize flex items-center gap-2">
                          <span className={`w-2 h-2 rounded-full ${e.dot}`} />
                          {e.env}
                        </span>
                        <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-emerald-500/15 text-emerald-400">
                          Isolated
                        </span>
                      </div>
                      <div className={`text-xs space-y-1 font-mono ${th.subtle}`}>
                        <div>GitHub: {e.gh}</div>
                        <div>Google Cal: {e.cal}</div>
                        <div>Base capacity: {e.base}</div>
                      </div>
                    </div>
                  ))}
                </div>

                <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                  <h2 className="text-sm font-semibold">Difficulty Tiers</h2>
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                    {[1, 2, 3].map((lvl) => (
                      <div key={lvl} className={`p-3 rounded-lg border ${th.border} ${th.pillBg} space-y-2`}>
                        <div className="flex items-center justify-between">
                          <span className="font-mono text-xs font-semibold">Tier {lvl}</span>
                          <span className={`text-[10px] ${th.muted}`}>
                            {lvl === 1 ? 'Mechanical' : lvl === 2 ? 'Standard' : 'Full / Escalated'}
                          </span>
                        </div>
                        <div className="space-y-1.5">
                          <select
                            value={tiers[lvl].model}
                            onChange={(e) => {
                              setTiers((prev) => ({
                                ...prev,
                                [lvl]: { ...prev[lvl], model: e.target.value },
                              }));
                              notify(`Tier ${lvl} model updated to ${e.target.value}.`, 'ok');
                            }}
                            className={`w-full px-2 py-1 rounded border text-xs font-mono ${th.input}`}
                          >
                            <option value="haiku">haiku</option>
                            <option value="sonnet">sonnet</option>
                            <option value="opus">opus</option>
                          </select>
                          <select
                            value={tiers[lvl].effort}
                            onChange={(e) => {
                              setTiers((prev) => ({
                                ...prev,
                                [lvl]: { ...prev[lvl], effort: e.target.value },
                              }));
                              notify(`Tier ${lvl} effort updated to ${e.target.value}.`, 'ok');
                            }}
                            className={`w-full px-2 py-1 rounded border text-xs font-mono ${th.input}`}
                          >
                            <option value="low">effort: low</option>
                            <option value="medium">effort: medium</option>
                            <option value="high">effort: high</option>
                          </select>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>

                <div className={`p-4 rounded-xl border ${th.border} ${th.card} space-y-3`}>
                  <h2 className="text-sm font-semibold">Role Pins</h2>
                  {pins.length === 0 ? (
                    <p className={`text-xs ${th.muted}`}>No active pins — all roles use the router.</p>
                  ) : (
                    <div className="space-y-2">
                      {pins.map((p) => (
                        <div
                          key={p.role}
                          className={`flex items-center justify-between p-2.5 rounded-lg border ${th.border} ${th.pillBg}`}
                        >
                          <div className="font-mono text-xs">
                            <span className="font-semibold">{p.role}</span>{' '}
                            <span className={th.muted}>
                              → {p.model} / {p.effort}
                            </span>
                          </div>
                          <button
                            onClick={() => {
                              if (!requirePilot('agents.role.unset')) return;
                              setPins((prev) => prev.filter((x) => x.role !== p.role));
                              notify(`Unset pin for ${p.role} — returned to router.`, 'ok');
                            }}
                            className={`text-xs px-2.5 py-1 rounded border ${th.border} ${th.hover} text-rose-400`}
                          >
                            Unset pin
                          </button>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>

          {/* ================================================================= */}
          {/* COLLAPSIBLE TERMINAL DOCK                                         */}
          {/* ================================================================= */}
          {terminalOpen && (
            <div className={`h-48 shrink-0 border-t ${th.border} bg-[#16161e] text-[#c0caf5] flex flex-col`}>
              <div className="h-8 px-3 border-b border-[#292e42] flex items-center justify-between text-[11px] font-mono">
                <div className="flex items-center gap-2">
                  <Terminal className="w-3.5 h-3.5 text-indigo-400" />
                  <span>zsh · openarbitre</span>
                  <span className="px-1.5 py-0.5 rounded bg-emerald-500/15 text-emerald-400 text-[10px]">
                    long-poll · 25s
                  </span>
                </div>
                <button
                  onClick={() => setTerminalOpen(false)}
                  className="text-[#787c99] hover:text-white"
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
              <div className="flex-1 p-3 overflow-y-auto font-mono text-xs space-y-1">
                {termLines.map((l, i) => (
                  <div key={i} className={l.includes('PASS') ? 'text-emerald-400' : 'text-[#a9b1d6]'}>
                    {l}
                  </div>
                ))}
              </div>
              <form
                onSubmit={handleTermSubmit}
                className="px-3 py-1.5 border-t border-[#292e42] flex items-center gap-2"
              >
                <span className="font-mono text-xs text-indigo-400">$</span>
                <input
                  value={termInput}
                  onChange={(e) => setTermInput(e.target.value)}
                  placeholder="Type a command and press Enter..."
                  className="flex-1 bg-transparent text-xs font-mono text-[#c0caf5] focus:outline-none"
                />
              </form>
            </div>
          )}

          {/* TOAST NOTIFICATION */}
          {toast && (
            <div
              className={`fixed bottom-4 right-4 z-50 px-3.5 py-2 rounded-lg border shadow-lg text-xs font-medium flex items-center gap-2 ${
                toast.tone === 'warn'
                  ? 'bg-amber-950/90 border-amber-500/40 text-amber-200'
                  : toast.tone === 'ok'
                  ? 'bg-emerald-950/90 border-emerald-500/40 text-emerald-200'
                  : 'bg-[#24283b] border-[#414868] text-[#c0caf5]'
              }`}
            >
              {toast.msg}
            </div>
          )}
        </main>
      </div>

      {/* ===================================================================== */}
      {/* SYNC TO CALENDAR DRAWER                                               */}
      {/* ===================================================================== */}
      {syncDrawerOpen && (
        <div
          className="fixed inset-0 bg-black/50 backdrop-blur-xs z-40 flex justify-end"
          onClick={() => setSyncDrawerOpen(false)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className={`w-full max-w-md h-full border-l ${th.border} ${th.card} p-5 shadow-2xl flex flex-col justify-between`}
          >
            <div className="space-y-4 overflow-y-auto">
              <div className="flex items-center justify-between">
                <div>
                  <h2 className="text-sm font-semibold">Sync to Google Calendar</h2>
                  <p className={`text-[11px] font-mono ${th.muted}`}>
                    plan.blocks.preview · env-scoped keys (ST-146)
                  </p>
                </div>
                <button onClick={() => setSyncDrawerOpen(false)} className={th.muted}>
                  <X className="w-4 h-4" />
                </button>
              </div>

              {(['employer', 'personal']).map((env) => {
                const ops = SYNC_PREVIEW_OPS.filter((o) => o.env === env);
                return (
                  <div key={env} className="space-y-2">
                    <div className="text-xs font-semibold capitalize flex items-center gap-1.5">
                      <span
                        className={`w-2 h-2 rounded-full ${
                          env === 'employer' ? 'bg-blue-500' : 'bg-emerald-500'
                        }`}
                      />
                      {env} ({ops.length} ops)
                    </div>
                    {ops.map((o, idx) => (
                      <div
                        key={idx}
                        className={`p-2.5 rounded-lg border ${th.border} ${th.pillBg} text-xs space-y-0.5`}
                      >
                        <div className="flex items-center justify-between">
                          <span
                            className={`text-[10px] font-mono uppercase font-semibold px-1.5 py-0.5 rounded ${
                              o.op === 'create'
                                ? 'bg-emerald-500/15 text-emerald-400'
                                : o.op === 'delete'
                                ? 'bg-rose-500/15 text-rose-400'
                                : 'bg-amber-500/15 text-amber-400'
                            }`}
                          >
                            {o.op}
                          </span>
                          <span className={`font-mono text-[10px] ${th.muted}`}>{o.window}</span>
                        </div>
                        <div className="font-medium">{o.title}</div>
                        <div className={`font-mono text-[10px] ${th.muted}`}>{o.key}</div>
                      </div>
                    ))}
                  </div>
                );
              })}
            </div>

            <div className={`pt-4 border-t ${th.border} flex items-center justify-end gap-2`}>
              <button
                onClick={() => setSyncDrawerOpen(false)}
                className={`px-3 py-1.5 rounded-lg text-xs ${th.muted} ${th.hover}`}
              >
                Cancel
              </button>
              <button
                onClick={() => {
                  if (!requirePilot('plan.blocks.apply')) return;
                  setSyncDrawerOpen(false);
                  notify('Applied 4 calendar block operations across employer & personal.', 'ok');
                }}
                className="px-4 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium flex items-center gap-1.5"
              >
                <Fingerprint className="w-3.5 h-3.5" /> Apply sync
              </button>
            </div>
          </div>
        </div>
      )}

      {/* ===================================================================== */}
      {/* QUICK CAPTURE MODAL (F)                                               */}
      {/* ===================================================================== */}
      {captureOpen && (
        <div
          className="fixed inset-0 bg-black/50 backdrop-blur-xs z-40 flex items-start justify-center pt-24 p-4"
          onClick={() => setCaptureOpen(false)}
        >
          <form
            onClick={(e) => e.stopPropagation()}
            onSubmit={handleCaptureSubmit}
            className={`w-full max-w-md rounded-xl border ${th.border} ${th.card} p-4 shadow-2xl space-y-3`}
          >
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold">Quick friction capture</span>
              <button type="button" onClick={() => setCaptureOpen(false)} className={th.muted}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <input
              autoFocus
              value={captureText}
              onChange={(e) => setCaptureText(e.target.value)}
              placeholder="What slowed you down or needs attention?"
              className={`w-full px-3 py-2 rounded-lg border text-xs focus:outline-none focus:border-indigo-500 ${th.input}`}
            />
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setCaptureOpen(false)}
                className={`px-3 py-1.5 rounded-lg text-xs ${th.muted}`}
              >
                Cancel
              </button>
              <button
                type="submit"
                className="px-3 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium"
              >
                Add to Inbox
              </button>
            </div>
          </form>
        </div>
      )}

      {/* ===================================================================== */}
      {/* COMMAND PALETTE (Cmd+K)                                               */}
      {/* ===================================================================== */}
      {paletteOpen && (
        <div
          className="fixed inset-0 bg-black/50 backdrop-blur-xs z-40 flex items-start justify-center pt-24 p-4"
          onClick={() => setPaletteOpen(false)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className={`w-full max-w-md rounded-xl border ${th.border} ${th.card} overflow-hidden shadow-2xl`}
          >
            <div className={`px-3 py-2.5 border-b ${th.border} flex items-center gap-2`}>
              <Search className={`w-4 h-4 ${th.muted}`} />
              <span className={`text-xs ${th.muted}`}>Jump to view...</span>
            </div>
            <div className="p-1.5 space-y-0.5">
              {[
                { id: 'cockpit', label: 'Go to Cockpit (Needs you & Capacity)' },
                { id: 'agenda', label: 'Go to Agenda (Timeline, Week & Calendar Sync)' },
                { id: 'review', label: 'Go to Review (PRs & Decision-Diff)' },
                { id: 'roadmap', label: 'Go to Roadmap & C-TDD Verdicts' },
                { id: 'knowledge', label: 'Go to Knowledge Graph v2' },
                { id: 'inbox', label: 'Go to Inbox & Triage' },
                { id: 'settings', label: 'Go to Settings (Router & Tiers)' },
              ].map((cmd) => (
                <button
                  key={cmd.id}
                  onClick={() => {
                    setActiveView(cmd.id);
                    setPaletteOpen(false);
                  }}
                  className={`w-full text-left px-3 py-2 rounded-lg text-xs font-medium ${th.hover}`}
                >
                  {cmd.label}
                </button>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}