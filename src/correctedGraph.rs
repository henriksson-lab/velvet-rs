// Rust translation of Velvet src/correctedGraph.c. See LICENSE.txt and CREDITS.txt.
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
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn destroyNode(node: *mut Node, graph_0: *mut Graph);
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getNodeInGraph(graph_0: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn arcCount(node: *mut Node) -> ::core::ffi::c_int;
    fn simpleArcCount(node: *mut Node) -> ::core::ffi::c_int;
    fn getArc(node: *mut Node) -> *mut Arc;
    fn hasSingleArc(node: *mut Node) -> boolean;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn appendDescriptors(target: *mut Node, source: *mut Node);
    fn splitNodeDescriptor(source: *mut Node, target: *mut Node, offset: Coordinate);
    fn reduceNode(node: *mut Node);
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn setMarker(node: *mut Node, marker: PassageMarkerI);
    fn markerCount(node: *mut Node) -> IDnum;
    fn getNodeReads(node: *mut Node, graph_0: *mut Graph) -> *mut ShortReadMarker;
    fn getNodeReadCount(node: *mut Node, graph_0: *mut Graph) -> IDnum;
    fn commonNodeReads(
        nodeA: *mut Node,
        nodeB: *mut Node,
        graph_0: *mut Graph,
        length: *mut IDnum,
    ) -> *mut ShortReadMarker;
    fn extractBackOfNodeReads(
        node: *mut Node,
        breakpoint: Coordinate,
        graph_0: *mut Graph,
        length: *mut IDnum,
        sourceMarker: PassageMarkerI,
        sequenceLengths_0: *mut ShortLength,
    ) -> *mut ShortReadMarker;
    fn extractFrontOfNodeReads(
        node: *mut Node,
        breakpoint: Coordinate,
        graph_0: *mut Graph,
        length: *mut IDnum,
        sourceMarker: PassageMarkerI,
        sequenceLengths_0: *mut ShortLength,
    ) -> *mut ShortReadMarker;
    fn foldSymmetricalNodeReads(node: *mut Node, graph_0: *mut Graph);
    fn spreadReadIDs(
        reads: *mut ShortReadMarker,
        readCount: IDnum,
        node: *mut Node,
        graph_0: *mut Graph,
    );
    fn injectShortReads(
        sourceArray: *mut ShortReadMarker,
        sourceLength: IDnum,
        target: *mut Node,
        graph_0: *mut Graph,
    );
    fn mergeNodeReads(target: *mut Node, source: *mut Node, graph_0: *mut Graph);
    #[cfg(not(feature = "single-coverage"))]
    fn incrementVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(feature = "single-coverage")]
    fn incrementVirtualCoverage(node: *mut Node, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn getVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    #[cfg(feature = "single-coverage")]
    fn getVirtualCoverage(node: *mut Node) -> Coordinate;
    #[cfg(not(feature = "single-coverage"))]
    fn incrementOriginalVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn getOriginalVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    fn setNodeStatus(node: *mut Node, status: boolean);
    fn setSingleNodeStatus(node: *mut Node, status: boolean);
    fn getNodeStatus(node: *mut Node) -> boolean;
    fn setUniqueness(node: *mut Node, value: boolean);
    fn getUniqueness(node: *mut Node) -> boolean;
    fn appendNodeSequence(node: *mut Node, sequence: *mut TightString, writeIndex: Coordinate);
    fn createArc(origin: *mut Node, destination: *mut Node, graph_0: *mut Graph) -> *mut Arc;
    fn createAnalogousArc(
        origin: *mut Node,
        destination: *mut Node,
        refArc: *mut Arc,
        graph_0: *mut Graph,
    );
    fn destroyArc(arc: *mut Arc, graph_0: *mut Graph);
    fn setMultiplicity(arc: *mut Arc, mult: IDnum);
    fn getMultiplicity(arc: *mut Arc) -> IDnum;
    fn getDestination(arc: *mut Arc) -> *mut Node;
    fn getArcBetweenNodes(
        origin: *mut Node,
        destination: *mut Node,
        graph_0: *mut Graph,
    ) -> *mut Arc;
    fn getNextArc(arc: *mut Arc) -> *mut Arc;
    fn activateArcLookupTable(graph_0: *mut Graph);
    fn deactivateArcLookupTable(graph_0: *mut Graph);
    fn getShortReadMarkerAtIndex(array: *mut ShortReadMarker, index: IDnum)
        -> *mut ShortReadMarker;
    fn getShortReadMarkerPosition(marker: *mut ShortReadMarker) -> Coordinate;
    fn setShortReadMarkerPosition(marker: *mut ShortReadMarker, position: Coordinate);
    fn nodeCount(graph_0: *mut Graph) -> IDnum;
    fn getWordLength(graph_0: *mut Graph) -> ::core::ffi::c_int;
    fn resetNodeStatus(graph_0: *mut Graph);
    fn readStartsAreActivated(graph_0: *mut Graph) -> boolean;
    fn newTightString(size: Coordinate) -> *mut TightString;
    fn destroyTightString(tString: *mut TightString);
    fn getLength(tString: *mut TightString) -> IDnum;
    fn getNucleotide(nucleotideIndex: Coordinate, tString: *mut TightString) -> Nucleotide;
    fn setTightStringLength(tString: *mut TightString, length: Coordinate);
    fn newDFibHeap() -> *mut DFibHeap;
    fn insertNodeIntoDHeap(heap: *mut DFibHeap, key: Time, node: *mut Node) -> *mut DFibHeapNode;
    fn replaceKeyInDHeap(heap: *mut DFibHeap, node: *mut DFibHeapNode, newKey: Time) -> Time;
    fn removeNextNodeFromDHeap(heap: *mut DFibHeap) -> *mut Node;
    fn destroyDHeap(heap: *mut DFibHeap);
    fn replaceValueInDHeap(node: *mut DFibHeapNode, newValue: *mut Node);
    fn destroyNodeInDHeap(node: *mut DFibHeapNode, heap: *mut DFibHeap)
        -> *mut ::core::ffi::c_void;
    fn getKey(node: *mut DFibHeapNode) -> Time;
    fn newFibHeap() -> *mut FibHeap;
    fn insertNodeIntoHeap(heap: *mut FibHeap, key: Coordinate, node: *mut Node)
        -> *mut FibHeapNode;
    fn removeNextNodeFromHeap(heap: *mut FibHeap) -> *mut Node;
    fn destroyHeap(heap: *mut FibHeap);
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
    fn newPassageMarkerList(
        marker: PassageMarkerI,
        next: *mut PassageMarkerList,
    ) -> *mut PassageMarkerList;
    fn deallocatePassageMarkerList(list: *mut PassageMarkerList);
    fn addPassageMarker(sequenceID: IDnum, start: Coordinate, node: *mut Node) -> PassageMarkerI;
    fn addUncertainPassageMarker(sequenceID: IDnum, node: *mut Node) -> PassageMarkerI;
    fn destroyPassageMarker(marker: PassageMarkerI);
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn extractPassageMarker(marker: PassageMarkerI);
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn getPassageMarkerSequenceID(marker: PassageMarkerI) -> IDnum;
    fn getAbsolutePassMarkerSeqID(marker: PassageMarkerI) -> IDnum;
    fn passageMarkerDirection(marker: PassageMarkerI) -> ::core::ffi::c_int;
    fn getPassageMarkerStart(marker: PassageMarkerI) -> Coordinate;
    fn setPassageMarkerStart(marker: PassageMarkerI, start: Coordinate);
    fn getPassageMarkerFinish(marker: PassageMarkerI) -> Coordinate;
    fn setPassageMarkerFinish(marker: PassageMarkerI, finish: Coordinate);
    fn getPassageMarkerLength(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn setStartOffset(marker: PassageMarkerI, offset: Coordinate);
    fn incrementStartOffset(marker: PassageMarkerI, offset: Coordinate);
    fn getFinishOffset(marker: PassageMarkerI) -> Coordinate;
    fn setFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn incrementFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn setPassageMarkerStatus(marker: PassageMarkerI, status: boolean);
    fn getPassageMarkerStatus(marker: PassageMarkerI) -> boolean;
    fn getTwinMarker(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn setNextInSequence(previous_0: PassageMarkerI, next: PassageMarkerI);
    fn getPreviousInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn setPreviousInSequence(previous_0: PassageMarkerI, next: PassageMarkerI);
    fn connectPassageMarkers(previous_0: PassageMarkerI, next: PassageMarkerI, graph_0: *mut Graph);
    fn isTerminal(marker: PassageMarkerI) -> boolean;
    fn isInitial(marker: PassageMarkerI) -> boolean;
    fn disconnectNextPassageMarker(marker: PassageMarkerI, graph_0: *mut Graph);
    fn deleteNextPassageMarker(marker: PassageMarkerI, graph_0: *mut Graph);
    fn concatenateReadStarts(nodeA: *mut Node, nodeB: *mut Node, graph_0: *mut Graph);
    fn concatenateGraph(graph_0: *mut Graph);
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
pub type uint32_t = __uint32_t;
pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Nucleotide;
pub use crate::src::globals::ShortLength;
pub use crate::src::globals::Time;

pub type Codon = ::core::ffi::c_uchar;
pub type TightString = tString_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;

pub type PassageMarkerList = passageList_st;
pub type FibHeap = fibheap;
pub type FibHeapNode = fibheap_el;
pub type DFibHeap = dfibheap;
pub type DFibHeapNode = dfibheap_el;
pub type RecycleBin = recycleBin_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct tkt_st {
    pub next: *mut Ticket,
    pub id_a: IDnum,
}
pub type Ticket = tkt_st;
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
pub const TICKET_BLOCK_SIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
static mut INDEL: Time = 0 as ::core::ffi::c_int as Time;
static mut SIM: [[Time; 4]; 4] = [
    [
        1 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
    ],
    [
        0 as ::core::ffi::c_int as Time,
        1 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
    ],
    [
        0 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
        1 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
    ],
    [
        0 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
        0 as ::core::ffi::c_int as Time,
        1 as ::core::ffi::c_int as Time,
    ],
];
static mut MAXREADLENGTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut MAXNODELENGTH: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
static mut MAXDIVERGENCE: ::core::ffi::c_double = 0.2f64;
static mut MAXGAPS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut times: *mut Time = ::core::ptr::null::<Time>() as *mut Time;
static mut previous: *mut *mut Node = ::core::ptr::null::<*mut Node>() as *mut *mut Node;
static mut dheapNodes: *mut *mut DFibHeapNode =
    ::core::ptr::null::<*mut DFibHeapNode>() as *mut *mut DFibHeapNode;
static mut dheap: *mut DFibHeap = ::core::ptr::null::<DFibHeap>() as *mut DFibHeap;
static mut fastSequence: *mut TightString = ::core::ptr::null::<TightString>() as *mut TightString;
static mut slowSequence: *mut TightString = ::core::ptr::null::<TightString>() as *mut TightString;
static mut activeNode: *mut Node = ::core::ptr::null::<Node>() as *mut Node;
static mut startingNode: *mut Node = ::core::ptr::null::<Node>() as *mut Node;
static mut WORDLENGTH: ::core::ffi::c_int = 0;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut dbgCounter: IDnum = 0;
static mut fastPath: PassageMarkerI = 0;
static mut slowPath: PassageMarkerI = 0;
static mut eligibleStartingPoints: *mut IDnum = ::core::ptr::null::<IDnum>() as *mut IDnum;
static mut Fmatrix: *mut *mut ::core::ffi::c_double =
    ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
static mut slowToFastMapping: *mut Coordinate =
    ::core::ptr::null::<Coordinate>() as *mut Coordinate;
static mut fastToSlowMapping: *mut Coordinate =
    ::core::ptr::null::<Coordinate>() as *mut Coordinate;
static mut ticketMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
static mut todoLists: *mut *mut Ticket = ::core::ptr::null::<*mut Ticket>() as *mut *mut Ticket;
static mut todo: *mut *mut Ticket = ::core::ptr::null::<*mut Ticket>() as *mut *mut Ticket;
static mut done: *mut Ticket = ::core::ptr::null::<Ticket>() as *mut Ticket;
static mut progressStatus: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut sequenceLengths: *mut ShortLength =
    ::core::ptr::null::<ShortLength>() as *mut ShortLength;
static mut sequenceCategories: *mut Category = ::core::ptr::null::<Category>() as *mut Category;
unsafe extern "C" fn setNodeTime(mut node: *mut Node, mut time: Time) {
    *times.offset((getNodeID(node) + nodeCount(graph)) as isize) = time;
}
unsafe extern "C" fn getNodeTime(mut node: *mut Node) -> Time {
    return *times.offset((getNodeID(node) + nodeCount(graph)) as isize);
}
unsafe extern "C" fn setNodePrevious(mut previousNode: *mut Node, mut node: *mut Node) {
    let ref mut fresh6 = *previous.offset((getNodeID(node) + nodeCount(graph)) as isize);
    *fresh6 = previousNode;
}
unsafe extern "C" fn getNodePrevious(mut node: *mut Node) -> *mut Node {
    return *previous.offset((getNodeID(node) + nodeCount(graph)) as isize);
}
unsafe extern "C" fn setNodeDHeapNode(mut node: *mut Node, mut dheapNode: *mut DFibHeapNode) {
    let ref mut fresh7 = *dheapNodes.offset((getNodeID(node) + nodeCount(graph)) as isize);
    *fresh7 = dheapNode;
}
unsafe extern "C" fn getNodeDHeapNode(mut node: *mut Node) -> *mut DFibHeapNode {
    return *dheapNodes.offset((getNodeID(node) + nodeCount(graph)) as isize);
}
unsafe extern "C" fn newTicket() -> *mut Ticket {
    if ticketMemory.is_null() {
        ticketMemory = newRecycleBin(
            ::core::mem::size_of::<Ticket>() as size_t,
            TICKET_BLOCK_SIZE,
        );
    }
    return allocatePointer(ticketMemory) as *mut Ticket;
}
unsafe extern "C" fn isPreviousToNode(mut previous_0: *mut Node, mut target: *mut Node) -> boolean {
    let mut currentNode: *mut Node = target;
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut targetTime: Time = getNodeTime(target);
    loop {
        if currentNode == previous_0 {
            return true_0 as boolean;
        }
        if currentNode == previousNode {
            return false_0 as boolean;
        }
        if getNodeTime(currentNode) != targetTime {
            return false_0 as boolean;
        }
        previousNode = currentNode;
        currentNode = getNodePrevious(currentNode);
    }
}
unsafe extern "C" fn concatenateCommonTodoLists(mut nodeA: *mut Node, mut nodeB: *mut Node) {
    let mut listA: *mut *mut Ticket = todoLists.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(nodeA)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut *mut Ticket;
    let mut listB: *mut *mut Ticket = todoLists.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(nodeB)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut *mut Ticket;
    let mut head: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut tail: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut tmp: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut idA: IDnum = 0;
    let mut idB: IDnum = 0;
    let mut targetID: IDnum = getNodeID(nodeA);
    let mut indexA: IDnum = 0;
    let mut indexB: IDnum = 0;
    let mut nodes: IDnum = nodeCount(graph);
    if (*listB).is_null() {
        return;
    }
    if (*listA).is_null() {
        *listA = *listB;
        *listB = ::core::ptr::null_mut::<Ticket>();
        return;
    }
    while !(*listA).is_null() && !(*listB).is_null() {
        idA = (**listA).id_a;
        idB = (**listB).id_a;
        indexA = idA + nodes;
        indexB = idB + nodes;
        if *previous.offset(indexA as isize) == nodeA {
            tmp = *listA;
            *listA = (**listA).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else if idB == targetID || *previous.offset(indexB as isize) == nodeA {
            tmp = *listB;
            *listB = (**listB).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else {
            if idA > idB {
                tmp = *listB;
                *listB = (**listB).next;
            } else if idA < idB {
                tmp = *listA;
                *listA = (**listA).next;
            } else {
                tmp = *listB;
                *listB = (**listB).next;
                deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
                tmp = *listA;
                *listA = (**listA).next;
            }
            if tail.is_null() {
                tail = tmp;
                head = tail;
            } else {
                (*tail).next = tmp;
                tail = (*tail).next;
            }
        }
    }
    while !(*listA).is_null() {
        idA = (**listA).id_a;
        indexA = idA + nodes;
        if *previous.offset(indexA as isize) == nodeA {
            tmp = *listA;
            *listA = (**listA).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else if !tail.is_null() {
            (*tail).next = *listA;
            *listA = (**listA).next;
            tail = (*tail).next;
        } else {
            head = *listA;
            *listA = (**listA).next;
            tail = head;
        }
    }
    while !(*listB).is_null() {
        idB = (**listB).id_a;
        indexB = idB + nodes;
        if idB == targetID || *previous.offset(indexB as isize) == nodeA {
            tmp = *listB;
            *listB = (**listB).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else if !tail.is_null() {
            (*tail).next = *listB;
            *listB = (**listB).next;
            tail = (*tail).next;
        } else {
            head = *listB;
            *listB = (**listB).next;
            tail = head;
        }
    }
    if !tail.is_null() {
        (*tail).next = ::core::ptr::null_mut::<Ticket>();
    }
    *listA = head;
    *listB = ::core::ptr::null_mut::<Ticket>();
}
unsafe extern "C" fn concatenateTodoListIntoActive(mut nodeB: *mut Node) {
    let mut listB: *mut *mut Ticket = todoLists.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(nodeB)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut *mut Ticket;
    let mut head: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut tail: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut tmp: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut nodes: IDnum = nodeCount(graph);
    let mut idA: IDnum = 0;
    let mut idB: IDnum = 0;
    let mut activeID: IDnum = getNodeID(activeNode);
    let mut indexB: IDnum = 0;
    let mut indexA: IDnum = 0;
    if (*listB).is_null() {
        return;
    }
    if (*todo).is_null() {
        *todo = *listB;
        *listB = ::core::ptr::null_mut::<Ticket>();
        return;
    }
    while !(*todo).is_null() && !(*listB).is_null() {
        idA = (**todo).id_a;
        idB = (**listB).id_a;
        indexA = idA + nodes;
        indexB = idB + nodes;
        if *previous.offset(indexA as isize) == activeNode
            || *progressStatus.offset(indexA as isize) as ::core::ffi::c_int != 0
        {
            tmp = *todo;
            *todo = (**todo).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else if idB == activeID
            || *previous.offset(indexB as isize) == activeNode
            || *progressStatus.offset(indexB as isize) as ::core::ffi::c_int != 0
        {
            tmp = *listB;
            *listB = (**listB).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else {
            if idA > idB {
                tmp = *listB;
                *listB = (**listB).next;
            } else if idA < idB {
                tmp = *todo;
                *todo = (**todo).next;
            } else {
                tmp = *listB;
                *listB = (**listB).next;
                deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
                tmp = *todo;
                *todo = (**todo).next;
            }
            if tail.is_null() {
                tail = tmp;
                head = tail;
            } else {
                (*tail).next = tmp;
                tail = tmp;
            }
        }
    }
    while !(*todo).is_null() {
        idA = (**todo).id_a;
        indexA = idA + nodes;
        if *previous.offset(indexA as isize) == activeNode
            || *progressStatus.offset(indexA as isize) as ::core::ffi::c_int != 0
        {
            tmp = *todo;
            *todo = (**todo).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else if !tail.is_null() {
            (*tail).next = *todo;
            *todo = (**todo).next;
            tail = (*tail).next;
        } else {
            head = *todo;
            *todo = (**todo).next;
            tail = head;
        }
    }
    while !(*listB).is_null() {
        idB = (**listB).id_a;
        indexB = idB + nodes;
        if idB == activeID
            || *previous.offset(indexB as isize) == activeNode
            || *progressStatus.offset(indexB as isize) as ::core::ffi::c_int != 0
        {
            tmp = *listB;
            *listB = (**listB).next;
            deallocatePointer(ticketMemory, tmp as *mut ::core::ffi::c_void);
        } else if !tail.is_null() {
            (*tail).next = *listB;
            *listB = (**listB).next;
            tail = (*tail).next;
        } else {
            head = *listB;
            *listB = (**listB).next;
            tail = head;
        }
    }
    if !tail.is_null() {
        (*tail).next = ::core::ptr::null_mut::<Ticket>();
    }
    *todo = head;
    *listB = ::core::ptr::null_mut::<Ticket>();
}
unsafe extern "C" fn concatenateTodoLists(mut nodeA: *mut Node, mut nodeB: *mut Node) {
    if nodeA == activeNode {
        concatenateTodoListIntoActive(nodeB);
    } else {
        concatenateCommonTodoLists(nodeA, nodeB);
    };
}
unsafe extern "C" fn nextTodoTicket() -> IDnum {
    let mut tkt: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut index: IDnum = 0;
    while !(*todo).is_null() {
        tkt = *todo;
        *todo = (*tkt).next;
        index = (*tkt).id_a + nodeCount(graph);
        if *previous.offset(index as isize) == activeNode {
            deallocatePointer(ticketMemory, tkt as *mut ::core::ffi::c_void);
        } else {
            *progressStatus.offset(index as isize) = true_0 as boolean;
            (*tkt).next = done;
            done = tkt;
            return (*tkt).id_a;
        }
    }
    return 0 as IDnum;
}
unsafe extern "C" fn freeDoneTickets() {
    let mut tkt: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut nodes: IDnum = nodeCount(graph);
    while !done.is_null() {
        tkt = done;
        done = (*tkt).next;
        *progressStatus.offset(((*tkt).id_a + nodes) as isize) = false_0 as boolean;
        deallocatePointer(ticketMemory, tkt as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn updateNodeStatus(mut node: *mut Node) {
    let mut heap: *mut FibHeap = newFibHeap();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut currentNode: *mut Node = node;
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    setNodeStatus(currentNode, true_0 as boolean);
    while !currentNode.is_null() {
        arc = getArc(currentNode);
        while !arc.is_null() {
            destination = getDestination(arc);
            if getNodeStatus(destination) as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
                setNodeStatus(destination, true_0 as boolean);
                insertNodeIntoHeap(heap, getNodeID(destination) as Coordinate, destination);
            }
            arc = getNextArc(arc);
        }
        currentNode = removeNextNodeFromHeap(heap);
    }
    destroyHeap(heap);
}
unsafe extern "C" fn determineEligibleStartingPoints() {
    let mut nodeIndex: IDnum = 0;
    let mut maxmult: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut counter: IDnum = 0 as IDnum;
    let mut heap: *mut FibHeap = newFibHeap();
    velvetLog(
        b"Determining eligible starting points\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            maxmult = 0 as ::core::ffi::c_int as IDnum;
            arc = getArc(node);
            while !arc.is_null() {
                if getMultiplicity(arc) > maxmult {
                    maxmult = getMultiplicity(arc);
                }
                arc = getNextArc(arc);
            }
            insertNodeIntoHeap(heap, -maxmult as Coordinate, node);
            node = getNodeInGraph(graph, -nodeIndex);
            maxmult = 0 as ::core::ffi::c_int as IDnum;
            arc = getArc(node);
            while !arc.is_null() {
                if getMultiplicity(arc) > maxmult {
                    maxmult = getMultiplicity(arc);
                }
                arc = getNextArc(arc);
            }
            insertNodeIntoHeap(heap, -maxmult as Coordinate, node);
        }
        nodeIndex += 1;
    }
    loop {
        node = removeNextNodeFromHeap(heap);
        if node.is_null() {
            break;
        }
        let fresh8 = counter;
        counter = counter + 1;
        *eligibleStartingPoints.offset(fresh8 as isize) = getNodeID(node);
    }
    destroyHeap(heap);
    velvetLog(b"Done listing starting nodes\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn nextStartingPoint() -> *mut Node {
    static mut counter: IDnum = 0 as IDnum;
    let mut result: *mut Node = ::core::ptr::null_mut::<Node>();
    while result.is_null() || getNodeStatus(result) as ::core::ffi::c_int > 0 as ::core::ffi::c_int
    {
        if counter >= nodeCount(graph) * 2 as IDnum {
            return ::core::ptr::null_mut::<Node>();
        }
        let fresh9 = counter;
        counter = counter + 1;
        result = getNodeInGraph(graph, *eligibleStartingPoints.offset(fresh9 as isize));
    }
    return result;
}
unsafe extern "C" fn extractSequence(
    mut path: PassageMarkerI,
    mut sequence: *mut TightString,
) -> boolean {
    let mut marker: PassageMarkerI = 0;
    let mut seqLength: Coordinate = 0 as Coordinate;
    let mut writeIndex: Coordinate = 0 as Coordinate;
    marker = getNextInSequence(path);
    while isTerminal(marker) == 0 {
        seqLength = (seqLength as ::core::ffi::c_long
            + getNodeLength(getNode(marker)) as ::core::ffi::c_long)
            as Coordinate;
        marker = getNextInSequence(marker);
    }
    if seqLength > MAXREADLENGTH as Coordinate {
        return false_0 as boolean;
    } else {
        setTightStringLength(sequence, seqLength);
    }
    marker = getNextInSequence(path);
    while isTerminal(marker) == 0 {
        appendNodeSequence(getNode(marker), sequence, writeIndex);
        writeIndex = (writeIndex as ::core::ffi::c_long
            + getNodeLength(getNode(marker)) as ::core::ffi::c_long)
            as Coordinate;
        marker = getNextInSequence(marker);
    }
    return true_0 as boolean;
}
unsafe extern "C" fn max(mut A: Time, mut B: Time, mut C: Time) -> Time {
    if A >= B && A >= C {
        return A;
    } else if B >= C {
        return B;
    } else {
        return C;
    };
}
unsafe extern "C" fn compareSequences(
    mut sequence1: *mut TightString,
    mut sequence2: *mut TightString,
) -> boolean {
    let mut i: Coordinate = 0;
    let mut j: Coordinate = 0;
    let mut length1: Coordinate = getLength(sequence1) as Coordinate;
    let mut length2: Coordinate = getLength(sequence2) as Coordinate;
    let mut maxLength: Coordinate = 0;
    let mut Choice1: Time = 0.;
    let mut Choice2: Time = 0.;
    let mut Choice3: Time = 0.;
    let mut maxScore: Time = 0.;
    if length1 == 0 as Coordinate || length2 == 0 as Coordinate {
        return false_0 as boolean;
    }
    maxLength = if length1 > length2 { length1 } else { length2 };
    if length1 < WORDLENGTH as Coordinate || length2 < WORDLENGTH as Coordinate {
        if maxLength - length1 > MAXGAPS as Coordinate
            || maxLength - length2 > MAXGAPS as Coordinate
        {
            return false_0 as boolean;
        }
        if WORDLENGTH as Coordinate - length1 > MAXGAPS as Coordinate
            || WORDLENGTH as Coordinate - length2 > MAXGAPS as Coordinate
        {
            return false_0 as boolean;
        }
    }
    i = 0 as Coordinate;
    while i <= length1 {
        *(*Fmatrix.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
            0 as ::core::ffi::c_int as ::core::ffi::c_double;
        i += 1;
    }
    j = 0 as Coordinate;
    while j <= length2 {
        *(*Fmatrix.offset(0 as ::core::ffi::c_int as isize)).offset(j as isize) =
            0 as ::core::ffi::c_int as ::core::ffi::c_double;
        j += 1;
    }
    i = 1 as Coordinate;
    while i <= length1 {
        j = 1 as Coordinate;
        while j <= length2 {
            Choice1 = *(*Fmatrix.offset((i - 1 as Coordinate) as isize))
                .offset((j - 1 as Coordinate) as isize) as Time
                + SIM[getNucleotide(i - 1 as Coordinate, sequence1) as ::core::ffi::c_int as usize]
                    [getNucleotide(j - 1 as Coordinate, sequence2) as ::core::ffi::c_int as usize];
            Choice2 = *(*Fmatrix.offset((i - 1 as Coordinate) as isize)).offset(j as isize) as Time
                + INDEL;
            Choice3 = *(*Fmatrix.offset(i as isize)).offset((j - 1 as Coordinate) as isize) as Time
                + INDEL;
            *(*Fmatrix.offset(i as isize)).offset(j as isize) =
                max(Choice1, Choice2, Choice3) as ::core::ffi::c_double;
            j += 1;
        }
        i += 1;
    }
    maxScore = *(*Fmatrix.offset(length1 as isize)).offset(length2 as isize) as Time;
    if maxScore < (maxLength - MAXGAPS as Coordinate) as ::core::ffi::c_double {
        return false_0 as boolean;
    }
    if 1 as ::core::ffi::c_int as ::core::ffi::c_double
        - maxScore as ::core::ffi::c_double / maxLength as ::core::ffi::c_double
        > MAXDIVERGENCE
    {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
unsafe extern "C" fn mapSlowOntoFast() {
    let mut slowIndex: Coordinate = getLength(slowSequence) as Coordinate;
    let mut fastIndex: Coordinate = getLength(fastSequence) as Coordinate;
    let mut fastn: ::core::ffi::c_int = 0;
    let mut slown: ::core::ffi::c_int = 0;
    if slowIndex == 0 as Coordinate {
        *slowToFastMapping.offset(0 as ::core::ffi::c_int as isize) = fastIndex;
        while fastIndex >= 0 as Coordinate {
            let fresh10 = fastIndex;
            fastIndex = fastIndex - 1;
            *fastToSlowMapping.offset(fresh10 as isize) = 0 as Coordinate;
        }
        return;
    }
    if fastIndex == 0 as Coordinate {
        while slowIndex >= 0 as Coordinate {
            let fresh11 = slowIndex;
            slowIndex = slowIndex - 1;
            *slowToFastMapping.offset(fresh11 as isize) = 0 as Coordinate;
        }
        *fastToSlowMapping.offset(0 as ::core::ffi::c_int as isize) = slowIndex;
        return;
    }
    while slowIndex > 0 as Coordinate && fastIndex > 0 as Coordinate {
        fastn = getNucleotide(fastIndex - 1 as Coordinate, fastSequence) as ::core::ffi::c_int;
        slown = getNucleotide(slowIndex - 1 as Coordinate, slowSequence) as ::core::ffi::c_int;
        if *(*Fmatrix.offset(fastIndex as isize)).offset(slowIndex as isize)
            == *(*Fmatrix.offset((fastIndex - 1 as Coordinate) as isize))
                .offset((slowIndex - 1 as Coordinate) as isize) as Time
                + SIM[fastn as usize][slown as usize]
        {
            slowIndex -= 1;
            fastIndex -= 1;
            *fastToSlowMapping.offset(fastIndex as isize) = slowIndex;
            *slowToFastMapping.offset(slowIndex as isize) = fastIndex;
        } else if *(*Fmatrix.offset(fastIndex as isize)).offset(slowIndex as isize)
            == *(*Fmatrix.offset((fastIndex - 1 as Coordinate) as isize)).offset(slowIndex as isize)
                as Time
                + INDEL
        {
            fastIndex -= 1;
            *fastToSlowMapping.offset(fastIndex as isize) = slowIndex - 1 as Coordinate;
        } else if *(*Fmatrix.offset(fastIndex as isize)).offset(slowIndex as isize)
            == *(*Fmatrix.offset(fastIndex as isize)).offset((slowIndex - 1 as Coordinate) as isize)
                as Time
                + INDEL
        {
            slowIndex -= 1;
            *slowToFastMapping.offset(slowIndex as isize) = fastIndex - 1 as Coordinate;
        } else {
            velvetLog(b"Error\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(stdout);
            abort();
        }
    }
    while slowIndex > 0 as Coordinate {
        slowIndex -= 1;
        *slowToFastMapping.offset(slowIndex as isize) = -(1 as ::core::ffi::c_int) as Coordinate;
    }
    while fastIndex > 0 as Coordinate {
        fastIndex -= 1;
        *fastToSlowMapping.offset(fastIndex as isize) = -(1 as ::core::ffi::c_int) as Coordinate;
    }
    *slowToFastMapping.offset(getLength(slowSequence) as isize) =
        getLength(fastSequence) as Coordinate;
    *fastToSlowMapping.offset(getLength(fastSequence) as isize) =
        getLength(slowSequence) as Coordinate;
}
unsafe extern "C" fn remapNodeArcsOntoTarget(mut source: *mut Node, mut target: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if source == activeNode {
        activeNode = target;
        todo = todoLists.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(activeNode)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut *mut Ticket;
    }
    concatenateTodoLists(target, source);
    arc = getArc(source);
    while !arc.is_null() {
        createAnalogousArc(target, getDestination(arc), arc, graph);
        destroyArc(arc, graph);
        arc = getArc(source);
    }
}
unsafe extern "C" fn remapNodeArcsOntoNeighbour(mut source: *mut Node, mut target: *mut Node) {
    remapNodeArcsOntoTarget(source, target);
    remapNodeArcsOntoTarget(getTwinNode(source), getTwinNode(target));
}
#[cfg(not(feature = "single-coverage"))]
unsafe extern "C" fn remapNodeMarkersOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
) {
    let mut marker: PassageMarkerI = 0;
    let mut offset: Coordinate = 0;
    let mut sourceLength: IDnum = 0;
    let mut index: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut position: Coordinate = 0;
    let mut targetStart: Coordinate = getPassageMarkerStart(targetMarker);
    let mut targetFinish: Coordinate = getPassageMarkerFinish(targetMarker);
    let mut sourceStart: Coordinate = getPassageMarkerStart(sourceMarker);
    let mut sourceFinish: Coordinate = getPassageMarkerFinish(sourceMarker);
    let mut alignedTargetLength: Coordinate = targetFinish - targetStart;
    let mut alignedSourceLength: Coordinate = sourceFinish - sourceStart;
    let mut realTargetLength: Coordinate = getNodeLength(target);
    let mut realSourceLength: Coordinate = getNodeLength(source);
    while getMarker(source) != NULL_IDX as PassageMarkerI {
        marker = getMarker(source);
        extractPassageMarker(marker);
        transposePassageMarker(marker, target);
        if realSourceLength != 0 as Coordinate && alignedTargetLength != 0 as Coordinate {
            if isInitial(marker) != 0 {
                offset = getStartOffset(marker);
                offset = (offset as ::core::ffi::c_long
                    * alignedSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long / realSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long + sourceStart as ::core::ffi::c_long)
                    as Coordinate;
                offset = *slowToFastMapping.offset(offset as isize);
                offset = (offset as ::core::ffi::c_long - targetStart as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long * realTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long
                    / alignedTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                if offset < 0 as Coordinate {
                    offset = 0 as Coordinate;
                }
                if offset > realTargetLength {
                    offset = realTargetLength;
                }
            } else {
                offset = 0 as Coordinate;
            }
            setStartOffset(marker, offset);
            if isTerminal(marker) != 0 {
                offset = getFinishOffset(marker);
                offset = (offset as ::core::ffi::c_long
                    * alignedSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long / realSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = sourceFinish - offset;
                offset = *slowToFastMapping.offset(offset as isize);
                offset = targetFinish - offset;
                offset = (offset as ::core::ffi::c_long * realTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long
                    / alignedTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                if offset < 0 as Coordinate {
                    offset = 0 as Coordinate;
                }
                if offset > realTargetLength {
                    offset = realTargetLength;
                }
            } else {
                offset = 0 as Coordinate;
            }
            setFinishOffset(marker, offset);
        } else {
            setStartOffset(marker, 0 as Coordinate);
            setFinishOffset(marker, 0 as Coordinate);
        }
    }
    if readStartsAreActivated(graph) != 0 {
        sourceArray = getNodeReads(source, graph);
        sourceLength = getNodeReadCount(source, graph);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < sourceLength {
            shortMarker = getShortReadMarkerAtIndex(sourceArray, index);
            position = getShortReadMarkerPosition(shortMarker);
            if position > -(1 as ::core::ffi::c_int) as Coordinate {
                if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                    position = (position as ::core::ffi::c_long
                        * alignedSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / realSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        + sourceStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = *slowToFastMapping.offset(position as isize);
                    position = (position as ::core::ffi::c_long
                        - targetStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        * realTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / alignedTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    if position < 0 as Coordinate {
                        position = 0 as Coordinate;
                    }
                    if position > realTargetLength {
                        position = realTargetLength;
                    }
                } else {
                    position = 0 as Coordinate;
                }
            }
            setShortReadMarkerPosition(shortMarker, position);
            index += 1;
        }
        mergeNodeReads(target, source, graph);
        sourceArray = getNodeReads(getTwinNode(source), graph);
        sourceLength = getNodeReadCount(getTwinNode(source), graph);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < sourceLength {
            shortMarker = getShortReadMarkerAtIndex(sourceArray, index);
            position = getShortReadMarkerPosition(shortMarker);
            if position > -(1 as ::core::ffi::c_int) as Coordinate {
                if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                    position = realSourceLength - position;
                    position = (position as ::core::ffi::c_long
                        * alignedSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / realSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        + sourceStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = *slowToFastMapping.offset(position as isize);
                    position = (position as ::core::ffi::c_long
                        - targetStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        * realTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / alignedTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = realTargetLength - position;
                    if position < 0 as Coordinate {
                        position = 0 as Coordinate;
                    }
                    if position > realTargetLength {
                        position = realTargetLength;
                    }
                } else {
                    position = 0 as Coordinate;
                }
            }
            setShortReadMarkerPosition(shortMarker, position);
            index += 1;
        }
        mergeNodeReads(getTwinNode(target), getTwinNode(source), graph);
    }
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        incrementVirtualCoverage(target, cat, getVirtualCoverage(source, cat));
        cat += 1;
    }
}

#[cfg(feature = "single-coverage")]
unsafe extern "C" fn remapNodeMarkersOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
) {
    let mut marker: PassageMarkerI = 0;
    let mut offset: Coordinate = 0;
    let mut sourceLength: IDnum = 0;
    let mut index: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut position: Coordinate = 0;
    let mut targetStart: Coordinate = getPassageMarkerStart(targetMarker);
    let mut targetFinish: Coordinate = getPassageMarkerFinish(targetMarker);
    let mut sourceStart: Coordinate = getPassageMarkerStart(sourceMarker);
    let mut sourceFinish: Coordinate = getPassageMarkerFinish(sourceMarker);
    let mut alignedTargetLength: Coordinate = targetFinish - targetStart;
    let mut alignedSourceLength: Coordinate = sourceFinish - sourceStart;
    let mut realTargetLength: Coordinate = getNodeLength(target);
    let mut realSourceLength: Coordinate = getNodeLength(source);
    while getMarker(source) != NULL_IDX as PassageMarkerI {
        marker = getMarker(source);
        extractPassageMarker(marker);
        transposePassageMarker(marker, target);
        if realSourceLength != 0 as Coordinate && alignedTargetLength != 0 as Coordinate {
            if isInitial(marker) != 0 {
                offset = getStartOffset(marker);
                offset = (offset as ::core::ffi::c_long
                    * alignedSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long / realSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long + sourceStart as ::core::ffi::c_long)
                    as Coordinate;
                offset = *slowToFastMapping.offset(offset as isize);
                offset = (offset as ::core::ffi::c_long - targetStart as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long * realTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long
                    / alignedTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                if offset < 0 as Coordinate {
                    offset = 0 as Coordinate;
                }
                if offset > realTargetLength {
                    offset = realTargetLength;
                }
            } else {
                offset = 0 as Coordinate;
            }
            setStartOffset(marker, offset);
            if isTerminal(marker) != 0 {
                offset = getFinishOffset(marker);
                offset = (offset as ::core::ffi::c_long
                    * alignedSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long / realSourceLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = sourceFinish - offset;
                offset = *slowToFastMapping.offset(offset as isize);
                offset = targetFinish - offset;
                offset = (offset as ::core::ffi::c_long * realTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                offset = (offset as ::core::ffi::c_long
                    / alignedTargetLength as ::core::ffi::c_long)
                    as Coordinate;
                if offset < 0 as Coordinate {
                    offset = 0 as Coordinate;
                }
                if offset > realTargetLength {
                    offset = realTargetLength;
                }
            } else {
                offset = 0 as Coordinate;
            }
            setFinishOffset(marker, offset);
        } else {
            setStartOffset(marker, 0 as Coordinate);
            setFinishOffset(marker, 0 as Coordinate);
        }
    }
    if readStartsAreActivated(graph) != 0 {
        sourceArray = getNodeReads(source, graph);
        sourceLength = getNodeReadCount(source, graph);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < sourceLength {
            shortMarker = getShortReadMarkerAtIndex(sourceArray, index);
            position = getShortReadMarkerPosition(shortMarker);
            if position > -(1 as ::core::ffi::c_int) as Coordinate {
                if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                    position = (position as ::core::ffi::c_long
                        * alignedSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / realSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        + sourceStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = *slowToFastMapping.offset(position as isize);
                    position = (position as ::core::ffi::c_long
                        - targetStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        * realTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / alignedTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    if position < 0 as Coordinate {
                        position = 0 as Coordinate;
                    }
                    if position > realTargetLength {
                        position = realTargetLength;
                    }
                } else {
                    position = 0 as Coordinate;
                }
            }
            setShortReadMarkerPosition(shortMarker, position);
            index += 1;
        }
        mergeNodeReads(target, source, graph);
        sourceArray = getNodeReads(getTwinNode(source), graph);
        sourceLength = getNodeReadCount(getTwinNode(source), graph);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < sourceLength {
            shortMarker = getShortReadMarkerAtIndex(sourceArray, index);
            position = getShortReadMarkerPosition(shortMarker);
            if position > -(1 as ::core::ffi::c_int) as Coordinate {
                if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                    position = realSourceLength - position;
                    position = (position as ::core::ffi::c_long
                        * alignedSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / realSourceLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        + sourceStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = *slowToFastMapping.offset(position as isize);
                    position = (position as ::core::ffi::c_long
                        - targetStart as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        * realTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = (position as ::core::ffi::c_long
                        / alignedTargetLength as ::core::ffi::c_long)
                        as Coordinate;
                    position = realTargetLength - position;
                    if position < 0 as Coordinate {
                        position = 0 as Coordinate;
                    }
                    if position > realTargetLength {
                        position = realTargetLength;
                    }
                } else {
                    position = 0 as Coordinate;
                }
            }
            setShortReadMarkerPosition(shortMarker, position);
            index += 1;
        }
        mergeNodeReads(getTwinNode(target), getTwinNode(source), graph);
    }
    incrementVirtualCoverage(target, getVirtualCoverage(source));
}
unsafe extern "C" fn remapBackOfNodeArcsOntoNeighbour(
    mut source: *mut Node,
    mut target: *mut Node,
) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    remapNodeArcsOntoTarget(getTwinNode(source), getTwinNode(target));
    arc = getArc(source);
    while !arc.is_null() {
        createAnalogousArc(target, source, arc, graph);
        arc = getNextArc(arc);
    }
}
#[cfg(not(feature = "single-coverage"))]
unsafe extern "C" fn remapBackOfNodeMarkersOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
    mut slowToFast: boolean,
) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut previousMarker: PassageMarkerI = 0;
    let mut nextMarker: PassageMarkerI = 0;
    let mut halfwayPoint: Coordinate = 0;
    let mut halfwayPointOffset: Coordinate = 0;
    let mut breakpoint: Coordinate = 0;
    let mut newStartOffset: Coordinate = 0;
    let mut newFinishOffset: Coordinate = 0;
    let mut targetToSourceMapping: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut sourceToTargetMapping: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut selectedShortReads: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortRead: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut selectedShortReadCount: IDnum = 0;
    let mut shortReadIndex: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut targetStart: Coordinate = getPassageMarkerStart(targetMarker);
    let mut targetFinish: Coordinate = getPassageMarkerFinish(targetMarker);
    let mut sourceStart: Coordinate = getPassageMarkerStart(sourceMarker);
    let mut sourceFinish: Coordinate = getPassageMarkerFinish(sourceMarker);
    let mut alignedTargetLength: Coordinate = targetFinish - targetStart;
    let mut alignedSourceLength: Coordinate = sourceFinish - sourceStart;
    let mut realTargetLength: Coordinate = getNodeLength(target);
    let mut realSourceLength: Coordinate = getNodeLength(source);
    if slowToFast != 0 {
        sourceToTargetMapping = slowToFastMapping;
        targetToSourceMapping = fastToSlowMapping;
    } else {
        sourceToTargetMapping = fastToSlowMapping;
        targetToSourceMapping = slowToFastMapping;
    }
    if alignedSourceLength > 0 as Coordinate && targetFinish > 0 as Coordinate {
        halfwayPoint = *targetToSourceMapping.offset((targetFinish - 1 as Coordinate) as isize)
            - sourceStart
            + 1 as Coordinate;
        halfwayPoint = (halfwayPoint as ::core::ffi::c_long
            * realSourceLength as ::core::ffi::c_long) as Coordinate;
        halfwayPoint = (halfwayPoint as ::core::ffi::c_long
            / alignedSourceLength as ::core::ffi::c_long) as Coordinate;
    } else {
        halfwayPoint = 0 as Coordinate;
    }
    if halfwayPoint < 0 as Coordinate {
        halfwayPoint = 0 as Coordinate;
    }
    if halfwayPoint > realSourceLength {
        halfwayPoint = realSourceLength;
    }
    halfwayPointOffset = realSourceLength - halfwayPoint;
    marker = getMarker(source);
    while marker != NULL_IDX as PassageMarkerI {
        nextMarker = getNextInNode(marker);
        if !(getNode(getPreviousInSequence(marker)) == target) {
            if getStartOffset(marker) > halfwayPoint {
                newStartOffset = getStartOffset(marker) - halfwayPoint;
                setStartOffset(marker, newStartOffset);
            } else if getFinishOffset(marker) > halfwayPointOffset {
                if slowToFast != 0 {
                    if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                        newFinishOffset = getFinishOffset(marker) - halfwayPointOffset;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        if newFinishOffset < 0 as Coordinate {
                            newFinishOffset = 0 as Coordinate;
                        } else if newFinishOffset > realTargetLength {
                            newFinishOffset = realTargetLength;
                        }
                    } else {
                        newFinishOffset = 0 as Coordinate;
                    }
                } else {
                    newFinishOffset = getFinishOffset(marker) - halfwayPointOffset;
                }
                setFinishOffset(marker, newFinishOffset);
                extractPassageMarker(marker);
                transposePassageMarker(marker, target);
            } else {
                newMarker = addPassageMarker(
                    getPassageMarkerSequenceID(marker),
                    getPassageMarkerStart(marker),
                    target,
                );
                setPassageMarkerStart(newMarker, getPassageMarkerStart(marker));
                setPassageMarkerStatus(newMarker, getPassageMarkerStatus(marker));
                if realSourceLength - getStartOffset(marker) - getFinishOffset(marker)
                    > 0 as Coordinate
                {
                    breakpoint = halfwayPoint - getStartOffset(marker);
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        * getPassageMarkerLength(marker) as ::core::ffi::c_long)
                        as Coordinate;
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        / (realSourceLength - getStartOffset(marker) - getFinishOffset(marker))
                            as ::core::ffi::c_long) as Coordinate;
                    if breakpoint > getPassageMarkerLength(marker) {
                        breakpoint = getPassageMarkerLength(marker);
                    }
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        * passageMarkerDirection(marker) as ::core::ffi::c_long)
                        as Coordinate;
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        + getPassageMarkerStart(marker) as ::core::ffi::c_long)
                        as Coordinate;
                } else {
                    breakpoint = getPassageMarkerStart(marker);
                }
                setPassageMarkerFinish(newMarker, breakpoint);
                setPassageMarkerStart(marker, breakpoint);
                if slowToFast != 0 {
                    if realSourceLength != 0 as Coordinate && alignedTargetLength != 0 as Coordinate
                    {
                        newStartOffset = getStartOffset(marker);
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        if newStartOffset < 0 as Coordinate {
                            newStartOffset = 0 as Coordinate;
                        } else if newStartOffset > realTargetLength {
                            newStartOffset = realTargetLength;
                        }
                    } else {
                        newStartOffset = 0 as Coordinate;
                    }
                } else {
                    newStartOffset = getStartOffset(marker);
                }
                setStartOffset(newMarker, newStartOffset);
                setFinishOffset(newMarker, 0 as Coordinate);
                setStartOffset(marker, 0 as Coordinate);
                previousMarker = getPreviousInSequence(marker);
                setNextInSequence(previousMarker, newMarker);
                setPreviousInSequence(previousMarker, newMarker);
                setPreviousInSequence(newMarker, marker);
                setNextInSequence(newMarker, marker);
            }
        }
        marker = nextMarker;
    }
    if readStartsAreActivated(graph) != 0 {
        selectedShortReads = extractBackOfNodeReads(
            source,
            halfwayPoint,
            graph,
            &raw mut selectedShortReadCount,
            sourceMarker,
            sequenceLengths,
        );
        if slowToFast != 0 {
            if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        position = (position as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            + sourceStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = *sourceToTargetMapping.offset(position as isize);
                        position = (position as ::core::ffi::c_long
                            - targetStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        if position < 0 as Coordinate {
                            position = 0 as Coordinate;
                        }
                        if position > realTargetLength {
                            position = realTargetLength;
                        }
                    }
                    setShortReadMarkerPosition(shortRead, position);
                    shortReadIndex += 1;
                }
            } else {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        setShortReadMarkerPosition(shortRead, 0 as Coordinate);
                    }
                    shortReadIndex += 1;
                }
            }
        }
        injectShortReads(selectedShortReads, selectedShortReadCount, target, graph);
        selectedShortReads = extractFrontOfNodeReads(
            getTwinNode(source),
            halfwayPoint,
            graph,
            &raw mut selectedShortReadCount,
            sourceMarker,
            sequenceLengths,
        );
        if slowToFast != 0 {
            if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        position = getShortReadMarkerPosition(shortRead);
                        position = realSourceLength - position;
                        position = (position as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            + sourceStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = *sourceToTargetMapping.offset(position as isize);
                        position = (position as ::core::ffi::c_long
                            - targetStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = realTargetLength - position;
                        if position < 0 as Coordinate {
                            position = 0 as Coordinate;
                        }
                        if position > realTargetLength {
                            position = realTargetLength;
                        }
                    }
                    setShortReadMarkerPosition(shortRead, position);
                    shortReadIndex += 1;
                }
            } else {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        setShortReadMarkerPosition(shortRead, 0 as Coordinate);
                    }
                    shortReadIndex += 1;
                }
            }
        }
        injectShortReads(
            selectedShortReads,
            selectedShortReadCount,
            getTwinNode(target),
            graph,
        );
    }
    if alignedSourceLength != 0 as Coordinate {
        let mut coverage: Coordinate = 0;
        let mut cat: Category = 0;
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            coverage = getVirtualCoverage(source, cat);
            coverage = (coverage as ::core::ffi::c_long * halfwayPoint as ::core::ffi::c_long)
                as Coordinate;
            coverage = (coverage as ::core::ffi::c_long
                / alignedSourceLength as ::core::ffi::c_long) as Coordinate;
            incrementVirtualCoverage(target, cat, coverage);
            incrementVirtualCoverage(source, cat, -coverage);
            coverage = getOriginalVirtualCoverage(source, cat);
            coverage = (coverage as ::core::ffi::c_long * halfwayPoint as ::core::ffi::c_long)
                as Coordinate;
            coverage = (coverage as ::core::ffi::c_long
                / alignedSourceLength as ::core::ffi::c_long) as Coordinate;
            incrementOriginalVirtualCoverage(source, cat, -coverage);
            cat += 1;
        }
    }
    return halfwayPointOffset;
}

#[cfg(feature = "single-coverage")]
unsafe extern "C" fn remapBackOfNodeMarkersOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
    mut slowToFast: boolean,
) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut previousMarker: PassageMarkerI = 0;
    let mut nextMarker: PassageMarkerI = 0;
    let mut halfwayPoint: Coordinate = 0;
    let mut halfwayPointOffset: Coordinate = 0;
    let mut breakpoint: Coordinate = 0;
    let mut newStartOffset: Coordinate = 0;
    let mut newFinishOffset: Coordinate = 0;
    let mut targetToSourceMapping: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut sourceToTargetMapping: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut selectedShortReads: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortRead: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut selectedShortReadCount: IDnum = 0;
    let mut shortReadIndex: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut targetStart: Coordinate = getPassageMarkerStart(targetMarker);
    let mut targetFinish: Coordinate = getPassageMarkerFinish(targetMarker);
    let mut sourceStart: Coordinate = getPassageMarkerStart(sourceMarker);
    let mut sourceFinish: Coordinate = getPassageMarkerFinish(sourceMarker);
    let mut alignedTargetLength: Coordinate = targetFinish - targetStart;
    let mut alignedSourceLength: Coordinate = sourceFinish - sourceStart;
    let mut realTargetLength: Coordinate = getNodeLength(target);
    let mut realSourceLength: Coordinate = getNodeLength(source);
    if slowToFast != 0 {
        sourceToTargetMapping = slowToFastMapping;
        targetToSourceMapping = fastToSlowMapping;
    } else {
        sourceToTargetMapping = fastToSlowMapping;
        targetToSourceMapping = slowToFastMapping;
    }
    if alignedSourceLength > 0 as Coordinate && targetFinish > 0 as Coordinate {
        halfwayPoint = *targetToSourceMapping.offset((targetFinish - 1 as Coordinate) as isize)
            - sourceStart
            + 1 as Coordinate;
        halfwayPoint = (halfwayPoint as ::core::ffi::c_long
            * realSourceLength as ::core::ffi::c_long) as Coordinate;
        halfwayPoint = (halfwayPoint as ::core::ffi::c_long
            / alignedSourceLength as ::core::ffi::c_long) as Coordinate;
    } else {
        halfwayPoint = 0 as Coordinate;
    }
    if halfwayPoint < 0 as Coordinate {
        halfwayPoint = 0 as Coordinate;
    }
    if halfwayPoint > realSourceLength {
        halfwayPoint = realSourceLength;
    }
    halfwayPointOffset = realSourceLength - halfwayPoint;
    marker = getMarker(source);
    while marker != NULL_IDX as PassageMarkerI {
        nextMarker = getNextInNode(marker);
        if !(getNode(getPreviousInSequence(marker)) == target) {
            if getStartOffset(marker) > halfwayPoint {
                newStartOffset = getStartOffset(marker) - halfwayPoint;
                setStartOffset(marker, newStartOffset);
            } else if getFinishOffset(marker) > halfwayPointOffset {
                if slowToFast != 0 {
                    if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                        newFinishOffset = getFinishOffset(marker) - halfwayPointOffset;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        newFinishOffset = (newFinishOffset as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        if newFinishOffset < 0 as Coordinate {
                            newFinishOffset = 0 as Coordinate;
                        } else if newFinishOffset > realTargetLength {
                            newFinishOffset = realTargetLength;
                        }
                    } else {
                        newFinishOffset = 0 as Coordinate;
                    }
                } else {
                    newFinishOffset = getFinishOffset(marker) - halfwayPointOffset;
                }
                setFinishOffset(marker, newFinishOffset);
                extractPassageMarker(marker);
                transposePassageMarker(marker, target);
            } else {
                newMarker = addPassageMarker(
                    getPassageMarkerSequenceID(marker),
                    getPassageMarkerStart(marker),
                    target,
                );
                setPassageMarkerStart(newMarker, getPassageMarkerStart(marker));
                setPassageMarkerStatus(newMarker, getPassageMarkerStatus(marker));
                if realSourceLength - getStartOffset(marker) - getFinishOffset(marker)
                    > 0 as Coordinate
                {
                    breakpoint = halfwayPoint - getStartOffset(marker);
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        * getPassageMarkerLength(marker) as ::core::ffi::c_long)
                        as Coordinate;
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        / (realSourceLength - getStartOffset(marker) - getFinishOffset(marker))
                            as ::core::ffi::c_long) as Coordinate;
                    if breakpoint > getPassageMarkerLength(marker) {
                        breakpoint = getPassageMarkerLength(marker);
                    }
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        * passageMarkerDirection(marker) as ::core::ffi::c_long)
                        as Coordinate;
                    breakpoint = (breakpoint as ::core::ffi::c_long
                        + getPassageMarkerStart(marker) as ::core::ffi::c_long)
                        as Coordinate;
                } else {
                    breakpoint = getPassageMarkerStart(marker);
                }
                setPassageMarkerFinish(newMarker, breakpoint);
                setPassageMarkerStart(marker, breakpoint);
                if slowToFast != 0 {
                    if realSourceLength != 0 as Coordinate && alignedTargetLength != 0 as Coordinate
                    {
                        newStartOffset = getStartOffset(marker);
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        newStartOffset = (newStartOffset as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        if newStartOffset < 0 as Coordinate {
                            newStartOffset = 0 as Coordinate;
                        } else if newStartOffset > realTargetLength {
                            newStartOffset = realTargetLength;
                        }
                    } else {
                        newStartOffset = 0 as Coordinate;
                    }
                } else {
                    newStartOffset = getStartOffset(marker);
                }
                setStartOffset(newMarker, newStartOffset);
                setFinishOffset(newMarker, 0 as Coordinate);
                setStartOffset(marker, 0 as Coordinate);
                previousMarker = getPreviousInSequence(marker);
                setNextInSequence(previousMarker, newMarker);
                setPreviousInSequence(previousMarker, newMarker);
                setPreviousInSequence(newMarker, marker);
                setNextInSequence(newMarker, marker);
            }
        }
        marker = nextMarker;
    }
    if readStartsAreActivated(graph) != 0 {
        selectedShortReads = extractBackOfNodeReads(
            source,
            halfwayPoint,
            graph,
            &raw mut selectedShortReadCount,
            sourceMarker,
            sequenceLengths,
        );
        if slowToFast != 0 {
            if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        position = (position as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            + sourceStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = *sourceToTargetMapping.offset(position as isize);
                        position = (position as ::core::ffi::c_long
                            - targetStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        if position < 0 as Coordinate {
                            position = 0 as Coordinate;
                        }
                        if position > realTargetLength {
                            position = realTargetLength;
                        }
                    }
                    setShortReadMarkerPosition(shortRead, position);
                    shortReadIndex += 1;
                }
            } else {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        setShortReadMarkerPosition(shortRead, 0 as Coordinate);
                    }
                    shortReadIndex += 1;
                }
            }
        }
        injectShortReads(selectedShortReads, selectedShortReadCount, target, graph);
        selectedShortReads = extractFrontOfNodeReads(
            getTwinNode(source),
            halfwayPoint,
            graph,
            &raw mut selectedShortReadCount,
            sourceMarker,
            sequenceLengths,
        );
        if slowToFast != 0 {
            if realSourceLength > 0 as Coordinate && alignedTargetLength > 0 as Coordinate {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        position = getShortReadMarkerPosition(shortRead);
                        position = realSourceLength - position;
                        position = (position as ::core::ffi::c_long
                            * alignedSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / realSourceLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            + sourceStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = *sourceToTargetMapping.offset(position as isize);
                        position = (position as ::core::ffi::c_long
                            - targetStart as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            * realTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = (position as ::core::ffi::c_long
                            / alignedTargetLength as ::core::ffi::c_long)
                            as Coordinate;
                        position = realTargetLength - position;
                        if position < 0 as Coordinate {
                            position = 0 as Coordinate;
                        }
                        if position > realTargetLength {
                            position = realTargetLength;
                        }
                    }
                    setShortReadMarkerPosition(shortRead, position);
                    shortReadIndex += 1;
                }
            } else {
                shortReadIndex = 0 as ::core::ffi::c_int as IDnum;
                while shortReadIndex < selectedShortReadCount {
                    shortRead = getShortReadMarkerAtIndex(selectedShortReads, shortReadIndex);
                    position = getShortReadMarkerPosition(shortRead);
                    if position > -(1 as ::core::ffi::c_int) as Coordinate {
                        setShortReadMarkerPosition(shortRead, 0 as Coordinate);
                    }
                    shortReadIndex += 1;
                }
            }
        }
        injectShortReads(
            selectedShortReads,
            selectedShortReadCount,
            getTwinNode(target),
            graph,
        );
    }
    if alignedSourceLength != 0 as Coordinate {
        let mut coverage: Coordinate = 0;
        coverage = getVirtualCoverage(source);
        coverage =
            (coverage as ::core::ffi::c_long * halfwayPoint as ::core::ffi::c_long) as Coordinate;
        coverage = (coverage as ::core::ffi::c_long / alignedSourceLength as ::core::ffi::c_long)
            as Coordinate;
        incrementVirtualCoverage(target, coverage);
        incrementVirtualCoverage(source, -coverage);
    }
    return halfwayPointOffset;
}
unsafe extern "C" fn remapNodeInwardReferencesOntoNode(
    mut source: *mut Node,
    mut target: *mut Node,
) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    arc = getArc(source);
    while !arc.is_null() {
        destination = getDestination(arc);
        if !(destination == target || destination == source) {
            if getNodePrevious(destination) == source {
                setNodePrevious(target, destination);
            }
        }
        arc = getNextArc(arc);
    }
}
unsafe extern "C" fn remapNodeTimesOntoTargetNode(mut source: *mut Node, mut target: *mut Node) {
    let mut nodeTime: Time = getNodeTime(source);
    let mut previous_0: *mut Node = getNodePrevious(source);
    let mut targetTime: Time = getNodeTime(target);
    if nodeTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
        return;
    }
    if previous_0 == source {
        setNodeTime(target, nodeTime);
        setNodePrevious(target, target);
    } else if targetTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
        || targetTime > nodeTime
        || targetTime == nodeTime && isPreviousToNode(target, previous_0) == 0
    {
        setNodeTime(target, nodeTime);
        if previous_0 != getTwinNode(source) {
            setNodePrevious(previous_0, target);
        } else {
            setNodePrevious(getTwinNode(target), target);
        }
    }
    remapNodeInwardReferencesOntoNode(source, target);
    setNodePrevious(::core::ptr::null_mut::<Node>(), source);
}
unsafe extern "C" fn foldSymmetricalNode(mut node: *mut Node) {
    let mut twinNode: *mut Node = getTwinNode(node);
    let mut tmp: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut oldMarker: PassageMarkerI = getMarker(node);
    let mut currentMarker: PassageMarkerI = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut previousMarker: PassageMarkerI = 0;
    let mut halfwayPoint: Coordinate = 0;
    let mut totalMult: IDnum = 0;
    if simpleArcCount(node) < simpleArcCount(twinNode) {
        tmp = twinNode;
        twinNode = node;
        node = tmp;
    }
    setMarker(node, NULL_IDX as PassageMarkerI);
    while oldMarker != NULL_IDX as PassageMarkerI {
        currentMarker = oldMarker;
        oldMarker = getNextInNode(currentMarker);
        previousMarker = getPreviousInSequence(currentMarker);
        if getNode(previousMarker) != twinNode {
            newMarker =
                addUncertainPassageMarker(getPassageMarkerSequenceID(currentMarker), twinNode);
            setPassageMarkerStatus(newMarker, getPassageMarkerStatus(currentMarker));
            setPassageMarkerStart(newMarker, getPassageMarkerStart(currentMarker));
            if currentMarker == slowPath {
                slowPath = newMarker;
            } else if currentMarker == fastPath {
                fastPath = newMarker;
            }
            halfwayPoint = (getPassageMarkerStart(currentMarker)
                + getPassageMarkerFinish(currentMarker))
                / 2 as Coordinate;
            setPassageMarkerFinish(newMarker, halfwayPoint);
            setPassageMarkerStart(currentMarker, halfwayPoint);
            setStartOffset(newMarker, getStartOffset(currentMarker));
            setFinishOffset(newMarker, 0 as Coordinate);
            setStartOffset(currentMarker, 0 as Coordinate);
            setPreviousInSequence(previousMarker, newMarker);
            setNextInSequence(previousMarker, newMarker);
            setPreviousInSequence(newMarker, currentMarker);
            setNextInSequence(newMarker, currentMarker);
        }
        transposePassageMarker(currentMarker, node);
    }
    foldSymmetricalNodeReads(node, graph);
    if !(getNodeTime(node) == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
        && getNodeTime(twinNode) == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double)
    {
        if getNodeTime(node) == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
            setNodeTime(node, getNodeTime(twinNode));
        } else if getNodeTime(twinNode) == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
            setNodeTime(twinNode, getNodeTime(node));
            setNodePrevious(getNodePrevious(node), twinNode);
        } else if getNodePrevious(node) == node {
            setNodeTime(twinNode, getNodeTime(node));
            setNodePrevious(twinNode, twinNode);
        } else if getNodeTime(node) < getNodeTime(twinNode) {
            setNodeTime(twinNode, getNodeTime(node));
            setNodePrevious(getNodePrevious(node), twinNode);
        } else if getNodeTime(node) == getNodeTime(twinNode)
            && isPreviousToNode(node, twinNode) as ::core::ffi::c_int != 0
        {
            setNodePrevious(getNodePrevious(node), twinNode);
        } else {
            setNodeTime(node, getNodeTime(twinNode));
        }
    }
    setNodePrevious(twinNode, node);
    remapNodeInwardReferencesOntoNode(twinNode, node);
    if twinNode == activeNode {
        activeNode = node;
        todo = todoLists.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(activeNode)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut *mut Ticket;
    }
    concatenateTodoLists(node, twinNode);
    arc = getArc(twinNode);
    totalMult = 0 as ::core::ffi::c_int as IDnum;
    while !arc.is_null() {
        destination = getDestination(arc);
        if destination != node {
            createAnalogousArc(node, destination, arc, graph);
        }
        totalMult = (totalMult as IDnum + getMultiplicity(arc) as IDnum) as IDnum;
        destroyArc(arc, graph);
        arc = getArc(twinNode);
    }
    arc = createArc(twinNode, node, graph);
    setMultiplicity(arc, totalMult);
    setUniqueness(node, false_0 as boolean);
    if startingNode == node {
        startingNode = twinNode;
    }
}
unsafe extern "C" fn remapNodeTimesOntoNeighbour(mut source: *mut Node, mut target: *mut Node) {
    remapNodeTimesOntoTargetNode(source, target);
    remapNodeTimesOntoTargetNode(getTwinNode(source), getTwinNode(target));
}
unsafe extern "C" fn remapNodeTimesOntoForwardMiddlePath(
    mut source: *mut Node,
    mut path: PassageMarkerI,
) {
    let mut marker: PassageMarkerI = 0;
    let mut target: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeTime: Time = getNodeTime(source);
    let mut previousNode: *mut Node = getNodePrevious(source);
    let mut targetTime: Time = 0.;
    marker = path;
    while getNode(marker) != source {
        target = getNode(marker);
        targetTime = getNodeTime(target);
        if targetTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(target, previousNode) == 0
        {
            setNodeTime(target, nodeTime);
            setNodePrevious(previousNode, target);
        }
        previousNode = target;
        marker = getNextInSequence(marker);
    }
    setNodePrevious(previousNode, source);
}
unsafe extern "C" fn remapNodeTimesOntoTwinMiddlePath(
    mut source: *mut Node,
    mut path: PassageMarkerI,
) {
    let mut marker: PassageMarkerI = 0;
    let mut target: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = getTwinNode(source);
    let mut targetTime: Time = 0.;
    let mut limit: PassageMarkerI = getTwinMarker(getPreviousInSequence(path));
    let mut nodeTime: Time = getNodeTime(getNode(limit));
    marker = path;
    while getNode(marker) != source {
        marker = getNextInSequence(marker);
    }
    marker = getTwinMarker(marker);
    while marker != limit {
        marker = getNextInSequence(marker);
        target = getNode(marker);
        targetTime = getNodeTime(target);
        if targetTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(target, previousNode) == 0
        {
            setNodeTime(target, nodeTime);
            getNodeTime(target);
            setNodePrevious(previousNode, target);
        }
        previousNode = target;
    }
}
unsafe extern "C" fn remapNodeFibHeapReferencesOntoNode(
    mut source: *mut Node,
    mut target: *mut Node,
) {
    let mut sourceDHeapNode: *mut DFibHeapNode = getNodeDHeapNode(source);
    let mut targetDHeapNode: *mut DFibHeapNode = getNodeDHeapNode(target);
    if sourceDHeapNode.is_null() {
        return;
    }
    if targetDHeapNode.is_null() {
        setNodeDHeapNode(target, sourceDHeapNode);
        replaceValueInDHeap(sourceDHeapNode, target);
    } else if getKey(targetDHeapNode) > getKey(sourceDHeapNode) {
        setNodeDHeapNode(target, sourceDHeapNode);
        replaceValueInDHeap(sourceDHeapNode, target);
        destroyNodeInDHeap(targetDHeapNode, dheap);
    } else {
        destroyNodeInDHeap(sourceDHeapNode, dheap);
    }
    setNodeDHeapNode(source, ::core::ptr::null_mut::<DFibHeapNode>());
}
unsafe extern "C" fn remapNodeOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
) {
    remapNodeMarkersOntoNeighbour(source, sourceMarker, target, targetMarker);
    remapNodeTimesOntoNeighbour(source, target);
    remapNodeArcsOntoNeighbour(source, target);
    remapNodeFibHeapReferencesOntoNode(getTwinNode(source), getTwinNode(target));
    remapNodeFibHeapReferencesOntoNode(source, target);
    if startingNode == source {
        startingNode = target;
    }
    if startingNode == getTwinNode(source) {
        startingNode = getTwinNode(target);
    }
    destroyNode(source, graph);
}
unsafe extern "C" fn remapBackOfNodeDescriptorOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
    mut slowToFast: boolean,
    mut offset: Coordinate,
) {
    if slowToFast != 0 {
        splitNodeDescriptor(source, ::core::ptr::null_mut::<Node>(), offset);
    } else {
        splitNodeDescriptor(source, target, offset);
    };
}
unsafe extern "C" fn remapBackOfNodeTimesOntoNeighbour(
    mut source: *mut Node,
    mut target: *mut Node,
) {
    let mut targetTime: Time = getNodeTime(target);
    let mut nodeTime: Time = getNodeTime(source);
    let mut twinTarget: *mut Node = getTwinNode(target);
    let mut twinSource: *mut Node = getTwinNode(source);
    let mut previous_0: *mut Node = ::core::ptr::null_mut::<Node>();
    if nodeTime != -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
        previous_0 = getNodePrevious(source);
        if previous_0 == source {
            setNodeTime(target, nodeTime);
            setNodePrevious(target, target);
        } else if targetTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(target, previous_0) == 0
        {
            setNodeTime(target, nodeTime);
            if previous_0 != getTwinNode(source) {
                setNodePrevious(previous_0, target);
            } else {
                setNodePrevious(getTwinNode(target), target);
            }
        }
        setNodePrevious(target, source);
    }
    targetTime = getNodeTime(twinTarget);
    nodeTime = getNodeTime(twinSource);
    if nodeTime != -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
        if targetTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(twinTarget, twinSource) == 0
        {
            setNodeTime(twinTarget, nodeTime);
            setNodePrevious(twinSource, twinTarget);
        }
    }
    remapNodeInwardReferencesOntoNode(twinSource, twinTarget);
}
unsafe extern "C" fn remapBackOfNodeOntoNeighbour(
    mut source: *mut Node,
    mut sourceMarker: PassageMarkerI,
    mut target: *mut Node,
    mut targetMarker: PassageMarkerI,
    mut slowToFast: boolean,
) {
    let mut offset: Coordinate = 0;
    offset =
        remapBackOfNodeMarkersOntoNeighbour(source, sourceMarker, target, targetMarker, slowToFast);
    remapBackOfNodeDescriptorOntoNeighbour(
        source,
        sourceMarker,
        target,
        targetMarker,
        slowToFast,
        offset,
    );
    remapBackOfNodeTimesOntoNeighbour(source, target);
    remapBackOfNodeArcsOntoNeighbour(source, target);
    remapNodeFibHeapReferencesOntoNode(getTwinNode(source), getTwinNode(target));
    if getTwinNode(source) == startingNode {
        startingNode = getTwinNode(target);
    }
}
unsafe extern "C" fn remapEmptyPathArcsOntoMiddlePathSimple(
    mut emptyPath: PassageMarkerI,
    mut targetPath: PassageMarkerI,
) {
    let mut pathMarker: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(getPreviousInSequence(emptyPath));
    let mut finish: *mut Node = getNode(emptyPath);
    let mut previousNode: *mut Node = start;
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut originalArc: *mut Arc = getArcBetweenNodes(start, finish, graph);
    pathMarker = targetPath;
    while getNode(pathMarker) != finish {
        currentNode = getNode(pathMarker);
        createAnalogousArc(previousNode, currentNode, originalArc, graph);
        previousNode = currentNode;
        pathMarker = getNextInSequence(pathMarker);
    }
    createAnalogousArc(previousNode, finish, originalArc, graph);
    destroyArc(originalArc, graph);
}
unsafe extern "C" fn remapEmptyPathMarkersOntoMiddlePathSimple(
    mut emptyPath: PassageMarkerI,
    mut targetPath: PassageMarkerI,
) {
    let mut marker: PassageMarkerI = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut previousMarker: PassageMarkerI = 0;
    let mut pathMarker: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(getPreviousInSequence(emptyPath));
    let mut finish: *mut Node = getNode(emptyPath);
    let mut oldMarker: PassageMarkerI = getMarker(finish);
    let mut markerStart: Coordinate = 0;
    let mut intersectionLength: IDnum = 0;
    let mut twinIntersectionLength: IDnum = 0;
    let mut intersectionReads: *mut ShortReadMarker =
        commonNodeReads(start, finish, graph, &raw mut intersectionLength);
    let mut twinIntersectionReads: *mut ShortReadMarker = commonNodeReads(
        getTwinNode(start),
        getTwinNode(finish),
        graph,
        &raw mut twinIntersectionLength,
    );
    setMarker(finish, NULL_IDX as PassageMarkerI);
    while oldMarker != NULL_IDX as PassageMarkerI {
        marker = oldMarker;
        oldMarker = getNextInNode(marker);
        newMarker = getPreviousInSequence(marker);
        if getNode(newMarker) != start {
            transposePassageMarker(marker, finish);
        } else {
            markerStart = getPassageMarkerStart(marker);
            pathMarker = targetPath;
            while getNode(pathMarker) != finish {
                previousMarker = newMarker;
                newMarker = addUncertainPassageMarker(
                    getPassageMarkerSequenceID(marker),
                    getNode(pathMarker),
                );
                setPassageMarkerStatus(newMarker, getPassageMarkerStatus(marker));
                setPassageMarkerStart(newMarker, markerStart);
                setPassageMarkerFinish(newMarker, markerStart);
                setNextInSequence(previousMarker, newMarker);
                setPreviousInSequence(previousMarker, newMarker);
                setStartOffset(newMarker, 0 as Coordinate);
                setFinishOffset(newMarker, 0 as Coordinate);
                pathMarker = getNextInSequence(pathMarker);
            }
            setNextInSequence(newMarker, marker);
            setPreviousInSequence(newMarker, marker);
            transposePassageMarker(marker, finish);
        }
    }
    if readStartsAreActivated(graph) != 0 {
        pathMarker = targetPath;
        while getNode(pathMarker) != finish {
            spreadReadIDs(
                intersectionReads,
                intersectionLength,
                getNode(pathMarker),
                graph,
            );
            spreadReadIDs(
                twinIntersectionReads,
                twinIntersectionLength,
                getTwinNode(getNode(pathMarker)),
                graph,
            );
            pathMarker = getNextInSequence(pathMarker);
        }
    }
    free(intersectionReads as *mut ::core::ffi::c_void);
    free(twinIntersectionReads as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn markerFollowsPath(
    mut marker: PassageMarkerI,
    mut start: PassageMarkerI,
    mut finish: PassageMarkerI,
    mut stopNode: *mut Node,
) -> boolean {
    let mut current: PassageMarkerI = 0;
    let mut path: PassageMarkerI = 0;
    path = start;
    current = marker;
    loop {
        if current == NULL_IDX as PassageMarkerI
            || path == finish
            || path == NULL_IDX as PassageMarkerI
        {
            return true_0 as boolean;
        }
        if getNode(current) != getNode(path) {
            return false_0 as boolean;
        }
        current = getNextInSequence(current);
        path = getNextInSequence(path);
    }
}
unsafe extern "C" fn getAnchors(
    mut marker: PassageMarkerI,
    mut nodeA: *mut Node,
    mut nodeB: *mut Node,
) -> *mut PassageMarkerList {
    let mut current: PassageMarkerI = 0;
    let mut next: PassageMarkerI = 0;
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut twinB: *mut Node = getTwinNode(nodeB);
    let mut result: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    current = marker;
    while current != NULL_IDX as PassageMarkerI {
        next = getNextInSequence(current);
        if getNode(current) == nodeA && getNode(next) == nodeB {
            result = newPassageMarkerList(next, result);
        }
        if getNode(current) == twinB && getNode(next) == twinA {
            result = newPassageMarkerList(getTwinMarker(current), result);
        }
        current = next;
    }
    return result;
}
unsafe extern "C" fn destroyPassageMarkerList(mut list: *mut *mut PassageMarkerList) {
    let mut ptr: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    while !(*list).is_null() {
        ptr = *list;
        *list = (*ptr).next;
        deallocatePassageMarkerList(ptr);
    }
}
unsafe extern "C" fn remapEmptyPathMarkersOntoMiddlePathDevious(
    mut emptyPath: PassageMarkerI,
    mut targetPath: PassageMarkerI,
) {
    let mut marker: PassageMarkerI = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut previousMarker: PassageMarkerI = 0;
    let mut pathMarker: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(getPreviousInSequence(emptyPath));
    let mut finish: *mut Node = getNode(emptyPath);
    let mut anchors: *mut PassageMarkerList = getAnchors(targetPath, start, finish);
    let mut currentAnchor: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut untouchable: boolean = false_0 as boolean;
    let mut markerStart: Coordinate = 0;
    velvetLog(
        b"DEVIOUS %li\t%li\t%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        markerCount(finish) as ::core::ffi::c_long,
        getNodeID(finish) as ::core::ffi::c_long,
        arcCount(finish) as ::core::ffi::c_long,
        arcCount(getTwinNode(finish)) as ::core::ffi::c_long,
    );
    marker = getMarker(finish);
    while marker != NULL_IDX as PassageMarkerI {
        newMarker = getPreviousInSequence(marker);
        if !(getNode(newMarker) != start) {
            currentAnchor = anchors;
            while !currentAnchor.is_null() {
                if markerFollowsPath(marker, (*currentAnchor).marker, targetPath, finish) != 0 {
                    untouchable = true_0 as boolean;
                    break;
                } else {
                    currentAnchor = (*currentAnchor).next;
                }
            }
            if !(untouchable != 0) {
                markerStart = getPassageMarkerStart(marker);
                pathMarker = targetPath;
                while getNode(pathMarker) != finish {
                    previousMarker = newMarker;
                    newMarker = addUncertainPassageMarker(
                        getPassageMarkerSequenceID(marker),
                        getNode(pathMarker),
                    );
                    setPassageMarkerStatus(newMarker, getPassageMarkerStatus(marker));
                    setPassageMarkerStart(newMarker, markerStart);
                    setPassageMarkerFinish(newMarker, markerStart);
                    setNextInSequence(previousMarker, newMarker);
                    setPreviousInSequence(previousMarker, newMarker);
                    setStartOffset(newMarker, 0 as Coordinate);
                    setFinishOffset(newMarker, 0 as Coordinate);
                    pathMarker = getNextInSequence(pathMarker);
                }
                setNextInSequence(newMarker, marker);
                setPreviousInSequence(newMarker, marker);
            }
        }
        marker = getNextInNode(marker);
    }
    destroyPassageMarkerList(&raw mut anchors);
}
unsafe extern "C" fn markerLeadsToArc(
    mut marker: PassageMarkerI,
    mut nodeA: *mut Node,
    mut nodeB: *mut Node,
) -> boolean {
    let mut current: PassageMarkerI = 0;
    let mut next: PassageMarkerI = 0;
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut twinB: *mut Node = getTwinNode(nodeB);
    current = marker;
    while current != NULL_IDX as PassageMarkerI {
        next = getNextInSequence(current);
        if getNode(current) == nodeA && getNode(next) == nodeB {
            return true_0 as boolean;
        }
        if getNode(current) == twinB && getNode(next) == twinA {
            return true_0 as boolean;
        }
        current = next;
    }
    return false_0 as boolean;
}
unsafe extern "C" fn remapEmptyPathOntoMiddlePath(
    mut emptyPath: PassageMarkerI,
    mut targetPath: PassageMarkerI,
) {
    let mut start: *mut Node = getNode(getPreviousInSequence(emptyPath));
    let mut finish: *mut Node = getNode(emptyPath);
    if markerLeadsToArc(targetPath, start, finish) == 0 {
        remapEmptyPathArcsOntoMiddlePathSimple(emptyPath, targetPath);
        remapEmptyPathMarkersOntoMiddlePathSimple(emptyPath, targetPath);
    } else {
        remapEmptyPathMarkersOntoMiddlePathDevious(emptyPath, targetPath);
    }
    if getNodePrevious(finish) == start {
        remapNodeTimesOntoForwardMiddlePath(finish, targetPath);
    }
    if getNodePrevious(getTwinNode(start)) == getTwinNode(finish) {
        remapNodeTimesOntoTwinMiddlePath(finish, targetPath);
    }
}
unsafe extern "C" fn reduceSlowNodes(mut slowMarker: PassageMarkerI, mut finish: *mut Node) {
    let mut marker: PassageMarkerI = 0;
    marker = slowMarker;
    while getNode(marker) != finish {
        reduceNode(getNode(marker));
        marker = getNextInSequence(marker);
    }
}
unsafe extern "C" fn destroyPaths() {
    let mut marker: PassageMarkerI = 0;
    while slowPath != NULL_IDX as PassageMarkerI {
        marker = slowPath;
        slowPath = getNextInSequence(marker);
        destroyPassageMarker(marker);
    }
    while fastPath != NULL_IDX as PassageMarkerI {
        marker = fastPath;
        fastPath = getNextInSequence(marker);
        destroyPassageMarker(marker);
    }
}
unsafe extern "C" fn mapDistancesOntoPaths() -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut totalDistance: Coordinate = 0 as Coordinate;
    marker = slowPath;
    while isTerminal(marker) == 0 {
        marker = getNextInSequence(marker);
        setPassageMarkerStart(marker, totalDistance);
        totalDistance = (totalDistance as ::core::ffi::c_long
            + getNodeLength(getNode(marker)) as ::core::ffi::c_long)
            as Coordinate;
        setPassageMarkerFinish(marker, totalDistance);
    }
    totalDistance = 0 as Coordinate;
    marker = fastPath;
    while isTerminal(marker) == 0 {
        marker = getNextInSequence(marker);
        setPassageMarkerStart(marker, totalDistance);
        totalDistance = (totalDistance as ::core::ffi::c_long
            + getNodeLength(getNode(marker)) as ::core::ffi::c_long)
            as Coordinate;
        setPassageMarkerFinish(marker, totalDistance);
    }
    return totalDistance;
}
unsafe extern "C" fn markerLeadsToNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut currentMarker: PassageMarkerI = 0;
    currentMarker = marker;
    while currentMarker != NULL_IDX as PassageMarkerI {
        if getNode(currentMarker) == node {
            return true_0 as boolean;
        }
        currentMarker = getNextInSequence(currentMarker);
    }
    return false_0 as boolean;
}
unsafe extern "C" fn transferNodeData(mut source: *mut Node, mut target: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinSource: *mut Node = getTwinNode(source);
    let mut twinTarget: *mut Node = getTwinNode(target);
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    if getNodePrevious(source) == source {
        setNodeTime(target, getNodeTime(source));
        setNodePrevious(target, target);
    }
    if !(getNodeTime(twinSource) == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double) {
        if getNodePrevious(twinSource) == twinSource {
            setNodeTime(twinTarget, getNodeTime(twinSource));
            setNodePrevious(twinTarget, twinTarget);
        } else if getNodeTime(twinTarget) == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double
            || getNodeTime(twinSource) < getNodeTime(twinTarget)
            || getNodeTime(twinSource) == getNodeTime(twinTarget)
                && isPreviousToNode(twinTarget, twinSource) == 0
        {
            setNodeTime(twinTarget, getNodeTime(twinSource));
            setNodePrevious(getNodePrevious(twinSource), twinTarget);
        }
    }
    if getNodePrevious(twinTarget) == source {
        setNodePrevious(target, twinTarget);
    }
    arc = getArc(source);
    while !arc.is_null() {
        destination = getDestination(arc);
        if getNodePrevious(destination) == source {
            setNodePrevious(target, destination);
        }
        arc = getNextArc(arc);
    }
    remapNodeFibHeapReferencesOntoNode(source, target);
    remapNodeFibHeapReferencesOntoNode(twinSource, twinTarget);
    if startingNode == source {
        startingNode = target;
    } else if startingNode == twinSource {
        startingNode = twinTarget;
    }
    if getNode(slowPath) == twinSource {
        slowPath = getNextInSequence(slowPath);
    }
    if getNode(fastPath) == twinSource {
        fastPath = getNextInSequence(fastPath);
    }
    if source == activeNode {
        activeNode = target;
        todo = todoLists.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(activeNode)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut *mut Ticket;
    }
    concatenateTodoLists(target, source);
    if twinSource == activeNode {
        activeNode = twinTarget;
        todo = todoLists.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(activeNode)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut *mut Ticket;
    }
}
#[cfg(not(feature = "single-coverage"))]
unsafe extern "C" fn concatenateNodesAndVaccinate(
    mut nodeA: *mut Node,
    mut nodeB: *mut Node,
    mut graph_0: *mut Graph,
) {
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut twinB: *mut Node = getTwinNode(nodeB);
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    while !getArc(nodeA).is_null() {
        destroyArc(getArc(nodeA), graph_0);
    }
    arc = getArc(nodeB);
    while !arc.is_null() {
        if getDestination(arc) != twinB {
            createAnalogousArc(nodeA, getDestination(arc), arc, graph_0);
        } else {
            createAnalogousArc(nodeA, twinA, arc, graph_0);
        }
        arc = getNextArc(arc);
    }
    marker = getMarker(nodeA);
    while marker != NULL_IDX as PassageMarkerI {
        if isTerminal(marker) != 0 {
            incrementFinishOffset(marker, getNodeLength(nodeB));
        }
        marker = getNextInNode(marker);
    }
    marker = getMarker(nodeB);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        if isInitial(marker) != 0 {
            extractPassageMarker(marker);
            transposePassageMarker(marker, nodeA);
            incrementStartOffset(marker, getNodeLength(nodeA));
        } else {
            disconnectNextPassageMarker(getPreviousInSequence(marker), graph_0);
        }
        marker = tmpMarker;
    }
    concatenateReadStarts(nodeA, nodeB, graph_0);
    appendDescriptors(nodeA, nodeB);
    setUniqueness(
        nodeA,
        (getUniqueness(nodeA) as ::core::ffi::c_int != 0
            || getUniqueness(nodeB) as ::core::ffi::c_int != 0) as ::core::ffi::c_int
            as boolean,
    );
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        incrementVirtualCoverage(nodeA, cat, getVirtualCoverage(nodeB, cat));
        incrementOriginalVirtualCoverage(nodeA, cat, getOriginalVirtualCoverage(nodeB, cat));
        cat += 1;
    }
    destroyNode(nodeB, graph_0);
}

#[cfg(feature = "single-coverage")]
unsafe extern "C" fn concatenateNodesAndVaccinate(
    mut nodeA: *mut Node,
    mut nodeB: *mut Node,
    mut graph_0: *mut Graph,
) {
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut twinB: *mut Node = getTwinNode(nodeB);
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    while !getArc(nodeA).is_null() {
        destroyArc(getArc(nodeA), graph_0);
    }
    arc = getArc(nodeB);
    while !arc.is_null() {
        if getDestination(arc) != twinB {
            createAnalogousArc(nodeA, getDestination(arc), arc, graph_0);
        } else {
            createAnalogousArc(nodeA, twinA, arc, graph_0);
        }
        arc = getNextArc(arc);
    }
    marker = getMarker(nodeA);
    while marker != NULL_IDX as PassageMarkerI {
        if isTerminal(marker) != 0 {
            incrementFinishOffset(marker, getNodeLength(nodeB));
        }
        marker = getNextInNode(marker);
    }
    marker = getMarker(nodeB);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        if isInitial(marker) != 0 {
            extractPassageMarker(marker);
            transposePassageMarker(marker, nodeA);
            incrementStartOffset(marker, getNodeLength(nodeA));
        } else {
            disconnectNextPassageMarker(getPreviousInSequence(marker), graph_0);
        }
        marker = tmpMarker;
    }
    concatenateReadStarts(nodeA, nodeB, graph_0);
    appendDescriptors(nodeA, nodeB);
    setUniqueness(
        nodeA,
        (getUniqueness(nodeA) as ::core::ffi::c_int != 0
            || getUniqueness(nodeB) as ::core::ffi::c_int != 0) as ::core::ffi::c_int
            as boolean,
    );
    incrementVirtualCoverage(nodeA, getVirtualCoverage(nodeB));
    destroyNode(nodeB, graph_0);
}
unsafe extern "C" fn simplifyNode(mut node: *mut Node) {
    let mut twin: *mut Node = getTwinNode(node);
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twinDestination: *mut Node = ::core::ptr::null_mut::<Node>();
    if hasSingleArc(node) == 0 {
        return;
    }
    destination = getDestination(getArc(node));
    twinDestination = getTwinNode(destination);
    while hasSingleArc(node) as ::core::ffi::c_int != 0
        && hasSingleArc(twinDestination) as ::core::ffi::c_int != 0
        && destination != twin
        && destination != node
    {
        transferNodeData(destination, node);
        concatenateNodesAndVaccinate(node, destination, graph);
        if hasSingleArc(node) == 0 {
            return;
        }
        destination = getDestination(getArc(node));
        twinDestination = getTwinNode(destination);
    }
}
unsafe extern "C" fn concatenatePathNodes(mut pathStart: PassageMarkerI) {
    let mut pathMarker: PassageMarkerI = 0;
    pathMarker = pathStart;
    while pathMarker != NULL_IDX as PassageMarkerI {
        simplifyNode(getNode(pathMarker));
        pathMarker = getNextInSequence(pathMarker);
    }
}
pub const SLOW_TO_FAST: ::core::ffi::c_int = true_0;
pub const FAST_TO_SLOW: ::core::ffi::c_int = false_0;
unsafe extern "C" fn cleanUpRedundancy() {
    let mut slowMarker: PassageMarkerI = getNextInSequence(slowPath);
    let mut fastMarker: PassageMarkerI = getNextInSequence(fastPath);
    let mut slowLength: Coordinate = 0;
    let mut fastLength: Coordinate = 0;
    let mut fastConstraint: Coordinate = 0 as Coordinate;
    let mut slowConstraint: Coordinate = 0 as Coordinate;
    let mut finalLength: Coordinate = 0;
    let mut slowNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut fastNode: *mut Node = ::core::ptr::null_mut::<Node>();
    mapSlowOntoFast();
    finalLength = mapDistancesOntoPaths();
    while slowMarker != NULL_IDX as PassageMarkerI && fastMarker != NULL_IDX as PassageMarkerI {
        if isTerminal(slowMarker) != 0 {
            slowLength = finalLength;
        } else {
            if getPassageMarkerFinish(slowMarker) != 0 as Coordinate {
                slowLength = *slowToFastMapping
                    .offset((getPassageMarkerFinish(slowMarker) - 1 as Coordinate) as isize);
            } else {
                slowLength = *slowToFastMapping.offset(0 as ::core::ffi::c_int as isize);
            }
            if slowLength < slowConstraint {
                slowLength = slowConstraint;
            }
        }
        fastLength = getPassageMarkerFinish(fastMarker) - 1 as Coordinate;
        if fastLength < fastConstraint {
            fastLength = fastConstraint;
        }
        slowNode = getNode(slowMarker);
        fastNode = getNode(fastMarker);
        if slowNode == fastNode {
            if fastLength > slowLength {
                slowConstraint = fastLength;
            } else if fastLength < slowLength {
                fastConstraint = slowLength;
            }
            slowMarker = getNextInSequence(slowMarker);
            fastMarker = getNextInSequence(fastMarker);
        } else if slowNode == getTwinNode(fastNode) {
            if fastLength > slowLength {
                slowConstraint = fastLength;
            } else if fastLength < slowLength {
                fastConstraint = slowLength;
            }
            slowMarker = getNextInSequence(slowMarker);
            fastMarker = getNextInSequence(fastMarker);
            foldSymmetricalNode(fastNode);
        } else if markerLeadsToNode(slowMarker, fastNode) != 0 {
            reduceSlowNodes(slowMarker, fastNode);
            remapEmptyPathOntoMiddlePath(fastMarker, slowMarker);
            while getNode(slowMarker) != fastNode {
                slowMarker = getNextInSequence(slowMarker);
            }
        } else if markerLeadsToNode(fastMarker, slowNode) != 0 {
            remapEmptyPathOntoMiddlePath(slowMarker, fastMarker);
            while getNode(fastMarker) != slowNode {
                fastMarker = getNextInSequence(fastMarker);
            }
        } else if slowLength == fastLength {
            remapNodeOntoNeighbour(slowNode, slowMarker, fastNode, fastMarker);
            slowMarker = getNextInSequence(slowMarker);
            fastMarker = getNextInSequence(fastMarker);
        } else if slowLength < fastLength {
            remapBackOfNodeOntoNeighbour(
                fastNode,
                fastMarker,
                slowNode,
                slowMarker,
                FAST_TO_SLOW as boolean,
            );
            slowMarker = getNextInSequence(slowMarker);
        } else {
            remapBackOfNodeOntoNeighbour(
                slowNode,
                slowMarker,
                fastNode,
                fastMarker,
                SLOW_TO_FAST as boolean,
            );
            fastMarker = getNextInSequence(fastMarker);
        }
        fflush(stdout);
    }
    while isInitial(slowPath) == 0 {
        slowPath = getPreviousInSequence(slowPath);
    }
    while isInitial(fastPath) == 0 {
        fastPath = getPreviousInSequence(fastPath);
    }
    if slowMarker != NULL_IDX as PassageMarkerI {
        concatenatePathNodes(slowPath);
    } else {
        concatenatePathNodes(fastPath);
    }
    destroyPaths();
}
unsafe extern "C" fn pathContainsReference(mut path: PassageMarkerI) -> boolean {
    let mut marker: PassageMarkerI = 0;
    let mut marker2: PassageMarkerI = 0;
    marker = getNextInSequence(path);
    while isTerminal(marker) == 0 {
        marker2 = getMarker(getNode(marker));
        while marker2 != NULL_IDX as PassageMarkerI {
            if marker2 != marker
                && *sequenceCategories
                    .offset((getAbsolutePassMarkerSeqID(marker2) - 1 as IDnum) as isize)
                    as ::core::ffi::c_int
                    == REFERENCE
            {
                return true_0 as boolean;
            }
            marker2 = getNextInNode(marker2);
        }
        marker = getNextInSequence(marker);
    }
    return false_0 as boolean;
}
unsafe extern "C" fn comparePaths(mut destination: *mut Node, mut origin: *mut Node) {
    let mut slowLength: IDnum = 0;
    let mut fastLength: IDnum = 0;
    let mut fastNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut slowNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut i: IDnum = 0;
    let mut marker: PassageMarkerI = 0;
    fastLength = 0 as ::core::ffi::c_int as IDnum;
    slowLength = fastLength;
    fastNode = destination;
    slowNode = origin;
    while fastNode != slowNode {
        if getNodeTime(fastNode) > getNodeTime(slowNode) {
            fastLength += 1;
            fastNode = getNodePrevious(fastNode);
        } else if getNodeTime(fastNode) < getNodeTime(slowNode) {
            slowLength += 1;
            slowNode = getNodePrevious(slowNode);
        } else if isPreviousToNode(slowNode, fastNode) != 0 {
            while fastNode != slowNode {
                fastLength += 1;
                fastNode = getNodePrevious(fastNode);
            }
        } else if isPreviousToNode(fastNode, slowNode) != 0 {
            while slowNode != fastNode {
                slowLength += 1;
                slowNode = getNodePrevious(slowNode);
            }
        } else {
            fastLength += 1;
            fastNode = getNodePrevious(fastNode);
            slowLength += 1;
            slowNode = getNodePrevious(slowNode);
        }
        if slowLength > MAXNODELENGTH as IDnum || fastLength > MAXNODELENGTH as IDnum {
            return;
        }
    }
    if fastLength == 0 as IDnum {
        return;
    }
    fastPath = addUncertainPassageMarker(1 as IDnum, destination);
    setPassageMarkerStatus(fastPath, true_0 as boolean);
    i = 0 as ::core::ffi::c_int as IDnum;
    while i < fastLength {
        marker = addUncertainPassageMarker(1 as IDnum, getNodePrevious(getNode(fastPath)));
        setPassageMarkerStatus(marker, true_0 as boolean);
        connectPassageMarkers(marker, fastPath, graph);
        fastPath = marker;
        i += 1;
    }
    slowPath = addUncertainPassageMarker(2 as IDnum, destination);
    setPassageMarkerStatus(slowPath, true_0 as boolean);
    marker = addUncertainPassageMarker(2 as IDnum, origin);
    setPassageMarkerStatus(marker, true_0 as boolean);
    connectPassageMarkers(marker, slowPath, graph);
    slowPath = marker;
    i = 0 as ::core::ffi::c_int as IDnum;
    while i < slowLength {
        marker = addUncertainPassageMarker(2 as IDnum, getNodePrevious(getNode(slowPath)));
        setPassageMarkerStatus(marker, true_0 as boolean);
        connectPassageMarkers(marker, slowPath, graph);
        slowPath = marker;
        i += 1;
    }
    if pathContainsReference(fastPath) as ::core::ffi::c_int != 0
        && pathContainsReference(slowPath) as ::core::ffi::c_int != 0
    {
        destroyPaths();
        return;
    }
    if extractSequence(fastPath, fastSequence) == 0 || extractSequence(slowPath, slowSequence) == 0
    {
        destroyPaths();
        return;
    }
    if compareSequences(fastSequence, slowSequence) != 0 {
        cleanUpRedundancy();
        return;
    }
    destroyPaths();
}
unsafe extern "C" fn tourBusArc(mut origin: *mut Node, mut arc: *mut Arc, mut originTime: Time) {
    let mut destination: *mut Node = getDestination(arc);
    let mut arcTime: Time = 0.;
    let mut totalTime: Time = 0.;
    let mut destinationTime: Time = 0.;
    let mut nodeIndex: IDnum = getNodeID(destination) + nodeCount(graph);
    let mut oldPrevious: *mut Node = *previous.offset(nodeIndex as isize);
    if oldPrevious == origin
        || getNodeStatus(destination) as ::core::ffi::c_int == 1 as ::core::ffi::c_int
    {
        return;
    }
    arcTime = getNodeLength(origin) as Time / getMultiplicity(arc) as Time;
    totalTime = originTime + arcTime;
    destinationTime = *times.offset(nodeIndex as isize);
    if destinationTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
        setNodeTime(destination, totalTime);
        let ref mut fresh12 = *dheapNodes.offset(nodeIndex as isize);
        *fresh12 = insertNodeIntoDHeap(dheap, totalTime, destination);
        let ref mut fresh13 = *previous.offset(nodeIndex as isize);
        *fresh13 = origin;
        return;
    } else if destinationTime > totalTime {
        if (*dheapNodes.offset(nodeIndex as isize)).is_null() {
            return;
        }
        setNodeTime(destination, totalTime);
        replaceKeyInDHeap(dheap, *dheapNodes.offset(nodeIndex as isize), totalTime);
        let ref mut fresh14 = *previous.offset(nodeIndex as isize);
        *fresh14 = origin;
        comparePaths(destination, oldPrevious);
        return;
    } else {
        if destinationTime == getNodeTime(origin)
            && isPreviousToNode(destination, origin) as ::core::ffi::c_int != 0
        {
            return;
        }
        comparePaths(destination, origin);
    };
}
unsafe extern "C" fn initializeTodoLists() {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut tkt: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut nodes: IDnum = nodeCount(graph);
    let mut currentList: *mut *mut Ticket = ::core::ptr::null_mut::<*mut Ticket>();
    let mut currentTicket: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut tmp: *mut Ticket = ::core::ptr::null_mut::<Ticket>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    velvetLog(b"Initializing todo lists\n\0" as *const u8 as *const ::core::ffi::c_char);
    index = -nodes;
    while index <= nodes {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            currentList = todoLists.offset((index + nodes) as isize) as *mut *mut Ticket;
            *currentList = ::core::ptr::null_mut::<Ticket>();
            arc = getArc(node);
            while !arc.is_null() {
                destination = getDestination(arc);
                if !(destination == node) {
                    tkt = newTicket();
                    (*tkt).id_a = getNodeID(destination);
                    currentTicket = *currentList;
                    if currentTicket.is_null() || (*currentTicket).id_a > (*tkt).id_a {
                        (*tkt).next = currentTicket;
                        *currentList = tkt;
                    } else {
                        while !(*currentTicket).next.is_null()
                            && (*(*currentTicket).next).id_a < (*tkt).id_a
                        {
                            currentTicket = (*currentTicket).next;
                        }
                        tmp = (*currentTicket).next;
                        (*currentTicket).next = tkt;
                        (*tkt).next = tmp;
                    }
                }
                arc = getNextArc(arc);
            }
        }
        index += 1;
    }
    velvetLog(b"Done with initilization\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn tourBusNode(mut node: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeTime: Time = getNodeTime(node);
    let mut id: IDnum = 0;
    dbgCounter += 1;
    if dbgCounter % 10000 as IDnum == 0 as IDnum {
        velvetLog(
            b"%li / %li nodes visited\n\0" as *const u8 as *const ::core::ffi::c_char,
            dbgCounter as ::core::ffi::c_long,
            nodeCount(graph) as ::core::ffi::c_long,
        );
        fflush(stdout);
    }
    setSingleNodeStatus(node, 2 as boolean);
    activeNode = node;
    todo = todoLists.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(activeNode)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut *mut Ticket;
    done = ::core::ptr::null_mut::<Ticket>();
    loop {
        id = nextTodoTicket();
        if !(id != 0 as IDnum) {
            break;
        }
        destination = getNodeInGraph(graph, id);
        if destination.is_null() {
            continue;
        }
        arc = getArcBetweenNodes(activeNode, destination, graph);
        if arc.is_null() {
            continue;
        }
        tourBusArc(activeNode, arc, nodeTime);
    }
    freeDoneTickets();
}
unsafe extern "C" fn getTipLength(mut node: *mut Node) -> Coordinate {
    let mut current: *mut Node = getTwinNode(node);
    let mut length: Coordinate = 0 as Coordinate;
    if simpleArcCount(current) > 1 as ::core::ffi::c_int {
        return getNodeLength(node);
    }
    while !current.is_null()
        && simpleArcCount(getTwinNode(current)) < 2 as ::core::ffi::c_int
        && simpleArcCount(current) < 2 as ::core::ffi::c_int
    {
        length = (length as ::core::ffi::c_long + getNodeLength(current) as ::core::ffi::c_long)
            as Coordinate;
        current = getDestination(getArc(current));
    }
    return length;
}
#[no_mangle]
pub unsafe extern "C" fn clipTipsHard(mut graph_0: *mut Graph, mut conserveLong: boolean) {
    let mut index: IDnum = 0;
    let mut current: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut modified: boolean = true_0 as boolean;
    let mut Wordlength: ::core::ffi::c_int = getWordLength(graph_0);
    let mut marker: PassageMarkerI = 0;
    velvetLog(
        b"Clipping short tips off graph, drastic\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    while modified != 0 {
        modified = false_0 as boolean;
        index = 1 as ::core::ffi::c_int as IDnum;
        while index <= nodeCount(graph_0) {
            current = getNodeInGraph(graph_0, index);
            if !current.is_null() {
                if !(conserveLong as ::core::ffi::c_int != 0 && getMarker(current) != 0) {
                    twin = getTwinNode(current);
                    if getArc(current).is_null()
                        && getTipLength(current)
                            < (2 as ::core::ffi::c_int * Wordlength) as Coordinate
                    {
                        loop {
                            marker = getMarker(current);
                            if !(marker != 0) {
                                break;
                            }
                            if isInitial(marker) == 0 && isTerminal(marker) == 0 {
                                deleteNextPassageMarker(getPreviousInSequence(marker), graph_0);
                            }
                            destroyPassageMarker(marker);
                        }
                        destroyNode(current, graph_0);
                        modified = true_0 as boolean;
                    } else if getArc(twin).is_null()
                        && getTipLength(twin) < (2 as ::core::ffi::c_int * Wordlength) as Coordinate
                    {
                        loop {
                            marker = getMarker(current);
                            if !(marker != 0) {
                                break;
                            }
                            if isInitial(marker) == 0 && isTerminal(marker) == 0 {
                                deleteNextPassageMarker(getPreviousInSequence(marker), graph_0);
                            }
                            destroyPassageMarker(marker);
                        }
                        destroyNode(twin, graph_0);
                        modified = true_0 as boolean;
                    }
                }
            }
            index += 1;
        }
    }
    concatenateGraph(graph_0);
    velvetLog(
        b"%li nodes left\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeCount(graph_0) as ::core::ffi::c_long,
    );
}
unsafe extern "C" fn tourBus(mut startingPoint: *mut Node) {
    let mut currentNode: *mut Node = startingPoint;
    let mut nodeID: IDnum = getNodeID(startingPoint) + nodeCount(graph);
    *times.offset(nodeID as isize) = 0 as ::core::ffi::c_int as Time;
    let ref mut fresh15 = *previous.offset(nodeID as isize);
    *fresh15 = currentNode;
    while !currentNode.is_null() {
        let ref mut fresh16 =
            *dheapNodes.offset((getNodeID(currentNode) + nodeCount(graph)) as isize);
        *fresh16 = ::core::ptr::null_mut::<DFibHeapNode>();
        tourBusNode(currentNode);
        currentNode = removeNextNodeFromDHeap(dheap);
    }
}
#[no_mangle]
pub unsafe extern "C" fn correctGraph(
    mut argGraph: *mut Graph,
    mut argSequenceLengths: *mut ShortLength,
    mut argSequenceCategories: *mut Category,
    mut conserveLong: boolean,
) {
    let mut nodes: IDnum = 0;
    let mut index: IDnum = 0;
    let mut FmatrixMem: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    graph = argGraph;
    WORDLENGTH = getWordLength(graph);
    sequenceLengths = argSequenceLengths;
    sequenceCategories = argSequenceCategories;
    dbgCounter = 0 as ::core::ffi::c_int as IDnum;
    velvetLog(
        b"Correcting graph with cutoff %f\n\0" as *const u8 as *const ::core::ffi::c_char,
        MAXDIVERGENCE,
    );
    nodes = nodeCount(graph);
    times = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<Time>() as size_t,
        b"Time\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Time;
    previous = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Node>() as size_t,
        b"Node *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Node;
    dheapNodes = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut DFibHeapNode>() as size_t,
        b"DFibHeapNode *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut DFibHeapNode;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < 2 as IDnum * nodeCount(graph) + 1 as IDnum {
        *times.offset(index as isize) = -(1 as ::core::ffi::c_int) as Time;
        let ref mut fresh17 = *previous.offset(index as isize);
        *fresh17 = ::core::ptr::null_mut::<Node>();
        let ref mut fresh18 = *dheapNodes.offset(index as isize);
        *fresh18 = ::core::ptr::null_mut::<DFibHeapNode>();
        index += 1;
    }
    dheap = newDFibHeap();
    fastSequence = newTightString(MAXREADLENGTH as Coordinate);
    slowSequence = newTightString(MAXREADLENGTH as Coordinate);
    fastToSlowMapping = callocOrExit3(
        (MAXREADLENGTH + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    slowToFastMapping = callocOrExit3(
        (MAXREADLENGTH + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    Fmatrix = mallocOrExit3(
        (MAXREADLENGTH + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t,
        b"double *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_double;
    FmatrixMem = callocOrExit3(
        ((MAXREADLENGTH + 1 as ::core::ffi::c_int) * (MAXREADLENGTH + 1 as ::core::ffi::c_int))
            as size_t,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        b"double\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_double;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < MAXREADLENGTH as IDnum + 1 as IDnum {
        let ref mut fresh19 = *Fmatrix.offset(index as isize);
        *fresh19 = FmatrixMem.offset((index * (MAXREADLENGTH as IDnum + 1 as IDnum)) as isize);
        index += 1;
    }
    eligibleStartingPoints = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    progressStatus = callocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<boolean>() as size_t,
        b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut boolean;
    todoLists = callocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Ticket>() as size_t,
        b"Ticket *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Ticket;
    resetNodeStatus(graph);
    determineEligibleStartingPoints();
    initializeTodoLists();
    activateArcLookupTable(graph);
    loop {
        startingNode = nextStartingPoint();
        if startingNode.is_null() {
            break;
        }
        tourBus(startingNode);
        updateNodeStatus(startingNode);
    }
    deactivateArcLookupTable(graph);
    concatenateGraph(graph);
    clipTipsHard(graph, conserveLong);
    free(times as *mut ::core::ffi::c_void);
    free(previous as *mut ::core::ffi::c_void);
    free(dheapNodes as *mut ::core::ffi::c_void);
    destroyDHeap(dheap);
    destroyTightString(fastSequence);
    destroyTightString(slowSequence);
    free(fastToSlowMapping as *mut ::core::ffi::c_void);
    free(slowToFastMapping as *mut ::core::ffi::c_void);
    free(Fmatrix as *mut ::core::ffi::c_void);
    free(FmatrixMem as *mut ::core::ffi::c_void);
    free(eligibleStartingPoints as *mut ::core::ffi::c_void);
    free(progressStatus as *mut ::core::ffi::c_void);
    free(todoLists as *mut ::core::ffi::c_void);
    if !ticketMemory.is_null() {
        destroyRecycleBin(ticketMemory);
    }
    free(sequenceLengths as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn setMaxReadLength(mut value: ::core::ffi::c_int) {
    if value < 0 as ::core::ffi::c_int {
        velvetLog(
            b"Negative branch length %i!\n\0" as *const u8 as *const ::core::ffi::c_char,
            value,
        );
        velvetLog(b"Exiting...\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    MAXREADLENGTH = value;
    MAXNODELENGTH = 2 as ::core::ffi::c_int * value;
}
#[no_mangle]
pub unsafe extern "C" fn setMaxGaps(mut value: ::core::ffi::c_int) {
    if value < 0 as ::core::ffi::c_int {
        velvetLog(
            b"Negative max gap count %i!\n\0" as *const u8 as *const ::core::ffi::c_char,
            value,
        );
        velvetLog(b"Exiting...\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    MAXGAPS = value;
}
#[no_mangle]
pub unsafe extern "C" fn setMaxDivergence(mut value: ::core::ffi::c_double) {
    if value < 0 as ::core::ffi::c_int as ::core::ffi::c_double
        || value > 1 as ::core::ffi::c_int as ::core::ffi::c_double
    {
        velvetLog(
            b"Divergence rate %lf out of bounds [0,1]!\n\0" as *const u8
                as *const ::core::ffi::c_char,
            value,
        );
        velvetLog(b"Exiting...\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    MAXDIVERGENCE = value;
}
pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::dfib::dfibheap;
pub use crate::src::dfib::dfibheap_el;
pub use crate::src::fib::fibheap;
pub use crate::src::fib::fibheap_el;
pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::graphStats::passageList_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;
