// Rust translation of Velvet src/graphStats.c. See LICENSE.txt and CREDITS.txt.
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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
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
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn newTightString(size: Coordinate) -> *mut TightString;
    fn destroyTightString(tString: *mut TightString);
    fn getLength(tString: *mut TightString) -> IDnum;
    fn readTightString(tString: *mut TightString) -> *mut ::core::ffi::c_char;
    fn getNucleotideChar(
        nucleotideIndex: Coordinate,
        tString: *mut TightString,
    ) -> ::core::ffi::c_char;
    fn readTightStringFragment(
        tString: *mut TightString,
        start: Coordinate,
        finish: Coordinate,
        string: *mut ::core::ffi::c_char,
    );
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
    fn exportTightString(outfile: *mut FILE, sequence: *mut TightString, index: IDnum);
    fn newPassageMarkerList(
        marker: PassageMarkerI,
        next: *mut PassageMarkerList,
    ) -> *mut PassageMarkerList;
    fn deallocatePassageMarkerList(list: *mut PassageMarkerList);
    fn destroyPassageMarker(marker: PassageMarkerI);
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn getPassageMarkerSequenceID(marker: PassageMarkerI) -> IDnum;
    fn getAbsolutePassMarkerSeqID(marker: PassageMarkerI) -> IDnum;
    fn getPassageMarkerStart(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerFinish(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerLength(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn getFinishOffset(marker: PassageMarkerI) -> Coordinate;
    fn getTwinMarker(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn getPreviousInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn isTerminal(marker: PassageMarkerI) -> boolean;
    fn isInitial(marker: PassageMarkerI) -> boolean;
    fn isDestinationToMarker(marker: PassageMarkerI, node: *mut Node) -> boolean;
    fn deleteNextPassageMarker(marker: PassageMarkerI, graph: *mut Graph);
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
    fn exitErrorf(
        exitStatus: ::core::ffi::c_int,
        showErrno: boolean,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
    fn destroyNode(node: *mut Node, graph: *mut Graph);
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getNodeInGraph(graph: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn arcCount(node: *mut Node) -> ::core::ffi::c_int;
    fn simpleArcCount(node: *mut Node) -> ::core::ffi::c_int;
    fn getArc(node: *mut Node) -> *mut Arc;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn markerCount(node: *mut Node) -> IDnum;
    fn getNodeReads(node: *mut Node, graph: *mut Graph) -> *mut ShortReadMarker;
    fn getNodeReadCount(node: *mut Node, graph: *mut Graph) -> IDnum;
    #[cfg(not(feature = "single-coverage"))]
    fn getVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    #[cfg(feature = "single-coverage")]
    fn getVirtualCoverage(node: *mut Node) -> Coordinate;
    fn getTotalCoverage(node: *mut Node) -> Coordinate;
    #[cfg(not(feature = "single-coverage"))]
    fn getOriginalVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    fn setSingleNodeStatus(node: *mut Node, status: boolean);
    fn getNodeStatus(node: *mut Node) -> boolean;
    fn expandNode(node: *mut Node, WORDLENGTH: ::core::ffi::c_int) -> *mut TightString;
    fn appendNodeSequence(node: *mut Node, sequence: *mut TightString, writeIndex: Coordinate);
    fn expandNodeFragment(
        node: *mut Node,
        contigStart: Coordinate,
        contigFinish: Coordinate,
        WORDLENGTH: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn destroyArc(arc: *mut Arc, graph: *mut Graph);
    fn getMultiplicity(arc: *mut Arc) -> IDnum;
    fn getOrigin(arc: *mut Arc) -> *mut Node;
    fn getDestination(arc: *mut Arc) -> *mut Node;
    fn getNextArc(arc: *mut Arc) -> *mut Arc;
    fn getShortReadMarkerAtIndex(array: *mut ShortReadMarker, index: IDnum)
        -> *mut ShortReadMarker;
    fn getShortReadMarkerID(marker: *mut ShortReadMarker) -> IDnum;
    fn getShortReadMarkerPosition(marker: *mut ShortReadMarker) -> Coordinate;
    fn getShortReadMarkerOffset(marker: *mut ShortReadMarker) -> ShortLength;
    fn getGap(node: *mut Node, graph: *mut Graph) -> *mut GapMarker;
    fn getNextGap(marker: *mut GapMarker) -> *mut GapMarker;
    fn getGapStart(marker: *mut GapMarker) -> Coordinate;
    fn getGapFinish(marker: *mut GapMarker) -> Coordinate;
    fn nodeCount(graph: *mut Graph) -> IDnum;
    fn sequenceCount(graph: *mut Graph) -> IDnum;
    fn getWordLength(graph: *mut Graph) -> ::core::ffi::c_int;
    fn readStartsAreActivated(graph: *mut Graph) -> boolean;
    fn getInsertLength(graph: *mut Graph, cat: Category) -> Coordinate;
    fn getInsertLength_var(graph: *mut Graph, cat: Category) -> ::core::ffi::c_double;
    fn concatenateGraph(graph: *mut Graph);
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
    fn newFibHeap() -> *mut FibHeap;
    fn insertNodeIntoHeap(heap: *mut FibHeap, key: Coordinate, node: *mut Node)
        -> *mut FibHeapNode;
    fn removeNextNodeFromHeap(heap: *mut FibHeap) -> *mut Node;
    fn destroyHeap(heap: *mut FibHeap);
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
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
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
pub type uint64_t = __uint64_t;
pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Probability;
pub use crate::src::globals::Quality;
pub use crate::src::globals::ShortLength;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct tString_st {
    pub sequence: *mut Codon,
    pub length: IDnum,
}
pub type Codon = ::core::ffi::c_uchar;
pub type TightString = tString_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct readSet_st {
    pub sequences: *mut *mut ::core::ffi::c_char,
    pub tSequences: *mut TightString,
    pub labels: *mut *mut ::core::ffi::c_char,
    pub tSeqMem: *mut ::core::ffi::c_char,
    pub confidenceScores: *mut *mut Quality,
    pub kmerProbabilities: *mut *mut Probability,
    pub mateReads: *mut IDnum,
    pub categories: *mut Category,
    pub secondInPair: *mut ::core::ffi::c_uchar,
    pub readCount: IDnum,
}
pub type ReadSet = readSet_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sequencesReader_st {
    pub m_seqFilename: *mut ::core::ffi::c_char,
    pub m_pFile: *mut FILE,
    pub m_sequences: *mut ReadSet,
    pub m_bIsBinary: boolean,
    pub m_namesFilename: *mut ::core::ffi::c_char,
    pub m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader,
    pub m_numCategories: Category,
    pub m_currCategory: Category,
    pub m_minSeqLen: uint64_t,
    pub m_maxSeqLen: uint64_t,
    pub m_pReadBuffer: *mut uint8_t,
    pub m_pReadBufEnd: *mut uint8_t,
    pub m_readBufPos: uint64_t,
    pub m_pCurrentReadPtr: *mut uint8_t,
    pub m_pNextReadPtr: *mut uint8_t,
    pub m_currentNuclReadIdx: uint64_t,
    pub m_currentReadLength: uint64_t,
    pub m_refCnt: uint32_t,
    pub m_bIsRef: boolean,
    pub m_ppCurrString: *mut *mut ::core::ffi::c_char,
}
pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;
pub type SequencesReader = sequencesReader_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct passageList_st {
    pub marker: PassageMarkerI,
    pub next: *mut PassageMarkerList,
}
pub type PassageMarkerList = passageList_st;
pub type GapMarker = gapMarker_st;
pub type FibHeap = fibheap;
pub type FibHeapNode = fibheap_el;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mask_st {
    pub start: Coordinate,
    pub finish: Coordinate,
    pub next: *mut Mask,
}
pub type Mask = mask_st;
pub type RecycleBin = recycleBin_st;
pub type ReferenceCoord = referenceCoord_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct referenceCoord_st {
    pub start: IDnum,
    pub finish: IDnum,
    pub name: *mut ::core::ffi::c_char,
    pub positive_strand: boolean,
}
pub type ReferenceMapping = refMap_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct refMap_st {
    pub start: IDnum,
    pub finish: IDnum,
    pub refID: IDnum,
    pub refStart: IDnum,
    pub refFinish: IDnum,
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
pub const MAXLINE: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
pub const REFERENCE: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int;
pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
unsafe extern "C" fn copyMarkers(mut node: *mut Node) -> *mut PassageMarkerList {
    let mut list: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut new: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut currentMarker: PassageMarkerI = 0;
    currentMarker = getMarker(node);
    while currentMarker != NULL_IDX as PassageMarkerI {
        new = newPassageMarkerList(currentMarker, list);
        list = new;
        currentMarker = getNextInNode(currentMarker);
    }
    return list;
}
unsafe extern "C" fn removeDead(mut list: *mut *mut PassageMarkerList) -> boolean {
    let mut current: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut next: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut removed: boolean = false_0 as boolean;
    if (*list).is_null() {
        return false_0 as boolean;
    }
    current = *list;
    while !(*current).next.is_null() {
        next = (*current).next;
        if isTerminal((*next).marker) != 0 {
            removed = true_0 as boolean;
            (*current).next = (*next).next;
            deallocatePassageMarkerList(next);
        } else {
            current = (*current).next;
        }
    }
    current = *list;
    if isTerminal((*current).marker) != 0 {
        removed = true_0 as boolean;
        *list = (*current).next;
        deallocatePassageMarkerList(current);
    }
    return removed;
}
unsafe extern "C" fn chooseDestination(mut list: *mut PassageMarkerList) -> *mut Node {
    let mut current: *mut PassageMarkerList = list;
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    destination = getNode(getNextInSequence((*current).marker));
    while !current.is_null() {
        if getNode(getNextInSequence((*current).marker)) != destination {
            return ::core::ptr::null_mut::<Node>();
        }
        current = (*current).next;
    }
    return destination;
}
unsafe extern "C" fn destroyPassageMarkerList(mut list: *mut *mut PassageMarkerList) {
    let mut ptr: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    while !(*list).is_null() {
        ptr = *list;
        *list = (*ptr).next;
        deallocatePassageMarkerList(ptr);
    }
}
unsafe extern "C" fn updateMarkers(mut list: *mut PassageMarkerList) {
    let mut current: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    current = list;
    while !current.is_null() {
        (*current).marker = getNextInSequence((*current).marker);
        current = (*current).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn computeSubsequentNodesLength(mut node: *mut Node) -> Coordinate {
    let mut list: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut nextNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut uncertain: boolean = false_0 as boolean;
    list = copyMarkers(node);
    loop {
        if removeDead(&raw mut list) != 0 {
            uncertain = true_0 as boolean;
        }
        if uncertain as ::core::ffi::c_int != 0 && simpleArcCount(node) > 1 as ::core::ffi::c_int {
            destroyPassageMarkerList(&raw mut list);
            return totalLength;
        }
        if list.is_null() {
            return totalLength;
        }
        nextNode = chooseDestination(list);
        if nextNode.is_null() {
            destroyPassageMarkerList(&raw mut list);
            return totalLength;
        }
        totalLength = (totalLength as ::core::ffi::c_long
            + getNodeLength(nextNode) as ::core::ffi::c_long) as Coordinate;
        updateMarkers(list);
    }
}
#[no_mangle]
pub unsafe extern "C" fn computeVirtualNodeLength(mut node: *mut Node) -> Coordinate {
    let mut virtualLength: Coordinate = 0;
    if node.is_null() {
        return 0 as Coordinate;
    }
    virtualLength = getNodeLength(node);
    virtualLength = (virtualLength as ::core::ffi::c_long
        + computeSubsequentNodesLength(node) as ::core::ffi::c_long)
        as Coordinate;
    virtualLength = (virtualLength as ::core::ffi::c_long
        + computeSubsequentNodesLength(getTwinNode(node)) as ::core::ffi::c_long)
        as Coordinate;
    return virtualLength;
}
#[no_mangle]
pub unsafe extern "C" fn nodeGenomicMultiplicity(
    mut node: *mut Node,
    mut firstStrain: IDnum,
) -> ::core::ffi::c_int {
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut marker: PassageMarkerI = 0;
    if node.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            counter += 1;
        }
        marker = getNextInNode(marker);
    }
    return counter;
}
#[no_mangle]
pub unsafe extern "C" fn isOnlyGenome(mut node: *mut Node, mut firstStrain: IDnum) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) >= firstStrain {
            return false_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn isOnlyStrain(mut node: *mut Node, mut firstStrain: IDnum) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            return false_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn isSNP(
    mut node: *mut Node,
    mut firstStrain: IDnum,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> boolean {
    let mut sequence: IDnum = 0;
    let mut position: Coordinate = 0;
    if getNodeLength(node) != WORDLENGTH as Coordinate {
        return false_0 as boolean;
    }
    if getMarker(node) == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    if getAbsolutePassMarkerSeqID(getMarker(node)) >= firstStrain {
        return false_0 as boolean;
    }
    if getNextInNode(getMarker(node)) != NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    if arcCount(node) != 1 as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    if arcCount(getTwinNode(node)) != 1 as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    if isOnlyGenome(getDestination(getArc(node)), firstStrain) != 0 {
        return false_0 as boolean;
    }
    if isOnlyGenome(getDestination(getArc(getTwinNode(node))), firstStrain) != 0 {
        return false_0 as boolean;
    }
    sequence = getPassageMarkerSequenceID(getMarker(node));
    if sequence >= 0 as IDnum {
        position = getPassageMarkerStart(getMarker(node));
    } else {
        sequence = -sequence;
        position = getPassageMarkerFinish(getMarker(node));
    }
    velvetLog(
        b"SNP\t%lld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        position as ::core::ffi::c_longlong,
        sequence as ::core::ffi::c_long,
    );
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn removeStrainMarkers(mut node: *mut Node, mut firstStrain: IDnum) {
    let mut marker: PassageMarkerI = 0;
    let mut tmp: PassageMarkerI = NULL_IDX as PassageMarkerI;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        tmp = getNextInNode(marker);
        if getAbsolutePassMarkerSeqID(marker) >= firstStrain {
            destroyPassageMarker(marker);
        }
        marker = tmp;
    }
}
#[no_mangle]
pub unsafe extern "C" fn commonLength(mut node: *mut Node, mut firstStrain: IDnum) -> Coordinate {
    let mut marker: PassageMarkerI = getMarker(node);
    let mut orig: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut strain: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            orig += 1;
        } else {
            strain += 1;
        }
        marker = getNextInNode(marker);
    }
    if orig == 0 as ::core::ffi::c_int || strain == 0 as ::core::ffi::c_int {
        return 0 as Coordinate;
    }
    return orig as Coordinate * getNodeLength(node);
}
#[no_mangle]
pub unsafe extern "C" fn isMixed(mut node: *mut Node, mut firstStrain: IDnum) -> boolean {
    return (isOnlyStrain(node, firstStrain) == 0 && isOnlyGenome(node, firstStrain) == 0)
        as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn countLocalBreakpoints(
    mut marker: PassageMarkerI,
    mut firstStrain: IDnum,
) -> ::core::ffi::c_int {
    let mut localMarker: PassageMarkerI = 0;
    let mut sequenceID: IDnum = getAbsolutePassMarkerSeqID(marker);
    let mut localSeqID: IDnum = 0;
    let mut start: Coordinate = getPassageMarkerStart(marker);
    let mut localNode: *mut Node = getNode(marker);
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut arcCount_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arcIndex: ::core::ffi::c_int = 0;
    let mut arcStatus: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if isMixed(localNode, firstStrain) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    arc = getArc(localNode);
    while !arc.is_null() {
        arcCount_0 += 1;
        arc = getNextArc(arc);
    }
    arcStatus = callocOrExit3(
        arcCount_0 as size_t,
        ::core::mem::size_of::<boolean>() as size_t,
        b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut boolean;
    localMarker = getMarker(localNode);
    while localMarker != NULL_IDX as PassageMarkerI {
        localSeqID = getAbsolutePassMarkerSeqID(localMarker);
        if !(localSeqID >= firstStrain) {
            if localSeqID < sequenceID {
                return 0 as ::core::ffi::c_int;
            }
            if localSeqID == sequenceID && getPassageMarkerStart(localMarker) < start {
                return 0 as ::core::ffi::c_int;
            }
            destination = getNode(getNextInSequence(localMarker));
            arcIndex = 0 as ::core::ffi::c_int;
            arc = getArc(localNode);
            while getDestination(arc) != destination {
                arcIndex += 1;
                arc = getNextArc(arc);
            }
            *arcStatus.offset(arcIndex as isize) = true_0 as boolean;
        }
        localMarker = getNextInNode(localMarker);
    }
    arcIndex = 0 as ::core::ffi::c_int;
    arc = getArc(localNode);
    while !arc.is_null() {
        if *arcStatus.offset(arcIndex as isize) == 0
            && isMixed(getDestination(arc), firstStrain) as ::core::ffi::c_int != 0
        {
            counter += 1;
        }
        arcIndex += 1;
        arc = getNextArc(arc);
    }
    free(arcStatus as *mut ::core::ffi::c_void);
    return counter;
}
#[no_mangle]
pub unsafe extern "C" fn genomeMarkerCount(mut node: *mut Node, mut firstStrain: IDnum) -> IDnum {
    let mut marker: PassageMarkerI = 0;
    let mut counter: IDnum = 0 as IDnum;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            counter += 1;
        }
        marker = getNextInNode(marker);
    }
    return counter;
}
#[no_mangle]
pub unsafe extern "C" fn readCoverage(mut node: *mut Node) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut sum: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getTwinMarker(marker) == NULL_IDX as PassageMarkerI {
            velvetLog(
                b"Node %li screwed up\n\0" as *const u8 as *const ::core::ffi::c_char,
                getNodeID(node) as ::core::ffi::c_long,
            );
            velvetLog(
                b"Sequence %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                getPassageMarkerSequenceID(marker) as ::core::ffi::c_long,
            );
            abort();
        }
        sum = (sum as ::core::ffi::c_long + getPassageMarkerLength(marker) as ::core::ffi::c_long)
            as Coordinate;
        marker = getNextInNode(marker);
    }
    return sum;
}
#[no_mangle]
pub unsafe extern "C" fn refReadCoverage(
    mut node: *mut Node,
    mut firstStrain: IDnum,
) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut sum: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            sum = (sum as ::core::ffi::c_long
                + getPassageMarkerLength(marker) as ::core::ffi::c_long)
                as Coordinate;
        }
        marker = getNextInNode(marker);
    }
    return sum;
}
#[no_mangle]
pub unsafe extern "C" fn newReadCoverage(
    mut node: *mut Node,
    mut firstStrain: IDnum,
) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut sum: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) >= firstStrain {
            sum = (sum as ::core::ffi::c_long
                + getPassageMarkerLength(marker) as ::core::ffi::c_long)
                as Coordinate;
            if getPassageMarkerLength(marker) < 0 as Coordinate {
                velvetLog(
                    b"Bizarre marker %li at node %li\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    getPassageMarkerSequenceID(marker) as ::core::ffi::c_long,
                    getNodeID(node) as ::core::ffi::c_long,
                );
            }
        }
        marker = getNextInNode(marker);
    }
    return sum;
}
unsafe extern "C" fn printShortCounts(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
) {
    let mut counts: [IDnum; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut cat: Category = 0;
    let mut shortReadIndex: IDnum = 0;
    let mut readID: IDnum = 0;
    let mut shortReadCount: IDnum = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if readStartsAreActivated(graph) == 0 {
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            velvetFprintf(
                outfile,
                b"\tN/A\0" as *const u8 as *const ::core::ffi::c_char,
            );
            cat += 1;
        }
        return;
    }
    shortReadCount = getNodeReadCount(node, graph);
    array = getNodeReads(node, graph);
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        counts[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        cat += 1;
    }
    shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
    while shortReadIndex < shortReadCount {
        marker = getShortReadMarkerAtIndex(array, shortReadIndex);
        readID = getShortReadMarkerID(marker);
        cat = (*(*reads).categories.offset((readID - 1 as IDnum) as isize) as ::core::ffi::c_int
            / 2 as ::core::ffi::c_int) as Category;
        counts[cat as usize] += 1;
        shortReadIndex += 1;
    }
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        velvetFprintf(
            outfile,
            b"\t%li\0" as *const u8 as *const ::core::ffi::c_char,
            counts[cat as usize] as ::core::ffi::c_long,
        );
        cat += 1;
    }
}
#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn displayGeneralStatistics(
    mut graph: *mut Graph,
    mut filename: *mut ::core::ffi::c_char,
    mut reads: *mut ReadSet,
) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut cat: Category = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if outfile.is_null() {
        velvetLog(
            b"Couldn't open file %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return;
    } else {
        velvetLog(
            b"Writing into stats file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    velvetFprintf(
        outfile,
        b"ID\tlgth\tout\tin\tlong_cov\0" as *const u8 as *const ::core::ffi::c_char,
    );
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        velvetFprintf(
            outfile,
            b"\tshort%i_cov\0" as *const u8 as *const ::core::ffi::c_char,
            cat as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
        );
        velvetFprintf(
            outfile,
            b"\tshort%i_Ocov\0" as *const u8 as *const ::core::ffi::c_char,
            cat as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
        );
        cat += 1;
    }
    velvetFprintf(
        outfile,
        b"\tlong_nb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        velvetFprintf(
            outfile,
            b"\tshort%i_nb\0" as *const u8 as *const ::core::ffi::c_char,
            cat as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
        );
        cat += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            velvetFprintf(
                outfile,
                b"%ld\t%lld\t%i\t%i\0" as *const u8 as *const ::core::ffi::c_char,
                getNodeID(node) as ::core::ffi::c_long,
                getNodeLength(node) as ::core::ffi::c_longlong,
                arcCount(node),
                arcCount(getTwinNode(node)),
            );
            if getNodeLength(node) > 0 as Coordinate {
                velvetFprintf(
                    outfile,
                    b"\t%f\0" as *const u8 as *const ::core::ffi::c_char,
                    readCoverage(node) as ::core::ffi::c_double
                        / getNodeLength(node) as ::core::ffi::c_double,
                );
                cat = 0 as Category;
                while (cat as ::core::ffi::c_int) < CATEGORIES {
                    velvetFprintf(
                        outfile,
                        b"\t%f\0" as *const u8 as *const ::core::ffi::c_char,
                        getVirtualCoverage(node, cat) as ::core::ffi::c_double
                            / getNodeLength(node) as ::core::ffi::c_double,
                    );
                    velvetFprintf(
                        outfile,
                        b"\t%f\0" as *const u8 as *const ::core::ffi::c_char,
                        getOriginalVirtualCoverage(node, cat) as ::core::ffi::c_double
                            / getNodeLength(node) as ::core::ffi::c_double,
                    );
                    cat += 1;
                }
            } else {
                velvetFprintf(
                    outfile,
                    b"\tInf\0" as *const u8 as *const ::core::ffi::c_char,
                );
                cat = 0 as Category;
                while (cat as ::core::ffi::c_int) < CATEGORIES {
                    velvetFprintf(
                        outfile,
                        b"\tInf\tInf\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    cat += 1;
                }
            }
            velvetFprintf(
                outfile,
                b"\t%li\0" as *const u8 as *const ::core::ffi::c_char,
                markerCount(node) as ::core::ffi::c_long,
            );
            printShortCounts(outfile, node, graph, reads);
            velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        nodeIndex += 1;
    }
    fclose(outfile);
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn displayGeneralStatistics(
    mut graph: *mut Graph,
    mut filename: *mut ::core::ffi::c_char,
    mut reads: *mut ReadSet,
) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut cat: Category = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if outfile.is_null() {
        velvetLog(
            b"Couldn't open file %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return;
    } else {
        velvetLog(
            b"Writing into stats file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    velvetFprintf(
        outfile,
        b"ID\tlgth\tout\tin\tlong_cov\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"\tshort_cov\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"\tlong_nb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        velvetFprintf(
            outfile,
            b"\tshort%i_nb\0" as *const u8 as *const ::core::ffi::c_char,
            cat as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
        );
        cat += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            velvetFprintf(
                outfile,
                b"%ld\t%lld\t%i\t%i\0" as *const u8 as *const ::core::ffi::c_char,
                getNodeID(node) as ::core::ffi::c_long,
                getNodeLength(node) as ::core::ffi::c_longlong,
                arcCount(node),
                arcCount(getTwinNode(node)),
            );
            if getNodeLength(node) > 0 as Coordinate {
                velvetFprintf(
                    outfile,
                    b"\t%f\0" as *const u8 as *const ::core::ffi::c_char,
                    readCoverage(node) as ::core::ffi::c_double
                        / getNodeLength(node) as ::core::ffi::c_double,
                );
                velvetFprintf(
                    outfile,
                    b"\t%f\0" as *const u8 as *const ::core::ffi::c_char,
                    getVirtualCoverage(node) as ::core::ffi::c_double
                        / getNodeLength(node) as ::core::ffi::c_double,
                );
            } else {
                velvetFprintf(
                    outfile,
                    b"\tInf\0" as *const u8 as *const ::core::ffi::c_char,
                );
                velvetFprintf(
                    outfile,
                    b"\tInf\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            velvetFprintf(
                outfile,
                b"\t%li\0" as *const u8 as *const ::core::ffi::c_char,
                markerCount(node) as ::core::ffi::c_long,
            );
            printShortCounts(outfile, node, graph, reads);
            velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        nodeIndex += 1;
    }
    fclose(outfile);
}
#[no_mangle]
pub unsafe extern "C" fn displayLocalBreakpoint(
    mut strainMarker: PassageMarkerI,
    mut firstStrain: IDnum,
    mut genomeMarker_0: PassageMarkerI,
    mut genomeDestination: *mut *mut Node,
    mut strainDestination: *mut *mut Node,
    mut counter: *mut IDnum,
    mut nodeCount_0: IDnum,
) {
    let mut isTranslocation: boolean = 0;
    let mut marker: PassageMarkerI = 0;
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destinationA: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination2: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination2A: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut node1: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut node2: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut localID: IDnum = getNodeID(getNode(strainMarker));
    if strainMarker == genomeMarker_0 {
        return;
    }
    destinationA = getNode(getNextInSequence(strainMarker));
    if destinationA.is_null() {
        return;
    }
    if isDestinationToMarker(genomeMarker_0, destinationA) != 0 {
        return;
    }
    destination2A = getNode(getNextInSequence(genomeMarker_0));
    if destination2A.is_null() {
        return;
    }
    velvetLog(
        b"Lengths %lld %lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeLength(destinationA) as ::core::ffi::c_longlong,
        getNodeLength(destination2A) as ::core::ffi::c_longlong,
    );
    destination = getNode(getNextInSequence(getNextInSequence(strainMarker)));
    if destination.is_null() {
        return;
    }
    if nodeGenomicMultiplicity(destination, firstStrain) != 1 as ::core::ffi::c_int {
        return;
    }
    destination2 = getNode(getNextInSequence(getNextInSequence(genomeMarker_0)));
    if destination2.is_null() {
        return;
    }
    if destination == destination2 {
        return;
    }
    if isOnlyGenome(destination2, firstStrain) != 0 {
        return;
    }
    setSingleNodeStatus(getNode(strainMarker), true_0 as boolean);
    let ref mut fresh18 = *strainDestination.offset((localID + nodeCount_0) as isize);
    *fresh18 = destination;
    let ref mut fresh19 = *genomeDestination.offset((localID + nodeCount_0) as isize);
    *fresh19 = destination2;
    velvetLog(
        b"lengths %lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeLength(destinationA) as ::core::ffi::c_longlong,
        getNodeLength(destination2A) as ::core::ffi::c_longlong,
    );
    isTranslocation = true_0 as boolean;
    marker = getMarker(destination);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) == getAbsolutePassMarkerSeqID(genomeMarker_0) {
            isTranslocation = false_0 as boolean;
            break;
        } else {
            marker = getNextInNode(marker);
        }
    }
    if isTranslocation != 0 {
        velvetLog(
            b"BREAK TRANS\t%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            getAbsolutePassMarkerSeqID(genomeMarker_0) as ::core::ffi::c_long,
            getPassageMarkerStart(genomeMarker_0) as ::core::ffi::c_longlong,
            getNodeLength(destinationA) as ::core::ffi::c_longlong,
            getNodeLength(destination2A) as ::core::ffi::c_longlong,
        );
        let ref mut fresh20 = *counter.offset(2 as ::core::ffi::c_int as isize);
        *fresh20 += 1;
        return;
    }
    velvetLog(
        b"BREAK INTRA\t%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        getAbsolutePassMarkerSeqID(genomeMarker_0) as ::core::ffi::c_long,
        getPassageMarkerStart(genomeMarker_0) as ::core::ffi::c_longlong,
        getNodeLength(destinationA) as ::core::ffi::c_longlong,
        getNodeLength(destination2A) as ::core::ffi::c_longlong,
    );
    let ref mut fresh21 = *counter.offset(1 as ::core::ffi::c_int as isize);
    *fresh21 += 1;
    if getPassageMarkerSequenceID(marker) != -getPassageMarkerSequenceID(genomeMarker_0) {
        return;
    }
    node1 = getTwinNode(destination);
    if getNodeStatus(node1) != 0 {
        node2 = getTwinNode(*genomeDestination.offset((getNodeID(node1) + nodeCount_0) as isize));
        if getNodeStatus(node2) != 0 {
            if *strainDestination.offset((getNodeID(node2) + nodeCount_0) as isize) == destination2
            {
                let ref mut fresh22 = *counter.offset(1 as ::core::ffi::c_int as isize);
                *fresh22 = (*fresh22 as IDnum - 4 as IDnum) as IDnum;
                let ref mut fresh23 = *counter.offset(0 as ::core::ffi::c_int as isize);
                *fresh23 += 1;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn genomeMarker(
    mut node: *mut Node,
    mut firstStrain: IDnum,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = 0;
    if genomeMarkerCount(node, firstStrain) != 1 as IDnum {
        return NULL_IDX as PassageMarkerI;
    }
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            return marker;
        }
        marker = getNextInNode(marker);
    }
    return NULL_IDX as PassageMarkerI;
}
#[no_mangle]
pub unsafe extern "C" fn exportArcSequence(
    mut arc: *mut Arc,
    mut outfile: *mut FILE,
    mut WORDLENGTH: ::core::ffi::c_int,
    mut sequences: *mut *mut TightString,
) {
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut output: *mut TightString =
        newTightString(getNodeLength(getOrigin(arc)) + getNodeLength(getDestination(arc)));
    appendNodeSequence(getOrigin(arc), output, 0 as Coordinate);
    appendNodeSequence(getDestination(arc), output, getNodeLength(getOrigin(arc)));
    str = readTightString(output);
    velvetFprintf(
        outfile,
        b"> ARC from NODE %li\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeID(getOrigin(arc)) as ::core::ffi::c_long,
    );
    velvetFprintf(
        outfile,
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        str,
    );
    destroyTightString(output);
    free(str as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn projectGraphToFile(
    mut graph: *mut Graph,
    mut filename: *mut ::core::ffi::c_char,
    mut WORDLENGTH: ::core::ffi::c_int,
    mut sequences: *mut *mut TightString,
) {
    let mut outfile: *mut FILE = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    let mut index: IDnum = 0;
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if outfile.is_null() {
        velvetLog(
            b"Could not open %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index < nodeCount(graph) {
        currentNode = getNodeInGraph(graph, index);
        arc = getArc(currentNode);
        while !arc.is_null() {
            exportArcSequence(arc, outfile, WORDLENGTH, sequences);
            arc = getNextArc(arc);
        }
        arc = getArc(getTwinNode(currentNode));
        while !arc.is_null() {
            exportArcSequence(arc, outfile, WORDLENGTH, sequences);
            arc = getNextArc(arc);
        }
        index += 1;
    }
    fclose(outfile);
}
static mut maskMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
unsafe extern "C" fn allocateMask() -> *mut Mask {
    if maskMemory.is_null() {
        maskMemory = newRecycleBin(
            ::core::mem::size_of::<Mask>() as size_t,
            10000 as ::core::ffi::c_int,
        );
    }
    return allocatePointer(maskMemory) as *mut Mask;
}
unsafe extern "C" fn deallocateMask(mut mask: *mut Mask) {
    deallocatePointer(maskMemory, mask as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn newMask(mut position: Coordinate) -> *mut Mask {
    let mut mask: *mut Mask = allocateMask();
    (*mask).start = position;
    (*mask).finish = position;
    (*mask).next = ::core::ptr::null_mut::<Mask>();
    return mask;
}
unsafe extern "C" fn lowCoverageRegions(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut length: size_t,
    mut cutoff: IDnum,
    mut nodeLength: Coordinate,
) -> *mut Mask {
    let mut indexStart: size_t = 0 as size_t;
    let mut indexStop: size_t = 0 as size_t;
    let mut currentValue: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut regions: *mut Mask = ::core::ptr::null_mut::<Mask>();
    let mut lastRegion: *mut Mask = ::core::ptr::null_mut::<Mask>();
    let mut openMask: boolean = false_0 as boolean;
    while indexStart < length && indexStop < length {
        if *starts.offset(indexStart as isize) == *stops.offset(indexStop as isize) {
            indexStart = indexStart.wrapping_add(1);
            indexStop = indexStop.wrapping_add(1);
        } else if *starts.offset(indexStart as isize) < *stops.offset(indexStop as isize) {
            if currentValue as IDnum == cutoff - 1 as IDnum && !lastRegion.is_null() {
                (*lastRegion).finish = *starts.offset(indexStart as isize) - 1 as Coordinate;
                openMask = false_0 as boolean;
            }
            currentValue += 1;
            indexStart = indexStart.wrapping_add(1);
        } else {
            if currentValue as IDnum == cutoff && *stops.offset(indexStop as isize) != nodeLength {
                if !regions.is_null() {
                    (*lastRegion).next = newMask(*stops.offset(indexStop as isize));
                    lastRegion = (*lastRegion).next;
                } else {
                    regions = newMask(*stops.offset(indexStop as isize));
                    lastRegion = regions;
                }
                openMask = true_0 as boolean;
            }
            currentValue -= 1;
            indexStop = indexStop.wrapping_add(1);
        }
    }
    while indexStart < length {
        if currentValue as IDnum == cutoff - 1 as IDnum && !lastRegion.is_null() {
            (*lastRegion).finish = *starts.offset(indexStart as isize) - 1 as Coordinate;
            openMask = false_0 as boolean;
        } else if currentValue as IDnum >= cutoff {
            break;
        }
        currentValue += 1;
        indexStart = indexStart.wrapping_add(1);
    }
    while indexStop < length {
        if currentValue as IDnum == cutoff + 1 as IDnum {
            if !regions.is_null() {
                (*lastRegion).next = newMask(*stops.offset(indexStop as isize));
                lastRegion = (*lastRegion).next;
            } else {
                regions = newMask(*stops.offset(indexStop as isize));
                lastRegion = regions;
            }
            openMask = true_0 as boolean;
        } else if (currentValue as IDnum) < cutoff {
            break;
        }
        currentValue -= 1;
        indexStop = indexStop.wrapping_add(1);
    }
    if openMask != 0 {
        (*lastRegion).finish = nodeLength;
    }
    free(starts as *mut ::core::ffi::c_void);
    free(stops as *mut ::core::ffi::c_void);
    return regions;
}
unsafe extern "C" fn compareCoords(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a_p: *mut Coordinate = A as *mut Coordinate;
    let mut b_p: *mut Coordinate = B as *mut Coordinate;
    let mut a: Coordinate = *a_p;
    let mut b: Coordinate = *b_p;
    if a < b {
        return -(1 as ::core::ffi::c_int);
    } else if a > b {
        return 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn sortCoords(mut array: *mut Coordinate, mut length: IDnum) {
    qsort(
        array as *mut ::core::ffi::c_void,
        length as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        Some(
            compareCoords
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
}
unsafe extern "C" fn getShortReadCoords(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut readLengths: *mut ShortLength,
) {
    let mut markers: *mut ShortReadMarker = getNodeReads(node, graph);
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < getNodeReadCount(node, graph) {
        marker = getShortReadMarkerAtIndex(markers, index);
        *starts.offset(index as isize) = getShortReadMarkerPosition(marker);
        *stops.offset(index as isize) = *starts.offset(index as isize)
            - getShortReadMarkerOffset(marker) as Coordinate
            + *readLengths.offset((getShortReadMarkerID(marker) - 1 as IDnum) as isize)
                as Coordinate
            - 1 as Coordinate;
        index += 1;
    }
}
unsafe extern "C" fn getShortReadTwinCoords(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut readLengths: *mut ShortLength,
    mut offset: IDnum,
) {
    let mut markers: *mut ShortReadMarker = getNodeReads(getTwinNode(node), graph);
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < getNodeReadCount(getTwinNode(node), graph) {
        marker = getShortReadMarkerAtIndex(markers, index);
        *stops.offset((index + offset) as isize) =
            getNodeLength(node) - 1 as Coordinate - getShortReadMarkerPosition(marker);
        *starts.offset((index + offset) as isize) = *stops.offset((index + offset) as isize)
            + getShortReadMarkerOffset(marker) as Coordinate
            - *readLengths.offset((getShortReadMarkerID(marker) - 1 as IDnum) as isize)
                as Coordinate
            + 1 as Coordinate;
        index += 1;
    }
}
unsafe extern "C" fn getLongReadCoords(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut offset: IDnum,
) {
    let mut marker: PassageMarkerI = 0;
    let mut index: IDnum = offset;
    marker = getMarker(node);
    while marker != 0 {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize)
            as ::core::ffi::c_int
            != REFERENCE
        {
            *starts.offset(index as isize) = getStartOffset(marker);
            let fresh6 = index;
            index = index + 1;
            *stops.offset(fresh6 as isize) =
                getNodeLength(node) - 1 as Coordinate - getFinishOffset(marker);
        } else {
            *starts.offset(index as isize) = -(5 as ::core::ffi::c_int) as Coordinate;
            let fresh7 = index;
            index = index + 1;
            *stops.offset(fresh7 as isize) = -(10 as ::core::ffi::c_int) as Coordinate;
        }
        marker = getNextInNode(marker);
    }
}
unsafe extern "C" fn findLowCoverageRegions(
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut cutoff: IDnum,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
) -> *mut Mask {
    let mut nodeReads: IDnum = getNodeReadCount(node, graph);
    let mut twinReads: IDnum = getNodeReadCount(getTwinNode(node), graph);
    let mut longReads: IDnum = markerCount(node);
    let mut length: IDnum = nodeReads + twinReads + longReads;
    let mut starts: *mut Coordinate = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    let mut stops: *mut Coordinate = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    getShortReadCoords(starts, stops, node, graph, readLengths);
    getShortReadTwinCoords(starts, stops, node, graph, readLengths, nodeReads);
    getLongReadCoords(starts, stops, node, graph, reads, nodeReads + twinReads);
    sortCoords(starts, length);
    sortCoords(stops, length);
    return lowCoverageRegions(starts, stops, length as size_t, cutoff, getNodeLength(node));
}
unsafe extern "C" fn exportLongNodeSequence(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
    mut cutoff: IDnum,
) {
    let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut position: Coordinate = 0;
    let mut nucleotide: ::core::ffi::c_char = 0;
    let mut WORDLENGTH: ::core::ffi::c_int = getWordLength(graph);
    let mut gap: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut nodeIndex: IDnum = getNodeID(node);
    let mut mask: *mut Mask = ::core::ptr::null_mut::<Mask>();
    let mut next: *mut Mask = ::core::ptr::null_mut::<Mask>();
    if readStartsAreActivated(graph) as ::core::ffi::c_int != 0 && cutoff > 0 as IDnum {
        mask = findLowCoverageRegions(node, graph, cutoff, reads, readLengths);
    }
    tString = expandNode(node, WORDLENGTH);
    velvetFprintf(
        outfile,
        b">NODE_%ld_length_%lld_cov_%f\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeIndex as ::core::ffi::c_long,
        getNodeLength(node) as ::core::ffi::c_longlong,
        ((getTotalCoverage(node) + readCoverage(node)) as ::core::ffi::c_float
            / getNodeLength(node) as ::core::ffi::c_float) as ::core::ffi::c_double,
    );
    gap = getGap(node, graph);
    position = 0 as Coordinate;
    while position < WORDLENGTH as Coordinate {
        if position % 60 as Coordinate == 0 as Coordinate && position > 0 as Coordinate {
            velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        nucleotide = getNucleotideChar(position, tString);
        velvetFprintf(
            outfile,
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            nucleotide as ::core::ffi::c_int,
        );
        position += 1;
    }
    gap = getGap(node, graph);
    while position < getLength(tString) as Coordinate {
        if position % 60 as Coordinate == 0 as Coordinate {
            velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        while !gap.is_null()
            && position - WORDLENGTH as Coordinate + 1 as Coordinate >= getGapFinish(gap)
        {
            gap = getNextGap(gap);
        }
        while !mask.is_null()
            && position - WORDLENGTH as Coordinate + 1 as Coordinate >= (*mask).finish
        {
            next = (*mask).next;
            deallocateMask(mask);
            mask = next;
        }
        if !gap.is_null()
            && position - WORDLENGTH as Coordinate + 1 as Coordinate >= getGapStart(gap)
        {
            velvetFprintf(outfile, b"N\0" as *const u8 as *const ::core::ffi::c_char);
        } else if !mask.is_null()
            && position - WORDLENGTH as Coordinate + 1 as Coordinate >= (*mask).start
        {
            nucleotide = getNucleotideChar(position, tString);
            velvetFprintf(
                outfile,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                        if 0 != 0 {
                            let mut __c: ::core::ffi::c_int = nucleotide as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_tolower_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            __res = tolower(nucleotide as ::core::ffi::c_int);
                        }
                    } else {
                        __res = *(*__ctype_tolower_loc())
                            .offset(nucleotide as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                }),
            );
        } else {
            nucleotide = getNucleotideChar(position, tString);
            velvetFprintf(
                outfile,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                nucleotide as ::core::ffi::c_int,
            );
        }
        position += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    destroyTightString(tString);
}
#[no_mangle]
pub unsafe extern "C" fn exportLongNodeSequences(
    mut filename: *mut ::core::ffi::c_char,
    mut graph: *mut Graph,
    mut minLength: Coordinate,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
    mut minCov: IDnum,
) {
    let mut outfile: *mut FILE = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if outfile.is_null() {
        velvetLog(
            b"Could not write into %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return;
    } else {
        velvetLog(
            b"Writing contigs into %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !(node.is_null() || getNodeLength(node) < minLength) {
            exportLongNodeSequence(outfile, node, graph, reads, readLengths, minCov);
        }
        nodeIndex += 1;
    }
    if !maskMemory.is_null() {
        destroyRecycleBin(maskMemory);
    }
    maskMemory = ::core::ptr::null_mut::<RecycleBin>();
    fclose(outfile);
}
#[no_mangle]
pub unsafe extern "C" fn maxLength(mut graph: *mut Graph) -> Coordinate {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut max: Coordinate = 0 as Coordinate;
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() && getNodeLength(node) > max {
            max = getNodeLength(node);
        }
        index += 1;
    }
    return max;
}
#[no_mangle]
pub unsafe extern "C" fn n50(mut graph: *mut Graph) -> Coordinate {
    let mut heap: *mut FibHeap = newFibHeap();
    let mut index: IDnum = 0;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut sumLength: Coordinate = 0 as Coordinate;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if nodeCount(graph) == 0 as IDnum {
        velvetLog(b"EMPTY GRAPH\n\0" as *const u8 as *const ::core::ffi::c_char);
        return 0 as Coordinate;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            insertNodeIntoHeap(heap, getNodeLength(node), node);
            totalLength = (totalLength as ::core::ffi::c_long
                + getNodeLength(node) as ::core::ffi::c_long)
                as Coordinate;
        }
        index += 1;
    }
    totalLength = (totalLength as ::core::ffi::c_long / 2 as ::core::ffi::c_long) as Coordinate;
    node = removeNextNodeFromHeap(heap);
    while !node.is_null() {
        sumLength = (sumLength as ::core::ffi::c_long + getNodeLength(node) as ::core::ffi::c_long)
            as Coordinate;
        if sumLength >= totalLength {
            break;
        }
        node = removeNextNodeFromHeap(heap);
    }
    destroyHeap(heap);
    return getNodeLength(node);
}
#[no_mangle]
pub unsafe extern "C" fn compareNodeCovs(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut nodeA: *mut Node = *(A as *mut *mut Node);
    let mut nodeB: *mut Node = *(B as *mut *mut Node);
    let mut covA: ::core::ffi::c_double = 0.;
    let mut covB: ::core::ffi::c_double = 0.;
    if getNodeLength(nodeA) == 0 as Coordinate {
        nodeA = ::core::ptr::null_mut::<Node>();
    }
    if getNodeLength(nodeB) == 0 as Coordinate {
        nodeB = ::core::ptr::null_mut::<Node>();
    }
    if nodeA.is_null() && nodeB.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if nodeA.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    if nodeB.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    covA = getTotalCoverage(nodeA) as ::core::ffi::c_double
        / getNodeLength(nodeA) as ::core::ffi::c_double;
    covB = getTotalCoverage(nodeB) as ::core::ffi::c_double
        / getNodeLength(nodeB) as ::core::ffi::c_double;
    if covA > covB {
        return 1 as ::core::ffi::c_int;
    }
    if covA == covB {
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn estimated_cov(
    mut graph: *mut Graph,
    mut directory: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut nodeArray: *mut *mut Node = callocOrExit3(
        nodeCount(graph) as size_t,
        ::core::mem::size_of::<*mut Node>() as size_t,
        b"Node*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Node;
    let mut index: IDnum = 0;
    let mut halfTotalLength: Coordinate = 0 as Coordinate;
    let mut sumLength: Coordinate = 0 as Coordinate;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut logFilename: *mut ::core::ffi::c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut statsLine: *mut ::core::ffi::c_char = mallocOrExit3(
        5000 as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut logFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    strcpy(logFilename, directory);
    strcat(
        logFilename,
        b"/Log\0" as *const u8 as *const ::core::ffi::c_char,
    );
    logFile = fopen(
        logFilename,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if logFile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not write to %s\0" as *const u8 as *const ::core::ffi::c_char,
            logFilename,
        );
    }
    velvetLog(b"Measuring median coverage depth...\n\0" as *const u8 as *const ::core::ffi::c_char);
    if nodeCount(graph) == 0 as IDnum {
        velvetLog(b"EMPTY GRAPH\n\0" as *const u8 as *const ::core::ffi::c_char);
        return 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        let ref mut fresh8 = *nodeArray.offset((index - 1 as IDnum) as isize);
        *fresh8 = node;
        if !node.is_null() {
            halfTotalLength = (halfTotalLength as ::core::ffi::c_long
                + getNodeLength(node) as ::core::ffi::c_long)
                as Coordinate;
        }
        index += 1;
    }
    halfTotalLength =
        (halfTotalLength as ::core::ffi::c_long / 2 as ::core::ffi::c_long) as Coordinate;
    qsort(
        nodeArray as *mut ::core::ffi::c_void,
        nodeCount(graph) as size_t,
        ::core::mem::size_of::<*mut Node>() as size_t,
        Some(
            compareNodeCovs
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < nodeCount(graph) {
        node = *nodeArray.offset(index as isize);
        sumLength = (sumLength as ::core::ffi::c_long + getNodeLength(node) as ::core::ffi::c_long)
            as Coordinate;
        if sumLength >= halfTotalLength {
            velvetLog(
                b"Median coverage depth = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
                getTotalCoverage(node) as ::core::ffi::c_double
                    / getNodeLength(node) as ::core::ffi::c_double,
            );
            velvetFprintf(
                logFile,
                b"Median coverage depth = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
                getTotalCoverage(node) as ::core::ffi::c_double
                    / getNodeLength(node) as ::core::ffi::c_double,
            );
            free(nodeArray as *mut ::core::ffi::c_void);
            fclose(logFile);
            free(logFilename as *mut ::core::ffi::c_void);
            free(statsLine as *mut ::core::ffi::c_void);
            return getTotalCoverage(node) as ::core::ffi::c_double
                / getNodeLength(node) as ::core::ffi::c_double;
        }
        index += 1;
    }
    free(nodeArray as *mut ::core::ffi::c_void);
    fclose(logFile);
    free(logFilename as *mut ::core::ffi::c_void);
    free(statsLine as *mut ::core::ffi::c_void);
    return -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
}
unsafe extern "C" fn terminalReferenceMarker(
    mut node: *mut Node,
    mut reads: *mut ReadSet,
) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != 0 {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize)
            as ::core::ffi::c_int
            == REFERENCE
            && (getNextInSequence(marker) == 0 || getPreviousInSequence(marker) == 0)
        {
            return true_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return false_0 as boolean;
}
unsafe extern "C" fn hasReferenceMarker(mut node: *mut Node, mut reads: *mut ReadSet) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize)
            as ::core::ffi::c_int
            == REFERENCE
        {
            return true_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return false_0 as boolean;
}
#[inline]
unsafe extern "C" fn destroyNodePassageMarkers(mut graph: *mut Graph, mut node: *mut Node) {
    let mut marker: PassageMarkerI = 0;
    loop {
        marker = getMarker(node);
        if !(marker != NULL_IDX as PassageMarkerI) {
            break;
        }
        if isInitial(marker) == 0 && isTerminal(marker) == 0 {
            deleteNextPassageMarker(getPreviousInSequence(marker), graph);
        }
        destroyPassageMarker(marker);
    }
}
#[inline]
unsafe extern "C" fn removeNodeAndDenounceDubiousReads(
    mut graph: *mut Graph,
    mut node: *mut Node,
    mut denounceReads: boolean,
    mut res: *mut boolean,
    mut minLength: Coordinate,
    mut outfile: *mut FILE,
) {
    if denounceReads != 0 {
        let mut nodeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
        let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
        let mut maxIndex: IDnum = 0;
        let mut index: IDnum = 0;
        let mut readID: IDnum = 0;
        nodeArray = getNodeReads(node, graph);
        maxIndex = getNodeReadCount(node, graph);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
            readID = getShortReadMarkerID(shortMarker);
            if readID > 0 as IDnum {
                *res.offset((readID - 1 as IDnum) as isize) = true_0 as boolean;
            } else {
                *res.offset((-readID - 1 as IDnum) as isize) = true_0 as boolean;
            }
            index += 1;
        }
        nodeArray = getNodeReads(getTwinNode(node), graph);
        maxIndex = getNodeReadCount(getTwinNode(node), graph);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
            readID = getShortReadMarkerID(shortMarker);
            if readID > 0 as IDnum {
                *res.offset((readID - 1 as IDnum) as isize) = true_0 as boolean;
            } else {
                *res.offset((-readID - 1 as IDnum) as isize) = true_0 as boolean;
            }
            index += 1;
        }
    }
    destroyNodePassageMarkers(graph, node);
    if !outfile.is_null() && getNodeLength(node) > minLength {
        exportLongNodeSequence(
            outfile,
            node,
            graph,
            ::core::ptr::null_mut::<ReadSet>(),
            ::core::ptr::null_mut::<ShortLength>(),
            -(1 as IDnum),
        );
    }
    destroyNode(node, graph);
}
#[no_mangle]
pub unsafe extern "C" fn removeLowCoverageNodesAndDenounceDubiousReads(
    mut graph: *mut Graph,
    mut minCov: ::core::ffi::c_double,
    mut reads: *mut ReadSet,
    mut export: boolean,
    mut minLength: Coordinate,
    mut filename: *mut ::core::ffi::c_char,
) -> *mut boolean {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut denounceReads: boolean = readStartsAreActivated(graph);
    let mut res: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    velvetLog(
        b"Removing contigs with coverage < %f...\n\0" as *const u8 as *const ::core::ffi::c_char,
        minCov,
    );
    if denounceReads != 0 {
        res = callocOrExit3(
            sequenceCount(graph) as size_t,
            ::core::mem::size_of::<boolean>() as size_t,
            b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut boolean;
    }
    if export != 0 {
        outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
        if outfile.is_null() {
            velvetLog(
                b"Could not write into %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
            return res;
        } else {
            velvetLog(
                b"Writing contigs into %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if ((getTotalCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double) < minCov
                && hasReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    concatenateGraph(graph);
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if ((getTotalCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double) < minCov
                && terminalReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    if export != 0 {
        fclose(outfile);
    }
    concatenateGraph(graph);
    return res;
}
unsafe extern "C" fn getLongCoverage(mut node: *mut Node) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut total: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != 0 {
        total = (total as ::core::ffi::c_long
            + getPassageMarkerLength(marker) as ::core::ffi::c_long) as Coordinate;
        marker = getNextInNode(marker);
    }
    return total;
}
#[no_mangle]
pub unsafe extern "C" fn removeLowCoverageReferenceNodes(
    mut graph: *mut Graph,
    mut minCov: ::core::ffi::c_double,
    mut minLongCov: ::core::ffi::c_double,
    mut reads: *mut ReadSet,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    velvetLog(
        b"Removing reference contigs with coverage < %f...\n\0" as *const u8
            as *const ::core::ffi::c_char,
        minCov,
    );
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if (((getTotalCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double) < minCov
                || ((getLongCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double)
                    < minLongCov)
                && hasReferenceMarker(node, reads) as ::core::ffi::c_int != 0
            {
                destroyNodePassageMarkers(graph, node);
                destroyNode(node, graph);
            }
        }
        index += 1;
    }
    concatenateGraph(graph);
}
#[no_mangle]
pub unsafe extern "C" fn removeLowLongCoverageNodesAndDenounceDubiousReads(
    mut graph: *mut Graph,
    mut minCov: ::core::ffi::c_double,
    mut reads: *mut ReadSet,
    mut res: *mut boolean,
    mut export: boolean,
    mut minLength: Coordinate,
    mut filename: *mut ::core::ffi::c_char,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut denounceReads: boolean = readStartsAreActivated(graph);
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if minCov < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        return;
    }
    velvetLog(
        b"Removing contigs with coverage < %f...\n\0" as *const u8 as *const ::core::ffi::c_char,
        minCov,
    );
    if export != 0 {
        outfile = fopen(filename, b"a\0" as *const u8 as *const ::core::ffi::c_char);
        if outfile.is_null() {
            velvetLog(
                b"Could not write into %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
            return;
        } else {
            velvetLog(
                b"Writing contigs into %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if ((getLongCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double) < minCov
                && hasReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    concatenateGraph(graph);
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if ((getLongCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double) < minCov
                && terminalReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    if export != 0 {
        fclose(outfile);
    }
    concatenateGraph(graph);
}
#[no_mangle]
pub unsafe extern "C" fn removeHighCoverageNodes(
    mut graph: *mut Graph,
    mut maxCov: ::core::ffi::c_double,
    mut export: boolean,
    mut minLength: Coordinate,
    mut filename: *mut ::core::ffi::c_char,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if maxCov < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        return;
    }
    velvetLog(
        b"Applying an upper coverage cutoff of %f...\n\0" as *const u8
            as *const ::core::ffi::c_char,
        maxCov,
    );
    if export != 0 {
        outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
        if outfile.is_null() {
            velvetLog(
                b"Could not write into %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
            return;
        } else {
            velvetLog(
                b"Writing contigs into %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if getNodeLength(node) > 0 as Coordinate
            && (getTotalCoverage(node) / getNodeLength(node)) as ::core::ffi::c_double > maxCov
        {
            destroyNodePassageMarkers(graph, node);
            if export as ::core::ffi::c_int != 0 && getNodeLength(node) > minLength {
                exportLongNodeSequence(
                    outfile,
                    node,
                    graph,
                    ::core::ptr::null_mut::<ReadSet>(),
                    ::core::ptr::null_mut::<ShortLength>(),
                    -(1 as IDnum),
                );
            }
            destroyNode(node, graph);
        }
        index += 1;
    }
    if export != 0 {
        fclose(outfile);
    }
    concatenateGraph(graph);
}
unsafe extern "C" fn exportAMOSLib(
    mut outfile: *mut FILE,
    mut graph: *mut Graph,
    mut cat: Category,
) {
    let mut distance: Coordinate = getInsertLength(
        graph,
        (cat as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as Category,
    );
    let mut variance: ::core::ffi::c_double = getInsertLength_var(
        graph,
        (cat as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as Category,
    );
    if distance == -(1 as ::core::ffi::c_int) as Coordinate {
        return;
    }
    velvetFprintf(
        outfile,
        b"{LIB\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"iid:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        cat as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
    );
    velvetFprintf(
        outfile,
        b"{DST\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"mea:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        distance as ::core::ffi::c_longlong,
    );
    velvetFprintf(
        outfile,
        b"std:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        sqrt(variance) as ::core::ffi::c_longlong,
    );
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn exportAMOSMarker(
    mut outfile: *mut FILE,
    mut marker: PassageMarkerI,
    mut nodeLength: Coordinate,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut wordShift: ::core::ffi::c_int,
) {
    let mut sequenceStart: Coordinate = 0;
    let mut sequenceFinish: Coordinate = 0;
    if getStartOffset(marker) >= finish || getFinishOffset(marker) > nodeLength - start {
        return;
    }
    sequenceStart = getPassageMarkerStart(marker);
    if start > getStartOffset(marker) {
        if getPassageMarkerSequenceID(marker) > 0 as IDnum {
            sequenceStart = (sequenceStart as ::core::ffi::c_long
                + (start - getStartOffset(marker)) as ::core::ffi::c_long)
                as Coordinate;
        } else {
            sequenceStart = (sequenceStart as ::core::ffi::c_long
                - (start - getStartOffset(marker)) as ::core::ffi::c_long)
                as Coordinate;
        }
    }
    sequenceFinish = getPassageMarkerFinish(marker);
    if nodeLength - finish > getFinishOffset(marker) {
        if getPassageMarkerSequenceID(marker) > 0 as IDnum {
            sequenceFinish = (sequenceFinish as ::core::ffi::c_long
                - (nodeLength - finish - getFinishOffset(marker)) as ::core::ffi::c_long)
                as Coordinate;
        } else {
            sequenceFinish = (sequenceFinish as ::core::ffi::c_long
                + (nodeLength - finish - getFinishOffset(marker)) as ::core::ffi::c_long)
                as Coordinate;
        }
    }
    if getPassageMarkerSequenceID(marker) > 0 as IDnum {
        sequenceFinish = (sequenceFinish as ::core::ffi::c_long + wordShift as ::core::ffi::c_long)
            as Coordinate;
    } else {
        sequenceStart =
            (sequenceStart as ::core::ffi::c_long + wordShift as ::core::ffi::c_long) as Coordinate;
    }
    velvetFprintf(
        outfile,
        b"{TLE\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"src:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getAbsolutePassMarkerSeqID(marker) as ::core::ffi::c_long,
    );
    if getStartOffset(marker) > start {
        velvetFprintf(
            outfile,
            b"off:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            (getStartOffset(marker) - start) as ::core::ffi::c_longlong,
        );
    } else {
        velvetFprintf(
            outfile,
            b"off:0\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    velvetFprintf(
        outfile,
        b"clr:%lld,%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        sequenceStart as ::core::ffi::c_longlong,
        sequenceFinish as ::core::ffi::c_longlong,
    );
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn exportAMOSShortMarker(
    mut outfile: *mut FILE,
    mut marker: *mut ShortReadMarker,
    mut reads: *mut ReadSet,
    mut start: Coordinate,
    mut finish: Coordinate,
) {
    let mut offset: Coordinate =
        getShortReadMarkerPosition(marker) - getShortReadMarkerOffset(marker) as Coordinate;
    let mut sequence: *mut TightString = getTightStringInArray(
        (*reads).tSequences,
        getShortReadMarkerID(marker) - 1 as IDnum,
    );
    if getShortReadMarkerPosition(marker) == -(1 as ::core::ffi::c_int) as Coordinate {
        return;
    }
    if offset >= finish || (offset + getLength(sequence) as Coordinate) < start {
        return;
    }
    velvetFprintf(
        outfile,
        b"{TLE\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"src:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getShortReadMarkerID(marker) as ::core::ffi::c_long,
    );
    velvetFprintf(
        outfile,
        b"off:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        (offset - start) as ::core::ffi::c_longlong,
    );
    velvetFprintf(
        outfile,
        b"clr:0,%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        getLength(sequence) as ::core::ffi::c_longlong,
    );
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn exportAMOSReverseShortMarker(
    mut outfile: *mut FILE,
    mut marker: *mut ShortReadMarker,
    mut nodeLength: Coordinate,
    mut wordShift: ::core::ffi::c_int,
    mut reads: *mut ReadSet,
    mut start: Coordinate,
    mut finish: Coordinate,
) {
    let mut sequence: *mut TightString = getTightStringInArray(
        (*reads).tSequences,
        getShortReadMarkerID(marker) - 1 as IDnum,
    );
    let mut offset: Coordinate = nodeLength - getShortReadMarkerPosition(marker)
        + getShortReadMarkerOffset(marker) as Coordinate
        - getLength(sequence) as Coordinate
        + wordShift as Coordinate;
    if getShortReadMarkerPosition(marker) == -(1 as ::core::ffi::c_int) as Coordinate {
        return;
    }
    if offset >= finish || (offset + getLength(sequence) as Coordinate) < start {
        return;
    }
    velvetFprintf(
        outfile,
        b"{TLE\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"src:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getShortReadMarkerID(marker) as ::core::ffi::c_long,
    );
    velvetFprintf(
        outfile,
        b"off:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        (offset - start) as ::core::ffi::c_longlong,
    );
    velvetFprintf(
        outfile,
        b"clr:%lld,0\n\0" as *const u8 as *const ::core::ffi::c_char,
        getLength(sequence) as ::core::ffi::c_longlong,
    );
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn exportAMOSContig(
    mut outfile: *mut FILE,
    mut reads: *mut ReadSet,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut contigStart: Coordinate,
    mut contigFinish: Coordinate,
    mut iid: IDnum,
    mut internalIndex: IDnum,
) {
    let mut start: Coordinate = 0;
    let mut str: [::core::ffi::c_char; 100] = [0; 100];
    let mut marker: PassageMarkerI = 0;
    let mut shortMarkerArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: Coordinate = 0;
    let mut maxIndex: Coordinate = 0;
    let mut wordShift: ::core::ffi::c_int = getWordLength(graph) - 1 as ::core::ffi::c_int;
    let mut string: *mut ::core::ffi::c_char =
        expandNodeFragment(node, contigStart, contigFinish, getWordLength(graph));
    let mut length: Coordinate = contigFinish - contigStart + wordShift as Coordinate;
    velvetFprintf(
        outfile,
        b"{CTG\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"iid:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        iid as ::core::ffi::c_long,
    );
    velvetFprintf(
        outfile,
        b"eid:%li-%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeID(node) as ::core::ffi::c_long,
        internalIndex as ::core::ffi::c_long,
    );
    velvetFprintf(
        outfile,
        b"seq:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    start = 0 as Coordinate;
    while start <= length {
        strncpy(
            &raw mut str as *mut ::core::ffi::c_char,
            string.offset(start as isize) as *mut ::core::ffi::c_char,
            60 as size_t,
        );
        str[60 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        velvetFprintf(
            outfile,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        start = (start as ::core::ffi::c_long + 60 as ::core::ffi::c_long) as Coordinate;
    }
    velvetFprintf(outfile, b".\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(
        outfile,
        b"qlt:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    start = 0 as Coordinate;
    while start <= length {
        strncpy(
            &raw mut str as *mut ::core::ffi::c_char,
            string.offset(start as isize) as *mut ::core::ffi::c_char,
            60 as size_t,
        );
        str[60 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        velvetFprintf(
            outfile,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        start = (start as ::core::ffi::c_long + 60 as ::core::ffi::c_long) as Coordinate;
    }
    velvetFprintf(outfile, b".\n\0" as *const u8 as *const ::core::ffi::c_char);
    free(string as *mut ::core::ffi::c_void);
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        exportAMOSMarker(
            outfile,
            marker,
            getNodeLength(node),
            contigStart,
            contigFinish,
            wordShift,
        );
        marker = getNextInNode(marker);
    }
    if readStartsAreActivated(graph) != 0 {
        shortMarkerArray = getNodeReads(node, graph);
        maxIndex = getNodeReadCount(node, graph) as Coordinate;
        index = 0 as Coordinate;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(shortMarkerArray, index as IDnum);
            exportAMOSShortMarker(outfile, shortMarker, reads, contigStart, contigFinish);
            index += 1;
        }
        shortMarkerArray = getNodeReads(getTwinNode(node), graph);
        maxIndex = getNodeReadCount(getTwinNode(node), graph) as Coordinate;
        index = 0 as Coordinate;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(shortMarkerArray, index as IDnum);
            exportAMOSReverseShortMarker(
                outfile,
                shortMarker,
                getNodeLength(node),
                wordShift,
                reads,
                contigStart,
                contigFinish,
            );
            index += 1;
        }
    }
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn exportAMOSNode(
    mut outfile: *mut FILE,
    mut reads: *mut ReadSet,
    mut node: *mut Node,
    mut graph: *mut Graph,
) {
    let mut start: Coordinate = 0 as Coordinate;
    let mut finish: Coordinate = 0;
    let mut gap: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut smallIndex: IDnum = 0 as IDnum;
    static mut iid: IDnum = 1 as IDnum;
    let mut contigIndex: IDnum = iid;
    let mut wordShift: ::core::ffi::c_int = getWordLength(graph) - 1 as ::core::ffi::c_int;
    gap = getGap(node, graph);
    while !gap.is_null() {
        finish = getGapStart(gap);
        let fresh9 = iid;
        iid = iid + 1;
        let fresh10 = smallIndex;
        smallIndex = smallIndex + 1;
        exportAMOSContig(outfile, reads, node, graph, start, finish, fresh9, fresh10);
        start = getGapFinish(gap);
        gap = getNextGap(gap);
    }
    finish = getNodeLength(node);
    let fresh11 = iid;
    iid = iid + 1;
    exportAMOSContig(
        outfile, reads, node, graph, start, finish, fresh11, smallIndex,
    );
    if getGap(node, graph).is_null() {
        return;
    }
    start = 0 as Coordinate;
    velvetFprintf(
        outfile,
        b"{SCF\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"eid:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeID(node) as ::core::ffi::c_long,
    );
    gap = getGap(node, graph);
    while !gap.is_null() {
        finish = getGapStart(gap);
        velvetFprintf(
            outfile,
            b"{TLE\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        velvetFprintf(
            outfile,
            b"off:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            start as ::core::ffi::c_longlong,
        );
        velvetFprintf(
            outfile,
            b"clr:0,%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            (finish - start) as ::core::ffi::c_longlong + wordShift as ::core::ffi::c_longlong,
        );
        let fresh12 = contigIndex;
        contigIndex = contigIndex + 1;
        velvetFprintf(
            outfile,
            b"src:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
            fresh12 as ::core::ffi::c_long,
        );
        velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        start = getGapFinish(gap);
        gap = getNextGap(gap);
    }
    finish = getNodeLength(node);
    velvetFprintf(
        outfile,
        b"{TLE\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"off:%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        start as ::core::ffi::c_longlong,
    );
    velvetFprintf(
        outfile,
        b"clr:0,%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        (finish - start) as ::core::ffi::c_longlong,
    );
    let fresh13 = contigIndex;
    contigIndex = contigIndex + 1;
    velvetFprintf(
        outfile,
        b"src:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        fresh13 as ::core::ffi::c_long,
    );
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn exportAMOSRead(
    mut outfile: *mut FILE,
    mut tString: *mut TightString,
    mut index: IDnum,
    mut frg_index: IDnum,
) {
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut str: [::core::ffi::c_char; 100] = [0; 100];
    velvetFprintf(
        outfile,
        b"{RED\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        outfile,
        b"iid:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        index as ::core::ffi::c_long,
    );
    velvetFprintf(
        outfile,
        b"eid:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        index as ::core::ffi::c_long,
    );
    if frg_index > 0 as IDnum {
        velvetFprintf(
            outfile,
            b"frg:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
            frg_index as ::core::ffi::c_long,
        );
    }
    velvetFprintf(
        outfile,
        b"seq:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    start = 0 as Coordinate;
    while start <= getLength(tString) as Coordinate {
        finish = start + 60 as Coordinate;
        readTightStringFragment(
            tString,
            start,
            finish,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        velvetFprintf(
            outfile,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        start = finish;
    }
    velvetFprintf(outfile, b".\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(
        outfile,
        b"qlt:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    start = 0 as Coordinate;
    while start <= getLength(tString) as Coordinate {
        finish = start + 60 as Coordinate;
        readTightStringFragment(
            tString,
            start,
            finish,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        velvetFprintf(
            outfile,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        start = finish;
    }
    velvetFprintf(outfile, b".\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn exportAMOSContigs(
    mut filename: *mut ::core::ffi::c_char,
    mut graph: *mut Graph,
    mut cutoff_length: Coordinate,
    mut reads: *mut ReadSet,
) {
    let mut index: IDnum = 0;
    let mut cat: Category = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    velvetLog(
        b"Writing into AMOS file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if outfile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not write to AMOS file %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    cat = 0 as Category;
    while cat as ::core::ffi::c_int <= CATEGORIES {
        exportAMOSLib(outfile, graph, cat);
        cat += 1;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*reads).readCount {
        if *(*reads).categories.offset((index - 1 as IDnum) as isize) as ::core::ffi::c_int
            % 2 as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
            && getInsertLength(
                graph,
                *(*reads).categories.offset((index - 1 as IDnum) as isize),
            ) >= 0 as Coordinate
        {
            velvetFprintf(
                outfile,
                b"{FRG\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            velvetFprintf(
                outfile,
                b"lib:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                *(*reads).categories.offset((index - 1 as IDnum) as isize) as ::core::ffi::c_int
                    / 2 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int,
            );
            velvetFprintf(
                outfile,
                b"rds:%li,%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                index as ::core::ffi::c_long,
                index as ::core::ffi::c_long + 1 as ::core::ffi::c_long,
            );
            velvetFprintf(
                outfile,
                b"eid:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                index as ::core::ffi::c_long,
            );
            velvetFprintf(
                outfile,
                b"iid:%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                index as ::core::ffi::c_long,
            );
            velvetFprintf(
                outfile,
                b"typ:I\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            velvetFprintf(outfile, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
            index += 1;
        }
        index += 1;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*reads).readCount {
        if *(*reads).categories.offset((index - 1 as IDnum) as isize) as ::core::ffi::c_int
            % 2 as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
            && getInsertLength(
                graph,
                *(*reads).categories.offset((index - 1 as IDnum) as isize),
            ) >= 0 as Coordinate
        {
            exportAMOSRead(
                outfile,
                getTightStringInArray((*reads).tSequences, index - 1 as IDnum),
                index,
                index,
            );
            index += 1;
            exportAMOSRead(
                outfile,
                getTightStringInArray((*reads).tSequences, index - 1 as IDnum),
                index,
                index - 1 as IDnum,
            );
        } else {
            exportAMOSRead(
                outfile,
                getTightStringInArray((*reads).tSequences, index - 1 as IDnum),
                index,
                -(1 as IDnum),
            );
        }
        index += 1;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            if getNodeLength(node) >= cutoff_length {
                exportAMOSNode(outfile, reads, node, graph);
            }
        }
        index += 1;
    }
    fclose(outfile);
}
#[no_mangle]
pub unsafe extern "C" fn totalAssemblyLength(mut graph: *mut Graph) -> Coordinate {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut total: Coordinate = 0 as Coordinate;
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            total = (total as ::core::ffi::c_long + getNodeLength(node) as ::core::ffi::c_long)
                as Coordinate;
        }
        index += 1;
    }
    return total;
}
#[no_mangle]
pub unsafe extern "C" fn usedReads(
    mut graph: *mut Graph,
    mut minContigLength: Coordinate,
) -> IDnum {
    let mut res: IDnum = 0 as IDnum;
    let mut used: *mut boolean = callocOrExit3(
        (sequenceCount(graph) + 1 as IDnum) as size_t,
        ::core::mem::size_of::<boolean>() as size_t,
        b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut boolean;
    let mut nodeID: IDnum = 0;
    let mut readID: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut shortReadArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadCount: IDnum = 0;
    let mut shortReadIndex: IDnum = 0;
    nodeID = 1 as ::core::ffi::c_int as IDnum;
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        if !(node.is_null() || getNodeLength(node) < minContigLength) {
            marker = getMarker(node);
            while marker != NULL_IDX as PassageMarkerI {
                readID = getPassageMarkerSequenceID(marker);
                if readID < 0 as IDnum {
                    readID = -readID;
                }
                *used.offset(readID as isize) = true_0 as boolean;
                marker = getNextInNode(marker);
            }
            if !(readStartsAreActivated(graph) == 0) {
                shortReadArray = getNodeReads(node, graph);
                shortReadCount = getNodeReadCount(node, graph);
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
                shortReadArray = getNodeReads(getTwinNode(node), graph);
                shortReadCount = getNodeReadCount(getTwinNode(node), graph);
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
            }
        }
        nodeID += 1;
    }
    readID = 1 as ::core::ffi::c_int as IDnum;
    while readID <= sequenceCount(graph) {
        if *used.offset(readID as isize) != 0 {
            res += 1;
        }
        readID += 1;
    }
    free(used as *mut ::core::ffi::c_void);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn logFinalStats(
    mut graph: *mut Graph,
    mut minContigKmerLength: Coordinate,
    mut directory: *mut ::core::ffi::c_char,
) {
    let mut logFilename: *mut ::core::ffi::c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut statsLine: *mut ::core::ffi::c_char = mallocOrExit3(
        5000 as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut logFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    strcpy(logFilename, directory);
    strcat(
        logFilename,
        b"/Log\0" as *const u8 as *const ::core::ffi::c_char,
    );
    logFile = fopen(
        logFilename,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if logFile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not write to %s\0" as *const u8 as *const ::core::ffi::c_char,
            logFilename,
        );
    }
    sprintf(
        statsLine,
        b"Final graph has %ld nodes and n50 of %lld, max %lld, total %lld, using %ld/%ld reads\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        nodeCount(graph) as ::core::ffi::c_long,
        n50(graph) as ::core::ffi::c_longlong,
        maxLength(graph) as ::core::ffi::c_longlong,
        totalAssemblyLength(graph) as ::core::ffi::c_longlong,
        usedReads(graph, minContigKmerLength) as ::core::ffi::c_long,
        sequenceCount(graph) as ::core::ffi::c_long,
    );
    velvetFprintf(
        logFile,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        statsLine,
    );
    velvetFprintf(
        stdout,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        statsLine,
    );
    fclose(logFile);
    free(logFilename as *mut ::core::ffi::c_void);
    free(statsLine as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn exportUnusedReads(
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut minContigKmerLength: Coordinate,
    mut directory: *mut ::core::ffi::c_char,
) {
    let mut outFilename: *mut ::core::ffi::c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut used: *mut boolean = callocOrExit3(
        (sequenceCount(graph) + 1 as IDnum) as size_t,
        ::core::mem::size_of::<boolean>() as size_t,
        b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut boolean;
    let mut nodeID: IDnum = 0;
    let mut readID: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut shortReadArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadCount: IDnum = 0;
    let mut shortReadIndex: IDnum = 0;
    strcpy(outFilename, directory);
    strcat(
        outFilename,
        b"/UnusedReads.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    outfile = fopen(
        outFilename,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetLog(
        b"Printing unused reads into %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        outFilename,
    );
    nodeID = 1 as ::core::ffi::c_int as IDnum;
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        if !(node.is_null() || getNodeLength(node) < minContigKmerLength) {
            marker = getMarker(node);
            while marker != NULL_IDX as PassageMarkerI {
                readID = getPassageMarkerSequenceID(marker);
                if readID < 0 as IDnum {
                    readID = -readID;
                }
                *used.offset(readID as isize) = true_0 as boolean;
                marker = getNextInNode(marker);
            }
            if !(readStartsAreActivated(graph) == 0) {
                shortReadArray = getNodeReads(node, graph);
                shortReadCount = getNodeReadCount(node, graph);
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
                shortReadArray = getNodeReads(getTwinNode(node), graph);
                shortReadCount = getNodeReadCount(getTwinNode(node), graph);
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
            }
        }
        nodeID += 1;
    }
    readID = 1 as ::core::ffi::c_int as IDnum;
    while readID <= sequenceCount(graph) {
        if *used.offset(readID as isize) == 0 {
            exportTightString(
                outfile,
                getTightStringInArray((*reads).tSequences, readID - 1 as IDnum),
                readID,
            );
        }
        readID += 1;
    }
    free(outFilename as *mut ::core::ffi::c_void);
    free(used as *mut ::core::ffi::c_void);
    fclose(outfile);
}
unsafe extern "C" fn getReferenceCount(mut reads: *mut ReadSet) -> IDnum {
    let mut index: IDnum = 0;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount {
        if *(*reads).categories.offset(index as isize) as ::core::ffi::c_int != REFERENCE {
            break;
        }
        index += 1;
    }
    return index;
}
unsafe extern "C" fn collectReferenceCoords(
    mut seqReadInfo: *mut SequencesReader,
    mut referenceCount: IDnum,
) -> *mut ReferenceCoord {
    let mut refCoords: *mut ReferenceCoord = callocOrExit3(
        referenceCount as size_t,
        ::core::mem::size_of::<ReferenceCoord>() as size_t,
        b"ReferenceCoord\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ReferenceCoord;
    let mut refIndex: IDnum = 0 as IDnum;
    if (*seqReadInfo).m_bIsBinary != 0 {
        velvetLog(
            b"Creating placeholder reference headers\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        loop {
            (*refCoords.offset(refIndex as isize)).name = callocOrExit3(
                (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                    .wrapping_add(20 as size_t),
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                b"char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_char;
            sprintf(
                (*refCoords.offset(refIndex as isize)).name,
                b"PLACEHLDR.%ld PLACEHOLDER000\0" as *const u8 as *const ::core::ffi::c_char,
                refIndex as int64_t + 1 as int64_t,
            );
            (*refCoords.offset(refIndex as isize)).start = 1 as ::core::ffi::c_int as IDnum;
            (*refCoords.offset(refIndex as isize)).finish = -(1 as ::core::ffi::c_int) as IDnum;
            (*refCoords.offset(refIndex as isize)).positive_strand = true_0 as boolean;
            refIndex += 1;
            if !(refIndex < referenceCount) {
                break;
            }
        }
    } else {
        let mut file: *mut FILE = fopen(
            (*seqReadInfo).m_seqFilename,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
        let mut name: [::core::ffi::c_char; 5000] = [0; 5000];
        let mut start: Coordinate = 0;
        let mut finish: Coordinate = 0;
        let mut longlongvar: ::core::ffi::c_longlong = 0;
        let mut i: ::core::ffi::c_int = 0;
        while !fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file).is_null() {
            if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32) {
                continue;
            }
            if !strchr(&raw mut line as *mut ::core::ffi::c_char, ':' as i32).is_null() {
                sscanf(
                    strtok(
                        &raw mut line as *mut ::core::ffi::c_char,
                        b":-\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    b">%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut name as *mut ::core::ffi::c_char,
                );
                sscanf(
                    strtok(
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        b":-\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut longlongvar,
                );
                start = longlongvar as Coordinate;
                sscanf(
                    strtok(
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        b":-\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut longlongvar,
                );
                finish = longlongvar as Coordinate;
                (*refCoords.offset(refIndex as isize)).name = callocOrExit3(
                    strlen(&raw mut name as *mut ::core::ffi::c_char).wrapping_add(1 as size_t),
                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    b"char\0" as *const u8 as *const ::core::ffi::c_char,
                )
                    as *mut ::core::ffi::c_char;
                if start <= finish {
                    strcpy(
                        (*refCoords.offset(refIndex as isize)).name,
                        &raw mut name as *mut ::core::ffi::c_char,
                    );
                    (*refCoords.offset(refIndex as isize)).start = start as IDnum;
                    (*refCoords.offset(refIndex as isize)).finish = finish as IDnum;
                    (*refCoords.offset(refIndex as isize)).positive_strand = true_0 as boolean;
                } else {
                    strcpy(
                        (*refCoords.offset(refIndex as isize)).name,
                        &raw mut name as *mut ::core::ffi::c_char,
                    );
                    (*refCoords.offset(refIndex as isize)).start = finish as IDnum;
                    (*refCoords.offset(refIndex as isize)).finish = start as IDnum;
                    (*refCoords.offset(refIndex as isize)).positive_strand = false_0 as boolean;
                }
            } else {
                i = strlen(&raw mut line as *mut ::core::ffi::c_char).wrapping_sub(1 as size_t)
                    as ::core::ffi::c_int;
                while i >= 0 as ::core::ffi::c_int
                    && (line[i as usize] as ::core::ffi::c_int == '\n' as i32
                        || line[i as usize] as ::core::ffi::c_int == '\r' as i32)
                {
                    line[i as usize] = '\0' as i32 as ::core::ffi::c_char;
                    i -= 1;
                }
                strcpy(
                    &raw mut name as *mut ::core::ffi::c_char,
                    (&raw mut line as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                );
                (*refCoords.offset(refIndex as isize)).name = callocOrExit3(
                    strlen(&raw mut name as *mut ::core::ffi::c_char).wrapping_add(1 as size_t),
                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    b"char\0" as *const u8 as *const ::core::ffi::c_char,
                )
                    as *mut ::core::ffi::c_char;
                strcpy(
                    (*refCoords.offset(refIndex as isize)).name,
                    &raw mut name as *mut ::core::ffi::c_char,
                );
                (*refCoords.offset(refIndex as isize)).start = 1 as ::core::ffi::c_int as IDnum;
                (*refCoords.offset(refIndex as isize)).finish = -(1 as ::core::ffi::c_int) as IDnum;
                (*refCoords.offset(refIndex as isize)).positive_strand = true_0 as boolean;
            }
            refIndex += 1;
            if refIndex == referenceCount {
                break;
            }
        }
        fclose(file);
    }
    return refCoords;
}
unsafe extern "C" fn compareReferenceMappings(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut refMapA: *mut ReferenceMapping = A as *mut ReferenceMapping;
    let mut refMapB: *mut ReferenceMapping = B as *mut ReferenceMapping;
    if (*refMapA).start < (*refMapB).start {
        return -(1 as ::core::ffi::c_int);
    } else if (*refMapA).start == (*refMapB).start {
        return 0 as ::core::ffi::c_int;
    } else {
        return 1 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn initializeReferenceMapping(
    mut refMap: *mut ReferenceMapping,
    mut marker: PassageMarkerI,
    mut node: *mut Node,
) {
    (*refMap).start = getStartOffset(marker) as IDnum;
    (*refMap).finish = (getNodeLength(node) - getFinishOffset(marker)) as IDnum;
    (*refMap).refID = getPassageMarkerSequenceID(marker);
    (*refMap).refStart = getPassageMarkerStart(marker) as IDnum;
    (*refMap).refFinish = getPassageMarkerFinish(marker) as IDnum;
}
unsafe extern "C" fn velvetFprintfReferenceMapping(
    mut file: *mut FILE,
    mut mapping: *mut ReferenceMapping,
    mut refCoords: *mut ReferenceCoord,
    mut wordLength: ::core::ffi::c_int,
) {
    let mut refCoord: *mut ReferenceCoord = ::core::ptr::null_mut::<ReferenceCoord>();
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    if (*mapping).refID > 0 as IDnum {
        refCoord =
            refCoords.offset(((*mapping).refID - 1 as IDnum) as isize) as *mut ReferenceCoord;
    } else {
        refCoord =
            refCoords.offset((-(*mapping).refID - 1 as IDnum) as isize) as *mut ReferenceCoord;
    }
    if (*mapping).refID > 0 as IDnum {
        if (*refCoord).positive_strand != 0 {
            start = ((*refCoord).start + (*mapping).refStart) as Coordinate;
            finish = ((*refCoord).start + (*mapping).refFinish + wordLength as IDnum - 2 as IDnum)
                as Coordinate;
        } else {
            start = ((*refCoord).finish - (*mapping).refStart + wordLength as IDnum - 1 as IDnum)
                as Coordinate;
            finish = ((*refCoord).finish - (*mapping).refFinish + 1 as IDnum) as Coordinate;
        }
    } else if (*refCoord).positive_strand != 0 {
        start = ((*refCoord).start + (*mapping).refStart + wordLength as IDnum - 1 as IDnum)
            as Coordinate;
        finish = ((*refCoord).start + (*mapping).refFinish + 1 as IDnum) as Coordinate;
    } else {
        start = ((*refCoord).finish - (*mapping).refStart) as Coordinate;
        finish = ((*refCoord).finish - (*mapping).refFinish + wordLength as IDnum) as Coordinate;
    }
    velvetFprintf(
        file,
        b"%lli\t%lli\t%s\t%lli\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*mapping).start as ::core::ffi::c_longlong + 1 as ::core::ffi::c_longlong,
        (*mapping).finish as ::core::ffi::c_longlong + wordLength as ::core::ffi::c_longlong
            - 1 as ::core::ffi::c_longlong,
        (*refCoord).name,
        start as ::core::ffi::c_longlong,
        finish as ::core::ffi::c_longlong,
    );
}
unsafe extern "C" fn exportLongNodeMapping(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut reads: *mut ReadSet,
    mut refCoords: *mut ReferenceCoord,
    mut wordLength: ::core::ffi::c_int,
) {
    let mut marker: PassageMarkerI = 0;
    let mut referenceMappings: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut index: IDnum = 0;
    let mut referenceCount: IDnum = 0 as IDnum;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize)
            as ::core::ffi::c_int
            == REFERENCE
        {
            referenceCount += 1;
        }
        marker = getNextInNode(marker);
    }
    velvetFprintf(
        outfile,
        b">contig_%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeID(node) as ::core::ffi::c_long,
    );
    referenceMappings = callocOrExit3(
        referenceCount as size_t,
        ::core::mem::size_of::<ReferenceMapping>() as size_t,
        b"ReferenceMapping\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ReferenceMapping;
    referenceCount = 0 as ::core::ffi::c_int as IDnum;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize)
            as ::core::ffi::c_int
            == REFERENCE
        {
            let fresh14 = referenceCount;
            referenceCount = referenceCount + 1;
            initializeReferenceMapping(
                referenceMappings.offset(fresh14 as isize) as *mut ReferenceMapping,
                marker,
                node,
            );
        }
        marker = getNextInNode(marker);
    }
    qsort(
        referenceMappings as *mut ::core::ffi::c_void,
        referenceCount as size_t,
        ::core::mem::size_of::<ReferenceMapping>() as size_t,
        Some(
            compareReferenceMappings
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < referenceCount {
        velvetFprintfReferenceMapping(
            outfile,
            referenceMappings.offset(index as isize) as *mut ReferenceMapping,
            refCoords,
            wordLength,
        );
        index += 1;
    }
    free(referenceMappings as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn exportLongNodeMappings(
    mut filename: *mut ::core::ffi::c_char,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut minLength: Coordinate,
    mut seqReadInfo: *mut SequencesReader,
) {
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut nodeIndex: IDnum = 0;
    let mut refIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut refCoords: *mut ReferenceCoord = ::core::ptr::null_mut::<ReferenceCoord>();
    let mut referenceCount: IDnum = getReferenceCount(reads);
    if referenceCount == 0 as IDnum {
        return;
    }
    refCoords = collectReferenceCoords(seqReadInfo, referenceCount);
    outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if outfile.is_null() {
        velvetLog(
            b"Could not write into %s, sorry\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return;
    } else {
        velvetLog(
            b"Writing contigs into %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !(node.is_null() || getNodeLength(node) < minLength) {
            exportLongNodeMapping(outfile, node, reads, refCoords, getWordLength(graph));
        }
        nodeIndex += 1;
    }
    refIndex = 0 as ::core::ffi::c_int as IDnum;
    while refIndex < referenceCount {
        free((*refCoords.offset(refIndex as isize)).name as *mut ::core::ffi::c_void);
        refIndex += 1;
    }
    free(refCoords as *mut ::core::ffi::c_void);
    fclose(outfile);
}
unsafe extern "C" fn removeLowArcsFromNode(
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut cutoff: ::core::ffi::c_double,
) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut next: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if node.is_null() {
        return;
    }
    arc = getArc(node);
    while !arc.is_null() {
        next = getNextArc(arc);
        if getMultiplicity(arc) as ::core::ffi::c_double <= cutoff {
            destroyArc(arc, graph);
        }
        arc = next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn removeLowArcs(mut graph: *mut Graph, mut cutoff: ::core::ffi::c_double) {
    velvetLog(b"Removing single arcs\n\0" as *const u8 as *const ::core::ffi::c_char);
    let mut index: IDnum = 0;
    index = -nodeCount(graph);
    while index <= nodeCount(graph) {
        removeLowArcsFromNode(getNodeInGraph(graph, index), graph, cutoff);
        index += 1;
    }
    concatenateGraph(graph);
}
pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::fib::fibheap;
pub use crate::src::fib::fibheap_el;
pub use crate::src::graph::arc_st;
pub use crate::src::graph::gapMarker_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::recycleBin::recycleBin_st;
