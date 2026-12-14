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

extern "C" {
    #[cfg(feature = "debug-assembly")]
    fn fflush(stream: *mut FILE) -> ::core::ffi::c_int;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strtod(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type int8_t = __int8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type va_list = __builtin_va_list;

pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub use crate::src::globals::boolean;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct StringBuffer {
    pub str_0: *mut ::core::ffi::c_char,
    pub length: size_t,
    pub allocated: size_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn atol(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_long {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn atoll(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong & 0xff00000000000000 as ::core::ffi::c_ulonglong)
        >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000000000 as ::core::ffi::c_ulonglong)
            >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000000000 as ::core::ffi::c_ulonglong)
            >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
#[inline]
unsafe extern "C" fn __uint16_identity(mut __x: __uint16_t) -> __uint16_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint32_identity(mut __x: __uint32_t) -> __uint32_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint64_identity(mut __x: __uint64_t) -> __uint64_t {
    return __x;
}
#[inline]
unsafe extern "C" fn bsearch(
    mut __key: *const ::core::ffi::c_void,
    mut __base: *const ::core::ffi::c_void,
    mut __nmemb: size_t,
    mut __size: size_t,
    mut __compar: __compar_fn_t,
) -> *mut ::core::ffi::c_void {
    let mut __l: size_t = 0;
    let mut __u: size_t = 0;
    let mut __idx: size_t = 0;
    let mut __p: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();
    let mut __comparison: ::core::ffi::c_int = 0;
    __l = 0 as size_t;
    __u = __nmemb;
    while __l < __u {
        __idx = __l.wrapping_add(__u).wrapping_div(2 as size_t);
        __p = (__base as *const ::core::ffi::c_char).offset(__idx.wrapping_mul(__size) as isize)
            as *const ::core::ffi::c_void;
        __comparison = Some(__compar.expect("non-null function pointer"))
            .expect("non-null function pointer")(__key, __p);
        if __comparison < 0 as ::core::ffi::c_int {
            __u = __idx;
        } else if __comparison > 0 as ::core::ffi::c_int {
            __l = __idx.wrapping_add(1 as size_t);
        } else {
            return __p as *mut ::core::ffi::c_void;
        }
    }
    return NULL;
}
#[inline]
unsafe extern "C" fn atof(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double {
    return strtod(__nptr, NULL as *mut *mut ::core::ffi::c_char);
}
pub const _IO_EOF_SEEN: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const _IO_ERR_SEEN: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vprintf(
    mut __fmt: *const ::core::ffi::c_char,
    mut __arg: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    return vfprintf(stdout, __fmt, __arg);
}
#[inline]
unsafe extern "C" fn getchar() -> ::core::ffi::c_int {
    return getc(stdin);
}
#[inline]
unsafe extern "C" fn fgetc_unlocked(mut __fp: *mut FILE) -> ::core::ffi::c_int {
    return if ((*__fp)._IO_read_ptr >= (*__fp)._IO_read_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __uflow(__fp)
    } else {
        let fresh2 = (*__fp)._IO_read_ptr;
        (*__fp)._IO_read_ptr = (*__fp)._IO_read_ptr.offset(1);
        *(fresh2 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn getc_unlocked(mut __fp: *mut FILE) -> ::core::ffi::c_int {
    return if ((*__fp)._IO_read_ptr >= (*__fp)._IO_read_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __uflow(__fp)
    } else {
        let fresh0 = (*__fp)._IO_read_ptr;
        (*__fp)._IO_read_ptr = (*__fp)._IO_read_ptr.offset(1);
        *(fresh0 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn getchar_unlocked() -> ::core::ffi::c_int {
    return if ((*stdin)._IO_read_ptr >= (*stdin)._IO_read_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __uflow(stdin)
    } else {
        let fresh1 = (*stdin)._IO_read_ptr;
        (*stdin)._IO_read_ptr = (*stdin)._IO_read_ptr.offset(1);
        *(fresh1 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn putchar(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return putc(__c, stdout);
}
#[inline]
unsafe extern "C" fn fputc_unlocked(
    mut __c: ::core::ffi::c_int,
    mut __stream: *mut FILE,
) -> ::core::ffi::c_int {
    return if ((*__stream)._IO_write_ptr >= (*__stream)._IO_write_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __overflow(__stream, __c as ::core::ffi::c_uchar as ::core::ffi::c_int)
    } else {
        let fresh3 = (*__stream)._IO_write_ptr;
        (*__stream)._IO_write_ptr = (*__stream)._IO_write_ptr.offset(1);
        *fresh3 = __c as ::core::ffi::c_char;
        *fresh3 as ::core::ffi::c_uchar as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn putc_unlocked(
    mut __c: ::core::ffi::c_int,
    mut __stream: *mut FILE,
) -> ::core::ffi::c_int {
    return if ((*__stream)._IO_write_ptr >= (*__stream)._IO_write_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __overflow(__stream, __c as ::core::ffi::c_uchar as ::core::ffi::c_int)
    } else {
        let fresh4 = (*__stream)._IO_write_ptr;
        (*__stream)._IO_write_ptr = (*__stream)._IO_write_ptr.offset(1);
        *fresh4 = __c as ::core::ffi::c_char;
        *fresh4 as ::core::ffi::c_uchar as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn putchar_unlocked(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if ((*stdout)._IO_write_ptr >= (*stdout)._IO_write_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __overflow(stdout, __c as ::core::ffi::c_uchar as ::core::ffi::c_int)
    } else {
        let fresh5 = (*stdout)._IO_write_ptr;
        (*stdout)._IO_write_ptr = (*stdout)._IO_write_ptr.offset(1);
        *fresh5 = __c as ::core::ffi::c_char;
        *fresh5 as ::core::ffi::c_uchar as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn feof_unlocked(mut __stream: *mut FILE) -> ::core::ffi::c_int {
    return ((*__stream)._flags & _IO_EOF_SEEN != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn ferror_unlocked(mut __stream: *mut FILE) -> ::core::ffi::c_int {
    return ((*__stream)._flags & _IO_ERR_SEEN != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn allocExitError(
    mut function: *const ::core::ffi::c_char,
    mut count: ::core::ffi::c_ulonglong,
    mut size: ::core::ffi::c_ulonglong,
    mut name: *const ::core::ffi::c_char,
) {
    if size == 1 as ::core::ffi::c_ulonglong {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Can't %s %llu %ss\0" as *const u8 as *const ::core::ffi::c_char,
            function,
            count,
            name,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Can't %s %llu %ss totalling %llu bytes\0" as *const u8 as *const ::core::ffi::c_char,
            function,
            count,
            name,
            count.wrapping_mul(size),
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn mallocOrExit3(
    mut count: size_t,
    mut size: size_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = malloc(count.wrapping_mul(size));
    if p.is_null() && count > 0 as size_t {
        allocExitError(
            b"malloc\0" as *const u8 as *const ::core::ffi::c_char,
            count as ::core::ffi::c_ulonglong,
            size as ::core::ffi::c_ulonglong,
            name,
        );
    }
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn callocOrExit3(
    mut count: size_t,
    mut size: size_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = calloc(count, size);
    if p.is_null() && count > 0 as size_t {
        allocExitError(
            b"calloc\0" as *const u8 as *const ::core::ffi::c_char,
            count as ::core::ffi::c_ulonglong,
            size as ::core::ffi::c_ulonglong,
            name,
        );
    }
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn reallocOrExit4(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: size_t,
    mut size: size_t,
    mut name: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = realloc(ptr, count.wrapping_mul(size));
    if p.is_null() && count > 0 as size_t {
        allocExitError(
            b"realloc\0" as *const u8 as *const ::core::ffi::c_char,
            count as ::core::ffi::c_ulonglong,
            size as ::core::ffi::c_ulonglong,
            name,
        );
    }
    return p;
}
static mut programName: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
#[no_mangle]
pub unsafe extern "C" fn setProgramName(mut name: *const ::core::ffi::c_char) {
    programName = name;
}
#[no_mangle]
pub unsafe extern "C" fn exitErrorf(
    mut exitStatus: ::core::ffi::c_int,
    mut showErrno: boolean,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {
    let mut savedErrno: ::core::ffi::c_int = *__errno_location();
    if !programName.is_null() {
        fprintf(
            stderr,
            b"%s: \0" as *const u8 as *const ::core::ffi::c_char,
            programName,
        );
    }
    vfprintf(stderr, format, args);
    if showErrno != 0 {
        fprintf(
            stderr,
            b": %s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(savedErrno),
        );
    }
    fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    crate::src::globals::exit_debug(exitStatus);
}
#[no_mangle]
pub unsafe extern "C" fn velvetLog(mut format: *const ::core::ffi::c_char, mut args: ...) {
    static mut timeIsSet: boolean = false_0 as boolean;
    static mut tvStart: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut tvNow: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut tvDiff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if timeIsSet == 0 {
        gettimeofday(&raw mut tvStart, NULL_0);
        timeIsSet = true_0 as boolean;
    }
    gettimeofday(&raw mut tvNow, NULL_0);
    tvDiff.tv_sec = tvNow.tv_sec - tvStart.tv_sec;
    tvDiff.tv_usec = tvNow.tv_usec - tvStart.tv_usec;
    if tvDiff.tv_usec < 0 as ::core::ffi::c_long {
        tvDiff.tv_sec -= 1;
        tvDiff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    printf(
        b"[%ld.%06ld] \0" as *const u8 as *const ::core::ffi::c_char,
        tvDiff.tv_sec,
        tvDiff.tv_usec,
    );
    vprintf(format, args);
    #[cfg(feature = "debug-assembly")]
    fflush(stdout);
}
#[no_mangle]
pub unsafe extern "C" fn velvetFprintf(
    mut file: *mut FILE,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    if vfprintf(file, format, args) < 0 as ::core::ffi::c_int {
        if !programName.is_null() {
            fprintf(
                stderr,
                b"%s: \0" as *const u8 as *const ::core::ffi::c_char,
                programName,
            );
        }
        fprintf(
            stderr,
            b"Could not write into file\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        crate::src::globals::exit_debug(EXIT_FAILURE);
    }
}
#[no_mangle]
pub unsafe extern "C" fn newStringBuffer(mut size: size_t) -> *mut StringBuffer {
    let mut buffer: *mut StringBuffer = ::core::ptr::null_mut::<StringBuffer>();
    buffer = callocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<StringBuffer>() as size_t,
        b"StringBuffer\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut StringBuffer;
    if size > 0 as size_t {
        (*buffer).str_0 = callocOrExit3(
            size,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        (*buffer).allocated = size;
    }
    (*buffer).length = 1 as size_t;
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn destroyStringBuffer(
    mut buffer: *mut StringBuffer,
    mut freeString: boolean,
) {
    if buffer.is_null() {
        return;
    }
    if freeString as ::core::ffi::c_int != 0 && (*buffer).allocated > 0 as size_t {
        free((*buffer).str_0 as *mut ::core::ffi::c_void);
    }
    free(buffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn appendStringBuffer(
    mut buffer: *mut StringBuffer,
    mut str: *mut ::core::ffi::c_char,
) {
    let mut strSize: ::core::ffi::c_int = 0;
    let mut newSize: ::core::ffi::c_int = 0;
    if buffer.is_null() {
        return;
    }
    strSize = strlen(str) as ::core::ffi::c_int;
    newSize = (*buffer).allocated as ::core::ffi::c_int;
    while (strSize as size_t).wrapping_add((*buffer).length) > newSize as size_t {
        newSize *= 2 as ::core::ffi::c_int;
    }
    if newSize as size_t != (*buffer).allocated {
        (*buffer).str_0 = reallocOrExit4(
            (*buffer).str_0 as *mut ::core::ffi::c_void,
            newSize as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        if (*buffer).allocated == 0 {
            *(*buffer).str_0 = '\0' as i32 as ::core::ffi::c_char;
        }
        (*buffer).allocated = newSize as size_t;
    }
    (*buffer).length = ((*buffer).length as ::core::ffi::c_ulong)
        .wrapping_add(strSize as ::core::ffi::c_ulong) as size_t as size_t;
    (*buffer).str_0 = strcat((*buffer).str_0, str);
}
#[no_mangle]
pub unsafe extern "C" fn resetStringBuffer(mut buffer: *mut StringBuffer) {
    if !buffer.is_null() && (*buffer).allocated > 0 as size_t {
        (*buffer).length = 1 as size_t;
        *(*buffer).str_0 = '\0' as i32 as ::core::ffi::c_char;
    }
}

pub use crate::c_abi::_IO_FILE;
