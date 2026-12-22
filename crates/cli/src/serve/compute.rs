//! Long local computations, kept off the HTTP workers (ST-225): the queue is pure, the threads are in `serve`.

use std::collections::VecDeque;

use super::routes::Req;

/// Threads that run them: one more than the analyses, for the summary reads.
pub const THREADS: usize = MAX_ANALYSES + 1;
/// Most requests other than `diff.summary` running.
const MAX_ANALYSES: usize = 2;
/// Most distinct requests waiting; one more pushes out the oldest.
pub const MAX_WAITING: usize = 8;

/// A whole request: two with equal keys get the same answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub req: Req,
    pub body: Vec<u8>,
}

/// Whether the request `url` (path and query) is computed off the HTTP workers.
pub fn computes(url: &str) -> bool {
    matches!(
        url.split('?').next(),
        Some("/api/diff.report" | "/api/diff.summary" | "/api/diff.summarize")
    )
}

/// `diff.summary` reads what is stored in most cases, so it never waits for the analyses.
fn reads(key: &Key) -> bool {
    key.req.url.split('?').next() == Some("/api/diff.summary")
}

/// Who gets the answer, and the page that asked when it says so.
type Waiter<W> = (Option<String>, W);

/// Requests waiting and running; `W` is who gets the answer.
pub struct Queue<W> {
    /// Oldest first.
    waiting: VecDeque<(Key, Vec<Waiter<W>>)>,
    running: Vec<(Key, Vec<Waiter<W>>)>,
}

impl<W> Default for Queue<W> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            running: Vec::new(),
        }
    }
}

impl<W> Queue<W> {
    /// Adds a request, as the newest; one that waits already is joined. A `page` keeps one waiting request: its
    /// earlier ones are pushed out, and what nobody waits for any more never runs. Returns the waiters pushed out.
    pub fn push(&mut self, key: Key, page: Option<String>, waiter: W) -> Vec<W> {
        let mut out = Vec::new();
        if page.is_some() {
            for (_, waiters) in &mut self.waiting {
                let gone = waiters.extract_if(.., |(p, _)| *p == page);
                out.extend(gone.map(|(_, w)| w));
            }
            self.waiting.retain(|(_, waiters)| !waiters.is_empty());
        }
        let same = self.waiting.iter().position(|(k, _)| *k == key);
        let mut waiters = same
            .and_then(|i| self.waiting.remove(i))
            .map_or_else(Vec::new, |(_, w)| w);
        waiters.push((page, waiter));
        self.waiting.push_back((key, waiters));
        if self.waiting.len() > MAX_WAITING
            && let Some((_, oldest)) = self.waiting.pop_front()
        {
            out.extend(oldest.into_iter().map(|(_, w)| w));
        }
        out
    }

    /// Starts the newest waiting request whose key is not running, within `MAX_ANALYSES`.
    pub fn take(&mut self) -> Option<Key> {
        let running = &self.running;
        let full = running.iter().filter(|(r, _)| !reads(r)).count() >= MAX_ANALYSES;
        let i = self
            .waiting
            .iter()
            .rposition(|(k, _)| (reads(k) || !full) && running.iter().all(|(r, _)| r != k))?;
        let job = self.waiting.remove(i)?;
        let key = job.0.clone();
        self.running.push(job);
        Some(key)
    }

    /// Ends the running `key`: who gets its answer.
    pub fn finish(&mut self, key: &Key) -> Vec<W> {
        let Some(i) = self.running.iter().position(|(k, _)| k == key) else {
            return Vec::new();
        };
        let (_, waiters) = self.running.swap_remove(i);
        waiters.into_iter().map(|(_, w)| w).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody pushed out.
    const NONE: Vec<usize> = Vec::new();

    fn key(url: &str, body: &str) -> Key {
        Key {
            req: Req {
                method: "POST".into(),
                url: url.into(),
                hosts: vec!["localhost:8406".into()],
                origins: vec![],
                fetch_sites: vec![],
                presence: vec![],
                content_length: Some(body.len() as u64),
            },
            body: body.into(),
        }
    }

    fn pr(n: usize) -> Key {
        key("/api/diff.report", &format!("{{\"pr\":\"o/r#{n}\"}}"))
    }

    #[test]
    fn only_the_three_analysis_routes_are_computed_apart() {
        for (url, want) in [
            ("/api/diff.report", true),
            ("/api/diff.summarize", true),
            ("/api/diff.summary?input=%7B%7D", true),
            ("/api/diff.summary", true),
            ("/api/diff.excerpt?input=%7B%7D", false),
            ("/api/diff.reports", false),
            ("/api/pilot/diff.report", false),
            ("/api/actions", false),
            ("/api/prs.list?x=/api/diff.report", false),
            ("/diff.report", false),
        ] {
            assert_eq!(computes(url), want, "{url}");
        }
    }

    #[test]
    fn the_newest_request_runs_first() {
        let mut q: Queue<usize> = Queue::default();
        for n in 1..=3 {
            assert_eq!(q.push(pr(n), None, n), NONE);
        }
        assert_eq!(q.take(), Some(pr(3)));
        assert_eq!(q.take(), Some(pr(2)));
        assert_eq!(q.finish(&pr(3)), vec![3]);
        assert_eq!(q.take(), Some(pr(1)));
        assert_eq!(q.take(), None);
    }

    #[test]
    fn reports_leave_a_thread_to_a_summary_read() {
        let mut q: Queue<usize> = Queue::default();
        let read = key("/api/diff.summary?input=%7B%7D", "");
        q.push(read.clone(), None, 9);
        q.push(pr(1), None, 1);
        q.push(key("/api/diff.summarize", "{}"), None, 2);
        q.push(pr(3), None, 3);
        assert_eq!(q.take(), Some(pr(3)));
        assert_eq!(q.take(), Some(key("/api/diff.summarize", "{}")));
        assert_eq!(q.take(), Some(read.clone()), "older than the third report");
        assert_eq!(q.take(), None);
        q.finish(&read);
        assert_eq!(q.take(), None, "two analyses run");
        q.finish(&pr(3));
        assert_eq!(q.take(), Some(pr(1)));
    }

    #[test]
    fn identical_waiting_requests_run_once_and_come_back_to_the_front() {
        let mut q: Queue<usize> = Queue::default();
        q.push(pr(1), None, 10);
        q.push(pr(2), None, 20);
        q.push(pr(1), None, 11);
        assert_eq!(q.take(), Some(pr(1)));
        assert_eq!(q.finish(&pr(1)), vec![10, 11]);
        assert_eq!(q.take(), Some(pr(2)));
        assert_eq!(q.finish(&pr(2)), vec![20]);
        assert_eq!(q.take(), None);
    }

    #[test]
    fn a_request_identical_to_a_running_one_waits_then_runs() {
        let mut q: Queue<usize> = Queue::default();
        q.push(pr(1), None, 10);
        assert_eq!(q.take(), Some(pr(1)));
        q.push(pr(1), None, 11);
        assert_eq!(q.take(), None, "never twice at once");
        assert_eq!(
            q.finish(&pr(1)),
            vec![10],
            "an answer older than request 11"
        );
        assert_eq!(q.take(), Some(pr(1)));
        assert_eq!(q.finish(&pr(1)), vec![11]);
    }

    #[test]
    fn a_running_key_does_not_hold_back_the_others() {
        let mut q: Queue<usize> = Queue::default();
        q.push(pr(1), None, 10);
        q.take();
        q.push(pr(2), None, 20);
        q.push(pr(1), None, 11);
        assert_eq!(q.take(), Some(pr(2)));
    }

    #[test]
    fn another_presence_or_body_is_another_request() {
        let mut q: Queue<usize> = Queue::default();
        let mut window = pr(1);
        window.req.presence = vec!["secret".into()];
        q.push(pr(1), None, 1);
        q.push(window.clone(), None, 2);
        assert_eq!(q.take(), Some(window.clone()));
        assert_eq!(q.finish(&window), vec![2]);
        assert_eq!(q.take(), Some(pr(1)));
        assert_eq!(q.finish(&pr(1)), vec![1]);
    }

    #[test]
    fn the_ninth_waiting_request_pushes_out_the_oldest_with_all_its_waiters() {
        let mut q: Queue<usize> = Queue::default();
        q.push(pr(0), None, 99);
        q.take();
        q.push(pr(1), None, 1);
        q.push(pr(1), None, 101);
        for n in 2..=8 {
            assert_eq!(q.push(pr(n), None, n), NONE, "{n}");
        }
        assert_eq!(q.push(pr(9), None, 9), vec![1, 101]);
        assert_eq!(q.take(), Some(pr(9)));
        assert_eq!(
            q.finish(&pr(0)),
            vec![99],
            "a running one is never pushed out"
        );
    }

    fn page(p: &str) -> Option<String> {
        Some(p.into())
    }

    #[test]
    fn thirty_selections_of_one_page_leave_one_waiting_request() {
        let mut q: Queue<usize> = Queue::default();
        q.push(pr(1), page("a"), 1);
        assert_eq!(q.take(), Some(pr(1)));
        assert_eq!(q.push(pr(2), page("a"), 2), NONE, "the running one stays");
        for n in 3..=30 {
            assert_eq!(q.push(pr(n), page("a"), n), vec![n - 1]);
        }
        assert_eq!(q.take(), Some(pr(30)));
        assert_eq!(q.take(), None, "the abandoned ones never run");
        assert_eq!(q.finish(&pr(1)), vec![1]);
    }

    #[test]
    fn a_page_never_pushes_out_what_another_page_or_a_client_without_one_waits_for() {
        let mut q: Queue<usize> = Queue::default();
        q.push(pr(1), page("a"), 1);
        q.push(pr(1), page("b"), 2);
        q.push(pr(2), None, 3);
        assert_eq!(q.push(pr(3), page("a"), 4), vec![1]);
        assert_eq!(q.take(), Some(pr(3)));
        assert_eq!(q.take(), Some(pr(2)));
        assert_eq!(q.finish(&pr(3)), vec![4]);
        assert_eq!(q.take(), Some(pr(1)));
        assert_eq!(q.finish(&pr(1)), vec![2]);
    }
}
