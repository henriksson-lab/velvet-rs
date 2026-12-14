// Rust translation of Velvet src/scaffold.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)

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
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn erf(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn getSequenceLengths(reads: *mut ReadSet, wordLength: ::core::ffi::c_int) -> *mut ShortLength;
    fn getPassageMarkerSequenceID(marker: PassageMarkerI) -> IDnum;
    fn getPassageMarkerStart(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerFinish(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getNodeInGraph(graph_0: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn markerCount(node: *mut Node) -> IDnum;
    fn getNodeReads(node: *mut Node, graph_0: *mut Graph) -> *mut ShortReadMarker;
    fn getNodeReadCount(node: *mut Node, graph_0: *mut Graph) -> IDnum;
    fn getUniqueness(node: *mut Node) -> boolean;
    fn getShortReadMarkerAtIndex(array: *mut ShortReadMarker, index: IDnum)
        -> *mut ShortReadMarker;
    fn getShortReadMarkerID(marker: *mut ShortReadMarker) -> IDnum;
    fn getShortReadMarkerPosition(marker: *mut ShortReadMarker) -> Coordinate;
    fn getShortReadMarkerOffset(marker: *mut ShortReadMarker) -> ShortLength;
    fn nodeCount(graph_0: *mut Graph) -> IDnum;
    fn sequenceCount(graph_0: *mut Graph) -> IDnum;
    fn getWordLength(graph_0: *mut Graph) -> ::core::ffi::c_int;
    fn setInsertLengths(
        graph_0: *mut Graph,
        cat: Category,
        insertLength: Coordinate,
        insertLength_std_dev: Coordinate,
    );
    fn getInsertLength(graph_0: *mut Graph, cat: Category) -> Coordinate;
    fn getInsertLength_var(graph_0: *mut Graph, cat: Category) -> ::core::ffi::c_double;
    fn callocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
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
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn erf(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_init_lock(_: *mut omp_lock_t);
    fn omp_set_lock(_: *mut omp_lock_t);
    fn omp_unset_lock(_: *mut omp_lock_t);
    fn getSequenceLengths(reads: *mut ReadSet, wordLength: ::core::ffi::c_int) -> *mut ShortLength;
    fn getPassageMarkerSequenceID(marker: PassageMarkerI) -> IDnum;
    fn getPassageMarkerStart(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerFinish(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getNodeInGraph(graph_0: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn markerCount(node: *mut Node) -> IDnum;
    fn getNodeReads(node: *mut Node, graph_0: *mut Graph) -> *mut ShortReadMarker;
    fn getNodeReadCount(node: *mut Node, graph_0: *mut Graph) -> IDnum;
    fn getUniqueness(node: *mut Node) -> boolean;
    fn getShortReadMarkerAtIndex(array: *mut ShortReadMarker, index: IDnum)
        -> *mut ShortReadMarker;
    fn getShortReadMarkerID(marker: *mut ShortReadMarker) -> IDnum;
    fn getShortReadMarkerPosition(marker: *mut ShortReadMarker) -> Coordinate;
    fn getShortReadMarkerOffset(marker: *mut ShortReadMarker) -> ShortLength;
    fn nodeCount(graph_0: *mut Graph) -> IDnum;
    fn sequenceCount(graph_0: *mut Graph) -> IDnum;
    fn getWordLength(graph_0: *mut Graph) -> ::core::ffi::c_int;
    fn setInsertLengths(
        graph_0: *mut Graph,
        cat: Category,
        insertLength: Coordinate,
        insertLength_std_dev: Coordinate,
    );
    fn getInsertLength(graph_0: *mut Graph, cat: Category) -> Coordinate;
    fn getInsertLength_var(graph_0: *mut Graph, cat: Category) -> ::core::ffi::c_double;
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
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
    fn newRecycleBinArray(
        n: ::core::ffi::c_uint,
        node_size: size_t,
        nodes_per_chunk: ::core::ffi::c_int,
    ) -> *mut RecycleBin;
    fn destroyRecycleBinArray(recycle_bin: *mut RecycleBin);
    fn getRecycleBinInArray(
        recycleBin: *mut RecycleBin,
        position: ::core::ffi::c_int,
    ) -> *mut RecycleBin;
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

pub type __int8_t = i8;

pub type __uint8_t = u8;

pub type __int16_t = i16;

pub type __uint16_t = u16;

pub type __int32_t = i32;

pub type __uint32_t = u32;

pub type __int64_t = i64;

pub type __uint64_t = u64;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

pub type __time_t = ::core::ffi::c_long;

pub type __suseconds_t = ::core::ffi::c_long;

pub type int8_t = __int8_t;

pub type int16_t = __int16_t;

pub type int32_t = __int32_t;

pub type int64_t = __int64_t;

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

pub type _IO_lock_t = ();

pub type FILE = _IO_FILE;

#[cfg(feature = "openmp")]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct omp_lock_t {
    pub storage: [::core::ffi::c_uchar; 4],
}

pub type uint8_t = __uint8_t;

pub type uint32_t = __uint32_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub use crate::src::globals::ArrayIdx;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub type Node = node_st;

pub type Graph = graph_st;

pub type ShortReadMarker = shortReadMarker_st;

pub type PassageMarkerI = ArrayIdx;

pub type RecycleBin = recycleBin_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct connection_st {
    pub destination: *mut Node,
    pub right: *mut Connection,
    pub left: *mut Connection,
    pub twin: *mut Connection,
    pub distance: ::core::ffi::c_float,
    pub variance: ::core::ffi::c_float,
    pub direct_count: IDnum,
    pub paired_count: IDnum,
    pub clean: ::core::ffi::c_uchar,
}

pub type Connection = connection_st;

pub type ReadOccurence = readOccurence_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct readOccurence_st {
    pub position: IDnum,
    pub offset: IDnum,
    pub nodeID: IDnum,
}

pub type ConnectionStack = ConnectionStack_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct ConnectionStack_st {
    pub connection: *mut Connection,
    pub next: *mut ConnectionStack,
}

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

pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const REFERENCE: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int;

pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const BLOCK_SIZE: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;

static mut PEBBLE_ROUND_NUM: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

static mut paired_exp_fraction: ::core::ffi::c_double = 0.1f64;

static mut UNRELIABLE_CONNECTION_CUTOFF: IDnum = 5 as IDnum;

static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;

static mut scaffold: *mut *mut Connection =
    ::core::ptr::null::<*mut Connection>() as *mut *mut Connection;

static mut connectionMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static mut estimated: [boolean; CATEGORIES as usize + 1] = [0; CATEGORIES as usize + 1];

#[cfg(feature = "openmp")]
pub const READS_PER_LOCK: ::core::ffi::c_int = 32 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
static mut readsLocks: *mut omp_lock_t = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;

#[cfg(feature = "openmp")]
static mut nodeLocks: *mut omp_lock_t = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;

#[cfg(feature = "openmp")]
unsafe extern "C" fn createReadsLocks() {
    let mut nbLocks: Coordinate = 0;
    let mut lockIndex: Coordinate = 0;
    if !readsLocks.is_null() {
        free(readsLocks as *mut ::core::ffi::c_void);
    }
    nbLocks = (1 as IDnum + sequenceCount(graph) / READS_PER_LOCK as IDnum) as Coordinate;
    readsLocks = mallocOrExit3(
        nbLocks as size_t,
        ::core::mem::size_of::<omp_lock_t>() as size_t,
        b"omp_lock_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut omp_lock_t;
    crate::omp::for_each(
        0 as Coordinate,
        (i64::from(nbLocks) - i64::from(0 as Coordinate)).max(0),
        1,
        0 as u32,
        |lockIndex| {
            omp_init_lock(readsLocks.offset(lockIndex as isize));
        },
    );
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn lockRead(mut readID: IDnum) {
    omp_set_lock(readsLocks.offset((readID / READS_PER_LOCK as IDnum) as isize));
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn unLockRead(mut readID: IDnum) {
    omp_unset_lock(readsLocks.offset((readID / READS_PER_LOCK as IDnum) as isize));
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn createNodeLocks(mut graph_0: *mut Graph) {
    let mut nbNodes: IDnum = 0;
    let mut nodeIndex: IDnum = 0;
    nbNodes = nodeCount(graph_0) + 1 as IDnum;
    if !nodeLocks.is_null() {
        free(nodeLocks as *mut ::core::ffi::c_void);
    }
    nodeLocks = mallocOrExit3(
        nbNodes as size_t,
        ::core::mem::size_of::<omp_lock_t>() as size_t,
        b"omp_lock_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut omp_lock_t;
    crate::omp::for_each(
        0 as ::core::ffi::c_int as IDnum,
        (i64::from(nbNodes) - i64::from(0 as ::core::ffi::c_int as IDnum)).max(0),
        1,
        0 as u32,
        |nodeIndex| {
            omp_init_lock(nodeLocks.offset(nodeIndex as isize));
        },
    );
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn lockTwoNodes(mut nodeID: IDnum, mut node2ID: IDnum) {
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    if node2ID < 0 as IDnum {
        node2ID = -node2ID;
    }
    if nodeID < node2ID {
        omp_set_lock(nodeLocks.offset(nodeID as isize));
        omp_set_lock(nodeLocks.offset(node2ID as isize));
    } else {
        omp_set_lock(nodeLocks.offset(node2ID as isize));
        omp_set_lock(nodeLocks.offset(nodeID as isize));
    };
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn unLockTwoNodes(mut nodeID: IDnum, mut node2ID: IDnum) {
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    if node2ID < 0 as IDnum {
        node2ID = -node2ID;
    }
    omp_unset_lock(nodeLocks.offset(nodeID as isize));
    omp_unset_lock(nodeLocks.offset(node2ID as isize));
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn allocateConnection() -> *mut Connection {
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if connectionMemory.is_null() {
        connectionMemory =
            newRecycleBin(::core::mem::size_of::<Connection>() as size_t, BLOCK_SIZE);
    }
    connect = allocatePointer(connectionMemory) as *mut Connection;
    (*connect).destination = ::core::ptr::null_mut::<Node>();
    (*connect).clean = false_0 as ::core::ffi::c_uchar;
    return connect;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn allocateConnection() -> *mut Connection {
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    crate::omp::critical(|| {
        if connectionMemory.is_null() {
            connectionMemory =
                newRecycleBin(::core::mem::size_of::<Connection>() as size_t, BLOCK_SIZE);
        }
        connect = allocatePointer(connectionMemory) as *mut Connection;
    });
    (*connect).destination = ::core::ptr::null_mut::<Node>();
    (*connect).clean = false_0 as ::core::ffi::c_uchar;
    return connect;
}

unsafe extern "C" fn deallocateConnection(mut connect: *mut Connection) {
    deallocatePointer(connectionMemory, connect as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn getConnectionDestination(mut connect: *mut Connection) -> *mut Node {
    return (*connect).destination;
}

#[no_mangle]
pub unsafe extern "C" fn getNextConnection(mut connect: *mut Connection) -> *mut Connection {
    return (*connect).right;
}

#[no_mangle]
pub unsafe extern "C" fn getTwinConnection(mut connect: *mut Connection) -> *mut Connection {
    return (*connect).twin;
}

#[no_mangle]
pub unsafe extern "C" fn getConnectionDistance(mut connect: *mut Connection) -> Coordinate {
    return (*connect).distance as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn getConnectionVariance(
    mut connect: *mut Connection,
) -> ::core::ffi::c_double {
    return (*connect).variance as ::core::ffi::c_double;
}

#[no_mangle]
pub unsafe extern "C" fn getConnectionDirectCount(mut connect: *mut Connection) -> IDnum {
    return (*connect).direct_count;
}

#[no_mangle]
pub unsafe extern "C" fn getConnectionPairedCount(mut connect: *mut Connection) -> IDnum {
    return (*connect).paired_count;
}

#[no_mangle]
pub unsafe extern "C" fn getConnection(mut node: *mut Node) -> *mut Connection {
    return *scaffold.offset((getNodeID(node) + nodeCount(graph)) as isize);
}

#[no_mangle]
pub unsafe extern "C" fn incrementConnectionDistance(
    mut connect: *mut Connection,
    mut increment: Coordinate,
) {
    (*connect).distance += increment as ::core::ffi::c_float;
}

unsafe extern "C" fn norm(mut X: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return 0.4f64 * exp(-X * X / 2 as ::core::ffi::c_int as ::core::ffi::c_double);
}

unsafe extern "C" fn normInt(
    mut X: ::core::ffi::c_double,
    mut Y: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return (erf(0.7f64 * Y) - erf(0.7f64 * X)) / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
}

unsafe extern "C" fn expectedNumberOfConnections(
    mut IDA: IDnum,
    mut connect: *mut Connection,
    mut counts: *mut *mut IDnum,
    mut cat: Category,
) -> IDnum {
    let mut A: *mut Node = getNodeInGraph(graph, IDA);
    let mut B: *mut Node = (*connect).destination;
    let mut left: ::core::ffi::c_double = 0.;
    let mut middle: ::core::ffi::c_double = 0.;
    let mut right: ::core::ffi::c_double = 0.;
    let mut longLength: Coordinate = 0;
    let mut shortLength: Coordinate = 0;
    let mut D: Coordinate = 0;
    let mut longCount: IDnum = 0;
    let mut M: ::core::ffi::c_double = 0.;
    let mut N: ::core::ffi::c_double = 0.;
    let mut O: ::core::ffi::c_double = 0.;
    let mut P: ::core::ffi::c_double = 0.;
    let mut mu: Coordinate = getInsertLength(graph, cat);
    let mut sigma: ::core::ffi::c_double = sqrt(getInsertLength_var(graph, cat));
    let mut result: ::core::ffi::c_double = 0.;
    if mu <= 0 as Coordinate {
        return 0 as IDnum;
    }
    if getNodeLength(A) < getNodeLength(B) {
        longLength = getNodeLength(B);
        shortLength = getNodeLength(A);
        longCount =
            *(*counts.offset(cat as isize)).offset((getNodeID(B) + nodeCount(graph)) as isize);
    } else {
        longLength = getNodeLength(A);
        shortLength = getNodeLength(B);
        longCount = *(*counts.offset(cat as isize)).offset((IDA + nodeCount(graph)) as isize);
    }
    D = getConnectionDistance(connect) - (longLength + shortLength) / 2 as Coordinate;
    M = (D - mu) as ::core::ffi::c_double / sigma;
    N = (D + shortLength - mu) as ::core::ffi::c_double / sigma;
    O = (D + longLength - mu) as ::core::ffi::c_double / sigma;
    P = (D + shortLength + longLength - mu) as ::core::ffi::c_double / sigma;
    left = (norm(M) - norm(N) - M * normInt(M, N)) * sigma;
    middle = shortLength as ::core::ffi::c_double * normInt(N, O);
    right = (norm(O) - norm(P) - P * normInt(O, P)) * -sigma;
    result = longCount as ::core::ffi::c_double * (left + middle + right)
        / longLength as ::core::ffi::c_double;
    if result > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        return result as IDnum;
    } else {
        return 0 as IDnum;
    };
}

#[no_mangle]
pub unsafe extern "C" fn destroyConnection(mut connect: *mut Connection, mut nodeID: IDnum) {
    let mut previous: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut next: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if connect.is_null() {
        return;
    }
    previous = (*connect).left;
    next = (*connect).right;
    if !previous.is_null() {
        (*previous).right = next;
    }
    if !next.is_null() {
        (*next).left = previous;
    }
    if *scaffold.offset((nodeID + nodeCount(graph)) as isize) == connect {
        let ref mut fresh8 = *scaffold.offset((nodeID + nodeCount(graph)) as isize);
        *fresh8 = next;
    }
    if !(*connect).twin.is_null() {
        (*(*connect).twin).twin = ::core::ptr::null_mut::<Connection>();
        destroyConnection((*connect).twin, getNodeID((*connect).destination));
    }
    deallocateConnection(connect);
}

unsafe extern "C" fn testConnection(
    mut IDA: IDnum,
    mut connect: *mut Connection,
    mut counts: *mut *mut IDnum,
    mut shadows: *mut boolean,
) -> boolean {
    let mut total: IDnum = 0 as IDnum;
    let mut cat: Category = 0;
    if getUniqueness((*connect).destination) == 0 {
        return true_0 as boolean;
    }
    if (*connect).paired_count + (*connect).direct_count < UNRELIABLE_CONNECTION_CUTOFF {
        return false_0 as boolean;
    }
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        if *shadows.offset(cat as isize) == 0 || cat as ::core::ffi::c_int <= PEBBLE_ROUND_NUM {
            total = (total as IDnum
                + expectedNumberOfConnections(IDA, connect, counts, cat) as IDnum)
                as IDnum;
        }
        cat += 1;
    }
    return ((*connect).paired_count as ::core::ffi::c_double
        >= total as ::core::ffi::c_double * paired_exp_fraction) as ::core::ffi::c_int
        as boolean;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn computeReadToNodeCounts(mut totalCount: *mut Coordinate) -> *mut IDnum {
    let mut nodeIndex: IDnum = 0;
    let mut maxNodeIndex: IDnum = 2 as IDnum * nodeCount(graph) + 1 as IDnum;
    let mut maxReadIndex: IDnum = sequenceCount(graph) + 1 as IDnum;
    let mut readNodeCounts: *mut IDnum = callocOrExit3(
        maxReadIndex as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut readMarker: *mut ::core::ffi::c_uchar = callocOrExit3(
        (1 as IDnum + maxReadIndex / 8 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    let mut total: Coordinate = 0 as Coordinate;
    velvetLog(
        b"Computing read to node mapping array sizes\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    nodeIndex = 0 as ::core::ffi::c_int as IDnum;
    while nodeIndex < maxNodeIndex {
        let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
        let mut nodeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
        let mut nodeReadCount: IDnum = 0;
        let mut readIndex: IDnum = 0;
        node = getNodeInGraph(graph, nodeIndex - nodeCount(graph));
        if !node.is_null() {
            nodeArray = getNodeReads(node, graph);
            nodeReadCount = getNodeReadCount(node, graph);
            readIndex = 0 as ::core::ffi::c_int as IDnum;
            while readIndex < nodeReadCount {
                let mut shortMarker: *mut ShortReadMarker =
                    ::core::ptr::null_mut::<ShortReadMarker>();
                let mut readID: IDnum = 0;
                shortMarker = getShortReadMarkerAtIndex(nodeArray, readIndex);
                readID = getShortReadMarkerID(shortMarker);
                let ref mut fresh15 = *readNodeCounts.offset(readID as isize);
                *fresh15 += 1;
                total += 1;
                readIndex += 1;
            }
        }
        nodeIndex += 1;
    }
    nodeIndex = 0 as ::core::ffi::c_int as IDnum;
    while nodeIndex < maxNodeIndex {
        let mut node_0: *mut Node = ::core::ptr::null_mut::<Node>();
        let mut marker: PassageMarkerI = 0;
        node_0 = getNodeInGraph(graph, nodeIndex - nodeCount(graph));
        if !node_0.is_null() {
            marker = getMarker(node_0);
            while marker != NULL_IDX as PassageMarkerI {
                let mut readIndex_0: IDnum = getPassageMarkerSequenceID(marker);
                if !(readIndex_0 < 0 as IDnum) {
                    let idx: ::core::ffi::c_uint =
                        (readIndex_0 / 8 as IDnum) as ::core::ffi::c_uint;
                    let mask: ::core::ffi::c_uint = ((1 as ::core::ffi::c_int)
                        << (readIndex_0 & 7 as IDnum))
                        as ::core::ffi::c_uint;
                    if !(*readMarker.offset(idx as isize) as ::core::ffi::c_uint & mask != 0) {
                        let ref mut fresh16 = *readNodeCounts.offset(readIndex_0 as isize);
                        *fresh16 += 1;
                        total += 1;
                        let ref mut fresh17 = *readMarker.offset(idx as isize);
                        *fresh17 = (*fresh17 as ::core::ffi::c_uint | mask) as ::core::ffi::c_uchar;
                    }
                }
                marker = getNextInNode(marker);
            }
            marker = getMarker(node_0);
            while marker != NULL_IDX as PassageMarkerI {
                let mut readIndex_1: IDnum = getPassageMarkerSequenceID(marker);
                if readIndex_1 > 0 as IDnum {
                    *readMarker.offset((readIndex_1 / 8 as IDnum) as isize) =
                        0 as ::core::ffi::c_uchar;
                }
                marker = getNextInNode(marker);
            }
        }
        nodeIndex += 1;
    }
    *totalCount = total;
    free(readMarker as *mut ::core::ffi::c_void);
    return readNodeCounts;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn computeReadToNodeCounts(mut totalCount: *mut Coordinate) -> *mut IDnum {
    let mut nodeIndex: IDnum = 0;
    let mut maxNodeIndex: IDnum = 2 as IDnum * nodeCount(graph) + 1 as IDnum;
    let mut maxReadIndex: IDnum = sequenceCount(graph) + 1 as IDnum;
    let mut readNodeCounts: *mut IDnum = callocOrExit3(
        maxReadIndex as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut readMarker: *mut ::core::ffi::c_uchar = callocOrExit3(
        (1 as IDnum + maxReadIndex / 8 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    let mut total: Coordinate = 0 as Coordinate;
    velvetLog(
        b"Computing read to node mapping array sizes\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    total = crate::omp::sum(
        (i64::from(maxNodeIndex) - i64::from(0 as ::core::ffi::c_int as IDnum)).max(0),
        |nodeIndex, partial| {
            let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
            let mut nodeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
            let mut nodeReadCount: IDnum = 0;
            let mut readIndex: IDnum = 0;
            node = getNodeInGraph(graph, nodeIndex - nodeCount(graph));
            if !node.is_null() {
                nodeArray = getNodeReads(node, graph);
                nodeReadCount = getNodeReadCount(node, graph);
                readIndex = 0 as ::core::ffi::c_int as IDnum;
                while readIndex < nodeReadCount {
                    let mut shortMarker: *mut ShortReadMarker =
                        ::core::ptr::null_mut::<ShortReadMarker>();
                    let mut readID: IDnum = 0;
                    shortMarker = getShortReadMarkerAtIndex(nodeArray, readIndex);
                    readID = getShortReadMarkerID(shortMarker);
                    crate::src::globals::AtomicIDnum::from_ptr(
                        readNodeCounts.offset(readID as isize),
                    )
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    *partial += 1;
                    readIndex += 1;
                }
            }
        },
    );
    nodeIndex = 0 as ::core::ffi::c_int as IDnum;
    while nodeIndex < maxNodeIndex {
        let mut node_0: *mut Node = ::core::ptr::null_mut::<Node>();
        let mut marker: PassageMarkerI = 0;
        node_0 = getNodeInGraph(graph, nodeIndex - nodeCount(graph));
        if !node_0.is_null() {
            marker = getMarker(node_0);
            while marker != NULL_IDX as PassageMarkerI {
                let mut readIndex_0: IDnum = getPassageMarkerSequenceID(marker);
                if !(readIndex_0 < 0 as IDnum) {
                    let idx: ::core::ffi::c_uint =
                        (readIndex_0 / 8 as IDnum) as ::core::ffi::c_uint;
                    let mask: ::core::ffi::c_uint = ((1 as ::core::ffi::c_int)
                        << (readIndex_0 & 7 as IDnum))
                        as ::core::ffi::c_uint;
                    if !(*readMarker.offset(idx as isize) as ::core::ffi::c_uint & mask != 0) {
                        let ref mut fresh16 = *readNodeCounts.offset(readIndex_0 as isize);
                        *fresh16 += 1;
                        total += 1;
                        let ref mut fresh17 = *readMarker.offset(idx as isize);
                        *fresh17 = (*fresh17 as ::core::ffi::c_uint | mask) as ::core::ffi::c_uchar;
                    }
                }
                marker = getNextInNode(marker);
            }
            marker = getMarker(node_0);
            while marker != NULL_IDX as PassageMarkerI {
                let mut readIndex_1: IDnum = getPassageMarkerSequenceID(marker);
                if readIndex_1 > 0 as IDnum {
                    *readMarker.offset((readIndex_1 / 8 as IDnum) as isize) =
                        0 as ::core::ffi::c_uchar;
                }
                marker = getNextInNode(marker);
            }
        }
        nodeIndex += 1;
    }
    *totalCount = total;
    free(readMarker as *mut ::core::ffi::c_void);
    return readNodeCounts;
}

unsafe extern "C" fn allocateReadToNodeTables(
    mut readNodeCounts: *mut IDnum,
    mut totalCount: Coordinate,
    mut readNodesArray: *mut *mut ReadOccurence,
) -> *mut *mut ReadOccurence {
    let mut offset: Coordinate = 0 as Coordinate;
    let mut readIndex: IDnum = 0;
    let mut maxReadIndex: IDnum = sequenceCount(graph) + 1 as IDnum;
    let mut readNodes: *mut *mut ReadOccurence = callocOrExit3(
        maxReadIndex as size_t,
        ::core::mem::size_of::<*mut ReadOccurence>() as size_t,
        b"ReadOccurence *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ReadOccurence;
    *readNodesArray = callocOrExit3(
        totalCount as size_t,
        ::core::mem::size_of::<ReadOccurence>() as size_t,
        b"ReadOccurence\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ReadOccurence;
    readIndex = 1 as ::core::ffi::c_int as IDnum;
    while readIndex < maxReadIndex {
        if *readNodeCounts.offset(readIndex as isize) != 0 as IDnum {
            let ref mut fresh11 = *readNodes.offset(readIndex as isize);
            *fresh11 = (*readNodesArray).offset(offset as isize);
            offset = (offset as ::core::ffi::c_long
                + *readNodeCounts.offset(readIndex as isize) as ::core::ffi::c_long)
                as Coordinate;
            *readNodeCounts.offset(readIndex as isize) = 0 as ::core::ffi::c_int as IDnum;
        }
        readIndex += 1;
    }
    return readNodes;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn computePartialReadToNodeMappingShort(
    mut nodeID: IDnum,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
) {
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    let mut readIndex: IDnum = 0;
    let mut readArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut node: *mut Node = getNodeInGraph(graph, nodeID);
    let mut nodeArray: *mut ShortReadMarker = getNodeReads(node, graph);
    let mut nodeReadCount: IDnum = getNodeReadCount(node, graph);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < nodeReadCount {
        shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
        readIndex = getShortReadMarkerID(shortMarker);
        readArray = *readNodes.offset(readIndex as isize);
        readOccurence = readArray.offset(*readNodeCounts.offset(readIndex as isize) as isize)
            as *mut ReadOccurence;
        (*readOccurence).nodeID = nodeID;
        (*readOccurence).position = getShortReadMarkerPosition(shortMarker) as IDnum;
        (*readOccurence).offset = getShortReadMarkerOffset(shortMarker) as IDnum;
        let ref mut fresh14 = *readNodeCounts.offset(readIndex as isize);
        *fresh14 += 1;
        index += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn computePartialReadToNodeMappingShort(
    mut nodeID: IDnum,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
) {
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    let mut readIndex: IDnum = 0;
    let mut readArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut node: *mut Node = getNodeInGraph(graph, nodeID);
    let mut nodeArray: *mut ShortReadMarker = getNodeReads(node, graph);
    let mut nodeReadCount: IDnum = getNodeReadCount(node, graph);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < nodeReadCount {
        shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
        readIndex = getShortReadMarkerID(shortMarker);
        readArray = *readNodes.offset(readIndex as isize);
        lockRead(readIndex);
        readOccurence = readArray.offset(*readNodeCounts.offset(readIndex as isize) as isize)
            as *mut ReadOccurence;
        (*readOccurence).nodeID = nodeID;
        (*readOccurence).position = getShortReadMarkerPosition(shortMarker) as IDnum;
        (*readOccurence).offset = getShortReadMarkerOffset(shortMarker) as IDnum;
        let ref mut fresh14 = *readNodeCounts.offset(readIndex as isize);
        *fresh14 += 1;
        unLockRead(readIndex);
        index += 1;
    }
}

unsafe extern "C" fn computePartialReadToNodeMappingLong(
    mut nodeID: IDnum,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readMarker: *mut ::core::ffi::c_uchar,
    mut reads: *mut ReadSet,
) {
    let mut readIndex: IDnum = 0;
    let mut readArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut node: *mut Node = getNodeInGraph(graph, nodeID);
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        readIndex = getPassageMarkerSequenceID(marker);
        if !(readIndex <= 0 as IDnum
            || *(*reads)
                .categories
                .offset((readIndex - 1 as IDnum) as isize) as ::core::ffi::c_int
                == REFERENCE)
        {
            let idx: ::core::ffi::c_uint = (readIndex / 8 as IDnum) as ::core::ffi::c_uint;
            let mask: ::core::ffi::c_uint =
                ((1 as ::core::ffi::c_int) << (readIndex & 7 as IDnum)) as ::core::ffi::c_uint;
            if *readMarker.offset(idx as isize) as ::core::ffi::c_uint & mask != 0 {
                readArray = *readNodes.offset(readIndex as isize);
                readOccurence = readArray
                    .offset((*readNodeCounts.offset(readIndex as isize) - 1 as IDnum) as isize)
                    as *mut ReadOccurence;
                (*readOccurence).position = -(1 as ::core::ffi::c_int) as IDnum;
                (*readOccurence).offset = -(1 as ::core::ffi::c_int) as IDnum;
            } else {
                readArray = *readNodes.offset(readIndex as isize);
                readOccurence = readArray
                    .offset(*readNodeCounts.offset(readIndex as isize) as isize)
                    as *mut ReadOccurence;
                (*readOccurence).nodeID = nodeID;
                (*readOccurence).position = getStartOffset(marker) as IDnum;
                (*readOccurence).offset = getPassageMarkerStart(marker) as IDnum;
                let ref mut fresh12 = *readNodeCounts.offset(readIndex as isize);
                *fresh12 += 1;
                let ref mut fresh13 = *readMarker.offset(idx as isize);
                *fresh13 = (*fresh13 as ::core::ffi::c_uint | mask) as ::core::ffi::c_uchar;
            }
        }
        marker = getNextInNode(marker);
    }
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        readIndex = getPassageMarkerSequenceID(marker);
        if readIndex > 0 as IDnum {
            *readMarker.offset((readIndex / 8 as IDnum) as isize) = 0 as ::core::ffi::c_uchar;
        }
        marker = getNextInNode(marker);
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn computeReadToNodeMappings(
    mut readNodeCounts: *mut IDnum,
    mut reads: *mut ReadSet,
    mut totalCount: Coordinate,
    mut readNodesArray: *mut *mut ReadOccurence,
) -> *mut *mut ReadOccurence {
    let mut readMarker: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut nodeID: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    let mut readNodes: *mut *mut ReadOccurence =
        allocateReadToNodeTables(readNodeCounts, totalCount, readNodesArray);
    velvetLog(b"Computing read to node mappings\n\0" as *const u8 as *const ::core::ffi::c_char);
    nodeID = -nodes;
    while nodeID <= nodes {
        if nodeID != 0 as IDnum && !getNodeInGraph(graph, nodeID).is_null() {
            computePartialReadToNodeMappingShort(nodeID, readNodes, readNodeCounts);
        }
        nodeID += 1;
    }
    readMarker = callocOrExit3(
        (1 as IDnum + sequenceCount(graph) / 8 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    nodeID = -nodes;
    while nodeID <= nodes {
        if nodeID != 0 as IDnum && !getNodeInGraph(graph, nodeID).is_null() {
            computePartialReadToNodeMappingLong(
                nodeID,
                readNodes,
                readNodeCounts,
                readMarker,
                reads,
            );
        }
        nodeID += 1;
    }
    free(readMarker as *mut ::core::ffi::c_void);
    return readNodes;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn computeReadToNodeMappings(
    mut readNodeCounts: *mut IDnum,
    mut reads: *mut ReadSet,
    mut totalCount: Coordinate,
    mut readNodesArray: *mut *mut ReadOccurence,
) -> *mut *mut ReadOccurence {
    let mut readMarker: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut nodeID: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    let mut readNodes: *mut *mut ReadOccurence =
        allocateReadToNodeTables(readNodeCounts, totalCount, readNodesArray);
    velvetLog(b"Computing read to node mappings\n\0" as *const u8 as *const ::core::ffi::c_char);
    createReadsLocks();
    crate::omp::for_each(
        -nodes,
        (i64::from(nodes) - i64::from(-nodes) + 1).max(0),
        1,
        0 as u32,
        |nodeID| {
            if nodeID != 0 as IDnum && !getNodeInGraph(graph, nodeID).is_null() {
                computePartialReadToNodeMappingShort(nodeID, readNodes, readNodeCounts);
            }
        },
    );
    free(readsLocks as *mut ::core::ffi::c_void);
    readsLocks = ::core::ptr::null_mut::<omp_lock_t>();
    readMarker = callocOrExit3(
        (1 as IDnum + sequenceCount(graph) / 8 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    nodeID = -nodes;
    while nodeID <= nodes {
        if nodeID != 0 as IDnum && !getNodeInGraph(graph, nodeID).is_null() {
            computePartialReadToNodeMappingLong(
                nodeID,
                readNodes,
                readNodeCounts,
                readMarker,
                reads,
            );
        }
        nodeID += 1;
    }
    free(readMarker as *mut ::core::ffi::c_void);
    return readNodes;
}

unsafe extern "C" fn countCoOccurences(
    mut coOccurencesCount: *mut IDnum,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
) -> *mut ::core::ffi::c_uchar {
    let mut readIndex: IDnum = 0;
    let mut readPairIndex: IDnum = 0;
    let mut readNodeCount: IDnum = 0;
    let mut readOccurenceIndex: IDnum = 0;
    let mut readPairOccurenceIndex: IDnum = 0;
    let mut readOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readPairOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut interestingReads: *mut ::core::ffi::c_uchar = callocOrExit3(
        (1 as IDnum + sequenceCount(graph) / 8 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    let mut libID: Category = 0;
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        *coOccurencesCount.offset(libID as isize) = 0 as ::core::ffi::c_int as IDnum;
        libID += 1;
    }
    readIndex = 0 as ::core::ffi::c_int as IDnum;
    while readIndex < sequenceCount(graph) {
        if !(*readPairs.offset(readIndex as isize) < readIndex
            || getInsertLength(graph, *cats.offset(readIndex as isize))
                > -(1 as ::core::ffi::c_int) as Coordinate)
        {
            libID = (*cats.offset(readIndex as isize) as ::core::ffi::c_int
                / 2 as ::core::ffi::c_int) as Category;
            readPairIndex = *readPairs.offset(readIndex as isize);
            readOccurenceIndex = 0 as ::core::ffi::c_int as IDnum;
            readOccurence = *readNodes.offset((readIndex + 1 as IDnum) as isize);
            readNodeCount = *readNodeCounts.offset((readIndex + 1 as IDnum) as isize);
            readPairOccurenceIndex =
                *readNodeCounts.offset((readPairIndex + 1 as IDnum) as isize) - 1 as IDnum;
            readPairOccurence = (*readNodes.offset((readPairIndex + 1 as IDnum) as isize))
                .offset(readPairOccurenceIndex as isize)
                as *mut ReadOccurence;
            while readOccurenceIndex < readNodeCount && readPairOccurenceIndex >= 0 as IDnum {
                if (*readOccurence).nodeID == -(*readPairOccurence).nodeID {
                    if (*readOccurence).position > 0 as IDnum
                        && (*readPairOccurence).position > 0 as IDnum
                    {
                        let ref mut fresh9 = *coOccurencesCount.offset(libID as isize);
                        *fresh9 += 1;
                        let ref mut fresh10 =
                            *interestingReads.offset((readIndex / 8 as IDnum) as isize);
                        *fresh10 = (*fresh10 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << (readIndex & 7 as IDnum))
                            as ::core::ffi::c_uchar;
                        break;
                    } else {
                        readOccurence = readOccurence.offset(1);
                        readOccurenceIndex += 1;
                        readPairOccurence = readPairOccurence.offset(-1);
                        readPairOccurenceIndex -= 1;
                    }
                } else if (*readOccurence).nodeID < -(*readPairOccurence).nodeID {
                    readOccurence = readOccurence.offset(1);
                    readOccurenceIndex += 1;
                } else {
                    readPairOccurence = readPairOccurence.offset(-1);
                    readPairOccurenceIndex -= 1;
                }
            }
        }
        readIndex += 1;
    }
    return interestingReads;
}

unsafe extern "C" fn measureCoOccurences(
    mut coOccurences: *mut *mut IDnum,
    mut interestingReads: *mut ::core::ffi::c_uchar,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
) {
    let mut coOccurencesIndex: [IDnum; CATEGORIES as usize + 1] = [0; CATEGORIES as usize + 1];
    let mut observationIndex: IDnum = 0;
    let mut readIndex: IDnum = 0;
    let mut readPairIndex: IDnum = 0;
    let mut readNodeCount: IDnum = 0;
    let mut readOccurenceIndex: IDnum = 0;
    let mut readPairOccurenceIndex: IDnum = 0;
    let mut readOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readPairOccurence: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut libID: Category = 0;
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        coOccurencesIndex[libID as usize] = 0 as ::core::ffi::c_int as IDnum;
        libID += 1;
    }
    readIndex = 0 as ::core::ffi::c_int as IDnum;
    while readIndex < sequenceCount(graph) {
        if !(*interestingReads.offset((readIndex / 8 as IDnum) as isize) as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (readIndex & 7 as IDnum)
            == 0)
        {
            libID = (*cats.offset(readIndex as isize) as ::core::ffi::c_int
                / 2 as ::core::ffi::c_int) as Category;
            readPairIndex = *readPairs.offset(readIndex as isize);
            observationIndex = coOccurencesIndex[libID as usize];
            readOccurence = *readNodes.offset((readIndex + 1 as IDnum) as isize);
            readOccurenceIndex = 0 as ::core::ffi::c_int as IDnum;
            readNodeCount = *readNodeCounts.offset((readIndex + 1 as IDnum) as isize);
            readPairOccurenceIndex =
                *readNodeCounts.offset((readPairIndex + 1 as IDnum) as isize) - 1 as IDnum;
            readPairOccurence = (*readNodes.offset((readPairIndex + 1 as IDnum) as isize))
                .offset(readPairOccurenceIndex as isize)
                as *mut ReadOccurence;
            while readOccurenceIndex < readNodeCount && readPairOccurenceIndex >= 0 as IDnum {
                if (*readOccurence).nodeID == -(*readPairOccurence).nodeID {
                    if (*readOccurence).position > 0 as IDnum
                        && (*readPairOccurence).position > 0 as IDnum
                    {
                        *(*coOccurences.offset(libID as isize)).offset(observationIndex as isize) =
                            (getNodeLength(getNodeInGraph(graph, (*readOccurence).nodeID))
                                + getWordLength(graph) as Coordinate
                                - 1 as Coordinate
                                - ((*readOccurence).position - (*readOccurence).offset)
                                    as Coordinate
                                - ((*readPairOccurence).position - (*readPairOccurence).offset)
                                    as Coordinate) as IDnum;
                        coOccurencesIndex[libID as usize] += 1;
                        break;
                    } else {
                        readOccurence = readOccurence.offset(1);
                        readOccurenceIndex += 1;
                        readPairOccurence = readPairOccurence.offset(-1);
                        readPairOccurenceIndex -= 1;
                    }
                } else if (*readOccurence).nodeID < -(*readPairOccurence).nodeID {
                    readOccurence = readOccurence.offset(1);
                    readOccurenceIndex += 1;
                } else {
                    readPairOccurence = readPairOccurence.offset(-1);
                    readPairOccurenceIndex -= 1;
                }
            }
        }
        readIndex += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn compareReadOccurences(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut cA: *mut IDnum = A as *mut IDnum;
    let mut cB: *mut IDnum = B as *mut IDnum;
    if *cA > *cB {
        return 1 as ::core::ffi::c_int;
    }
    if *cA == *cB {
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}

unsafe extern "C" fn estimateLibraryInsertLength(
    mut coOccurences: *mut IDnum,
    mut coOccurencesCount: IDnum,
    mut libID: Category,
) {
    let mut median: Coordinate = 0;
    let mut variance: Coordinate = 0;
    let mut index: IDnum = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    qsort(
        coOccurences as *mut ::core::ffi::c_void,
        coOccurencesCount as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        Some(
            compareReadOccurences
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    median = *coOccurences.offset((coOccurencesCount / 2 as IDnum) as isize) as Coordinate;
    variance = 0 as Coordinate;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < coOccurencesCount {
        if *coOccurences.offset(index as isize) > 0 as IDnum
            && (*coOccurences.offset(index as isize) as Coordinate) < 5 as Coordinate * median
        {
            variance = (variance as ::core::ffi::c_long
                + ((*coOccurences.offset(index as isize) as Coordinate - median)
                    * (*coOccurences.offset(index as isize) as Coordinate - median))
                    as ::core::ffi::c_long) as Coordinate;
            counter += 1;
        }
        index += 1;
    }
    if counter != 0 {
        variance = (variance as ::core::ffi::c_long / counter as ::core::ffi::c_long) as Coordinate;
    } else {
        variance = 0 as Coordinate;
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < coOccurencesCount {
            variance = (variance as ::core::ffi::c_long
                + ((*coOccurences.offset(index as isize) as Coordinate - median)
                    * (*coOccurences.offset(index as isize) as Coordinate - median))
                    as ::core::ffi::c_long) as Coordinate;
            index += 1;
        }
        variance = (variance as ::core::ffi::c_long / coOccurencesCount as ::core::ffi::c_long)
            as Coordinate;
    }
    if variance == 0 as Coordinate {
        variance = 1 as Coordinate;
    }
    velvetLog(
        b"Paired-end library %i has length: %lli, sample standard deviation: %lli\n\0" as *const u8
            as *const ::core::ffi::c_char,
        libID as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
        median as ::core::ffi::c_longlong,
        sqrt(variance as ::core::ffi::c_double) as ::core::ffi::c_longlong,
    );
    setInsertLengths(
        graph,
        libID,
        median,
        sqrt(variance as ::core::ffi::c_double) as Coordinate,
    );
    estimated[libID as usize] = true_0 as boolean;
}

unsafe extern "C" fn estimateLibraryInsertLengths(
    mut coOccurences: *mut *mut IDnum,
    mut coOccurencesCounts: *mut IDnum,
) {
    let mut libID: Category = 0;
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        estimated[libID as usize] = false_0 as boolean;
        libID += 1;
    }
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        if *coOccurencesCounts.offset(libID as isize) > 0 as IDnum {
            estimateLibraryInsertLength(
                *coOccurences.offset(libID as isize),
                *coOccurencesCounts.offset(libID as isize),
                libID,
            );
        }
        libID += 1;
    }
}

unsafe extern "C" fn estimateMissingInsertLengths(
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
) {
    let mut coOccurences: [*mut IDnum; CATEGORIES as usize + 1] =
        [::core::ptr::null_mut::<IDnum>(); CATEGORIES as usize + 1];
    let mut coOccurencesCounts: [IDnum; CATEGORIES as usize + 1] = [0; CATEGORIES as usize + 1];
    let mut libID: Category = 0;
    velvetLog(
        b"Estimating library insert lengths...\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut interestingReads: *mut ::core::ffi::c_uchar = countCoOccurences(
        &raw mut coOccurencesCounts as *mut IDnum,
        readNodes,
        readNodeCounts,
        readPairs,
        cats,
    );
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        coOccurences[libID as usize] = callocOrExit3(
            coOccurencesCounts[libID as usize] as size_t,
            ::core::mem::size_of::<IDnum>() as size_t,
            b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut IDnum;
        libID += 1;
    }
    measureCoOccurences(
        &raw mut coOccurences as *mut *mut IDnum,
        interestingReads,
        readNodes,
        readNodeCounts,
        readPairs,
        cats,
    );
    estimateLibraryInsertLengths(
        &raw mut coOccurences as *mut *mut IDnum,
        &raw mut coOccurencesCounts as *mut IDnum,
    );
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        free(coOccurences[libID as usize] as *mut ::core::ffi::c_void);
        libID += 1;
    }
    free(interestingReads as *mut ::core::ffi::c_void);
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn createTwinConnection(
    mut nodeID: IDnum,
    mut node2ID: IDnum,
    mut connect: *mut Connection,
) {
    let mut newConnection: *mut Connection = allocateConnection();
    let mut nodeIndex: IDnum = nodeID + nodeCount(graph);
    (*newConnection).distance = (*connect).distance;
    (*newConnection).variance = (*connect).variance;
    (*newConnection).direct_count = (*connect).direct_count;
    (*newConnection).paired_count = (*connect).paired_count;
    (*newConnection).destination = getNodeInGraph(graph, node2ID);
    (*newConnection).twin = connect;
    (*connect).twin = newConnection;
    (*newConnection).left = ::core::ptr::null_mut::<Connection>();
    (*newConnection).right = *scaffold.offset(nodeIndex as isize);
    if !(*scaffold.offset(nodeIndex as isize)).is_null() {
        (**scaffold.offset(nodeIndex as isize)).left = newConnection;
    }
    let ref mut fresh21 = *scaffold.offset(nodeIndex as isize);
    *fresh21 = newConnection;
}

#[no_mangle]
pub unsafe extern "C" fn createNewConnection(
    mut nodeID: IDnum,
    mut node2ID: IDnum,
    mut direct_count: IDnum,
    mut paired_count: IDnum,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
) -> *mut Connection {
    let mut destination: *mut Node = getNodeInGraph(graph, node2ID);
    let mut nodeIndex: IDnum = nodeID + nodeCount(graph);
    let mut connect: *mut Connection = allocateConnection();
    (*connect).destination = destination;
    (*connect).direct_count = direct_count;
    (*connect).paired_count = paired_count;
    (*connect).distance = distance as ::core::ffi::c_double as ::core::ffi::c_float;
    (*connect).variance = variance as ::core::ffi::c_float;
    (*connect).left = ::core::ptr::null_mut::<Connection>();
    (*connect).right = *scaffold.offset(nodeIndex as isize);
    if !(*scaffold.offset(nodeIndex as isize)).is_null() {
        (**scaffold.offset(nodeIndex as isize)).left = connect;
    }
    let ref mut fresh19 = *scaffold.offset(nodeIndex as isize);
    *fresh19 = connect;
    if getUniqueness(destination) != 0 {
        createTwinConnection(node2ID, nodeID, connect);
    } else {
        (*connect).twin = ::core::ptr::null_mut::<Connection>();
    }
    return connect;
}

#[no_mangle]
pub unsafe extern "C" fn readjustConnection(
    mut connect: *mut Connection,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
    mut direct_count: IDnum,
    mut paired_count: IDnum,
) {
    (*connect).direct_count = ((*connect).direct_count as IDnum + direct_count as IDnum) as IDnum;
    (*connect).paired_count = ((*connect).paired_count as IDnum + paired_count as IDnum) as IDnum;
    (*connect).distance = ((variance * (*connect).distance as ::core::ffi::c_double
        + (distance as ::core::ffi::c_float * (*connect).variance) as ::core::ffi::c_double)
        / (variance + (*connect).variance as ::core::ffi::c_double))
        as ::core::ffi::c_float;
    (*connect).variance = (variance * (*connect).variance as ::core::ffi::c_double
        / (variance + (*connect).variance as ::core::ffi::c_double))
        as ::core::ffi::c_float;
    if !(*connect).twin.is_null() {
        (*(*connect).twin).distance = (*connect).distance;
        (*(*connect).twin).variance = (*connect).variance;
        (*(*connect).twin).direct_count = (*connect).direct_count;
        (*(*connect).twin).paired_count = (*connect).paired_count;
    }
}

unsafe extern "C" fn connectionSingleRotateWithLeft(mut K2: *mut Connection) -> *mut Connection {
    let mut K1: *mut Connection = ::core::ptr::null_mut::<Connection>();
    K1 = (*K2).left;
    (*K2).left = (*K1).right;
    (*K1).right = K2;
    return K1;
}

unsafe extern "C" fn connectionSingleRotateWithRight(mut K1: *mut Connection) -> *mut Connection {
    let mut K2: *mut Connection = ::core::ptr::null_mut::<Connection>();
    K2 = (*K1).right;
    (*K1).right = (*K2).left;
    (*K2).left = K1;
    return K2;
}

unsafe extern "C" fn splayConnection(mut T: *mut Connection, mut nodeID: IDnum) -> *mut Connection {
    let mut Header: Connection = Connection {
        destination: ::core::ptr::null_mut::<Node>(),
        right: ::core::ptr::null_mut::<Connection>(),
        left: ::core::ptr::null_mut::<Connection>(),
        twin: ::core::ptr::null_mut::<Connection>(),
        distance: 0.,
        variance: 0.,
        direct_count: 0,
        paired_count: 0,
        clean: 0,
    };
    let mut LeftTreeMax: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut RightTreeMin: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if T.is_null() {
        return ::core::ptr::null_mut::<Connection>();
    }
    Header.right = ::core::ptr::null_mut::<Connection>();
    Header.left = Header.right;
    RightTreeMin = &raw mut Header;
    LeftTreeMax = RightTreeMin;
    while nodeID != getNodeID((*T).destination) {
        if nodeID < getNodeID((*T).destination) {
            if (*T).left.is_null() {
                break;
            }
            if nodeID < getNodeID((*(*T).left).destination) {
                T = connectionSingleRotateWithLeft(T);
            }
            if (*T).left.is_null() {
                break;
            }
            (*RightTreeMin).left = T;
            RightTreeMin = T;
            T = (*T).left;
        } else {
            if (*T).right.is_null() {
                break;
            }
            if nodeID > getNodeID((*(*T).right).destination) {
                T = connectionSingleRotateWithRight(T);
            }
            if (*T).right.is_null() {
                break;
            }
            (*LeftTreeMax).right = T;
            LeftTreeMax = T;
            T = (*T).right;
        }
    }
    (*LeftTreeMax).right = (*T).left;
    (*RightTreeMin).left = (*T).right;
    (*T).left = Header.right;
    (*T).right = Header.left;
    return T;
}

unsafe extern "C" fn findOrCreateConnection(
    mut nodeID: IDnum,
    mut node2ID: IDnum,
) -> *mut Connection {
    let mut T: *mut *mut Connection = ::core::ptr::null_mut::<*mut Connection>();
    let mut newConnection: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut nodeIndex: IDnum = 0;
    nodeIndex = nodeID + nodeCount(graph);
    T = scaffold.offset(nodeIndex as isize);
    if (*T).is_null() {
        newConnection = allocateConnection();
        (*newConnection).left = ::core::ptr::null_mut::<Connection>();
        (*newConnection).right = ::core::ptr::null_mut::<Connection>();
        *T = newConnection;
    } else {
        let mut destID: IDnum = 0;
        *T = splayConnection(*T, node2ID);
        destID = getNodeID((**T).destination);
        if destID == node2ID {
            newConnection = *T;
        } else {
            newConnection = allocateConnection();
            if node2ID < destID {
                (*newConnection).left = (**T).left;
                (*newConnection).right = *T;
                (**T).left = ::core::ptr::null_mut::<Connection>();
            } else if node2ID > destID {
                (*newConnection).right = (**T).right;
                (*newConnection).left = *T;
                (**T).right = ::core::ptr::null_mut::<Connection>();
            }
            *T = newConnection;
        }
    }
    return newConnection;
}

unsafe extern "C" fn findConnection(mut nodeID: IDnum, mut node2ID: IDnum) -> *mut Connection {
    let mut T: *mut *mut Connection = ::core::ptr::null_mut::<*mut Connection>();
    let mut nodeIndex: IDnum = 0;
    nodeIndex = nodeID + nodeCount(graph);
    T = scaffold.offset(nodeIndex as isize);
    if (*T).is_null() {
        return ::core::ptr::null_mut::<Connection>();
    } else {
        let mut destID: IDnum = 0;
        *T = splayConnection(*T, node2ID);
        destID = getNodeID((**T).destination);
        if destID == node2ID {
            return *T;
        }
    }
    return ::core::ptr::null_mut::<Connection>();
}

#[no_mangle]
pub static mut connectionStackMemory: *mut RecycleBin =
    ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

#[cfg(feature = "openmp")]
unsafe extern "C" fn initConnectionStackMemory() {
    let mut n: ::core::ffi::c_int = omp_get_max_threads();
    crate::omp::critical(|| {
        if connectionStackMemory.is_null() {
            connectionStackMemory = newRecycleBinArray(
                n as ::core::ffi::c_uint,
                ::core::mem::size_of::<ConnectionStack>() as size_t,
                BLOCK_SIZE,
            );
        }
    });
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn allocateConnectionStack() -> *mut ConnectionStack {
    if connectionStackMemory.is_null() {
        connectionStackMemory = newRecycleBin(
            ::core::mem::size_of::<ConnectionStack>() as size_t,
            BLOCK_SIZE,
        );
    }
    return allocatePointer(connectionStackMemory) as *mut ConnectionStack;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn allocateConnectionStack() -> *mut ConnectionStack {
    return allocatePointer(getRecycleBinInArray(
        connectionStackMemory,
        omp_get_thread_num(),
    )) as *mut ConnectionStack;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn deallocateConnectionStack(mut stack: *mut ConnectionStack) {
    deallocatePointer(connectionStackMemory, stack as *mut ::core::ffi::c_void);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn deallocateConnectionStack(mut stack: *mut ConnectionStack) {
    deallocatePointer(
        getRecycleBinInArray(connectionStackMemory, omp_get_thread_num()),
        stack as *mut ::core::ffi::c_void,
    );
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn destroyConnectionStackMemory() {
    destroyRecycleBin(connectionStackMemory);
    connectionStackMemory = ::core::ptr::null_mut::<RecycleBin>();
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn destroyConnectionStackMemory() {
    destroyRecycleBinArray(connectionStackMemory);
    connectionStackMemory = ::core::ptr::null_mut::<RecycleBin>();
}

unsafe extern "C" fn pushConnectionStack(
    mut stack: *mut *mut ConnectionStack,
    mut connection: *mut Connection,
) {
    let mut newElement: *mut ConnectionStack = ::core::ptr::null_mut::<ConnectionStack>();
    newElement = allocateConnectionStack();
    (*newElement).connection = connection;
    (*newElement).next = *stack;
    *stack = newElement;
}

unsafe extern "C" fn popConnectionStack(mut stack: *mut *mut ConnectionStack) -> *mut Connection {
    let mut nextElement: *mut ConnectionStack = ::core::ptr::null_mut::<ConnectionStack>();
    let mut connection: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if (*stack).is_null() {
        return ::core::ptr::null_mut::<Connection>();
    }
    nextElement = (**stack).next;
    connection = (**stack).connection;
    deallocateConnectionStack(*stack);
    *stack = nextElement;
    return connection;
}

unsafe extern "C" fn splayToList(mut connection: *mut *mut Connection) {
    let mut stack: *mut ConnectionStack = ::core::ptr::null_mut::<ConnectionStack>();
    let mut current: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut list: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if (*connection).is_null() {
        return;
    }
    current = *connection;
    while !current.is_null() {
        let mut right: *mut Connection = ::core::ptr::null_mut::<Connection>();
        let mut left: *mut Connection = ::core::ptr::null_mut::<Connection>();
        right = (*current).right;
        if !right.is_null() {
            pushConnectionStack(&raw mut stack, right);
        }
        left = (*current).left;
        if !left.is_null() {
            pushConnectionStack(&raw mut stack, left);
        }
        if !list.is_null() {
            (*list).left = current;
        }
        (*current).right = list;
        list = current;
        current = popConnectionStack(&raw mut stack);
    }
    (*list).left = ::core::ptr::null_mut::<Connection>();
    *connection = list;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn setAllConnectionsClean() {
    let mut nodeID: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    nodeID = 2 as IDnum * nodes;
    while nodeID >= 0 as IDnum {
        let mut stack: *mut ConnectionStack = ::core::ptr::null_mut::<ConnectionStack>();
        let mut connect: *mut *mut Connection = ::core::ptr::null_mut::<*mut Connection>();
        let mut current: *mut Connection = ::core::ptr::null_mut::<Connection>();
        connect = scaffold.offset(nodeID as isize);
        if !(*connect).is_null() {
            current = *connect;
            while !current.is_null() {
                let mut right: *mut Connection = ::core::ptr::null_mut::<Connection>();
                let mut left: *mut Connection = ::core::ptr::null_mut::<Connection>();
                (*current).clean = true_0 as ::core::ffi::c_uchar;
                right = (*current).right;
                if !right.is_null() {
                    pushConnectionStack(&raw mut stack, right);
                }
                left = (*current).left;
                if !left.is_null() {
                    pushConnectionStack(&raw mut stack, left);
                }
                current = popConnectionStack(&raw mut stack);
            }
        }
        nodeID -= 1;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn setAllConnectionsClean() {
    let mut nodeID: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    crate::omp::for_each(
        2 as IDnum * nodes,
        (i64::from(2 as IDnum * nodes) - i64::from(0 as IDnum) + 1).max(0),
        -1,
        0 as u32,
        |nodeID| {
            let mut stack: *mut ConnectionStack = ::core::ptr::null_mut::<ConnectionStack>();
            let mut connect: *mut *mut Connection = ::core::ptr::null_mut::<*mut Connection>();
            let mut current: *mut Connection = ::core::ptr::null_mut::<Connection>();
            connect = scaffold.offset(nodeID as isize);
            if !(*connect).is_null() {
                current = *connect;
                while !current.is_null() {
                    let mut right: *mut Connection = ::core::ptr::null_mut::<Connection>();
                    let mut left: *mut Connection = ::core::ptr::null_mut::<Connection>();
                    (*current).clean = true_0 as ::core::ffi::c_uchar;
                    right = (*current).right;
                    if !right.is_null() {
                        pushConnectionStack(&raw mut stack, right);
                    }
                    left = (*current).left;
                    if !left.is_null() {
                        pushConnectionStack(&raw mut stack, left);
                    }
                    current = popConnectionStack(&raw mut stack);
                }
            }
        },
    );
}

unsafe extern "C" fn fillNewConnectionInTree(
    mut connect: *mut Connection,
    mut destination: *mut Node,
    mut direct_count: IDnum,
    mut paired_count: IDnum,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
) {
    (*connect).destination = destination;
    (*connect).direct_count = direct_count;
    (*connect).paired_count = paired_count;
    (*connect).distance = distance as ::core::ffi::c_double as ::core::ffi::c_float;
    (*connect).variance = variance as ::core::ffi::c_float;
}

unsafe extern "C" fn readjustConnectionInTree(
    mut connect: *mut Connection,
    mut direct_count: IDnum,
    mut paired_count: IDnum,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
) {
    (*connect).direct_count = ((*connect).direct_count as IDnum + direct_count as IDnum) as IDnum;
    (*connect).paired_count = ((*connect).paired_count as IDnum + paired_count as IDnum) as IDnum;
    (*connect).distance = ((variance * (*connect).distance as ::core::ffi::c_double
        + (distance as ::core::ffi::c_float * (*connect).variance) as ::core::ffi::c_double)
        / (variance + (*connect).variance as ::core::ffi::c_double))
        as ::core::ffi::c_float;
    (*connect).variance = (variance * (*connect).variance as ::core::ffi::c_double
        / (variance + (*connect).variance as ::core::ffi::c_double))
        as ::core::ffi::c_float;
    if !(*connect).twin.is_null() {
        (*(*connect).twin).direct_count = (*connect).direct_count;
        (*(*connect).twin).paired_count = (*connect).paired_count;
        (*(*connect).twin).distance = (*connect).distance;
        (*(*connect).twin).variance = (*connect).variance;
    }
}

unsafe extern "C" fn createTwinConnectionInTree(
    mut nodeID: IDnum,
    mut node2ID: IDnum,
    mut connect: *mut Connection,
) {
    let mut newConnection: *mut Connection = ::core::ptr::null_mut::<Connection>();
    newConnection = findOrCreateConnection(nodeID, node2ID);
    if (*newConnection).destination.is_null() {
        fillNewConnectionInTree(
            newConnection,
            getNodeInGraph(graph, node2ID),
            (*connect).direct_count,
            (*connect).paired_count,
            (*connect).distance as Coordinate,
            (*connect).variance as ::core::ffi::c_double,
        );
        (*newConnection).twin = connect;
        (*connect).twin = newConnection;
    } else {
        readjustConnectionInTree(
            newConnection,
            (*connect).direct_count,
            (*connect).paired_count,
            (*connect).distance as Coordinate,
            (*connect).variance as ::core::ffi::c_double,
        );
    };
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn createConnection(
    mut nodeID: IDnum,
    mut node2ID: IDnum,
    mut direct_count: IDnum,
    mut paired_count: IDnum,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
) {
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if getUniqueness(getNodeInGraph(graph, node2ID)) as ::core::ffi::c_int != 0 && node2ID < nodeID
    {
        return;
    }
    connect = findOrCreateConnection(nodeID, node2ID);
    if (*connect).destination.is_null() {
        let mut destination: *mut Node = getNodeInGraph(graph, node2ID);
        fillNewConnectionInTree(
            connect,
            destination,
            direct_count,
            paired_count,
            distance,
            variance,
        );
        if getUniqueness(destination) != 0 {
            createTwinConnectionInTree(node2ID, nodeID, connect);
        } else {
            (*connect).twin = ::core::ptr::null_mut::<Connection>();
        }
    } else {
        readjustConnectionInTree(connect, direct_count, paired_count, distance, variance);
    };
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn createConnection(
    mut nodeID: IDnum,
    mut node2ID: IDnum,
    mut direct_count: IDnum,
    mut paired_count: IDnum,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
) {
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    if getUniqueness(getNodeInGraph(graph, node2ID)) as ::core::ffi::c_int != 0 && node2ID < nodeID
    {
        return;
    }
    lockTwoNodes(nodeID, node2ID);
    connect = findOrCreateConnection(nodeID, node2ID);
    if (*connect).destination.is_null() {
        let mut destination: *mut Node = getNodeInGraph(graph, node2ID);
        fillNewConnectionInTree(
            connect,
            destination,
            direct_count,
            paired_count,
            distance,
            variance,
        );
        if getUniqueness(destination) != 0 {
            createTwinConnectionInTree(node2ID, nodeID, connect);
        } else {
            (*connect).twin = ::core::ptr::null_mut::<Connection>();
        }
    } else {
        readjustConnectionInTree(connect, direct_count, paired_count, distance, variance);
    }
    unLockTwoNodes(nodeID, node2ID);
}

unsafe extern "C" fn projectFromSingleRead(
    mut node: *mut Node,
    mut readOccurence: *mut ReadOccurence,
    mut position: Coordinate,
    mut offset: Coordinate,
    mut length: Coordinate,
) {
    let mut distance: Coordinate = 0 as Coordinate;
    let mut target: *mut Node = getNodeInGraph(graph, -(*readOccurence).nodeID);
    let mut variance: ::core::ffi::c_double = 1 as ::core::ffi::c_int as ::core::ffi::c_double;
    if target == getTwinNode(node) || target == node {
        return;
    }
    if position < 0 as Coordinate {
        variance +=
            (getNodeLength(node) * getNodeLength(node) / 16 as Coordinate) as ::core::ffi::c_double;
    } else {
        distance = (distance as ::core::ffi::c_long
            + (position - getNodeLength(node) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    }
    if (*readOccurence).position < 0 as IDnum {
        variance += (getNodeLength(target) * getNodeLength(target) / 16 as Coordinate)
            as ::core::ffi::c_double;
    } else {
        distance = (distance as ::core::ffi::c_long
            + (-(*readOccurence).position as Coordinate + getNodeLength(target) / 2 as Coordinate)
                as ::core::ffi::c_long) as Coordinate;
    }
    if (*readOccurence).offset < 0 as IDnum || offset < 0 as Coordinate {
        variance += (length * length / 16 as Coordinate) as ::core::ffi::c_double;
    } else {
        distance = (distance as ::core::ffi::c_long
            + ((*readOccurence).offset as Coordinate - offset) as ::core::ffi::c_long)
            as Coordinate;
    }
    if offset > 0 as Coordinate && (*readOccurence).offset > 0 as IDnum {
        if offset < (*readOccurence).offset as Coordinate {
            if !((distance
                - getNodeLength(node) / 2 as Coordinate
                - getNodeLength(target) / 2 as Coordinate)
                < -(10 as ::core::ffi::c_int) as Coordinate)
            {
                if distance
                    < getNodeLength(node) / 2 as Coordinate
                        + getNodeLength(target) / 2 as Coordinate
                {
                    createConnection(
                        getNodeID(node),
                        getNodeID(target),
                        1 as IDnum,
                        0 as IDnum,
                        getNodeLength(node) / 2 as Coordinate
                            + getNodeLength(target) / 2 as Coordinate,
                        variance,
                    );
                } else {
                    createConnection(
                        getNodeID(node),
                        getNodeID(target),
                        1 as IDnum,
                        0 as IDnum,
                        distance,
                        variance,
                    );
                }
            }
        } else if offset > (*readOccurence).offset as Coordinate {
            if !((-distance
                - getNodeLength(node) / 2 as Coordinate
                - getNodeLength(target) / 2 as Coordinate)
                < -(10 as ::core::ffi::c_int) as Coordinate)
            {
                if -distance
                    < getNodeLength(node) / 2 as Coordinate
                        + getNodeLength(target) / 2 as Coordinate
                {
                    createConnection(
                        -getNodeID(node),
                        -getNodeID(target),
                        1 as IDnum,
                        0 as IDnum,
                        getNodeLength(node) / 2 as Coordinate
                            + getNodeLength(target) / 2 as Coordinate,
                        variance,
                    );
                } else {
                    createConnection(
                        -getNodeID(node),
                        -getNodeID(target),
                        1 as IDnum,
                        0 as IDnum,
                        -distance,
                        variance,
                    );
                }
            }
        }
    } else if offset > 0 as Coordinate && position > 0 as Coordinate {
        if distance - offset > -getNodeLength(node) / 2 as Coordinate
            && distance - offset + length > getNodeLength(node) / 2 as Coordinate
        {
            createConnection(
                getNodeID(node),
                getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
        } else if distance - offset < -getNodeLength(node) / 2 as Coordinate
            && distance - offset + length < getNodeLength(node) / 2 as Coordinate
        {
            createConnection(
                -getNodeID(node),
                -getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
        } else {
            createConnection(
                getNodeID(node),
                getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
            createConnection(
                -getNodeID(node),
                -getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
        }
    } else if (*readOccurence).offset > 0 as IDnum && (*readOccurence).position > 0 as IDnum {
        if -distance - (*readOccurence).offset as Coordinate
            > -getNodeLength(target) / 2 as Coordinate
            && -distance - (*readOccurence).offset as Coordinate + length
                > getNodeLength(target) / 2 as Coordinate
        {
            createConnection(
                -getNodeID(node),
                -getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
        }
        if (-distance - (*readOccurence).offset as Coordinate)
            < -getNodeLength(target) / 2 as Coordinate
            && -distance - (*readOccurence).offset as Coordinate + length
                < getNodeLength(target) / 2 as Coordinate
        {
            createConnection(
                getNodeID(node),
                getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
        } else {
            createConnection(
                getNodeID(node),
                getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
            createConnection(
                -getNodeID(node),
                -getNodeID(target),
                1 as IDnum,
                0 as IDnum,
                getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
                variance,
            );
        }
    } else {
        createConnection(
            getNodeID(node),
            getNodeID(target),
            1 as IDnum,
            0 as IDnum,
            getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
            variance,
        );
        createConnection(
            -getNodeID(node),
            -getNodeID(target),
            1 as IDnum,
            0 as IDnum,
            getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate,
            variance,
        );
    };
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn projectFromReadPair(
    mut node: *mut Node,
    mut readOccurence: *mut ReadOccurence,
    mut position: Coordinate,
    mut offset: Coordinate,
    mut insertLength: Coordinate,
    mut insertVariance: ::core::ffi::c_double,
    mut doMatePairs: boolean,
) {
    let mut distance: Coordinate = insertLength;
    let mut variance: Coordinate = insertVariance as Coordinate;
    let mut target: *mut Node = getNodeInGraph(graph, (*readOccurence).nodeID);
    let mut nodeID: IDnum = 0;
    let mut node2ID: IDnum = 0;
    if target == getTwinNode(node) || target == node {
        return;
    }
    nodeID = getNodeID(node);
    node2ID = getNodeID(target);
    if getUniqueness(target) as ::core::ffi::c_int != 0 && node2ID < nodeID {
        return;
    }
    if doMatePairs != 0 {
        let mut reverseConnect: *mut Connection = ::core::ptr::null_mut::<Connection>();
        reverseConnect = findConnection(-nodeID, -node2ID);
        if !reverseConnect.is_null()
            && (*reverseConnect).clean as ::core::ffi::c_int != 0
            && (*reverseConnect).paired_count + (*reverseConnect).direct_count
                >= UNRELIABLE_CONNECTION_CUTOFF
        {
            return;
        }
    }
    if position < 0 as Coordinate {
        variance = (variance as ::core::ffi::c_long
            + (getNodeLength(node) * getNodeLength(node) / 16 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    } else {
        distance = (distance as ::core::ffi::c_long
            + (position - offset - getNodeLength(node) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    }
    if (*readOccurence).position < 0 as IDnum {
        variance = (variance as ::core::ffi::c_long
            + (getNodeLength(target) * getNodeLength(target) / 16 as Coordinate)
                as ::core::ffi::c_long) as Coordinate;
    } else {
        distance = (distance as ::core::ffi::c_long
            + (((*readOccurence).position - (*readOccurence).offset) as Coordinate
                - getNodeLength(target) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    }
    if ((distance - getNodeLength(node) / 2 as Coordinate - getNodeLength(target) / 2 as Coordinate)
        as ::core::ffi::c_double)
        < -(6 as ::core::ffi::c_int) as ::core::ffi::c_double * sqrt(insertVariance)
    {
        return;
    } else if distance
        < getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate
    {
        distance = getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate;
    }
    createConnection(
        nodeID,
        node2ID,
        0 as IDnum,
        1 as IDnum,
        distance,
        variance as ::core::ffi::c_double,
    );
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn projectFromReadPair(
    mut node: *mut Node,
    mut readOccurence: *mut ReadOccurence,
    mut position: Coordinate,
    mut offset: Coordinate,
    mut insertLength: Coordinate,
    mut insertVariance: ::core::ffi::c_double,
    mut doMatePairs: boolean,
) {
    let mut distance: Coordinate = insertLength;
    let mut variance: Coordinate = insertVariance as Coordinate;
    let mut target: *mut Node = getNodeInGraph(graph, (*readOccurence).nodeID);
    let mut nodeID: IDnum = 0;
    let mut node2ID: IDnum = 0;
    if target == getTwinNode(node) || target == node {
        return;
    }
    nodeID = getNodeID(node);
    node2ID = getNodeID(target);
    if getUniqueness(target) as ::core::ffi::c_int != 0 && node2ID < nodeID {
        return;
    }
    if doMatePairs != 0 {
        let mut reverseConnect: *mut Connection = ::core::ptr::null_mut::<Connection>();
        lockTwoNodes(nodeID, node2ID);
        reverseConnect = findConnection(-nodeID, -node2ID);
        unLockTwoNodes(nodeID, node2ID);
        if !reverseConnect.is_null()
            && (*reverseConnect).clean as ::core::ffi::c_int != 0
            && (*reverseConnect).paired_count + (*reverseConnect).direct_count
                >= UNRELIABLE_CONNECTION_CUTOFF
        {
            return;
        }
    }
    if position < 0 as Coordinate {
        variance = (variance as ::core::ffi::c_long
            + (getNodeLength(node) * getNodeLength(node) / 16 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    } else {
        distance = (distance as ::core::ffi::c_long
            + (position - offset - getNodeLength(node) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    }
    if (*readOccurence).position < 0 as IDnum {
        variance = (variance as ::core::ffi::c_long
            + (getNodeLength(target) * getNodeLength(target) / 16 as Coordinate)
                as ::core::ffi::c_long) as Coordinate;
    } else {
        distance = (distance as ::core::ffi::c_long
            + (((*readOccurence).position - (*readOccurence).offset) as Coordinate
                - getNodeLength(target) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
    }
    if ((distance - getNodeLength(node) / 2 as Coordinate - getNodeLength(target) / 2 as Coordinate)
        as ::core::ffi::c_double)
        < -(6 as ::core::ffi::c_int) as ::core::ffi::c_double * sqrt(insertVariance)
    {
        return;
    } else if distance
        < getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate
    {
        distance = getNodeLength(node) / 2 as Coordinate + getNodeLength(target) / 2 as Coordinate;
    }
    createConnection(
        nodeID,
        node2ID,
        0 as IDnum,
        1 as IDnum,
        distance,
        variance as ::core::ffi::c_double,
    );
}

unsafe extern "C" fn projectFromShortRead(
    mut node: *mut Node,
    mut shortMarker: *mut ShortReadMarker,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut lengths: *mut ShortLength,
    mut shadows: *mut boolean,
    mut doMatePairs: boolean,
    mut thisCat: Category,
) {
    let mut index: IDnum = 0;
    let mut readIndex: IDnum = getShortReadMarkerID(shortMarker);
    let mut readArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readPairIndex: IDnum = 0;
    let mut cat: Category = 0;
    let mut position: Coordinate = getShortReadMarkerPosition(shortMarker);
    let mut offset: Coordinate = getShortReadMarkerOffset(shortMarker) as Coordinate;
    let mut length: Coordinate =
        *lengths.offset((getShortReadMarkerID(shortMarker) - 1 as IDnum) as isize) as Coordinate;
    let mut insertLength: Coordinate = 0;
    let mut insertVariance: ::core::ffi::c_double = 0.;
    if doMatePairs == 0 && *readNodeCounts.offset(readIndex as isize) > 1 as IDnum {
        readArray = *readNodes.offset(readIndex as isize);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < *readNodeCounts.offset(readIndex as isize) {
            projectFromSingleRead(
                node,
                readArray.offset(index as isize) as *mut ReadOccurence,
                position,
                offset,
                length,
            );
            index += 1;
        }
    }
    if readPairs.is_null() {
        return;
    }
    readPairIndex = *readPairs.offset((readIndex - 1 as IDnum) as isize) + 1 as IDnum;
    if readPairIndex == 0 as IDnum {
        return;
    }
    cat = *cats.offset((readIndex - 1 as IDnum) as isize);
    insertLength = getInsertLength(graph, cat);
    insertVariance = getInsertLength_var(graph, cat);
    cat = (cat as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category;
    if *shadows.offset(cat as isize) as ::core::ffi::c_int != 0
        && cat as ::core::ffi::c_int > PEBBLE_ROUND_NUM
    {
        return;
    }
    if *shadows.offset(cat as isize) == 0 && doMatePairs == 0 {
        readArray = *readNodes.offset(readPairIndex as isize);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < *readNodeCounts.offset(readPairIndex as isize) {
            projectFromReadPair(
                node,
                readArray.offset(index as isize) as *mut ReadOccurence,
                position,
                offset,
                insertLength,
                insertVariance,
                false_0 as boolean,
            );
            index += 1;
        }
    } else if *shadows.offset(cat as isize) as ::core::ffi::c_int != 0
        && doMatePairs as ::core::ffi::c_int != 0
        && cat as ::core::ffi::c_int == thisCat as ::core::ffi::c_int
    {
        readArray = *readNodes.offset(readPairIndex as isize);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < *readNodeCounts.offset(readPairIndex as isize) {
            projectFromReadPair(
                node,
                readArray.offset(index as isize) as *mut ReadOccurence,
                position,
                offset,
                insertLength,
                insertVariance,
                true_0 as boolean,
            );
            index += 1;
        }
    }
}

unsafe extern "C" fn projectFromLongRead(
    mut node: *mut Node,
    mut marker: PassageMarkerI,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut lengths: *mut ShortLength,
) {
    let mut index: IDnum = 0;
    let mut readIndex: IDnum = getPassageMarkerSequenceID(marker);
    let mut readArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut readPairIndex: IDnum = 0;
    let mut cat: Category = 0;
    let mut position: Coordinate = getStartOffset(marker);
    let mut offset: Coordinate = getPassageMarkerStart(marker);
    let mut length: Coordinate =
        *lengths.offset((getPassageMarkerSequenceID(marker) - 1 as IDnum) as isize) as Coordinate;
    let mut insertLength: Coordinate = 0;
    let mut insertVariance: ::core::ffi::c_double = 0.;
    if *readNodeCounts.offset(readIndex as isize) > 1 as IDnum && position > 0 as Coordinate {
        readArray = *readNodes.offset(readIndex as isize);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < *readNodeCounts.offset(readIndex as isize) {
            projectFromSingleRead(
                node,
                readArray.offset(index as isize) as *mut ReadOccurence,
                position,
                offset,
                length,
            );
            index += 1;
        }
    }
    if readPairs.is_null() {
        return;
    }
    readPairIndex = *readPairs.offset((readIndex - 1 as IDnum) as isize) + 1 as IDnum;
    if readPairIndex == 0 as IDnum {
        return;
    }
    cat = *cats.offset((readIndex - 1 as IDnum) as isize);
    insertLength = getInsertLength(graph, cat);
    insertVariance = getInsertLength_var(graph, cat);
    readArray = *readNodes.offset(readPairIndex as isize);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < *readNodeCounts.offset(readPairIndex as isize) {
        projectFromReadPair(
            node,
            readArray.offset(index as isize) as *mut ReadOccurence,
            position,
            offset,
            insertLength,
            insertVariance,
            false_0 as boolean,
        );
        index += 1;
    }
}

unsafe extern "C" fn projectFromNode(
    mut nodeID: IDnum,
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
    mut dubious: *mut boolean,
    mut lengths: *mut ShortLength,
    mut shadows: *mut boolean,
    mut doMatePairs: boolean,
    mut thisCat: Category,
) {
    let mut index: IDnum = 0;
    let mut nodeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: PassageMarkerI = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeReadCount: IDnum = 0;
    node = getNodeInGraph(graph, nodeID);
    if node.is_null() || getUniqueness(node) == 0 {
        return;
    }
    nodeArray = getNodeReads(node, graph);
    nodeReadCount = getNodeReadCount(node, graph);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < nodeReadCount {
        shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
        if !(*dubious.offset((getShortReadMarkerID(shortMarker) - 1 as IDnum) as isize) != 0) {
            projectFromShortRead(
                node,
                shortMarker,
                readPairs,
                cats,
                readNodes,
                readNodeCounts,
                lengths,
                shadows,
                doMatePairs,
                thisCat,
            );
        }
        index += 1;
    }
    if doMatePairs == 0 {
        marker = getMarker(node);
        while marker != NULL_IDX as PassageMarkerI {
            if getPassageMarkerSequenceID(marker) > 0 as IDnum {
                projectFromLongRead(
                    node,
                    marker,
                    readPairs,
                    cats,
                    readNodes,
                    readNodeCounts,
                    lengths,
                );
            }
            marker = getNextInNode(marker);
        }
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn computeNodeToNodeMappings(
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
    mut dubious: *mut boolean,
    mut shadows: *mut boolean,
    mut lengths: *mut ShortLength,
) -> *mut *mut Connection {
    let mut nodeID: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    let mut start: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut end: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut diff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut cat: Category = 0;
    let mut hasShadow: boolean = 0;
    scaffold = callocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Connection>() as size_t,
        b"Connection *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Connection;
    velvetLog(
        b"Computing direct node to node mappings\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    gettimeofday(&raw mut start, NULL_0);
    nodeID = -nodes;
    while nodeID <= nodes {
        if nodeID % 10000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Scaffolding node %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                nodeID as ::core::ffi::c_long,
            );
        }
        projectFromNode(
            nodeID,
            readNodes,
            readNodeCounts,
            readPairs,
            cats,
            dubious,
            lengths,
            shadows,
            false_0 as boolean,
            0 as Category,
        );
        nodeID += 1;
    }
    hasShadow = false_0 as boolean;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        if *shadows.offset(cat as isize) != 0 {
            hasShadow = true_0 as boolean;
            break;
        } else {
            cat += 1;
        }
    }
    if hasShadow != 0 {
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            setAllConnectionsClean();
            if !(*shadows.offset(cat as isize) == 0) {
                velvetLog(
                    b"Scaffolding MP library %i\n\0" as *const u8 as *const ::core::ffi::c_char,
                    cat as ::core::ffi::c_int,
                );
                nodeID = -nodes;
                while nodeID <= nodes {
                    projectFromNode(
                        nodeID,
                        readNodes,
                        readNodeCounts,
                        readPairs,
                        cats,
                        dubious,
                        lengths,
                        shadows,
                        true_0 as boolean,
                        cat,
                    );
                    nodeID += 1;
                }
            }
            cat += 1;
        }
    }
    nodeID = 2 as IDnum * nodes;
    while nodeID >= 0 as IDnum {
        splayToList(scaffold.offset(nodeID as isize));
        nodeID -= 1;
    }
    destroyConnectionStackMemory();
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Nodes Scaffolded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    PEBBLE_ROUND_NUM += 1;
    return scaffold;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn computeNodeToNodeMappings(
    mut readNodes: *mut *mut ReadOccurence,
    mut readNodeCounts: *mut IDnum,
    mut readPairs: *mut IDnum,
    mut cats: *mut Category,
    mut dubious: *mut boolean,
    mut shadows: *mut boolean,
    mut lengths: *mut ShortLength,
) -> *mut *mut Connection {
    let mut nodeID: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    let mut start: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut end: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut diff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut cat: Category = 0;
    let mut hasShadow: boolean = 0;
    scaffold = callocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Connection>() as size_t,
        b"Connection *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Connection;
    velvetLog(
        b"Computing direct node to node mappings\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    gettimeofday(&raw mut start, NULL_0);
    createNodeLocks(graph);
    let mut threads: ::core::ffi::c_int = omp_get_max_threads();
    if threads > 32 as ::core::ffi::c_int {
        threads = 32 as ::core::ffi::c_int;
    }
    crate::omp::for_each(
        -nodes,
        (i64::from(nodes) - i64::from(-nodes) + 1).max(0),
        1,
        threads as u32,
        |nodeID| {
            if nodeID % 10000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Scaffolding node %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                    nodeID as ::core::ffi::c_long,
                );
            }
            projectFromNode(
                nodeID,
                readNodes,
                readNodeCounts,
                readPairs,
                cats,
                dubious,
                lengths,
                shadows,
                false_0 as boolean,
                0 as Category,
            );
        },
    );
    initConnectionStackMemory();
    hasShadow = false_0 as boolean;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        if *shadows.offset(cat as isize) != 0 {
            hasShadow = true_0 as boolean;
            break;
        } else {
            cat += 1;
        }
    }
    if hasShadow != 0 {
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            setAllConnectionsClean();
            if !(*shadows.offset(cat as isize) == 0) {
                velvetLog(
                    b"Scaffolding MP library %i\n\0" as *const u8 as *const ::core::ffi::c_char,
                    cat as ::core::ffi::c_int,
                );
                crate::omp::for_each(
                    -nodes,
                    (i64::from(nodes) - i64::from(-nodes) + 1).max(0),
                    1,
                    0 as u32,
                    |nodeID| {
                        projectFromNode(
                            nodeID,
                            readNodes,
                            readNodeCounts,
                            readPairs,
                            cats,
                            dubious,
                            lengths,
                            shadows,
                            true_0 as boolean,
                            cat,
                        );
                    },
                );
            }
            cat += 1;
        }
    }
    crate::omp::for_each(
        2 as IDnum * nodes,
        (i64::from(2 as IDnum * nodes) - i64::from(0 as IDnum) + 1).max(0),
        -1,
        0 as u32,
        |nodeID| {
            splayToList(scaffold.offset(nodeID as isize));
        },
    );
    destroyConnectionStackMemory();
    free(nodeLocks as *mut ::core::ffi::c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Nodes Scaffolded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    PEBBLE_ROUND_NUM += 1;
    return scaffold;
}

unsafe extern "C" fn countShortReads(
    mut graph_0: *mut Graph,
    mut reads: *mut ReadSet,
) -> *mut *mut IDnum {
    let mut counts: *mut *mut IDnum = callocOrExit3(
        (CATEGORIES as usize + 1) as size_t,
        ::core::mem::size_of::<*mut IDnum>() as size_t,
        b"IDnum *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut IDnum;
    let mut cat: Category = 0;
    let mut nodeIndex: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph_0);
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut readCount: IDnum = 0;
    let mut readIndex: IDnum = 0;
    let mut readID: IDnum = 0;
    cat = 0 as Category;
    while cat as ::core::ffi::c_int <= CATEGORIES {
        if getInsertLength(graph_0, cat) > 0 as Coordinate {
            let ref mut fresh6 = *counts.offset(cat as isize);
            *fresh6 = callocOrExit3(
                (2 as IDnum * nodeCount(graph_0) + 1 as IDnum) as size_t,
                ::core::mem::size_of::<IDnum>() as size_t,
                b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut IDnum;
        }
        cat += 1;
    }
    nodeIndex = 0 as ::core::ffi::c_int as IDnum;
    while nodeIndex < 2 as IDnum * nodes + 1 as IDnum {
        node = getNodeInGraph(graph_0, nodeIndex - nodes);
        if !(node.is_null() || getUniqueness(node) == 0) {
            array = getNodeReads(node, graph_0);
            readCount = getNodeReadCount(node, graph_0);
            readIndex = 0 as ::core::ffi::c_int as IDnum;
            while readIndex < readCount {
                marker = getShortReadMarkerAtIndex(array, readIndex);
                readID = getShortReadMarkerID(marker);
                cat = *(*reads).categories.offset((readID - 1 as IDnum) as isize);
                if cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                    && !(*counts
                        .offset((cat as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as isize))
                    .is_null()
                {
                    let ref mut fresh7 = *(*counts
                        .offset((cat as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as isize))
                    .offset(nodeIndex as isize);
                    *fresh7 += 1;
                }
                readIndex += 1;
            }
        }
        nodeIndex += 1;
    }
    return counts;
}

unsafe extern "C" fn removeUnreliableConnections(
    mut reads: *mut ReadSet,
    mut shadows: *mut boolean,
) {
    let mut maxNodeIndex: IDnum = nodeCount(graph) * 2 as IDnum + 1 as IDnum;
    let mut index: IDnum = 0;
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut next: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut cat: Category = 0;
    let mut counts: *mut *mut IDnum = countShortReads(graph, reads);
    let mut nodes: IDnum = nodeCount(graph);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < maxNodeIndex {
        connect = *scaffold.offset(index as isize);
        while !connect.is_null() {
            next = (*connect).right;
            if testConnection(index - nodes, connect, counts, shadows) == 0 {
                destroyConnection(connect, index - nodes);
            }
            connect = next;
        }
        index += 1;
    }
    cat = 0 as Category;
    while cat as ::core::ffi::c_int <= CATEGORIES {
        if !(*counts.offset(cat as isize)).is_null() {
            free(*counts.offset(cat as isize) as *mut ::core::ffi::c_void);
        }
        cat += 1;
    }
    free(counts as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn printConnections(mut reads: *mut ReadSet, mut shadows: *mut boolean) {
    let mut maxNodeIndex: IDnum = nodeCount(graph) * 2 as IDnum + 1 as IDnum;
    let mut index: IDnum = 0;
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut next: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counts: *mut *mut IDnum = countShortReads(graph, reads);
    let mut nodes: IDnum = nodeCount(graph);
    let mut cat: Category = 0;
    puts(
        b"CONNECT IDA IDB dcount pcount dist lengthA lengthB var countA countB coordA coordB real exp distance test\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < maxNodeIndex {
        node = getNodeInGraph(graph, index - nodeCount(graph));
        connect = *scaffold.offset(index as isize);
        while !connect.is_null() {
            next = getNextConnection(connect);
            printf(
                b"CONNECT %ld %ld %ld %ld %lld %lld %lld %f %ld %ld\0" as *const u8
                    as *const ::core::ffi::c_char,
                index as ::core::ffi::c_long - nodeCount(graph) as ::core::ffi::c_long,
                getNodeID((*connect).destination) as ::core::ffi::c_long,
                (*connect).direct_count as ::core::ffi::c_long,
                (*connect).paired_count as ::core::ffi::c_long,
                getConnectionDistance(connect) as ::core::ffi::c_longlong,
                getNodeLength(node) as ::core::ffi::c_longlong,
                getNodeLength((*connect).destination) as ::core::ffi::c_longlong,
                (*connect).variance as ::core::ffi::c_double,
                getNodeReadCount(node, graph) as ::core::ffi::c_long,
                getNodeReadCount((*connect).destination, graph) as ::core::ffi::c_long,
            );
            if markerCount(node) == 1 as IDnum && markerCount((*connect).destination) == 1 as IDnum
            {
                printf(
                    b" %lld %lld %lld\0" as *const u8 as *const ::core::ffi::c_char,
                    getPassageMarkerFinish(getMarker(node)) as ::core::ffi::c_longlong,
                    getPassageMarkerFinish(getMarker((*connect).destination))
                        as ::core::ffi::c_longlong,
                    (getPassageMarkerFinish(getMarker(node))
                        - getPassageMarkerFinish(getMarker((*connect).destination)))
                        as ::core::ffi::c_longlong,
                );
            } else {
                printf(b" ? ? ?\0" as *const u8 as *const ::core::ffi::c_char);
            }
            printf(
                b" %ld\0" as *const u8 as *const ::core::ffi::c_char,
                expectedNumberOfConnections(
                    index - nodeCount(graph),
                    connect,
                    counts,
                    0 as Category,
                ) as ::core::ffi::c_long,
            );
            printf(
                b" %lld\0" as *const u8 as *const ::core::ffi::c_char,
                (getConnectionDistance(connect)
                    - (getNodeLength(node) + getNodeLength((*connect).destination))
                        / 2 as Coordinate) as ::core::ffi::c_longlong,
            );
            if testConnection(index - nodes, connect, counts, shadows) != 0 {
                puts(b" OK\0" as *const u8 as *const ::core::ffi::c_char);
            } else {
                puts(b" NG\0" as *const u8 as *const ::core::ffi::c_char);
            }
            connect = next;
        }
        index += 1;
    }
    cat = 0 as Category;
    while cat as ::core::ffi::c_int <= CATEGORIES {
        if !(*counts.offset(cat as isize)).is_null() {
            free(*counts.offset(cat as isize) as *mut ::core::ffi::c_void);
        }
        cat += 1;
    }
    free(counts as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn buildScaffold(
    mut argGraph: *mut Graph,
    mut reads: *mut ReadSet,
    mut dubious: *mut boolean,
    mut shadows: *mut boolean,
) {
    let mut readPairs: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut cats: *mut Category = ::core::ptr::null_mut::<Category>();
    let mut readNodeCounts: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut readNodes: *mut *mut ReadOccurence = ::core::ptr::null_mut::<*mut ReadOccurence>();
    let mut readNodesArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut lengths: *mut ShortLength = getSequenceLengths(reads, getWordLength(argGraph));
    let mut totalCount: Coordinate = 0 as Coordinate;
    graph = argGraph;
    readPairs = (*reads).mateReads;
    cats = (*reads).categories;
    readNodeCounts = computeReadToNodeCounts(&raw mut totalCount);
    readNodes =
        computeReadToNodeMappings(readNodeCounts, reads, totalCount, &raw mut readNodesArray);
    estimateMissingInsertLengths(readNodes, readNodeCounts, readPairs, cats);
    scaffold = computeNodeToNodeMappings(
        readNodes,
        readNodeCounts,
        readPairs,
        cats,
        dubious,
        shadows,
        lengths,
    );
    removeUnreliableConnections(reads, shadows);
    free(readNodesArray as *mut ::core::ffi::c_void);
    free(readNodes as *mut ::core::ffi::c_void);
    free(readNodeCounts as *mut ::core::ffi::c_void);
    free(lengths as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn printScaffold(
    mut argGraph: *mut Graph,
    mut reads: *mut ReadSet,
    mut dubious: *mut boolean,
    mut shadows: *mut boolean,
) {
    let mut readPairs: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut cats: *mut Category = ::core::ptr::null_mut::<Category>();
    let mut readNodeCounts: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut readNodes: *mut *mut ReadOccurence = ::core::ptr::null_mut::<*mut ReadOccurence>();
    let mut readNodesArray: *mut ReadOccurence = ::core::ptr::null_mut::<ReadOccurence>();
    let mut lengths: *mut ShortLength = getSequenceLengths(reads, getWordLength(argGraph));
    let mut totalCount: Coordinate = 0 as Coordinate;
    graph = argGraph;
    readPairs = (*reads).mateReads;
    cats = (*reads).categories;
    readNodeCounts = computeReadToNodeCounts(&raw mut totalCount);
    readNodes =
        computeReadToNodeMappings(readNodeCounts, reads, totalCount, &raw mut readNodesArray);
    estimateMissingInsertLengths(readNodes, readNodeCounts, readPairs, cats);
    scaffold = computeNodeToNodeMappings(
        readNodes,
        readNodeCounts,
        readPairs,
        cats,
        dubious,
        shadows,
        lengths,
    );
    printConnections(reads, shadows);
    free(readNodesArray as *mut ::core::ffi::c_void);
    free(readNodes as *mut ::core::ffi::c_void);
    free(readNodeCounts as *mut ::core::ffi::c_void);
    free(lengths as *mut ::core::ffi::c_void);
    cleanScaffoldMemory();
}

#[no_mangle]
pub unsafe extern "C" fn setUnreliableConnectionCutoff(mut val: ::core::ffi::c_int) {
    UNRELIABLE_CONNECTION_CUTOFF = val as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn cleanScaffoldMemory() {
    let mut libID: Category = 0;
    libID = 0 as Category;
    while (libID as ::core::ffi::c_int) < CATEGORIES + 1 as ::core::ffi::c_int {
        if estimated[libID as usize] != 0 {
            setInsertLengths(
                graph,
                libID,
                -(1 as ::core::ffi::c_int) as Coordinate,
                -(1 as ::core::ffi::c_int) as Coordinate,
            );
        }
        libID += 1;
    }
    destroyRecycleBin(connectionMemory);
    free(scaffold as *mut ::core::ffi::c_void);
    connectionMemory = ::core::ptr::null_mut::<RecycleBin>();
}

#[no_mangle]
pub unsafe extern "C" fn setPairedExpFraction(mut x: ::core::ffi::c_double) {
    paired_exp_fraction = x;
}

pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;
