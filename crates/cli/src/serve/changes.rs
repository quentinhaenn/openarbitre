//! Change generation and parked change requests, pure (RG-ST35-2.4, 4.5; archi 3.3).

use std::collections::VecDeque;

/// Most parked requests; a ninth answers the oldest with 204.
pub const MAX_PARKED: usize = 8;

/// What a parked request is answered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Generation(u64),
    /// Evicted to make room: the client asks again.
    NoContent,
    /// The server is stopping.
    Unavailable,
}

type Respond = Box<dyn FnOnce(Answer) + Send>;

#[derive(Default)]
pub struct Changes {
    generation: u64,
    parked: VecDeque<Respond>,
}

#[allow(dead_code)] // T-5 wires the watcher
impl Changes {
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn parked(&self) -> usize {
        self.parked.len()
    }

    /// A client at `since`: answered at once if the generation moved, else parked.
    // ponytail: `respond` runs under the caller's lock; a slow socket write would stall it.
    pub fn park(&mut self, since: u64, respond: Respond) {
        if since != self.generation {
            return respond(Answer::Generation(self.generation));
        }
        self.parked.push_back(respond);
        if self.parked.len() > MAX_PARKED
            && let Some(oldest) = self.parked.pop_front()
        {
            oldest(Answer::NoContent);
        }
    }

    /// A real store change: new generation, every parked request answered with it.
    pub fn bump_and_answer(&mut self) {
        self.generation += 1;
        self.answer_all(Answer::Generation(self.generation));
    }

    pub fn answer_all(&mut self, answer: Answer) {
        for r in self.parked.drain(..) {
            r(answer);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    type Log = Arc<Mutex<Vec<(usize, Answer)>>>;

    fn park(c: &mut Changes, log: &Log, id: usize, since: u64) {
        let log = Arc::clone(log);
        c.park(since, Box::new(move |a| log.lock().unwrap().push((id, a))));
    }

    #[test]
    fn a_bump_answers_every_parked_request_with_the_new_generation() {
        let (mut c, log) = (Changes::default(), Log::default());
        park(&mut c, &log, 1, 0);
        park(&mut c, &log, 2, 0);
        assert_eq!(c.parked(), 2);
        c.bump_and_answer();
        assert_eq!(
            *log.lock().unwrap(),
            vec![(1, Answer::Generation(1)), (2, Answer::Generation(1))]
        );
        assert_eq!((c.parked(), c.generation()), (0, 1));
    }

    #[test]
    fn an_old_since_is_answered_at_once() {
        let (mut c, log) = (Changes::default(), Log::default());
        c.bump_and_answer();
        park(&mut c, &log, 1, 0);
        assert_eq!(*log.lock().unwrap(), vec![(1, Answer::Generation(1))]);
        assert_eq!(c.parked(), 0);
    }

    #[test]
    fn the_ninth_park_evicts_the_oldest_with_no_content() {
        let (mut c, log) = (Changes::default(), Log::default());
        for id in 0..9 {
            park(&mut c, &log, id, 0);
        }
        assert_eq!(*log.lock().unwrap(), vec![(0, Answer::NoContent)]);
        assert_eq!(c.parked(), 8);
    }

    #[test]
    fn answer_all_unavailable() {
        let (mut c, log) = (Changes::default(), Log::default());
        park(&mut c, &log, 7, 0);
        c.answer_all(Answer::Unavailable);
        assert_eq!(*log.lock().unwrap(), vec![(7, Answer::Unavailable)]);
        assert_eq!((c.parked(), c.generation()), (0, 0));
    }
}
