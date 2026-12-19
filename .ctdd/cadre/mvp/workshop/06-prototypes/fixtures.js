// Fixtures of the reference prototype G (C framing). Fictional "Atlas" project, plus the public PR #476 of this repository.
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

  // B report contract v1, example 1 (PR #476, enriched, complete), plus the excerpt text C asks for (B-C2).
  report476: {
    pr: 476, title: 'Conformance check tests each module alone', base: '87f4fefe', head: '2ee6b939',
    status: 'complete', profile: 'enriched', analyzers: ['structural', 'impact', 'rules', 'tests', 'laws', 'files', 'interpret'],
    accounting: { total: 39, cited: 39, mechanical: 0, uncited: 0 }, files: 5,
    decisions: [
      {
        id: 'd-subsets', category: 'test', importance: 'high', state: 'to_review', title: 'Check 5 tests modules one at a time', short: 'Each module alone',
        special: { kind: 'matrix', prov: 'run counts observed in subsets(); 6 modules from the build', modules: 6, before: 63, after: 6, reading: 'Interactions between two enabled modules are no longer checked.' },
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
        id: 'd-nextest', category: 'operational', importance: 'normal', state: 'to_review', title: 'Local checks run through cargo nextest', short: 'Nextest',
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
    // DA-C21: the same frame structure as #33. Alert, head, review revision and merge authorisation come from the report and the A x B verdict.
    scope: {
      alert: { t: 'One high decision contradicts spec rule RG-ST04-5.2, and the test that would settle it was not run.', where: 'conformance.rs l.68-72 against ST-04 specs l.205', tag: ['conflict', 'contradicts'], raisedBy: 'B report r1 · rules analyzer (contradiction)' },
      merge: { from: 'the common A x B verdict' }, head: '2ee6b939', reviewRev: 'r1',
    },
  },

  // B example 6, synthetic: two decisions in one block, the model explains the lock only.
  report33: {
    pr: 33, title: 'Share access: admin check relaxed', base: '1a2b3c4', head: '9f8e7d6', status: 'complete', profile: 'enriched',
    accounting: { total: 4, cited: 2, mechanical: 0, uncited: 2 }, files: 1, zone: 'Full',
    decisions: [
      { id: 'd-lock', category: 'concurrency', importance: 'normal', state: 'to_review', title: 'Share list read under a read lock', short: 'Read lock',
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
      alert: { t: 'The admin check became an authentication check. No decision explains it.', where: 'src/share.rs · line 43', tag: ['need', 'unexplained'], raisedBy: 'B report r3 · unexplained-change analysis' },
      changedLines: 2, explainedLines: [42], unexplainedLines: [43],
      unexplained: [{ id: 'u-43', path: 'src/share.rs', line: 43, zone: 'Full', title: 'Admin check replaced by an authentication check',
        reading: { t: 'Any signed-in user may now share a document. The business reason is unknown.', r: 'reading', by: 'Anvil reads' },
        special: { kind: 'permissions', prov: 'Anvil reading of line 43 (derived, not observed)', title: 'Who may share a document?', note: 'Derived from the one changed line, user.is_admin to user.is_authenticated, while the share count is below the maximum.',
          rows: [['Admin', true, true], ['Signed-in reader (not admin)', false, true, 'changed, explained by no decision'], ['Anonymous', false, false]] },
        actions: [['examine', 'Examine the change'], ['ask', 'Ask the coder to explain'], ['revert', 'Ask for a revert of this line']] }],
      merge: { from: 'the common A × B verdict' },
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
    scope: {
      alert: { t: 'Your acceptance no longer covers this head: the limit moved from 5 000 to 50 000 after you accepted.', where: 'upload check · line 17', tag: ['stale', 'stale'], raisedBy: 'A lifecycle · head changed after your verdict' },
      merge: { from: 'the common A x B verdict' }, head: '7c1d2e0', reviewRev: 'r2',
      since: { kind: 'acceptance', applies: false, at: '11:20', rev: 'r1', head: '3e4f5a6', changed: [['stale', 'presented text changed'], ['stale', 'evidence changed'], ['pass', 'impact unchanged']] },
      special: { kind: 'axis', prov: 'values observed at heads 3e4f5a6 and 7c1d2e0' },
    },
  },

  // What follows each choice, per ask. [label, text, provenance]. Rendered only when present.
  consequences: {
    k1: [['If you accept', 'Readers who opened before noon keep 15 minutes; AT-12 Grace period tasks T-3 and T-4 start.', 'REF-01 v2, blocked items'], ['If you refuse', 'REF-01 stays as is; spec-writer reworks AT-12 Grace period.', 'REF-01 v1'], ['If you wait', 'AT-12 Grace period stays blocked (2 tasks).', 'items waiting on this rule']],
    k2: [['If you open the review', 'You see 2 decisions; 1 contradicts RG-ST04-5.2.', 'report #476'], ['If you merge now', 'Interaction coverage between modules is lost while the contradicting rule stays in the spec.', 'Anvil reads'], ['If you wait', 'Nothing else is blocked.', 'no blocked item']],
    k3: [['If you open the review', 'You see one unexplained line in can_share().', 'report #33'], ['If you merge now', 'Merge refused: unexplained line in a Full zone; an override needs a reason.', 'zone gate'], ['If you wait', 'Merge of AT-10 Share access stays blocked.', 'blocked item']],
    k4: [['If you open the review', 'You compare 5 000 with 50 000 and choose again.', 'report #29'], ['If you merge now', 'Your acceptance covers head 3e4f5a6, not 7c1d2e0: the new limit would be merged unreviewed.', 'Anvil reads'], ['If you wait', 'Your earlier acceptance stays stale.', 'report #29']],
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
    diagnostics: [{ line: 12, col: 60, end: 75, code: 'unresolved', kind: 'resolve', message: 'no Rust item resolves `link.grace_ends`' }],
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

  // Knowledge (phase 2): only what Anvil ships or can read today. Fictional Atlas content; ST-88 is paraphrased from this repository.
  // Documents are Markdown read as data. Relations are only links written in the documents, rule ids with their \checks tests, and graph edges.
  kn: {
    repo: 'atlas', rev: 'f52a19c', by: 'pilot',
    docs: [
      { id: 'framing', by: 'pilot', kind: 'Product framing', title: 'Atlas framing: share links', path: 'docs/framing/share-links.md', md: [
        '# Atlas framing: share links',
        '*Product framing. Fictional example of the workshop prototypes.*',
        '',
        '## Purpose',
        'Atlas lets a **document owner** share a document through a link. The link has an *end time*. After it, nobody reads the document through that link.',
        '',
        '## Who it serves',
        '| Role | Needs | Is not allowed |',
        '|---|---|---|',
        '| Document owner | Share a document and choose an end time | Extend a link after it ended |',
        '| Reader | Open the shared document | Read after the end time |',
        '| Admin | Revoke any link | Read documents nobody gave them |',
        '',
        '## First release',
        '- Links with an end time, specified in [the expiry specification](../specs/share-expiry.md).',
        '- Revocation, story AT-15.',
        '- Out of the first release: a grace after the end time, until AT-12 is decided.[^1]',
        '',
        '## Where the server decides',
        'The server refuses, the client only displays: see [ADR-004](../decisions/ADR-004-links-expire-server-side.md).',
      ].join('\n'), notes: [[1, 'Readers lose their page at noon, mid-reading. The product review of 19 Dec asked for a short grace. Not decided: REF-01 v2 is proposed, waiting for you in Needs you.']] },
      { id: 'spec', by: 'spec-writer · AT-12', kind: 'Specification', title: 'Specification: expiring share links', path: 'docs/specs/share-expiry.md', md: [
        '# Specification: expiring share links',
        '*Specification, version 2 draft. Written by spec-writer for AT-12.*',
        '',
        '## Behaviour',
        'A share link ends at its end time (TMP-01). A request through an ended link is refused with `link_expired` (REF-01). Only the link\'s audience reads a page (INV-01).',
        '',
        '| Rule | Says | Version in force |',
        '|---|---|---|',
        '| TMP-01 | A share link expires at its end time | v1 |',
        '| REF-01 | No new page through an expired link | v1, **v2 proposed** |',
        '| INV-01 | A page is served only to the link\'s audience | v1 |',
        '',
        '## The life of a link',
        'The states a link goes through are drawn in ![Share link states](../diagrams/link-states.png). The words and the diagram must agree; the diagram wins nothing, the rules do.',
        '',
        '## Proposed in v2: a grace',
        'A reading that started before the end time may continue for 15 minutes.[^1] The rule would read `request.at < link.grace_ends`.',
        '',
        '## Why a link ends on the server',
        'See [ADR-004](../decisions/ADR-004-links-expire-server-side.md). The framing is in [Atlas framing](../framing/share-links.md).',
        '',
        '## Stories',
        'Opened from the product review: AT-12. Revocation, which also ends a link: AT-15.',
      ].join('\n'), notes: [[1, 'The name link.grace_ends resolves to no Rust item yet: the proposed rule is not evaluable until it exists (see the law diagnostic).']] },
    ],
    // agents.story.documents: docs[{name,text}], phases[], digest, source. Repository stories only today.
    stories: [
      { id: 'ST-88', title: 'Phase documents in the tool', source: 'repository · .ctdd/stories/ST-88', digest: 'c0ffee1 (fictional value)', phases: ['story', 'specs', 'architecture', 'plan', 'devil'], docs: [
        { name: '01_story.md', text: ['# ST-88 Phase documents in the tool', '## Need', 'The pilot reads the phase documents of a story in the tool, at the head that was submitted, and gives a verdict on each round.', '## Acceptance', '- The documents of a story are listed with their phases.', '- A document is read as data, never as HTML.', '- A verdict is the pilot\'s own act; no agent gives it.'].join('\n') },
        { name: '02_specs.md', text: ['# Specifications', '## Rules', '- RG-88-1: the documents of a story are read at the head that was submitted.', '- RG-88-2: what changed since the previous round is shown. Deferred.', '- RG-88-4: the pilot answers an open question in the tool. Deferred.', '- RG-88-7 and RG-88-8: knowledge candidates at story close. Deferred.', '## Open questions', '- A-1 to A-7, each with a default.'].join('\n') },
        { name: '03_architecture.md', text: ['# Architecture', '## Shape', 'One read, agents.story.documents, returns the documents, the phases, a digest and the source.', '## Limits', 'Repository stories only. Plain text only.'].join('\n') },
        { name: '04_plan.md', text: ['# Plan', '## Tasks', '- T-1: the read and its limits.', '- T-2: the verdict read and the verdict action.', '- T-3: the Phase documents card on the story screen.'].join('\n') },
        { name: '05_devil.md', text: ['# Devil\'s advocate', '## Cut', 'Only reading and verdicts land. Answers, comments on a passage, the diff between rounds, the knowledge batch and diagrams are deferred, with their rules kept in the specifications.'].join('\n') },
      ] },
      { id: 'AT-12', title: 'Grace period after a link expires', source: 'store', docs: null },
    ],
    decisions: [
      { id: 'ADR-004', by: 'pilot', title: 'ADR-004 Links expire on the server, never on the device', date: '2026-11-14', story: 'AT-3', status: 'adopted', supersedes: 'ADR-002', path: 'docs/decisions/ADR-004-links-expire-server-side.md', md: [
        '# ADR-004 Links expire on the server, never on the device',
        '| Date | Story | Status | Supersedes |', '|---|---|---|---|', '| 2026-11-14 | AT-3 | adopted | [ADR-002](ADR-002-links-expire-on-device.md) |',
        '',
        '## Decision',
        'The server refuses a request through an ended link. The client only displays.',
        '',
        '## Why',
        'A device clock can be wrong or changed, and a downloaded page cannot be recalled. Only the server knows the end time for certain.[^1]',
        '',
        '## Consequences',
        '- REF-01 states the refusal; its tests run on the server side.',
        '- A grace after the end time has to be decided on the server too (AT-12).',
        '- The diagram of the states of a link is in ![Share link states](../diagrams/link-states.png).',
      ].join('\n'), notes: [[1, 'This is the reason ADR-002 stopped being current.']] },
      { id: 'ADR-005', by: 'pilot', title: 'ADR-005 Revocation takes effect at once', date: '2026-12-02', story: 'AT-15', status: 'adopted', path: 'docs/decisions/ADR-005-revocation-is-immediate.md', md: [
        '# ADR-005 Revocation takes effect at once',
        '| Date | Story | Status |', '|---|---|---|', '| 2026-12-02 | AT-15 | adopted |',
        '',
        '## Decision', 'A revoked link refuses the next page, without waiting for its end time.',
        '',
        '## Why', 'An owner who revokes a link means it now. A delay would read as a bug.',
      ].join('\n') },
      { id: 'ADR-002', by: 'pilot', title: 'ADR-002 Links expire on the device', date: '2026-09-21', story: 'AT-1', status: 'superseded', supersededBy: 'ADR-004', path: 'docs/decisions/ADR-002-links-expire-on-device.md', md: [
        '# ADR-002 Links expire on the device',
        '| Date | Story | Status | Superseded by |', '|---|---|---|---|', '| 2026-09-21 | AT-1 | superseded | [ADR-004](ADR-004-links-expire-server-side.md) |',
        '',
        '## Decision', 'The client hides the page at the end time.',
        '',
        '## Why', 'It avoided a server round trip on every page. This reason no longer holds: see ADR-004.',
      ].join('\n') },
    ],
    // Existing UML only: a PlantUML source with a committed pre-rendered image. Nothing is generated by Anvil.
    diagrams: [
      { id: 'link-states', title: 'Share link states', kind: 'State diagram', src: 'docs/diagrams/link-states.puml', img: 'docs/diagrams/link-states.png', puml: ['@startuml', 'title Share link states', '[*] --> Created', 'Created --> Active : opened by a reader', 'Active --> Expired : end time reached (TMP-01)', 'Active --> Revoked : owner revokes (AT-15)', 'Expired --> Expired : request refused, link_expired (REF-01)', 'Revoked --> Revoked : request refused', 'Expired --> [*]', 'Revoked --> [*]', '@enduml'] },
      { id: 'share-model', title: 'Share domain', kind: 'Class diagram', src: 'docs/diagrams/share-model.puml', img: 'docs/diagrams/share-model.png', puml: ['@startuml', 'title Share domain', 'class Document', 'class Link { ends_at : Time\\n status : Status }', 'class Reader', 'class PageRequest { opened_at : Time }', 'Document "1" --> "*" Link : shared through', 'Link "1" --> "*" PageRequest : receives', 'Reader "1" --> "*" PageRequest : sends', '@enduml'] },
    ],
    // kg.read shape: class, statement, by, freshness, neighbours by hop. Relation names live in the model; kg.read returns node and hop only.
    graph: {
      nodes: [
        { id: 'g-dec', cls: 'decision', ref: 'spec:sharing/ADR-004', st: 'Links expire on the server, never on the device.', by: 'pilot', fresh: 'fresh' },
        { id: 'g-ref', cls: 'specitem', ref: 'spec:sharing/REF-01', st: 'A request through an expired link is refused with link_expired. A 15 minute grace is proposed.', by: 'cli', fresh: 'to_recheck' },
        { id: 'g-old', cls: 'decision', ref: 'spec:sharing/ADR-002', st: 'Links expire on the device: the client hides the page at the end time.', by: 'pilot', fresh: 'fresh', withdrawn: true },
        { id: 'g-share', cls: 'codeanchor', ref: 'file:atlas:src/share.rs', st: 'The refusal is decided in src/share.rs.', by: 'agent:coder-at10', fresh: 'fresh' },
        { id: 'g-spec', cls: 'codeanchor', ref: 'file:atlas:docs/specs/share-expiry.md', st: 'The specification of expiring links is a file of the repository.', by: 'cli', fresh: 'fresh' },
        { id: 'g-grace', cls: 'codeanchor', ref: 'sym:atlas::share::Link::grace_ends', st: 'link.grace_ends: no Rust item resolves this name yet.', by: 'agent:spec-writer', fresh: 'unresolved' },
        { id: 'g-q', cls: 'question', ref: 'question:q-grace-downloads', st: 'Does a grace also apply to a download already started?', by: 'agent:spec-writer', fresh: 'fresh', open: true },
      ],
      // [from, relation, to]
      edges: [['g-dec', 'motivates', 'g-ref'], ['g-dec', 'supersedes', 'g-old'], ['g-dec', 'concerns', 'g-share'], ['g-dec', 'concerns', 'g-spec'], ['g-ref', 'concerns', 'g-grace'], ['g-ref', 'raises', 'g-q']],
    },
    // Related knowledge a decision review links to, only where this fixture carries the link.
    related: { 'ask:k1': ['dec:ADR-004', 'gn:g-ref'] },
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
    { n: 37, title: 'Bump the PDF library', state: 'open', author: 'dependabot', branch: 'deps/pdf-0.9', updated: '1 h', review: 'clarification asked, unrouted', gate: 'review needed', ci: [['fmt', 'pass'], ['clippy', 'pass'], ['nextest', 'pass', '230 passed']], decisions: 1, note: 'Opened outside Anvil; no story.',
      clarification: { at: '11:20', target: 'decision 1 · Bump the PDF library', text: 'Why does the default font change with this version?' } },
    { n: 27, title: 'Share page copy', state: 'merged', author: 'pilot', branch: 'copy-share', updated: 'yesterday', review: 'accepted by you', gate: 'merged', ci: [['fmt', 'pass'], ['nextest', 'pass', '205 passed']], decisions: 1 },
  ],
  // DA-C20: a clarification the pilot asked on a PR no session owns. Shown in Needs you, with its own action.
  orphanAsk: { id: 'k8', kind: 'clarify', critical: false, unrouted: true, title: '#37 Bump the PDF library: your clarification has no recipient', object: { type: 'pr', id: 37, view: 'review' },
    reason: 'You asked why the font default changed. No session owns this pull request, so nobody was asked.', blocks: ['merge of #37'], from: 'you · clarification at 11:20', age: '46 min', actions: ['route'],
    gist: [{ r: 'fact', t: 'You asked for an explanation of decision 1 of #37 at 11:20.', by: 'your clarification request' }, { r: 'unknown', t: 'Who should answer: #37 was opened outside Anvil and has no story.' }] },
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

  // Degraded scenarios (?scn=xNN). Each reuses the frames above with a patch; nothing here is engine output.
  scn: {
    x02: { title: 'A refused decision is withdrawn: the refusal stays owed', q: { view: 'pilot', ask: 'k2' }, pr: 476, head: '5a6b7c8', rev: 'r2', dropDecisions: ['d-subsets'],
      alert: { t: 'Report r2 no longer lists the decision you refused. Your refusal is still owed until you acknowledge the withdrawal.', where: '#476 · review r2 · head 5a6b7c8', tag: ['need', 'refusal owed'], raisedBy: 'B report r2 · decision withdrawn by the analyzer' },
      since: { kind: 'refusal', at: 'Dec 18 · 16:40', rev: 'r1', head: '2ee6b939', changed: [['stale', 'report r2 replaces r1'], ['stale', 'the decision you refused is no longer in the report'], ['pass', 'the other decision is unchanged']] },
      outstandingRejections: [{ id: 'o-476-1', decision: 'd-subsets', title: 'Check 5 tests modules one at a time', rev: 'r1', head: '2ee6b939', at: 'Dec 18 · 16:40', reason: 'Contradicts RG-ST04-5.2 item 5', state: 'withdrawn' }] },
    x03: { title: 'Report unavailable after a refusal', q: { view: 'pilot', ask: 'k2' }, pr: 476, head: '5a6b7c8', rev: 'r2', report: 'unavailable',
      alert: { t: 'No report exists for head 5a6b7c8: the analyzers did not finish. Anvil cannot say what changed.', where: '#476 · head 5a6b7c8', tag: ['unknown', 'report unavailable'], raisedBy: 'B report status · unavailable' },
      since: { kind: 'refusal', at: 'Dec 18 · 16:40', rev: 'r1', head: '2ee6b939', changed: [['unknown', 'unknown: no report for the new head']] },
      outstandingRejections: [{ id: 'o-476-1', decision: 'd-subsets', title: 'Check 5 tests modules one at a time', rev: 'r1', head: '2ee6b939', at: 'Dec 18 · 16:40', reason: 'Contradicts RG-ST04-5.2 item 5', state: 'owed' }] },
    x04: { title: 'One refusal inherited by two successor decisions', q: { view: 'pilot', ask: 'k2' }, pr: 476, head: '5a6b7c8', rev: 'r2',
      alert: { t: 'Your refused decision was split in two at head 5a6b7c8. Each successor carries your refusal as its own obligation.', where: '#476 · review r2', tag: ['need', 'refusal inherited'], raisedBy: 'B report r2 · decision split by the analyzer' },
      since: { kind: 'refusal', at: 'Dec 18 · 16:40', rev: 'r1', head: '2ee6b939', changed: [['stale', 'report r2 replaces r1'], ['stale', '1 decision became 2']] },
      decisions: [
        { id: 'd-sub-a', category: 'test', importance: 'high', title: 'Check 5 tests modules one at a time, up to 6 modules', short: 'Up to 6 modules', before: { t: 'Up to 6 modules, check 5 ran every non-empty subset.', r: 'fact', by: 'observed in the code' }, after: { t: 'Up to 6 modules, check 5 runs each module alone.', r: 'fact', by: 'observed in the code' }, rationale: { t: 'No source records a reason.', r: 'unknown' }, risks: [{ t: 'Interactions between two enabled modules are no longer checked.', r: 'reading', by: 'Anvil reads' }], questions: [], guarantees: [], evidence: [] },
        { id: 'd-sub-b', category: 'test', importance: 'normal', title: 'Check 5 tests modules one at a time, above 6 modules', short: 'Above 6 modules', before: { t: 'Above 6 modules, check 5 ran singles and pairs.', r: 'fact', by: 'observed in the code' }, after: { t: 'Above 6 modules, check 5 runs each module alone.', r: 'fact', by: 'observed in the code' }, rationale: { t: 'No source records a reason.', r: 'unknown' }, risks: [], questions: [], guarantees: [], evidence: [] },
      ],
      outstandingRejections: [{ id: 'o-476-1', decision: 'd-subsets', title: 'Check 5 tests modules one at a time', rev: 'r1', head: '2ee6b939', at: 'Dec 18 · 16:40', reason: 'Contradicts RG-ST04-5.2 item 5', state: 'owed', inheritedBy: ['d-sub-a', 'd-sub-b'] }] },
    x05: { title: 'Session lost, then a new attempt', q: { view: 'work', item: 'AT-11' }, note: 'AT-11 attempt 1 is lost and attempt 2 holds the worktree lock. Which session has authority, what is observed, what you may do.' },
    x06: { title: 'main integrated, identical patch: your verdict is kept, checks must re-run', q: { view: 'pilot', ask: 'k3' }, pr: 33, head: 'a7c3e19', rev: 'r4', identicalPatch: { id: '4c2e91a', carried: { head: '9f8e7d6', rev: 'r3' } },
      since: { kind: 'acceptance', applies: true, rev: 'r3', head: '9f8e7d6', changed: [['pass', 'patch identical (patch id 4c2e91a)'], ['stale', 'base moved: main integrated'], ['unknown', 'checks not run on the new head']] } },
    x07: { title: 'Proposed rule with an unresolved name: not evaluable', q: { view: 'law' }, note: 'REF-01 v2 names link.grace_ends, which no Rust item resolves. The Bench cannot evaluate the proposed rule.' },
    x08: { title: 'Concurrent law save refused', q: { view: 'law' }, base: 'r12', main: 'r13', theirs: { by: 'spec-writer · AT-9', at: '11:58', line: 15, text: '\\invariant INV-01 "A page is served only to a reader in the link\'s audience"' } },
    x09: { title: 'Pull request without a story, clarification unrouted', q: { view: 'work', projection: 'pulls', pr: '37' }, note: '#37 was opened outside Anvil. Your clarification has no recipient: it is in Needs you too.' },
    x10: { title: 'Stale decision at 390 px: which verdict no longer applies', q: { view: 'pilot', ask: 'k4' }, note: 'Open at 390 px wide.' },
    x11: { title: 'Understanding an existing product (common scenario 5)', q: { view: 'knowledge', kn: 'doc:spec' }, note: 'Read the specification, follow REF-01 into Laws and come back through "Explained in", open the link states diagram and its source, then read ADR-004 and its superseded predecessor.' },
  },

  // General agent (RC-G): answers about the focused screen, cites what it read, decides nothing.
  assistant: {
    pilot: { q: 'What should I do first?', a: 'Start with #33: it is critical, it blocks the merge of AT-10, and it needs 25 minutes. Then REF-01, which unblocks two tasks of AT-12.', cites: ['ask #33 · critical', 'ask REF-01 · blocks 2'] },
    review: { q: 'Why does this decision contradict the spec?', a: 'RG-ST04-5.2 item 5 asks check 5 to run every subset of modules. The new subsets() returns each module alone. The rule id was removed from the code comment, the rule is still in the spec.', cites: ['evidence 1 · .ctdd/stories/ST-04/02_specs.md l.205', 'evidence 3 · conformance.rs l.68–72'] },
    law: { q: 'What does "unstruck" mean on TMP-01?', a: 'Its tests ran but never exercised the rule: 0 activations of the 10 required. Nothing proves links actually expire. A test that creates a link and crosses its end time would strike it.', cites: ['TMP-01 verdict · 0 of 10 · f52a19c'] },
    pulls: { q: 'Why is #29 not mergeable?', a: 'Two reasons: clippy fails on one warning, and the head changed after you accepted the upload limit, so your acceptance is stale.', cites: ['#29 · clippy fail', '#29 · review stale'] },
  },
}
