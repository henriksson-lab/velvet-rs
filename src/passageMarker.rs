// Rust translation of Velvet src/passageMarker.c. See LICENSE.txt and CREDITS.txt.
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
    fn abort() -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn newAllocArray(elementSize: size_t, name: *mut ::core::ffi::c_char) -> *mut AllocArray;
    fn destroyAllocArray(array: *mut AllocArray);
    fn allocArrayAllocate(array: *mut AllocArray) -> ArrayIdx;
    fn allocArrayFree(array: *mut AllocArray, idx: ArrayIdx);
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn insertPassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn setMarker(node: *mut Node, marker: PassageMarkerI);
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
    fn mallocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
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

pub type __uint16_t = u16;

pub type __int32_t = i32;

pub type __uint32_t = u32;

pub type __int64_t = i64;

pub type __uint64_t = u64;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

pub type int8_t = __int8_t;

pub type int32_t = __int32_t;

pub type int64_t = __int64_t;

pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;

pub type _IO_lock_t = ();

pub type FILE = _IO_FILE;

pub type uint32_t = __uint32_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ArrayIdx;

pub type Codon = ::core::ffi::c_uchar;

pub type TightString = tString_st;

pub type Node = node_st;

pub type Graph = graph_st;

pub type PassageMarkerI = ArrayIdx;

pub type PassageMarkerList = passageList_st;

pub type AllocArrayFreeElement = AllocArrayFreeElement_st;

pub type AllocArray = AllocArray_st;

pub type RecycleBin = recycleBin_st;

pub type PassageMarker = passage_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct passage_st {
    pub node: *mut node_st,
    pub nextInNode: PassageMarkerI,
    pub previousInNode: PassageMarkerI,
    pub twinMarker: PassageMarkerI,
    pub nextInSequence: PassageMarkerI,
    pub start: IDnum,
    pub finishOffset: IDnum,
    pub sequenceID: IDnum,
    pub status: boolean,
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

pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

static mut markerMemory: *mut AllocArray = ::core::ptr::null::<AllocArray>() as *mut AllocArray;

#[inline]
unsafe extern "C" fn PM_FI2P(mut idx: ArrayIdx) -> *mut PassageMarker {
    let i: ArrayIdx = idx.wrapping_sub(1 as ArrayIdx);
    let blockIdx: ArrayIdx = (i as size_t).wrapping_div((*markerMemory).maxElements) as ArrayIdx;
    let elementIdx: ArrayIdx = (i as size_t).wrapping_rem((*markerMemory).maxElements) as ArrayIdx;
    return (*(*markerMemory).blocks.offset(blockIdx as isize) as *mut PassageMarker)
        .offset(elementIdx as isize) as *mut PassageMarker;
}

#[inline]
unsafe extern "C" fn PM_I2P(mut idx: ArrayIdx) -> *mut PassageMarker {
    if idx != NULL_IDX as ArrayIdx {
        return PM_FI2P(idx);
    }
    return ::core::ptr::null_mut::<PassageMarker>();
}

static mut listMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static mut LISTBLOCKSIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn allocatePassageMarker() -> PassageMarkerI {
    if markerMemory.is_null() {
        markerMemory = newAllocArray(
            ::core::mem::size_of::<PassageMarker>() as size_t,
            b"PassageMarker\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return allocArrayAllocate(markerMemory) as PassageMarkerI;
}

unsafe extern "C" fn deallocatePassageMarker(mut marker: PassageMarkerI) {
    allocArrayFree(markerMemory, marker as ArrayIdx);
}

#[no_mangle]
pub unsafe extern "C" fn allocatePassageMarkerList() -> *mut PassageMarkerList {
    if listMemory.is_null() {
        listMemory = newRecycleBin(
            ::core::mem::size_of::<PassageMarkerList>() as size_t,
            LISTBLOCKSIZE,
        );
    }
    return allocatePointer(listMemory) as *mut PassageMarkerList;
}

#[no_mangle]
pub unsafe extern "C" fn deallocatePassageMarkerList(mut marker: *mut PassageMarkerList) {
    deallocatePointer(listMemory, marker as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn setNextInSequence(mut previous: PassageMarkerI, mut next: PassageMarkerI) {
    if previous == NULL_IDX as PassageMarkerI {
        return;
    }
    (*PM_FI2P(previous as ArrayIdx)).nextInSequence = next;
}

#[no_mangle]
pub unsafe extern "C" fn extractPassageMarker(mut marker: PassageMarkerI) {
    let mut twin: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    if (*markerVal).node.is_null() {
        return;
    }
    if (*markerVal).previousInNode == marker {
        setMarker((*markerVal).node as *mut Node, (*markerVal).nextInNode);
    } else {
        setNextInNode((*markerVal).previousInNode, (*markerVal).nextInNode);
    }
    (*markerVal).previousInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).node = ::core::ptr::null_mut::<node_st>();
    twin = PM_FI2P((*markerVal).twinMarker as ArrayIdx);
    (*twin).nextInNode = NULL_IDX as PassageMarkerI;
    (*twin).previousInNode = NULL_IDX as PassageMarkerI;
    (*twin).node = ::core::ptr::null_mut::<node_st>();
}

#[no_mangle]
pub unsafe extern "C" fn destroyPassageMarker(mut marker: PassageMarkerI) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twin: PassageMarkerI = 0;
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    twin = (*markerVal).twinMarker;
    extractPassageMarker(marker);
    if (*markerVal).nextInSequence != NULL_IDX as PassageMarkerI
        && (*PM_FI2P((*PM_FI2P((*markerVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence
            == twin
    {
        (*PM_FI2P((*PM_FI2P((*markerVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence = NULL_IDX as PassageMarkerI;
    }
    twinVal = PM_FI2P(twin as ArrayIdx);
    if (*twinVal).nextInSequence != NULL_IDX as PassageMarkerI
        && (*PM_FI2P((*PM_FI2P((*twinVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence
            == marker
    {
        (*PM_FI2P((*PM_FI2P((*twinVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence = NULL_IDX as PassageMarkerI;
    }
    deallocatePassageMarker(twin);
    deallocatePassageMarker(marker);
}

#[no_mangle]
pub unsafe extern "C" fn destroyAllPassageMarkers() {
    if !markerMemory.is_null() {
        destroyAllocArray(markerMemory);
    }
    if !listMemory.is_null() {
        destroyRecycleBin(listMemory);
    }
}

#[no_mangle]
pub unsafe extern "C" fn setPreviousInSequence(
    mut previous: PassageMarkerI,
    mut next: PassageMarkerI,
) {
    if next == NULL_IDX as PassageMarkerI {
        return;
    } else if previous == NULL_IDX as PassageMarkerI {
        (*PM_FI2P((*PM_FI2P(next as ArrayIdx)).twinMarker as ArrayIdx)).nextInSequence =
            NULL_IDX as PassageMarkerI;
    } else {
        (*PM_FI2P((*PM_FI2P(next as ArrayIdx)).twinMarker as ArrayIdx)).nextInSequence =
            (*PM_FI2P(previous as ArrayIdx)).twinMarker;
    };
}

#[no_mangle]
pub unsafe extern "C" fn disconnectNextPassageMarker(
    mut marker: PassageMarkerI,
    mut graph: *mut Graph,
) {
    let mut middle: PassageMarkerI = getNextInSequence(marker);
    let mut next: PassageMarkerI = getNextInSequence(middle);
    setPreviousInSequence(marker, next);
    concatenatePassageMarkers(marker, middle);
    setNextInSequence(middle, NULL_IDX as PassageMarkerI);
    setPreviousInSequence(NULL_IDX as PassageMarkerI, middle);
}

#[no_mangle]
pub unsafe extern "C" fn deleteNextPassageMarker(
    mut marker: PassageMarkerI,
    mut graph: *mut Graph,
) {
    let mut middle: PassageMarkerI = getNextInSequence(marker);
    let mut next: PassageMarkerI = getNextInSequence(middle);
    setPreviousInSequence(marker, next);
    setNextInSequence(marker, next);
    setNextInSequence(middle, NULL_IDX as PassageMarkerI);
    setPreviousInSequence(NULL_IDX as PassageMarkerI, middle);
}

#[no_mangle]
pub unsafe extern "C" fn getNextInNode(mut marker: PassageMarkerI) -> PassageMarkerI {
    if marker == NULL_IDX as PassageMarkerI {
        return NULL_IDX as PassageMarkerI;
    }
    return (*PM_FI2P(marker as ArrayIdx)).nextInNode;
}

#[no_mangle]
pub unsafe extern "C" fn setNextInNode(mut marker: PassageMarkerI, mut next: PassageMarkerI) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if next == marker || next == getTwinMarker(marker) {
        abort();
    }
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    if next == NULL_IDX as PassageMarkerI {
        (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
        (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).nextInNode = NULL_IDX as PassageMarkerI;
    } else {
        let mut nextVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
        if (*markerVal).twinMarker == NULL_IDX as PassageMarkerI {
            velvetLog(
                b"Dead marker in node %li %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                getNodeID(getNode(marker)) as ::core::ffi::c_long,
                getPassageMarkerSequenceID(marker) as ::core::ffi::c_long,
            );
            abort();
        }
        nextVal = PM_FI2P(next as ArrayIdx);
        (*markerVal).nextInNode = next;
        (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).nextInNode = (*nextVal).twinMarker;
        (*nextVal).previousInNode = marker;
        (*PM_FI2P((*nextVal).twinMarker as ArrayIdx)).previousInNode = (*markerVal).twinMarker;
    };
}

#[no_mangle]
pub unsafe extern "C" fn setTopOfTheNode(mut marker: PassageMarkerI) {
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    (*PM_FI2P(marker as ArrayIdx)).previousInNode = marker;
}

#[no_mangle]
pub unsafe extern "C" fn getNextInSequence(mut marker: PassageMarkerI) -> PassageMarkerI {
    if marker != NULL_IDX as PassageMarkerI {
        let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
        markerVal = PM_FI2P(marker as ArrayIdx);
        if (*markerVal).nextInSequence == NULL_IDX as PassageMarkerI {
            return NULL_IDX as PassageMarkerI;
        }
        return (*markerVal).nextInSequence;
    }
    return NULL_IDX as PassageMarkerI;
}

#[no_mangle]
pub unsafe extern "C" fn getPreviousInSequence(mut marker: PassageMarkerI) -> PassageMarkerI {
    let mut twinVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return NULL_IDX as PassageMarkerI;
    }
    twinVal = PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx);
    if (*twinVal).nextInSequence == NULL_IDX as PassageMarkerI {
        return NULL_IDX as PassageMarkerI;
    }
    return (*PM_FI2P((*twinVal).nextInSequence as ArrayIdx)).twinMarker;
}

#[no_mangle]
pub unsafe extern "C" fn connectPassageMarkers(
    mut previous: PassageMarkerI,
    mut next: PassageMarkerI,
    mut graph: *mut Graph,
) {
    if previous != NULL_IDX as PassageMarkerI {
        setNextInSequence(previous, next);
    }
    if next != NULL_IDX as PassageMarkerI {
        setPreviousInSequence(previous, next);
    }
}

#[no_mangle]
pub unsafe extern "C" fn readPassageMarker(mut marker: PassageMarkerI) -> *mut ::core::ffi::c_char {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut s: *mut ::core::ffi::c_char = mallocOrExit3(
        100 as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    if marker == NULL_IDX as PassageMarkerI {
        return s;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    sprintf(
        s,
        b"MARKER %ld (%lld -> %lld):\0" as *const u8 as *const ::core::ffi::c_char,
        (*markerVal).sequenceID as ::core::ffi::c_long,
        (*markerVal).start as ::core::ffi::c_longlong,
        getPassageMarkerFinish(marker) as ::core::ffi::c_longlong,
    );
    if getPreviousInSequence(marker) == NULL_IDX as PassageMarkerI {
        sprintf(
            s,
            b"%s START -> %ld\0" as *const u8 as *const ::core::ffi::c_char,
            s,
            getNodeID(getNode(marker)) as ::core::ffi::c_long,
        );
    } else {
        sprintf(
            s,
            b"%s %ld -> %ld\0" as *const u8 as *const ::core::ffi::c_char,
            s,
            getNodeID(getNode(getPreviousInSequence(marker))) as ::core::ffi::c_long,
            getNodeID(getNode(marker)) as ::core::ffi::c_long,
        );
    }
    if getNextInSequence(marker) == NULL_IDX as PassageMarkerI {
        sprintf(
            s,
            b"%s -> FINISH\0" as *const u8 as *const ::core::ffi::c_char,
            s,
        );
    } else {
        sprintf(
            s,
            b"%s -> %ld \0" as *const u8 as *const ::core::ffi::c_char,
            s,
            getNodeID(getNode(getNextInSequence(marker))) as ::core::ffi::c_long,
        );
    }
    return s;
}

#[no_mangle]
pub unsafe extern "C" fn addPassageMarker(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut node: *mut Node,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = allocatePassageMarker();
    let mut twinMarker: PassageMarkerI = allocatePassageMarker();
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinVal = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = sequenceID;
    (*markerVal).start = start as IDnum;
    (*markerVal).node = node as *mut node_st;
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).finishOffset = 0 as ::core::ffi::c_int as IDnum;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).status = false_0 as boolean;
    (*twinVal).sequenceID = -sequenceID;
    (*twinVal).start = (start + getNodeLength(node)) as IDnum;
    (*twinVal).node = getTwinNode(node) as *mut node_st;
    (*twinVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinVal).finishOffset = 0 as ::core::ffi::c_int as IDnum;
    (*twinVal).twinMarker = marker;
    (*twinVal).status = false_0 as boolean;
    setNextInNode(marker, getMarker(node));
    setMarker(node, marker);
    return marker;
}

#[no_mangle]
pub unsafe extern "C" fn copyPassageMarkerList(
    mut list: *mut PassageMarkerList,
) -> *mut PassageMarkerList {
    let mut copy: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut result: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut pointer: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    if list.is_null() {
        return ::core::ptr::null_mut::<PassageMarkerList>();
    }
    pointer = list;
    while !pointer.is_null() {
        copy = allocatePassageMarkerList();
        (*copy).marker = (*pointer).marker;
        (*copy).next = result;
        result = copy;
        pointer = (*pointer).next;
    }
    return result;
}

#[no_mangle]
pub unsafe extern "C" fn incrementFinishOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    let fresh7 = &raw mut (*PM_FI2P(marker as ArrayIdx)).finishOffset;
    fresh7.write_unaligned(
        (fresh7.read_unaligned() as ::core::ffi::c_long + offset as ::core::ffi::c_long) as IDnum,
    );
}

#[no_mangle]
pub unsafe extern "C" fn incrementStartOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    let fresh6 =
        &raw mut (*PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx)).finishOffset;
    fresh6.write_unaligned(
        (fresh6.read_unaligned() as ::core::ffi::c_long + offset as ::core::ffi::c_long) as IDnum,
    );
}

#[no_mangle]
pub unsafe extern "C" fn getFinishOffset(mut marker: PassageMarkerI) -> Coordinate {
    return (*PM_FI2P(marker as ArrayIdx)).finishOffset as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn setFinishOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    (*PM_FI2P(marker as ArrayIdx)).finishOffset = offset as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn getStartOffset(mut marker: PassageMarkerI) -> Coordinate {
    return (*PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx)).finishOffset
        as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn setStartOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    (*PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx)).finishOffset =
        offset as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn transposePassageMarker(mut marker: PassageMarkerI, mut node: *mut Node) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P((*markerVal).twinMarker as ArrayIdx);
    insertPassageMarker(marker, node);
    (*markerVal).node = node as *mut node_st;
    insertPassageMarker((*markerVal).twinMarker, getTwinNode(node));
    (*twinMarkerVal).node = getTwinNode(node) as *mut node_st;
}

#[no_mangle]
pub unsafe extern "C" fn getTwinMarker(mut marker: PassageMarkerI) -> PassageMarkerI {
    return (*PM_FI2P(marker as ArrayIdx)).twinMarker;
}

#[no_mangle]
pub unsafe extern "C" fn getPassageMarkerSequenceID(mut marker: PassageMarkerI) -> IDnum {
    return (*PM_FI2P(marker as ArrayIdx)).sequenceID;
}

#[no_mangle]
pub unsafe extern "C" fn getAbsolutePassMarkerSeqID(mut marker: PassageMarkerI) -> IDnum {
    let mut ID: IDnum = (*PM_FI2P(marker as ArrayIdx)).sequenceID;
    if ID > 0 as IDnum {
        return ID;
    } else {
        return -ID;
    };
}

#[no_mangle]
pub unsafe extern "C" fn getNode(mut marker: PassageMarkerI) -> *mut Node {
    if marker == NULL_IDX as PassageMarkerI {
        return ::core::ptr::null_mut::<Node>();
    }
    return (*PM_FI2P(marker as ArrayIdx)).node as *mut Node;
}

#[no_mangle]
pub unsafe extern "C" fn concatenatePassageMarkers(
    mut marker: PassageMarkerI,
    mut next: PassageMarkerI,
) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut nextVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI || next == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    nextVal = PM_FI2P(next as ArrayIdx);
    (*markerVal).finishOffset = (*nextVal).finishOffset;
    (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).start =
        (*PM_FI2P((*nextVal).twinMarker as ArrayIdx)).start;
    (*markerVal).nextInSequence = (*nextVal).nextInSequence;
}

#[no_mangle]
pub unsafe extern "C" fn getPassageMarkerStatus(mut marker: PassageMarkerI) -> boolean {
    return (*PM_FI2P(marker as ArrayIdx)).status;
}

#[no_mangle]
pub unsafe extern "C" fn setPassageMarkerStatus(mut marker: PassageMarkerI, mut status: boolean) {
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    (*markerVal).status = status;
    (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).status = status;
}

#[no_mangle]
pub unsafe extern "C" fn isDestinationToMarker(
    mut marker: PassageMarkerI,
    mut node: *mut Node,
) -> boolean {
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    if (*markerVal).nextInSequence == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    return ((*PM_FI2P((*markerVal).nextInSequence as ArrayIdx)).node == node) as ::core::ffi::c_int
        as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn isTerminal(mut marker: PassageMarkerI) -> boolean {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    return ((*markerVal).nextInSequence == NULL_IDX as PassageMarkerI) as ::core::ffi::c_int
        as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn isInitial(mut marker: PassageMarkerI) -> boolean {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    if (*markerVal).twinMarker == NULL_IDX as PassageMarkerI {
        velvetLog(
            b"Unpaired marker seq %ld start %lld node %ld\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (*markerVal).sequenceID as ::core::ffi::c_long,
            (*markerVal).start as ::core::ffi::c_longlong,
            getNodeID((*markerVal).node as *mut Node) as ::core::ffi::c_long,
        );
        velvetLog(b"SNAFU\n\0" as *const u8 as *const ::core::ffi::c_char);
        abort();
    }
    return ((*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).nextInSequence
        == NULL_IDX as PassageMarkerI) as ::core::ffi::c_int as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn getPassageMarkerStart(mut marker: PassageMarkerI) -> Coordinate {
    return (*PM_FI2P(marker as ArrayIdx)).start as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn setPassageMarkerStart(mut marker: PassageMarkerI, mut start: Coordinate) {
    (*PM_FI2P(marker as ArrayIdx)).start = start as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn getPassageMarkerFinish(mut marker: PassageMarkerI) -> Coordinate {
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    twinMarkerVal = PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx);
    if (*twinMarkerVal).start == -(10 as IDnum) {
        return -(10 as ::core::ffi::c_int) as Coordinate;
    }
    return (*twinMarkerVal).start as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn setPassageMarkerFinish(
    mut marker: PassageMarkerI,
    mut finish: Coordinate,
) {
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    twinMarkerVal = PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx);
    if finish == -(10 as ::core::ffi::c_int) as Coordinate {
        (*twinMarkerVal).start = -(10 as ::core::ffi::c_int) as IDnum;
    }
    (*twinMarkerVal).start = finish as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn getPassageMarkerLength(mut marker: PassageMarkerI) -> Coordinate {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P((*markerVal).twinMarker as ArrayIdx);
    if (*markerVal).start == -(10 as IDnum) || (*twinMarkerVal).start == -(10 as IDnum) {
        return 0 as Coordinate;
    } else if (*markerVal).sequenceID > 0 as IDnum {
        return ((*twinMarkerVal).start - (*markerVal).start) as Coordinate;
    } else {
        return ((*markerVal).start - (*twinMarkerVal).start) as Coordinate;
    };
}

#[no_mangle]
pub unsafe extern "C" fn passageMarkerDirection(mut marker: PassageMarkerI) -> ::core::ffi::c_int {
    if (*PM_FI2P(marker as ArrayIdx)).sequenceID > 0 as IDnum {
        return 1 as ::core::ffi::c_int;
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}

#[no_mangle]
pub unsafe extern "C" fn addUncertainPassageMarker(
    mut sequenceID: IDnum,
    mut node: *mut Node,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = allocatePassageMarker();
    let mut twinMarker: PassageMarkerI = allocatePassageMarker();
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    let mut twinMarkerVal: *mut PassageMarker = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = sequenceID;
    (*markerVal).start = -(10 as ::core::ffi::c_int) as IDnum;
    (*markerVal).node = node as *mut node_st;
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).finishOffset = 0 as ::core::ffi::c_int as IDnum;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).status = false_0 as boolean;
    (*twinMarkerVal).sequenceID = -sequenceID;
    (*twinMarkerVal).start = -(10 as ::core::ffi::c_int) as IDnum;
    if node.is_null() {
        (*twinMarkerVal).node = ::core::ptr::null_mut::<node_st>();
    } else {
        (*twinMarkerVal).node = getTwinNode(node) as *mut node_st;
    }
    (*twinMarkerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).finishOffset = 0 as ::core::ffi::c_int as IDnum;
    (*twinMarkerVal).twinMarker = marker;
    (*twinMarkerVal).status = false_0 as boolean;
    if !node.is_null() {
        setNextInNode(marker, getMarker(node));
        setMarker(node, marker);
    }
    return marker;
}

#[no_mangle]
pub unsafe extern "C" fn newPassageMarkerList(
    mut marker: PassageMarkerI,
    mut next: *mut PassageMarkerList,
) -> *mut PassageMarkerList {
    let mut list: *mut PassageMarkerList = allocatePassageMarkerList();
    (*list).marker = marker;
    (*list).next = next;
    return list;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn newPassageMarker(
    mut seqID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut startOffset: Coordinate,
    mut finishOffset: Coordinate,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = 0;
    let mut twinMarker: PassageMarkerI = 0;
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    marker = allocatePassageMarker();
    twinMarker = allocatePassageMarker();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = seqID;
    (*markerVal).node = ::core::ptr::null_mut::<node_st>();
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).status = false_0 as boolean;
    (*twinMarkerVal).sequenceID = -seqID;
    (*twinMarkerVal).node = ::core::ptr::null_mut::<node_st>();
    (*twinMarkerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).twinMarker = marker;
    (*twinMarkerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).status = false_0 as boolean;
    setPassageMarkerStart(marker, start);
    setPassageMarkerFinish(marker, finish);
    setStartOffset(marker, startOffset);
    setFinishOffset(marker, finishOffset);
    if getPassageMarkerLength(marker) < 0 as Coordinate {
        velvetLog(
            b"Negative marker %ld %lld %lld %lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            getPassageMarkerSequenceID(marker) as ::core::ffi::c_long,
            getPassageMarkerStart(marker) as ::core::ffi::c_longlong,
            getPassageMarkerFinish(marker) as ::core::ffi::c_longlong,
            getPassageMarkerLength(marker) as ::core::ffi::c_longlong,
        );
        abort();
    }
    return marker;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn newPassageMarker(
    mut seqID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut startOffset: Coordinate,
    mut finishOffset: Coordinate,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = 0;
    let mut twinMarker: PassageMarkerI = 0;
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    crate::omp::critical(|| {
        marker = allocatePassageMarker();
        twinMarker = allocatePassageMarker();
    });
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = seqID;
    (*markerVal).node = ::core::ptr::null_mut::<node_st>();
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).status = false_0 as boolean;
    (*twinMarkerVal).sequenceID = -seqID;
    (*twinMarkerVal).node = ::core::ptr::null_mut::<node_st>();
    (*twinMarkerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).twinMarker = marker;
    (*twinMarkerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).status = false_0 as boolean;
    setPassageMarkerStart(marker, start);
    setPassageMarkerFinish(marker, finish);
    setStartOffset(marker, startOffset);
    setFinishOffset(marker, finishOffset);
    if getPassageMarkerLength(marker) < 0 as Coordinate {
        velvetLog(
            b"Negative marker %ld %lld %lld %lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            getPassageMarkerSequenceID(marker) as ::core::ffi::c_long,
            getPassageMarkerStart(marker) as ::core::ffi::c_longlong,
            getPassageMarkerFinish(marker) as ::core::ffi::c_longlong,
            getPassageMarkerLength(marker) as ::core::ffi::c_longlong,
        );
        abort();
    }
    return marker;
}

#[no_mangle]
pub unsafe extern "C" fn exportMarker(
    mut outfile: *mut FILE,
    mut marker: PassageMarkerI,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
) {
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    let mut current: PassageMarkerI = 0;
    if (*markerVal).sequenceID > 0 as IDnum {
        if isInitial(marker) == 0 {
            return;
        }
        current = marker;
    } else {
        if isTerminal(marker) == 0 {
            return;
        }
        current = (*markerVal).twinMarker;
    }
    velvetFprintf(
        outfile,
        b"SEQ\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*PM_FI2P(current as ArrayIdx)).sequenceID as ::core::ffi::c_long,
    );
    while current != NULL_IDX as PassageMarkerI {
        velvetFprintf(
            outfile,
            b"%ld\t%lld\t%lld\t%lld\t%lld\0" as *const u8 as *const ::core::ffi::c_char,
            getNodeID((*PM_FI2P(current as ArrayIdx)).node as *mut Node) as ::core::ffi::c_long,
            getStartOffset(current) as ::core::ffi::c_longlong,
            getPassageMarkerStart(current) as ::core::ffi::c_longlong,
            getPassageMarkerFinish(current) as ::core::ffi::c_longlong,
            getFinishOffset(current) as ::core::ffi::c_longlong,
        );
        velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        current = (*PM_FI2P(current as ArrayIdx)).nextInSequence;
    }
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::allocArray_h::AllocArray_st;

pub use crate::src::allocArray::AllocArrayFreeElement_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphStats::passageList_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;
