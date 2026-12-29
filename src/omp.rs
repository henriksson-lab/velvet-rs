//! Portable lowering of Velvet's OpenMP directives.
//!
//! Loops use OpenMP's default static schedule on a persistent worker pool, as
//! libgomp does. `OMP_NUM_THREADS` sets the number of workers.
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::any::Any;
use std::ffi::{c_int, c_uint};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// One lock per graph node or hash bucket, so size matters: libgomp's
/// `omp_lock_t` takes four bytes, this takes one. The sections it guards are a
/// few memory accesses long, so waiting threads spin before yielding.
pub(crate) struct omp_lock_t(AtomicBool);

pub(crate) unsafe fn omp_init_lock(lock: *mut omp_lock_t) {
    lock.write(omp_lock_t(AtomicBool::new(false)));
}
#[inline]
pub(crate) unsafe fn omp_set_lock(lock: *mut omp_lock_t) {
    if omp_test_lock(lock) == 0 {
        wait_for(&(*lock).0);
    }
}
#[cold]
fn wait_for(lock: &AtomicBool) {
    let mut spins = 0;
    loop {
        if !lock.load(Ordering::Relaxed) && !lock.swap(true, Ordering::Acquire) {
            return;
        }
        pause(&mut spins);
    }
}
/// Unwinds a thread that stopped waiting because another one failed.
struct GaveUp;

/// Collects how the threads of a region failed, to report the actual error
/// rather than one of the threads that gave up because of it.
#[derive(Default)]
struct Failure(Mutex<Option<Box<dyn Any + Send>>>);

impl Failure {
    fn watch(&self, work: impl FnOnce()) {
        if let Err(payload) = catch_unwind(AssertUnwindSafe(work)) {
            if !crate::platform::abandoned() {
                // A genuine panic, unlike `exit`, has not told the others yet.
                let _ = catch_unwind(|| crate::platform::exit(1));
            }
            let mut first = self.0.lock().unwrap_or_else(|e| e.into_inner());
            if first.as_ref().is_none_or(|other| other.is::<GaveUp>()) {
                *first = Some(payload);
            }
        }
    }
    fn report(self) {
        if let Some(payload) = self.0.into_inner().unwrap_or_else(|e| e.into_inner()) {
            resume_unwind(payload);
        }
    }
}

/// Waits a little, and gives up if another thread ended the run: whatever is
/// being waited for may then never happen.
pub(crate) fn pause(spins: &mut u32) {
    if *spins < 64 {
        *spins += 1;
        std::hint::spin_loop();
    } else {
        // Where a panic aborts, the failing thread ends the process itself.
        if crate::platform::abandoned() && !cfg!(panic = "abort") {
            resume_unwind(Box::new(GaveUp));
        }
        std::thread::yield_now();
    }
}
#[inline]
pub(crate) unsafe fn omp_test_lock(lock: *mut omp_lock_t) -> c_int {
    (!(*lock).0.swap(true, Ordering::Acquire)).into()
}
#[inline]
pub(crate) unsafe fn omp_unset_lock(lock: *mut omp_lock_t) {
    (*lock).0.store(false, Ordering::Release);
}

static THREADS: AtomicUsize = AtomicUsize::new(0);

fn threads() -> usize {
    match THREADS.load(Ordering::Relaxed) {
        0 => {
            let count = std::env::var("OMP_NUM_THREADS")
                .ok()
                .and_then(|value| value.split(',').next()?.trim().parse().ok())
                .filter(|&count: &usize| count > 0)
                .or_else(|| std::thread::available_parallelism().ok().map(Into::into))
                .unwrap_or(1)
                .min(c_int::MAX as usize);
            // A concurrent omp_set_num_threads wins.
            match THREADS.compare_exchange(0, count, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => count,
                Err(current) => current,
            }
        }
        count => count,
    }
}

pub(crate) fn omp_get_max_threads() -> c_int {
    threads() as c_int
}
pub(crate) fn omp_set_num_threads(count: c_int) {
    THREADS.store(count.max(1) as usize, Ordering::Relaxed);
}
/// Nested regions always get a full team here.
pub(crate) fn omp_set_nested(_nested: c_int) {}
pub(crate) fn omp_get_thread_num() -> c_int {
    rayon::current_thread_index().unwrap_or(0) as c_int
}

fn pool() -> &'static ThreadPool {
    static POOL: OnceLock<ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        ThreadPoolBuilder::new()
            .num_threads(threads())
            .thread_name(|index| format!("velvet-{index}"))
            .build()
            .unwrap_or_else(|error| {
                crate::platform::fail(format!("Could not start worker threads: {error}"))
            })
    })
}

/// Runs both sections of a `parallel sections` region on their own threads.
pub(crate) unsafe fn sections<F: Fn(c_uint)>(section: F) {
    let shared = Shared(&section);
    let failure = Failure::default();
    std::thread::scope(|scope| {
        let first =
            std::thread::Builder::new().spawn_scoped(scope, || failure.watch(|| (shared.get())(1)));
        failure.watch(|| {
            if let Err(error) = first {
                crate::platform::fail(format!("Could not start a thread: {error}"));
            }
            (shared.get())(2);
        });
    });
    failure.report();
}

pub(crate) unsafe fn critical<T>(work: impl FnOnce() -> T) -> T {
    static CRITICAL: Mutex<()> = Mutex::new(());
    let _guard = CRITICAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    work()
}

/// The contiguous share of `count` iterations given to `worker`.
fn chunk(count: i64, worker: i64, workers: i64) -> std::ops::Range<i64> {
    let base = count / workers;
    let extra = count % workers;
    let first = base * worker + worker.min(extra);
    first..first + base + i64::from(worker < extra)
}

pub(crate) unsafe fn for_each<T: Copy + TryFrom<i64>>(
    start: T,
    count: i64,
    step: i32,
    threads: u32,
    work: impl Fn(T),
) where
    i64: From<T>,
{
    let start = i64::from(start);
    parallel(threads as usize, &|worker, workers| {
        for offset in chunk(count, worker, workers) {
            // Every index lies within the caller's loop bounds, which are of type T.
            if let Ok(index) = T::try_from(start + offset * step as i64) {
                work(index);
            }
        }
    });
}

pub(crate) unsafe fn sum(count: i64, work: impl Fn(crate::src::globals::IDnum, &mut i64)) -> i64 {
    let total = AtomicI64::new(0);
    parallel(0, &|worker, workers| {
        let mut partial = 0;
        for offset in chunk(count, worker, workers) {
            work(offset as crate::src::globals::IDnum, &mut partial);
        }
        total.fetch_add(partial, Ordering::Relaxed);
    });
    total.into_inner()
}

/// Passes a region body holding raw pointers to the workers.
///
/// Callers must uphold the shared-memory rules of the OpenMP directive being
/// lowered; every region joins its workers before returning, so the borrow
/// stays valid.
struct Shared<'a, F>(&'a F);
unsafe impl<F> Sync for Shared<'_, F> {}
impl<F> Shared<'_, F> {
    fn get(&self) -> &F {
        self.0
    }
}

unsafe fn parallel<F: Fn(i64, i64)>(limit: usize, work: &F) {
    let pool = pool();
    let workers = match limit {
        0 => pool.current_num_threads(),
        limit => limit.min(pool.current_num_threads()),
    };
    let shared = Shared(work);
    let failure = Failure::default();
    pool.broadcast(|context| {
        if context.index() < workers {
            failure.watch(|| (shared.get())(context.index() as i64, workers as i64));
        }
    });
    failure.report();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Original;

    /// Workers waiting for one that panicked stop, and its panic is reported.
    #[test]
    fn panics_release_waiting_threads() {
        omp_set_num_threads(4);
        let held = omp_lock_t(AtomicBool::new(true));
        let lock = &raw const held as usize;
        for failing in 0..2 {
            crate::platform::reset_abandoned();
            let result = catch_unwind(|| unsafe {
                for_each(0i32, 4, 1, 0, |index| {
                    if index == failing {
                        resume_unwind(Box::new(Original));
                    }
                    omp_set_lock(lock as *mut omp_lock_t);
                })
            });
            assert!(result.unwrap_err().is::<Original>());
            crate::platform::reset_abandoned();
            let result = catch_unwind(|| unsafe {
                sections(|section| {
                    if section == failing as c_uint + 1 {
                        resume_unwind(Box::new(Original));
                    }
                    omp_set_lock(lock as *mut omp_lock_t);
                })
            });
            assert!(result.unwrap_err().is::<Original>());
        }
        let failure = Failure::default();
        failure.watch(|| resume_unwind(Box::new(GaveUp)));
        failure.watch(|| resume_unwind(Box::new(Original)));
        failure.watch(|| resume_unwind(Box::new(GaveUp)));
        let result = catch_unwind(AssertUnwindSafe(|| failure.report()));
        assert!(result.unwrap_err().is::<Original>());
        crate::platform::reset_abandoned();
    }

    #[test]
    fn chunks_cover_each_iteration_once() {
        for workers in 1..9 {
            for count in 0..40 {
                let all: Vec<i64> = (0..workers)
                    .flat_map(|w| chunk(count, w, workers))
                    .collect();
                assert_eq!(all, (0..count).collect::<Vec<_>>());
            }
        }
    }
}
