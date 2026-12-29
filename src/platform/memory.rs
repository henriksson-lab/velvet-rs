//! C-style allocation on Rust's global allocator, plus the sort upstream uses.
use super::*;
use std::alloc::{alloc, alloc_zeroed, dealloc, realloc as grow, Layout};
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};

/// Room for the block size, which C callers do not pass back to `free`.
/// Nothing in this crate needs more than eight-byte alignment.
const HEADER: usize = 8;

fn layout(size: usize) -> Option<Layout> {
    Layout::from_size_align(size.checked_add(HEADER)?, HEADER).ok()
}

/// The blocks of at least this size are listed, so that a failed run, which
/// unwinds past its calls of `free`, does not keep the bulk of its memory.
const LARGE: usize = 1 << 16;
static LARGE_BLOCKS: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());

fn large_blocks() -> MutexGuard<'static, BTreeSet<usize>> {
    LARGE_BLOCKS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Frees the large blocks that are still in use.
///
/// # Safety
/// Nothing may use memory of the failed run any more.
pub(crate) unsafe fn free_abandoned() {
    let blocks = core::mem::take(&mut *large_blocks());
    for start in blocks {
        free((start as *mut u8).add(HEADER).cast());
    }
}

unsafe fn finish(block: *mut u8, size: usize) -> *mut c_void {
    if block.is_null() {
        return NULL;
    }
    block.cast::<usize>().write(size);
    if size >= LARGE {
        large_blocks().insert(block as usize);
    }
    block.add(HEADER).cast()
}

pub(crate) unsafe fn malloc(size: usize) -> *mut c_void {
    layout(size).map_or(NULL, |layout| finish(alloc(layout), size))
}

/// Null on overflow of `count * size`, like C.
pub(crate) unsafe fn calloc(count: usize, size: usize) -> *mut c_void {
    let Some(size) = count.checked_mul(size) else {
        return NULL;
    };
    layout(size).map_or(NULL, |layout| finish(alloc_zeroed(layout), size))
}

pub(crate) unsafe fn realloc(block: *mut c_void, size: usize) -> *mut c_void {
    if block.is_null() {
        return malloc(size);
    }
    let start = block.cast::<u8>().sub(HEADER);
    let old_size = start.cast::<usize>().read();
    let (Some(old), Some(new)) = (layout(old_size), layout(size)) else {
        return NULL;
    };
    // Before the address can be given to another thread.
    if old_size >= LARGE {
        large_blocks().remove(&(start as usize));
    }
    let moved = finish(grow(start, old, new.size()), size);
    if moved.is_null() {
        // The old block stays as it was.
        finish(start, old_size);
    }
    moved
}

pub(crate) unsafe fn free(block: *mut c_void) {
    if !block.is_null() {
        let start = block.cast::<u8>().sub(HEADER);
        let size = start.cast::<usize>().read();
        if size >= LARGE {
            large_blocks().remove(&(start as usize));
        }
        if let Some(layout) = layout(size) {
            dealloc(start, layout);
        }
    }
}

pub(crate) unsafe fn memset(block: *mut c_void, byte: c_int, size: usize) -> *mut c_void {
    core::ptr::write_bytes(block.cast::<u8>(), byte as u8, size);
    block
}

pub(crate) unsafe fn memcpy(to: *mut c_void, from: *const c_void, size: usize) -> *mut c_void {
    core::ptr::copy_nonoverlapping(from.cast::<u8>(), to.cast::<u8>(), size);
    to
}

pub(crate) unsafe fn memcmp(a: *const c_void, b: *const c_void, size: usize) -> c_int {
    let a = core::slice::from_raw_parts(a.cast::<u8>(), size);
    let b = core::slice::from_raw_parts(b.cast::<u8>(), size);
    a.cmp(b) as c_int
}

type Compare = unsafe extern "C" fn(*const c_void, *const c_void) -> c_int;

/// Stable merge sort with the split and comparison order of glibc's `qsort`.
///
/// C leaves the order of equal elements open, and platforms differ. Upstream's
/// output depends on it, so it is fixed here. Some of its comparators also call
/// overlapping ranges equal, which is not a total order: `slice::sort_by` may
/// panic on those, this cannot.
pub(crate) unsafe fn qsort<T: Copy>(base: *mut T, count: usize, compare: Compare) {
    let mut scratch = Vec::with_capacity(count / 2);
    merge_sort(base, count, scratch.as_mut_ptr(), compare);
}

/// `scratch` holds `count / 2` elements: only the left half is moved away.
unsafe fn merge_sort<T: Copy>(base: *mut T, count: usize, scratch: *mut T, compare: Compare) {
    if count < 2 {
        return;
    }
    let half = count / 2;
    merge_sort(base, half, scratch, compare);
    merge_sort(base.add(half), count - half, scratch, compare);
    core::ptr::copy_nonoverlapping(base, scratch, half);
    let (mut left, mut right, mut out) = (0, half, 0);
    while left < half && right < count {
        if compare(scratch.add(left).cast(), base.add(right).cast()) <= 0 {
            *base.add(out) = *scratch.add(left);
            left += 1;
        } else {
            *base.add(out) = *base.add(right);
            right += 1;
        }
        out += 1;
    }
    // Whatever is left of the right half is already in place.
    core::ptr::copy_nonoverlapping(scratch.add(left), base.add(out), half - left);
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn by_tens(a: *const c_void, b: *const c_void) -> c_int {
        (*a.cast::<i32>() / 10) - (*b.cast::<i32>() / 10)
    }

    #[test]
    fn sorts_stably_at_every_size() {
        for count in 0..70 {
            let values: Vec<i32> = (0..count).map(|i| (i * 37 + 11) % 97).collect();
            let mut expected = values.clone();
            expected.sort_by_key(|v| v / 10);
            let mut fixed = values.clone();
            let mut wide: Vec<[i32; 3]> = values.iter().map(|&v| [v, 1, 2]).collect();
            unsafe {
                qsort(fixed.as_mut_ptr(), fixed.len(), by_tens);
                qsort(wide.as_mut_ptr(), wide.len(), by_tens);
            }
            assert_eq!(fixed, expected);
            assert_eq!(wide.iter().map(|v| v[0]).collect::<Vec<_>>(), expected);
        }
    }

    #[test]
    fn blocks_keep_contents_when_resized() {
        unsafe {
            let block = calloc(5, 4).cast::<u32>();
            assert!((0..5).all(|i| *block.add(i) == 0));
            *block.add(4) = 9;
            let block = realloc(block.cast(), 4000).cast::<u32>();
            assert_eq!(*block.add(4), 9);
            free(block.cast());
            free(NULL);
            let kept = malloc(LARGE - 1);
            let _ = realloc(malloc(LARGE), 2 * LARGE);
            let _ = calloc(1, LARGE);
            let shrunk = realloc(malloc(LARGE), 8);
            assert_eq!(large_blocks().len(), 2);
            free(shrunk);
            free_abandoned();
            assert!(large_blocks().is_empty());
            free(kept);
            // The product wraps around to 2.
            assert!(calloc(usize::MAX / 2 + 2, 2).is_null());
            assert!(malloc(usize::MAX - 3).is_null());
        }
    }
}
