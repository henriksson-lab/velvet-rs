// Lowering of Velvet's OpenMP directives to the GNU OpenMP runtime.
use std::ffi::{c_int, c_uint, c_void};
use std::sync::atomic::{AtomicI64, Ordering};

type Worker = unsafe extern "C" fn(*mut c_void);

#[link(name = "gomp")]
extern "C" {
    fn GOMP_parallel(worker: Worker, data: *mut c_void, threads: c_uint, flags: c_uint);
    fn GOMP_parallel_sections(
        worker: Worker,
        data: *mut c_void,
        threads: c_uint,
        sections: c_uint,
        flags: c_uint,
    );
    fn GOMP_sections_next() -> c_uint;
    fn GOMP_sections_end_nowait();
    fn GOMP_critical_start();
    fn GOMP_critical_end();
    fn omp_get_thread_num() -> c_int;
    fn omp_get_num_threads() -> c_int;
}

unsafe extern "C" fn call<F: Fn()>(data: *mut c_void) {
    (&*data.cast::<F>())();
}

unsafe extern "C" fn run_sections<F: Fn(c_uint)>(data: *mut c_void) {
    let section = &*data.cast::<F>();
    loop {
        let number = GOMP_sections_next();
        if number == 0 {
            break;
        }
        section(number);
    }
    GOMP_sections_end_nowait();
}

// Callers must uphold the same shared-memory and aliasing rules as the
// OpenMP directive being lowered. The runtime joins all workers before
// returning, so each closure borrowed by a worker stays alive.
pub(crate) unsafe fn sections<F: Fn(c_uint)>(section: F) {
    GOMP_parallel_sections(
        run_sections::<F>,
        (&raw const section).cast_mut().cast(),
        0,
        2,
        0,
    );
}

pub(crate) unsafe fn critical<T>(work: impl FnOnce() -> T) -> T {
    GOMP_critical_start();
    let result = work();
    GOMP_critical_end();
    result
}

// The default schedule splits the iteration space into contiguous chunks.
fn chunk(count: i64) -> std::ops::Range<i64> {
    let (worker, workers) = unsafe {
        (
            i64::from(omp_get_thread_num()),
            i64::from(omp_get_num_threads()),
        )
    };
    let base = count / workers;
    let extra = count % workers;
    let first = base * worker + worker.min(extra);
    let len = base + i64::from(worker < extra);
    first..first + len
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
    let worker = || {
        for offset in chunk(count) {
            work(
                T::try_from(i64::from(start) + offset * step as i64)
                    .ok()
                    .unwrap(),
            );
        }
    };
    parallel(threads, &worker);
}

pub(crate) unsafe fn sum(count: i64, work: impl Fn(crate::src::globals::IDnum, &mut i64)) -> i64 {
    let total = AtomicI64::new(0);
    let worker = || {
        let mut partial = 0;
        for offset in chunk(count) {
            work(offset as crate::src::globals::IDnum, &mut partial);
        }
        total.fetch_add(partial, Ordering::Relaxed);
    };
    parallel(0, &worker);
    total.into_inner()
}

unsafe fn parallel<F: Fn()>(threads: u32, worker: &F) {
    GOMP_parallel(
        call::<F>,
        (worker as *const F).cast_mut().cast(),
        threads,
        0,
    );
}
