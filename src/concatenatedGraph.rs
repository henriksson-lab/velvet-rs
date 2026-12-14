// Rust translation of Velvet src/concatenatedGraph.c. See LICENSE.txt and CREDITS.txt.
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
    fn destroyNode(node: *mut Node, graph: *mut Graph);
    fn getNodeInGraph(graph: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn simpleArcCount(node: *mut Node) -> ::core::ffi::c_int;
    fn getArc(node: *mut Node) -> *mut Arc;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn directlyAppendDescriptors(target: *mut Node, sourcei: *mut Node, totalLength: Coordinate);
    fn reallocateNodeDescriptor(node: *mut Node, length: Coordinate);
    fn getMarker(node: *mut Node) -> PassageMarkerI;
    fn getNodeReads(node: *mut Node, graph: *mut Graph) -> *mut ShortReadMarker;
    fn getNodeReadCount(node: *mut Node, graph: *mut Graph) -> IDnum;
    fn mergeNodeReads(target: *mut Node, source: *mut Node, graph: *mut Graph);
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
    fn setUniqueness(node: *mut Node, value: boolean);
    fn getUniqueness(node: *mut Node) -> boolean;
    fn appendNodeGaps(destination: *mut Node, source: *mut Node, graph: *mut Graph);
    fn createAnalogousArc(
        origin: *mut Node,
        destination: *mut Node,
        refArc: *mut Arc,
        graph: *mut Graph,
    );
    fn getDestination(arc: *mut Arc) -> *mut Node;
    fn getNextArc(arc: *mut Arc) -> *mut Arc;
    fn getShortReadMarkerAtIndex(array: *mut ShortReadMarker, index: IDnum)
        -> *mut ShortReadMarker;
    fn getShortReadMarkerPosition(marker: *mut ShortReadMarker) -> Coordinate;
    fn setShortReadMarkerPosition(marker: *mut ShortReadMarker, position: Coordinate);
    fn nodeCount(graph: *mut Graph) -> IDnum;
    fn renumberNodes(graph: *mut Graph);
    fn readStartsAreActivated(graph: *mut Graph) -> boolean;
    fn sortGapMarkers(graph: *mut Graph);
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn extractPassageMarker(marker: PassageMarkerI);
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn getPassageMarkerStart(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerFinish(marker: PassageMarkerI) -> Coordinate;
    fn getStartOffset(marker: PassageMarkerI) -> Coordinate;
    fn getFinishOffset(marker: PassageMarkerI) -> Coordinate;
    fn incrementFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn getTwinMarker(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn getPreviousInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn disconnectNextPassageMarker(marker: PassageMarkerI, graph: *mut Graph);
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
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;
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
unsafe extern "C" fn isLocallyInitial(mut marker: PassageMarkerI) -> boolean {
    let mut previous: PassageMarkerI = getPreviousInSequence(marker);
    return (previous == NULL_IDX as PassageMarkerI
        || getPassageMarkerFinish(previous) != getPassageMarkerStart(marker))
        as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn concatenateReadStarts(
    mut target: *mut Node,
    mut source: *mut Node,
    mut graph: *mut Graph,
) {
    let mut sourceLength: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    if target.is_null() || source.is_null() {
        return;
    }
    sourceArray = getNodeReads(source, graph);
    sourceLength = getNodeReadCount(source, graph);
    nodeLength = getNodeLength(target);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < sourceLength {
        marker = getShortReadMarkerAtIndex(sourceArray, index);
        position = getShortReadMarkerPosition(marker);
        if position != -(1 as ::core::ffi::c_int) as Coordinate {
            position =
                (position as ::core::ffi::c_long + nodeLength as ::core::ffi::c_long) as Coordinate;
            setShortReadMarkerPosition(marker, position);
        }
        index += 1;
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
    mergeNodeReads(target, source, graph);
    mergeNodeReads(getTwinNode(target), getTwinNode(source), graph);
}
#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn concatenateStringOfNodes(mut nodeA: *mut Node, mut graph: *mut Graph) {
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut nodeB: *mut Node = nodeA;
    let mut twinB: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nextNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    while simpleArcCount(nodeB) == 1 as ::core::ffi::c_int
        && simpleArcCount(getTwinNode(getDestination(getArc(nodeB)))) == 1 as ::core::ffi::c_int
        && getDestination(getArc(nodeB)) != getTwinNode(nodeB)
        && getDestination(getArc(nodeB)) != nodeA
    {
        totalLength = (totalLength as ::core::ffi::c_long
            + getNodeLength(nodeB) as ::core::ffi::c_long) as Coordinate;
        nodeB = getDestination(getArc(nodeB));
    }
    twinB = getTwinNode(nodeB);
    totalLength = (totalLength as ::core::ffi::c_long + getNodeLength(nodeB) as ::core::ffi::c_long)
        as Coordinate;
    reallocateNodeDescriptor(nodeA, totalLength);
    currentNode = nodeA;
    while currentNode != nodeB {
        currentNode = getDestination(getArc(currentNode));
        marker = getMarker(nodeA);
        while marker != NULL_IDX as PassageMarkerI {
            if getNode(getNextInSequence(marker)) != currentNode
                || getFinishOffset(marker) != 0 as Coordinate
                || getStartOffset(getNextInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerFinish(marker)
                    != getPassageMarkerStart(getNextInSequence(marker))
            {
                incrementFinishOffset(marker, getNodeLength(currentNode));
            }
            marker = getNextInNode(marker);
        }
        marker = getMarker(currentNode);
        while marker != NULL_IDX as PassageMarkerI {
            tmpMarker = getNextInNode(marker);
            if isLocallyInitial(marker) as ::core::ffi::c_int != 0
                || getNode(getPreviousInSequence(marker)) != nodeA
                || getStartOffset(marker) != 0 as Coordinate
                || getFinishOffset(getPreviousInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerStart(marker)
                    != getPassageMarkerFinish(getPreviousInSequence(marker))
            {
                extractPassageMarker(marker);
                incrementFinishOffset(getTwinMarker(marker), getNodeLength(nodeA));
                transposePassageMarker(marker, nodeA);
            } else {
                disconnectNextPassageMarker(getPreviousInSequence(marker), graph);
            }
            marker = tmpMarker;
        }
        concatenateReadStarts(nodeA, currentNode, graph);
        appendNodeGaps(nodeA, currentNode, graph);
        setUniqueness(
            nodeA,
            (getUniqueness(nodeA) as ::core::ffi::c_int != 0
                || getUniqueness(currentNode) as ::core::ffi::c_int != 0)
                as ::core::ffi::c_int as boolean,
        );
        let mut cat: Category = 0;
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            incrementVirtualCoverage(nodeA, cat, getVirtualCoverage(currentNode, cat));
            incrementOriginalVirtualCoverage(
                nodeA,
                cat,
                getOriginalVirtualCoverage(currentNode, cat),
            );
            cat += 1;
        }
        directlyAppendDescriptors(nodeA, currentNode, totalLength);
    }
    arc = getArc(nodeB);
    while !arc.is_null() {
        if getDestination(arc) != twinB {
            createAnalogousArc(nodeA, getDestination(arc), arc, graph);
        } else {
            createAnalogousArc(nodeA, twinA, arc, graph);
        }
        arc = getNextArc(arc);
    }
    currentNode = getTwinNode(nodeB);
    while currentNode != getTwinNode(nodeA) {
        arc = getArc(currentNode);
        nextNode = getDestination(arc);
        destroyNode(currentNode, graph);
        currentNode = nextNode;
    }
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn concatenateStringOfNodes(mut nodeA: *mut Node, mut graph: *mut Graph) {
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut nodeB: *mut Node = nodeA;
    let mut twinB: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nextNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    while simpleArcCount(nodeB) == 1 as ::core::ffi::c_int
        && simpleArcCount(getTwinNode(getDestination(getArc(nodeB)))) == 1 as ::core::ffi::c_int
        && getDestination(getArc(nodeB)) != getTwinNode(nodeB)
        && getDestination(getArc(nodeB)) != nodeA
    {
        totalLength = (totalLength as ::core::ffi::c_long
            + getNodeLength(nodeB) as ::core::ffi::c_long) as Coordinate;
        nodeB = getDestination(getArc(nodeB));
    }
    twinB = getTwinNode(nodeB);
    totalLength = (totalLength as ::core::ffi::c_long + getNodeLength(nodeB) as ::core::ffi::c_long)
        as Coordinate;
    reallocateNodeDescriptor(nodeA, totalLength);
    currentNode = nodeA;
    while currentNode != nodeB {
        currentNode = getDestination(getArc(currentNode));
        marker = getMarker(nodeA);
        while marker != NULL_IDX as PassageMarkerI {
            if getNode(getNextInSequence(marker)) != currentNode
                || getFinishOffset(marker) != 0 as Coordinate
                || getStartOffset(getNextInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerFinish(marker)
                    != getPassageMarkerStart(getNextInSequence(marker))
            {
                incrementFinishOffset(marker, getNodeLength(currentNode));
            }
            marker = getNextInNode(marker);
        }
        marker = getMarker(currentNode);
        while marker != NULL_IDX as PassageMarkerI {
            tmpMarker = getNextInNode(marker);
            if isLocallyInitial(marker) as ::core::ffi::c_int != 0
                || getNode(getPreviousInSequence(marker)) != nodeA
                || getStartOffset(marker) != 0 as Coordinate
                || getFinishOffset(getPreviousInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerStart(marker)
                    != getPassageMarkerFinish(getPreviousInSequence(marker))
            {
                extractPassageMarker(marker);
                incrementFinishOffset(getTwinMarker(marker), getNodeLength(nodeA));
                transposePassageMarker(marker, nodeA);
            } else {
                disconnectNextPassageMarker(getPreviousInSequence(marker), graph);
            }
            marker = tmpMarker;
        }
        concatenateReadStarts(nodeA, currentNode, graph);
        appendNodeGaps(nodeA, currentNode, graph);
        setUniqueness(
            nodeA,
            (getUniqueness(nodeA) as ::core::ffi::c_int != 0
                || getUniqueness(currentNode) as ::core::ffi::c_int != 0)
                as ::core::ffi::c_int as boolean,
        );
        incrementVirtualCoverage(nodeA, getVirtualCoverage(currentNode));
        directlyAppendDescriptors(nodeA, currentNode, totalLength);
    }
    arc = getArc(nodeB);
    while !arc.is_null() {
        if getDestination(arc) != twinB {
            createAnalogousArc(nodeA, getDestination(arc), arc, graph);
        } else {
            createAnalogousArc(nodeA, twinA, arc, graph);
        }
        arc = getNextArc(arc);
    }
    currentNode = getTwinNode(nodeB);
    while currentNode != getTwinNode(nodeA) {
        arc = getArc(currentNode);
        nextNode = getDestination(arc);
        destroyNode(currentNode, graph);
        currentNode = nextNode;
    }
}
#[no_mangle]
pub unsafe extern "C" fn concatenateGraph(mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    velvetLog(b"Concatenation...\n\0" as *const u8 as *const ::core::ffi::c_char);
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex < nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            twin = getTwinNode(node);
            while simpleArcCount(node) == 1 as ::core::ffi::c_int
                && simpleArcCount(getTwinNode(getDestination(getArc(node))))
                    == 1 as ::core::ffi::c_int
            {
                if getDestination(getArc(node)) == twin || getDestination(getArc(node)) == node {
                    break;
                }
                concatenateStringOfNodes(node, graph);
            }
            while simpleArcCount(twin) == 1 as ::core::ffi::c_int
                && simpleArcCount(getTwinNode(getDestination(getArc(twin))))
                    == 1 as ::core::ffi::c_int
            {
                if getDestination(getArc(twin)) == node || getDestination(getArc(twin)) == twin {
                    break;
                }
                concatenateStringOfNodes(twin, graph);
            }
        }
        nodeIndex += 1;
    }
    renumberNodes(graph);
    sortGapMarkers(graph);
    velvetLog(b"Concatenation over!\n\0" as *const u8 as *const ::core::ffi::c_char);
}
pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
