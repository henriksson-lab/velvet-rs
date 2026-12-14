// Rust translation of Velvet src/concatenatedPreGraph.c. See LICENSE.txt and CREDITS.txt.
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
    fn destroyPreNode_pg(preNode: IDnum, preGraph: *mut PreGraph);
    fn getPreNodeInPreGraph_pg(preGraph: *mut PreGraph, preNodeID: IDnum) -> *mut PreNode;
    fn getPreArc_pg(preNodeID: IDnum, preGraph: *mut PreGraph) -> PreArcI;
    fn hasSinglePreArc_pg(preNodeID: IDnum, graph: *mut PreGraph) -> boolean;
    fn simplePreArcCount_pg(preNodeID: IDnum, preGraph: *mut PreGraph) -> ::core::ffi::c_char;
    fn getPreNodeLength_pg(preNodeID: IDnum, preGraph: *mut PreGraph) -> Coordinate;
    fn setPreNodeDescriptor_pg(
        descr: *mut Descriptor,
        length: Coordinate,
        preNodeID: IDnum,
        preGraph: *mut PreGraph,
    );
    fn appendDescriptors_pg(
        start: *mut *mut Descriptor,
        writeOffset: *mut ::core::ffi::c_int,
        preNodeID: IDnum,
        preGraph: *mut PreGraph,
        initial: boolean,
    );
    fn referenceMarkersAreActivated_pg(preGraph: *mut PreGraph) -> boolean;
    fn concatenateReferenceMarkers_pg(
        preNodeAID: IDnum,
        preNodeBID: IDnum,
        preGraph: *mut PreGraph,
        totalOffset: Coordinate,
    );
    fn hasPreMarkers(nodeID: IDnum, preGraph: *mut PreGraph) -> boolean;
    fn createAnalogousPreArc_pg(
        originID: IDnum,
        destinationID: IDnum,
        refPreArc: PreArcI,
        preGraph: *mut PreGraph,
    );
    fn getMultiplicity_pg(preArc: PreArcI) -> IDnum;
    fn getDestination_pg(preArc: PreArcI, nodeID: IDnum) -> IDnum;
    fn getOtherEnd_pg(preArc: PreArcI, preNodeID: IDnum) -> IDnum;
    fn getNextPreArc_pg(preArc: PreArcI, originPreNodeID: IDnum) -> PreArcI;
    fn isLoop_pg(preArc: PreArcI) -> boolean;
    fn preNodeCount_pg(preGraph: *mut PreGraph) -> IDnum;
    fn renumberPreNodes_pg(preGraph: *mut PreGraph);
    fn getWordLength_pg(preGraph: *mut PreGraph) -> ::core::ffi::c_int;
    fn callocOrExit3(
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
pub type __int8_t = i8;
pub type __uint8_t = u8;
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
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::Descriptor;
pub use crate::src::globals::IDnum;
pub type PreArcI = ArrayIdx;
pub type PreNode = preNode_st;
pub type PreGraph = preGraph_st;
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
pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn concatenatePreNodes(
    mut preNodeAID: IDnum,
    mut oldPreArc: PreArcI,
    mut preGraph: *mut PreGraph,
) {
    let mut preNodeBID: IDnum = preNodeAID;
    let mut currentPreNodeID: IDnum = 0;
    let mut nextPreNodeID: IDnum = 0;
    let mut preArc: PreArcI = oldPreArc;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut arrayLength: Coordinate = 0;
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut ptr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writeOffset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut wordLength: ::core::ffi::c_int = getWordLength_pg(preGraph);
    let mut totalOffset: Coordinate = 0 as Coordinate;
    while hasSinglePreArc_pg(preNodeBID, preGraph) as ::core::ffi::c_int != 0
        && hasSinglePreArc_pg(getOtherEnd_pg(preArc, preNodeBID), preGraph) as ::core::ffi::c_int
            != 0
        && isLoop_pg(preArc) == 0
        && getDestination_pg(preArc, preNodeBID) != preNodeAID
    {
        totalLength = (totalLength as ::core::ffi::c_long
            + getPreNodeLength_pg(preNodeBID, preGraph) as ::core::ffi::c_long)
            as Coordinate;
        preNodeBID = getDestination_pg(preArc, preNodeBID);
        preArc = getPreArc_pg(preNodeBID, preGraph);
    }
    totalLength = (totalLength as ::core::ffi::c_long
        + getPreNodeLength_pg(preNodeBID, preGraph) as ::core::ffi::c_long)
        as Coordinate;
    totalLength = (totalLength as ::core::ffi::c_long
        + (wordLength - 1 as ::core::ffi::c_int) as ::core::ffi::c_long)
        as Coordinate;
    if referenceMarkersAreActivated_pg(preGraph) != 0 {
        currentPreNodeID = preNodeAID;
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        while currentPreNodeID != preNodeBID {
            concatenateReferenceMarkers_pg(preNodeAID, currentPreNodeID, preGraph, totalOffset);
            preArc = getPreArc_pg(currentPreNodeID, preGraph);
            totalOffset = (totalOffset as ::core::ffi::c_long
                + getPreNodeLength_pg(currentPreNodeID, preGraph) as ::core::ffi::c_long)
                as Coordinate;
            currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        }
        concatenateReferenceMarkers_pg(preNodeAID, currentPreNodeID, preGraph, totalOffset);
    }
    arrayLength = totalLength / 4 as Coordinate;
    if totalLength % 4 as Coordinate != 0 {
        arrayLength += 1;
    }
    descr = callocOrExit3(
        arrayLength as size_t,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    ptr = descr;
    if preNodeAID > 0 as IDnum {
        currentPreNodeID = preNodeAID;
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            true_0 as boolean,
        );
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        while currentPreNodeID != preNodeBID {
            appendDescriptors_pg(
                &raw mut ptr,
                &raw mut writeOffset,
                currentPreNodeID,
                preGraph,
                false_0 as boolean,
            );
            preArc = getPreArc_pg(currentPreNodeID, preGraph);
            currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        }
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            false_0 as boolean,
        );
    } else {
        currentPreNodeID = -preNodeBID;
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            true_0 as boolean,
        );
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        while currentPreNodeID != -preNodeAID {
            appendDescriptors_pg(
                &raw mut ptr,
                &raw mut writeOffset,
                currentPreNodeID,
                preGraph,
                false_0 as boolean,
            );
            preArc = getPreArc_pg(currentPreNodeID, preGraph);
            currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        }
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            false_0 as boolean,
        );
    }
    if writeOffset != 0 as ::core::ffi::c_int {
        loop {
            let fresh6 = writeOffset;
            writeOffset = writeOffset + 1;
            if !(fresh6 != 4 as ::core::ffi::c_int) {
                break;
            }
            *ptr = (*ptr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        }
    }
    setPreNodeDescriptor_pg(
        descr,
        totalLength - wordLength as Coordinate + 1 as Coordinate,
        preNodeAID,
        preGraph,
    );
    preArc = getPreArc_pg(preNodeBID, preGraph);
    while preArc != NULL_IDX as PreArcI {
        if getDestination_pg(preArc, preNodeBID) != -preNodeBID {
            createAnalogousPreArc_pg(
                preNodeAID,
                getDestination_pg(preArc, preNodeBID),
                preArc,
                preGraph,
            );
        } else {
            createAnalogousPreArc_pg(preNodeAID, -preNodeAID, preArc, preGraph);
        }
        preArc = getNextPreArc_pg(preArc, preNodeBID);
    }
    currentPreNodeID = -preNodeBID;
    while currentPreNodeID != -preNodeAID {
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        nextPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        destroyPreNode_pg(currentPreNodeID, preGraph);
        currentPreNodeID = nextPreNodeID;
    }
}
#[no_mangle]
pub unsafe extern "C" fn concatenatePreGraph_pg(mut preGraph: *mut PreGraph) {
    let mut preNodeIndex: IDnum = 0;
    let mut preArc: PreArcI = 0;
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    velvetLog(b"Concatenation...\n\0" as *const u8 as *const ::core::ffi::c_char);
    preNodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while preNodeIndex < preNodeCount_pg(preGraph) {
        preNode = getPreNodeInPreGraph_pg(preGraph, preNodeIndex);
        if !preNode.is_null() {
            preArc = getPreArc_pg(preNodeIndex, preGraph);
            while hasSinglePreArc_pg(preNodeIndex, preGraph) as ::core::ffi::c_int != 0
                && hasSinglePreArc_pg(getOtherEnd_pg(preArc, preNodeIndex), preGraph)
                    as ::core::ffi::c_int
                    != 0
            {
                if isLoop_pg(preArc) != 0 {
                    break;
                }
                concatenatePreNodes(preNodeIndex, preArc, preGraph);
                preArc = getPreArc_pg(preNodeIndex, preGraph);
            }
            preArc = getPreArc_pg(-preNodeIndex, preGraph);
            while hasSinglePreArc_pg(-preNodeIndex, preGraph) as ::core::ffi::c_int != 0
                && hasSinglePreArc_pg(getOtherEnd_pg(preArc, -preNodeIndex), preGraph)
                    as ::core::ffi::c_int
                    != 0
            {
                if isLoop_pg(preArc) != 0 {
                    break;
                }
                concatenatePreNodes(-preNodeIndex, preArc, preGraph);
                preArc = getPreArc_pg(-preNodeIndex, preGraph);
            }
        }
        preNodeIndex += 1;
    }
    renumberPreNodes_pg(preGraph);
    velvetLog(b"Concatenation over!\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn isEligibleTip(
    mut index: IDnum,
    mut preGraph: *mut PreGraph,
    mut cutoffLength: Coordinate,
) -> boolean {
    let mut currentIndex: IDnum = -index;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut activeArc: PreArcI = NULL_IDX as PreArcI;
    let mut arc: PreArcI = 0;
    let mut mult: IDnum = 0 as IDnum;
    if getPreArc_pg(index, preGraph) != NULL_IDX as PreArcI {
        return false_0 as boolean;
    }
    while currentIndex != 0 as IDnum
        && (simplePreArcCount_pg(-currentIndex, preGraph) as ::core::ffi::c_int)
            < 2 as ::core::ffi::c_int
        && (simplePreArcCount_pg(currentIndex, preGraph) as ::core::ffi::c_int)
            < 2 as ::core::ffi::c_int
        && (referenceMarkersAreActivated_pg(preGraph) == 0
            || hasPreMarkers(currentIndex, preGraph) == 0)
    {
        totalLength = (totalLength as ::core::ffi::c_long
            + getPreNodeLength_pg(currentIndex, preGraph) as ::core::ffi::c_long)
            as Coordinate;
        activeArc = getPreArc_pg(currentIndex, preGraph);
        currentIndex = getDestination_pg(activeArc, currentIndex);
    }
    if totalLength >= cutoffLength {
        return false_0 as boolean;
    }
    if currentIndex == 0 as IDnum {
        return true_0 as boolean;
    }
    if (simplePreArcCount_pg(-currentIndex, preGraph) as ::core::ffi::c_int)
        < 2 as ::core::ffi::c_int
    {
        return false_0 as boolean;
    }
    if getMultiplicity_pg(activeArc) == 1 as IDnum {
        return true_0 as boolean;
    }
    arc = getPreArc_pg(-currentIndex, preGraph);
    while arc != NULL_IDX as PreArcI {
        if getMultiplicity_pg(arc) > mult {
            mult = getMultiplicity_pg(arc);
        }
        arc = getNextPreArc_pg(arc, -currentIndex);
    }
    return (mult > getMultiplicity_pg(activeArc)) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn clipTips_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut current: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut modified: boolean = true_0 as boolean;
    let mut cutoffLength: Coordinate =
        (getWordLength_pg(preGraph) * 2 as ::core::ffi::c_int) as Coordinate;
    let mut counter: IDnum = 0 as IDnum;
    velvetLog(b"Clipping short tips off preGraph\n\0" as *const u8 as *const ::core::ffi::c_char);
    while modified != 0 {
        modified = false_0 as boolean;
        index = 1 as ::core::ffi::c_int as IDnum;
        while index <= preNodeCount_pg(preGraph) {
            current = getPreNodeInPreGraph_pg(preGraph, index);
            if !current.is_null() {
                if isEligibleTip(index, preGraph, cutoffLength) as ::core::ffi::c_int != 0
                    || isEligibleTip(-index, preGraph, cutoffLength) as ::core::ffi::c_int != 0
                {
                    counter += 1;
                    destroyPreNode_pg(index, preGraph);
                    modified = true_0 as boolean;
                }
            }
            index += 1;
        }
    }
    concatenatePreGraph_pg(preGraph);
    velvetLog(
        b"%li tips cut off\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
    velvetLog(
        b"%li nodes left\n\0" as *const u8 as *const ::core::ffi::c_char,
        preNodeCount_pg(preGraph) as ::core::ffi::c_long,
    );
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::preGraph::preGraph_st;
pub use crate::src::preGraph::preNode_st;
