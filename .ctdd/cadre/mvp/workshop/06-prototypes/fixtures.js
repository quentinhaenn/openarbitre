// Shared fixtures of the three prototypes (C framing). Fictional "Atlas" project, plus the public PR #476 of this repository.
// Shapes follow B's report contract v1 (PR #486, 04-architecture) and C's asks to A (03-requirements, A-C1..A-C4). Not engine output.
window.ANVIL = {
  now: '12:06',
  date: 'Saturday 19 December',
  project: { name: 'Atlas', what: 'Secure document sharing', worktree: 'atlas/at-12-grace' },

  // A-C1: asks owed by the pilot. kind: decide | review | unblock | recheck
  asks: [
    {
      id: 'k1', kind: 'decide', critical: false, title: 'Grace period after a share link expires',
      object: { type: 'rule', id: 'REF-01', view: 'law' },
      reason: 'REF-01 v2 proposed by spec-writer: a reader who opened before noon keeps 15 minutes.',
      blocks: ['AT-12 · T-3 code the grace', 'AT-12 · T-4 tests at 12:15'], from: 'spec-writer · AT-12', age: '18 min',
      actions: ['accept', 'reject', 'ask'],
      gist: [
        { r: 'intent', t: 'Readers who opened the document before noon keep reading until 12:15.', by: 'declared by spec-writer, 18 Dec' },
        { r: 'fact', t: 'Today every new page after 12:00 is refused, whoever asks.', by: 'REF-01 v1 · verified at f52a19c' },
        { r: 'unknown', t: 'Whether the owner of the document was told links may outlive their end time.' },
      ],
    },
    {
      id: 'k2', kind: 'review', critical: false, title: '#476 Conformance check now tests each module alone',
      object: { type: 'pr', id: 476, view: 'review' },
      reason: '1 high decision contradicts spec rule RG-ST04-5.2; its test was not run.',
      blocks: [], from: 'pilot · conformance-fast', age: '2 h', actions: ['open'],
      gist: [
        { r: 'fact', t: 'Check 5 runs each module alone: 6 runs instead of 63 for 6 modules.', by: 'observed in the code' },
        { r: 'intent', t: 'Faster local checks: the full check took over 11 minutes.', by: 'declared in a code comment' },
        { r: 'unknown', t: 'The measured speed-up. No run is attached.' },
      ],
    },
    {
      id: 'k3', kind: 'review', critical: true, title: '#33 Share access: admin check relaxed',
      object: { type: 'pr', id: 33, view: 'review' },
      reason: 'Partial block in a Full zone: the authorization line is explained by nothing.',
      blocks: ['merge of AT-10'], from: 'coder · AT-10', age: '35 min', actions: ['open'],
      gist: [
        { r: 'fact', t: 'One line changed is_admin to is_authenticated in can_share().', by: 'observed in the code' },
        { r: 'reading', t: 'Any signed-in reader may now share a document.', by: 'Anvil reads' },
        { r: 'unknown', t: 'Why the check changed. No source records a reason.' },
      ],
    },
    {
      id: 'k4', kind: 'recheck', critical: false, title: '#29 Upload limit changed after you accepted',
      object: { type: 'pr', id: 29, view: 'review' },
      reason: 'You accepted amount ≤ 5 000. The new head says ≤ 50 000.',
      blocks: [], from: 'coder · AT-8', age: '9 min', actions: ['open'],
      gist: [{ r: 'fact', t: 'The limit moved from 5 000 to 50 000 after your acceptance.', by: 'observed: head 7c1d2e0' }],
    },
    {
      id: 'k5', kind: 'unblock', critical: false, title: 'coder needs the staging bucket name',
      object: { type: 'session', id: 's-coder-at14' },
      reason: 'Blocked 25 min: the name is not in the store and the agent may not guess it.',
      blocks: ['AT-14 · T-2'], from: 'coder · AT-14', age: '25 min', actions: ['answer', 'redirect'],
      gist: [{ r: 'fact', t: 'The session asked one question and stopped.', by: 'session s-coder-at14' }],
    },
  ],

  // Blocked on someone else: not the pilot's to act on.
  waiting: [
    { title: 'AT-15 coder waits for red tests', who: 'test-author · AT-15', since: '12 min' },
    { title: '#35 report is partial', who: 'interpretation offline', since: '40 min', note: 'deterministic content shown' },
  ],

  // A-C2: autonomous sessions.
  underway: [
    { role: 'test-author', item: 'AT-15 Link revocation', phase: 'Skeleton', last: 'wrote tests/revoke.rs', ago: '2 min' },
    { role: 'coder', item: 'AT-11 Download receipts', phase: 'Code', last: 'nextest: 41 passed', ago: '6 min' },
    { role: 'reviewer', item: 'AT-9 Audit log', phase: 'Review', last: 'read 07_review.md', ago: '11 min' },
  ],

  settled: [
    { title: 'AT-7 Rename share to link in the UI', how: 'merged by you', at: '10:12' },
    { title: 'INV-01 verified', how: 'law verify · 31 activations', at: '11:40' },
  ],

  // PR triage (ST-183 groups).
  prs: [
    { n: 33, title: 'Share access: admin check relaxed', group: 'Waiting for your review', size: 'S', checks: 'pass', decisions: 2, contradicts: 0, partial: true },
    { n: 476, title: 'Conformance check tests each module alone', group: 'Waiting for your review', size: 'M', checks: 'pass', decisions: 2, contradicts: 1 },
    { n: 31, title: 'Share cache: Mutex → RwLock', group: 'Waiting for your review', size: 'M', checks: 'pass', decisions: 1, contradicts: 0 },
    { n: 29, title: 'Upload limit for large documents', group: 'Your agents, open', size: 'S', checks: 'running', decisions: 1, stale: true },
    { n: 35, title: 'Receipts: PDF export', group: 'Your agents, open', size: 'L', checks: 'pass', decisions: null, partialReport: true },
  ],

  // B report contract v1, example 1 (PR #476, enriched, complete), plus the excerpt text C asks for (B-C2).
  report476: {
    pr: 476, title: 'Conformance check tests each module alone', base: '87f4fefe', head: '2ee6b939',
    status: 'complete', profile: 'enriched', analyzers: ['structural', 'impact', 'rules', 'tests', 'laws', 'files', 'interpret'],
    accounting: { total: 39, cited: 39, mechanical: 0, uncited: 0 }, files: 5,
    decisions: [
      {
        id: 'd-subsets', category: 'test', importance: 'high', state: 'to_review', title: 'Check 5 tests modules one at a time',
        before: { t: 'Check 5 runs every non-empty subset of modules up to 6, singles and pairs above (63 runs for 6 modules).', r: 'fact', by: 'observed in the code' },
        after: { t: 'Check 5 runs each module alone (6 runs for 6 modules).', r: 'fact', by: 'observed in the code' },
        rationale: { t: 'pilot, 2026-12-13; was every subset, then pairs, over 11 minutes', r: 'intent', by: 'declared in a code comment at 2ee6b939' },
        risks: [{ t: 'Interactions between two enabled modules are no longer checked.', r: 'reading', by: 'Anvil reads' }],
        questions: ['Is losing interaction coverage acceptable?', 'Should RG-ST04-5.2 item 5 be amended?', 'What is the measured speed-up? No run is attached.'],
        guarantees: [{ kind: 'T', id: 'subsets_are_each_module_alone', result: 'not_run', scope: 'subset list only, not check 5 itself', rev: '2ee6b939' }],
        evidence: [
          { role: 'contradicts', claim: 'RG-ST04-5.2 item 5 still requires each subset', q: ['observed: rule id removed from the code, rule still in the spec'],
            path: '.ctdd/stories/ST-04/02_specs.md', side: 'new', range: [199, 205], lines: [
              [199, '**RG-ST04-5.2: What it checks, per module** `@Invariant` [AC-5.2]', 'ctx'],
              [200, 'For every toggleable module `m` of the build (test build, `--all-features`):', 'ctx'],
              [205, '5. subsets: for each subset of the toggleable modules, every action of each enabled module behaves as with all enabled (same exit code, same data) (RG-ST04-1.4). If the build has more than 6 toggleable modules, pairs only `[DERIVED]` (bound on 2ⁿ).', 'hit'],
            ] },
          { role: 'supports', claim: 'before', q: ['resolved: excerpt exists'], path: 'crates/cli/tests/support/conformance.rs', side: 'old', range: [68, 79], lines: [
              [68, '/// Subsets of `n` modules checked by check 5 (RG-ST04-5.2 item 5): all non-empty ones up to', 'del'],
              [69, '/// 6 modules, singletons and pairs above.', 'del'],
              [70, 'pub fn subsets(n: usize) -> Vec<Vec<usize>> {', 'ctx'],
              [71, '    if n <= 6 {', 'del'],
              [72, '        return (1..1u32 << n)', 'del'],
              [73, '            .map(|mask| (0..n).filter(|i| mask & (1 << i) != 0).collect())', 'del'],
              [74, '            .collect();', 'del'],
              [75, '    }', 'del'],
              [76, '    (0..n)', 'del'],
              [77, '        .flat_map(|i| (i..n).map(move |j| if i == j { vec![i] } else { vec![i, j] }))', 'del'],
              [78, '        .collect()', 'del'],
              [79, '}', 'ctx'],
            ] },
          { role: 'supports', claim: 'after', q: ['resolved: excerpt exists'], path: 'crates/cli/tests/support/conformance.rs', side: 'new', range: [68, 72], lines: [
              [68, '/// Subsets of `n` modules checked by check 5: each module alone (pilot, 2026-12-13; was every', 'add'],
              [69, '/// subset, then pairs, over 11 minutes).', 'add'],
              [70, 'pub fn subsets(n: usize) -> Vec<Vec<usize>> {', 'ctx'],
              [71, '    (0..n).map(|i| vec![i]).collect()', 'add'],
              [72, '}', 'ctx'],
            ] },
          { role: 'context', claim: 'only caller', q: ['observed: code graph callers'], path: 'crates/cli/tests/conformance.rs', side: 'new', range: [192, 192], lines: [
              [192, '    for subset in subsets(all.len()) {', 'hit'],
            ] },
        ],
      },
      {
        id: 'd-nextest', category: 'operational', importance: 'normal', state: 'to_review', title: 'Local checks run through cargo nextest',
        before: { t: 'Local checks ran cargo test.', r: 'fact', by: 'observed in Makefile and AGENTS.md' },
        after: { t: 'Local checks run cargo nextest; law tests run alone; doctests run separately for anvil-core only.', r: 'fact', by: 'observed in the code' },
        rationale: { t: 'No source records a reason.', r: 'unknown' },
        risks: [],
        questions: ['Do crates other than anvil-core have doctests that nextest now skips?'],
        guarantees: [{ kind: 'T', id: 'none', result: 'none', scope: 'no test covers the check configuration', rev: '2ee6b939' }],
        evidence: [
          { role: 'supports', claim: 'after', q: ['resolved: excerpt exists'], path: '.config/nextest.toml', side: 'new', range: [1, 6], lines: [
              [1, '[profile.default]', 'add'], [2, 'status-level = "fail"', 'add'], [3, '', 'add'], [4, '[[profile.default.overrides]]', 'add'], [5, "filter = 'test(/law/)'", 'add'], [6, 'threads-required = "num-test-threads"', 'add'],
            ] },
        ],
      },
    ],
    unaddressed: [],
    unexplained: [],
  },

  // B example 6, synthetic: two decisions in one block, the model explains the lock only.
  report33: {
    pr: 33, title: 'Share access: admin check relaxed', base: '1a2b3c4', head: '9f8e7d6', status: 'complete', profile: 'enriched',
    accounting: { total: 4, cited: 2, mechanical: 0, uncited: 2 }, files: 1, zone: 'Full',
    decisions: [
      { id: 'd-lock', category: 'concurrency', importance: 'normal', state: 'to_review', title: 'Share list read under a read lock',
        before: { t: 'Reading the share list takes an exclusive lock.', r: 'fact', by: 'observed in the code' },
        after: { t: 'Reading the share list takes a shared read lock.', r: 'fact', by: 'observed in the code' },
        rationale: { t: 'Less waiting when many readers open shares.', r: 'reading', by: 'Anvil reads' },
        risks: [], questions: ['Contention gain: no benchmark run.'], guarantees: [{ kind: 'T', id: 'share_list_concurrent_reads', result: 'passed', scope: '8 threads, read only', rev: '9f8e7d6' }],
        evidence: [] },
    ],
    unexplained: [{ path: 'src/share.rs', block: 'src/share.rs#2', zone: 'Full', lines: [
      [41, 'fn can_share(user: &User, doc: &Doc) -> bool {', 'ctx'],
      [42, '    let shares = doc.shares.lock();', 'del'],
      [42, '    let shares = doc.shares.read();', 'add'],
      [43, '    user.is_admin && shares.len() < MAX_SHARES', 'del'],
      [43, '    user.is_authenticated && shares.len() < MAX_SHARES', 'add'],
      [44, '}', 'ctx'],
    ], cited: [42], uncited: [43] }],
    // Round 5 (Codex DA-C01/C02): what each verdict covers, and the merge state, which no decision verdict decides.
    scope: {
      alert: { t: 'The admin check became an authentication check. No decision explains it.', where: 'src/share.rs · line 43' },
      changedLines: 2, explainedLines: [42], unexplainedLines: [43],
      unexplained: [{ id: 'u-43', path: 'src/share.rs', line: 43, zone: 'Full', title: 'Admin check replaced by an authentication check',
        reading: { t: 'Any signed-in user may now share a document. The business reason is unknown.', r: 'reading', by: 'Anvil reads' },
        actions: [['examine', 'Examine the change'], ['ask', 'Ask the coder to explain'], ['revert', 'Ask for a revert of this line']] }],
      merge: { state: 'blocked', why: '1 unexplained change in a Full zone (src/share.rs:43)', from: 'the common A × B verdict' },
      head: '9f8e7d6', reviewRev: 'r3',
    },
  },

  // B example 5: evidence changed after acceptance.
  report29: {
    pr: 29, title: 'Upload limit for large documents', state: 'stale',
    accepted: { by: 'you', at: '11:20', head: '3e4f5a6', text: 'Uploads above 5 000 KB are refused.' },
    now: { head: '7c1d2e0', text: 'Uploads above 50 000 KB are refused.' },
    changed: { fragments_added: 1, fragments_removed: 1, evidence_changed: true, impact_changed: false, presented_changed: true },
    lines: [[17, '    if size_kb > 5_000 {', 'del'], [17, '    if size_kb > 50_000 {', 'add']],
  },

  // A-C4: one law domain, as the editor would receive it. The proposed text is a draft on a worktree.
  law: {
    domain: 'sharing', path: 'laws/sharing.law', base: 'a41c9e0', worktree: 'atlas/at-12-grace', lock: null,
    current: [
      '% Temporary share links. Fictional example of the workshop prototypes.',
      '\\domain sharing',
      '\\rigor Full',
      '',
      '\\temporal TMP-01 "A share link expires at its end time"',
      '\\when link \\created',
      '\\at link.ends_at',
      '\\then link.status \\becomes Expired',
      '',
      '\\refusal REF-01 "No new page through an expired link"',
      '\\when link.status = Expired',
      '\\reject \\with link_expired',
      '',
      '\\invariant INV-01 "A page is served only to the link\'s audience"',
      '\\forall page_request',
      '\\ensure page_request.reader \\in page_request.link.audience',
    ],
    proposed: [
      '% Temporary share links. Fictional example of the workshop prototypes.',
      '\\domain sharing',
      '\\rigor Full',
      '',
      '\\temporal TMP-01 "A share link expires at its end time"',
      '\\when link \\created',
      '\\at link.ends_at',
      '\\then link.status \\becomes Expired',
      '',
      '\\refusal REF-01 "No new page through an expired link, after a 15-minute grace for open readings"',
      '\\when link.status = Expired',
      '\\unless request.opened_at < link.ends_at \\and request.at < link.grace_ends',
      '\\reject \\with link_expired',
      '',
      '\\invariant INV-01 "A page is served only to the link\'s audience"',
      '\\forall page_request',
      '\\ensure page_request.reader \\in page_request.link.audience',
    ],
    diagnostics: [{ line: 12, col: 55, end: 71, code: 'unresolved', kind: 'resolve', message: 'no Rust item resolves `link.grace_ends`' }],
    rules: [
      { id: 'TMP-01', kind: 'temporal', title: 'A share link expires at its end time', words: 'When a link is created, it becomes Expired at its end time.',
        verdict: { result: 'vacuous', act: 0, min: 10, tests: 1, rev: 'f52a19c', at: '11:40' }, resolves: ['link → atlas::share::Link', 'link.ends_at → atlas::share::Link::ends_at'], checks: ['tests::expiry::status_flips_at_end'] },
      { id: 'REF-01', kind: 'refusal', title: 'No new page through an expired link', words: 'A request through an expired link is refused with link_expired.',
        proposedWords: 'A request through an expired link is refused, unless the reading started before the end time and the request comes before the grace ends (15 min).',
        verdict: { result: 'pass', act: 14, min: 10, tests: 3, rev: 'f52a19c', at: '11:40' }, resolves: ['link.status → atlas::share::Link::status', 'Expired → atlas::share::Status::Expired'], checks: ['tests::expiry::next_page_refused_after_noon', 'tests::expiry::first_open_refused', 'tests::expiry::refusal_names_link_expired'] },
      { id: 'INV-01', kind: 'invariant', title: "A page is served only to the link's audience", words: "Every page request comes from a reader in the link's audience.",
        verdict: { result: 'pass', act: 31, min: 10, tests: 2, rev: 'f52a19c', at: '11:40' }, resolves: ['page_request → atlas::serve::PageRequest'], checks: ['tests::audience::outsider_refused', 'tests::audience::member_served'] },
    ],
    spec: [
      '\\spec sharing \\rigor Full \\law_hash 5d0c…e21a',
      '\\rule REF-01 \\hash 9b41…07cc',
      '\\canonical \\refusal REF-01 \\when link.status = Expired \\reject \\with link_expired',
      '\\resolve Expired rust:atlas::share::Status::Expired exact',
      '\\resolve link.status rust:atlas::share::Link::status exact',
      '\\obligation holds \\min_activations 10',
      '\\example in link.status = Expired',
      '\\example out link.status = Active',
      '\\checks rust:atlas::tests::expiry::next_page_refused_after_noon',
    ],
  },

  // Bench: the expiry case of workshop.md. src (current rule) / nextSrc (proposed): executed | generated | evaluated (needs A-C7) | declared | entered. Ends 12:00, grace to 12:15.
  bench: {
    question: 'Reader opened the document at 11:58. What happens to each next page?',
    rows: [
      { at: '11:59', what: 'next page', now: 'served', next: 'served', src: 'generated', nextSrc: 'generated', note: 'before the end time' },
      { at: '12:00', what: 'next page', now: 'refused', next: 'served', src: 'generated', nextSrc: 'generated', note: 'boundary: the end time itself' },
      { at: '12:01', what: 'next page', now: 'refused', next: 'served', src: 'executed', nextSrc: 'evaluated', note: 'test next_page_refused_after_noon ran the current rule; the proposed outcome is evaluated, not run' },
      { at: '12:14', what: 'next page', now: 'refused', next: 'served', src: 'entered', nextSrc: 'evaluated', note: 'value you typed, evaluated on both rules' },
      { at: '12:15', what: 'next page', now: 'refused', next: 'refused', src: 'generated', nextSrc: 'generated', note: 'boundary: grace ends (exclusive)' },
      { at: '12:01', what: 'first open (new reader)', now: 'refused', next: 'refused', src: 'executed', nextSrc: 'evaluated', note: 'test first_open_refused' },
    ],
    uncovered: ['A page streamed across 12:00 (already started).', 'Content already downloaded before noon stays on the reader\'s device: the server cannot take it back.', 'Clock skew between server and reader.'],
    // Round 5 (Codex DA-C07): the proposed text has an unresolved name, so the engine cannot evaluate it. Truthful default.
    degraded: { proposed: 'not_evaluable', why: 'unresolved name link.grace_ends (line 12)',
      declared: [['12:01', 'served'], ['12:14', 'served'], ['12:15', 'refused']], by: 'spec-writer · AT-12, examples in the story' },
  },
  // Agenda, planning and load arbitration (RC-P). The pilot's day, the agents' week, and the gap between them.
  agenda: {
    today: [
      { from: '09:00', to: '09:30', what: 'Inbox and night report', kind: 'routine' },
      { from: '10:00', to: '11:00', what: 'Product review with the document owner', kind: 'meeting', note: 'grace period raised here' },
      { from: '11:00', to: '12:00', what: 'Focus: reviews', kind: 'focus' },
      { from: '12:30', to: '13:30', what: 'Lunch', kind: 'off' },
      { from: '14:00', to: '15:30', what: 'Focus: reviews and decisions', kind: 'focus' },
      { from: '16:00', to: '16:30', what: 'Call with security officer', kind: 'meeting', note: 'about #33' },
    ],
    capacity: { label: 'Review time left today', minutes: 120 },
    demand: [
      { id: 'k3', what: '#33 Share access (critical)', minutes: 25, must: true },
      { id: 'k1', what: 'REF-01 grace period decision', minutes: 15, must: true, why: 'blocks AT-12 T-3, T-4' },
      { id: 'k2', what: '#476 Conformance check', minutes: 40 },
      { id: 'k4', what: '#29 Upload limit recheck', minutes: 10 },
      { id: 'p31', what: '#31 Share cache Mutex → RwLock', minutes: 30 },
      { id: 'p35', what: '#35 Receipts PDF export', minutes: 60, why: 'report partial: interpretation offline' },
    ],
    // Proposals to close the gap; `reading` because Anvil proposes, the pilot decides.
    proposals: [
      { id: 'o1', act: 'Move #35 to Monday', frees: 60, effect: 'AT-11 receipts merge slips one working day; nothing else waits on it.', r: 'reading' },
      { id: 'o2', act: 'Let the reviewer agent read #31 first', frees: 15, effect: 'You read its summary and the 2 decisions; the excerpt check stays yours.', r: 'reading' },
      { id: 'o3', act: 'Pause test-author on AT-15 until tomorrow', frees: 0, effect: 'Frees an agent slot, not your time. AT-15 slips half a day.', r: 'reading' },
    ],
    agents: { slots: 4, used: 3, quota: { used: 62, of: 'weekly budget', resets: 'Monday 00:00' } },
    week: {
      days: ['Mon 14', 'Tue 15', 'Wed 16', 'Thu 17', 'Fri 18', 'Sat 19', 'Mon 21', 'Tue 22'],
      todayIndex: 5,
      lanes: [
        { item: 'AT-9 Audit log', phases: [['Story', 0, 1], ['Specs', 1, 2], ['Code', 2, 4], ['Review', 4, 6]], state: 'underway' },
        { item: 'AT-11 Download receipts', phases: [['Plan', 1, 2], ['Code', 2, 6], ['Review', 6, 7]], state: 'underway' },
        { item: 'AT-12 Grace period', phases: [['Specs', 3, 5], ['Decision', 5, 6], ['Code', 6, 8]], state: 'blocked', blocker: 'your decision on REF-01' },
        { item: 'AT-14 Staging bucket', phases: [['Code', 4, 7]], state: 'blocked', blocker: 'bucket name' },
        { item: 'AT-15 Link revocation', phases: [['Skeleton', 5, 6], ['Code', 6, 8]], state: 'underway' },
      ],
    },
  },

  // PR tracker (RC-PR): every state a pull request goes through, with its checks and its place in the merge queue.
  pulls: [
    { n: 33, title: 'Share access: admin check relaxed', state: 'open', author: 'coder · AT-10', branch: 'at-10-share', updated: '35 min', review: 'waiting for you', gate: 'refused: unexplained line in a Full zone', conflicts: false,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass', '212 passed'], ['build-ui', 'pass'], ['mutants', 'suspended']], decisions: 2, zone: 'Full' },
    { n: 476, title: 'Conformance check tests each module alone', state: 'open', author: 'pilot', branch: 'conformance-fast', updated: '2 h', review: 'waiting for you', gate: 'review the high decision first', conflicts: false,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass', '1 104 passed'], ['build-ui', 'skipped'], ['mutants', 'suspended']], decisions: 2 },
    { n: 31, title: 'Share cache: Mutex → RwLock', state: 'queued', author: 'coder · AT-9', branch: 'at-9-rwlock', updated: '20 min', review: 'accepted by you, 11:52', gate: 'clear', conflicts: false, queue: 1,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'running', '61%'], ['build-ui', 'pass'], ['mutants', 'suspended']], decisions: 1 },
    { n: 29, title: 'Upload limit for large documents', state: 'open', author: 'coder · AT-8', branch: 'at-8-upload', updated: '9 min', review: 'stale since your acceptance', gate: 'recheck 1 decision', conflicts: false,
      ci: [['fmt', 'pass'], ['clippy', 'fail', '1 warning as error: needless_return'], ['nextest', 'running', '18%'], ['build-ui', 'pass'], ['mutants', 'suspended']], decisions: 1 },
    { n: 35, title: 'Receipts: PDF export', state: 'open', author: 'coder · AT-11', branch: 'at-11-receipts', updated: '40 min', review: 'report partial', gate: 'analysis partial: interpretation offline', conflicts: true,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass', '230 passed'], ['build-ui', 'pass'], ['mutants', 'suspended']], decisions: null },
    { n: 36, title: 'Link revocation: skeleton and red tests', state: 'draft', author: 'test-author · AT-15', branch: 'at-15-revoke', updated: '2 min', review: 'not requested', gate: 'draft', conflicts: false,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'fail', '6 red tests, expected'], ['build-ui', 'skipped'], ['mutants', 'suspended']], decisions: null },
    { n: 30, title: 'Rename share to link in the UI', state: 'merged', author: 'coder · AT-7', branch: 'at-7-rename', updated: '10:12', review: 'accepted by you', gate: 'merged by you', conflicts: false,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass'], ['build-ui', 'pass'], ['mutants', 'suspended']], decisions: 1 },
    { n: 28, title: 'Share links without end time', state: 'closed', author: 'coder · AT-6', branch: 'at-6-open-links', updated: 'yesterday', review: 'rejected by you: contradicts TMP-01', gate: 'closed', conflicts: false,
      ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass'], ['build-ui', 'pass'], ['mutants', 'suspended']], decisions: 1 },
  ],

  // Knowledge base (RC-K): what the project knows, linked. Edges draw the constellation.
  knowledge: {
    query: 'grace',
    entries: [
      { id: 'n-grace', type: 'term', title: 'Grace period', text: 'Time after a link\'s end during which a reading already open may continue. Not yet in force: proposed in REF-01 v2.', src: 'glossary · edited by you, 18 Dec' },
      { id: 'n-ref01', type: 'rule', title: 'REF-01 No new page through an expired link', text: 'Refusal rule of the sharing domain. Verified at f52a19c: 14 activations.', src: 'laws/sharing.law' },
      { id: 'n-adr4', type: 'decision', title: 'ADR-004 Links expire on the server, never on the device', text: 'The server refuses; the client only displays. Downloaded content cannot be recalled.', src: 'docs/decisions/links-expire-server-side.md · accepted 2 Dec' },
      { id: 'n-meet', type: 'note', title: 'Product review, 19 Dec: readers lose their page at noon', text: 'The document owner reports readers cut off mid-reading at the end time. Asked for a short grace for open readings.', src: 'meeting note · 10:00 today' },
      { id: 'n-at12', type: 'story', title: 'AT-12 Grace period after expiry', text: 'Story opened from the product review. Waits for your decision on REF-01 v2.', src: '.ctdd/stories/AT-12' },
      { id: 'n-tmp01', type: 'rule', title: 'TMP-01 A share link expires at its end time', text: 'Never exercised: 0 of 10 activations.', src: 'laws/sharing.law' },
      { id: 'n-owner', type: 'person', title: 'Document owner (product)', text: 'Raised the grace request. Not told yet that links may outlive their end time.', src: 'people' },
    ],
    edges: [['n-grace', 'n-ref01'], ['n-ref01', 'n-adr4'], ['n-meet', 'n-grace'], ['n-meet', 'n-at12'], ['n-at12', 'n-ref01'], ['n-ref01', 'n-tmp01'], ['n-meet', 'n-owner']],
  },

  // Terminals (RC-T): live sessions and the pilot's own shell. Plain text, newest last.
  terminals: [
    { id: 't-coder-at11', title: 'coder · AT-11', kind: 'agent', state: 'running', lines: [
      ['cmd', '$ cargo nextest run -p atlas-receipts --status-level fail'],
      ['out', '    Starting 41 tests across 3 binaries'],
      ['out', '        PASS [   0.412s] atlas-receipts receipts::pdf::renders_header'],
      ['out', '        PASS [   0.388s] atlas-receipts receipts::pdf::totals_match'],
      ['out', '     Summary [   3.104s] 41 tests run: 41 passed, 0 skipped'],
      ['agent', 'All receipts tests pass. Next: wire the export button (T-4).'],
    ] },
    { id: 't-test-at15', title: 'test-author · AT-15', kind: 'agent', state: 'running', lines: [
      ['agent', 'Writing tests/revoke.rs: revoked link refuses the next page.'],
      ['cmd', '$ cargo nextest run -p atlas-share revoke'],
      ['err', '        FAIL [   0.091s] atlas-share revoke::revoked_link_refuses_next_page'],
      ['out', '     Summary [   0.640s] 6 tests run: 0 passed, 6 failed (expected: red tests)'],
    ] },
    { id: 't-pilot', title: 'your shell', kind: 'pilot', state: 'idle', lines: [
      ['cmd', '$ anvil law check laws/sharing.law'],
      ['err', 'laws/sharing.law:12:55: unresolved: no Rust item resolves `link.grace_ends`'],
      ['out', '1 diagnostic · nothing written'],
      ['cmd', '$ '],
    ] },
  ],

  // Conversations with agents (RC-C). Talking authorises nothing: verdicts stay buttons.
  chats: [
    { id: 'c-spec', with: 'spec-writer · AT-12', about: { type: 'rule', id: 'REF-01' }, messages: [
      { from: 'agent', at: '11:48', text: 'I propose REF-01 v2: a reader who opened before the end time keeps 15 minutes. The bench shows the 12:00 and 12:15 boundaries.' },
      { from: 'pilot', at: '11:55', text: 'Why 15 and not 10?' },
      { from: 'agent', at: '11:56', text: 'The product review note says "a short grace, about a quarter of an hour". No measurement backs the number.', refs: ['n-meet'] },
      { from: 'agent', at: '11:56', text: 'Open question: `link.grace_ends` does not exist in the code yet. T-3 would add it.' },
    ] },
    { id: 'c-coder14', with: 'coder · AT-14', about: { type: 'session', id: 's-coder-at14' }, blocked: true, messages: [
      { from: 'agent', at: '11:41', text: 'Which bucket should staging uploads go to? It is not in the store, and I may not guess a resource name.' },
    ] },
  ],

  // Round 4 (structure): the work item joins one story's sessions, branch, PR, terminal, thread and asks. Ids point into the arrays above.
  work: [
    { id: 'AT-10', title: 'Share access for admins', phase: 'Review', tasks: [['T-1', 'done'], ['T-2', 'done'], ['T-3', 'done']], sessions: [['coder', 'idle']], branch: 'at-10-share', pr: 33, terminal: null, chat: null, asks: ['k3'], zone: 'Full' },
    { id: 'AT-8', title: 'Upload limit for large documents', phase: 'Review', tasks: [['T-1', 'done'], ['T-2', 'done']], sessions: [['coder', 'running']], branch: 'at-8-upload', pr: 29, terminal: null, chat: null, asks: ['k4'] },
    { id: 'AT-12', title: 'Grace period after a link expires', phase: 'Specs', tasks: [], sessions: [['spec-writer', 'waiting']], branch: 'at-12-grace', pr: null, terminal: null, chat: 'c-spec', asks: ['k1'], law: 'REF-01' },
    { id: 'AT-14', title: 'Staging uploads', phase: 'Code', tasks: [['T-1', 'done'], ['T-2', 'blocked'], ['T-3', 'todo']], sessions: [['coder', 'blocked']], branch: 'at-14-staging', pr: null, terminal: null, chat: 'c-coder14', asks: ['k5'] },
    { id: 'AT-13', title: 'Bulk download of a share', phase: 'Plan', tasks: [], sessions: [['planner', 'waiting']], branch: 'at-13-bulk', pr: null, terminal: null, chat: null, asks: ['k6'] },
    { id: 'AT-15', title: 'Link revocation', phase: 'Skeleton', tasks: [['T-1', 'in_progress'], ['T-2', 'todo'], ['T-3', 'todo']], sessions: [['test-author', 'running'], ['coder', 'waiting']], branch: 'at-15-revoke', pr: 36, terminal: 't-test-at15', chat: null, asks: [] },
    { id: 'AT-11', title: 'Download receipts', phase: 'Code', tasks: [['T-1', 'done'], ['T-2', 'done'], ['T-3', 'done'], ['T-4', 'in_progress']], sessions: [['coder', 'running']], branch: 'at-11-receipts', pr: 35, terminal: 't-coder-at11', chat: null, asks: [],
      // A's lifecycle (reserved, running, lost, ended, released) and observations, kept apart (Codex DA-C09).
      lifecycle: [
        { id: 's-coder-at11-1', role: 'coder', attempt: 1, life: 'lost', since: '10:52', obs: 'observation_unavailable', note: 'Last seen 10:52. It may still be writing to the worktree.', actions: [['end', 'Declare it ended'], ['resume', 'Resume', 'launch_refused: a newer attempt holds the worktree']] },
        { id: 's-coder-at11-2', role: 'coder', attempt: 2, life: 'running', since: '11:03', obs: 'observed', note: 'Holds the worktree lock.', actions: [['stop', 'Stop'], ['redirect', 'Redirect']] },
      ] },
    { id: 'AT-9', title: 'Share cache and audit log', phase: 'Review', tasks: [['T-1', 'done'], ['T-2', 'done']], sessions: [['reviewer', 'running']], branch: 'at-9-rwlock', pr: 31, terminal: null, chat: null, asks: [] },
    { id: 'conformance-fast', title: 'Conformance check tests each module alone', phase: 'Review', tasks: [], sessions: [], own: true, branch: 'conformance-fast', pr: 476, terminal: null, chat: null, asks: ['k2'] },
  ],
  // PRs no work item holds (Codex DA-C08): reached from Work's Pull requests projection.
  orphanPulls: [
    { n: 37, title: 'Bump the PDF library', state: 'open', author: 'dependabot', branch: 'deps/pdf-0.9', updated: '1 h', review: 'clarification asked, unrouted', gate: 'review needed', ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass', '230 passed']], decisions: 1, note: 'Opened outside Anvil; no story.' },
    { n: 27, title: 'Share page copy', state: 'merged', author: 'pilot', branch: 'copy-share', updated: 'yesterday', review: 'accepted by you', gate: 'merged', ci: [['fmt', 'pass'], ['nextest', 'pass', '205 passed']], decisions: 1 },
  ],
  // A plan to review (Kiro lesson; the only ask kind seen in the real sandbox). Not in `asks`, so the first four prototypes keep five asks.
  planAsk: {
    id: 'k6', kind: 'plan', critical: false, title: 'AT-13 plan: bulk download of a share', object: { type: 'story', id: 'AT-13', view: 'plan' },
    reason: 'The planner wrote 04_plan.md: 4 tasks, one touches the access check.', blocks: [], from: 'planner · AT-13', age: '25 min', actions: ['open'],
    gist: [
      { r: 'intent', t: 'Let an audience member download every page of a share as one archive.', by: 'story AT-13' },
      { r: 'reading', t: 'T-2 adds a second path to the pages: the access check must run per page, not once per archive.', by: 'Anvil reads the plan' },
      { r: 'unknown', t: 'Archive size limit: the story names none.' },
    ],
    plan: {
      effort: 'about 3 hours of agent time', delivery: 'one PR', watch: 'T-2: the access check per page',
      tasks: [
        { id: 'T-1', title: 'Red tests: archive lists every page the audience may see', rules: ['INV-01'], files: ['tests/bulk.rs'], size: 'S' },
        { id: 'T-2', title: 'Archive builder that checks access per page', rules: ['INV-01', 'REF-01'], files: ['src/share/bulk.rs', 'src/share/access.rs'], size: 'M', zone: 'Full' },
        { id: 'T-3', title: 'Download button on the share page', rules: [], files: ['ui/Share.tsx'], size: 'S' },
        { id: 'T-4', title: 'Refuse an archive through an expired link', rules: ['REF-01'], files: ['src/share/bulk.rs'], size: 'S' },
      ],
      outline: ['Goal', 'Tasks', 'Risks', 'Out of scope'],
      risks: ['An archive built before expiry is downloaded after it (REF-01 v2 would decide).'],
      out: ['Resumable downloads', 'Size limits (no rule yet)'],
    },
  },
  // One ask that arrives while the pilot is elsewhere (snooze and interrupt lesson): shown after 20 s, or at once with ?arrive=1.
  arrival: { id: 'k7', kind: 'unblock', critical: true, title: 'test-author · AT-15 asks: may red tests touch the access check?', work: 'AT-15', from: 'test-author · AT-15', age: 'now', reason: 'The test needs a fixture inside a Full zone.', gist: [{ r: 'fact', t: 'The session stopped before writing to src/share/access.rs.', by: 'session s-test-at15' }] },

  // General agent (RC-G): answers about the focused screen, cites what it read, decides nothing.
  assistant: {
    pilot: { q: 'What should I do first?', a: 'Start with #33: it is critical, it blocks the merge of AT-10, and it needs 25 minutes. Then REF-01, which unblocks two tasks of AT-12.', cites: ['ask #33 · critical', 'ask REF-01 · blocks 2'] },
    review: { q: 'Why does this decision contradict the spec?', a: 'RG-ST04-5.2 item 5 asks check 5 to run every subset of modules. The new subsets() returns each module alone. The rule id was removed from the code comment, the rule is still in the spec.', cites: ['evidence 1 · .ctdd/stories/ST-04/02_specs.md l.205', 'evidence 3 · conformance.rs l.68–72'] },
    law: { q: 'What does "unstruck" mean on TMP-01?', a: 'Its tests ran but never exercised the rule: 0 activations of the 10 required. Nothing proves links actually expire. A test that creates a link and crosses its end time would strike it.', cites: ['TMP-01 verdict · 0 of 10 · f52a19c'] },
    agenda: { q: 'What can I drop today?', a: 'You have 120 minutes and 180 of reviews. Moving #35 to Monday frees 60 minutes and delays only AT-11. #33 and REF-01 should stay: one is critical, the other blocks two tasks.', cites: ['capacity 120 min', 'demand 180 min'] },
    pulls: { q: 'Why is #29 not mergeable?', a: 'Two reasons: clippy fails on one warning, and the head changed after you accepted the upload limit, so your acceptance is stale.', cites: ['#29 · clippy fail', '#29 · review stale'] },
    knowledge: { q: 'Who asked for the grace period?', a: 'The document owner, in this morning\'s product review. They have not been told that links may outlive their end time.', cites: ['note · product review 19 Dec', 'person · document owner'] },
  },
}
