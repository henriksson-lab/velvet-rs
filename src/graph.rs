// Rust translation of Velvet src/graph.c. See LICENSE.txt and CREDITS.txt.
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
    fn fgetc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
    fn newTightString(size: Coordinate) -> *mut TightString;
    fn getNucleotide(nucleotideIndex: Coordinate, tString: *mut TightString) -> Nucleotide;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
    fn writeNucleotideAtPosition(
        nucleotide: Nucleotide,
        position: Coordinate,
        tString: *mut TightString,
    );
    fn newPassageMarker(
        seqID: IDnum,
        start: Coordinate,
        finish: Coordinate,
        startOffset: Coordinate,
        finishOffset: Coordinate,
    ) -> PassageMarkerI;
    fn destroyPassageMarker(marker: PassageMarkerI);
    fn destroyAllPassageMarkers();
    fn getNode(marker: PassageMarkerI) -> *mut Node;
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn exportMarker(
        outfile: *mut FILE,
        marker: PassageMarkerI,
        sequences: *mut TightString,
        wordLength: ::core::ffi::c_int,
    );
    fn getPassageMarkerSequenceID(marker: PassageMarkerI) -> IDnum;
    fn getPassageMarkerStart(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerFinish(marker: PassageMarkerI) -> Coordinate;
    fn getPassageMarkerLength(marker: PassageMarkerI) -> Coordinate;
    fn getTwinMarker(marker: PassageMarkerI) -> PassageMarkerI;
    fn getNextInNode(marker: PassageMarkerI) -> PassageMarkerI;
    fn setNextInNode(marker: PassageMarkerI, next: PassageMarkerI);
    fn setTopOfTheNode(marker: PassageMarkerI);
    fn getPreviousInSequence(marker: PassageMarkerI) -> PassageMarkerI;
    fn connectPassageMarkers(previous: PassageMarkerI, next: PassageMarkerI, graph: *mut Graph);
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
    fn exitErrorf(
        exitStatus: ::core::ffi::c_int,
        showErrno: boolean,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
    fn resetWordFilter(wordLength: ::core::ffi::c_int);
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

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

pub use crate::src::globals::Descriptor;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Category;

pub use crate::src::globals::ArrayIdx;

pub type Codon = ::core::ffi::c_uchar;

pub type TightString = tString_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct arc_st {
    pub twinArc: *mut Arc,
    pub next: *mut Arc,
    pub previous: *mut Arc,
    pub nextInLookupTable: *mut Arc,
    pub destination: *mut Node,
    pub multiplicity: IDnum,
}

pub type Node = node_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct node_st {
    pub twinNode: *mut Node,
    pub arc: *mut Arc,
    pub descriptor: *mut Descriptor,
    pub marker: PassageMarkerI,
    pub length: IDnum,
    #[cfg(not(feature = "single-coverage"))]
    pub virtualCoverage: [IDnum; CATEGORIES as usize],
    #[cfg(not(feature = "single-coverage"))]
    pub originalVirtualCoverage: [IDnum; CATEGORIES as usize],
    #[cfg(feature = "single-coverage")]
    pub virtualCoverage: IDnum,
    pub ID: IDnum,
    pub arcCount: IDnum,
    pub status: boolean,
    pub uniqueness: boolean,
}

pub type PassageMarkerI = ArrayIdx;

pub type Arc = arc_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct graph_st {
    pub nodes: *mut *mut Node,
    pub arcLookupTable: *mut *mut Arc,
    pub nodeReads: *mut *mut ShortReadMarker,
    pub nodeReadCounts: *mut IDnum,
    pub gapMarkers: *mut *mut GapMarker,
    pub insertLengths: [Coordinate; CATEGORIES as usize + 1],
    pub insertLengths_var: [::core::ffi::c_double; CATEGORIES as usize + 1],
    pub sequenceCount: IDnum,
    pub nodeCount: IDnum,
    pub wordLength: ::core::ffi::c_int,
    pub double_stranded: boolean,
}

pub type GapMarker = gapMarker_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct gapMarker_st {
    pub next: *mut GapMarker,
    pub position: IDnum,
    pub length: IDnum,
}

pub type ShortReadMarker = shortReadMarker_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct shortReadMarker_st {
    pub position: IDnum,
    pub readID: IDnum,
    pub offset: ShortLength,
}

pub type Graph = graph_st;

pub type RecycleBin = recycleBin_st;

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

pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);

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

pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const ADENINE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const CYTOSINE: ::core::ffi::c_int = 1;

pub const GUANINE: ::core::ffi::c_int = 2;

pub const THYMINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

static mut arcMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static mut nodeMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static mut gapMarkerMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

pub const BLOCKSIZE: ::core::ffi::c_int = 50 as ::core::ffi::c_int;

pub const GAPBLOCKSIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn allocateArc() -> *mut Arc {
    if arcMemory.is_null() {
        arcMemory = newRecycleBin(::core::mem::size_of::<Arc>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(arcMemory) as *mut Arc;
}

#[no_mangle]
pub unsafe extern "C" fn deallocateArc(mut arc: *mut Arc) {
    deallocatePointer(arcMemory, arc as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn allocateNode() -> *mut Node {
    if nodeMemory.is_null() {
        nodeMemory = newRecycleBin(::core::mem::size_of::<Node>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(nodeMemory) as *mut Node;
}

#[no_mangle]
pub unsafe extern "C" fn deallocateNode(mut node: *mut Node) {
    deallocatePointer(nodeMemory, node as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn getTwinNode(mut node: *mut Node) -> *mut Node {
    return (*node).twinNode;
}

#[no_mangle]
pub unsafe extern "C" fn insertPassageMarker(
    mut marker: PassageMarkerI,
    mut destination: *mut Node,
) {
    setTopOfTheNode(marker);
    setNextInNode(marker, (*destination).marker);
    (*destination).marker = marker;
}

#[no_mangle]
pub unsafe extern "C" fn getNodeLength(mut node: *mut Node) -> Coordinate {
    return (*node).length as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn nodeCount(mut graph: *mut Graph) -> IDnum {
    return (*graph).nodeCount;
}

#[no_mangle]
pub unsafe extern "C" fn sequenceCount(mut graph: *mut Graph) -> IDnum {
    return (*graph).sequenceCount;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn createArc(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut graph: *mut Graph,
) -> *mut Arc {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destinationTwin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut lookupIndex: IDnum = 0;
    if originNode.is_null() || destinationNode.is_null() {
        return ::core::ptr::null_mut::<Arc>();
    }
    arc = getArcBetweenNodes(originNode, destinationNode, graph);
    if !arc.is_null() {
        (*arc).multiplicity += 1;
        (*(*arc).twinArc).multiplicity += 1;
        return arc;
    }
    arc = allocateArc();
    (*arc).destination = destinationNode;
    (*arc).multiplicity = 1 as ::core::ffi::c_int as IDnum;
    (*arc).previous = ::core::ptr::null_mut::<Arc>();
    (*arc).next = (*originNode).arc;
    if !(*originNode).arc.is_null() {
        (*(*originNode).arc).previous = arc;
    }
    (*originNode).arc = arc;
    (*originNode).arcCount += 1;
    destinationTwin = (*destinationNode).twinNode;
    if destinationTwin == originNode {
        (*arc).multiplicity += 1;
        (*arc).twinArc = arc;
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex = 2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount;
            (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            let ref mut fresh35 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh35 = arc;
        }
        return arc;
    }
    twinArc = allocateArc();
    (*twinArc).destination = (*originNode).twinNode;
    (*twinArc).multiplicity = 1 as ::core::ffi::c_int as IDnum;
    (*twinArc).previous = ::core::ptr::null_mut::<Arc>();
    (*twinArc).next = (*destinationTwin).arc;
    if !(*destinationTwin).arc.is_null() {
        (*(*destinationTwin).arc).previous = twinArc;
    }
    (*destinationTwin).arc = twinArc;
    (*destinationTwin).arcCount += 1;
    (*arc).twinArc = twinArc;
    (*twinArc).twinArc = arc;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*originNode).ID + (*destinationNode).ID + 3 as IDnum * (*graph).nodeCount;
        (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh36 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh36 = arc;
        lookupIndex = -(2 as IDnum) * (*destinationNode).ID - (*originNode).ID
            + 3 as IDnum * (*graph).nodeCount;
        (*twinArc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh37 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh37 = twinArc;
    }
    return arc;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn createArc(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut graph: *mut Graph,
) -> *mut Arc {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destinationTwin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut lookupIndex: IDnum = 0;
    if originNode.is_null() || destinationNode.is_null() {
        return ::core::ptr::null_mut::<Arc>();
    }
    arc = getArcBetweenNodes(originNode, destinationNode, graph);
    if !arc.is_null() {
        (*arc).multiplicity += 1;
        (*(*arc).twinArc).multiplicity += 1;
        return arc;
    }
    arc = crate::omp::critical(|| allocateArc());
    (*arc).destination = destinationNode;
    (*arc).multiplicity = 1 as ::core::ffi::c_int as IDnum;
    (*arc).previous = ::core::ptr::null_mut::<Arc>();
    (*arc).next = (*originNode).arc;
    if !(*originNode).arc.is_null() {
        (*(*originNode).arc).previous = arc;
    }
    (*originNode).arc = arc;
    (*originNode).arcCount += 1;
    destinationTwin = (*destinationNode).twinNode;
    if destinationTwin == originNode {
        (*arc).multiplicity += 1;
        (*arc).twinArc = arc;
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex = 2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount;
            (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            let ref mut fresh35 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh35 = arc;
        }
        return arc;
    }
    twinArc = crate::omp::critical(|| allocateArc());
    (*twinArc).destination = (*originNode).twinNode;
    (*twinArc).multiplicity = 1 as ::core::ffi::c_int as IDnum;
    (*twinArc).previous = ::core::ptr::null_mut::<Arc>();
    (*twinArc).next = (*destinationTwin).arc;
    if !(*destinationTwin).arc.is_null() {
        (*(*destinationTwin).arc).previous = twinArc;
    }
    (*destinationTwin).arc = twinArc;
    (*destinationTwin).arcCount += 1;
    (*arc).twinArc = twinArc;
    (*twinArc).twinArc = arc;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*originNode).ID + (*destinationNode).ID + 3 as IDnum * (*graph).nodeCount;
        (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh36 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh36 = arc;
        lookupIndex = -(2 as IDnum) * (*destinationNode).ID - (*originNode).ID
            + 3 as IDnum * (*graph).nodeCount;
        (*twinArc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh37 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh37 = twinArc;
    }
    return arc;
}

#[no_mangle]
pub unsafe extern "C" fn createAnalogousArc(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut refArc: *mut Arc,
    mut graph: *mut Graph,
) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destinationTwin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut lookupIndex: IDnum = 0;
    if originNode.is_null() || destinationNode.is_null() {
        return;
    }
    arc = getArcBetweenNodes(originNode, destinationNode, graph);
    if !arc.is_null() {
        if (*refArc).twinArc != refArc {
            (*arc).multiplicity =
                ((*arc).multiplicity as IDnum + getMultiplicity(refArc) as IDnum) as IDnum;
            (*(*arc).twinArc).multiplicity = ((*(*arc).twinArc).multiplicity as IDnum
                + getMultiplicity(refArc) as IDnum)
                as IDnum;
        } else {
            (*arc).multiplicity = ((*arc).multiplicity as IDnum
                + (getMultiplicity(refArc) / 2 as IDnum) as IDnum)
                as IDnum;
            (*(*arc).twinArc).multiplicity = ((*(*arc).twinArc).multiplicity as IDnum
                + (getMultiplicity(refArc) / 2 as IDnum) as IDnum)
                as IDnum;
        }
        return;
    }
    arc = allocateArc();
    (*arc).destination = destinationNode;
    (*arc).multiplicity = getMultiplicity(refArc);
    (*arc).previous = ::core::ptr::null_mut::<Arc>();
    (*arc).next = (*originNode).arc;
    if !(*originNode).arc.is_null() {
        (*(*originNode).arc).previous = arc;
    }
    (*originNode).arc = arc;
    (*originNode).arcCount += 1;
    destinationTwin = (*destinationNode).twinNode;
    if destinationTwin == originNode {
        (*arc).twinArc = arc;
        if (*refArc).twinArc != refArc {
            (*arc).multiplicity = ((*arc).multiplicity as IDnum * 2 as IDnum) as IDnum;
        }
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex = 2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount;
            (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            let ref mut fresh38 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh38 = arc;
        }
        return;
    }
    twinArc = allocateArc();
    (*twinArc).destination = (*originNode).twinNode;
    (*twinArc).multiplicity = getMultiplicity(refArc);
    (*twinArc).previous = ::core::ptr::null_mut::<Arc>();
    (*twinArc).next = (*destinationTwin).arc;
    if !(*destinationTwin).arc.is_null() {
        (*(*destinationTwin).arc).previous = twinArc;
    }
    (*destinationTwin).arc = twinArc;
    (*destinationTwin).arcCount += 1;
    (*arc).twinArc = twinArc;
    (*twinArc).twinArc = arc;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*originNode).ID + (*destinationNode).ID + 3 as IDnum * (*graph).nodeCount;
        (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh39 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh39 = arc;
        lookupIndex = -(2 as IDnum) * (*destinationNode).ID - (*originNode).ID
            + 3 as IDnum * (*graph).nodeCount;
        (*twinArc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh40 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh40 = twinArc;
    }
}

#[no_mangle]
pub unsafe extern "C" fn getArcBetweenNodes(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut graph: *mut Graph,
) -> *mut Arc {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinDestination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twinOrigin: *mut Node = ::core::ptr::null_mut::<Node>();
    if originNode.is_null() || destinationNode.is_null() {
        return ::core::ptr::null_mut::<Arc>();
    }
    if !(*graph).arcLookupTable.is_null() {
        arc = *(*graph).arcLookupTable.offset(
            (2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount) as isize,
        );
        while !arc.is_null() {
            if (*arc).destination == destinationNode {
                return arc;
            }
            arc = (*arc).nextInLookupTable;
        }
        return ::core::ptr::null_mut::<Arc>();
    }
    twinDestination = (*destinationNode).twinNode;
    if (*originNode).arcCount <= (*twinDestination).arcCount {
        arc = (*originNode).arc;
        while !arc.is_null() {
            if (*arc).destination == destinationNode {
                return arc;
            }
            arc = (*arc).next;
        }
        return ::core::ptr::null_mut::<Arc>();
    }
    twinOrigin = (*originNode).twinNode;
    arc = (*twinDestination).arc;
    while !arc.is_null() {
        if (*arc).destination == twinOrigin {
            return (*arc).twinArc;
        }
        arc = (*arc).next;
    }
    return ::core::ptr::null_mut::<Arc>();
}

#[no_mangle]
pub unsafe extern "C" fn destroyArc(mut arc: *mut Arc, mut graph: *mut Graph) {
    let mut origin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut currentArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut lookupIndex: IDnum = 0;
    if arc.is_null() {
        return;
    }
    twinArc = (*arc).twinArc;
    origin = (*(*twinArc).destination).twinNode;
    destination = (*(*arc).destination).twinNode;
    if (*origin).arc == arc {
        (*origin).arc = (*arc).next;
        if !(*origin).arc.is_null() {
            (*(*origin).arc).previous = ::core::ptr::null_mut::<Arc>();
        }
    } else {
        (*(*arc).previous).next = (*arc).next;
        if !(*arc).next.is_null() {
            (*(*arc).next).previous = (*arc).previous;
        }
    }
    (*origin).arcCount -= 1;
    if destination == origin {
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex =
                2 as IDnum * (*origin).ID - (*destination).ID + 3 as IDnum * (*graph).nodeCount;
            currentArc = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            if currentArc == arc {
                let ref mut fresh9 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
                *fresh9 = (*arc).nextInLookupTable;
            } else {
                while (*currentArc).nextInLookupTable != arc {
                    currentArc = (*currentArc).nextInLookupTable;
                }
                (*currentArc).nextInLookupTable = (*twinArc).nextInLookupTable;
            }
        }
        deallocateArc(arc);
        return;
    }
    if (*destination).arc == twinArc {
        (*destination).arc = (*twinArc).next;
        if !(*destination).arc.is_null() {
            (*(*destination).arc).previous = ::core::ptr::null_mut::<Arc>();
        }
    } else {
        (*(*twinArc).previous).next = (*twinArc).next;
        if !(*twinArc).next.is_null() {
            (*(*twinArc).next).previous = (*twinArc).previous;
        }
    }
    (*destination).arcCount -= 1;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*origin).ID - (*destination).ID + 3 as IDnum * (*graph).nodeCount;
        currentArc = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        if currentArc == arc {
            let ref mut fresh10 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh10 = (*arc).nextInLookupTable;
        } else {
            while (*currentArc).nextInLookupTable != arc {
                currentArc = (*currentArc).nextInLookupTable;
            }
            (*currentArc).nextInLookupTable = (*arc).nextInLookupTable;
        }
        lookupIndex =
            2 as IDnum * (*destination).ID - (*origin).ID + 3 as IDnum * (*graph).nodeCount;
        currentArc = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        if currentArc == twinArc {
            let ref mut fresh11 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh11 = (*twinArc).nextInLookupTable;
        } else {
            while (*currentArc).nextInLookupTable != twinArc {
                currentArc = (*currentArc).nextInLookupTable;
            }
            (*currentArc).nextInLookupTable = (*twinArc).nextInLookupTable;
        }
    }
    deallocateArc(arc);
    deallocateArc(twinArc);
}

#[no_mangle]
pub unsafe extern "C" fn destroyNode(mut node: *mut Node, mut graph: *mut Graph) {
    let mut twin: *mut Node = (*node).twinNode;
    let mut ID: IDnum = (*node).ID;
    let mut index: IDnum = 0;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    while !(*node).arc.is_null() {
        destroyArc((*node).arc, graph);
    }
    while !(*twin).arc.is_null() {
        destroyArc((*twin).arc, graph);
    }
    free((*node).descriptor as *mut ::core::ffi::c_void);
    free((*twin).descriptor as *mut ::core::ffi::c_void);
    while (*node).marker != NULL_IDX as PassageMarkerI {
        destroyPassageMarker((*node).marker);
    }
    if !(*graph).nodeReads.is_null() {
        index = ID + (*graph).nodeCount;
        free(*(*graph).nodeReads.offset(index as isize) as *mut ::core::ffi::c_void);
        let ref mut fresh6 = *(*graph).nodeReads.offset(index as isize);
        *fresh6 = ::core::ptr::null_mut::<ShortReadMarker>();
        *(*graph).nodeReadCounts.offset(index as isize) = 0 as ::core::ffi::c_int as IDnum;
        index = -ID + (*graph).nodeCount;
        free(*(*graph).nodeReads.offset(index as isize) as *mut ::core::ffi::c_void);
        let ref mut fresh7 = *(*graph).nodeReads.offset(index as isize);
        *fresh7 = ::core::ptr::null_mut::<ShortReadMarker>();
        *(*graph).nodeReadCounts.offset(index as isize) = 0 as ::core::ffi::c_int as IDnum;
    }
    let ref mut fresh8 = *(*graph).nodes.offset(ID as isize);
    *fresh8 = ::core::ptr::null_mut::<Node>();
    deallocateNode(node);
    deallocateNode(twin);
}

#[no_mangle]
pub unsafe extern "C" fn outDegree(mut node: *mut Node) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arc: *mut Arc = (*node).arc;
    while !arc.is_null() {
        result += (*arc).multiplicity as ::core::ffi::c_int;
        arc = (*arc).next;
    }
    return result;
}

#[no_mangle]
pub unsafe extern "C" fn simpleArcCount(mut node: *mut Node) -> ::core::ffi::c_int {
    return (*node).arcCount as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "C" fn arcCount(mut node: *mut Node) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if node.is_null() {
        return result;
    }
    arc = (*node).arc;
    while !arc.is_null() {
        result += 1;
        if (*arc).destination == (*node).twinNode {
            result += 1;
        }
        arc = (*arc).next;
    }
    return result;
}

unsafe extern "C" fn getNucleotideInDescriptor(
    mut descriptor: *mut Descriptor,
    mut i: Coordinate,
) -> Nucleotide {
    let mut fourMer: *mut Descriptor = descriptor.offset((i / 4 as Coordinate) as isize);
    match i % 4 as Coordinate {
        0 => {
            return (*fourMer as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as Nucleotide;
        }
        1 => {
            return ((*fourMer as ::core::ffi::c_int & 12 as ::core::ffi::c_int)
                >> 2 as ::core::ffi::c_int) as Nucleotide;
        }
        2 => {
            return ((*fourMer as ::core::ffi::c_int & 48 as ::core::ffi::c_int)
                >> 4 as ::core::ffi::c_int) as Nucleotide;
        }
        3 => {
            return ((*fourMer as ::core::ffi::c_int & 192 as ::core::ffi::c_int)
                >> 6 as ::core::ffi::c_int) as Nucleotide;
        }
        _ => {}
    }
    return 0 as Nucleotide;
}

#[no_mangle]
pub unsafe extern "C" fn getNucleotideInNode(
    mut node: *mut Node,
    mut index: Coordinate,
) -> Nucleotide {
    return getNucleotideInDescriptor((*node).descriptor, index);
}

#[no_mangle]
pub unsafe extern "C" fn getMarker(mut node: *mut Node) -> PassageMarkerI {
    return (*node).marker;
}

#[no_mangle]
pub unsafe extern "C" fn setMarker(mut node: *mut Node, mut marker: PassageMarkerI) {
    if node.is_null() {
        return;
    }
    if marker == NULL_IDX as PassageMarkerI {
        (*node).marker = NULL_IDX as PassageMarkerI;
        (*(*node).twinNode).marker = NULL_IDX as PassageMarkerI;
        return;
    }
    (*node).marker = marker;
    setTopOfTheNode(marker);
    (*(*node).twinNode).marker = getTwinMarker(marker);
    setTopOfTheNode(getTwinMarker(marker));
}

#[no_mangle]
pub unsafe extern "C" fn setNodeStatus(mut node: *mut Node, mut status: boolean) {
    (*node).status = status;
    (*(*node).twinNode).status = status;
}

#[no_mangle]
pub unsafe extern "C" fn setSingleNodeStatus(mut node: *mut Node, mut status: boolean) {
    (*node).status = status;
}

#[no_mangle]
pub unsafe extern "C" fn getNodeStatus(mut node: *mut Node) -> boolean {
    if node.is_null() {
        return false_0 as boolean;
    }
    return (*node).status;
}

#[no_mangle]
pub unsafe extern "C" fn getNodeID(mut node: *mut Node) -> IDnum {
    if node.is_null() {
        return 0 as IDnum;
    }
    return (*node).ID;
}

#[no_mangle]
pub unsafe extern "C" fn resetNodeStatus(mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= (*graph).nodeCount {
        node = *(*graph).nodes.offset(nodeIndex as isize);
        if !node.is_null() {
            (*node).status = false_0 as boolean;
            (*(*node).twinNode).status = false_0 as boolean;
        }
        nodeIndex += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn getNodeInGraph(mut graph: *mut Graph, mut nodeID: IDnum) -> *mut Node {
    if nodeID == 0 as IDnum {
        return ::core::ptr::null_mut::<Node>();
    } else if nodeID > 0 as IDnum {
        return *(*graph).nodes.offset(nodeID as isize);
    } else if (*(*graph).nodes.offset(-nodeID as isize)).is_null() {
        return ::core::ptr::null_mut::<Node>();
    } else {
        return (**(*graph).nodes.offset(-nodeID as isize)).twinNode;
    };
}

#[no_mangle]
pub unsafe extern "C" fn getArc(mut node: *mut Node) -> *mut Arc {
    return (*node).arc;
}

#[no_mangle]
pub unsafe extern "C" fn getNextArc(mut arc: *mut Arc) -> *mut Arc {
    return (*arc).next;
}

#[no_mangle]
pub unsafe extern "C" fn getMultiplicity(mut arc: *mut Arc) -> IDnum {
    if arc.is_null() {
        return 0 as IDnum;
    }
    return (*arc).multiplicity;
}

#[no_mangle]
pub unsafe extern "C" fn getOrigin(mut arc: *mut Arc) -> *mut Node {
    if arc.is_null() {
        return ::core::ptr::null_mut::<Node>();
    }
    return (*(*(*arc).twinArc).destination).twinNode;
}

#[no_mangle]
pub unsafe extern "C" fn getDestination(mut arc: *mut Arc) -> *mut Node {
    if arc.is_null() {
        return ::core::ptr::null_mut::<Node>();
    }
    return (*arc).destination;
}

#[no_mangle]
pub unsafe extern "C" fn markerCount(mut node: *mut Node) -> IDnum {
    let mut count: IDnum = 0 as IDnum;
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        count += 1;
        marker = getNextInNode(marker);
    }
    return count;
}

#[no_mangle]
pub unsafe extern "C" fn appendNodeSequence(
    mut node: *mut Node,
    mut sequence: *mut TightString,
    mut writeIndex: Coordinate,
) {
    let mut i: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    i = 0 as Coordinate;
    while i < getNodeLength(node) {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, i);
        writeNucleotideAtPosition(nucleotide, i + writeIndex, sequence);
        i += 1;
    }
}

unsafe extern "C" fn writeNucleotideInDescriptor(
    mut nucleotide: Nucleotide,
    mut descriptor: *mut Descriptor,
    mut i: Coordinate,
) {
    let mut fourMer: *mut Descriptor = descriptor.offset((i / 4 as Coordinate) as isize);
    match i % 4 as Coordinate {
        3 => {
            *fourMer = (*fourMer as ::core::ffi::c_int & 63 as ::core::ffi::c_int) as Descriptor;
            *fourMer = (*fourMer as ::core::ffi::c_int
                + ((nucleotide as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as Descriptor;
            return;
        }
        2 => {
            *fourMer = (*fourMer as ::core::ffi::c_int & 207 as ::core::ffi::c_int) as Descriptor;
            *fourMer = (*fourMer as ::core::ffi::c_int
                + ((nucleotide as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
                as Descriptor;
            return;
        }
        1 => {
            *fourMer = (*fourMer as ::core::ffi::c_int & 243 as ::core::ffi::c_int) as Descriptor;
            *fourMer = (*fourMer as ::core::ffi::c_int
                + ((nucleotide as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as Descriptor;
            return;
        }
        0 => {
            *fourMer = (*fourMer as ::core::ffi::c_int & 252 as ::core::ffi::c_int) as Descriptor;
            *fourMer =
                (*fourMer as ::core::ffi::c_int + nucleotide as ::core::ffi::c_int) as Descriptor;
        }
        _ => {}
    };
}

#[inline]
unsafe extern "C" fn mergeDescriptors(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut arrayLength: size_t,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0;
    let mut readOffset: ::core::ffi::c_int = 0;
    let mut writeOffset: ::core::ffi::c_int = 0;
    let mut new: *mut Descriptor = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    let mut index: Coordinate = 0;
    readPtr = descr;
    readCopy = *readPtr;
    writePtr = new;
    writeOffset = 0 as ::core::ffi::c_int;
    index = 0 as Coordinate;
    while index < destinationLength {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        *writePtr = (*writePtr as ::core::ffi::c_int
            + ((readCopy as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int)) as Descriptor;
        readCopy = (readCopy as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 as ::core::ffi::c_int {
            writePtr = writePtr.offset(1);
            readPtr = readPtr.offset(1);
            if index < destinationLength - 1 as Coordinate {
                readCopy = *readPtr;
            }
            writeOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
    readPtr = copy;
    readCopy = *readPtr;
    readOffset = 0 as ::core::ffi::c_int;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        *writePtr = (*writePtr as ::core::ffi::c_int
            + ((readCopy as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int)) as Descriptor;
        readCopy = (readCopy as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 as ::core::ffi::c_int {
            writePtr = writePtr.offset(1);
            writeOffset = 0 as ::core::ffi::c_int;
        }
        readOffset += 1;
        if readOffset == 4 as ::core::ffi::c_int {
            readPtr = readPtr.offset(1);
            if index < sourceLength - 1 as Coordinate {
                readCopy = *readPtr;
            }
            readOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
    if writeOffset != 0 as ::core::ffi::c_int {
        while writeOffset != 4 as ::core::ffi::c_int {
            *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
            writeOffset += 1;
        }
    }
    return new;
}

unsafe extern "C" fn addBufferToDescriptor(mut node: *mut Node, mut length: Coordinate) {
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut newLength: Coordinate = 0;
    let mut arrayLength: size_t = 0;
    let mut twinNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut index: Coordinate = 0;
    let mut old_descriptor: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    if node.is_null() {
        return;
    }
    twinNode = (*node).twinNode;
    descr = (*node).descriptor;
    if descr.is_null() {
        arrayLength = (length / 4 as Coordinate) as size_t;
        if length % 4 as Coordinate != 0 as Coordinate {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        (*node).length = length as IDnum;
        (*twinNode).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        (*twinNode).length = length as IDnum;
        return;
    }
    newLength = (*node).length as Coordinate + length;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    (*node).descriptor = reallocOrExit4(
        (*node).descriptor as *mut ::core::ffi::c_void,
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = (*node).length as Coordinate;
    while index < newLength {
        writeNucleotideInDescriptor(ADENINE as Nucleotide, (*node).descriptor, index);
        index += 1;
    }
    (*node).length = newLength as IDnum;
    old_descriptor = (*twinNode).descriptor;
    (*twinNode).descriptor = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while index < (*twinNode).length as Coordinate {
        writeNucleotideInDescriptor(
            getNucleotideInDescriptor(old_descriptor, index),
            (*twinNode).descriptor,
            index + length,
        );
        index += 1;
    }
    index = 0 as Coordinate;
    while index < length {
        writeNucleotideInDescriptor(THYMINE as Nucleotide, (*twinNode).descriptor, index);
        index += 1;
    }
    free(old_descriptor as *mut ::core::ffi::c_void);
    (*twinNode).length = newLength as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn appendDescriptors(mut destination: *mut Node, mut source: *mut Node) {
    let mut copy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinCopy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDescr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut newLength: Coordinate = 0;
    let mut destinationLength: Coordinate = 0;
    let mut sourceLength: Coordinate = 0;
    let mut arrayLength: size_t = 0;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDestination: *mut Node = ::core::ptr::null_mut::<Node>();
    if source.is_null() || destination.is_null() {
        return;
    }
    twinDestination = (*destination).twinNode;
    descr = (*destination).descriptor;
    twinDescr = (*twinDestination).descriptor;
    copy = (*source).descriptor;
    twinCopy = (*(*source).twinNode).descriptor;
    if getNodeLength(source) == 0 as Coordinate {
        return;
    }
    if getNodeLength(destination) == 0 as Coordinate {
        (*destination).descriptor = copy;
        (*twinDestination).descriptor = twinCopy;
        (*source).descriptor = ::core::ptr::null_mut::<Descriptor>();
        (*(*source).twinNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
        (*destination).length = (*source).length;
        (*(*destination).twinNode).length = (*source).length;
        (*source).length = 0 as ::core::ffi::c_int as IDnum;
        (*(*source).twinNode).length = 0 as ::core::ffi::c_int as IDnum;
        return;
    }
    destinationLength = (*destination).length as Coordinate;
    sourceLength = (*source).length as Coordinate;
    newLength = destinationLength + sourceLength;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = mergeDescriptors(descr, destinationLength, copy, sourceLength, arrayLength);
    free(descr as *mut ::core::ffi::c_void);
    (*destination).descriptor = new;
    (*destination).length = newLength as IDnum;
    new = mergeDescriptors(
        twinCopy,
        sourceLength,
        twinDescr,
        destinationLength,
        arrayLength,
    );
    free(twinDescr as *mut ::core::ffi::c_void);
    (*twinDestination).descriptor = new;
    (*twinDestination).length = newLength as IDnum;
}

unsafe extern "C" fn catDescriptors(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    index = 0 as Coordinate;
    while index < sourceLength {
        nucleotide = getNucleotideInDescriptor(copy, index);
        writeNucleotideInDescriptor(nucleotide, descr, index + destinationLength);
        index += 1;
    }
}

unsafe extern "C" fn reverseCatDescriptors(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut totalLength: Coordinate,
) {
    let mut shift: Coordinate = totalLength - destinationLength - sourceLength;
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    index = 0 as Coordinate;
    while index < sourceLength {
        nucleotide = getNucleotideInDescriptor(copy, index);
        writeNucleotideInDescriptor(nucleotide, descr, index + shift);
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn directlyAppendDescriptors(
    mut destination: *mut Node,
    mut source: *mut Node,
    mut totalLength: Coordinate,
) {
    let mut copy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinCopy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDescr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut destinationLength: Coordinate = 0;
    let mut sourceLength: Coordinate = 0;
    if source.is_null() || destination.is_null() {
        return;
    }
    descr = (*destination).descriptor;
    twinDescr = (*(*destination).twinNode).descriptor;
    copy = (*source).descriptor;
    twinCopy = (*(*source).twinNode).descriptor;
    if getNodeLength(source) == 0 as Coordinate {
        return;
    }
    destinationLength = (*destination).length as Coordinate;
    sourceLength = (*source).length as Coordinate;
    catDescriptors(descr, destinationLength, copy, sourceLength);
    reverseCatDescriptors(
        twinDescr,
        destinationLength,
        twinCopy,
        sourceLength,
        totalLength,
    );
    (*destination).length = ((*destination).length as IDnum + (*source).length as IDnum) as IDnum;
    (*(*destination).twinNode).length =
        ((*(*destination).twinNode).length as IDnum + (*source).length as IDnum) as IDnum;
}

unsafe extern "C" fn copyDownDescriptor(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut ::core::ffi::c_int,
    mut source: *mut Descriptor,
    mut length: Coordinate,
) {
    let mut readPtr: *mut Descriptor = source;
    let mut readCopy: Descriptor = *readPtr;
    let mut readOffset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut index: Coordinate = 0;
    index = 0 as Coordinate;
    while index < length {
        **writePtr = (**writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        **writePtr = (**writePtr as ::core::ffi::c_int
            + ((readCopy as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int)) as Descriptor;
        readCopy = (readCopy as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        *writeOffset += 1;
        if *writeOffset == 4 as ::core::ffi::c_int {
            *writePtr = (*writePtr).offset(1);
            *writeOffset = 0 as ::core::ffi::c_int;
        }
        readOffset += 1;
        if readOffset == 4 as ::core::ffi::c_int {
            readPtr = readPtr.offset(1);
            if index < length - 1 as Coordinate {
                readCopy = *readPtr;
            }
            readOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
}

unsafe extern "C" fn copyDownSequence(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut ::core::ffi::c_int,
    mut sequence: *mut TightString,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut WORDLENGTH: ::core::ffi::c_int,
) {
    let mut forward: boolean = (start < finish) as ::core::ffi::c_int as boolean;
    let mut sourceLength: Coordinate = finish - start;
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if forward == 0 {
        sourceLength = (sourceLength as ::core::ffi::c_long
            * -(1 as ::core::ffi::c_int) as ::core::ffi::c_long)
            as Coordinate;
    }
    index = 0 as Coordinate;
    while index < sourceLength {
        if forward != 0 {
            nucleotide = getNucleotide(
                start + WORDLENGTH as Coordinate - 1 as Coordinate + index,
                sequence,
            );
        } else {
            nucleotide = crate::src::globals::reverse_symbol(getNucleotide(
                start - index - 1 as Coordinate,
                sequence,
            ));
        }
        **writePtr = (**writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        **writePtr = (**writePtr as ::core::ffi::c_int
            + ((nucleotide as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
            as Descriptor;
        *writeOffset += 1;
        if *writeOffset == 4 as ::core::ffi::c_int {
            *writePtr = (*writePtr).offset(1);
            *writeOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
}

unsafe extern "C" fn appendSequenceToDescriptor(
    mut descr: *mut Descriptor,
    mut nodeLength: Coordinate,
    mut marker: PassageMarkerI,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
    mut arrayLength: size_t,
    mut downStream: boolean,
) -> *mut Descriptor {
    let mut writeOffset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut new: *mut Descriptor = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    let mut writePtr: *mut Descriptor = new;
    let mut sequence: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut sequenceID: IDnum = getPassageMarkerSequenceID(marker);
    let mut start: Coordinate = getPassageMarkerStart(marker);
    let mut finish: Coordinate = getPassageMarkerFinish(marker);
    if sequenceID > 0 as IDnum {
        sequence = getTightStringInArray(sequences, sequenceID - 1 as IDnum);
    } else {
        sequence = getTightStringInArray(sequences, -sequenceID - 1 as IDnum);
    }
    if downStream != 0 {
        copyDownDescriptor(&raw mut writePtr, &raw mut writeOffset, descr, nodeLength);
    }
    copyDownSequence(
        &raw mut writePtr,
        &raw mut writeOffset,
        sequence,
        start,
        finish,
        WORDLENGTH,
    );
    if downStream == 0 {
        copyDownDescriptor(&raw mut writePtr, &raw mut writeOffset, descr, nodeLength);
    }
    if writeOffset != 0 as ::core::ffi::c_int {
        while writeOffset != 4 as ::core::ffi::c_int {
            *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
            writeOffset += 1;
        }
    }
    return new;
}

#[no_mangle]
pub unsafe extern "C" fn appendSequence(
    mut node: *mut Node,
    mut reads: *mut TightString,
    mut guide: PassageMarkerI,
    mut graph: *mut Graph,
) {
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDescr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut newLength: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    let mut sourceLength: Coordinate = 0;
    let mut arrayLength: size_t = 0;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinNode: *mut Node = ::core::ptr::null_mut::<Node>();
    if node.is_null() {
        return;
    }
    twinNode = (*node).twinNode;
    descr = (*node).descriptor;
    twinDescr = (*twinNode).descriptor;
    nodeLength = (*node).length as Coordinate;
    sourceLength = getPassageMarkerLength(guide);
    if sourceLength == 0 as Coordinate {
        return;
    }
    newLength = nodeLength + sourceLength;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = appendSequenceToDescriptor(
        descr,
        nodeLength,
        guide,
        reads,
        getWordLength(graph),
        arrayLength,
        true_0 as boolean,
    );
    free(descr as *mut ::core::ffi::c_void);
    (*node).descriptor = new;
    (*node).length = newLength as IDnum;
    new = appendSequenceToDescriptor(
        twinDescr,
        nodeLength,
        getTwinMarker(guide),
        reads,
        getWordLength(graph),
        arrayLength,
        false_0 as boolean,
    );
    free(twinDescr as *mut ::core::ffi::c_void);
    (*twinNode).descriptor = new;
    (*twinNode).length = newLength as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn setMultiplicity(mut arc: *mut Arc, mut mult: IDnum) {
    (*arc).multiplicity = mult;
    (*(*arc).twinArc).multiplicity = mult;
}

#[no_mangle]
pub unsafe extern "C" fn renumberNodes(mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = 0;
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counter: IDnum = 0 as IDnum;
    let mut nodes: IDnum = (*graph).nodeCount;
    let mut newIndex: IDnum = 0;
    velvetLog(b"Renumbering nodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetLog(
        b"Initial node count %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*graph).nodeCount as ::core::ffi::c_long,
    );
    nodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while nodeIndex <= nodes {
        currentNode = getNodeInGraph(graph, nodeIndex);
        if currentNode.is_null() {
            counter += 1;
        } else if counter != 0 as IDnum {
            newIndex = nodeIndex - counter;
            (*currentNode).ID = newIndex;
            (*(*currentNode).twinNode).ID = -newIndex;
            let ref mut fresh43 = *(*graph).nodes.offset(newIndex as isize);
            *fresh43 = currentNode;
            if !(*graph).nodeReads.is_null() {
                let ref mut fresh44 = *(*graph).nodeReads.offset((newIndex + nodes) as isize);
                *fresh44 = *(*graph).nodeReads.offset((nodeIndex + nodes) as isize);
                *(*graph).nodeReadCounts.offset((newIndex + nodes) as isize) =
                    *(*graph).nodeReadCounts.offset((nodeIndex + nodes) as isize);
                let ref mut fresh45 = *(*graph).nodeReads.offset((nodeIndex + nodes) as isize);
                *fresh45 = ::core::ptr::null_mut::<ShortReadMarker>();
                *(*graph).nodeReadCounts.offset((nodeIndex + nodes) as isize) =
                    0 as ::core::ffi::c_int as IDnum;
                let ref mut fresh46 = *(*graph).nodeReads.offset((-newIndex + nodes) as isize);
                *fresh46 = *(*graph).nodeReads.offset((-nodeIndex + nodes) as isize);
                *(*graph).nodeReadCounts.offset((-newIndex + nodes) as isize) = *(*graph)
                    .nodeReadCounts
                    .offset((-nodeIndex + nodes) as isize);
                let ref mut fresh47 = *(*graph).nodeReads.offset((-nodeIndex + nodes) as isize);
                *fresh47 = ::core::ptr::null_mut::<ShortReadMarker>();
                *(*graph)
                    .nodeReadCounts
                    .offset((-nodeIndex + nodes) as isize) = 0 as ::core::ffi::c_int as IDnum;
            }
            if !(*graph).gapMarkers.is_null() {
                let ref mut fresh48 = *(*graph).gapMarkers.offset(newIndex as isize);
                *fresh48 = *(*graph).gapMarkers.offset(nodeIndex as isize);
                let ref mut fresh49 = *(*graph).gapMarkers.offset(nodeIndex as isize);
                *fresh49 = ::core::ptr::null_mut::<GapMarker>();
            }
        }
        nodeIndex += 1;
    }
    if !(*graph).nodeReads.is_null() && counter != 0 as IDnum {
        nodeIndex = counter;
        while nodeIndex <= 2 as IDnum * nodes - counter {
            let ref mut fresh50 = *(*graph).nodeReads.offset((nodeIndex - counter) as isize);
            *fresh50 = *(*graph).nodeReads.offset(nodeIndex as isize);
            *(*graph)
                .nodeReadCounts
                .offset((nodeIndex - counter) as isize) =
                *(*graph).nodeReadCounts.offset(nodeIndex as isize);
            nodeIndex += 1;
        }
    }
    (*graph).nodeCount = ((*graph).nodeCount as IDnum - counter as IDnum) as IDnum;
    (*graph).nodes = reallocOrExit4(
        (*graph).nodes as *mut ::core::ffi::c_void,
        ((*graph).nodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Node>() as size_t,
        b"Node *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Node;
    if !(*graph).nodeReads.is_null() {
        (*graph).nodeReads = reallocOrExit4(
            (*graph).nodeReads as *mut ::core::ffi::c_void,
            (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<*mut ShortReadMarker>() as size_t,
            b"ShortReadMarker *\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut ShortReadMarker;
        (*graph).nodeReadCounts = reallocOrExit4(
            (*graph).nodeReadCounts as *mut ::core::ffi::c_void,
            (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<IDnum>() as size_t,
            b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut IDnum;
    }
    if !(*graph).gapMarkers.is_null() {
        (*graph).gapMarkers = reallocOrExit4(
            (*graph).gapMarkers as *mut ::core::ffi::c_void,
            ((*graph).nodeCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<*mut GapMarker>() as size_t,
            b"GapMarker *\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut GapMarker;
    }
    velvetLog(
        b"Removed %li null nodes\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
}

#[no_mangle]
pub unsafe extern "C" fn splitNodeDescriptor(
    mut source: *mut Node,
    mut target: *mut Node,
    mut offset: Coordinate,
) {
    let mut originalLength: Coordinate = (*source).length as Coordinate;
    let mut backLength: Coordinate = originalLength - offset;
    let mut index: Coordinate = 0;
    let mut descriptor: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut arrayLength: size_t = 0;
    let mut nucleotide: Nucleotide = 0;
    (*source).length = offset as IDnum;
    (*(*source).twinNode).length = offset as IDnum;
    if !target.is_null() {
        (*target).length = backLength as IDnum;
        (*(*target).twinNode).length = backLength as IDnum;
        free((*target).descriptor as *mut ::core::ffi::c_void);
        free((*(*target).twinNode).descriptor as *mut ::core::ffi::c_void);
        (*target).descriptor = ::core::ptr::null_mut::<Descriptor>();
        (*(*target).twinNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    }
    if backLength == 0 as Coordinate {
        return;
    }
    descriptor = (*source).descriptor;
    arrayLength = (backLength / 4 as Coordinate) as size_t;
    if backLength % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    if !target.is_null() {
        new = mallocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        (*target).descriptor = new;
        index = 0 as Coordinate;
        while index < backLength {
            nucleotide = getNucleotideInDescriptor(descriptor, index);
            writeNucleotideInDescriptor(nucleotide, new, index);
            index += 1;
        }
    }
    index = backLength;
    while index < originalLength {
        nucleotide = getNucleotideInDescriptor(descriptor, index);
        writeNucleotideInDescriptor(nucleotide, descriptor, index - backLength);
        index += 1;
    }
    if target.is_null() {
        return;
    }
    descriptor = (*(*source).twinNode).descriptor;
    new = mallocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    (*(*target).twinNode).descriptor = new;
    index = offset;
    while index < originalLength {
        nucleotide = getNucleotideInDescriptor(descriptor, index);
        writeNucleotideInDescriptor(nucleotide, new, index - offset);
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn reduceNode(mut node: *mut Node) {
    free((*node).descriptor as *mut ::core::ffi::c_void);
    (*node).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*node).length = 0 as ::core::ffi::c_int as IDnum;
    free((*(*node).twinNode).descriptor as *mut ::core::ffi::c_void);
    (*(*node).twinNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*(*node).twinNode).length = 0 as ::core::ffi::c_int as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn emptyGraph(
    mut sequenceCount_0: IDnum,
    mut wordLength: ::core::ffi::c_int,
) -> *mut Graph {
    let mut newGraph: *mut Graph = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<Graph>() as size_t,
        b"Graph\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Graph;
    (*newGraph).sequenceCount = sequenceCount_0;
    (*newGraph).arcLookupTable = ::core::ptr::null_mut::<*mut Arc>();
    (*newGraph).nodeReads = ::core::ptr::null_mut::<*mut ShortReadMarker>();
    (*newGraph).nodeReadCounts = ::core::ptr::null_mut::<IDnum>();
    (*newGraph).wordLength = wordLength;
    (*newGraph).gapMarkers = ::core::ptr::null_mut::<*mut GapMarker>();
    return newGraph;
}

unsafe extern "C" fn newPositiveDescriptor(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> *mut Descriptor {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    let mut tString: *mut TightString = getTightStringInArray(sequences, sequenceID - 1 as IDnum);
    let mut length: Coordinate = finish - start;
    let mut res: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut arrayLength: size_t = (length / 4 as Coordinate) as size_t;
    if length % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    res = mallocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while index < length {
        nucleotide = getNucleotide(
            start + index + WORDLENGTH as Coordinate - 1 as Coordinate,
            tString,
        );
        writeNucleotideInDescriptor(nucleotide, res, index);
        index += 1;
    }
    return res;
}

unsafe extern "C" fn newNegativeDescriptor(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> *mut Descriptor {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    let mut tString: *mut TightString = getTightStringInArray(sequences, -sequenceID - 1 as IDnum);
    let mut length: Coordinate = start - finish;
    let mut res: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut arrayLength: size_t = (length / 4 as Coordinate) as size_t;
    if length % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    res = mallocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while index < length {
        nucleotide = getNucleotide(start - index, tString);
        writeNucleotideInDescriptor(crate::src::globals::reverse_symbol(nucleotide), res, index);
        index += 1;
    }
    return res;
}

unsafe extern "C" fn newDescriptor(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> *mut Descriptor {
    if sequenceID > 0 as IDnum {
        return newPositiveDescriptor(sequenceID, start, finish, sequences, WORDLENGTH);
    } else {
        return newNegativeDescriptor(sequenceID, start, finish, sequences, WORDLENGTH);
    };
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn newNode(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut offset: Coordinate,
    mut ID: IDnum,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = ID;
    (*newnd).descriptor = newDescriptor(
        sequenceID,
        start + offset,
        finish + offset,
        sequences,
        WORDLENGTH,
    );
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).status = false_0 as boolean;
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        (*newnd).virtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        (*newnd).originalVirtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        cat += 1;
    }
    (*antiNode).ID = -ID;
    (*antiNode).descriptor = newDescriptor(
        -sequenceID,
        finish + offset - 1 as Coordinate,
        start + offset - 1 as Coordinate,
        sequences,
        WORDLENGTH,
    );
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).status = false_0 as boolean;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        (*antiNode).virtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        (*antiNode).originalVirtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        cat += 1;
    }
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    if sequenceID > 0 as IDnum {
        (*newnd).length = (finish - start) as IDnum;
        (*antiNode).length = (finish - start) as IDnum;
    } else {
        (*newnd).length = (start - finish) as IDnum;
        (*antiNode).length = (start - finish) as IDnum;
    }
    return newnd;
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn newNode(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut offset: Coordinate,
    mut ID: IDnum,
    mut sequences: *mut TightString,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = ID;
    (*newnd).descriptor = newDescriptor(
        sequenceID,
        start + offset,
        finish + offset,
        sequences,
        WORDLENGTH,
    );
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).status = false_0 as boolean;
    (*newnd).virtualCoverage = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).ID = -ID;
    (*antiNode).descriptor = newDescriptor(
        -sequenceID,
        finish + offset - 1 as Coordinate,
        start + offset - 1 as Coordinate,
        sequences,
        WORDLENGTH,
    );
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).status = false_0 as boolean;
    (*antiNode).virtualCoverage = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    if sequenceID > 0 as IDnum {
        (*newnd).length = (finish - start) as IDnum;
        (*antiNode).length = (finish - start) as IDnum;
    } else {
        (*newnd).length = (start - finish) as IDnum;
        (*antiNode).length = (start - finish) as IDnum;
    }
    return newnd;
}

#[no_mangle]
pub unsafe extern "C" fn allocateNodeSpace(mut graph: *mut Graph, mut nodeCount_0: IDnum) {
    (*graph).nodes = callocOrExit3(
        (nodeCount_0 + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Node>() as size_t,
        b"Node *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Node;
    (*graph).nodeCount = nodeCount_0;
}

#[no_mangle]
pub unsafe extern "C" fn getUniqueness(mut node: *mut Node) -> boolean {
    return (*node).uniqueness;
}

#[no_mangle]
pub unsafe extern "C" fn setUniqueness(mut node: *mut Node, mut value: boolean) {
    (*node).uniqueness = value;
    (*(*node).twinNode).uniqueness = value;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn emptyNode() -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).length = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).uniqueness = false_0 as boolean;
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        (*newnd).virtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        (*newnd).originalVirtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        cat += 1;
    }
    (*antiNode).ID = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).length = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).uniqueness = false_0 as boolean;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        (*antiNode).virtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        (*antiNode).originalVirtualCoverage[cat as usize] = 0 as ::core::ffi::c_int as IDnum;
        cat += 1;
    }
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    return newnd;
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn emptyNode() -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).length = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).uniqueness = false_0 as boolean;
    (*newnd).virtualCoverage = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).ID = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).length = 0 as ::core::ffi::c_int as IDnum;
    (*antiNode).uniqueness = false_0 as boolean;
    (*antiNode).virtualCoverage = 0 as ::core::ffi::c_int as IDnum;
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    return newnd;
}

#[no_mangle]
pub unsafe extern "C" fn addEmptyNodeToGraph(mut graph: *mut Graph, mut ID: IDnum) -> *mut Node {
    let mut newnd: *mut Node = emptyNode();
    (*newnd).ID = ID;
    (*(*newnd).twinNode).ID = -ID;
    let ref mut fresh42 = *(*graph).nodes.offset(ID as isize);
    *fresh42 = newnd;
    return newnd;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn setVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).virtualCoverage[category as usize] = coverage as IDnum;
    (*(*node).twinNode).virtualCoverage[category as usize] =
        (*node).virtualCoverage[category as usize];
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn setVirtualCoverage(mut node: *mut Node, mut coverage: Coordinate) {
    (*node).virtualCoverage = coverage as IDnum;
    (*(*node).twinNode).virtualCoverage = coverage as IDnum;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn incrementVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).virtualCoverage[category as usize] =
        ((*node).virtualCoverage[category as usize] as ::core::ffi::c_long
            + coverage as ::core::ffi::c_long) as IDnum;
    (*(*node).twinNode).virtualCoverage[category as usize] =
        (*node).virtualCoverage[category as usize];
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn incrementVirtualCoverage(mut node: *mut Node, mut coverage: Coordinate) {
    (*node).virtualCoverage =
        ((*node).virtualCoverage as ::core::ffi::c_long + coverage as ::core::ffi::c_long) as IDnum;
    (*(*node).twinNode).virtualCoverage = ((*(*node).twinNode).virtualCoverage
        as ::core::ffi::c_long
        + coverage as ::core::ffi::c_long) as IDnum;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn getVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
) -> Coordinate {
    return (*node).virtualCoverage[category as usize] as Coordinate;
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn getVirtualCoverage(mut node: *mut Node) -> Coordinate {
    return (*node).virtualCoverage as Coordinate;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn getTotalCoverage(mut node: *mut Node) -> Coordinate {
    let mut cat: Category = 0;
    let mut coverage: Coordinate = 0 as Coordinate;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        coverage = (coverage as ::core::ffi::c_long
            + (*node).virtualCoverage[cat as usize] as ::core::ffi::c_long)
            as Coordinate;
        cat += 1;
    }
    return coverage;
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn getTotalCoverage(mut node: *mut Node) -> Coordinate {
    return (*node).virtualCoverage as Coordinate;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn setOriginalVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).originalVirtualCoverage[category as usize] = coverage as IDnum;
    (*(*node).twinNode).originalVirtualCoverage[category as usize] =
        (*node).originalVirtualCoverage[category as usize];
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn incrementOriginalVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).originalVirtualCoverage[category as usize] =
        ((*node).originalVirtualCoverage[category as usize] as ::core::ffi::c_long
            + coverage as ::core::ffi::c_long) as IDnum;
    (*(*node).twinNode).originalVirtualCoverage[category as usize] =
        (*node).originalVirtualCoverage[category as usize];
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn getOriginalVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
) -> Coordinate {
    return (*node).originalVirtualCoverage[category as usize] as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn hasSingleArc(mut node: *mut Node) -> boolean {
    return ((*node).arcCount == 1 as IDnum) as ::core::ffi::c_int as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn activateArcLookupTable(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nodes: IDnum = (*graph).nodeCount;
    let mut twinOriginID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut hash: IDnum = 0;
    let mut table: *mut *mut Arc = ::core::ptr::null_mut::<*mut Arc>();
    velvetLog(b"Activating arc lookup table\n\0" as *const u8 as *const ::core::ffi::c_char);
    (*graph).arcLookupTable = callocOrExit3(
        (6 as IDnum * nodes + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut Arc>() as size_t,
        b"Arc *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Arc;
    table = (*graph).arcLookupTable;
    index = -nodes;
    while index <= nodes {
        if !(index == 0 as IDnum) {
            node = getNodeInGraph(graph, index);
            if !node.is_null() {
                arc = getArc(node);
                while !arc.is_null() {
                    twinOriginID = (*(*(*arc).twinArc).destination).ID;
                    destinationID = (*(*arc).destination).ID;
                    hash = 3 as IDnum * nodes - 2 as IDnum * twinOriginID + destinationID;
                    (*arc).nextInLookupTable = *table.offset(hash as isize);
                    let ref mut fresh41 = *table.offset(hash as isize);
                    *fresh41 = arc;
                    arc = getNextArc(arc);
                }
            }
        }
        index += 1;
    }
    velvetLog(b"Done activating arc lookup table\n\0" as *const u8 as *const ::core::ffi::c_char);
}

#[no_mangle]
pub unsafe extern "C" fn deactivateArcLookupTable(mut graph: *mut Graph) {
    free((*graph).arcLookupTable as *mut ::core::ffi::c_void);
    (*graph).arcLookupTable = ::core::ptr::null_mut::<*mut Arc>();
}

#[cfg(not(feature = "single-coverage"))]
unsafe extern "C" fn exportNode(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut withSequence: *mut ::core::ffi::c_void,
) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if node.is_null() {
        return;
    }
    velvetFprintf(
        outfile,
        b"NODE\t%ld\t%lld\0" as *const u8 as *const ::core::ffi::c_char,
        (*node).ID as ::core::ffi::c_long,
        (*node).length as ::core::ffi::c_longlong,
    );
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        velvetFprintf(
            outfile,
            b"\t%lld\t%lld\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).virtualCoverage[cat as usize] as ::core::ffi::c_longlong,
            (*node).originalVirtualCoverage[cat as usize] as ::core::ffi::c_longlong,
        );
        cat += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    if withSequence.is_null() {
        return;
    }
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, index);
        match nucleotide as ::core::ffi::c_int {
            ADENINE => {
                velvetFprintf(outfile, b"A\0" as *const u8 as *const ::core::ffi::c_char);
            }
            CYTOSINE => {
                velvetFprintf(outfile, b"C\0" as *const u8 as *const ::core::ffi::c_char);
            }
            GUANINE => {
                velvetFprintf(outfile, b"G\0" as *const u8 as *const ::core::ffi::c_char);
            }
            THYMINE => {
                velvetFprintf(outfile, b"T\0" as *const u8 as *const ::core::ffi::c_char);
            }
            _ => {}
        }
        index += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*(*node).twinNode).descriptor, index);
        match nucleotide as ::core::ffi::c_int {
            ADENINE => {
                velvetFprintf(outfile, b"A\0" as *const u8 as *const ::core::ffi::c_char);
            }
            CYTOSINE => {
                velvetFprintf(outfile, b"C\0" as *const u8 as *const ::core::ffi::c_char);
            }
            GUANINE => {
                velvetFprintf(outfile, b"G\0" as *const u8 as *const ::core::ffi::c_char);
            }
            THYMINE => {
                velvetFprintf(outfile, b"T\0" as *const u8 as *const ::core::ffi::c_char);
            }
            _ => {}
        }
        index += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}

#[cfg(feature = "single-coverage")]
unsafe extern "C" fn exportNode(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut withSequence: *mut ::core::ffi::c_void,
) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if node.is_null() {
        return;
    }
    velvetFprintf(
        outfile,
        b"NODE\t%ld\t%lld\0" as *const u8 as *const ::core::ffi::c_char,
        (*node).ID as ::core::ffi::c_long,
        (*node).length as ::core::ffi::c_longlong,
    );
    velvetFprintf(
        outfile,
        b"\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*node).virtualCoverage as ::core::ffi::c_longlong,
    );
    if withSequence.is_null() {
        return;
    }
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, index);
        match nucleotide as ::core::ffi::c_int {
            ADENINE => {
                velvetFprintf(outfile, b"A\0" as *const u8 as *const ::core::ffi::c_char);
            }
            CYTOSINE => {
                velvetFprintf(outfile, b"C\0" as *const u8 as *const ::core::ffi::c_char);
            }
            GUANINE => {
                velvetFprintf(outfile, b"G\0" as *const u8 as *const ::core::ffi::c_char);
            }
            THYMINE => {
                velvetFprintf(outfile, b"T\0" as *const u8 as *const ::core::ffi::c_char);
            }
            _ => {}
        }
        index += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*(*node).twinNode).descriptor, index);
        match nucleotide as ::core::ffi::c_int {
            ADENINE => {
                velvetFprintf(outfile, b"A\0" as *const u8 as *const ::core::ffi::c_char);
            }
            CYTOSINE => {
                velvetFprintf(outfile, b"C\0" as *const u8 as *const ::core::ffi::c_char);
            }
            GUANINE => {
                velvetFprintf(outfile, b"G\0" as *const u8 as *const ::core::ffi::c_char);
            }
            THYMINE => {
                velvetFprintf(outfile, b"T\0" as *const u8 as *const ::core::ffi::c_char);
            }
            _ => {}
        }
        index += 1;
    }
    velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn exportArc(mut outfile: *mut FILE, mut arc: *mut Arc) {
    let mut originID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut absOriginID: IDnum = 0;
    let mut absDestinationID: IDnum = 0;
    if arc.is_null() {
        return;
    }
    originID = -(*(*(*arc).twinArc).destination).ID;
    absOriginID = originID;
    destinationID = (*(*arc).destination).ID;
    absDestinationID = destinationID;
    if absOriginID < 0 as IDnum {
        absOriginID = -absOriginID;
    }
    if absDestinationID < 0 as IDnum {
        absDestinationID = -absDestinationID;
    }
    if absDestinationID < absOriginID {
        return;
    }
    if originID == destinationID && originID < 0 as IDnum {
        return;
    }
    velvetFprintf(
        outfile,
        b"ARC\t%li\t%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        originID as ::core::ffi::c_long,
        destinationID as ::core::ffi::c_long,
        (*arc).multiplicity as ::core::ffi::c_long,
    );
}

unsafe extern "C" fn mergeArcLists(mut left: *mut Arc, mut right: *mut Arc) -> *mut Arc {
    let mut mergedList: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut tail: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if (*(*left).destination).ID <= (*(*right).destination).ID {
        mergedList = left;
        tail = left;
        left = (*left).next;
    } else {
        mergedList = right;
        tail = right;
        right = (*right).next;
    }
    while !left.is_null() && !right.is_null() {
        if (*(*left).destination).ID <= (*(*right).destination).ID {
            (*tail).next = left;
            (*left).previous = tail;
            left = (*left).next;
        } else {
            (*tail).next = right;
            (*right).previous = tail;
            right = (*right).next;
        }
        tail = (*tail).next;
    }
    if !left.is_null() {
        (*tail).next = left;
        (*left).previous = tail;
    }
    if !right.is_null() {
        (*tail).next = right;
        (*right).previous = tail;
    }
    return mergedList;
}

unsafe extern "C" fn arcMergeSort(mut arcPtr: *mut *mut Arc, mut count: IDnum) {
    let mut half: IDnum = count / 2 as IDnum;
    let mut left: *mut Arc = *arcPtr;
    let mut ptr: *mut Arc = left;
    let mut right: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut index: IDnum = 0;
    if count == 0 as IDnum || count == 1 as IDnum {
        return;
    }
    if count == 2 as IDnum {
        if (*(**arcPtr).destination).ID > (*(*(**arcPtr).next).destination).ID {
            (*(**arcPtr).next).next = *arcPtr;
            (**arcPtr).previous = (**arcPtr).next;
            *arcPtr = (**arcPtr).next;
            (*(**arcPtr).next).next = ::core::ptr::null_mut::<Arc>();
            (**arcPtr).previous = ::core::ptr::null_mut::<Arc>();
        }
        return;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < half - 1 as IDnum {
        ptr = (*ptr).next;
        if ptr.is_null() {
            return;
        }
        index += 1;
    }
    right = (*ptr).next;
    (*ptr).next = ::core::ptr::null_mut::<Arc>();
    (*right).previous = ::core::ptr::null_mut::<Arc>();
    arcMergeSort(&raw mut left, half);
    arcMergeSort(&raw mut right, count - half);
    *arcPtr = mergeArcLists(left, right);
}

unsafe extern "C" fn sortNodeArcs(mut node: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut count: IDnum = 0 as IDnum;
    arc = getArc(node);
    while !arc.is_null() {
        count += 1;
        arc = getNextArc(arc);
    }
    if count == 0 as IDnum {
        return;
    }
    arc = getArc(node);
    arcMergeSort(&raw mut arc, count);
    (*node).arc = arc;
}

unsafe extern "C" fn mergeGapMarkerLists(
    mut left: *mut GapMarker,
    mut right: *mut GapMarker,
) -> *mut GapMarker {
    let mut mergedList: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut tail: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    if (*left).position <= (*right).position {
        mergedList = left;
        tail = left;
        left = (*left).next;
    } else {
        mergedList = right;
        tail = right;
        right = (*right).next;
    }
    while !left.is_null() && !right.is_null() {
        if (*left).position <= (*right).position {
            (*tail).next = left;
            left = (*left).next;
        } else {
            (*tail).next = right;
            right = (*right).next;
        }
        tail = (*tail).next;
    }
    if !left.is_null() {
        (*tail).next = left;
    }
    if !right.is_null() {
        (*tail).next = right;
    }
    return mergedList;
}

unsafe extern "C" fn gapMergeSort(mut gapPtr: *mut *mut GapMarker, mut count: IDnum) {
    let mut half: IDnum = count / 2 as IDnum;
    let mut left: *mut GapMarker = *gapPtr;
    let mut ptr: *mut GapMarker = left;
    let mut right: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut index: IDnum = 0;
    if count == 0 as IDnum || count == 1 as IDnum {
        return;
    }
    if count == 2 as IDnum {
        if (**gapPtr).position > (*(**gapPtr).next).position {
            (*(**gapPtr).next).next = *gapPtr;
            *gapPtr = (**gapPtr).next;
            (*(**gapPtr).next).next = ::core::ptr::null_mut::<GapMarker>();
        }
        return;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < half - 1 as IDnum {
        ptr = (*ptr).next;
        if ptr.is_null() {
            return;
        }
        index += 1;
    }
    right = (*ptr).next;
    (*ptr).next = ::core::ptr::null_mut::<GapMarker>();
    gapMergeSort(&raw mut left, half);
    gapMergeSort(&raw mut right, count - half);
    *gapPtr = mergeGapMarkerLists(left, right);
}

unsafe extern "C" fn sortNodeGapMarkers(mut node: *mut Node, mut graph: *mut Graph) {
    let mut gap: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut count: IDnum = 0 as IDnum;
    let mut ID: IDnum = getNodeID(node);
    if ID < 0 as IDnum {
        ID = -ID;
    }
    gap = *(*graph).gapMarkers.offset(ID as isize);
    while !gap.is_null() {
        count += 1;
        gap = (*gap).next;
    }
    if count == 0 as IDnum {
        return;
    }
    gap = *(*graph).gapMarkers.offset(ID as isize);
    gapMergeSort(&raw mut gap, count);
    let ref mut fresh62 = *(*graph).gapMarkers.offset(ID as isize);
    *fresh62 = gap;
}

#[no_mangle]
pub unsafe extern "C" fn sortGapMarkers(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if (*graph).gapMarkers.is_null() {
        return;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            sortNodeGapMarkers(node, graph);
        }
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn exportGraph(
    mut filename: *mut ::core::ffi::c_char,
    mut graph: *mut Graph,
    mut sequences: *mut TightString,
) {
    let mut index: IDnum = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut marker: PassageMarkerI = 0;
    let mut reads: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut readCount: IDnum = 0;
    let mut readIndex: IDnum = 0;
    if graph.is_null() {
        return;
    }
    outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if outfile.is_null() {
        velvetLog(b"Couldn't open file, sorry\n\0" as *const u8 as *const ::core::ffi::c_char);
        return;
    } else {
        velvetLog(
            b"Writing into graph file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    velvetFprintf(
        outfile,
        b"%li\t%li\t%i\t%i\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*graph).nodeCount as ::core::ffi::c_long,
        (*graph).sequenceCount as ::core::ffi::c_long,
        (*graph).wordLength,
        (*graph).double_stranded as ::core::ffi::c_int,
    );
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        exportNode(outfile, node, sequences as *mut ::core::ffi::c_void);
        index += 1;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            sortNodeArcs(node);
            sortNodeArcs(getTwinNode(node));
            arc = (*node).arc;
            while !arc.is_null() {
                exportArc(outfile, arc);
                arc = (*arc).next;
            }
            arc = (*(*node).twinNode).arc;
            while !arc.is_null() {
                exportArc(outfile, arc);
                arc = (*arc).next;
            }
        }
        index += 1;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            marker = (*node).marker;
            while marker != NULL_IDX as PassageMarkerI {
                exportMarker(outfile, marker, sequences, (*graph).wordLength);
                marker = getNextInNode(marker);
            }
        }
        index += 1;
    }
    if readStartsAreActivated(graph) != 0 {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index <= (*graph).nodeCount * 2 as IDnum {
            readCount = *(*graph).nodeReadCounts.offset(index as isize);
            if !(readCount == 0 as IDnum) {
                velvetFprintf(
                    outfile,
                    b"NR\t%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (index - (*graph).nodeCount) as ::core::ffi::c_long,
                    readCount as ::core::ffi::c_long,
                );
                reads = *(*graph).nodeReads.offset(index as isize);
                readIndex = 0 as ::core::ffi::c_int as IDnum;
                while readIndex < readCount {
                    velvetFprintf(
                        outfile,
                        b"%ld\t%lld\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*reads.offset(readIndex as isize)).readID as ::core::ffi::c_long,
                        (*reads.offset(readIndex as isize)).position as ::core::ffi::c_longlong,
                        (*reads.offset(readIndex as isize)).offset as ::core::ffi::c_int,
                    );
                    readIndex += 1;
                }
            }
            index += 1;
        }
    }
    fclose(outfile);
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn importGraph(mut filename: *mut ::core::ffi::c_char) -> *mut Graph {
    let mut file: *mut FILE = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut coverage: Coordinate = 0;
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut originID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut multiplicity: IDnum = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut marker: PassageMarkerI = 0;
    let mut nodeID: IDnum = 0;
    let mut seqID: IDnum = 0;
    let mut index: Coordinate = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut startOffset: Coordinate = 0;
    let mut finishOffset: Coordinate = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut arrayLength: size_t = 0;
    let mut readCount: IDnum = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut wordLength: ::core::ffi::c_int = 0;
    let mut sCount: ::core::ffi::c_int = 0;
    let mut length: ShortLength = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut long_var3: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut longlong_var2: ::core::ffi::c_longlong = 0;
    let mut longlong_var3: ::core::ffi::c_longlong = 0;
    let mut longlong_var4: ::core::ffi::c_longlong = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut c: ::core::ffi::c_char = 0;
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    velvetLog(
        b"Reading graph file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    sscanf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = short_var as boolean;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog(
        b"Graph has %ld nodes and %ld sequences\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeCounter as ::core::ffi::c_long,
        sequenceCount_0 as ::core::ffi::c_long,
    );
    if nodeCounter == 0 as IDnum {
        return graph;
    }
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    while finished == 0
        && strncmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"NODE\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        strtok(
            &raw mut line as *mut ::core::ffi::c_char,
            b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
        );
        nodeID = long_var as IDnum;
        node = addEmptyNodeToGraph(graph, nodeID);
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        (*node).length = longlong_var as Coordinate as IDnum;
        let mut cat: Category = 0;
        let mut originalCoverage: Coordinate = 0;
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            sscanf(
                strtok(
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
                ),
                b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            coverage = longlong_var as Coordinate;
            setVirtualCoverage(node, cat, coverage);
            sscanf(
                strtok(
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
                ),
                b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            originalCoverage = longlong_var as Coordinate;
            setOriginalVirtualCoverage(node, cat, originalCoverage);
            cat += 1;
        }
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = fgetc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32 && c as ::core::ffi::c_int != EOF) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                let fresh51 = index;
                index = index + 1;
                writeNucleotideInDescriptor(ADENINE as Nucleotide, (*node).descriptor, fresh51);
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                let fresh52 = index;
                index = index + 1;
                writeNucleotideInDescriptor(CYTOSINE as Nucleotide, (*node).descriptor, fresh52);
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                let fresh53 = index;
                index = index + 1;
                writeNucleotideInDescriptor(GUANINE as Nucleotide, (*node).descriptor, fresh53);
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                let fresh54 = index;
                index = index + 1;
                writeNucleotideInDescriptor(THYMINE as Nucleotide, (*node).descriptor, fresh54);
            }
        }
        twin = (*node).twinNode;
        (*twin).length = (*node).length;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = fgetc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32 && c as ::core::ffi::c_int != EOF) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                let fresh55 = index;
                index = index + 1;
                writeNucleotideInDescriptor(ADENINE as Nucleotide, (*twin).descriptor, fresh55);
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                let fresh56 = index;
                index = index + 1;
                writeNucleotideInDescriptor(CYTOSINE as Nucleotide, (*twin).descriptor, fresh56);
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                let fresh57 = index;
                index = index + 1;
                writeNucleotideInDescriptor(GUANINE as Nucleotide, (*twin).descriptor, fresh57);
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                let fresh58 = index;
                index = index + 1;
                writeNucleotideInDescriptor(THYMINE as Nucleotide, (*twin).descriptor, fresh58);
            }
        }
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    while finished == 0
        && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'A' as i32
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"ARC\t%ld\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        originID = long_var as IDnum;
        destinationID = long_var2 as IDnum;
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeInGraph(graph, originID),
            getNodeInGraph(graph, destinationID),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    while finished == 0
        && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'N' as i32
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"SEQ\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
        );
        seqID = long_var as IDnum;
        marker = NULL_IDX as PassageMarkerI;
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        while finished == 0
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'N' as i32
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'S' as i32
        {
            sCount = sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%ld\t%lld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
                &raw mut longlong_var4,
            );
            nodeID = long_var as IDnum;
            startOffset = longlong_var as Coordinate;
            start = longlong_var2 as Coordinate;
            finish = longlong_var3 as Coordinate;
            finishOffset = longlong_var4 as Coordinate;
            if sCount != 5 as ::core::ffi::c_int {
                velvetLog(
                    b"ERROR: reading in graph - only %d items read for line '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    sCount,
                    &raw mut line as *mut ::core::ffi::c_char,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            newMarker = newPassageMarker(seqID, start, finish, startOffset, finishOffset);
            transposePassageMarker(newMarker, getNodeInGraph(graph, nodeID));
            connectPassageMarkers(marker, newMarker, graph);
            marker = newMarker;
            if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
    }
    while finished == 0 {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"NR\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
            &raw mut long_var2,
        );
        nodeID = long_var as IDnum;
        readCount = long_var2 as IDnum;
        if readStartsAreActivated(graph) == 0 {
            activateReadStarts(graph);
        }
        *(*graph)
            .nodeReadCounts
            .offset((nodeID + (*graph).nodeCount) as isize) = readCount;
        array = mallocOrExit3(
            readCount as size_t,
            ::core::mem::size_of::<ShortReadMarker>() as size_t,
            b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ShortReadMarker;
        let ref mut fresh59 = *(*graph)
            .nodeReads
            .offset((nodeID + (*graph).nodeCount) as isize);
        *fresh59 = array;
        readCount = 0 as ::core::ffi::c_int as IDnum;
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        while finished == 0
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'N' as i32
        {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%ld\t%lld\t%hd\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut short_var,
            );
            seqID = long_var as IDnum;
            startOffset = longlong_var as Coordinate;
            length = short_var as ShortLength;
            (*array.offset(readCount as isize)).readID = seqID;
            (*array.offset(readCount as isize)).position = startOffset as IDnum;
            (*array.offset(readCount as isize)).offset = length;
            readCount += 1;
            if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
    }
    fclose(file);
    return graph;
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn importGraph(mut filename: *mut ::core::ffi::c_char) -> *mut Graph {
    let mut file: *mut FILE = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut coverage: Coordinate = 0;
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut originID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut multiplicity: IDnum = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut marker: PassageMarkerI = 0;
    let mut nodeID: IDnum = 0;
    let mut seqID: IDnum = 0;
    let mut index: Coordinate = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut startOffset: Coordinate = 0;
    let mut finishOffset: Coordinate = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut arrayLength: size_t = 0;
    let mut readCount: IDnum = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut wordLength: ::core::ffi::c_int = 0;
    let mut sCount: ::core::ffi::c_int = 0;
    let mut length: ShortLength = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut long_var3: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut longlong_var2: ::core::ffi::c_longlong = 0;
    let mut longlong_var3: ::core::ffi::c_longlong = 0;
    let mut longlong_var4: ::core::ffi::c_longlong = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut c: ::core::ffi::c_char = 0;
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    velvetLog(
        b"Reading graph file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    sscanf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = short_var as boolean;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog(
        b"Graph has %ld nodes and %ld sequences\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeCounter as ::core::ffi::c_long,
        sequenceCount_0 as ::core::ffi::c_long,
    );
    if nodeCounter == 0 as IDnum {
        return graph;
    }
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    while finished == 0
        && strncmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"NODE\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        strtok(
            &raw mut line as *mut ::core::ffi::c_char,
            b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
        );
        nodeID = long_var as IDnum;
        node = addEmptyNodeToGraph(graph, nodeID);
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        (*node).length = longlong_var as Coordinate as IDnum;
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        coverage = longlong_var as Coordinate;
        setVirtualCoverage(node, coverage);
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = fgetc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32 && c as ::core::ffi::c_int != EOF) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                let fresh51 = index;
                index = index + 1;
                writeNucleotideInDescriptor(ADENINE as Nucleotide, (*node).descriptor, fresh51);
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                let fresh52 = index;
                index = index + 1;
                writeNucleotideInDescriptor(CYTOSINE as Nucleotide, (*node).descriptor, fresh52);
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                let fresh53 = index;
                index = index + 1;
                writeNucleotideInDescriptor(GUANINE as Nucleotide, (*node).descriptor, fresh53);
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                let fresh54 = index;
                index = index + 1;
                writeNucleotideInDescriptor(THYMINE as Nucleotide, (*node).descriptor, fresh54);
            }
        }
        twin = (*node).twinNode;
        (*twin).length = (*node).length;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = fgetc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32 && c as ::core::ffi::c_int != EOF) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                let fresh55 = index;
                index = index + 1;
                writeNucleotideInDescriptor(ADENINE as Nucleotide, (*twin).descriptor, fresh55);
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                let fresh56 = index;
                index = index + 1;
                writeNucleotideInDescriptor(CYTOSINE as Nucleotide, (*twin).descriptor, fresh56);
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                let fresh57 = index;
                index = index + 1;
                writeNucleotideInDescriptor(GUANINE as Nucleotide, (*twin).descriptor, fresh57);
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                let fresh58 = index;
                index = index + 1;
                writeNucleotideInDescriptor(THYMINE as Nucleotide, (*twin).descriptor, fresh58);
            }
        }
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    while finished == 0
        && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'A' as i32
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"ARC\t%ld\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        originID = long_var as IDnum;
        destinationID = long_var2 as IDnum;
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeInGraph(graph, originID),
            getNodeInGraph(graph, destinationID),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    while finished == 0
        && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'N' as i32
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"SEQ\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
        );
        seqID = long_var as IDnum;
        marker = NULL_IDX as PassageMarkerI;
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        while finished == 0
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'N' as i32
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'S' as i32
        {
            sCount = sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%ld\t%lld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
                &raw mut longlong_var4,
            );
            nodeID = long_var as IDnum;
            startOffset = longlong_var as Coordinate;
            start = longlong_var2 as Coordinate;
            finish = longlong_var3 as Coordinate;
            finishOffset = longlong_var4 as Coordinate;
            if sCount != 5 as ::core::ffi::c_int {
                velvetLog(
                    b"ERROR: reading in graph - only %d items read for line '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    sCount,
                    &raw mut line as *mut ::core::ffi::c_char,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            newMarker = newPassageMarker(seqID, start, finish, startOffset, finishOffset);
            transposePassageMarker(newMarker, getNodeInGraph(graph, nodeID));
            connectPassageMarkers(marker, newMarker, graph);
            marker = newMarker;
            if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
    }
    while finished == 0 {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"NR\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
            &raw mut long_var2,
        );
        nodeID = long_var as IDnum;
        readCount = long_var2 as IDnum;
        if readStartsAreActivated(graph) == 0 {
            activateReadStarts(graph);
        }
        *(*graph)
            .nodeReadCounts
            .offset((nodeID + (*graph).nodeCount) as isize) = readCount;
        array = mallocOrExit3(
            readCount as size_t,
            ::core::mem::size_of::<ShortReadMarker>() as size_t,
            b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ShortReadMarker;
        let ref mut fresh59 = *(*graph)
            .nodeReads
            .offset((nodeID + (*graph).nodeCount) as isize);
        *fresh59 = array;
        readCount = 0 as ::core::ffi::c_int as IDnum;
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Graph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        while finished == 0
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'N' as i32
        {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%ld\t%lld\t%hd\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut short_var,
            );
            seqID = long_var as IDnum;
            startOffset = longlong_var as Coordinate;
            length = short_var as ShortLength;
            (*array.offset(readCount as isize)).readID = seqID;
            (*array.offset(readCount as isize)).position = startOffset as IDnum;
            (*array.offset(readCount as isize)).offset = length;
            readCount += 1;
            if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
    }
    fclose(file);
    return graph;
}

#[no_mangle]
pub unsafe extern "C" fn readPreGraphFile(
    mut preGraphFilename: *mut ::core::ffi::c_char,
    mut double_strand: *mut boolean,
) -> *mut Graph {
    let mut file: *mut FILE = fopen(
        preGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeID: IDnum = 0 as IDnum;
    let mut index: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut wordLength: ::core::ffi::c_int = 0;
    let mut wordShift: ::core::ffi::c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            preGraphFilename,
        );
    }
    velvetLog(
        b"Reading pre-graph file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        preGraphFilename,
    );
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    sscanf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    *double_strand = short_var as boolean;
    wordShift = wordLength - 1 as ::core::ffi::c_int;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = *double_strand;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog(
        b"Graph has %ld nodes and %ld sequences\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeCounter as ::core::ffi::c_long,
        sequenceCount_0 as ::core::ffi::c_long,
    );
    if nodeCounter == 0 as IDnum {
        return graph;
    }
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    while line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'N' as i32 {
        nodeID += 1;
        node = addEmptyNodeToGraph(graph, nodeID);
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%*s\t%*i\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        (*node).length = longlong_var as Coordinate as IDnum;
        nodeLength = (*node).length as Coordinate;
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        twin = (*node).twinNode;
        (*twin).length = nodeLength as IDnum;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        ADENINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(ADENINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        CYTOSINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(CYTOSINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        GUANINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(GUANINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        THYMINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(THYMINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            }
            index += 1;
        }
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            fclose(file);
            return graph;
        }
    }
    fclose(file);
    return graph;
}

#[cfg(not(feature = "single-coverage"))]
#[no_mangle]
pub unsafe extern "C" fn readConnectedGraphFile(
    mut connectedGraphFilename: *mut ::core::ffi::c_char,
    mut double_strand: *mut boolean,
) -> *mut Graph {
    let mut file: *mut FILE = fopen(
        connectedGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut coverage: Coordinate = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut originID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut multiplicity: IDnum = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut long_var3: ::core::ffi::c_long = 0;
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeID: IDnum = 0 as IDnum;
    let mut index: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut wordLength: ::core::ffi::c_int = 0;
    let mut wordShift: ::core::ffi::c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            connectedGraphFilename,
        );
    }
    velvetLog(
        b"Reading connected graph file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        connectedGraphFilename,
    );
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    sscanf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    *double_strand = short_var as boolean;
    wordShift = wordLength - 1 as ::core::ffi::c_int;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = *double_strand;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog(
        b"Graph has %ld nodes and %ld sequences\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeCounter as ::core::ffi::c_long,
        sequenceCount_0 as ::core::ffi::c_long,
    );
    if nodeCounter == 0 as IDnum {
        return graph;
    }
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    while finished == 0
        && strncmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"NODE\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        strtok(
            &raw mut line as *mut ::core::ffi::c_char,
            b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
        );
        nodeID = long_var as IDnum;
        node = addEmptyNodeToGraph(graph, nodeID);
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        (*node).length = longlong_var as Coordinate as IDnum;
        nodeLength = (*node).length as Coordinate;
        let mut cat: Category = 0;
        let mut originalCoverage: Coordinate = 0;
        cat = 0 as Category;
        while (cat as ::core::ffi::c_int) < CATEGORIES {
            sscanf(
                strtok(
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
                ),
                b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            coverage = longlong_var as Coordinate;
            setVirtualCoverage(node, cat, coverage);
            sscanf(
                strtok(
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
                ),
                b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            originalCoverage = longlong_var as Coordinate;
            setOriginalVirtualCoverage(node, cat, originalCoverage);
            cat += 1;
        }
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        twin = (*node).twinNode;
        (*twin).length = (*node).length;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        ADENINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(ADENINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        CYTOSINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(CYTOSINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        GUANINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(GUANINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        THYMINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(THYMINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            }
            index += 1;
        }
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    while finished == 0
        && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'A' as i32
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"ARC\t%ld\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        originID = long_var as IDnum;
        destinationID = long_var2 as IDnum;
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeInGraph(graph, originID),
            getNodeInGraph(graph, destinationID),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    fclose(file);
    return graph;
}

#[cfg(feature = "single-coverage")]
#[no_mangle]
pub unsafe extern "C" fn readConnectedGraphFile(
    mut connectedGraphFilename: *mut ::core::ffi::c_char,
    mut double_strand: *mut boolean,
) -> *mut Graph {
    let mut file: *mut FILE = fopen(
        connectedGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut coverage: Coordinate = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut originID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut multiplicity: IDnum = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut long_var3: ::core::ffi::c_long = 0;
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeID: IDnum = 0 as IDnum;
    let mut index: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut wordLength: ::core::ffi::c_int = 0;
    let mut wordShift: ::core::ffi::c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            connectedGraphFilename,
        );
    }
    velvetLog(
        b"Reading connected graph file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        connectedGraphFilename,
    );
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    sscanf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    *double_strand = short_var as boolean;
    wordShift = wordLength - 1 as ::core::ffi::c_int;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = *double_strand;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog(
        b"Graph has %ld nodes and %ld sequences\n\0" as *const u8 as *const ::core::ffi::c_char,
        nodeCounter as ::core::ffi::c_long,
        sequenceCount_0 as ::core::ffi::c_long,
    );
    if nodeCounter == 0 as IDnum {
        return graph;
    }
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    while finished == 0
        && strncmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"NODE\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        strtok(
            &raw mut line as *mut ::core::ffi::c_char,
            b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
        );
        nodeID = long_var as IDnum;
        node = addEmptyNodeToGraph(graph, nodeID);
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        (*node).length = longlong_var as Coordinate as IDnum;
        nodeLength = (*node).length as Coordinate;
        sscanf(
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\n\0" as *const u8 as *const ::core::ffi::c_char,
            ),
            b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut longlong_var,
        );
        coverage = longlong_var as Coordinate;
        setVirtualCoverage(node, coverage);
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        twin = (*node).twinNode;
        (*twin).length = (*node).length;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            ::core::mem::size_of::<Descriptor>() as size_t,
            b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Descriptor;
        index = 0 as Coordinate;
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        ADENINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(ADENINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        CYTOSINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(CYTOSINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        GUANINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(GUANINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                if index - wordShift as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        THYMINE as Nucleotide,
                        (*node).descriptor,
                        index - wordShift as Coordinate,
                    );
                }
                if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
                    writeNucleotideInDescriptor(
                        crate::src::globals::reverse_symbol(THYMINE as Nucleotide),
                        (*twin).descriptor,
                        nodeLength - index - 1 as Coordinate,
                    );
                }
            }
            index += 1;
        }
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    while finished == 0
        && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'A' as i32
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"ARC\t%ld\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        originID = long_var as IDnum;
        destinationID = long_var2 as IDnum;
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeInGraph(graph, originID),
            getNodeInGraph(graph, destinationID),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    fclose(file);
    return graph;
}

#[no_mangle]
pub unsafe extern "C" fn DOTNode(mut node: *mut Node, mut outfile: *mut FILE) {
    let mut ID: IDnum = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut otherNode: *mut Node = ::core::ptr::null_mut::<Node>();
    ID = (*node).ID;
    if ID < 0 as IDnum {
        return;
    }
    velvetFprintf(
        outfile,
        b"\t%li [label=\"<left>|%li|<right>\"]\n\0" as *const u8 as *const ::core::ffi::c_char,
        ID as ::core::ffi::c_long,
        ID as ::core::ffi::c_long,
    );
    arc = (*node).arc;
    while !arc.is_null() {
        otherNode = (*arc).destination;
        if (*otherNode).ID >= ID || (*otherNode).ID <= -ID {
            if (*otherNode).ID > 0 as IDnum {
                velvetFprintf(
                    outfile,
                    b"\t%li:right -> %li:left\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ID as ::core::ffi::c_long,
                    (*otherNode).ID as ::core::ffi::c_long,
                );
            } else {
                velvetFprintf(
                    outfile,
                    b"\t%li:right -> %li:right\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ID as ::core::ffi::c_long,
                    -(*otherNode).ID as ::core::ffi::c_long,
                );
            }
        }
        arc = (*arc).next;
    }
    arc = (*(*node).twinNode).arc;
    while !arc.is_null() {
        otherNode = (*arc).destination;
        if (*otherNode).ID >= ID || (*otherNode).ID <= -ID {
            if (*otherNode).ID > 0 as IDnum {
                velvetFprintf(
                    outfile,
                    b"\t%li:left -> %li:left\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ID as ::core::ffi::c_long,
                    (*otherNode).ID as ::core::ffi::c_long,
                );
            } else {
                velvetFprintf(
                    outfile,
                    b"\t%li:left -> %li:right\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ID as ::core::ffi::c_long,
                    -(*otherNode).ID as ::core::ffi::c_long,
                );
            }
        }
        arc = (*arc).next;
    }
}

#[no_mangle]
pub unsafe extern "C" fn expandNode(
    mut node: *mut Node,
    mut WORDLENGTH: ::core::ffi::c_int,
) -> *mut TightString {
    let mut nucleotide: Nucleotide = 0;
    let mut index: Coordinate = 0;
    let mut tString: *mut TightString =
        newTightString(((*node).length + WORDLENGTH as IDnum - 1 as IDnum) as Coordinate);
    let mut twin: *mut Node = (*node).twinNode;
    let mut length: Coordinate = (*node).length as Coordinate;
    index = 0 as Coordinate;
    while index < WORDLENGTH as Coordinate {
        nucleotide =
            getNucleotideInDescriptor((*twin).descriptor, length - index - 1 as Coordinate);
        writeNucleotideAtPosition(
            crate::src::globals::reverse_symbol(nucleotide),
            index,
            tString,
        );
        index += 1;
    }
    index = 1 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, index);
        writeNucleotideAtPosition(
            nucleotide,
            index + WORDLENGTH as Coordinate - 1 as Coordinate,
            tString,
        );
        index += 1;
    }
    return tString;
}

#[no_mangle]
pub unsafe extern "C" fn expandNodeFragment(
    mut node: *mut Node,
    mut contigStart: Coordinate,
    mut contigFinish: Coordinate,
    mut wordLength: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut nucleotide: Nucleotide = 0;
    let mut index: Coordinate = 0;
    let mut twin: *mut Node = (*node).twinNode;
    let mut length: Coordinate = contigFinish - contigStart;
    let mut wordShift: ::core::ffi::c_int = wordLength - 1 as ::core::ffi::c_int;
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if length >= wordShift as Coordinate {
        string = callocOrExit3(
            (length + wordLength as Coordinate) as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        index = 0 as Coordinate;
        while index < wordShift as Coordinate {
            nucleotide = getNucleotideInDescriptor(
                (*twin).descriptor,
                (*twin).length as Coordinate - contigStart - index - 1 as Coordinate,
            );
            nucleotide = crate::src::globals::reverse_symbol(nucleotide);
            match nucleotide as ::core::ffi::c_int {
                ADENINE => {
                    *string.offset(index as isize) = 'A' as i32 as ::core::ffi::c_char;
                }
                CYTOSINE => {
                    *string.offset(index as isize) = 'C' as i32 as ::core::ffi::c_char;
                }
                GUANINE => {
                    *string.offset(index as isize) = 'G' as i32 as ::core::ffi::c_char;
                }
                THYMINE => {
                    *string.offset(index as isize) = 'T' as i32 as ::core::ffi::c_char;
                }
                _ => {}
            }
            index += 1;
        }
        index = 0 as Coordinate;
        while index < length {
            nucleotide = getNucleotideInDescriptor((*node).descriptor, contigStart + index);
            match nucleotide as ::core::ffi::c_int {
                ADENINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'A' as i32 as ::core::ffi::c_char;
                }
                CYTOSINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'C' as i32 as ::core::ffi::c_char;
                }
                GUANINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'G' as i32 as ::core::ffi::c_char;
                }
                THYMINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'T' as i32 as ::core::ffi::c_char;
                }
                _ => {}
            }
            index += 1;
        }
        *string.offset((length + wordShift as Coordinate) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    } else {
        string = callocOrExit3(
            (length + 1 as Coordinate) as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        index = 0 as Coordinate;
        while index < length {
            nucleotide = getNucleotideInDescriptor((*node).descriptor, contigStart + index);
            match nucleotide as ::core::ffi::c_int {
                ADENINE => {
                    *string.offset(index as isize) = 'A' as i32 as ::core::ffi::c_char;
                }
                CYTOSINE => {
                    *string.offset(index as isize) = 'C' as i32 as ::core::ffi::c_char;
                }
                GUANINE => {
                    *string.offset(index as isize) = 'G' as i32 as ::core::ffi::c_char;
                }
                THYMINE => {
                    *string.offset(index as isize) = 'T' as i32 as ::core::ffi::c_char;
                }
                _ => {}
            }
            index += 1;
        }
        *string.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    return string;
}

#[no_mangle]
pub unsafe extern "C" fn readStartsAreActivated(mut graph: *mut Graph) -> boolean {
    return ((*graph).nodeReads != NULL_0 as *mut *mut ShortReadMarker) as ::core::ffi::c_int
        as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn activateReadStarts(mut graph: *mut Graph) {
    (*graph).nodeReads = callocOrExit3(
        (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut ShortReadMarker>() as size_t,
        b"ShortReadMarker *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ShortReadMarker;
    (*graph).nodeReadCounts = callocOrExit3(
        (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn deactivateReadStarts(mut graph: *mut Graph) {
    free((*graph).nodeReads as *mut ::core::ffi::c_void);
    free((*graph).nodeReadCounts as *mut ::core::ffi::c_void);
    (*graph).nodeReads = ::core::ptr::null_mut::<*mut ShortReadMarker>();
    (*graph).nodeReadCounts = ::core::ptr::null_mut::<IDnum>();
}

#[no_mangle]
pub unsafe extern "C" fn findIDnumInArray(
    mut query: IDnum,
    mut array: *mut IDnum,
    mut arrayLength: IDnum,
) -> boolean {
    let mut leftIndex: IDnum = 0 as IDnum;
    let mut rightIndex: IDnum = arrayLength;
    let mut middleIndex: IDnum = 0;
    if arrayLength == 0 as IDnum {
        return false_0 as boolean;
    }
    loop {
        middleIndex = leftIndex + (rightIndex - leftIndex) / 2 as IDnum;
        if *array.offset(middleIndex as isize) == query {
            return true_0 as boolean;
        } else if leftIndex >= rightIndex {
            return false_0 as boolean;
        } else if *array.offset(middleIndex as isize) > query {
            rightIndex = middleIndex;
        } else if leftIndex == middleIndex {
            leftIndex += 1;
        } else {
            leftIndex = middleIndex;
        }
    }
}

#[inline]
unsafe extern "C" fn compareShortReadMarkers(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: IDnum = (*(A as *mut ShortReadMarker)).readID;
    let mut b: IDnum = (*(B as *mut ShortReadMarker)).readID;
    if a > b {
        return 1 as ::core::ffi::c_int;
    }
    if a == b {
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}

#[inline]
unsafe extern "C" fn compareIDnums(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: IDnum = *(A as *mut IDnum);
    let mut b: IDnum = *(B as *mut IDnum);
    if a > b {
        return 1 as ::core::ffi::c_int;
    }
    if a == b {
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}

#[no_mangle]
pub unsafe extern "C" fn incrementReadStartCount(mut node: *mut Node, mut graph: *mut Graph) {
    let ref mut fresh12 = *(*graph)
        .nodeReadCounts
        .offset(((*node).ID + (*graph).nodeCount) as isize);
    *fresh12 += 1;
}

#[no_mangle]
pub unsafe extern "C" fn createNodeReadStartArrays(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    if (*graph).nodeReads.is_null() {
        return;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index <= 2 as IDnum * (*graph).nodeCount {
        if *(*graph).nodeReadCounts.offset(index as isize) != 0 as IDnum {
            let ref mut fresh60 = *(*graph).nodeReads.offset(index as isize);
            *fresh60 = mallocOrExit3(
                *(*graph).nodeReadCounts.offset(index as isize) as size_t,
                ::core::mem::size_of::<ShortReadMarker>() as size_t,
                b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ShortReadMarker;
            *(*graph).nodeReadCounts.offset(index as isize) = 0 as ::core::ffi::c_int as IDnum;
        } else {
            let ref mut fresh61 = *(*graph).nodeReads.offset(index as isize);
            *fresh61 = ::core::ptr::null_mut::<ShortReadMarker>();
        }
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn orderNodeReadStartArrays(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    if (*graph).nodeReads.is_null() {
        return;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index <= 2 as IDnum * (*graph).nodeCount {
        if *(*graph).nodeReadCounts.offset(index as isize) != 0 as IDnum {
            qsort(
                *(*graph).nodeReads.offset(index as isize) as *mut ::core::ffi::c_void,
                *(*graph).nodeReadCounts.offset(index as isize) as size_t,
                ::core::mem::size_of::<ShortReadMarker>() as size_t,
                Some(
                    compareShortReadMarkers
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );
        }
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn addReadStart(
    mut node: *mut Node,
    mut seqID: IDnum,
    mut position: Coordinate,
    mut graph: *mut Graph,
    mut offset: Coordinate,
) {
    let mut nodeIndex: IDnum = getNodeID(node) + (*graph).nodeCount;
    let mut array: *mut ShortReadMarker = *(*graph).nodeReads.offset(nodeIndex as isize);
    let mut arrayLength: IDnum = *(*graph).nodeReadCounts.offset(nodeIndex as isize);
    (*array.offset(arrayLength as isize)).readID = seqID;
    (*array.offset(arrayLength as isize)).position = position as IDnum;
    (*array.offset(arrayLength as isize)).offset = offset as ShortLength;
    let ref mut fresh13 = *(*graph).nodeReadCounts.offset(nodeIndex as isize);
    *fresh13 += 1;
}

#[no_mangle]
pub unsafe extern "C" fn blurLastShortReadMarker(mut node: *mut Node, mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = getNodeID(node) + nodeCount(graph);
    let mut index: IDnum = *(*graph).nodeReadCounts.offset(nodeIndex as isize) - 1 as IDnum;
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if index >= 0 as IDnum {
        marker = (*(*graph).nodeReads.offset(nodeIndex as isize)).offset(index as isize)
            as *mut ShortReadMarker;
    } else {
        abort();
    }
    setShortReadMarkerPosition(marker, -(1 as ::core::ffi::c_int) as Coordinate);
}

#[no_mangle]
pub unsafe extern "C" fn commonNodeReads(
    mut nodeA: *mut Node,
    mut nodeB: *mut Node,
    mut graph: *mut Graph,
    mut length: *mut IDnum,
) -> *mut ShortReadMarker {
    let mut targetID: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut targetIndex: IDnum = 0;
    let mut targetVal: IDnum = 0;
    let mut sourceID: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut sourceVal: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if (*graph).nodeReads.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if nodeA.is_null() || nodeB.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    targetID = getNodeID(nodeA) + (*graph).nodeCount;
    targetArray = *(*graph).nodeReads.offset(targetID as isize);
    targetLength = *(*graph).nodeReadCounts.offset(targetID as isize);
    sourceID = getNodeID(nodeB) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() || targetArray.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    targetIndex = 0 as ::core::ffi::c_int as IDnum;
    sourceVal = (*sourceArray.offset(0 as ::core::ffi::c_int as isize)).readID;
    targetVal = (*targetArray.offset(0 as ::core::ffi::c_int as isize)).readID;
    while sourceIndex < sourceLength && targetIndex < targetLength {
        match compareIDnums(
            &raw mut sourceVal as *const ::core::ffi::c_void,
            &raw mut targetVal as *const ::core::ffi::c_void,
        ) {
            -1 => {
                (*mergeArray.offset(mergeLength as isize)).readID = sourceVal;
                (*mergeArray.offset(mergeLength as isize)).position =
                    -(1 as ::core::ffi::c_int) as IDnum;
                (*mergeArray.offset(mergeLength as isize)).offset =
                    -(1 as ::core::ffi::c_int) as ShortLength;
                mergeLength += 1;
                sourceIndex += 1;
                if sourceIndex < sourceLength {
                    sourceVal = (*sourceArray.offset(sourceIndex as isize)).readID;
                }
            }
            0 => {
                (*mergeArray.offset(mergeLength as isize)).readID = sourceVal;
                (*mergeArray.offset(mergeLength as isize)).position =
                    -(1 as ::core::ffi::c_int) as IDnum;
                (*mergeArray.offset(mergeLength as isize)).offset =
                    -(1 as ::core::ffi::c_int) as ShortLength;
                mergeLength += 1;
                sourceIndex += 1;
                if sourceIndex < sourceLength {
                    sourceVal = (*sourceArray.offset(sourceIndex as isize)).readID;
                }
                targetIndex += 1;
                if targetIndex < targetLength {
                    targetVal = (*targetArray.offset(targetIndex as isize)).readID;
                }
            }
            1 => {
                (*mergeArray.offset(mergeLength as isize)).readID = targetVal;
                (*mergeArray.offset(mergeLength as isize)).position =
                    -(1 as ::core::ffi::c_int) as IDnum;
                (*mergeArray.offset(mergeLength as isize)).offset =
                    -(1 as ::core::ffi::c_int) as ShortLength;
                mergeLength += 1;
                targetIndex += 1;
                if targetIndex < targetLength {
                    targetVal = (*targetArray.offset(targetIndex as isize)).readID;
                }
            }
            _ => {}
        }
    }
    while sourceIndex < sourceLength {
        (*mergeArray.offset(mergeLength as isize)).readID =
            (*sourceArray.offset(sourceIndex as isize)).readID;
        (*mergeArray.offset(mergeLength as isize)).position = -(1 as ::core::ffi::c_int) as IDnum;
        (*mergeArray.offset(mergeLength as isize)).offset =
            -(1 as ::core::ffi::c_int) as ShortLength;
        mergeLength += 1;
        sourceIndex += 1;
    }
    while targetIndex < targetLength {
        (*mergeArray.offset(mergeLength as isize)).readID =
            (*targetArray.offset(targetIndex as isize)).readID;
        (*mergeArray.offset(mergeLength as isize)).position = -(1 as ::core::ffi::c_int) as IDnum;
        (*mergeArray.offset(mergeLength as isize)).offset =
            -(1 as ::core::ffi::c_int) as ShortLength;
        mergeLength += 1;
        targetIndex += 1;
    }
    *length = mergeLength;
    return mergeArray;
}

#[no_mangle]
pub unsafe extern "C" fn extractFrontOfNodeReads(
    mut node: *mut Node,
    mut breakpoint: Coordinate,
    mut graph: *mut Graph,
    mut length: *mut IDnum,
    mut sourceMarker: PassageMarkerI,
    mut lengths: *mut ShortLength,
) -> *mut ShortReadMarker {
    let mut sourceID: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut newLength: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut finish: Coordinate = 0;
    let mut revBreakpoint: Coordinate = 0;
    if (*graph).nodeReads.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if node.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if breakpoint == 0 as Coordinate {
        return commonNodeReads(
            node,
            getTwinNode(getNode(getPreviousInSequence(sourceMarker))),
            graph,
            length,
        );
    }
    sourceID = getNodeID(node) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    revBreakpoint = (*node).length as Coordinate - breakpoint;
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    newLength = 0 as ::core::ffi::c_int as IDnum;
    sourcePtr = sourceArray;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            newLength += 1;
            mergeLength += 1;
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < revBreakpoint {
                newLength += 1;
            }
            if finish > revBreakpoint {
                mergeLength += 1;
            }
        }
        sourcePtr = sourcePtr.offset(1);
        sourceIndex += 1;
    }
    newArray = mallocOrExit3(
        newLength as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergeArray = mallocOrExit3(
        mergeLength as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    newPtr = newArray;
    sourcePtr = sourceArray;
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    newLength = 0 as ::core::ffi::c_int as IDnum;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            (*mergePtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            mergePtr = mergePtr.offset(1);
            mergeLength += 1;
            (*newPtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(newPtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(newPtr, -(1 as ::core::ffi::c_int) as ShortLength);
            newPtr = newPtr.offset(1);
            newLength += 1;
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < revBreakpoint {
                (*newPtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(newPtr, (*sourcePtr).position as Coordinate);
                setShortReadMarkerOffset(newPtr, (*sourcePtr).offset);
                newPtr = newPtr.offset(1);
                newLength += 1;
                if finish > revBreakpoint {
                    (*mergePtr).readID = (*sourcePtr).readID;
                    setShortReadMarkerPosition(mergePtr, 0 as Coordinate);
                    setShortReadMarkerOffset(
                        mergePtr,
                        ((*sourcePtr).offset as Coordinate + revBreakpoint
                            - (*sourcePtr).position as Coordinate)
                            as ShortLength,
                    );
                    mergePtr = mergePtr.offset(1);
                }
            } else if finish > revBreakpoint {
                (*mergePtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(
                    mergePtr,
                    (*sourcePtr).position as Coordinate - revBreakpoint,
                );
                setShortReadMarkerOffset(mergePtr, (*sourcePtr).offset);
                mergePtr = mergePtr.offset(1);
                mergeLength += 1;
            }
        }
        sourcePtr = sourcePtr.offset(1);
        sourceIndex += 1;
    }
    free(sourceArray as *mut ::core::ffi::c_void);
    *(*graph).nodeReadCounts.offset(sourceID as isize) = newLength;
    if newLength > 0 as IDnum {
        let ref mut fresh16 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh16 = newArray;
    } else {
        let ref mut fresh17 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh17 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    *length = mergeLength;
    return mergeArray;
}

#[no_mangle]
pub unsafe extern "C" fn extractBackOfNodeReads(
    mut node: *mut Node,
    mut breakpoint: Coordinate,
    mut graph: *mut Graph,
    mut length: *mut IDnum,
    mut sourceMarker: PassageMarkerI,
    mut lengths: *mut ShortLength,
) -> *mut ShortReadMarker {
    let mut sourceID: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut newLength: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut finish: Coordinate = 0;
    if (*graph).nodeReads.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if node.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if breakpoint == 0 as Coordinate {
        return commonNodeReads(
            getNode(getPreviousInSequence(sourceMarker)),
            node,
            graph,
            length,
        );
    }
    sourceID = getNodeID(node) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        *length = 0 as ::core::ffi::c_int as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    newLength = 0 as ::core::ffi::c_int as IDnum;
    sourcePtr = sourceArray;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            mergeLength += 1;
            newLength += 1;
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < breakpoint {
                mergeLength += 1;
            }
            if finish > breakpoint {
                newLength += 1;
            }
        }
        sourcePtr = sourcePtr.offset(1);
        sourceIndex += 1;
    }
    newArray = mallocOrExit3(
        newLength as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergeArray = mallocOrExit3(
        mergeLength as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    newPtr = newArray;
    sourcePtr = sourceArray;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            (*mergePtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            mergePtr = mergePtr.offset(1);
            (*newPtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(newPtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(newPtr, -(1 as ::core::ffi::c_int) as ShortLength);
            newPtr = newPtr.offset(1);
            sourcePtr = sourcePtr.offset(1);
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < breakpoint {
                (*mergePtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(mergePtr, (*sourcePtr).position as Coordinate);
                setShortReadMarkerOffset(mergePtr, (*sourcePtr).offset);
                mergePtr = mergePtr.offset(1);
                if finish > breakpoint {
                    (*newPtr).readID = (*sourcePtr).readID;
                    setShortReadMarkerPosition(newPtr, 0 as Coordinate);
                    setShortReadMarkerOffset(
                        newPtr,
                        ((*sourcePtr).offset as Coordinate + breakpoint
                            - (*sourcePtr).position as Coordinate)
                            as ShortLength,
                    );
                    newPtr = newPtr.offset(1);
                }
            } else if finish > breakpoint {
                (*newPtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(
                    newPtr,
                    (*sourcePtr).position as Coordinate - breakpoint,
                );
                setShortReadMarkerOffset(newPtr, (*sourcePtr).offset);
                newPtr = newPtr.offset(1);
            }
            sourcePtr = sourcePtr.offset(1);
        }
        sourceIndex += 1;
    }
    free(sourceArray as *mut ::core::ffi::c_void);
    *(*graph).nodeReadCounts.offset(sourceID as isize) = newLength;
    if newLength > 0 as IDnum {
        let ref mut fresh14 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh14 = newArray;
    } else {
        let ref mut fresh15 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh15 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    *length = mergeLength;
    return mergeArray;
}

#[no_mangle]
pub unsafe extern "C" fn spreadReadIDs(
    mut reads: *mut ShortReadMarker,
    mut readCount: IDnum,
    mut node: *mut Node,
    mut graph: *mut Graph,
) {
    let mut targetID: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut targetIndex: IDnum = 0;
    let mut targetVal: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut sourceVal: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetPosition: Coordinate = 0;
    let mut targetOffset: ShortLength = 0;
    if (*graph).nodeReads.is_null() || reads.is_null() || node.is_null() {
        return;
    }
    targetID = getNodeID(node) + (*graph).nodeCount;
    targetArray = *(*graph).nodeReads.offset(targetID as isize);
    targetLength = *(*graph).nodeReadCounts.offset(targetID as isize);
    targetPtr = targetArray;
    sourceArray = reads;
    sourceLength = readCount;
    sourcePtr = sourceArray;
    if targetArray.is_null() {
        mergeArray = mallocOrExit3(
            sourceLength as size_t,
            ::core::mem::size_of::<ShortReadMarker>() as size_t,
            b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ShortReadMarker;
        mergePtr = mergeArray;
        sourceIndex = 0 as ::core::ffi::c_int as IDnum;
        while sourceIndex < sourceLength {
            (*mergePtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            mergePtr = mergePtr.offset(1);
            sourcePtr = sourcePtr.offset(1);
            sourceIndex += 1;
        }
        *(*graph).nodeReadCounts.offset(targetID as isize) = sourceLength;
        if sourceLength > 0 as IDnum {
            let ref mut fresh22 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh22 = mergeArray;
        } else {
            let ref mut fresh23 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh23 = ::core::ptr::null_mut::<ShortReadMarker>();
        }
        return;
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    targetIndex = 0 as ::core::ffi::c_int as IDnum;
    sourceVal = (*sourcePtr).readID;
    targetVal = (*targetPtr).readID;
    targetPosition = (*targetPtr).position as Coordinate;
    targetOffset = (*targetPtr).offset;
    while sourceIndex < sourceLength && targetIndex < targetLength {
        if sourceVal < targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
        } else if sourceVal == targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        } else {
            (*mergePtr).readID = targetVal;
            setShortReadMarkerPosition(mergePtr, targetPosition);
            setShortReadMarkerOffset(mergePtr, targetOffset);
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        }
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
    }
    while sourceIndex < sourceLength {
        (*mergePtr).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
        setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        sourceIndex += 1;
        sourcePtr = sourcePtr.offset(1);
    }
    while targetIndex < targetLength {
        (*mergePtr).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr, (*targetPtr).position as Coordinate);
        setShortReadMarkerOffset(mergePtr, (*targetPtr).offset);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        targetIndex += 1;
        targetPtr = targetPtr.offset(1);
    }
    free(targetArray as *mut ::core::ffi::c_void);
    *(*graph).nodeReadCounts.offset(targetID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh24 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh24 = mergeArray;
    } else {
        let ref mut fresh25 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh25 = ::core::ptr::null_mut::<ShortReadMarker>();
    };
}

#[inline]
unsafe extern "C" fn min(mut A: Coordinate, mut B: Coordinate) -> Coordinate {
    return if A < B { A } else { B };
}

#[inline]
unsafe extern "C" fn min_short(mut A: ShortLength, mut B: ShortLength) -> ShortLength {
    return (if (A as ::core::ffi::c_int) < B as ::core::ffi::c_int {
        A as ::core::ffi::c_int
    } else {
        B as ::core::ffi::c_int
    }) as ShortLength;
}

#[no_mangle]
pub unsafe extern "C" fn injectShortReads(
    mut sourceArray: *mut ShortReadMarker,
    mut sourceLength: IDnum,
    mut target: *mut Node,
    mut graph: *mut Graph,
) {
    let mut targetID: IDnum = getNodeID(target) + (*graph).nodeCount;
    let mut targetArray: *mut ShortReadMarker = *(*graph).nodeReads.offset(targetID as isize);
    let mut targetLength: IDnum = *(*graph).nodeReadCounts.offset(targetID as isize);
    let mut targetPtr: *mut ShortReadMarker = targetArray;
    let mut sourcePtr: *mut ShortReadMarker = sourceArray;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeLength: IDnum = 0;
    let mut targetPosition: Coordinate = 0;
    let mut sourcePosition: Coordinate = 0;
    let mut targetOffset: ShortLength = 0;
    let mut sourceOffset: ShortLength = 0;
    let mut targetIndex: IDnum = 0;
    let mut targetVal: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut sourceVal: IDnum = 0;
    if sourceLength == 0 as IDnum {
        free(sourceArray as *mut ::core::ffi::c_void);
        return;
    }
    if targetLength == 0 as IDnum {
        free(targetArray as *mut ::core::ffi::c_void);
        *(*graph).nodeReadCounts.offset(targetID as isize) = sourceLength;
        if sourceLength > 0 as IDnum {
            let ref mut fresh26 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh26 = sourceArray;
        } else {
            let ref mut fresh27 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh27 = ::core::ptr::null_mut::<ShortReadMarker>();
        }
        return;
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    targetIndex = 0 as ::core::ffi::c_int as IDnum;
    targetVal = (*targetPtr).readID;
    targetPosition = (*targetPtr).position as Coordinate;
    targetOffset = (*targetPtr).offset;
    sourceVal = (*sourcePtr).readID;
    sourcePosition = (*sourcePtr).position as Coordinate;
    sourceOffset = (*sourcePtr).offset;
    while sourceIndex < sourceLength && targetIndex < targetLength {
        if sourceVal < targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, sourcePosition);
            setShortReadMarkerOffset(mergePtr, sourceOffset);
            sourceIndex += 1;
            if sourceIndex < sourceLength {
                sourcePtr = sourcePtr.offset(1);
                sourceVal = (*sourcePtr).readID;
                sourcePosition = (*sourcePtr).position as Coordinate;
                sourceOffset = (*sourcePtr).offset;
            }
        } else if sourceVal == targetVal {
            (*mergePtr).readID = sourceVal;
            if sourcePosition == -(1 as ::core::ffi::c_int) as Coordinate
                && targetPosition == -(1 as ::core::ffi::c_int) as Coordinate
            {
                setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
                setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            } else if sourcePosition == -(1 as ::core::ffi::c_int) as Coordinate {
                setShortReadMarkerPosition(mergePtr, targetPosition);
                setShortReadMarkerOffset(mergePtr, targetOffset);
            } else if targetPosition == -(1 as ::core::ffi::c_int) as Coordinate {
                setShortReadMarkerPosition(mergePtr, sourcePosition);
                setShortReadMarkerOffset(mergePtr, sourceOffset);
            } else {
                setShortReadMarkerPosition(mergePtr, min(sourcePosition, targetPosition));
                setShortReadMarkerOffset(mergePtr, min_short(sourceOffset, targetOffset));
            }
            sourceIndex += 1;
            if sourceIndex < sourceLength {
                sourcePtr = sourcePtr.offset(1);
                sourceVal = (*sourcePtr).readID;
                sourcePosition = (*sourcePtr).position as Coordinate;
                sourceOffset = (*sourcePtr).offset;
            }
            targetIndex += 1;
            if targetIndex < targetLength {
                targetPtr = targetPtr.offset(1);
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        } else {
            (*mergePtr).readID = targetVal;
            setShortReadMarkerPosition(mergePtr, targetPosition);
            setShortReadMarkerOffset(mergePtr, targetOffset);
            targetIndex += 1;
            if targetIndex < targetLength {
                targetPtr = targetPtr.offset(1);
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        }
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
    }
    while sourceIndex < sourceLength {
        (*mergePtr).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr, (*sourcePtr).position as Coordinate);
        setShortReadMarkerOffset(mergePtr, (*sourcePtr).offset);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        sourceIndex += 1;
        sourcePtr = sourcePtr.offset(1);
    }
    while targetIndex < targetLength {
        (*mergePtr).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr, (*targetPtr).position as Coordinate);
        setShortReadMarkerOffset(mergePtr, (*targetPtr).offset);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        targetIndex += 1;
        targetPtr = targetPtr.offset(1);
    }
    free(targetArray as *mut ::core::ffi::c_void);
    *(*graph).nodeReadCounts.offset(targetID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh28 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh28 = mergeArray;
    } else {
        let ref mut fresh29 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh29 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    free(sourceArray as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn mergeNodeReads(
    mut target: *mut Node,
    mut source: *mut Node,
    mut graph: *mut Graph,
) {
    let mut sourceID: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if (*graph).nodeReads.is_null() || source.is_null() || target.is_null() {
        return;
    }
    sourceID = getNodeID(source) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        return;
    }
    let ref mut fresh30 = *(*graph).nodeReads.offset(sourceID as isize);
    *fresh30 = ::core::ptr::null_mut::<ShortReadMarker>();
    *(*graph).nodeReadCounts.offset(sourceID as isize) = 0 as ::core::ffi::c_int as IDnum;
    injectShortReads(sourceArray, sourceLength, target, graph);
}

#[no_mangle]
pub unsafe extern "C" fn foldSymmetricalNodeReads(mut node: *mut Node, mut graph: *mut Graph) {
    let mut targetID: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut targetIndex: IDnum = 0;
    let mut sourceID: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut targetVal: IDnum = 0 as IDnum;
    let mut sourceVal: IDnum = 0 as IDnum;
    let mut mergeLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeArray2: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr2: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if (*graph).nodeReads.is_null() || node.is_null() {
        return;
    }
    sourceID = getNodeID(node) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    sourcePtr = sourceArray;
    targetID = -getNodeID(node) + (*graph).nodeCount;
    targetArray = *(*graph).nodeReads.offset(targetID as isize);
    targetLength = *(*graph).nodeReadCounts.offset(targetID as isize);
    targetPtr = targetArray;
    if sourceArray.is_null() && targetArray.is_null() {
        return;
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergeArray2 = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        ::core::mem::size_of::<ShortReadMarker>() as size_t,
        b"ShortReadMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    mergePtr2 = mergeArray2;
    mergeLength = 0 as ::core::ffi::c_int as IDnum;
    sourceIndex = 0 as ::core::ffi::c_int as IDnum;
    targetIndex = 0 as ::core::ffi::c_int as IDnum;
    if targetIndex < targetLength {
        targetVal = (*targetPtr).readID;
    }
    if sourceIndex < sourceLength {
        sourceVal = (*sourcePtr).readID;
    }
    while sourceIndex < sourceLength && targetIndex < targetLength {
        if sourceVal < targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            (*mergePtr2).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr2, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr2, -(1 as ::core::ffi::c_int) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
        } else if sourceVal == targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            (*mergePtr2).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr2, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr2, -(1 as ::core::ffi::c_int) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
            }
        } else {
            (*mergePtr).readID = targetVal;
            setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
            (*mergePtr2).readID = targetVal;
            setShortReadMarkerPosition(mergePtr2, -(1 as ::core::ffi::c_int) as Coordinate);
            setShortReadMarkerOffset(mergePtr2, -(1 as ::core::ffi::c_int) as ShortLength);
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
            }
        }
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        mergePtr2 = mergePtr2.offset(1);
    }
    while sourceIndex < sourceLength {
        (*mergePtr).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
        setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
        (*mergePtr2).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr2, -(1 as ::core::ffi::c_int) as Coordinate);
        setShortReadMarkerOffset(mergePtr2, -(1 as ::core::ffi::c_int) as ShortLength);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        mergePtr2 = mergePtr2.offset(1);
        sourceIndex += 1;
        sourcePtr = sourcePtr.offset(1);
    }
    while targetIndex < targetLength {
        (*mergePtr).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr, -(1 as ::core::ffi::c_int) as Coordinate);
        setShortReadMarkerOffset(mergePtr, -(1 as ::core::ffi::c_int) as ShortLength);
        (*mergePtr2).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr2, -(1 as ::core::ffi::c_int) as Coordinate);
        setShortReadMarkerOffset(mergePtr2, -(1 as ::core::ffi::c_int) as ShortLength);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        mergePtr2 = mergePtr2.offset(1);
        targetIndex += 1;
        targetPtr = targetPtr.offset(1);
    }
    free(targetArray as *mut ::core::ffi::c_void);
    *(*graph).nodeReadCounts.offset(targetID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh18 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh18 = mergeArray;
    } else {
        let ref mut fresh19 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh19 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    free(sourceArray as *mut ::core::ffi::c_void);
    *(*graph).nodeReadCounts.offset(sourceID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh20 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh20 = mergeArray2;
    } else {
        let ref mut fresh21 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh21 = ::core::ptr::null_mut::<ShortReadMarker>();
    };
}

#[no_mangle]
pub unsafe extern "C" fn shareReadStarts(
    mut target: *mut Node,
    mut source: *mut Node,
    mut graph: *mut Graph,
) {
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceLength: IDnum = 0;
    let mut sourceID: IDnum = 0;
    if (*graph).nodeReads.is_null() {
        return;
    }
    if target.is_null() || source.is_null() {
        return;
    }
    sourceID = (*source).ID + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        return;
    }
    spreadReadIDs(sourceArray, sourceLength, target, graph);
}

#[no_mangle]
pub unsafe extern "C" fn getNodeToReadMappings(mut graph: *mut Graph) -> *mut *mut ShortReadMarker {
    return (*graph).nodeReads;
}

#[no_mangle]
pub unsafe extern "C" fn getShortReadMarkerID(mut marker: *mut ShortReadMarker) -> IDnum {
    return (*marker).readID;
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn getShortReadMarkerOffset(mut marker: *mut ShortReadMarker) -> ShortLength {
    return (*marker).offset;
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn setShortReadMarkerOffset(
    mut marker: *mut ShortReadMarker,
    mut offset: ShortLength,
) {
    (*marker).offset = offset;
}

#[no_mangle]
pub unsafe extern "C" fn getNodeReadCounts(mut graph: *mut Graph) -> *mut IDnum {
    return (*graph).nodeReadCounts;
}

#[no_mangle]
pub unsafe extern "C" fn getWordLength(mut graph: *mut Graph) -> ::core::ffi::c_int {
    return (*graph).wordLength;
}

#[no_mangle]
pub unsafe extern "C" fn getNodeReads(
    mut node: *mut Node,
    mut graph: *mut Graph,
) -> *mut ShortReadMarker {
    let mut id: IDnum = (*node).ID + (*graph).nodeCount;
    return *(*graph).nodeReads.offset(id as isize);
}

#[no_mangle]
pub unsafe extern "C" fn getNodeReadCount(mut node: *mut Node, mut graph: *mut Graph) -> IDnum {
    let mut id: IDnum = (*node).ID + (*graph).nodeCount;
    return *(*graph).nodeReadCounts.offset(id as isize);
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn getShortReadMarkerPosition(
    mut marker: *mut ShortReadMarker,
) -> Coordinate {
    return (*marker).position as Coordinate;
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn setShortReadMarkerPosition(
    mut marker: *mut ShortReadMarker,
    mut position: Coordinate,
) {
    if position < -(100 as ::core::ffi::c_int) as Coordinate {
        return;
    }
    (*marker).position = position as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn getShortReadMarkerAtIndex(
    mut array: *mut ShortReadMarker,
    mut index: IDnum,
) -> *mut ShortReadMarker {
    return array.offset(index as isize) as *mut ShortReadMarker;
}

#[no_mangle]
pub unsafe extern "C" fn destroyGraph(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            destroyNode(node, graph);
        }
        index += 1;
    }
    if !(*graph).gapMarkers.is_null() {
        deactivateGapMarkers(graph);
    }
    free((*graph).nodes as *mut ::core::ffi::c_void);
    destroyRecycleBin(nodeMemory);
    destroyRecycleBin(arcMemory);
    destroyAllPassageMarkers();
    free((*graph).arcLookupTable as *mut ::core::ffi::c_void);
    free((*graph).nodeReads as *mut ::core::ffi::c_void);
    free((*graph).nodeReadCounts as *mut ::core::ffi::c_void);
    free(graph as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn setInsertLengths(
    mut graph: *mut Graph,
    mut cat: Category,
    mut insertLength: Coordinate,
    mut insertLength_std_dev: Coordinate,
) {
    (*graph).insertLengths[cat as usize] = insertLength;
    (*graph).insertLengths_var[cat as usize] =
        (insertLength_std_dev * insertLength_std_dev) as ::core::ffi::c_double;
}

#[no_mangle]
pub unsafe extern "C" fn getInsertLength(mut graph: *mut Graph, mut cat: Category) -> Coordinate {
    return (*graph).insertLengths[(cat as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize];
}

#[no_mangle]
pub unsafe extern "C" fn getInsertLength_var(
    mut graph: *mut Graph,
    mut cat: Category,
) -> ::core::ffi::c_double {
    return (*graph).insertLengths_var
        [(cat as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as usize];
}

#[no_mangle]
pub unsafe extern "C" fn activateGapMarkers(mut graph: *mut Graph) {
    (*graph).gapMarkers = callocOrExit3(
        ((*graph).nodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut GapMarker>() as size_t,
        b"GapMarker *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut GapMarker;
    gapMarkerMemory = newRecycleBin(::core::mem::size_of::<GapMarker>() as size_t, GAPBLOCKSIZE);
}

#[no_mangle]
pub unsafe extern "C" fn deactivateGapMarkers(mut graph: *mut Graph) {
    free((*graph).gapMarkers as *mut ::core::ffi::c_void);
    (*graph).gapMarkers = ::core::ptr::null_mut::<*mut GapMarker>();
    destroyRecycleBin(gapMarkerMemory);
    gapMarkerMemory = ::core::ptr::null_mut::<RecycleBin>();
}

unsafe extern "C" fn allocateGapMarker() -> *mut GapMarker {
    return allocatePointer(gapMarkerMemory) as *mut GapMarker;
}

#[no_mangle]
pub unsafe extern "C" fn appendGap(
    mut node: *mut Node,
    mut length: Coordinate,
    mut graph: *mut Graph,
) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut marker: *mut GapMarker = allocateGapMarker();
    let mut tmp: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    (*marker).length = length as IDnum;
    if nodeID > 0 as IDnum {
        (*marker).position = (*node).length;
        (*marker).next = *(*graph).gapMarkers.offset(nodeID as isize);
        let ref mut fresh31 = *(*graph).gapMarkers.offset(nodeID as isize);
        *fresh31 = marker;
    } else {
        tmp = *(*graph).gapMarkers.offset(-nodeID as isize);
        while !tmp.is_null() {
            (*tmp).position =
                ((*tmp).position as ::core::ffi::c_long + length as ::core::ffi::c_long) as IDnum;
            tmp = (*tmp).next;
        }
        (*marker).position = 0 as ::core::ffi::c_int as IDnum;
        (*marker).next = *(*graph).gapMarkers.offset(-nodeID as isize);
        let ref mut fresh32 = *(*graph).gapMarkers.offset(-nodeID as isize);
        *fresh32 = marker;
    }
    addBufferToDescriptor(node, length);
}

#[no_mangle]
pub unsafe extern "C" fn appendNodeGaps(
    mut destination: *mut Node,
    mut source: *mut Node,
    mut graph: *mut Graph,
) {
    let mut destinationID: IDnum = getNodeID(destination);
    let mut sourceID: IDnum = getNodeID(source);
    let mut marker: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    if (*graph).gapMarkers.is_null() {
        return;
    }
    if destinationID > 0 as IDnum && sourceID > 0 as IDnum {
        marker = *(*graph).gapMarkers.offset(sourceID as isize);
        while !marker.is_null() {
            (*marker).position =
                ((*marker).position as IDnum + (*destination).length as IDnum) as IDnum;
            marker = (*marker).next;
        }
    } else if destinationID > 0 as IDnum && sourceID < 0 as IDnum {
        sourceID = -sourceID;
        marker = *(*graph).gapMarkers.offset(sourceID as isize);
        while !marker.is_null() {
            (*marker).position =
                (*source).length + (*destination).length - (*marker).position - (*marker).length;
            marker = (*marker).next;
        }
    } else if destinationID < 0 as IDnum && sourceID > 0 as IDnum {
        destinationID = -destinationID;
        marker = *(*graph).gapMarkers.offset(destinationID as isize);
        while !marker.is_null() {
            (*marker).position = ((*marker).position as IDnum + (*source).length as IDnum) as IDnum;
            marker = (*marker).next;
        }
        marker = *(*graph).gapMarkers.offset(sourceID as isize);
        while !marker.is_null() {
            (*marker).position = (*source).length - (*marker).position - (*marker).length;
            marker = (*marker).next;
        }
    } else {
        destinationID = -destinationID;
        sourceID = -sourceID;
        marker = *(*graph).gapMarkers.offset(destinationID as isize);
        while !marker.is_null() {
            (*marker).position = ((*marker).position as IDnum + (*source).length as IDnum) as IDnum;
            marker = (*marker).next;
        }
    }
    if (*(*graph).gapMarkers.offset(destinationID as isize)).is_null() {
        let ref mut fresh33 = *(*graph).gapMarkers.offset(destinationID as isize);
        *fresh33 = *(*graph).gapMarkers.offset(sourceID as isize);
    } else {
        marker = *(*graph).gapMarkers.offset(destinationID as isize);
        while !(*marker).next.is_null() {
            marker = (*marker).next;
        }
        (*marker).next = *(*graph).gapMarkers.offset(sourceID as isize);
    }
    let ref mut fresh34 = *(*graph).gapMarkers.offset(sourceID as isize);
    *fresh34 = ::core::ptr::null_mut::<GapMarker>();
}

#[no_mangle]
pub unsafe extern "C" fn getGap(mut node: *mut Node, mut graph: *mut Graph) -> *mut GapMarker {
    let mut nodeID: IDnum = getNodeID(node);
    if (*graph).gapMarkers.is_null() {
        return ::core::ptr::null_mut::<GapMarker>();
    }
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    return *(*graph).gapMarkers.offset(nodeID as isize);
}

#[no_mangle]
pub unsafe extern "C" fn getNextGap(mut marker: *mut GapMarker) -> *mut GapMarker {
    return (*marker).next;
}

#[no_mangle]
pub unsafe extern "C" fn getGapStart(mut marker: *mut GapMarker) -> Coordinate {
    return (*marker).position as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn getGapFinish(mut marker: *mut GapMarker) -> Coordinate {
    return ((*marker).position + (*marker).length) as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn reallocateNodeDescriptor(mut node: *mut Node, mut length: Coordinate) {
    let mut arrayLength: Coordinate = 0;
    let mut index: Coordinate = 0;
    let mut shift: Coordinate = 0;
    let mut twin: *mut Node = (*node).twinNode;
    let mut array: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut nucleotide: Nucleotide = 0;
    if length < (*node).length as Coordinate {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Sum of node lengths smaller than first!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    shift = length - (*node).length as Coordinate;
    arrayLength = length / 4 as Coordinate;
    if length % 4 as Coordinate != 0 {
        arrayLength += 1;
    }
    (*node).descriptor = reallocOrExit4(
        (*node).descriptor as *mut ::core::ffi::c_void,
        arrayLength as size_t,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    array = callocOrExit3(
        arrayLength as size_t,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = ((*node).length - 1 as IDnum) as Coordinate;
    while index >= 0 as Coordinate {
        nucleotide = getNucleotideInDescriptor((*twin).descriptor, index);
        writeNucleotideInDescriptor(nucleotide, array, index + shift);
        index -= 1;
    }
    free((*twin).descriptor as *mut ::core::ffi::c_void);
    (*twin).descriptor = array;
}

#[no_mangle]
pub unsafe extern "C" fn doubleStrandedGraph(mut graph: *mut Graph) -> boolean {
    return (*graph).double_stranded;
}

pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;
