use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

// threads that stay here waiting for work. Starting new ones in each frame took longer than
// some of the work, above all on windows

/// more cores than this don't help, waking them up takes longer
const MOST: usize = 8;

type Job<'a> = dyn Fn(usize) + Sync + 'a;

/// something that has to be done a number of times, in any order
struct Round {
    job: &'static Job<'static>,
    count: usize,
    next: AtomicUsize,
    left: AtomicUsize,
    failed: AtomicBool,
}

impl Round {
    /// take turns until there are no more
    fn work(&self, crew: &Crew) {
        loop {
            let turn = self.next.fetch_add(1, Ordering::Relaxed);
            if turn >= self.count {
                return;
            }
            if catch_unwind(AssertUnwindSafe(|| (self.job)(turn))).is_err() {
                self.failed.store(true, Ordering::Relaxed);
            }
            if self.left.fetch_sub(1, Ordering::AcqRel) == 1 {
                // whoever waits is either before looking at the number or already asleep
                drop(crew.round.lock());
                crew.ended.notify_all();
            }
        }
    }
}

struct Crew {
    /// the last round, and how many there have been
    round: Mutex<(usize, Option<Arc<Round>>)>,
    started: Condvar,
    ended: Condvar,
    /// only one round at a time
    busy: Mutex<()>,
}

/// how many threads work at the same time, with the one that asks
pub fn hands() -> usize {
    static HANDS: OnceLock<usize> = OnceLock::new();
    *HANDS.get_or_init(|| {
        let cores = std::thread::available_parallelism();
        cores.map_or(1, |cores| cores.get().min(MOST))
    })
}

fn crew() -> &'static Crew {
    static CREW: OnceLock<Crew> = OnceLock::new();
    static STARTED: OnceLock<()> = OnceLock::new();
    let crew = CREW.get_or_init(|| Crew {
        round: Mutex::default(),
        started: Condvar::new(),
        ended: Condvar::new(),
        busy: Mutex::default(),
    });
    STARTED.get_or_init(|| {
        for _ in 1..hands() {
            std::thread::spawn(|| stay(crew));
        }
    });
    crew
}

fn stay(crew: &Crew) {
    let mut seen = 0;
    loop {
        let round = {
            let mut last = crew.round.lock().unwrap();
            while last.0 == seen {
                last = crew.started.wait(last).unwrap();
            }
            seen = last.0;
            last.1.clone()
        };
        if let Some(round) = round {
            round.work(crew);
        }
    }
}

/// do a job for each number below count, and come back when all of them are done
pub fn share(count: usize, job: &Job) {
    let crew = crew();
    let busy = crew.busy.try_lock();
    if busy.is_err() || count < 2 {
        // someone else has them, or it is not worth it
        return (0..count).for_each(job);
    }
    // SAFETY: nobody calls the job after the last turn has ended, and this function doesn't
    // leave before that, not even when a job fails. The rounds that stay behind only see that
    // there are no more turns
    let job = unsafe { std::mem::transmute::<&Job, &'static Job<'static>>(job) };
    let round = Arc::new(Round {
        job,
        count,
        next: AtomicUsize::new(0),
        left: AtomicUsize::new(count),
        failed: AtomicBool::new(false),
    });
    {
        let mut last = crew.round.lock().unwrap();
        *last = (last.0 + 1, Some(round.clone()));
    }
    crew.started.notify_all();
    round.work(crew);
    let mut last = crew.round.lock().unwrap();
    while round.left.load(Ordering::Acquire) > 0 {
        last = crew.ended.wait(last).unwrap();
    }
    last.1 = None;
    drop((last, busy));
    assert!(!round.failed.load(Ordering::Relaxed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_done_once() {
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for count in 0..300 {
                        let done: Vec<AtomicUsize> = (0..count).map(|_| 0.into()).collect();
                        share(count, &|i| {
                            done[i].fetch_add(1, Ordering::Relaxed);
                        });
                        assert!(done.iter().all(|one| one.load(Ordering::Relaxed) == 1));
                    }
                });
            }
        });
        // a job that fails doesn't leave the others waiting forever
        let bad = || share(20, &|i| assert_ne!(i, 7));
        assert!(catch_unwind(bad).is_err());
        share(20, &|_| {});
    }
}
