//! One `source refresh` in flight (ST-34 RG-ST34-5.3): a call arriving during a run waits for it
//! and returns its result. No thread, no timer: a request starts the work, a request ends it.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::cli::Outcome;

static DONE: AtomicU64 = AtomicU64::new(0);
static LAST: Mutex<Option<Outcome>> = Mutex::new(None);

/// Runs `run` unless another call finished one while this one waited its turn.
pub fn joined(run: impl FnOnce() -> Outcome) -> Outcome {
    let arrived = DONE.load(Ordering::SeqCst);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if DONE.load(Ordering::SeqCst) > arrived
        && let Some(r) = last.as_ref()
    {
        return r.clone();
    }
    let r = run();
    *last = Some(r.clone());
    DONE.fetch_add(1, Ordering::SeqCst);
    r
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::thread;
    use std::time::Duration;

    use arbitre_core::Value;

    use super::*;

    #[test]
    fn a_call_during_a_run_returns_its_result_and_runs_nothing() {
        let runs = AtomicUsize::new(0);
        let slow = || {
            runs.fetch_add(1, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(300));
            Ok(Value::Int(7))
        };
        thread::scope(|s| {
            let a = s.spawn(|| joined(slow));
            thread::sleep(Duration::from_millis(100));
            let b = s.spawn(|| {
                joined(|| {
                    runs.fetch_add(1, Ordering::SeqCst);
                    Ok(Value::Int(8))
                })
            });
            assert_eq!(a.join().unwrap(), Ok(Value::Int(7)));
            assert_eq!(b.join().unwrap(), Ok(Value::Int(7)));
        });
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        // Nothing in flight: the next call runs.
        assert_eq!(joined(|| Ok(Value::Int(9))), Ok(Value::Int(9)));
    }
}
