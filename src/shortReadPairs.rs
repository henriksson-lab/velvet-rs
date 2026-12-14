// Rust translation of Velvet src/shortReadPairs.c. See LICENSE.txt and CREDITS.txt.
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
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn destroyPassageMarker(marker: PassageMarkerI);
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn extractPassageMarker(marker: PassageMarkerI);
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn readPassageMarker(marker: PassageMarkerI) -> *mut ::core::ffi::c_char;
    fn getPassageMarkerLength(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn incrementStartOffset(marker: PassageMarkerI, offset: Coordinate);
    fn getFinishOffset(marker: PassageMarkerI) -> Coordinate;
    fn incrementFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn getTwinMarker(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn setNextInSequence(previous: PassageMarkerI, next: PassageMarkerI);
    fn getPreviousInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn setPreviousInSequence(previous: PassageMarkerI, next: PassageMarkerI);
    fn concatenatePassageMarkers(marker: PassageMarkerI, nextMarker: PassageMarkerI);
    fn prepareGraphForLocalCorrections(graph_0: *mut Graph);
    fn correctGraphLocally(start: *mut Node);
    fn deactivateLocalCorrectionSettings();
    fn destroyNode(node: *mut Node, graph_0: *mut Graph);
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getNodeInGraph(graph_0: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn getArc(node: *mut Node) -> *mut Arc;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn appendDescriptors(target: *mut Node, source: *mut Node);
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
    #[cfg(not(feature = "single-coverage"))]
    fn incrementOriginalVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn getOriginalVirtualCoverage(node: *mut Node, category: Category) -> Coordinate;
    fn setSingleNodeStatus(node: *mut Node, status: boolean);
    fn getNodeStatus(node: *mut Node) -> boolean;
    fn getUniqueness(node: *mut Node) -> boolean;
    fn appendGap(node: *mut Node, length: Coordinate, graph_0: *mut Graph);
    fn appendNodeGaps(destination: *mut Node, source: *mut Node, graph_0: *mut Graph);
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
    fn resetNodeStatus(graph_0: *mut Graph);
    fn readStartsAreActivated(graph_0: *mut Graph) -> boolean;
    fn sortGapMarkers(graph_0: *mut Graph);
    fn buildScaffold(
        graph_0: *mut Graph,
        reads: *mut ReadSet,
        dubious: *mut boolean,
        shadows: *mut boolean,
    );
    fn createNewConnection(
        nodeID: IDnum,
        node2ID: IDnum,
        direct_count: IDnum,
        paired_count: IDnum,
        distance: Coordinate,
        variance: ::core::ffi::c_double,
    ) -> *mut Connection;
    fn readjustConnection(
        connect: *mut Connection,
        distance: Coordinate,
        variance: ::core::ffi::c_double,
        direct_count: IDnum,
        paired_count: IDnum,
    );
    fn destroyConnection(connect: *mut Connection, nodeID: IDnum);
    fn cleanScaffoldMemory();
    fn getConnection(node: *mut Node) -> *mut Connection;
    fn getConnectionDestination(connect: *mut Connection) -> *mut Node;
    fn getConnectionDistance(connect: *mut Connection) -> Coordinate;
    fn getNextConnection(connect: *mut Connection) -> *mut Connection;
    fn getTwinConnection(connect: *mut Connection) -> *mut Connection;
    fn getConnectionVariance(connect: *mut Connection) -> ::core::ffi::c_double;
    fn getConnectionDirectCount(connect: *mut Connection) -> IDnum;
    fn getConnectionPairedCount(connect: *mut Connection) -> IDnum;
    fn incrementConnectionDistance(connect: *mut Connection, increment: Coordinate);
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
    fn concatenateReadStarts(nodeA: *mut Node, nodeB: *mut Node, graph_0: *mut Graph);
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

pub type NodeList = nodeList_st;
pub type RecycleBin = recycleBin_st;
pub type Connection = connection_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct miniConnection_st {
    pub frontReference: *mut Connection,
    pub backReference: *mut Connection,
    pub nodeList: *mut NodeList,
    pub variance: ::core::ffi::c_float,
    pub distance: IDnum,
}
pub type MiniConnection = miniConnection_st;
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
pub const BLOCK_SIZE: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
pub const BACKTRACK_CUTOFF: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut markedNodes: *mut NodeList = ::core::ptr::null::<NodeList>() as *mut NodeList;
static mut nodeListMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
static mut localScaffold: *mut MiniConnection =
    ::core::ptr::null::<MiniConnection>() as *mut MiniConnection;
unsafe extern "C" fn allocateNodeList() -> *mut NodeList {
    if nodeListMemory.is_null() {
        nodeListMemory = newRecycleBin(::core::mem::size_of::<NodeList>() as size_t, BLOCK_SIZE);
    }
    return allocatePointer(nodeListMemory) as *mut NodeList;
}
unsafe extern "C" fn deallocateNodeList(mut nodeList: *mut NodeList) {
    deallocatePointer(nodeListMemory, nodeList as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn recordNode(mut node: *mut Node) -> *mut NodeList {
    let mut nodeList: *mut NodeList = allocateNodeList();
    (*nodeList).node = node;
    (*nodeList).next = markedNodes;
    (*nodeList).previous = ::core::ptr::null_mut::<NodeList>();
    if !markedNodes.is_null() {
        (*markedNodes).previous = nodeList;
    }
    markedNodes = nodeList;
    return nodeList;
}
unsafe extern "C" fn destroyNodeList(mut nodeList: *mut NodeList) {
    if !(*nodeList).previous.is_null() {
        (*(*nodeList).previous).next = (*nodeList).next;
    } else {
        markedNodes = (*nodeList).next;
    }
    if !(*nodeList).next.is_null() {
        (*(*nodeList).next).previous = (*nodeList).previous;
    }
    (*nodeList).next = ::core::ptr::null_mut::<NodeList>();
    (*nodeList).previous = (*nodeList).next;
    deallocateNodeList(nodeList);
}
unsafe extern "C" fn popNodeRecord() -> *mut Node {
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut nodeList: *mut NodeList = markedNodes;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if markedNodes.is_null() {
        return ::core::ptr::null_mut::<Node>();
    }
    node = (*nodeList).node;
    markedNodes = (*nodeList).next;
    if !markedNodes.is_null() {
        (*markedNodes).previous = ::core::ptr::null_mut::<NodeList>();
    }
    localConnect = localScaffold.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)((*nodeList).node)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut MiniConnection;
    (*localConnect).nodeList = ::core::ptr::null_mut::<NodeList>();
    deallocateNodeList(nodeList);
    return node;
}
unsafe extern "C" fn resetMiniConnection(
    mut node: *mut Node,
    mut localConnect: *mut MiniConnection,
    mut distance: Coordinate,
    mut variance: ::core::ffi::c_double,
    mut frontReference: *mut Connection,
    mut backReference: *mut Connection,
    mut status: boolean,
) {
    setSingleNodeStatus(node, status);
    (*localConnect).distance = distance as IDnum;
    (*localConnect).variance = variance as ::core::ffi::c_float;
    (*localConnect).frontReference = frontReference;
    (*localConnect).backReference = backReference;
    (*localConnect).nodeList = recordNode(node);
}
unsafe extern "C" fn setEmptyMiniConnection(mut node: *mut Node) {
    let mut localConnect: *mut MiniConnection = localScaffold.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(node)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut MiniConnection;
    (*localConnect).distance = 0 as ::core::ffi::c_int as IDnum;
    (*localConnect).variance = 1 as ::core::ffi::c_int as ::core::ffi::c_float;
    (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
    (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
    (*localConnect).nodeList = recordNode(node);
    setSingleNodeStatus(node, true_0 as boolean);
}
unsafe extern "C" fn readjustMiniConnection(
    mut node: *mut Node,
    mut localConnect: *mut MiniConnection,
    mut distance: Coordinate,
    mut min_distance: Coordinate,
    mut variance: ::core::ffi::c_double,
    mut frontReference: *mut Connection,
    mut backReference: *mut Connection,
) {
    (*localConnect).distance = ((variance * (*localConnect).distance as ::core::ffi::c_double
        + (distance as ::core::ffi::c_float * (*localConnect).variance) as ::core::ffi::c_double)
        / (variance + (*localConnect).variance as ::core::ffi::c_double))
        as IDnum;
    (*localConnect).variance = (variance * (*localConnect).variance as ::core::ffi::c_double
        / (variance + (*localConnect).variance as ::core::ffi::c_double))
        as ::core::ffi::c_float;
    if !frontReference.is_null() {
        (*localConnect).frontReference = frontReference;
    }
    if !backReference.is_null() {
        (*localConnect).backReference = backReference;
    }
    if (*localConnect).distance as Coordinate > min_distance {
        setSingleNodeStatus(node, 1 as boolean);
    } else {
        setSingleNodeStatus(node, -(1 as ::core::ffi::c_int) as boolean);
    };
}
unsafe extern "C" fn integrateDerivativeDistances(
    mut connect: *mut Connection,
    mut min_distance: Coordinate,
    mut direction: boolean,
) {
    let mut reference: *mut Node = getConnectionDestination(connect);
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destinationID: IDnum = 0;
    let mut distance: Coordinate = 0;
    let mut baseDistance: Coordinate = 0;
    let mut variance: ::core::ffi::c_double = 0.;
    let mut baseVariance: ::core::ffi::c_double = 0.;
    let mut connect2: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut counter: IDnum = 0 as IDnum;
    if getUniqueness(reference) == 0 {
        return;
    }
    baseDistance = getConnectionDistance(connect);
    baseVariance = getConnectionVariance(connect);
    connect2 = getConnection(reference);
    while !connect2.is_null() {
        if !(connect2 == getTwinConnection(connect)) {
            destination = getConnectionDestination(connect2);
            if direction == 0 {
                destination = getTwinNode(destination);
            }
            destinationID = getNodeID(destination);
            if direction != 0 {
                distance = baseDistance - getConnectionDistance(connect2);
            } else {
                distance = getConnectionDistance(connect2) - baseDistance;
            }
            variance = getConnectionVariance(connect2) + baseVariance;
            localConnect = localScaffold.offset(
                (destinationID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(distance < min_distance) {
                counter += 1;
                if getNodeStatus(destination) != 0 {
                    readjustMiniConnection(
                        destination,
                        localConnect,
                        distance,
                        min_distance,
                        variance,
                        ::core::ptr::null_mut::<Connection>(),
                        ::core::ptr::null_mut::<Connection>(),
                    );
                } else {
                    resetMiniConnection(
                        destination,
                        localConnect,
                        distance,
                        variance,
                        ::core::ptr::null_mut::<Connection>(),
                        ::core::ptr::null_mut::<Connection>(),
                        true_0 as boolean,
                    );
                }
            }
        }
        connect2 = getNextConnection(connect2);
    }
}
unsafe extern "C" fn markInterestingNodes(mut node: *mut Node) {
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    setEmptyMiniConnection(node);
    connect = getConnection(node);
    while !connect.is_null() {
        destination = getTwinNode(getConnectionDestination(connect));
        localConnect = localScaffold.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(destination)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut MiniConnection;
        if getNodeStatus(destination) != 0 {
            readjustMiniConnection(
                destination,
                localConnect,
                getConnectionDistance(connect),
                min_distance,
                getConnectionVariance(connect),
                connect,
                ::core::ptr::null_mut::<Connection>(),
            );
            (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
        } else {
            resetMiniConnection(
                destination,
                localConnect,
                getConnectionDistance(connect),
                getConnectionVariance(connect),
                connect,
                ::core::ptr::null_mut::<Connection>(),
                true_0 as boolean,
            );
        }
        integrateDerivativeDistances(connect, min_distance, true_0 as boolean);
        connect = getNextConnection(connect);
    }
    connect = getConnection(getTwinNode(node));
    while !connect.is_null() {
        destination = getConnectionDestination(connect);
        localConnect = localScaffold.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(destination)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut MiniConnection;
        if getNodeStatus(destination) != 0 {
            readjustMiniConnection(
                destination,
                localConnect,
                -getConnectionDistance(connect),
                min_distance,
                getConnectionVariance(connect),
                ::core::ptr::null_mut::<Connection>(),
                connect,
            );
        } else {
            resetMiniConnection(
                destination,
                localConnect,
                -getConnectionDistance(connect),
                getConnectionVariance(connect),
                ::core::ptr::null_mut::<Connection>(),
                connect,
                -(1 as ::core::ffi::c_int) as boolean,
            );
        }
        integrateDerivativeDistances(connect, min_distance, false_0 as boolean);
        connect = getNextConnection(connect);
    }
}
#[no_mangle]
pub unsafe extern "C" fn unmarkNode(mut node: *mut Node, mut localConnect: *mut MiniConnection) {
    if !(*localConnect).frontReference.is_null() || !(*localConnect).backReference.is_null() {
        if getNodeStatus(node) as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            setSingleNodeStatus(node, 10 as boolean);
        } else {
            setSingleNodeStatus(node, -(10 as ::core::ffi::c_int) as boolean);
        }
    } else {
        setSingleNodeStatus(node, false_0 as boolean);
        destroyNodeList((*localConnect).nodeList);
        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).nodeList = ::core::ptr::null_mut::<NodeList>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn handicapNode(mut node: *mut Node) {
    if getNodeStatus(node) as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
        setSingleNodeStatus(node, 10 as boolean);
    } else {
        setSingleNodeStatus(node, -(10 as ::core::ffi::c_int) as boolean);
    };
}
unsafe extern "C" fn absorbExtension(mut node: *mut Node, mut extension: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    appendNodeGaps(node, extension, graph);
    appendDescriptors(node, extension);
    while !getArc(node).is_null() {
        destroyArc(getArc(node), graph);
    }
    arc = getArc(extension);
    while !arc.is_null() {
        createAnalogousArc(node, getDestination(arc), arc, graph);
        arc = getNextArc(arc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn getMarkedNodeList() -> *mut NodeList {
    return markedNodes;
}
unsafe extern "C" fn absorbExtensionInScaffold(mut node: *mut Node, mut source: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut sourceID: IDnum = getNodeID(source);
    let mut sourceIndex: IDnum = sourceID + nodeCount(graph);
    let mut twinSource: *mut Node = getTwinNode(source);
    let mut twinSourceIndex: IDnum = getNodeID(twinSource) + nodeCount(graph);
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut original: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destinationID: IDnum = 0;
    let mut distance_shift: Coordinate =
        (getNodeLength(node) - getNodeLength(source)) / 2 as Coordinate;
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut distance: Coordinate = 0;
    let mut variance: ::core::ffi::c_double = 0.;
    let mut direct_count: IDnum = 0;
    let mut paired_count: IDnum = 0;
    loop {
        connect = getConnection(source);
        if connect.is_null() {
            break;
        }
        destination = getTwinNode(getConnectionDestination(connect));
        if destination == getTwinNode(node) {
            localConnect = localScaffold.offset(twinSourceIndex as isize) as *mut MiniConnection;
            (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(twinSource, localConnect);
            destroyConnection(connect, sourceID);
        } else if destination == node {
            localConnect = localScaffold.offset(sourceIndex as isize) as *mut MiniConnection;
            (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(source, localConnect);
            destroyConnection(connect, sourceID);
        } else {
            destinationID = getNodeID(destination);
            localConnect = localScaffold.offset(
                (destinationID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            incrementConnectionDistance(connect, distance_shift);
            distance = getConnectionDistance(connect);
            variance = getConnectionVariance(connect);
            direct_count = getConnectionDirectCount(connect);
            paired_count = getConnectionPairedCount(connect);
            if getNodeStatus(destination) != 0 {
                readjustMiniConnection(
                    destination,
                    localConnect,
                    distance,
                    min_distance,
                    variance,
                    ::core::ptr::null_mut::<Connection>(),
                    ::core::ptr::null_mut::<Connection>(),
                );
                original = (*localConnect).frontReference;
                if !original.is_null() {
                    readjustConnection(original, distance, variance, direct_count, paired_count);
                } else {
                    (*localConnect).frontReference = createNewConnection(
                        nodeID,
                        -destinationID,
                        direct_count,
                        paired_count,
                        distance,
                        variance,
                    );
                }
            } else {
                resetMiniConnection(
                    destination,
                    localConnect,
                    distance,
                    variance,
                    createNewConnection(
                        nodeID,
                        -destinationID,
                        direct_count,
                        paired_count,
                        distance,
                        variance,
                    ),
                    ::core::ptr::null_mut::<Connection>(),
                    true_0 as boolean,
                );
            }
            integrateDerivativeDistances(connect, min_distance, true_0 as boolean);
            destroyConnection(connect, sourceID);
        }
    }
    loop {
        connect = getConnection(getTwinNode(source));
        if connect.is_null() {
            break;
        }
        destination = getConnectionDestination(connect);
        if destination == node {
            localConnect = localScaffold.offset(sourceIndex as isize) as *mut MiniConnection;
            (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(source, localConnect);
            destroyConnection(connect, -sourceID);
        } else if destination == getTwinNode(node) {
            localConnect = localScaffold.offset(twinSourceIndex as isize) as *mut MiniConnection;
            (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(twinSource, localConnect);
            destroyConnection(connect, -sourceID);
        } else {
            destinationID = getNodeID(destination);
            localConnect = localScaffold.offset(
                (destinationID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            incrementConnectionDistance(connect, -distance_shift);
            distance = getConnectionDistance(connect);
            variance = getConnectionVariance(connect);
            direct_count = getConnectionDirectCount(connect);
            paired_count = getConnectionPairedCount(connect);
            if distance > min_distance
                && (getNodeStatus(destination) as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
            {
                readjustMiniConnection(
                    destination,
                    localConnect,
                    -distance,
                    min_distance,
                    variance,
                    ::core::ptr::null_mut::<Connection>(),
                    ::core::ptr::null_mut::<Connection>(),
                );
                original = (*localConnect).backReference;
                if !original.is_null() {
                    readjustConnection(original, distance, variance, direct_count, paired_count);
                }
            } else if (getNodeStatus(destination) as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                original = (*localConnect).backReference;
                if !original.is_null() {
                    destroyConnection(original, -nodeID);
                    (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                }
                unmarkNode(destination, localConnect);
            } else if getNodeStatus(destination) as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                original = (*localConnect).frontReference;
                if !original.is_null() {
                    destroyConnection(original, nodeID);
                    (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                }
                unmarkNode(destination, localConnect);
            } else if distance > min_distance {
                resetMiniConnection(
                    destination,
                    localConnect,
                    -distance,
                    variance,
                    ::core::ptr::null_mut::<Connection>(),
                    createNewConnection(
                        -nodeID,
                        destinationID,
                        direct_count,
                        paired_count,
                        distance,
                        variance,
                    ),
                    -(1 as ::core::ffi::c_int) as boolean,
                );
                integrateDerivativeDistances(connect, min_distance, true_0 as boolean);
            }
            destroyConnection(connect, -sourceID);
        }
    }
}
unsafe extern "C" fn recenterNode(mut node: *mut Node, mut oldLength: Coordinate) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut next: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut distance_shift: Coordinate = (getNodeLength(node) - oldLength) / 2 as Coordinate;
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    connect = getConnection(node);
    while !connect.is_null() {
        next = getNextConnection(connect);
        incrementConnectionDistance(connect, -distance_shift);
        if getConnectionDistance(connect) < min_distance {
            localConnect = localScaffold.offset(
                (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(
                    (getConnectionDestination
                        as unsafe extern "C" fn(*mut Connection) -> *mut Node)(
                        connect
                    ),
                ) + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(getTwinNode(getConnectionDestination(connect)), localConnect);
            destroyConnection(connect, nodeID);
        } else if !getTwinConnection(connect).is_null() {
            incrementConnectionDistance(getTwinConnection(connect), -distance_shift);
        }
        connect = next;
    }
    connect = getConnection(getTwinNode(node));
    while !connect.is_null() {
        next = getNextConnection(connect);
        incrementConnectionDistance(connect, distance_shift);
        if !getTwinConnection(connect).is_null() {
            incrementConnectionDistance(getTwinConnection(connect), distance_shift);
        }
        connect = next;
    }
}
unsafe extern "C" fn recenterLocalScaffold(mut node: *mut Node, mut oldLength: Coordinate) {
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut distance_shift: Coordinate = (getNodeLength(node) - oldLength) / 2 as Coordinate;
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut next: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut node2ID: IDnum = 0;
    let mut node2: *mut Node = ::core::ptr::null_mut::<Node>();
    nodeList = markedNodes;
    while !nodeList.is_null() {
        next = (*nodeList).next;
        node2 = (*nodeList).node;
        if node2 == node {
            setSingleNodeStatus(node2, 1 as boolean);
        } else {
            node2ID = getNodeID(node2);
            localConnect = localScaffold.offset(
                (node2ID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            (*localConnect).distance = ((*localConnect).distance as ::core::ffi::c_long
                - distance_shift as ::core::ffi::c_long)
                as IDnum;
            if ((*localConnect).distance as Coordinate) < min_distance
                && (*localConnect).backReference.is_null()
                && (*localConnect).frontReference.is_null()
            {
                unmarkNode(node2, localConnect);
            } else if getNodeStatus(node2) as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                setSingleNodeStatus(node2, 1 as boolean);
            } else if (getNodeStatus(node2) as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                setSingleNodeStatus(node2, -(1 as ::core::ffi::c_int) as boolean);
            }
        }
        nodeList = next;
    }
}
unsafe extern "C" fn adjustShortReads(mut target: *mut Node, mut source: *mut Node) {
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
    nodeLength = getNodeLength(source);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < targetLength {
        marker = getShortReadMarkerAtIndex(targetArray, index);
        position = getShortReadMarkerPosition(marker);
        if position != -(1 as ::core::ffi::c_int) as Coordinate {
            position =
                (position as ::core::ffi::c_long + nodeLength as ::core::ffi::c_long) as Coordinate;
            setShortReadMarkerPosition(marker, position);
        }
        index += 1;
    }
}
unsafe extern "C" fn adjustLongReads(mut target: *mut Node, mut nodeLength: Coordinate) {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(target);
    while marker != NULL_IDX as PassageMarkerI {
        incrementFinishOffset(marker, nodeLength);
        marker = getNextInNode(marker);
    }
}
unsafe extern "C" fn goesToNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut current: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(marker);
    current = getNextInSequence(marker);
    while current != NULL_IDX as PassageMarkerI {
        if getNode(current) == node {
            return true_0 as boolean;
        } else {
            if !(getNode(current) == start) {
                if getUniqueness(getNode(current)) != 0 {
                    return false_0 as boolean;
                }
            }
            current = getNextInSequence(current);
        }
    }
    return false_0 as boolean;
}
unsafe extern "C" fn comesFromNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut source: *mut Node = getNode(getTwinMarker(marker));
    let mut target: *mut Node = getTwinNode(node);
    let mut current: PassageMarkerI = 0;
    current = getNextInSequence(getTwinMarker(marker));
    while current != NULL_IDX as PassageMarkerI {
        if getNode(current) == target {
            return true_0 as boolean;
        } else {
            if !(getNode(current) == source) {
                if getUniqueness(getNode(current)) != 0 {
                    return false_0 as boolean;
                }
            }
            current = getNextInSequence(current);
        }
    }
    return false_0 as boolean;
}
unsafe extern "C" fn reconnectPassageMarker(
    mut marker: PassageMarkerI,
    mut node: *mut Node,
    mut ptr: *mut PassageMarkerI,
) {
    let mut current: PassageMarkerI = 0;
    let mut next: PassageMarkerI = getNextInSequence(marker);
    let mut tmpMarker: PassageMarkerI = 0;
    current = marker;
    while getNode(current) != node {
        current = getPreviousInSequence(current);
    }
    setPreviousInSequence(current, next);
    concatenatePassageMarkers(current, marker);
    while marker != current {
        tmpMarker = getPreviousInSequence(marker);
        if *ptr == marker || *ptr == getTwinMarker(marker) {
            *ptr = getNextInNode(*ptr);
        }
        setNextInSequence(marker, NULL_IDX as PassageMarkerI);
        setPreviousInSequence(NULL_IDX as PassageMarkerI, marker);
        destroyPassageMarker(marker);
        marker = tmpMarker;
    }
}
#[no_mangle]
pub unsafe extern "C" fn checkNode(mut node: *mut Node) {
    let mut marker1: PassageMarkerI = getMarker(node);
    if marker1 == NULL_IDX as PassageMarkerI {
        return;
    }
    let mut marker2: PassageMarkerI = getNextInNode(marker1);
    if marker2 == NULL_IDX as PassageMarkerI {
        return;
    }
    if getStartOffset(marker1) == getStartOffset(marker2) {
        abort();
    }
    if getFinishOffset(marker1) == getFinishOffset(marker2) {
        abort();
    }
    printf(
        b">>>> Node %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        getNodeID(node) as ::core::ffi::c_long,
    );
    printf(
        b"Marker1: %li - %li > %li (%li) \n\0" as *const u8 as *const ::core::ffi::c_char,
        getStartOffset(marker1) as ::core::ffi::c_long,
        getPassageMarkerLength(marker1) as ::core::ffi::c_long,
        (getNodeLength(node) - getFinishOffset(marker1)) as ::core::ffi::c_long,
        getFinishOffset(marker1) as ::core::ffi::c_long,
    );
    printf(
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        readPassageMarker(marker1),
    );
    printf(
        b"Marker2: %li - %li > %li (%li) \n\0" as *const u8 as *const ::core::ffi::c_char,
        getStartOffset(marker2) as ::core::ffi::c_long,
        getPassageMarkerLength(marker2) as ::core::ffi::c_long,
        (getNodeLength(node) - getFinishOffset(marker2)) as ::core::ffi::c_long,
        getFinishOffset(marker2) as ::core::ffi::c_long,
    );
    printf(
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        readPassageMarker(marker2),
    );
    let _ = getStartOffset(marker1) < getNodeLength(node) - getFinishOffset(marker2)
        && getStartOffset(marker2) < getNodeLength(node) - getFinishOffset(marker1);
}
unsafe extern "C" fn concatenateLongReads(
    mut node: *mut Node,
    mut candidate: *mut Node,
    mut graph_0: *mut Graph,
) {
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if goesToNode(marker, candidate) == 0 {
            incrementFinishOffset(marker, getNodeLength(candidate));
        }
        marker = getNextInNode(marker);
    }
    marker = getMarker(candidate);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        if comesFromNode(marker, node) == 0 {
            extractPassageMarker(marker);
            incrementStartOffset(marker, getNodeLength(node));
            transposePassageMarker(marker, node);
            incrementFinishOffset(getTwinMarker(marker), getNodeLength(node));
        } else {
            reconnectPassageMarker(marker, node, &raw mut tmpMarker);
        }
        marker = tmpMarker;
    }
}
unsafe extern "C" fn adjustShortReadsByLength(mut target: *mut Node, mut nodeLength: Coordinate) {
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetLength: IDnum = 0;
    let mut index: IDnum = 0;
    let mut position: Coordinate = 0;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    targetArray = getNodeReads(getTwinNode(target), graph);
    targetLength = getNodeReadCount(getTwinNode(target), graph);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < targetLength {
        marker = getShortReadMarkerAtIndex(targetArray, index);
        position = getShortReadMarkerPosition(marker);
        if position != -(1 as ::core::ffi::c_int) as Coordinate {
            position =
                (position as ::core::ffi::c_long + nodeLength as ::core::ffi::c_long) as Coordinate;
            setShortReadMarkerPosition(marker, position);
        }
        index += 1;
    }
}
unsafe extern "C" fn abs_bool(mut val: boolean) -> boolean {
    return (if val as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
        val as ::core::ffi::c_int
    } else {
        -(val as ::core::ffi::c_int)
    }) as boolean;
}
unsafe extern "C" fn abs_ID(mut val: IDnum) -> IDnum {
    return if val >= 0 as IDnum { val } else { -val };
}
unsafe extern "C" fn pathIsClear(
    mut node: *mut Node,
    mut oppositeNode: *mut Node,
    mut distance: Coordinate,
) -> *mut NodeList {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut candidate: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut dest: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut current: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut extension_distance: Coordinate = 0 as Coordinate;
    let mut maxRepeat: boolean = 1 as boolean;
    let mut repeatEntrance: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counter: IDnum = 0 as IDnum;
    let mut path: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut tail: *mut NodeList = path;
    setSingleNodeStatus(node, 2 as boolean);
    current = node;
    loop {
        candidate = ::core::ptr::null_mut::<Node>();
        arc = getArc(current);
        while !arc.is_null() {
            dest = getDestination(arc);
            if !(dest == node || dest == getTwinNode(node)) {
                if !(getNodeStatus(dest) as ::core::ffi::c_int <= 0 as ::core::ffi::c_int) {
                    if candidate.is_null()
                        || getNodeStatus(candidate) as ::core::ffi::c_int
                            > getNodeStatus(dest) as ::core::ffi::c_int
                        || getNodeStatus(candidate) as ::core::ffi::c_int
                            == getNodeStatus(dest) as ::core::ffi::c_int
                            && extension_distance
                                > (*localScaffold
                                    .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                                .distance as Coordinate
                                    - getNodeLength(dest) / 2 as Coordinate
                    {
                        extension_distance = (*localScaffold
                            .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                        .distance as Coordinate
                            - getNodeLength(dest) / 2 as Coordinate;
                        candidate = dest;
                    }
                }
            }
            arc = getNextArc(arc);
        }
        if candidate.is_null() {
            arc = getArc(current);
            while !arc.is_null() {
                dest = getDestination(arc);
                if !(getNodeStatus(dest) as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
                    if !(dest == node || dest == getTwinNode(node)) {
                        if candidate.is_null()
                            || (getNodeStatus(candidate) as ::core::ffi::c_int)
                                < getNodeStatus(dest) as ::core::ffi::c_int
                            || getNodeStatus(candidate) as ::core::ffi::c_int
                                == getNodeStatus(dest) as ::core::ffi::c_int
                                && extension_distance
                                    < (*localScaffold
                                        .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                                    .distance as Coordinate
                                        - getNodeLength(dest) / 2 as Coordinate
                        {
                            extension_distance = (*localScaffold
                                .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                            .distance
                                as Coordinate
                                - getNodeLength(dest) / 2 as Coordinate;
                            candidate = dest;
                        }
                    }
                }
                arc = getNextArc(arc);
            }
        }
        if candidate.is_null() {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        }
        if candidate == repeatEntrance
            && abs_bool(getNodeStatus(candidate)) as ::core::ffi::c_int
                == maxRepeat as ::core::ffi::c_int + 1 as ::core::ffi::c_int
        {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        } else if abs_bool(getNodeStatus(candidate)) as ::core::ffi::c_int
            > maxRepeat as ::core::ffi::c_int
        {
            maxRepeat = abs_bool(getNodeStatus(candidate));
            repeatEntrance = candidate;
        } else if abs_bool(getNodeStatus(candidate)) as ::core::ffi::c_int
            == 1 as ::core::ffi::c_int
        {
            maxRepeat = 1 as boolean;
            repeatEntrance = ::core::ptr::null_mut::<Node>();
        }
        if getNodeStatus(candidate) as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            setSingleNodeStatus(
                candidate,
                (getNodeStatus(candidate) as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    as boolean,
            );
        } else {
            setSingleNodeStatus(
                candidate,
                (getNodeStatus(candidate) as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as boolean,
            );
        }
        if abs_bool(getNodeStatus(candidate)) as ::core::ffi::c_int > 100 as ::core::ffi::c_int
            || counter > nodeCount(graph)
        {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        }
        if getUniqueness(candidate) as ::core::ffi::c_int != 0
            && !oppositeNode.is_null()
            && candidate != oppositeNode
            && extension_distance > distance
        {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        }
        if path.is_null() {
            path = allocateNodeList();
            (*path).next = ::core::ptr::null_mut::<NodeList>();
            (*path).node = candidate;
            tail = path;
        } else {
            (*tail).next = allocateNodeList();
            tail = (*tail).next;
            (*tail).node = candidate;
            (*tail).next = ::core::ptr::null_mut::<NodeList>();
        }
        if getUniqueness(candidate) != 0 {
            return path;
        }
        current = candidate;
    }
}
#[cfg(not(feature = "single-coverage"))]
unsafe extern "C" fn pushNeighbours(
    mut node: *mut Node,
    mut oppositeNode: *mut Node,
    mut distance: Coordinate,
    mut force_jumps: boolean,
) -> boolean {
    let mut candidate: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut oldLength: Coordinate = getNodeLength(node);
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut path: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut tmp: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    path = pathIsClear(node, oppositeNode, distance);
    if !path.is_null() {
        while !path.is_null() {
            candidate = (*path).node;
            tmp = (*path).next;
            deallocateNodeList(path);
            path = tmp;
            if getUniqueness(candidate) != 0 {
                concatenateReadStarts(node, candidate, graph);
                concatenateLongReads(node, candidate, graph);
                absorbExtension(node, candidate);
                recenterNode(node, oldLength);
                recenterLocalScaffold(node, oldLength);
                absorbExtensionInScaffold(node, candidate);
                let mut cat: Category = 0;
                cat = 0 as Category;
                while (cat as ::core::ffi::c_int) < CATEGORIES {
                    incrementVirtualCoverage(node, cat, getVirtualCoverage(candidate, cat));
                    incrementOriginalVirtualCoverage(
                        node,
                        cat,
                        getOriginalVirtualCoverage(candidate, cat),
                    );
                    cat += 1;
                }
                if getNodeStatus(candidate) != 0 {
                    localConnect = localScaffold.offset(
                        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(candidate, localConnect);
                }
                if getNodeStatus(getTwinNode(candidate)) != 0 {
                    localConnect = localScaffold.offset(
                        (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(getTwinNode(candidate), localConnect);
                }
                destroyNode(candidate, graph);
                return true_0 as boolean;
            } else {
                adjustShortReads(node, candidate);
                adjustLongReads(node, getNodeLength(candidate));
                absorbExtension(node, candidate);
            }
        }
    }
    if force_jumps as ::core::ffi::c_int != 0
        && !oppositeNode.is_null()
        && abs_ID(getNodeID(oppositeNode)) < abs_ID(getNodeID(node))
    {
        distance = (distance as ::core::ffi::c_long
            - (getNodeLength(node) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
        distance = (distance as ::core::ffi::c_long
            - (getNodeLength(oppositeNode) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
        if distance > 10 as Coordinate {
            adjustShortReadsByLength(node, distance);
            adjustLongReads(node, distance);
            appendGap(node, distance, graph);
        } else {
            adjustShortReadsByLength(node, 10 as Coordinate);
            adjustLongReads(node, 10 as Coordinate);
            appendGap(node, 10 as Coordinate, graph);
        }
        concatenateReadStarts(node, oppositeNode, graph);
        concatenateLongReads(node, oppositeNode, graph);
        absorbExtension(node, oppositeNode);
        recenterNode(node, oldLength);
        recenterLocalScaffold(node, oldLength);
        absorbExtensionInScaffold(node, oppositeNode);
        let mut cat_0: Category = 0;
        cat_0 = 0 as Category;
        while (cat_0 as ::core::ffi::c_int) < CATEGORIES {
            incrementVirtualCoverage(node, cat_0, getVirtualCoverage(oppositeNode, cat_0));
            cat_0 += 1;
        }
        if getNodeStatus(oppositeNode) != 0 {
            localConnect = localScaffold.offset(
                ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(oppositeNode, localConnect);
        }
        if getNodeStatus(getTwinNode(oppositeNode)) != 0 {
            localConnect = localScaffold.offset(
                (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(getTwinNode(oppositeNode), localConnect);
        }
        destroyNode(oppositeNode, graph);
    }
    return false_0 as boolean;
}

#[cfg(feature = "single-coverage")]
unsafe extern "C" fn pushNeighbours(
    mut node: *mut Node,
    mut oppositeNode: *mut Node,
    mut distance: Coordinate,
    mut force_jumps: boolean,
) -> boolean {
    let mut candidate: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut oldLength: Coordinate = getNodeLength(node);
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut path: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut tmp: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    path = pathIsClear(node, oppositeNode, distance);
    if !path.is_null() {
        while !path.is_null() {
            candidate = (*path).node;
            tmp = (*path).next;
            deallocateNodeList(path);
            path = tmp;
            if getUniqueness(candidate) != 0 {
                concatenateReadStarts(node, candidate, graph);
                concatenateLongReads(node, candidate, graph);
                absorbExtension(node, candidate);
                recenterNode(node, oldLength);
                recenterLocalScaffold(node, oldLength);
                absorbExtensionInScaffold(node, candidate);
                incrementVirtualCoverage(node, getVirtualCoverage(candidate));
                if getNodeStatus(candidate) != 0 {
                    localConnect = localScaffold.offset(
                        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(candidate, localConnect);
                }
                if getNodeStatus(getTwinNode(candidate)) != 0 {
                    localConnect = localScaffold.offset(
                        (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(getTwinNode(candidate), localConnect);
                }
                destroyNode(candidate, graph);
                return true_0 as boolean;
            } else {
                adjustShortReads(node, candidate);
                adjustLongReads(node, getNodeLength(candidate));
                absorbExtension(node, candidate);
            }
        }
    }
    if force_jumps as ::core::ffi::c_int != 0
        && !oppositeNode.is_null()
        && abs_ID(getNodeID(oppositeNode)) < abs_ID(getNodeID(node))
    {
        distance = (distance as ::core::ffi::c_long
            - (getNodeLength(node) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
        distance = (distance as ::core::ffi::c_long
            - (getNodeLength(oppositeNode) / 2 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
        if distance > 10 as Coordinate {
            adjustShortReadsByLength(node, distance);
            adjustLongReads(node, distance);
            appendGap(node, distance, graph);
        } else {
            adjustShortReadsByLength(node, 10 as Coordinate);
            adjustLongReads(node, 10 as Coordinate);
            appendGap(node, 10 as Coordinate, graph);
        }
        concatenateReadStarts(node, oppositeNode, graph);
        concatenateLongReads(node, oppositeNode, graph);
        absorbExtension(node, oppositeNode);
        recenterNode(node, oldLength);
        recenterLocalScaffold(node, oldLength);
        absorbExtensionInScaffold(node, oppositeNode);
        incrementVirtualCoverage(node, getVirtualCoverage(oppositeNode));
        if getNodeStatus(oppositeNode) != 0 {
            localConnect = localScaffold.offset(
                ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(oppositeNode, localConnect);
        }
        if getNodeStatus(getTwinNode(oppositeNode)) != 0 {
            localConnect = localScaffold.offset(
                (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(getTwinNode(oppositeNode), localConnect);
        }
        destroyNode(oppositeNode, graph);
    }
    return false_0 as boolean;
}
unsafe extern "C" fn unmarkInterestingNodes() {
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    loop {
        node = popNodeRecord();
        if node.is_null() {
            break;
        }
        setSingleNodeStatus(node, false_0 as boolean);
        localConnect = localScaffold.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(node)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut MiniConnection;
        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).nodeList = ::core::ptr::null_mut::<NodeList>();
    }
}
unsafe extern "C" fn findOppositeNode(
    mut node: *mut Node,
    mut oppositeNode: *mut *mut Node,
    mut distance: *mut Coordinate,
) {
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut node2: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut node2ID: IDnum = 0;
    *oppositeNode = ::core::ptr::null_mut::<Node>();
    *distance = 0 as Coordinate;
    nodeList = markedNodes;
    while !nodeList.is_null() {
        node2 = (*nodeList).node;
        node2ID = getNodeID(node2);
        localConnect = localScaffold.offset(
            (node2ID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
        ) as *mut MiniConnection;
        if !(node2 == node) {
            if !(getUniqueness(node2) == 0) {
                if !((*localConnect).distance < 0 as IDnum) {
                    if (*oppositeNode).is_null()
                        || *distance > (*localConnect).distance as Coordinate
                    {
                        *oppositeNode = node2;
                        *distance = (*localConnect).distance as Coordinate;
                    }
                }
            }
        }
        nodeList = (*nodeList).next;
    }
}
unsafe extern "C" fn expandLongNode(mut node: *mut Node, mut force_jumps: boolean) -> boolean {
    let mut hit: boolean = true_0 as boolean;
    let mut modified: boolean = false_0 as boolean;
    let mut oppositeNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut distance: Coordinate = 0 as Coordinate;
    markInterestingNodes(node);
    while hit != 0 {
        correctGraphLocally(node);
        findOppositeNode(node, &raw mut oppositeNode, &raw mut distance);
        hit = pushNeighbours(node, oppositeNode, distance, force_jumps);
        modified = (modified as ::core::ffi::c_int != 0 || hit as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as boolean;
    }
    unmarkInterestingNodes();
    return modified;
}
unsafe extern "C" fn expandLongNodes(mut force_jumps: boolean) -> boolean {
    let mut nodeID: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut modified: boolean = false_0 as boolean;
    nodeID = 1 as ::core::ffi::c_int as IDnum;
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        if !node.is_null() && getUniqueness(node) as ::core::ffi::c_int != 0 {
            modified = (expandLongNode(node, force_jumps) as ::core::ffi::c_int != 0
                || modified as ::core::ffi::c_int != 0) as ::core::ffi::c_int
                as boolean;
            modified = (expandLongNode(getTwinNode(node), force_jumps) as ::core::ffi::c_int != 0
                || modified as ::core::ffi::c_int != 0) as ::core::ffi::c_int
                as boolean;
        }
        nodeID += 1;
    }
    return modified;
}
unsafe extern "C" fn cleanMemory() {
    velvetLog(b"Cleaning memory\n\0" as *const u8 as *const ::core::ffi::c_char);
    cleanScaffoldMemory();
    destroyRecycleBin(nodeListMemory);
    nodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    free(localScaffold as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn exploitShortReadPairs(
    mut argGraph: *mut Graph,
    mut reads: *mut ReadSet,
    mut dubious: *mut boolean,
    mut shadows: *mut boolean,
    mut force_jumps: boolean,
) {
    let mut modified: boolean = true_0 as boolean;
    graph = argGraph;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    velvetLog(b"Starting pebble resolution...\n\0" as *const u8 as *const ::core::ffi::c_char);
    resetNodeStatus(graph);
    buildScaffold(graph, reads, dubious, shadows);
    prepareGraphForLocalCorrections(graph);
    localScaffold = callocOrExit3(
        (2 as IDnum * nodeCount(graph) + 1 as IDnum) as size_t,
        ::core::mem::size_of::<MiniConnection>() as size_t,
        b"MiniConnection\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut MiniConnection;
    while modified != 0 {
        modified = expandLongNodes(force_jumps);
    }
    cleanMemory();
    deactivateLocalCorrectionSettings();
    sortGapMarkers(graph);
    velvetLog(b"Pebble done.\n\0" as *const u8 as *const ::core::ffi::c_char);
}
pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::locallyCorrectedGraph::nodeList_st;
pub use crate::src::recycleBin::recycleBin_st;
pub use crate::src::scaffold::connection_st;
