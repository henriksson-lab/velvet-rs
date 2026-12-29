// Rust translation of Velvet src/utility.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2009 John Marshall (jm18@sanger.ac.uk)

    This file is part of Velvet.

    Velvet is free software; you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation; either version 2 of the License, or
    (at your option) any later version.

    Velvet is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with Velvet; if not, write to the Free Software
    Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA  02110-1301  USA

*/

#[allow(unused_imports)]
use crate::platform::*;

pub use crate::src::globals::boolean;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct StringBuffer {
    pub str_0: *mut c_char,
    pub length: size_t,
    pub allocated: size_t,
}
unsafe fn allocExitError(
    mut function: *const c_char,
    mut count: c_ulonglong,
    mut size: c_ulonglong,
    mut name: *const c_char,
) {
    if size == 1 as c_ulonglong || count.checked_mul(size).is_none() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Can't %s %llu %ss".as_ptr(),
            function,
            count,
            name,
        );
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Can't %s %llu %ss totalling %llu bytes".as_ptr(),
            function,
            count,
            name,
            count.wrapping_mul(size),
        );
    };
}
pub unsafe fn mallocOrExit3(
    mut count: size_t,
    mut size: size_t,
    mut name: *const c_char,
) -> *mut c_void {
    let mut p: *mut c_void = malloc(count.saturating_mul(size));
    if p.is_null() && count > 0 as size_t {
        allocExitError(
            c"malloc".as_ptr(),
            count as c_ulonglong,
            size as c_ulonglong,
            name,
        );
    }
    return p;
}
pub unsafe fn callocOrExit3(
    mut count: size_t,
    mut size: size_t,
    mut name: *const c_char,
) -> *mut c_void {
    let mut p: *mut c_void = calloc(count, size);
    if p.is_null() && count > 0 as size_t {
        allocExitError(
            c"calloc".as_ptr(),
            count as c_ulonglong,
            size as c_ulonglong,
            name,
        );
    }
    return p;
}
pub unsafe fn reallocOrExit4(
    mut ptr: *mut c_void,
    mut count: size_t,
    mut size: size_t,
    mut name: *const c_char,
) -> *mut c_void {
    let mut p: *mut c_void = realloc(ptr, count.saturating_mul(size));
    if p.is_null() && count > 0 as size_t {
        allocExitError(
            c"realloc".as_ptr(),
            count as c_ulonglong,
            size as c_ulonglong,
            name,
        );
    }
    return p;
}
/// Rest of upstream's `exitErrorf`; see the macro of that name.
pub(crate) unsafe fn errorExit(
    exitStatus: c_int,
    error: Option<std::io::Error>,
    format: *const c_char,
    args: &[Arg],
) -> ! {
    let mut message = Vec::new();
    format_into(&mut message, format, args);
    let mut message = String::from_utf8_lossy(&message).trim_end().to_owned();
    if let Some(error) = error {
        message = format!("{message}: {error}");
    }
    leave(Exit {
        status: exitStatus,
        message: Some(message),
    })
}

/// The elapsed time that starts every log line.
pub(crate) fn logPrefix() -> String {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let elapsed = START.get_or_init(std::time::Instant::now).elapsed();
    format!("[{}.{:06}] ", elapsed.as_secs(), elapsed.subsec_micros())
}

pub unsafe fn newStringBuffer(mut size: size_t) -> *mut StringBuffer {
    let mut buffer: *mut StringBuffer = ::core::ptr::null_mut::<StringBuffer>();
    buffer = callocOrExit3(
        1 as size_t,
        size_of::<StringBuffer>() as size_t,
        c"StringBuffer".as_ptr(),
    ) as *mut StringBuffer;
    if size > 0 as size_t {
        (*buffer).str_0 =
            callocOrExit3(size, size_of::<c_char>() as size_t, c"char".as_ptr()) as *mut c_char;
        (*buffer).allocated = size;
    }
    (*buffer).length = 1 as size_t;
    return buffer;
}
pub unsafe fn destroyStringBuffer(mut buffer: *mut StringBuffer, mut freeString: boolean) {
    if buffer.is_null() {
        return;
    }
    if freeString as c_int != 0 && (*buffer).allocated > 0 as size_t {
        free((*buffer).str_0 as *mut c_void);
    }
    free(buffer as *mut c_void);
}
pub unsafe fn appendStringBuffer(mut buffer: *mut StringBuffer, mut str: *mut c_char) {
    let mut strSize: size_t = 0;
    let mut newSize: size_t = 0;
    if buffer.is_null() {
        return;
    }
    strSize = strlen(str);
    newSize = (*buffer).allocated.max(1);
    while strSize.wrapping_add((*buffer).length) > newSize {
        newSize *= 2;
    }
    if newSize != (*buffer).allocated {
        (*buffer).str_0 = reallocOrExit4(
            (*buffer).str_0 as *mut c_void,
            newSize,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        if (*buffer).allocated == 0 {
            *(*buffer).str_0 = '\0' as i32 as c_char;
        }
        (*buffer).allocated = newSize;
    }
    // `strcat` would search the whole buffer for its end every time.
    strcpy((*buffer).str_0.add((*buffer).length - 1), str);
    (*buffer).length = (*buffer).length.wrapping_add(strSize);
}
pub unsafe fn resetStringBuffer(mut buffer: *mut StringBuffer) {
    if !buffer.is_null() && (*buffer).allocated > 0 as size_t {
        (*buffer).length = 1 as size_t;
        *(*buffer).str_0 = '\0' as i32 as c_char;
    }
}
