// Rust translation of Velvet src/readCoherentGraph.c. See LICENSE.txt and CREDITS.txt.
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
    fn destroyNode(node: *mut Node, graph_0: *mut Graph);
    fn getNodeInGraph(graph_0: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn arcCount(node: *mut Node) -> ::core::ffi::c_int;
    fn getArc(node: *mut Node) -> *mut Arc;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn appendDescriptors(target: *mut Node, source: *mut Node);
    fn appendSequence(
        node: *mut Node,
        reads: *mut TightString,
        guide: PassageMarkerI,
        graph_0: *mut Graph,
    );
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn getNodeReads(node: *mut Node, graph_0: *mut Graph) -> *mut ShortReadMarker;
    fn getNodeReadCount(node: *mut Node, graph_0: *mut Graph) -> IDnum;
    #[cfg(not(feature = "single-coverage"))]
    fn incrementVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(feature = "single-coverage")]
    fn incrementVirtualCoverage(node: *mut Node, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn getVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    #[cfg(feature = "single-coverage")]
    fn getVirtualCoverage(node: *mut Node) -> Coordinate;
    fn getTotalCoverage(node: *mut Node) -> Coordinate;
    #[cfg(not(feature = "single-coverage"))]
    fn incrementOriginalVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn getOriginalVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    fn setSingleNodeStatus(node: *mut Node, status: boolean);
    fn getNodeStatus(node: *mut Node) -> boolean;
    fn setUniqueness(node: *mut Node, value: boolean);
    fn getUniqueness(node: *mut Node) -> boolean;
    fn createAnalogousArc(
        origin: *mut Node,
        destination: *mut Node,
        refArc: *mut Arc,
        graph_0: *mut Graph,
    );
    fn destroyArc(arc: *mut Arc, graph_0: *mut Graph);
    fn getDestination(arc: *mut Arc) -> *mut Node;
    fn getNextArc(arc: *mut Arc) -> *mut Arc;
    fn getShortReadMarkerAtIndex(array: *mut ShortReadMarker, index: IDnum)
        -> *mut ShortReadMarker;
    fn getShortReadMarkerPosition(marker: *mut ShortReadMarker) -> Coordinate;
    fn setShortReadMarkerPosition(marker: *mut ShortReadMarker, position: Coordinate);
    fn nodeCount(graph_0: *mut Graph) -> IDnum;
    fn renumberNodes(graph_0: *mut Graph);
    fn getWordLength(graph_0: *mut Graph) -> ::core::ffi::c_int;
    fn resetNodeStatus(graph_0: *mut Graph);
    fn readStartsAreActivated(graph_0: *mut Graph) -> boolean;
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
    fn destroyPassageMarker(marker: PassageMarkerI);
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn extractPassageMarker(marker: PassageMarkerI);
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn getPassageMarkerLength(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn getFinishOffset(marker: PassageMarkerI) -> Coordinate;
    fn incrementFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn getTwinMarker(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn getPreviousInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn isTerminal(marker: PassageMarkerI) -> boolean;
    fn isInitial(marker: PassageMarkerI) -> boolean;
    fn disconnectNextPassageMarker(marker: PassageMarkerI, graph_0: *mut Graph);
    fn concatenateReadStarts(nodeA: *mut Node, nodeB: *mut Node, graph_0: *mut Graph);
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
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Probability;
pub use crate::src::globals::Quality;
pub type TightString = tString_st;

pub type ReadSet = readSet_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;

pub type PassageMarkerList = passageList_st;
pub type RecycleBin = recycleBin_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct rb_connection_st {
    pub node: *mut Node,
    pub marker: PassageMarkerI,
    pub next: *mut RBConnection,
    pub multiplicity: IDnum,
}
pub type RBConnection = rb_connection_st;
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
pub const LONG_NODE_CUTOFF: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const LN2: ::core::ffi::c_double = 0.693147f64;
pub const PROBABILITY_CUTOFF: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut path: PassageMarkerI = NULL_IDX as PassageMarkerI;
static mut listMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
static mut expected_coverage: ::core::ffi::c_double =
    1 as ::core::ffi::c_int as ::core::ffi::c_double;
static mut sequences: *mut TightString = ::core::ptr::null::<TightString>() as *mut TightString;
static mut MULTIPLICITY_CUTOFF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
static mut multCounter: IDnum = 0 as IDnum;
static mut dbgCounter: IDnum = 0 as IDnum;
static mut nullCounter: IDnum = 0 as IDnum;
static mut nodeListMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
pub const BLOCKSIZE: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
unsafe extern "C" fn allocateRBConnection() -> *mut RBConnection {
    if nodeListMemory.is_null() {
        nodeListMemory = newRecycleBin(::core::mem::size_of::<RBConnection>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(nodeListMemory) as *mut RBConnection;
}
unsafe extern "C" fn deallocateRBConnection(mut nodeList: *mut RBConnection) {
    deallocatePointer(nodeListMemory, nodeList as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn isUniqueSolexa(mut node: *mut Node) -> boolean {
    let mut nodeLength: Coordinate = getNodeLength(node);
    let mut nodeCoverage: Coordinate = 0;
    let mut nodeDensity: ::core::ffi::c_double = 0.;
    let mut probability: ::core::ffi::c_double = 0.;
    nodeCoverage = getTotalCoverage(node);
    if nodeLength > LONG_NODE_CUTOFF as Coordinate {
        nodeDensity = nodeCoverage as ::core::ffi::c_double / nodeLength as ::core::ffi::c_double;
        probability = LN2 / 2 as ::core::ffi::c_int as ::core::ffi::c_double
            + nodeLength as ::core::ffi::c_double
                / (2 as ::core::ffi::c_int as ::core::ffi::c_double * expected_coverage)
                * (expected_coverage * expected_coverage
                    - nodeDensity * nodeDensity / 2 as ::core::ffi::c_int as ::core::ffi::c_double);
        return (probability > PROBABILITY_CUTOFF as ::core::ffi::c_double) as ::core::ffi::c_int
            as boolean;
    }
    return false_0 as boolean;
}
unsafe extern "C" fn identifyUniqueNodes(
    mut isUniqueFunction: Option<unsafe extern "C" fn(*mut Node) -> boolean>,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counter: IDnum = 0 as IDnum;
    velvetLog(b"Identifying unique nodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            setUniqueness(
                node,
                isUniqueFunction.expect("non-null function pointer")(node),
            );
            if getUniqueness(node) != 0 {
                counter += 1;
            }
        }
        index += 1;
    }
    velvetLog(
        b"Done, %li unique nodes counted\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
}
unsafe extern "C" fn uniqueNodesConnect(mut startingNode: *mut Node) -> boolean {
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut startMarker: PassageMarkerI = 0;
    let mut currentMarker: PassageMarkerI = 0;
    let mut newList: *mut RBConnection = ::core::ptr::null_mut::<RBConnection>();
    let mut list: *mut RBConnection = ::core::ptr::null_mut::<RBConnection>();
    let mut multipleHits: boolean = false_0 as boolean;
    if arcCount(startingNode) == 0 as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    if getMarker(startingNode) == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    dbgCounter += 1;
    startMarker = getMarker(startingNode);
    while startMarker != NULL_IDX as PassageMarkerI {
        if !(getFinishOffset(startMarker)
            > (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate)
        {
            currentMarker = getNextInSequence(startMarker);
            while currentMarker != NULL_IDX as PassageMarkerI {
                if getUniqueness(getNode(currentMarker)) == 0 {
                    currentMarker = getNextInSequence(currentMarker);
                } else if getNodeStatus(getNode(currentMarker)) != 0 {
                    if getStartOffset(currentMarker)
                        > (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate
                    {
                        break;
                    }
                    newList = list;
                    while !newList.is_null() {
                        if (*newList).node == getNode(currentMarker) {
                            (*newList).multiplicity += 1;
                            break;
                        } else {
                            newList = (*newList).next;
                        }
                    }
                    if newList.is_null() {
                        abort();
                    }
                    break;
                } else {
                    if getStartOffset(currentMarker)
                        > (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate
                    {
                        break;
                    }
                    setSingleNodeStatus(getNode(currentMarker), true_0 as boolean);
                    newList = allocateRBConnection();
                    (*newList).node = getNode(currentMarker);
                    (*newList).multiplicity = 1 as ::core::ffi::c_int as IDnum;
                    (*newList).marker = startMarker;
                    (*newList).next = list;
                    list = newList;
                    break;
                }
            }
        }
        startMarker = getNextInNode(startMarker);
    }
    while !list.is_null() {
        newList = list;
        list = (*newList).next;
        setSingleNodeStatus((*newList).node, false_0 as boolean);
        if (*newList).multiplicity >= MULTIPLICITY_CUTOFF as IDnum {
            if destination.is_null() {
                destination = (*newList).node;
                path = (*newList).marker;
            } else if destination != (*newList).node {
                multipleHits = true_0 as boolean;
            }
        }
        deallocateRBConnection(newList);
    }
    if multipleHits != 0 {
        multCounter += 1;
        setUniqueness(startingNode, false_0 as boolean);
        return false_0 as boolean;
    }
    if destination.is_null()
        || destination == startingNode
        || destination == getTwinNode(startingNode)
    {
        nullCounter += 1;
        return false_0 as boolean;
    }
    startMarker = getMarker(getTwinNode(destination));
    while startMarker != NULL_IDX as PassageMarkerI {
        if !(getFinishOffset(startMarker)
            > (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate)
        {
            currentMarker = getNextInSequence(startMarker);
            while currentMarker != NULL_IDX as PassageMarkerI {
                if getUniqueness(getNode(currentMarker)) == 0 {
                    currentMarker = getNextInSequence(currentMarker);
                } else if getNodeStatus(getNode(currentMarker)) != 0 {
                    if getStartOffset(currentMarker)
                        > (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate
                    {
                        break;
                    }
                    newList = list;
                    while !newList.is_null() {
                        if (*newList).node == getNode(currentMarker) {
                            (*newList).multiplicity += 1;
                            break;
                        } else {
                            newList = (*newList).next;
                        }
                    }
                    if newList.is_null() {
                        abort();
                    }
                    break;
                } else {
                    if getStartOffset(currentMarker)
                        > (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate
                    {
                        break;
                    }
                    setSingleNodeStatus(getNode(currentMarker), true_0 as boolean);
                    newList = allocateRBConnection();
                    (*newList).node = getNode(currentMarker);
                    (*newList).multiplicity = 1 as ::core::ffi::c_int as IDnum;
                    (*newList).next = list;
                    list = newList;
                    break;
                }
            }
        }
        startMarker = getNextInNode(startMarker);
    }
    while !list.is_null() {
        newList = list;
        list = (*newList).next;
        setSingleNodeStatus((*newList).node, false_0 as boolean);
        if (*newList).multiplicity >= MULTIPLICITY_CUTOFF as IDnum
            && (*newList).node != getTwinNode(startingNode)
        {
            multipleHits = true_0 as boolean;
        }
        deallocateRBConnection(newList);
    }
    if multipleHits != 0 {
        multCounter += 1;
        setUniqueness(destination, false_0 as boolean);
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
unsafe extern "C" fn goesToNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut current: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(marker);
    let mut twinStart: *mut Node = getTwinNode(start);
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    current = getNextInSequence(marker);
    while current != NULL_IDX as PassageMarkerI {
        currentNode = getNode(current);
        if currentNode == start || currentNode == twinStart {
            return false_0 as boolean;
        } else if currentNode == node {
            return true_0 as boolean;
        } else if getUniqueness(currentNode) != 0 {
            return false_0 as boolean;
        }
        current = getNextInSequence(current);
    }
    return false_0 as boolean;
}
unsafe extern "C" fn updateMembers(mut bypass_0: *mut Node, mut nextNode: *mut Node) {
    let mut marker: PassageMarkerI = 0;
    let mut next: PassageMarkerI = 0;
    let mut tmp: PassageMarkerI = 0;
    let mut nextLength: Coordinate = getNodeLength(nextNode);
    marker = getMarker(bypass_0);
    while marker != NULL_IDX as PassageMarkerI {
        tmp = getNextInNode(marker);
        if isTerminal(marker) == 0 && getNode(getNextInSequence(marker)) == nextNode {
            next = getNextInSequence(marker);
            disconnectNextPassageMarker(marker, graph);
            destroyPassageMarker(next);
        } else if getUniqueness(nextNode) as ::core::ffi::c_int != 0
            && goesToNode(marker, nextNode) as ::core::ffi::c_int != 0
        {
            while getNode(getNextInSequence(marker)) != nextNode {
                next = getNextInSequence(marker);
                disconnectNextPassageMarker(marker, graph);
                destroyPassageMarker(next);
            }
            next = getNextInSequence(marker);
            disconnectNextPassageMarker(marker, graph);
            destroyPassageMarker(next);
        } else if isTerminal(marker) == 0 && getFinishOffset(marker) == 0 as Coordinate {
            next = getNextInSequence(marker);
            incrementFinishOffset(marker, nextLength);
        } else {
            incrementFinishOffset(marker, nextLength);
        }
        marker = tmp;
    }
}
unsafe extern "C" fn admitGroupies(mut source: *mut Node, mut bypass_0: *mut Node) {
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    marker = getMarker(source);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        extractPassageMarker(marker);
        transposePassageMarker(marker, bypass_0);
        incrementFinishOffset(getTwinMarker(marker), getNodeLength(bypass_0));
        marker = tmpMarker;
    }
}
unsafe extern "C" fn adjustShortReads(mut target: *mut Node, mut pathMarker: PassageMarkerI) {
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetLength: IDnum = 0;
    let mut index: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    targetArray = getNodeReads(getTwinNode(target), graph);
    targetLength = getNodeReadCount(getTwinNode(target), graph);
    nodeLength = getPassageMarkerLength(pathMarker);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < targetLength {
        marker = getShortReadMarkerAtIndex(targetArray, index);
        position = getShortReadMarkerPosition(marker);
        position =
            (position as ::core::ffi::c_long + nodeLength as ::core::ffi::c_long) as Coordinate;
        setShortReadMarkerPosition(marker, position);
        index += 1;
    }
}
#[cfg(not(feature = "single-coverage"))]
unsafe extern "C" fn bypass() -> *mut Node {
    let mut bypass_0: *mut Node = getNode(path);
    let mut next: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nextMarker: PassageMarkerI = 0;
    while !getArc(bypass_0).is_null() {
        destroyArc(getArc(bypass_0), graph);
    }
    while isTerminal(path) == 0 {
        nextMarker = getNextInSequence(path);
        next = getNode(nextMarker);
        while next == bypass_0 {
            disconnectNextPassageMarker(path, graph);
            destroyPassageMarker(nextMarker);
            nextMarker = getNextInSequence(path);
            next = getNode(nextMarker);
        }
        if next.is_null() {
            return bypass_0;
        }
        if getUniqueness(next) == 0 {
            adjustShortReads(bypass_0, getNextInSequence(path));
            appendSequence(bypass_0, sequences, getNextInSequence(path), graph);
        } else {
            concatenateReadStarts(bypass_0, next, graph);
            let mut cat: Category = 0;
            cat = 0 as Category;
            while (cat as ::core::ffi::c_int) < CATEGORIES {
                incrementVirtualCoverage(bypass_0, cat, getVirtualCoverage(next, cat));
                incrementOriginalVirtualCoverage(
                    bypass_0,
                    cat,
                    getOriginalVirtualCoverage(next, cat),
                );
                cat += 1;
            }
            appendDescriptors(bypass_0, next);
        }
        updateMembers(bypass_0, next);
        if isTerminal(path) as ::core::ffi::c_int != 0
            || getUniqueness(next) as ::core::ffi::c_int != 0
        {
            break;
        }
    }
    admitGroupies(next, bypass_0);
    arc = getArc(next);
    while !arc.is_null() {
        if !(getDestination(arc) == next) {
            if getDestination(arc) == getTwinNode(next) {
                createAnalogousArc(bypass_0, getTwinNode(bypass_0), arc, graph);
            } else {
                createAnalogousArc(bypass_0, getDestination(arc), arc, graph);
            }
        }
        arc = getNextArc(arc);
    }
    destroyNode(next, graph);
    return bypass_0;
}

#[cfg(feature = "single-coverage")]
unsafe extern "C" fn bypass() -> *mut Node {
    let mut bypass_0: *mut Node = getNode(path);
    let mut next: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nextMarker: PassageMarkerI = 0;
    while !getArc(bypass_0).is_null() {
        destroyArc(getArc(bypass_0), graph);
    }
    while isTerminal(path) == 0 {
        nextMarker = getNextInSequence(path);
        next = getNode(nextMarker);
        while next == bypass_0 {
            disconnectNextPassageMarker(path, graph);
            destroyPassageMarker(nextMarker);
            nextMarker = getNextInSequence(path);
            next = getNode(nextMarker);
        }
        if next.is_null() {
            return bypass_0;
        }
        if getUniqueness(next) == 0 {
            adjustShortReads(bypass_0, getNextInSequence(path));
            appendSequence(bypass_0, sequences, getNextInSequence(path), graph);
        } else {
            concatenateReadStarts(bypass_0, next, graph);
            incrementVirtualCoverage(bypass_0, getVirtualCoverage(next));
            appendDescriptors(bypass_0, next);
        }
        updateMembers(bypass_0, next);
        if isTerminal(path) as ::core::ffi::c_int != 0
            || getUniqueness(next) as ::core::ffi::c_int != 0
        {
            break;
        }
    }
    admitGroupies(next, bypass_0);
    arc = getArc(next);
    while !arc.is_null() {
        if !(getDestination(arc) == next) {
            if getDestination(arc) == getTwinNode(next) {
                createAnalogousArc(bypass_0, getTwinNode(bypass_0), arc, graph);
            } else {
                createAnalogousArc(bypass_0, getDestination(arc), arc, graph);
            }
        }
        arc = getNextArc(arc);
    }
    destroyNode(next, graph);
    return bypass_0;
}
unsafe extern "C" fn trimLongReadTips() {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut next: PassageMarkerI = 0;
    velvetLog(b"Trimming read tips\n\0" as *const u8 as *const ::core::ffi::c_char);
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getUniqueness(node) != 0) {
            marker = getMarker(node);
            while marker != NULL_IDX as PassageMarkerI {
                next = getNextInNode(marker);
                if !(isInitial(marker) == 0 && isTerminal(marker) == 0) {
                    if isTerminal(marker) != 0 {
                        marker = getTwinMarker(marker);
                    }
                    while getUniqueness(getNode(marker)) == 0 {
                        if next != NULL_IDX as PassageMarkerI
                            && (marker == next || marker == getTwinMarker(next))
                        {
                            next = getNextInNode(next);
                        }
                        if getNextInSequence(marker) != NULL_IDX as PassageMarkerI {
                            marker = getNextInSequence(marker);
                            destroyPassageMarker(getPreviousInSequence(marker));
                        } else {
                            destroyPassageMarker(marker);
                            break;
                        }
                    }
                }
                marker = next;
            }
        }
        index += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn readCoherentGraph(
    mut inGraph: *mut Graph,
    mut isUnique: Option<unsafe extern "C" fn(*mut Node) -> boolean>,
    mut coverage: ::core::ffi::c_double,
    mut reads: *mut ReadSet,
) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNodeCount: IDnum = 0 as IDnum;
    graph = inGraph;
    listMemory = newRecycleBin(
        ::core::mem::size_of::<PassageMarkerList>() as size_t,
        100000 as ::core::ffi::c_int,
    );
    expected_coverage = coverage;
    sequences = (*reads).tSequences;
    velvetLog(b"Read coherency...\n\0" as *const u8 as *const ::core::ffi::c_char);
    resetNodeStatus(graph);
    identifyUniqueNodes(isUnique);
    trimLongReadTips();
    previousNodeCount = 0 as ::core::ffi::c_int as IDnum;
    while previousNodeCount != nodeCount(graph) {
        previousNodeCount = nodeCount(graph);
        nodeIndex = 1 as ::core::ffi::c_int as IDnum;
        while nodeIndex <= nodeCount(graph) {
            node = getNodeInGraph(graph, nodeIndex);
            if !(node.is_null() || getUniqueness(node) == 0) {
                while uniqueNodesConnect(node) != 0 {
                    node = bypass();
                }
                node = getTwinNode(node);
                while uniqueNodesConnect(node) != 0 {
                    node = bypass();
                }
            }
            nodeIndex += 1;
        }
        renumberNodes(graph);
    }
    destroyRecycleBin(listMemory);
    destroyRecycleBin(nodeListMemory);
    velvetLog(
        b"Confronted to %li multiple hits and %li null over %li\n\0" as *const u8
            as *const ::core::ffi::c_char,
        multCounter as ::core::ffi::c_long,
        nullCounter as ::core::ffi::c_long,
        dbgCounter as ::core::ffi::c_long,
    );
    velvetLog(b"Read coherency over!\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn setMultiplicityCutoff(mut value: ::core::ffi::c_int) {
    if value < 0 as ::core::ffi::c_int {
        velvetLog(
            b"Negative long read multiplicity cutoff %i!\n\0" as *const u8
                as *const ::core::ffi::c_char,
            value,
        );
        velvetLog(b"Exiting...\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    MULTIPLICITY_CUTOFF = value;
}
pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::graphStats::passageList_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;
