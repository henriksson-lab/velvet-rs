// Rust translation of Velvet src/allocArray.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2009 Sylvain Foret (sylvain.foret@anu.edu.au)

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

#[cfg(not(feature = "openmp"))]
extern "C" {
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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sysconf(__name: ::core::ffi::c_int) -> ::core::ffi::c_long;
    fn mallocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn reallocOrExit4(
        ptr: *mut ::core::ffi::c_void,
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
}

#[cfg(feature = "openmp")]
extern "C" {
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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sysconf(__name: ::core::ffi::c_int) -> ::core::ffi::c_long;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn mallocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn callocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn reallocOrExit4(
        ptr: *mut ::core::ffi::c_void,
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}

pub type size_t = usize;

pub type __uint16_t = u16;

pub type __uint32_t = u32;

pub type __uint64_t = u64;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;

pub type _IO_lock_t = ();

pub type FILE = _IO_FILE;

pub type C2RustUnnamed = ::core::ffi::c_uint;

pub const _SC_SIGSTKSZ: C2RustUnnamed = 250;

pub const _SC_MINSIGSTKSZ: C2RustUnnamed = 249;

pub const _SC_THREAD_ROBUST_PRIO_PROTECT: C2RustUnnamed = 248;

pub const _SC_THREAD_ROBUST_PRIO_INHERIT: C2RustUnnamed = 247;

pub const _SC_XOPEN_STREAMS: C2RustUnnamed = 246;

pub const _SC_TRACE_USER_EVENT_MAX: C2RustUnnamed = 245;

pub const _SC_TRACE_SYS_MAX: C2RustUnnamed = 244;

pub const _SC_TRACE_NAME_MAX: C2RustUnnamed = 243;

pub const _SC_TRACE_EVENT_NAME_MAX: C2RustUnnamed = 242;

pub const _SC_SS_REPL_MAX: C2RustUnnamed = 241;

pub const _SC_V7_LPBIG_OFFBIG: C2RustUnnamed = 240;

pub const _SC_V7_LP64_OFF64: C2RustUnnamed = 239;

pub const _SC_V7_ILP32_OFFBIG: C2RustUnnamed = 238;

pub const _SC_V7_ILP32_OFF32: C2RustUnnamed = 237;

pub const _SC_RAW_SOCKETS: C2RustUnnamed = 236;

pub const _SC_IPV6: C2RustUnnamed = 235;

pub const _SC_LEVEL4_CACHE_LINESIZE: C2RustUnnamed = 199;

pub const _SC_LEVEL4_CACHE_ASSOC: C2RustUnnamed = 198;

pub const _SC_LEVEL4_CACHE_SIZE: C2RustUnnamed = 197;

pub const _SC_LEVEL3_CACHE_LINESIZE: C2RustUnnamed = 196;

pub const _SC_LEVEL3_CACHE_ASSOC: C2RustUnnamed = 195;

pub const _SC_LEVEL3_CACHE_SIZE: C2RustUnnamed = 194;

pub const _SC_LEVEL2_CACHE_LINESIZE: C2RustUnnamed = 193;

pub const _SC_LEVEL2_CACHE_ASSOC: C2RustUnnamed = 192;

pub const _SC_LEVEL2_CACHE_SIZE: C2RustUnnamed = 191;

pub const _SC_LEVEL1_DCACHE_LINESIZE: C2RustUnnamed = 190;

pub const _SC_LEVEL1_DCACHE_ASSOC: C2RustUnnamed = 189;

pub const _SC_LEVEL1_DCACHE_SIZE: C2RustUnnamed = 188;

pub const _SC_LEVEL1_ICACHE_LINESIZE: C2RustUnnamed = 187;

pub const _SC_LEVEL1_ICACHE_ASSOC: C2RustUnnamed = 186;

pub const _SC_LEVEL1_ICACHE_SIZE: C2RustUnnamed = 185;

pub const _SC_TRACE_LOG: C2RustUnnamed = 184;

pub const _SC_TRACE_INHERIT: C2RustUnnamed = 183;

pub const _SC_TRACE_EVENT_FILTER: C2RustUnnamed = 182;

pub const _SC_TRACE: C2RustUnnamed = 181;

pub const _SC_HOST_NAME_MAX: C2RustUnnamed = 180;

pub const _SC_V6_LPBIG_OFFBIG: C2RustUnnamed = 179;

pub const _SC_V6_LP64_OFF64: C2RustUnnamed = 178;

pub const _SC_V6_ILP32_OFFBIG: C2RustUnnamed = 177;

pub const _SC_V6_ILP32_OFF32: C2RustUnnamed = 176;

pub const _SC_2_PBS_CHECKPOINT: C2RustUnnamed = 175;

pub const _SC_STREAMS: C2RustUnnamed = 174;

pub const _SC_SYMLOOP_MAX: C2RustUnnamed = 173;

pub const _SC_2_PBS_TRACK: C2RustUnnamed = 172;

pub const _SC_2_PBS_MESSAGE: C2RustUnnamed = 171;

pub const _SC_2_PBS_LOCATE: C2RustUnnamed = 170;

pub const _SC_2_PBS_ACCOUNTING: C2RustUnnamed = 169;

pub const _SC_2_PBS: C2RustUnnamed = 168;

pub const _SC_USER_GROUPS_R: C2RustUnnamed = 167;

pub const _SC_USER_GROUPS: C2RustUnnamed = 166;

pub const _SC_TYPED_MEMORY_OBJECTS: C2RustUnnamed = 165;

pub const _SC_TIMEOUTS: C2RustUnnamed = 164;

pub const _SC_SYSTEM_DATABASE_R: C2RustUnnamed = 163;

pub const _SC_SYSTEM_DATABASE: C2RustUnnamed = 162;

pub const _SC_THREAD_SPORADIC_SERVER: C2RustUnnamed = 161;

pub const _SC_SPORADIC_SERVER: C2RustUnnamed = 160;

pub const _SC_SPAWN: C2RustUnnamed = 159;

pub const _SC_SIGNALS: C2RustUnnamed = 158;

pub const _SC_SHELL: C2RustUnnamed = 157;

pub const _SC_REGEX_VERSION: C2RustUnnamed = 156;

pub const _SC_REGEXP: C2RustUnnamed = 155;

pub const _SC_SPIN_LOCKS: C2RustUnnamed = 154;

pub const _SC_READER_WRITER_LOCKS: C2RustUnnamed = 153;

pub const _SC_NETWORKING: C2RustUnnamed = 152;

pub const _SC_SINGLE_PROCESS: C2RustUnnamed = 151;

pub const _SC_MULTI_PROCESS: C2RustUnnamed = 150;

pub const _SC_MONOTONIC_CLOCK: C2RustUnnamed = 149;

pub const _SC_FILE_SYSTEM: C2RustUnnamed = 148;

pub const _SC_FILE_LOCKING: C2RustUnnamed = 147;

pub const _SC_FILE_ATTRIBUTES: C2RustUnnamed = 146;

pub const _SC_PIPE: C2RustUnnamed = 145;

pub const _SC_FIFO: C2RustUnnamed = 144;

pub const _SC_FD_MGMT: C2RustUnnamed = 143;

pub const _SC_DEVICE_SPECIFIC_R: C2RustUnnamed = 142;

pub const _SC_DEVICE_SPECIFIC: C2RustUnnamed = 141;

pub const _SC_DEVICE_IO: C2RustUnnamed = 140;

pub const _SC_THREAD_CPUTIME: C2RustUnnamed = 139;

pub const _SC_CPUTIME: C2RustUnnamed = 138;

pub const _SC_CLOCK_SELECTION: C2RustUnnamed = 137;

pub const _SC_C_LANG_SUPPORT_R: C2RustUnnamed = 136;

pub const _SC_C_LANG_SUPPORT: C2RustUnnamed = 135;

pub const _SC_BASE: C2RustUnnamed = 134;

pub const _SC_BARRIERS: C2RustUnnamed = 133;

pub const _SC_ADVISORY_INFO: C2RustUnnamed = 132;

pub const _SC_XOPEN_REALTIME_THREADS: C2RustUnnamed = 131;

pub const _SC_XOPEN_REALTIME: C2RustUnnamed = 130;

pub const _SC_XOPEN_LEGACY: C2RustUnnamed = 129;

pub const _SC_XBS5_LPBIG_OFFBIG: C2RustUnnamed = 128;

pub const _SC_XBS5_LP64_OFF64: C2RustUnnamed = 127;

pub const _SC_XBS5_ILP32_OFFBIG: C2RustUnnamed = 126;

pub const _SC_XBS5_ILP32_OFF32: C2RustUnnamed = 125;

pub const _SC_NL_TEXTMAX: C2RustUnnamed = 124;

pub const _SC_NL_SETMAX: C2RustUnnamed = 123;

pub const _SC_NL_NMAX: C2RustUnnamed = 122;

pub const _SC_NL_MSGMAX: C2RustUnnamed = 121;

pub const _SC_NL_LANGMAX: C2RustUnnamed = 120;

pub const _SC_NL_ARGMAX: C2RustUnnamed = 119;

pub const _SC_USHRT_MAX: C2RustUnnamed = 118;

pub const _SC_ULONG_MAX: C2RustUnnamed = 117;

pub const _SC_UINT_MAX: C2RustUnnamed = 116;

pub const _SC_UCHAR_MAX: C2RustUnnamed = 115;

pub const _SC_SHRT_MIN: C2RustUnnamed = 114;

pub const _SC_SHRT_MAX: C2RustUnnamed = 113;

pub const _SC_SCHAR_MIN: C2RustUnnamed = 112;

pub const _SC_SCHAR_MAX: C2RustUnnamed = 111;

pub const _SC_SSIZE_MAX: C2RustUnnamed = 110;

pub const _SC_NZERO: C2RustUnnamed = 109;

pub const _SC_MB_LEN_MAX: C2RustUnnamed = 108;

pub const _SC_WORD_BIT: C2RustUnnamed = 107;

pub const _SC_LONG_BIT: C2RustUnnamed = 106;

pub const _SC_INT_MIN: C2RustUnnamed = 105;

pub const _SC_INT_MAX: C2RustUnnamed = 104;

pub const _SC_CHAR_MIN: C2RustUnnamed = 103;

pub const _SC_CHAR_MAX: C2RustUnnamed = 102;

pub const _SC_CHAR_BIT: C2RustUnnamed = 101;

pub const _SC_XOPEN_XPG4: C2RustUnnamed = 100;

pub const _SC_XOPEN_XPG3: C2RustUnnamed = 99;

pub const _SC_XOPEN_XPG2: C2RustUnnamed = 98;

pub const _SC_2_UPE: C2RustUnnamed = 97;

pub const _SC_2_C_VERSION: C2RustUnnamed = 96;

pub const _SC_2_CHAR_TERM: C2RustUnnamed = 95;

pub const _SC_XOPEN_SHM: C2RustUnnamed = 94;

pub const _SC_XOPEN_ENH_I18N: C2RustUnnamed = 93;

pub const _SC_XOPEN_CRYPT: C2RustUnnamed = 92;

pub const _SC_XOPEN_UNIX: C2RustUnnamed = 91;

pub const _SC_XOPEN_XCU_VERSION: C2RustUnnamed = 90;

pub const _SC_XOPEN_VERSION: C2RustUnnamed = 89;

pub const _SC_PASS_MAX: C2RustUnnamed = 88;

pub const _SC_ATEXIT_MAX: C2RustUnnamed = 87;

pub const _SC_AVPHYS_PAGES: C2RustUnnamed = 86;

pub const _SC_PHYS_PAGES: C2RustUnnamed = 85;

pub const _SC_NPROCESSORS_ONLN: C2RustUnnamed = 84;

pub const _SC_NPROCESSORS_CONF: C2RustUnnamed = 83;

pub const _SC_THREAD_PROCESS_SHARED: C2RustUnnamed = 82;

pub const _SC_THREAD_PRIO_PROTECT: C2RustUnnamed = 81;

pub const _SC_THREAD_PRIO_INHERIT: C2RustUnnamed = 80;

pub const _SC_THREAD_PRIORITY_SCHEDULING: C2RustUnnamed = 79;

pub const _SC_THREAD_ATTR_STACKSIZE: C2RustUnnamed = 78;

pub const _SC_THREAD_ATTR_STACKADDR: C2RustUnnamed = 77;

pub const _SC_THREAD_THREADS_MAX: C2RustUnnamed = 76;

pub const _SC_THREAD_STACK_MIN: C2RustUnnamed = 75;

pub const _SC_THREAD_KEYS_MAX: C2RustUnnamed = 74;

pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: C2RustUnnamed = 73;

pub const _SC_TTY_NAME_MAX: C2RustUnnamed = 72;

pub const _SC_LOGIN_NAME_MAX: C2RustUnnamed = 71;

pub const _SC_GETPW_R_SIZE_MAX: C2RustUnnamed = 70;

pub const _SC_GETGR_R_SIZE_MAX: C2RustUnnamed = 69;

pub const _SC_THREAD_SAFE_FUNCTIONS: C2RustUnnamed = 68;

pub const _SC_THREADS: C2RustUnnamed = 67;

pub const _SC_T_IOV_MAX: C2RustUnnamed = 66;

pub const _SC_PII_OSI_M: C2RustUnnamed = 65;

pub const _SC_PII_OSI_CLTS: C2RustUnnamed = 64;

pub const _SC_PII_OSI_COTS: C2RustUnnamed = 63;

pub const _SC_PII_INTERNET_DGRAM: C2RustUnnamed = 62;

pub const _SC_PII_INTERNET_STREAM: C2RustUnnamed = 61;

pub const _SC_IOV_MAX: C2RustUnnamed = 60;

pub const _SC_UIO_MAXIOV: C2RustUnnamed = 60;

pub const _SC_SELECT: C2RustUnnamed = 59;

pub const _SC_POLL: C2RustUnnamed = 58;

pub const _SC_PII_OSI: C2RustUnnamed = 57;

pub const _SC_PII_INTERNET: C2RustUnnamed = 56;

pub const _SC_PII_SOCKET: C2RustUnnamed = 55;

pub const _SC_PII_XTI: C2RustUnnamed = 54;

pub const _SC_PII: C2RustUnnamed = 53;

pub const _SC_2_LOCALEDEF: C2RustUnnamed = 52;

pub const _SC_2_SW_DEV: C2RustUnnamed = 51;

pub const _SC_2_FORT_RUN: C2RustUnnamed = 50;

pub const _SC_2_FORT_DEV: C2RustUnnamed = 49;

pub const _SC_2_C_DEV: C2RustUnnamed = 48;

pub const _SC_2_C_BIND: C2RustUnnamed = 47;

pub const _SC_2_VERSION: C2RustUnnamed = 46;

pub const _SC_CHARCLASS_NAME_MAX: C2RustUnnamed = 45;

pub const _SC_RE_DUP_MAX: C2RustUnnamed = 44;

pub const _SC_LINE_MAX: C2RustUnnamed = 43;

pub const _SC_EXPR_NEST_MAX: C2RustUnnamed = 42;

pub const _SC_EQUIV_CLASS_MAX: C2RustUnnamed = 41;

pub const _SC_COLL_WEIGHTS_MAX: C2RustUnnamed = 40;

pub const _SC_BC_STRING_MAX: C2RustUnnamed = 39;

pub const _SC_BC_SCALE_MAX: C2RustUnnamed = 38;

pub const _SC_BC_DIM_MAX: C2RustUnnamed = 37;

pub const _SC_BC_BASE_MAX: C2RustUnnamed = 36;

pub const _SC_TIMER_MAX: C2RustUnnamed = 35;

pub const _SC_SIGQUEUE_MAX: C2RustUnnamed = 34;

pub const _SC_SEM_VALUE_MAX: C2RustUnnamed = 33;

pub const _SC_SEM_NSEMS_MAX: C2RustUnnamed = 32;

pub const _SC_RTSIG_MAX: C2RustUnnamed = 31;

pub const _SC_PAGESIZE: C2RustUnnamed = 30;

pub const _SC_VERSION: C2RustUnnamed = 29;

pub const _SC_MQ_PRIO_MAX: C2RustUnnamed = 28;

pub const _SC_MQ_OPEN_MAX: C2RustUnnamed = 27;

pub const _SC_DELAYTIMER_MAX: C2RustUnnamed = 26;

pub const _SC_AIO_PRIO_DELTA_MAX: C2RustUnnamed = 25;

pub const _SC_AIO_MAX: C2RustUnnamed = 24;

pub const _SC_AIO_LISTIO_MAX: C2RustUnnamed = 23;

pub const _SC_SHARED_MEMORY_OBJECTS: C2RustUnnamed = 22;

pub const _SC_SEMAPHORES: C2RustUnnamed = 21;

pub const _SC_MESSAGE_PASSING: C2RustUnnamed = 20;

pub const _SC_MEMORY_PROTECTION: C2RustUnnamed = 19;

pub const _SC_MEMLOCK_RANGE: C2RustUnnamed = 18;

pub const _SC_MEMLOCK: C2RustUnnamed = 17;

pub const _SC_MAPPED_FILES: C2RustUnnamed = 16;

pub const _SC_FSYNC: C2RustUnnamed = 15;

pub const _SC_SYNCHRONIZED_IO: C2RustUnnamed = 14;

pub const _SC_PRIORITIZED_IO: C2RustUnnamed = 13;

pub const _SC_ASYNCHRONOUS_IO: C2RustUnnamed = 12;

pub const _SC_TIMERS: C2RustUnnamed = 11;

pub const _SC_PRIORITY_SCHEDULING: C2RustUnnamed = 10;

pub const _SC_REALTIME_SIGNALS: C2RustUnnamed = 9;

pub const _SC_SAVED_IDS: C2RustUnnamed = 8;

pub const _SC_JOB_CONTROL: C2RustUnnamed = 7;

pub const _SC_TZNAME_MAX: C2RustUnnamed = 6;

pub const _SC_STREAM_MAX: C2RustUnnamed = 5;

pub const _SC_OPEN_MAX: C2RustUnnamed = 4;

pub const _SC_NGROUPS_MAX: C2RustUnnamed = 3;

pub const _SC_CLK_TCK: C2RustUnnamed = 2;

pub const _SC_CHILD_MAX: C2RustUnnamed = 1;

pub const _SC_ARG_MAX: C2RustUnnamed = 0;

pub type uint32_t = __uint32_t;

pub use crate::src::globals::ArrayIdx;

pub type AllocArrayFreeElement = AllocArrayFreeElement_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct AllocArrayFreeElement_st {
    pub next: *mut AllocArrayFreeElement,
    pub idx: ArrayIdx,
}

pub type AllocArray = AllocArray_st;

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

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

pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;

pub const NB_PAGES_ALLOC: ::core::ffi::c_int = if cfg!(feature = "debug-assembly") {
    1
} else {
    128
};

pub const BLOCKS_ALLOC_SIZE: ::core::ffi::c_int = if cfg!(feature = "debug-assembly") {
    1
} else {
    128
};

pub const INDEX_LENGTH: ::core::ffi::c_int = ArrayIdx::BITS as i32;

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn initAllocArray(
    mut array: *mut AllocArray,
    mut elementSize: size_t,
    mut name: *mut ::core::ffi::c_char,
) {
    (*array).freeElements = ::core::ptr::null_mut::<AllocArrayFreeElement>();
    (*array).elementSize = elementSize;
    (*array).blockSize = (sysconf(_SC_PAGESIZE as ::core::ffi::c_int)
        * NB_PAGES_ALLOC as ::core::ffi::c_long) as size_t;
    (*array).maxElements = (*array).blockSize.wrapping_div((*array).elementSize);
    (*array).maxBlocks = BLOCKS_ALLOC_SIZE as size_t;
    (*array).blocks = mallocOrExit3(
        (*array).maxBlocks,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
        b"void*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_void;
    let ref mut fresh6 = *(*array).blocks.offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = mallocOrExit3(
        (*array).blockSize,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
    (*array).currentBlocks = 1 as size_t;
    (*array).currentElements = 0 as size_t;
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsRecycled = 0;
        (*array).elementsAllocated = 0;
        (*array).name = name;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn initAllocArray(
    mut array: *mut AllocArray,
    mut elementSize: size_t,
    mut name: *mut ::core::ffi::c_char,
) {
    (*array).freeElements = ::core::ptr::null_mut::<AllocArrayFreeElement>();
    (*array).elementSize = elementSize;
    (*array).blockSize = (sysconf(_SC_PAGESIZE as ::core::ffi::c_int)
        * NB_PAGES_ALLOC as ::core::ffi::c_long) as size_t;
    (*array).maxElements = (*array).blockSize.wrapping_div((*array).elementSize);
    (*array).maxBlocks = BLOCKS_ALLOC_SIZE as size_t;
    (*array).blocks = mallocOrExit3(
        (*array).maxBlocks,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
        b"void*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_void;
    let ref mut fresh6 = *(*array).blocks.offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = mallocOrExit3(
        (*array).blockSize,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
    (*array).currentBlocks = 1 as size_t;
    (*array).currentElements = 0 as size_t;
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsRecycled = 0;
        (*array).elementsAllocated = 0;
        (*array).name = name;
    }
    (*array).nbThreads = 0 as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "C" fn newAllocArray(
    mut elementSize: size_t,
    mut name: *mut ::core::ffi::c_char,
) -> *mut AllocArray {
    let mut array: *mut AllocArray = ::core::ptr::null_mut::<AllocArray>();
    if elementSize < ::core::mem::size_of::<AllocArrayFreeElement>() as usize {
        velvetLog(
            b"Elements too small to create an AllocArray!\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        exit(-(1 as ::core::ffi::c_int));
    }
    array = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<AllocArray>() as size_t,
        b"AllocArray\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut AllocArray;
    initAllocArray(array, elementSize, name);
    return array;
}

#[no_mangle]
pub unsafe extern "C" fn destroyAllocArrayChunks(mut array: *mut AllocArray) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*array).currentBlocks {
        free(*(*array).blocks.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free((*array).blocks as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn destroyAllocArray(mut array: *mut AllocArray) {
    if !array.is_null() {
        destroyAllocArrayChunks(array);
        #[cfg(feature = "debug-assembly")]
        {
            velvetLog(c">>> Allocation summary for %s\n".as_ptr(), (*array).name);
            velvetLog(
                c">>> Alloc'ed %ld bytes\n".as_ptr(),
                (*array).blockSize.wrapping_mul((*array).currentBlocks),
            );
            velvetLog(
                c">>> Alloc'ed %ld elements\n".as_ptr(),
                (*array).elementsAllocated,
            );
            velvetLog(
                c">>> Recycled %ld elements\n".as_ptr(),
                (*array).elementsRecycled,
            );
        }
        free(array as *mut ::core::ffi::c_void);
    }
}

#[no_mangle]
pub unsafe extern "C" fn allocArrayAllocate(mut array: *mut AllocArray) -> ArrayIdx {
    if !(*array).freeElements.is_null() {
        let mut element: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        element = (*array).freeElements;
        (*array).freeElements = (*element).next;
        #[cfg(feature = "debug-assembly")]
        {
            (*array).elementsRecycled += 1;
        }
        return (*element).idx;
    }
    if (*array).currentElements >= (*array).maxElements {
        if (*array).currentBlocks == (*array).maxBlocks {
            (*array).maxBlocks = ((*array).maxBlocks as ::core::ffi::c_ulong)
                .wrapping_add(BLOCKS_ALLOC_SIZE as ::core::ffi::c_ulong)
                as size_t as size_t;
            (*array).blocks = reallocOrExit4(
                (*array).blocks as *mut ::core::ffi::c_void,
                (*array).maxBlocks,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                b"void*\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut *mut ::core::ffi::c_void;
        }
        let ref mut fresh7 = *(*array).blocks.offset((*array).currentBlocks as isize);
        *fresh7 = mallocOrExit3(
            (*array).blockSize,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
        (*array).currentBlocks = (*array).currentBlocks.wrapping_add(1);
        (*array).currentElements = 0 as size_t;
    }
    (*array).currentElements = (*array).currentElements.wrapping_add(1);
    #[cfg(not(feature = "very-big-assembly"))]
    if (*array)
        .maxElements
        .wrapping_mul((*array).currentBlocks.wrapping_sub(1 as size_t))
        .wrapping_add((*array).currentElements)
        == UINT32_MAX as size_t
    {
        #[cfg(not(feature = "debug-assembly"))]
        velvetLog(
            c">>> Reached maximum elements addressable with %i bits\n".as_ptr(),
            INDEX_LENGTH,
        );
        #[cfg(feature = "debug-assembly")]
        velvetLog(
            c">>> Reached maximum `%s' addressable with %i bits\n".as_ptr(),
            (*array).name,
            INDEX_LENGTH,
        );
        abort();
    }
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsAllocated += 1;
    }
    return (*array)
        .maxElements
        .wrapping_mul((*array).currentBlocks.wrapping_sub(1 as size_t))
        .wrapping_add((*array).currentElements) as ArrayIdx;
}

unsafe extern "C" fn allocArrayGetElement(
    mut array: *mut AllocArray,
    mut idx: ArrayIdx,
) -> *mut ::core::ffi::c_void {
    if idx != NULL_IDX as ArrayIdx {
        let i: ArrayIdx = idx.wrapping_sub(1 as ArrayIdx);
        let blockIdx: ArrayIdx = (i as size_t).wrapping_div((*array).maxElements) as ArrayIdx;
        let elementIdx: ArrayIdx = (i as size_t).wrapping_rem((*array).maxElements) as ArrayIdx;
        return (*(*array).blocks.offset(blockIdx as isize) as *mut ::core::ffi::c_char)
            .offset((elementIdx as size_t).wrapping_mul((*array).elementSize) as isize)
            as *mut ::core::ffi::c_void;
    }
    return NULL_0;
}

#[no_mangle]
pub unsafe extern "C" fn allocArrayFree(mut array: *mut AllocArray, mut idx: ArrayIdx) {
    if idx != NULL_IDX as ArrayIdx {
        let mut freeElem: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        freeElem = allocArrayGetElement(array, idx) as *mut AllocArrayFreeElement;
        (*freeElem).idx = idx;
        (*freeElem).next = (*array).freeElements;
        (*array).freeElements = freeElem;
    }
}

#[cfg(feature = "openmp")]
pub const BLOCKS_ALLOC_SHIFT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
unsafe extern "C" fn initAllocArrayArray(
    mut array: *mut AllocArray,
    mut blocks: *mut ::core::ffi::c_void,
    mut nbBlocks: size_t,
    mut elementSize: size_t,
    mut name: *mut ::core::ffi::c_char,
    mut nbThreads: ::core::ffi::c_int,
    mut thisThread: ::core::ffi::c_int,
) {
    (*array).freeElements = ::core::ptr::null_mut::<AllocArrayFreeElement>();
    (*array).elementSize = elementSize;
    (*array).blockSize =
        ((1 as ::core::ffi::c_int as size_t) << BLOCKS_ALLOC_SHIFT).wrapping_mul(elementSize);
    (*array).maxElements = (1 as ::core::ffi::c_int as size_t) << BLOCKS_ALLOC_SHIFT;
    (*array).maxBlocks = nbBlocks;
    (*array).blocks = blocks as *mut *mut ::core::ffi::c_void;
    let ref mut fresh8 = *(*array).blocks.offset(thisThread as isize);
    *fresh8 = callocOrExit3(
        (*array).blockSize,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
    (*array).currentBlocks = thisThread as size_t;
    (*array).currentElements = 0 as size_t;
    (*array).nbThreads = nbThreads;
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsRecycled = 0;
        (*array).elementsAllocated = 0;
        (*array).name = name;
    }
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn newAllocArrayArray(
    mut n: ::core::ffi::c_uint,
    mut elementSize: size_t,
    mut name: *mut ::core::ffi::c_char,
) -> *mut AllocArray {
    let mut allocArray: *mut AllocArray = ::core::ptr::null_mut::<AllocArray>();
    let mut blocks: *mut *mut ::core::ffi::c_void =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    let mut nbBlocks: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    allocArray = callocOrExit3(
        n.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
        ::core::mem::size_of::<AllocArray>() as size_t,
        b"AllocArray\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut AllocArray;
    nbBlocks = (1 as ::core::ffi::c_int as size_t) << INDEX_LENGTH - BLOCKS_ALLOC_SHIFT;
    blocks = callocOrExit3(
        nbBlocks,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
        b"void*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_void;
    i = 0 as ::core::ffi::c_int;
    while (i as ::core::ffi::c_uint) < n {
        initAllocArrayArray(
            allocArray.offset(i as isize),
            blocks as *mut ::core::ffi::c_void,
            nbBlocks,
            elementSize,
            name,
            n as ::core::ffi::c_int,
            i,
        );
        i += 1;
    }
    (*allocArray.offset(n as isize)).currentBlocks = n as size_t;
    return allocArray;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn destroyAllocArrayArray(mut allocArray: *mut AllocArray) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < (*allocArray.offset(0 as ::core::ffi::c_int as isize)).maxBlocks {
        if !(*(*allocArray.offset(0 as ::core::ffi::c_int as isize))
            .blocks
            .offset(i as isize))
        .is_null()
        {
            free(
                *(*allocArray.offset(0 as ::core::ffi::c_int as isize))
                    .blocks
                    .offset(i as isize),
            );
        }
        i += 1;
    }
    free((*allocArray.offset(0 as ::core::ffi::c_int as isize)).blocks as *mut ::core::ffi::c_void);
    free(allocArray as *mut ::core::ffi::c_void);
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn allocArrayArrayAllocate(mut array: *mut AllocArray) -> ArrayIdx {
    let mut thread: ::core::ffi::c_int = omp_get_thread_num();
    let mut lastArray: *mut AllocArray = array.offset((*array).nbThreads as isize);
    array = array.offset(thread as isize);
    if !(*array).freeElements.is_null() {
        let mut element: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        element = (*array).freeElements;
        (*array).freeElements = (*element).next;
        #[cfg(feature = "debug-assembly")]
        {
            (*array).elementsRecycled += 1;
        }
        return (*element).idx;
    }
    if (*array).currentElements >= (*array).maxElements {
        (*array).currentBlocks = crate::omp::critical(|| {
            let block = (*lastArray).currentBlocks;
            (*lastArray).currentBlocks = block.wrapping_add(1);
            block
        });
        if (*array).currentBlocks >= (*array).maxBlocks {
            #[cfg(not(feature = "debug-assembly"))]
            velvetLog(
                c">>> Reached maximum elements addressable with %i bits\n".as_ptr(),
                INDEX_LENGTH,
            );
            #[cfg(feature = "debug-assembly")]
            velvetLog(
                c">>> Reached maximum `%s' addressable with %i bits\n".as_ptr(),
                (*array).name,
                INDEX_LENGTH,
            );
            abort();
        }
        let ref mut fresh10 = *(*array).blocks.offset((*array).currentBlocks as isize);
        *fresh10 = callocOrExit3(
            (*array).blockSize,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
        (*array).currentElements = 0 as size_t;
    }
    (*array).currentElements = (*array).currentElements.wrapping_add(1);
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsAllocated += 1;
    }
    return (*array)
        .maxElements
        .wrapping_mul((*array).currentBlocks)
        .wrapping_add((*array).currentElements) as ArrayIdx;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn allocArrayArrayFree(mut array: *mut AllocArray, mut idx: ArrayIdx) {
    if idx != NULL_IDX as ArrayIdx {
        let mut freeElem: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        freeElem = allocArrayGetElement(array, idx) as *mut AllocArrayFreeElement;
        (*freeElem).idx = idx;
        (*freeElem).next = (*array).freeElements;
        (*array).freeElements = freeElem;
    }
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::allocArray_h::AllocArray_st;
