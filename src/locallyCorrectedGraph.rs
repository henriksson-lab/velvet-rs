// Rust translation of Velvet src/locallyCorrectedGraph.c. See LICENSE.txt and CREDITS.txt.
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
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getTwinNode(node: *mut Node) -> *mut Node;
    fn getArc(node: *mut Node) -> *mut Arc;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn getNodeStatus(node: *mut Node) -> boolean;
    fn getUniqueness(node: *mut Node) -> boolean;
    fn appendNodeSequence(node: *mut Node, sequence: *mut TightString, writeIndex: Coordinate);
    fn getMultiplicity(arc: *mut Arc) -> IDnum;
    fn getDestination(arc: *mut Arc) -> *mut Node;
    fn getNextArc(arc: *mut Arc) -> *mut Arc;
    fn nodeCount(graph_0: *mut Graph) -> IDnum;
    fn getWordLength(graph_0: *mut Graph) -> ::core::ffi::c_int;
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
    fn addUncertainPassageMarker(sequenceID: IDnum, node: *mut Node) -> PassageMarkerI;
    fn destroyPassageMarker(marker: PassageMarkerI);
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn setPassageMarkerStatus(marker: PassageMarkerI, status: boolean);
    fn getNextInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn connectPassageMarkers(previous_0: PassageMarkerI, next: PassageMarkerI, graph_0: *mut Graph);
    fn isTerminal(marker: PassageMarkerI) -> boolean;
    fn handicapNode(node: *mut Node);
    fn getMarkedNodeList() -> *mut NodeList;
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
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Nucleotide;
pub use crate::src::globals::Time;

pub type Codon = ::core::ffi::c_uchar;
pub type TightString = tString_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type PassageMarkerI = ArrayIdx;
pub type DFibHeap = dfibheap;
pub type DFibHeapNode = dfibheap_el;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct nodeList_st {
    pub node: *mut Node,
    pub previous: *mut NodeList,
    pub next: *mut NodeList,
}
pub type NodeList = nodeList_st;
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
static mut WORDLENGTH: ::core::ffi::c_int = 0;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut start: *mut Node = ::core::ptr::null::<Node>() as *mut Node;
static mut fastPath: PassageMarkerI = 0;
static mut slowPath: PassageMarkerI = 0;
static mut Fmatrix: *mut *mut ::core::ffi::c_double =
    ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
unsafe extern "C" fn setNodeTime(mut node: *mut Node, mut time: Time) {
    *times.offset((getNodeID(node) + nodeCount(graph)) as isize) = time;
}
unsafe extern "C" fn getNodeTime(mut node: *mut Node) -> Time {
    return *times.offset((getNodeID(node) + nodeCount(graph)) as isize);
}
unsafe extern "C" fn getNodePrevious(mut node: *mut Node) -> *mut Node {
    return *previous.offset((getNodeID(node) + nodeCount(graph)) as isize);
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
        if getNodeID(currentNode) > nodeCount(graph) || getNodeID(currentNode) < -nodeCount(graph) {
            velvetLog(
                b"Node ID??? %li %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                getNodeID(currentNode) as ::core::ffi::c_long,
                getNodeID(previousNode) as ::core::ffi::c_long,
            );
        }
        if getNodeTime(currentNode) != targetTime {
            return false_0 as boolean;
        }
        previousNode = currentNode;
        currentNode = getNodePrevious(currentNode);
    }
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
unsafe extern "C" fn cleanUpRedundancy_local() {
    let mut current: PassageMarkerI = 0;
    current = getNextInSequence(slowPath);
    while isTerminal(current) == 0 {
        handicapNode(getNode(current));
        current = getNextInSequence(current);
    }
    destroyPaths();
}
unsafe extern "C" fn comparePaths_local(mut destination: *mut Node, mut origin: *mut Node) {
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
    if extractSequence(fastPath, fastSequence) == 0 || extractSequence(slowPath, slowSequence) == 0
    {
        destroyPaths();
        return;
    }
    if compareSequences(fastSequence, slowSequence) != 0 {
        cleanUpRedundancy_local();
        return;
    }
    destroyPaths();
}
unsafe extern "C" fn tourBusArc_local(
    mut origin: *mut Node,
    mut arc: *mut Arc,
    mut originTime: Time,
) {
    let mut destination: *mut Node = getDestination(arc);
    let mut arcTime: Time = 0.;
    let mut totalTime: Time = 0.;
    let mut destinationTime: Time = 0.;
    let mut nodeIndex: IDnum = getNodeID(destination) + nodeCount(graph);
    let mut oldPrevious: *mut Node = *previous.offset(nodeIndex as isize);
    if oldPrevious == origin {
        return;
    }
    arcTime = getNodeLength(origin) as Time / getMultiplicity(arc) as Time;
    totalTime = originTime + arcTime;
    destinationTime = *times.offset(nodeIndex as isize);
    if destinationTime == -(1 as ::core::ffi::c_int) as ::core::ffi::c_double {
        setNodeTime(destination, totalTime);
        let ref mut fresh13 = *dheapNodes.offset(nodeIndex as isize);
        *fresh13 = insertNodeIntoDHeap(dheap, totalTime, destination);
        let ref mut fresh14 = *previous.offset(nodeIndex as isize);
        *fresh14 = origin;
        return;
    } else if destinationTime > totalTime {
        if (*dheapNodes.offset(nodeIndex as isize)).is_null() {
            return;
        }
        setNodeTime(destination, totalTime);
        replaceKeyInDHeap(dheap, *dheapNodes.offset(nodeIndex as isize), totalTime);
        let ref mut fresh15 = *previous.offset(nodeIndex as isize);
        *fresh15 = origin;
        comparePaths_local(destination, oldPrevious);
        return;
    } else {
        comparePaths_local(destination, origin);
    };
}
unsafe extern "C" fn tourBusNode_local(mut node: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nodeTime: Time = getNodeTime(node);
    arc = getArc(node);
    while !arc.is_null() {
        if !(getNodeStatus(getDestination(arc)) as ::core::ffi::c_int != 1 as ::core::ffi::c_int) {
            tourBusArc_local(node, arc, nodeTime);
            if getNodeStatus(node) as ::core::ffi::c_int != 1 as ::core::ffi::c_int {
                break;
            }
        }
        arc = getNextArc(arc);
    }
}
unsafe extern "C" fn isLocalDeadEnd(mut node: *mut Node) -> boolean {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    arc = getArc(node);
    while !arc.is_null() {
        if getNodeStatus(getDestination(arc)) as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
        arc = getNextArc(arc);
    }
    return true_0 as boolean;
}
unsafe extern "C" fn isLocalTwinDeadEnd(mut node: *mut Node) -> boolean {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    arc = getArc(getTwinNode(node));
    while !arc.is_null() {
        if getNodeStatus(getTwinNode(getDestination(arc))) as ::core::ffi::c_int
            == 1 as ::core::ffi::c_int
        {
            return false_0 as boolean;
        }
        arc = getNextArc(arc);
    }
    return true_0 as boolean;
}
unsafe extern "C" fn clipTipsVeryHardLocally() {
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut next: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut current: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut modified: boolean = true_0 as boolean;
    while modified != 0 {
        modified = false_0 as boolean;
        nodeList = getMarkedNodeList();
        while !nodeList.is_null() {
            next = (*nodeList).next;
            current = (*nodeList).node;
            if !(current.is_null()
                || getNodeStatus(current) as ::core::ffi::c_int != 1 as ::core::ffi::c_int)
            {
                if !(getUniqueness(current) != 0) {
                    if isLocalDeadEnd(current) as ::core::ffi::c_int != 0
                        || isLocalTwinDeadEnd(current) as ::core::ffi::c_int != 0
                    {
                        handicapNode(current);
                        modified = true_0 as boolean;
                    }
                }
            }
            nodeList = next;
        }
    }
}
unsafe extern "C" fn tourBus_local(mut startingPoint: *mut Node) {
    let mut currentNode: *mut Node = startingPoint;
    let mut nodeID: IDnum = getNodeID(startingPoint) + nodeCount(graph);
    *times.offset(nodeID as isize) = 0 as ::core::ffi::c_int as Time;
    let ref mut fresh11 = *previous.offset(nodeID as isize);
    *fresh11 = currentNode;
    while !currentNode.is_null() {
        let ref mut fresh12 =
            *dheapNodes.offset((getNodeID(currentNode) + nodeCount(graph)) as isize);
        *fresh12 = ::core::ptr::null_mut::<DFibHeapNode>();
        tourBusNode_local(currentNode);
        currentNode = removeNextNodeFromDHeap(dheap);
    }
}
#[no_mangle]
pub unsafe extern "C" fn prepareGraphForLocalCorrections(mut argGraph: *mut Graph) {
    let mut nodes: IDnum = nodeCount(argGraph);
    let mut index: IDnum = 0;
    graph = argGraph;
    WORDLENGTH = getWordLength(graph);
    velvetLog(
        b"Preparing to correct graph with cutoff %f\n\0" as *const u8 as *const ::core::ffi::c_char,
        MAXDIVERGENCE,
    );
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
    dheap = newDFibHeap();
    fastSequence = newTightString(MAXREADLENGTH as Coordinate);
    slowSequence = newTightString(MAXREADLENGTH as Coordinate);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < 2 as IDnum * nodeCount(graph) + 1 as IDnum {
        *times.offset(index as isize) = -(1 as ::core::ffi::c_int) as Time;
        let ref mut fresh6 = *dheapNodes.offset(index as isize);
        *fresh6 = ::core::ptr::null_mut::<DFibHeapNode>();
        let ref mut fresh7 = *previous.offset(index as isize);
        *fresh7 = ::core::ptr::null_mut::<Node>();
        index += 1;
    }
    Fmatrix = callocOrExit3(
        (MAXREADLENGTH + 1 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t,
        b"double *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_double;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < MAXREADLENGTH as IDnum + 1 as IDnum {
        let ref mut fresh8 = *Fmatrix.offset(index as isize);
        *fresh8 = callocOrExit3(
            (MAXREADLENGTH + 1 as ::core::ffi::c_int) as size_t,
            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
            b"double\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_double;
        index += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn correctGraphLocally(mut argStart: *mut Node) {
    let mut nodeIndex: IDnum = 0;
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    start = argStart;
    clipTipsVeryHardLocally();
    nodeList = getMarkedNodeList();
    while !nodeList.is_null() {
        nodeIndex = getNodeID((*nodeList).node) + nodeCount(graph);
        *times.offset(nodeIndex as isize) = -(1 as ::core::ffi::c_int) as Time;
        let ref mut fresh9 = *dheapNodes.offset(nodeIndex as isize);
        *fresh9 = ::core::ptr::null_mut::<DFibHeapNode>();
        let ref mut fresh10 = *previous.offset(nodeIndex as isize);
        *fresh10 = ::core::ptr::null_mut::<Node>();
        nodeList = (*nodeList).next;
    }
    tourBus_local(start);
}
#[no_mangle]
pub unsafe extern "C" fn deactivateLocalCorrectionSettings() {
    velvetLog(
        b"Deactivating local correction settings\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut index: IDnum = 0;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index <= MAXREADLENGTH as IDnum {
        free(*Fmatrix.offset(index as isize) as *mut ::core::ffi::c_void);
        index += 1;
    }
    free(Fmatrix as *mut ::core::ffi::c_void);
    free(times as *mut ::core::ffi::c_void);
    free(previous as *mut ::core::ffi::c_void);
    free(dheapNodes as *mut ::core::ffi::c_void);
    destroyDHeap(dheap);
    destroyTightString(fastSequence);
    destroyTightString(slowSequence);
}
#[no_mangle]
pub unsafe extern "C" fn setLocalMaxReadLength(mut value: ::core::ffi::c_int) {
    MAXREADLENGTH = value;
    MAXNODELENGTH = 2 as ::core::ffi::c_int * value;
}
#[no_mangle]
pub unsafe extern "C" fn setLocalMaxGaps(mut value: ::core::ffi::c_int) {
    MAXGAPS = value;
}
#[no_mangle]
pub unsafe extern "C" fn setLocalMaxDivergence(mut value: ::core::ffi::c_double) {
    MAXDIVERGENCE = value;
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::dfib::dfibheap;
pub use crate::src::dfib::dfibheap_el;
pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphStats::tString_st;
