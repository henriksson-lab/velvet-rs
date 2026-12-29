//! What the translation needs from C, written in Rust.
//!
//! The translated code keeps upstream's structure, including C strings and
//! manual allocation, but no C library is linked. Integer types have fixed
//! widths: upstream assumes a 64-bit `long`, which Windows does not have.
#![allow(unused_macros)]

pub(crate) use core::ffi::c_char;
use core::sync::atomic::{AtomicBool, Ordering};

pub(crate) type c_double = f64;
pub(crate) type c_float = f32;
pub(crate) type c_int = i32;
pub(crate) type c_long = i64;
pub(crate) type c_longlong = i64;
pub(crate) type c_schar = i8;
pub(crate) type c_short = i16;
pub(crate) type c_uchar = u8;
pub(crate) type c_uint = u32;
pub(crate) type c_ulong = u64;
pub(crate) type c_ulonglong = u64;
pub(crate) type c_ushort = u16;
pub(crate) type c_void = core::ffi::c_void;
pub(crate) type size_t = usize;
pub(crate) type time_t = i64;
pub(crate) type int8_t = i8;
pub(crate) type int16_t = i16;
pub(crate) type int32_t = i32;
pub(crate) type int64_t = i64;
pub(crate) type uint8_t = u8;
pub(crate) type uint16_t = u16;
pub(crate) type uint32_t = u32;
pub(crate) type uint64_t = u64;

pub(crate) const NULL: *mut c_void = core::ptr::null_mut();
pub(crate) const NULL_0: *mut c_void = core::ptr::null_mut();
pub(crate) const true_0: c_int = 1;
pub(crate) const false_0: c_int = 0;
pub(crate) const EXIT_FAILURE: c_int = 1;

#[path = "platform/memory.rs"]
mod memory;
// Upstream's variadic helpers.
macro_rules! velvetLog {
    ($format:expr $(, $arg:expr)* $(,)?) => {
        $crate::platform::print(
            &$crate::src::utility::logPrefix(),
            $format,
            &[$($crate::platform::Arg::from($arg)),*],
        )
    };
}
macro_rules! warning {
    ($format:expr $(, $arg:expr)* $(,)?) => {
        $crate::platform::print_error($format, &[$($crate::platform::Arg::from($arg)),*])
    };
}
macro_rules! velvetFprintf {
    ($file:expr, $format:expr $(, $arg:expr)* $(,)?) => {
        $crate::platform::file_print($file, $format, &[$($crate::platform::Arg::from($arg)),*])
    };
}
macro_rules! exitErrorf {
    ($status:expr, $errno:expr, $format:expr $(, $arg:expr)* $(,)?) => {{
        let error = std::io::Error::last_os_error();
        $crate::src::utility::errorExit(
            $status,
            ($errno != 0).then_some(error),
            $format,
            &[$($crate::platform::Arg::from($arg)),*],
        )
    }};
}

#[macro_use]
#[path = "platform/stdio.rs"]
mod stdio;
#[macro_use]
#[path = "platform/text.rs"]
mod text;
pub(crate) use memory::*;
pub(crate) use stdio::*;
pub(crate) use text::*;

// Rust's own exp may come from the system's C library, whose last digit varies.
pub(crate) use libm::{erf, exp};
pub(crate) fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

/// Classification in the C locale. Upstream indexes libc tables with possibly
/// negative `char` values and depends on the process locale, neither of which
/// is portable.
#[inline]
fn ascii(c: c_int) -> Option<u8> {
    u8::try_from(c).ok()
}
#[inline]
pub(crate) fn isalpha(c: c_int) -> bool {
    ascii(c).is_some_and(|c| c.is_ascii_alphabetic())
}
#[inline]
pub(crate) fn isdigit(c: c_int) -> bool {
    ascii(c).is_some_and(|c| c.is_ascii_digit())
}
#[inline]
pub(crate) fn isspace(c: c_int) -> bool {
    // Unlike `is_ascii_whitespace`, C includes vertical tab.
    ascii(c).is_some_and(|c| c.is_ascii_whitespace() || c == 0x0b)
}
#[inline]
pub(crate) fn isgraph(c: c_int) -> bool {
    ascii(c).is_some_and(|c| c.is_ascii_graphic())
}
#[inline]
pub(crate) fn tolower(c: c_int) -> c_int {
    ascii(c).map_or(c, |c| c.to_ascii_lowercase().into())
}
#[inline]
pub(crate) fn toupper(c: c_int) -> c_int {
    ascii(c).map_or(c, |c| c.to_ascii_uppercase().into())
}

#[derive(Copy, Clone)]
pub(crate) struct timeval {
    pub tv_sec: c_long,
    pub tv_usec: c_long,
}

/// Seconds since 1970; a clock set earlier reads as zero.
fn now() -> std::time::Duration {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
}
pub(crate) fn time() -> time_t {
    now().as_secs() as time_t
}
pub(crate) unsafe fn gettimeofday(tv: *mut timeval, _zone: *mut c_void) -> c_int {
    let now = now();
    *tv = timeval {
        tv_sec: now.as_secs() as c_long,
        tv_usec: now.subsec_micros().into(),
    };
    0
}

/// Carried by the unwinding that stands in for C's `exit`.
pub(crate) struct Exit {
    pub status: c_int,
    pub message: Option<String>,
}

/// Set while a run is being abandoned, so that threads waiting for one that
/// has already stopped give up as well.
static ABANDONED: AtomicBool = AtomicBool::new(false);

pub(crate) fn abandoned() -> bool {
    ABANDONED.load(Ordering::Relaxed)
}
pub(crate) fn reset_abandoned() {
    ABANDONED.store(false, Ordering::Relaxed);
}

pub(crate) fn leave(exit: Exit) -> ! {
    ABANDONED.store(true, Ordering::Relaxed);
    if cfg!(panic = "abort") {
        if let Some(message) = &exit.message {
            let _ = std::io::Write::write_all(
                &mut std::io::stderr(),
                format!("{message}\n").as_bytes(),
            );
        } else if let Some(message) = end_quiet() {
            let _ = std::io::Write::write_all(
                &mut std::io::stderr(),
                format!("{message}\n").as_bytes(),
            );
        }
        // Other threads may still be using the files.
        if !cfg!(feature = "openmp") {
            let _ = close_all();
        }
        std::process::exit(exit.status);
    }
    // Skips the panic hook: this is an error return, not a bug.
    std::panic::resume_unwind(Box::new(exit))
}

/// Ends the run, returning `status` to the caller of the library.
pub(crate) fn exit(status: c_int) -> ! {
    leave(Exit {
        status,
        message: None,
    })
}
/// Replaces C's `abort`, which upstream calls when its data structures or
/// input files contradict each other.
#[track_caller]
pub(crate) fn abort() -> ! {
    let place = std::panic::Location::caller();
    fail(format!(
        "Inconsistent data ({}:{})",
        place.file(),
        place.line()
    ))
}
/// Ends the run with an error message.
pub(crate) fn fail(message: String) -> ! {
    leave(Exit {
        status: EXIT_FAILURE,
        message: Some(message),
    })
}

#[cfg(feature = "openmp")]
pub(crate) use crate::omp::{
    omp_get_max_threads, omp_get_thread_num, omp_init_lock, omp_lock_t, omp_set_lock,
    omp_set_nested, omp_set_num_threads, omp_test_lock, omp_unset_lock,
};
