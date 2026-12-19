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
      blocks: [], from: 'pilot · merged branch', age: '2 h', actions: ['open'],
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
    { n: 29, title: 'Upload limit for large documents', group: 'Yours, open', size: 'S', checks: 'running', decisions: 1, stale: true },
    { n: 35, title: 'Receipts: PDF export', group: 'Yours, open', size: 'L', checks: 'pass', decisions: null, partialReport: true },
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
  },
}
