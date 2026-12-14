// Rust translation of Velvet src/graphReConstruction.c. See LICENSE.txt and CREDITS.txt.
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
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn getNodeInGraph(graph: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn incrementReadStartCount(node: *mut Node, graph: *mut Graph);
    fn addReadStart(
        node: *mut Node,
        seqID: IDnum,
        position: Coordinate,
        graph: *mut Graph,
        offset: Coordinate,
    );
    fn blurLastShortReadMarker(node: *mut Node, graph: *mut Graph);
    #[cfg(not(feature = "single-coverage"))]
    fn incrementVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(feature = "single-coverage")]
    fn incrementVirtualCoverage(node: *mut Node, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn incrementOriginalVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    fn setSingleNodeStatus(node: *mut Node, status: boolean);
    fn getNodeStatus(node: *mut Node) -> boolean;
    fn createArc(origin: *mut Node, destination: *mut Node, graph: *mut Graph) -> *mut Arc;
    fn nodeCount(graph: *mut Graph) -> IDnum;
    fn getWordLength(graph: *mut Graph) -> ::core::ffi::c_int;
    fn doubleStrandedGraph(graph: *mut Graph) -> boolean;
    fn resetNodeStatus(graph: *mut Graph);
    fn readPreGraphFile(
        preGraphFilename: *mut ::core::ffi::c_char,
        double_strand: *mut boolean,
    ) -> *mut Graph;
    fn readConnectedGraphFile(
        connectedGraphFilename: *mut ::core::ffi::c_char,
        double_strand: *mut boolean,
    ) -> *mut Graph;
    fn activateReadStarts(graph: *mut Graph);
    fn readStartsAreActivated(graph: *mut Graph) -> boolean;
    fn createNodeReadStartArrays(graph: *mut Graph);
    fn orderNodeReadStartArrays(graph: *mut Graph);
    fn newPassageMarker(
        seqID: IDnum,
        start: Coordinate,
        finish: Coordinate,
        startOffset: Coordinate,
        finishOffset: Coordinate,
    ) -> PassageMarkerI;
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn setPassageMarkerFinish(marker: PassageMarkerI, finish: Coordinate);
    fn setFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn connectPassageMarkers(previous: PassageMarkerI, next: PassageMarkerI, graph: *mut Graph);
    fn isSecondInPair(reads: *mut ReadSet, index: IDnum) -> boolean;
    fn getLength(tString: *mut TightString) -> IDnum;
    fn getNucleotide(nucleotideIndex: Coordinate, tString: *mut TightString) -> Nucleotide;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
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
    fn pushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide);
    fn compareKmers(k1: *mut Kmer, k2: *mut Kmer) -> ::core::ffi::c_int;
    fn reversePushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide);
    fn clearKmer(kmer: *mut Kmer);
    fn newKmerOccurenceTable(
        accelerationBits: ::core::ffi::c_short,
        wordLength: ::core::ffi::c_int,
    ) -> *mut KmerOccurenceTable;
    fn allocateKmerOccurences(kmerCount: IDnum, table: *mut KmerOccurenceTable);
    fn recordKmerOccurence(
        kmer: *mut Kmer,
        nodeID: IDnum,
        position: Coordinate,
        table: *mut KmerOccurenceTable,
    );
    fn sortKmerOccurenceTable(table: *mut KmerOccurenceTable);
    fn findKmerInKmerOccurenceTable(
        kmer: *mut Kmer,
        table: *mut KmerOccurenceTable,
    ) -> *mut KmerOccurence;
    fn destroyKmerOccurenceTable(kmerTable: *mut KmerOccurenceTable);
    fn getKmerOccurenceNodeID(occurence: *mut KmerOccurence) -> IDnum;
    fn getKmerOccurencePosition(occurence: *mut KmerOccurence) -> Coordinate;
    fn getAnnotSequenceID(annot: *mut Annotation) -> IDnum;
    fn getStart(annot: *mut Annotation) -> Coordinate;
    fn getPosition(annot: *mut Annotation) -> Coordinate;
    fn getAnnotationLength(annot: *mut Annotation) -> Coordinate;
    fn getNextAnnotation(annot: *mut Annotation) -> *mut Annotation;
    fn getAnnotationInArray(annot: *mut Annotation, index: Coordinate) -> *mut Annotation;
    fn getAnnotationCount(rdmap: *mut RoadMap) -> IDnum;
    fn getRoadMapInArray(array: *mut RoadMapArray, index: IDnum) -> *mut RoadMap;
    fn importRoadMapArray(filename: *mut ::core::ffi::c_char) -> *mut RoadMapArray;
    fn destroyRoadMapArray(rdmap: *mut RoadMapArray);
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
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_init_lock(_: *mut omp_lock_t);
    fn omp_set_lock(_: *mut omp_lock_t);
    fn omp_unset_lock(_: *mut omp_lock_t);
    fn omp_test_lock(_: *mut omp_lock_t) -> ::core::ffi::c_int;
    fn getNodeID(node: *mut Node) -> IDnum;
    fn getNodeInGraph(graph: *mut Graph, nodeID: IDnum) -> *mut Node;
    fn getNodeLength(node: *mut Node) -> Coordinate;
    fn incrementReadStartCount(node: *mut Node, graph: *mut Graph);
    fn addReadStart(
        node: *mut Node,
        seqID: IDnum,
        position: Coordinate,
        graph: *mut Graph,
        offset: Coordinate,
    );
    fn blurLastShortReadMarker(node: *mut Node, graph: *mut Graph);
    #[cfg(not(feature = "single-coverage"))]
    fn incrementVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    #[cfg(feature = "single-coverage")]
    fn incrementVirtualCoverage(node: *mut Node, coverage: Coordinate);
    #[cfg(not(feature = "single-coverage"))]
    fn incrementOriginalVirtualCoverage(node: *mut Node, category: Category, coverage: Coordinate);
    fn createArc(origin: *mut Node, destination: *mut Node, graph: *mut Graph) -> *mut Arc;
    fn nodeCount(graph: *mut Graph) -> IDnum;
    fn getWordLength(graph: *mut Graph) -> ::core::ffi::c_int;
    fn doubleStrandedGraph(graph: *mut Graph) -> boolean;
    fn resetNodeStatus(graph: *mut Graph);
    fn readPreGraphFile(
        preGraphFilename: *mut ::core::ffi::c_char,
        double_strand: *mut boolean,
    ) -> *mut Graph;
    fn readConnectedGraphFile(
        connectedGraphFilename: *mut ::core::ffi::c_char,
        double_strand: *mut boolean,
    ) -> *mut Graph;
    fn activateReadStarts(graph: *mut Graph);
    fn readStartsAreActivated(graph: *mut Graph) -> boolean;
    fn createNodeReadStartArrays(graph: *mut Graph);
    fn orderNodeReadStartArrays(graph: *mut Graph);
    fn newPassageMarker(
        seqID: IDnum,
        start: Coordinate,
        finish: Coordinate,
        startOffset: Coordinate,
        finishOffset: Coordinate,
    ) -> PassageMarkerI;
    fn transposePassageMarker(marker: PassageMarkerI, destination: *mut Node);
    fn setPassageMarkerFinish(marker: PassageMarkerI, finish: Coordinate);
    fn setFinishOffset(marker: PassageMarkerI, offset: Coordinate);
    fn connectPassageMarkers(previous: PassageMarkerI, next: PassageMarkerI, graph: *mut Graph);
    fn isSecondInPair(reads: *mut ReadSet, index: IDnum) -> boolean;
    fn getLength(tString: *mut TightString) -> IDnum;
    fn getNucleotide(nucleotideIndex: Coordinate, tString: *mut TightString) -> Nucleotide;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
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
    fn pushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide);
    fn compareKmers(k1: *mut Kmer, k2: *mut Kmer) -> ::core::ffi::c_int;
    fn reversePushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide);
    fn clearKmer(kmer: *mut Kmer);
    fn newKmerOccurenceTable(
        accelerationBits: ::core::ffi::c_short,
        wordLength: ::core::ffi::c_int,
    ) -> *mut KmerOccurenceTable;
    fn allocateKmerOccurences(kmerCount: IDnum, table: *mut KmerOccurenceTable);
    fn recordKmerOccurence(
        kmer: *mut Kmer,
        nodeID: IDnum,
        position: Coordinate,
        table: *mut KmerOccurenceTable,
    );
    fn sortKmerOccurenceTable(table: *mut KmerOccurenceTable);
    fn findKmerInKmerOccurenceTable(
        kmer: *mut Kmer,
        table: *mut KmerOccurenceTable,
    ) -> *mut KmerOccurence;
    fn destroyKmerOccurenceTable(kmerTable: *mut KmerOccurenceTable);
    fn getKmerOccurenceNodeID(occurence: *mut KmerOccurence) -> IDnum;
    fn getKmerOccurencePosition(occurence: *mut KmerOccurence) -> Coordinate;
    fn getAnnotSequenceID(annot: *mut Annotation) -> IDnum;
    fn getStart(annot: *mut Annotation) -> Coordinate;
    fn getPosition(annot: *mut Annotation) -> Coordinate;
    fn getAnnotationLength(annot: *mut Annotation) -> Coordinate;
    fn getNextAnnotation(annot: *mut Annotation) -> *mut Annotation;
    fn getAnnotationInArray(annot: *mut Annotation, index: Coordinate) -> *mut Annotation;
    fn getAnnotationCount(rdmap: *mut RoadMap) -> IDnum;
    fn getRoadMapInArray(array: *mut RoadMapArray, index: IDnum) -> *mut RoadMap;
    fn importRoadMapArray(filename: *mut ::core::ffi::c_char) -> *mut RoadMapArray;
    fn destroyRoadMapArray(rdmap: *mut RoadMapArray);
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

pub type __time_t = ::core::ffi::c_long;

pub type __suseconds_t = ::core::ffi::c_long;

pub type int8_t = __int8_t;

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

pub type uint64_t = __uint64_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub use crate::src::globals::ArrayIdx;

pub use crate::src::kmer_h::{kmer_st, Kmer};

pub type Codon = ::core::ffi::c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub type KmerOccurence = kmerOccurence_st;

pub type KmerOccurenceTable = kmerOccurenceTable_st;

pub type Annotation = annotation_st;

pub type RoadMap = roadmap_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct roadMapArray_st {
    pub array: *mut RoadMap,
    pub annotations: *mut Annotation,
    pub length: IDnum,
    pub WORDLENGTH: ::core::ffi::c_int,
    pub double_strand: boolean,
    pub referenceCount: IDnum,
}

pub type RoadMapArray = roadMapArray_st;

pub type Arc = arc_st;

pub type Node = node_st;

pub type Graph = graph_st;

pub type PassageMarkerI = ArrayIdx;

pub type RecycleBin = recycleBin_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct smallNodeList_st {
    pub node: *mut Node,
    pub next: *mut SmallNodeList,
}

pub type SmallNodeList = smallNodeList_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct referenceMapping_st {
    pub referenceStart: IDnum,
    pub nodeStart: IDnum,
    pub length: IDnum,
    pub referenceID: IDnum,
    pub nodeID: IDnum,
}

pub type ReferenceMapping = referenceMapping_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct nodeMask_st {
    pub nodeID: IDnum,
    pub start: IDnum,
    pub finish: IDnum,
}

pub type NodeMask = nodeMask_st;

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

pub const SHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__;

pub const USHRT_MAX: ::core::ffi::c_int =
    __SHRT_MAX__ * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;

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

pub const ADENINE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const CYTOSINE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const GUANINE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const THYMINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
static mut nodeLocks: *mut omp_lock_t = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;

#[cfg(feature = "openmp")]
unsafe extern "C" fn createNodeLocks(mut graph: *mut Graph) {
    let mut nbNodes: IDnum = 0;
    let mut nodeIndex: IDnum = 0;
    nbNodes = nodeCount(graph) + 1 as IDnum;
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
unsafe extern "C" fn lockNode(mut node: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    omp_set_lock(nodeLocks.offset(nodeID as isize));
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn lockTwoNodes(mut node: *mut Node, mut node2: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut node2ID: IDnum = getNodeID(node2);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    if node2ID < 0 as IDnum {
        node2ID = -node2ID;
    }
    if nodeID == node2ID {
        return;
    }
    if nodeID < node2ID {
        omp_set_lock(nodeLocks.offset(node2ID as isize));
    } else if omp_test_lock(nodeLocks.offset(node2ID as isize)) == 0 {
        omp_unset_lock(nodeLocks.offset(nodeID as isize));
        omp_set_lock(nodeLocks.offset(node2ID as isize));
        omp_set_lock(nodeLocks.offset(nodeID as isize));
    }
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn unLockTwoNodes(mut node: *mut Node, mut node2: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut node2ID: IDnum = getNodeID(node2);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    if node2ID < 0 as IDnum {
        node2ID = -node2ID;
    }
    omp_unset_lock(nodeLocks.offset(nodeID as isize));
    if nodeID != node2ID {
        omp_unset_lock(nodeLocks.offset(node2ID as isize));
    }
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn unLockNode(mut node: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    omp_unset_lock(nodeLocks.offset(nodeID as isize));
}

static mut smallNodeListMemory: *mut RecycleBin =
    ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

pub const BLOCKSIZE: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
unsafe extern "C" fn initSmallNodeListMemory() {
    let mut n: ::core::ffi::c_int = omp_get_max_threads();
    crate::omp::critical(|| {
        if smallNodeListMemory.is_null() {
            smallNodeListMemory = newRecycleBinArray(
                n as ::core::ffi::c_uint,
                ::core::mem::size_of::<SmallNodeList>() as size_t,
                BLOCKSIZE,
            );
        }
    });
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn allocateSmallNodeList() -> *mut SmallNodeList {
    if smallNodeListMemory.is_null() {
        smallNodeListMemory =
            newRecycleBin(::core::mem::size_of::<SmallNodeList>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(smallNodeListMemory) as *mut SmallNodeList;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn allocateSmallNodeList() -> *mut SmallNodeList {
    return allocatePointer(getRecycleBinInArray(
        smallNodeListMemory,
        omp_get_thread_num(),
    )) as *mut SmallNodeList;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn deallocateSmallNodeList(mut smallNodeList: *mut SmallNodeList) {
    deallocatePointer(
        smallNodeListMemory,
        smallNodeList as *mut ::core::ffi::c_void,
    );
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn deallocateSmallNodeList(mut smallNodeList: *mut SmallNodeList) {
    deallocatePointer(
        getRecycleBinInArray(smallNodeListMemory, omp_get_thread_num()),
        smallNodeList as *mut ::core::ffi::c_void,
    );
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn destroySmallNodeListMemmory() {
    if !smallNodeListMemory.is_null() {
        destroyRecycleBin(smallNodeListMemory);
        smallNodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn destroySmallNodeListMemmory() {
    if !smallNodeListMemory.is_null() {
        destroyRecycleBinArray(smallNodeListMemory);
        smallNodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    }
}

#[cfg(not(feature = "openmp"))]
#[inline]
unsafe extern "C" fn memorizeNode(mut node: *mut Node, mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = allocateSmallNodeList();
    (*list).node = node;
    (*list).next = *nodePile;
    *nodePile = list;
    setSingleNodeStatus(node, true_0 as boolean);
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn memorizeNode(mut node: *mut Node, mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = allocateSmallNodeList();
    (*list).node = node;
    (*list).next = *nodePile;
    *nodePile = list;
}

#[cfg(not(feature = "openmp"))]
#[inline]
unsafe extern "C" fn isNodeMemorized(
    mut node: *mut Node,
    mut nodePile: *mut SmallNodeList,
) -> boolean {
    return getNodeStatus(node);
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn isNodeMemorized(
    mut node: *mut Node,
    mut nodePile: *mut SmallNodeList,
) -> boolean {
    let mut list: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    list = nodePile;
    while !list.is_null() {
        if (*list).node == node {
            return true_0 as boolean;
        }
        list = (*list).next;
    }
    return false_0 as boolean;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn unMemorizeNodes(mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    while !(*nodePile).is_null() {
        list = *nodePile;
        *nodePile = (*list).next;
        setSingleNodeStatus((*list).node, false_0 as boolean);
        deallocateSmallNodeList(list);
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn unMemorizeNodes(mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    while !(*nodePile).is_null() {
        list = *nodePile;
        *nodePile = (*list).next;
        deallocateSmallNodeList(list);
    }
}

unsafe extern "C" fn countMappings(mut preGraphFilename: *mut ::core::ffi::c_char) -> IDnum {
    let mut file: *mut FILE = fopen(
        preGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut count: IDnum = 0 as IDnum;
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'S' as i32 {
            break;
        }
    }
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'S' as i32 {
            count += 1;
        }
    }
    fclose(file);
    return count;
}

unsafe extern "C" fn recordReferenceMappings(
    mut preGraphFilename: *mut ::core::ffi::c_char,
    mut arrayLength: IDnum,
) -> *mut ReferenceMapping {
    let mut mappings: *mut ReferenceMapping = callocOrExit3(
        arrayLength as size_t,
        ::core::mem::size_of::<ReferenceMapping>() as size_t,
        b"ReferenceMapping\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ReferenceMapping;
    let mut file: *mut FILE = fopen(
        preGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut current: *mut ReferenceMapping = mappings;
    let mut referenceID: IDnum = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut coord1: ::core::ffi::c_longlong = 0;
    let mut coord2: ::core::ffi::c_longlong = 0;
    let mut coord3: ::core::ffi::c_longlong = 0;
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'S' as i32 {
            break;
        }
    }
    sscanf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"SEQ\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
    );
    referenceID = long_var as IDnum;
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != 'S' as i32 {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%li\t%lli\t%lli\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut coord1,
                &raw mut coord2,
                &raw mut coord3,
            );
            (*current).referenceID = referenceID;
            (*current).nodeID = long_var as IDnum;
            (*current).nodeStart = coord1 as IDnum;
            (*current).referenceStart = coord2 as IDnum;
            (*current).length = coord3 as IDnum;
            current = current.offset(1);
        } else {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"SEQ\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
            );
            referenceID = long_var as IDnum;
        }
    }
    fclose(file);
    return mappings;
}

unsafe extern "C" fn compareRefMaps(
    mut ptrA: *const ::core::ffi::c_void,
    mut ptrB: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut ReferenceMapping = ptrA as *mut ReferenceMapping;
    let mut B: *mut ReferenceMapping = ptrB as *mut ReferenceMapping;
    if (*A).referenceID > (*B).referenceID {
        return 1 as ::core::ffi::c_int;
    } else if (*A).referenceID < (*B).referenceID {
        return -(1 as ::core::ffi::c_int);
    } else if (*A).referenceStart >= (*B).referenceStart + (*B).length {
        return 1 as ::core::ffi::c_int;
    } else if (*A).referenceStart + (*A).length <= (*B).referenceStart {
        return -(1 as ::core::ffi::c_int);
    } else {
        return 0 as ::core::ffi::c_int;
    };
}

unsafe extern "C" fn computeReferenceMappings(
    mut preGraphFilename: *mut ::core::ffi::c_char,
    mut reads: *mut ReadSet,
    mut referenceMappingLength: *mut Coordinate,
    mut referenceCount: *mut IDnum,
) -> *mut ReferenceMapping {
    let mut index: IDnum = 0;
    let mut referenceMappings: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount
        && *(*reads).categories.offset(index as isize) as ::core::ffi::c_int
            == 2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int
    {
        *referenceCount += 1;
        index += 1;
    }
    if *referenceCount == 0 as IDnum {
        *referenceMappingLength = 0 as Coordinate;
        return ::core::ptr::null_mut::<ReferenceMapping>();
    }
    *referenceMappingLength = countMappings(preGraphFilename) as Coordinate;
    if *referenceMappingLength == 0 as Coordinate {
        return ::core::ptr::null_mut::<ReferenceMapping>();
    }
    referenceMappings = recordReferenceMappings(preGraphFilename, *referenceMappingLength as IDnum);
    qsort(
        referenceMappings as *mut ::core::ffi::c_void,
        *referenceMappingLength as size_t,
        ::core::mem::size_of::<ReferenceMapping>() as size_t,
        Some(
            compareRefMaps
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    return referenceMappings;
}

unsafe extern "C" fn findReferenceMapping(
    mut seqID: IDnum,
    mut refCoord: Coordinate,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
) -> *mut ReferenceMapping {
    let mut positive_seqID: IDnum = 0;
    let mut leftIndex: Coordinate = 0 as Coordinate;
    let mut rightIndex: Coordinate = referenceMappingCount - 1 as Coordinate;
    let mut middleIndex: Coordinate = 0;
    let mut refMap: ReferenceMapping = ReferenceMapping {
        referenceStart: 0,
        nodeStart: 0,
        length: 0,
        referenceID: 0,
        nodeID: 0,
    };
    let mut comparison: ::core::ffi::c_int = 0;
    if seqID > 0 as IDnum {
        positive_seqID = seqID;
    } else {
        positive_seqID = -seqID;
    }
    refMap.referenceID = positive_seqID;
    refMap.referenceStart = refCoord as IDnum;
    refMap.length = 1 as ::core::ffi::c_int as IDnum;
    refMap.nodeStart = 0 as ::core::ffi::c_int as IDnum;
    refMap.nodeID = 0 as ::core::ffi::c_int as IDnum;
    if compareRefMaps(
        referenceMappings.offset(leftIndex as isize) as *mut ReferenceMapping
            as *const ::core::ffi::c_void,
        &raw mut refMap as *const ::core::ffi::c_void,
    ) == 0 as ::core::ffi::c_int
    {
        return referenceMappings.offset(leftIndex as isize) as *mut ReferenceMapping;
    }
    if compareRefMaps(
        referenceMappings.offset(rightIndex as isize) as *mut ReferenceMapping
            as *const ::core::ffi::c_void,
        &raw mut refMap as *const ::core::ffi::c_void,
    ) == 0 as ::core::ffi::c_int
    {
        return referenceMappings.offset(rightIndex as isize) as *mut ReferenceMapping;
    }
    loop {
        middleIndex = (rightIndex + leftIndex) / 2 as Coordinate;
        comparison = compareRefMaps(
            referenceMappings.offset(middleIndex as isize) as *mut ReferenceMapping
                as *const ::core::ffi::c_void,
            &raw mut refMap as *const ::core::ffi::c_void,
        );
        if leftIndex >= rightIndex {
            return ::core::ptr::null_mut::<ReferenceMapping>();
        } else if comparison == 0 as ::core::ffi::c_int {
            return referenceMappings.offset(middleIndex as isize) as *mut ReferenceMapping;
        } else if leftIndex == middleIndex {
            return ::core::ptr::null_mut::<ReferenceMapping>();
        } else if comparison > 0 as ::core::ffi::c_int {
            rightIndex = middleIndex;
        } else {
            leftIndex = middleIndex;
        }
    }
}

unsafe extern "C" fn compareNodeMasks(
    mut ptrA: *const ::core::ffi::c_void,
    mut ptrB: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut NodeMask = ptrA as *mut NodeMask;
    let mut B: *mut NodeMask = ptrB as *mut NodeMask;
    if (*A).nodeID < (*B).nodeID {
        return -(1 as ::core::ffi::c_int);
    } else if (*A).nodeID > (*B).nodeID {
        return 1 as ::core::ffi::c_int;
    } else if (*A).start < (*B).start {
        return -(1 as ::core::ffi::c_int);
    } else if (*A).start > (*B).start {
        return 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int;
    };
}

unsafe extern "C" fn computeNodeMasks(
    mut referenceMappings: *mut ReferenceMapping,
    mut arrayLength: Coordinate,
    mut graph: *mut Graph,
) -> *mut NodeMask {
    let mut nodeMasks: *mut NodeMask = ::core::ptr::null_mut::<NodeMask>();
    let mut currentMask: *mut NodeMask = ::core::ptr::null_mut::<NodeMask>();
    let mut currentMapping: *mut ReferenceMapping = referenceMappings;
    let mut index: Coordinate = 0;
    if referenceMappings.is_null() {
        return ::core::ptr::null_mut::<NodeMask>();
    }
    nodeMasks = callocOrExit3(
        arrayLength as size_t,
        ::core::mem::size_of::<NodeMask>() as size_t,
        b"NodeMask\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut NodeMask;
    currentMask = nodeMasks;
    index = 0 as Coordinate;
    while index < arrayLength {
        if (*currentMapping).nodeID > 0 as IDnum {
            (*currentMask).nodeID = (*currentMapping).nodeID;
        } else {
            (*currentMask).nodeID = -(*currentMapping).nodeID;
        }
        (*currentMask).start = (*currentMapping).nodeStart;
        (*currentMask).finish = (*currentMapping).nodeStart + (*currentMapping).length;
        currentMask = currentMask.offset(1);
        currentMapping = currentMapping.offset(1);
        index += 1;
    }
    qsort(
        nodeMasks as *mut ::core::ffi::c_void,
        arrayLength as size_t,
        ::core::mem::size_of::<NodeMask>() as size_t,
        Some(
            compareNodeMasks
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    return nodeMasks;
}

unsafe extern "C" fn referenceGraphKmers(
    mut preGraphFilename: *mut ::core::ffi::c_char,
    mut accelerationBits: ::core::ffi::c_short,
    mut graph: *mut Graph,
    mut double_strand: boolean,
    mut nodeMasks: *mut NodeMask,
    mut nodeMaskCount: Coordinate,
) -> *mut KmerOccurenceTable {
    let mut file: *mut FILE = fopen(
        preGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let maxline: ::core::ffi::c_int = MAXLINE;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = 0;
    let mut wordLength: ::core::ffi::c_int = 0;
    let mut lineLength: Coordinate = 0;
    let mut kmerCount: Coordinate = 0;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut kmerTable: *mut KmerOccurenceTable = ::core::ptr::null_mut::<KmerOccurenceTable>();
    let mut index: IDnum = 0;
    let mut nodeID: IDnum = 0 as IDnum;
    let mut nucleotide: Nucleotide = 0;
    let mut nodeMask: *mut NodeMask = nodeMasks;
    let mut nodeMaskIndex: Coordinate = 0 as Coordinate;
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            preGraphFilename,
        );
    }
    velvetLog(
        b"Scanning pre-graph file %s for k-mers\n\0" as *const u8 as *const ::core::ffi::c_char,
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
        b"%*i\t%*i\t%i\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut wordLength,
    );
    kmerTable = newKmerOccurenceTable(accelerationBits, wordLength);
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    kmerCount = 0 as Coordinate;
    while line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'N' as i32 {
        lineLength = 0 as Coordinate;
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != EOF && c as ::core::ffi::c_int != '\n' as i32) {
                break;
            }
            lineLength += 1;
        }
        kmerCount = (kmerCount as ::core::ffi::c_long
            + (lineLength - wordLength as Coordinate + 1 as Coordinate) as ::core::ffi::c_long)
            as Coordinate;
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            break;
        }
    }
    velvetLog(
        b"%li kmers found\n\0" as *const u8 as *const ::core::ffi::c_char,
        kmerCount as ::core::ffi::c_long,
    );
    nodeMaskIndex = 0 as Coordinate;
    while nodeMaskIndex < nodeMaskCount {
        kmerCount = (kmerCount as ::core::ffi::c_long
            - ((*nodeMasks.offset(nodeMaskIndex as isize)).finish
                - (*nodeMasks.offset(nodeMaskIndex as isize)).start)
                as ::core::ffi::c_long) as Coordinate;
        nodeMaskIndex += 1;
    }
    nodeMaskIndex = 0 as Coordinate;
    fclose(file);
    allocateKmerOccurences(kmerCount as IDnum, kmerTable);
    file = fopen(
        preGraphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            preGraphFilename,
        );
    }
    if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
        );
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
        clearKmer(&raw mut word);
        clearKmer(&raw mut antiWord);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < wordLength as IDnum - 1 as IDnum {
            c = getc(file) as ::core::ffi::c_char;
            if c as ::core::ffi::c_int == 'A' as i32 {
                nucleotide = ADENINE as Nucleotide;
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                nucleotide = CYTOSINE as Nucleotide;
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                nucleotide = GUANINE as Nucleotide;
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                nucleotide = THYMINE as Nucleotide;
            } else if c as ::core::ffi::c_int == '\n' as i32 {
                exitErrorf(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    b"PreGraph file incomplete\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                nucleotide = ADENINE as Nucleotide;
            }
            pushNucleotide(&raw mut word, nucleotide);
            if double_strand != 0 {
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
            }
            index += 1;
        }
        index = 0 as ::core::ffi::c_int as IDnum;
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c as ::core::ffi::c_int != '\n' as i32 && c as ::core::ffi::c_int != EOF) {
                break;
            }
            if c as ::core::ffi::c_int == 'A' as i32 {
                nucleotide = ADENINE as Nucleotide;
            } else if c as ::core::ffi::c_int == 'C' as i32 {
                nucleotide = CYTOSINE as Nucleotide;
            } else if c as ::core::ffi::c_int == 'G' as i32 {
                nucleotide = GUANINE as Nucleotide;
            } else if c as ::core::ffi::c_int == 'T' as i32 {
                nucleotide = THYMINE as Nucleotide;
            } else {
                nucleotide = ADENINE as Nucleotide;
            }
            pushNucleotide(&raw mut word, nucleotide);
            if double_strand != 0 {
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
            }
            if !nodeMask.is_null() {
                if (*nodeMask).nodeID < nodeID
                    || (*nodeMask).nodeID == nodeID && index >= (*nodeMask).finish
                {
                    nodeMaskIndex += 1;
                    if nodeMaskIndex == nodeMaskCount {
                        nodeMask = ::core::ptr::null_mut::<NodeMask>();
                    } else {
                        nodeMask = nodeMask.offset(1);
                    }
                }
            }
            if !nodeMask.is_null() {
                if (*nodeMask).nodeID == nodeID
                    && index >= (*nodeMask).start
                    && index < (*nodeMask).finish
                {
                    index += 1;
                    continue;
                }
            }
            if double_strand == 0
                || compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int
            {
                recordKmerOccurence(&raw mut word, nodeID, index as Coordinate, kmerTable);
            } else {
                recordKmerOccurence(
                    &raw mut antiWord,
                    -nodeID,
                    getNodeLength(getNodeInGraph(graph, nodeID))
                        - 1 as Coordinate
                        - index as Coordinate,
                    kmerTable,
                );
            }
            index += 1;
        }
        if fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
            break;
        }
    }
    fclose(file);
    sortKmerOccurenceTable(kmerTable);
    return kmerTable;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn ghostThreadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: ::core::ffi::c_int = getWordLength(graph);
    let mut nucleotide: Nucleotide = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut reversed: boolean = 0;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    let mut annotation: *mut Annotation = annotations;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    if readTracking == 0
        && category as ::core::ffi::c_int % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        || category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES
    {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    if getLength(tString) > USHRT_MAX as IDnum {
        velvetLog(
            b"Short read of length %lli, longer than limit %i\n\0" as *const u8
                as *const ::core::ffi::c_char,
            getLength(tString) as ::core::ffi::c_longlong,
            SHRT_MAX,
        );
        velvetLog(
            b"You should better declare this sequence as long, because it genuinely is!\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        exit(1 as ::core::ffi::c_int);
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh6 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh6, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        previousNode = node;
        if !node.is_null() && isNodeMemorized(node, nodePile) == 0 {
            incrementReadStartCount(node, graph);
            memorizeNode(node, &raw mut nodePile);
        }
    }
    unMemorizeNodes(&raw mut nodePile);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn ghostThreadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: ::core::ffi::c_int = getWordLength(graph);
    let mut nucleotide: Nucleotide = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut reversed: boolean = 0;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    let mut annotation: *mut Annotation = annotations;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    if readTracking == 0
        && category as ::core::ffi::c_int % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        || category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES
    {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    if getLength(tString) > USHRT_MAX as IDnum {
        velvetLog(
            b"Short read of length %lli, longer than limit %i\n\0" as *const u8
                as *const ::core::ffi::c_char,
            getLength(tString) as ::core::ffi::c_longlong,
            SHRT_MAX,
        );
        velvetLog(
            b"You should better declare this sequence as long, because it genuinely is!\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        exit(1 as ::core::ffi::c_int);
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh6 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh6, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        previousNode = node;
        if !node.is_null() && isNodeMemorized(node, nodePile) == 0 {
            lockNode(node);
            incrementReadStartCount(node, graph);
            unLockNode(node);
            memorizeNode(node, &raw mut nodePile);
        }
    }
    unMemorizeNodes(&raw mut nodePile);
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn threadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: ::core::ffi::c_int = getWordLength(graph);
    let mut marker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut previousMarker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0 as Coordinate;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut annotation: *mut Annotation = annotations;
    let mut index: Coordinate = 0 as Coordinate;
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh7 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh7, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if category as ::core::ffi::c_int == REFERENCE {
            if !referenceMappings.is_null() {
                refMap =
                    findReferenceMapping(seqID, index, referenceMappings, referenceMappingCount);
            } else {
                refMap = ::core::ptr::null_mut::<ReferenceMapping>();
            }
            if !refMap.is_null() {
                node = getNodeInGraph(graph, (*refMap).nodeID);
                if (*refMap).nodeID > 0 as IDnum {
                    coord = (*refMap).nodeStart as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                } else {
                    coord = getNodeLength(node)
                        - (*refMap).nodeStart as Coordinate
                        - (*refMap).length as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
            }
        } else if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = (*refMap).nodeStart as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    } else {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (*refMap).length as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    }
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    } else {
                        coord = ((*refMap).nodeStart + (*refMap).length) as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    }
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                    coord = getKmerOccurencePosition(kmerOccurence);
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                    coord = getNodeLength(node)
                        - getKmerOccurencePosition(kmerOccurence)
                        - 1 as Coordinate;
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        if !node.is_null() {
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode == node && previousCoord == coord - 1 as Coordinate {
                if category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES {
                    setPassageMarkerFinish(marker, kmerIndex + 1 as Coordinate);
                    setFinishOffset(marker, getNodeLength(node) - coord - 1 as Coordinate);
                } else {
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                    }
                }
            } else {
                if category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES {
                    marker = newPassageMarker(
                        seqID,
                        kmerIndex,
                        kmerIndex + 1 as Coordinate,
                        coord,
                        getNodeLength(node) - coord - 1 as Coordinate,
                    );
                    transposePassageMarker(marker, node);
                    connectPassageMarkers(previousMarker, marker, graph);
                    previousMarker = marker;
                } else {
                    if readTracking != 0 {
                        if isNodeMemorized(node, nodePile) == 0 {
                            addReadStart(node, seqID, coord, graph, kmerIndex);
                            memorizeNode(node, &raw mut nodePile);
                        } else {
                            blurLastShortReadMarker(node, graph);
                        }
                    }
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                    }
                }
                if category as ::core::ffi::c_int != REFERENCE {
                    createArc(previousNode, node, graph);
                }
            }
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if readTracking as ::core::ffi::c_int != 0
        && (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) < CATEGORIES
    {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn threadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: ::core::ffi::c_int = getWordLength(graph);
    let mut marker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut previousMarker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0 as Coordinate;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut annotation: *mut Annotation = annotations;
    let mut index: Coordinate = 0 as Coordinate;
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh7 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh7, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if category as ::core::ffi::c_int == REFERENCE {
            if !referenceMappings.is_null() {
                refMap =
                    findReferenceMapping(seqID, index, referenceMappings, referenceMappingCount);
            } else {
                refMap = ::core::ptr::null_mut::<ReferenceMapping>();
            }
            if !refMap.is_null() {
                node = getNodeInGraph(graph, (*refMap).nodeID);
                if (*refMap).nodeID > 0 as IDnum {
                    coord = (*refMap).nodeStart as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                } else {
                    coord = getNodeLength(node)
                        - (*refMap).nodeStart as Coordinate
                        - (*refMap).length as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
            }
        } else if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = (*refMap).nodeStart as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    } else {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (*refMap).length as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    }
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    } else {
                        coord = ((*refMap).nodeStart + (*refMap).length) as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    }
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                    coord = getKmerOccurencePosition(kmerOccurence);
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                    coord = getNodeLength(node)
                        - getKmerOccurencePosition(kmerOccurence)
                        - 1 as Coordinate;
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        if !node.is_null() {
            lockNode(node);
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode == node && previousCoord == coord - 1 as Coordinate {
                if category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES {
                    setPassageMarkerFinish(marker, kmerIndex + 1 as Coordinate);
                    setFinishOffset(marker, getNodeLength(node) - coord - 1 as Coordinate);
                } else {
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                    }
                }
                unLockNode(node);
            } else {
                if category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES {
                    marker = newPassageMarker(
                        seqID,
                        kmerIndex,
                        kmerIndex + 1 as Coordinate,
                        coord,
                        getNodeLength(node) - coord - 1 as Coordinate,
                    );
                    transposePassageMarker(marker, node);
                    connectPassageMarkers(previousMarker, marker, graph);
                    previousMarker = marker;
                } else {
                    if readTracking != 0 {
                        if isNodeMemorized(node, nodePile) == 0 {
                            addReadStart(node, seqID, coord, graph, kmerIndex);
                            memorizeNode(node, &raw mut nodePile);
                        } else {
                            blurLastShortReadMarker(node, graph);
                        }
                    }
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as Category,
                            1 as Coordinate,
                        );
                    }
                }
                lockTwoNodes(node, previousNode);
                if category as ::core::ffi::c_int != REFERENCE {
                    createArc(previousNode, node, graph);
                }
                unLockTwoNodes(node, previousNode);
            }
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if readTracking as ::core::ffi::c_int != 0
        && (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) < CATEGORIES
    {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn fillUpGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut roadmapFilename: *mut ::core::ffi::c_char,
) {
    let mut readIndex: IDnum = 0;
    let mut roadmap: *mut RoadMapArray = ::core::ptr::null_mut::<RoadMapArray>();
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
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
    if !referenceMappings.is_null() {
        roadmap = importRoadMapArray(roadmapFilename);
        annotationOffset = callocOrExit3(
            (*reads).readCount as size_t,
            ::core::mem::size_of::<Coordinate>() as size_t,
            b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Coordinate;
        readIndex = 1 as ::core::ffi::c_int as IDnum;
        while readIndex < (*reads).readCount {
            *annotationOffset.offset(readIndex as isize) = *annotationOffset
                .offset((readIndex - 1 as IDnum) as isize)
                + getAnnotationCount(getRoadMapInArray(roadmap, readIndex - 1 as IDnum))
                    as Coordinate;
            readIndex += 1;
        }
    }
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    readIndex = refCount;
    while readIndex < (*reads).readCount {
        let mut annotations: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
        let mut annotationCount: IDnum = 0 as IDnum;
        let mut category: Category = 0;
        let mut second_in_pair: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Ghost Threading through reads %ld / %ld\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                readIndex as ::core::ffi::c_long,
                (*reads).readCount as ::core::ffi::c_long,
            );
        }
        category = *(*reads).categories.offset(readIndex as isize);
        second_in_pair = (*(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int
            & 1 as ::core::ffi::c_int
            != 0
            && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as boolean;
        if !referenceMappings.is_null() {
            annotationCount = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
            annotations = getAnnotationInArray(
                (*roadmap).annotations,
                *annotationOffset.offset(readIndex as isize),
            );
        }
        ghostThreadSequenceThroughGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category,
            readTracking,
            double_strand,
            referenceMappings,
            referenceMappingCount,
            refCount,
            annotations,
            annotationCount,
            second_in_pair,
        );
        readIndex += 1;
    }
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Ghost-Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    readIndex = 0 as ::core::ffi::c_int as IDnum;
    while readIndex < (*reads).readCount {
        let mut annotations_0: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
        let mut annotationCount_0: IDnum = 0 as IDnum;
        let mut category_0: Category = 0;
        let mut second_in_pair_0: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Threading through reads %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                readIndex as ::core::ffi::c_long,
                (*reads).readCount as ::core::ffi::c_long,
            );
        }
        category_0 = *(*reads).categories.offset(readIndex as isize);
        second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int
            % 2 as ::core::ffi::c_int
            != 0
            && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as boolean;
        if !referenceMappings.is_null() {
            annotationCount_0 = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
            annotations_0 = getAnnotationInArray(
                (*roadmap).annotations,
                *annotationOffset.offset(readIndex as isize),
            );
        }
        threadSequenceThroughGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category_0,
            readTracking,
            double_strand,
            referenceMappings,
            referenceMappingCount,
            refCount,
            annotations_0,
            annotationCount_0,
            second_in_pair_0,
        );
        readIndex += 1;
    }
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    if !referenceMappings.is_null() {
        destroyRoadMapArray(roadmap);
        free(annotationOffset as *mut ::core::ffi::c_void);
    }
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn fillUpGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut roadmapFilename: *mut ::core::ffi::c_char,
) {
    let mut readIndex: IDnum = 0;
    let mut roadmap: *mut RoadMapArray = ::core::ptr::null_mut::<RoadMapArray>();
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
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
    if !referenceMappings.is_null() {
        roadmap = importRoadMapArray(roadmapFilename);
        annotationOffset = callocOrExit3(
            (*reads).readCount as size_t,
            ::core::mem::size_of::<Coordinate>() as size_t,
            b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Coordinate;
        readIndex = 1 as ::core::ffi::c_int as IDnum;
        while readIndex < (*reads).readCount {
            *annotationOffset.offset(readIndex as isize) = *annotationOffset
                .offset((readIndex - 1 as IDnum) as isize)
                + getAnnotationCount(getRoadMapInArray(roadmap, readIndex - 1 as IDnum))
                    as Coordinate;
            readIndex += 1;
        }
    }
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    initSmallNodeListMemory();
    createNodeLocks(graph);
    crate::omp::for_each(
        refCount,
        (i64::from((*reads).readCount) - i64::from(refCount)).max(0),
        1,
        0 as u32,
        |readIndex| {
            let mut annotations: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
            let mut annotationCount: IDnum = 0 as IDnum;
            let mut category: Category = 0;
            let mut second_in_pair: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Ghost Threading through reads %ld / %ld\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    readIndex as ::core::ffi::c_long,
                    (*reads).readCount as ::core::ffi::c_long,
                );
            }
            category = *(*reads).categories.offset(readIndex as isize);
            second_in_pair = (*(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int
                & 1 as ::core::ffi::c_int
                != 0
                && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
                as ::core::ffi::c_int as boolean;
            if !referenceMappings.is_null() {
                annotationCount = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
                annotations = getAnnotationInArray(
                    (*roadmap).annotations,
                    *annotationOffset.offset(readIndex as isize),
                );
            }
            ghostThreadSequenceThroughGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category,
                readTracking,
                double_strand,
                referenceMappings,
                referenceMappingCount,
                refCount,
                annotations,
                annotationCount,
                second_in_pair,
            );
        },
    );
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Ghost-Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    let mut threads: ::core::ffi::c_int = omp_get_max_threads();
    if threads > 32 as ::core::ffi::c_int {
        threads = 32 as ::core::ffi::c_int;
    }
    crate::omp::for_each(
        0 as ::core::ffi::c_int as IDnum,
        (i64::from((*reads).readCount) - i64::from(0 as ::core::ffi::c_int as IDnum)).max(0),
        1,
        threads as u32,
        |readIndex| {
            let mut annotations_0: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
            let mut annotationCount_0: IDnum = 0 as IDnum;
            let mut category_0: Category = 0;
            let mut second_in_pair_0: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Threading through reads %li / %li\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    readIndex as ::core::ffi::c_long,
                    (*reads).readCount as ::core::ffi::c_long,
                );
            }
            category_0 = *(*reads).categories.offset(readIndex as isize);
            second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize)
                as ::core::ffi::c_int
                % 2 as ::core::ffi::c_int
                != 0
                && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
                as ::core::ffi::c_int as boolean;
            if !referenceMappings.is_null() {
                annotationCount_0 = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
                annotations_0 = getAnnotationInArray(
                    (*roadmap).annotations,
                    *annotationOffset.offset(readIndex as isize),
                );
            }
            threadSequenceThroughGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category_0,
                readTracking,
                double_strand,
                referenceMappings,
                referenceMappingCount,
                refCount,
                annotations_0,
                annotationCount_0,
                second_in_pair_0,
            );
        },
    );
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    free(nodeLocks as *mut ::core::ffi::c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    if !referenceMappings.is_null() {
        destroyRoadMapArray(roadmap);
        free(annotationOffset as *mut ::core::ffi::c_void);
    }
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

#[no_mangle]
pub unsafe extern "C" fn importPreGraph(
    mut preGraphFilename: *mut ::core::ffi::c_char,
    mut reads: *mut ReadSet,
    mut roadmapFilename: *mut ::core::ffi::c_char,
    mut readTracking: boolean,
    mut accelerationBits: ::core::ffi::c_short,
) -> *mut Graph {
    let mut double_strand: boolean = false_0 as boolean;
    let mut graph: *mut Graph = readPreGraphFile(preGraphFilename, &raw mut double_strand);
    let mut referenceMappingCount: Coordinate = 0 as Coordinate;
    let mut referenceCount: IDnum = 0 as IDnum;
    if nodeCount(graph) == 0 as IDnum {
        return graph;
    }
    let mut referenceMappings: *mut ReferenceMapping = computeReferenceMappings(
        preGraphFilename,
        reads,
        &raw mut referenceMappingCount,
        &raw mut referenceCount,
    );
    let mut nodeMasks: *mut NodeMask =
        computeNodeMasks(referenceMappings, referenceMappingCount, graph);
    let mut kmerTable: *mut KmerOccurenceTable = referenceGraphKmers(
        preGraphFilename,
        accelerationBits,
        graph,
        double_strand,
        nodeMasks,
        referenceMappingCount,
    );
    free(nodeMasks as *mut ::core::ffi::c_void);
    fillUpGraph(
        reads,
        kmerTable,
        graph,
        readTracking,
        double_strand,
        referenceMappings,
        referenceMappingCount,
        referenceCount,
        roadmapFilename,
    );
    free(referenceMappings as *mut ::core::ffi::c_void);
    return graph;
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn addReadsToGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: ::core::ffi::c_int = getWordLength(graph);
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut index: Coordinate = 0 as Coordinate;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh8 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh8, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        reversed = false_0 as boolean;
        if double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
        } else if second_in_pair == 0 {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
        } else {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
            reversed = true_0 as boolean;
        }
        if !kmerOccurence.is_null() {
            if reversed == 0 {
                node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                coord = getKmerOccurencePosition(kmerOccurence);
            } else {
                node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                coord =
                    getNodeLength(node) - getKmerOccurencePosition(kmerOccurence) - 1 as Coordinate;
            }
        } else {
            node = ::core::ptr::null_mut::<Node>();
            if !previousNode.is_null() {
                break;
            }
        }
        if !node.is_null() {
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode != node || previousCoord != coord - 1 as Coordinate {
                if isNodeMemorized(node, nodePile) == 0 {
                    addReadStart(node, seqID, coord, graph, kmerIndex);
                    memorizeNode(node, &raw mut nodePile);
                } else {
                    blurLastShortReadMarker(node, graph);
                }
            }
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) < CATEGORIES {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn addReadsToGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: ::core::ffi::c_int = getWordLength(graph);
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut index: Coordinate = 0 as Coordinate;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if category as ::core::ffi::c_int / 2 as ::core::ffi::c_int >= CATEGORIES {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh8 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh8, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as ::core::ffi::c_int != 0 || second_in_pair as ::core::ffi::c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        reversed = false_0 as boolean;
        if double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
        } else if second_in_pair == 0 {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
        } else {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
            reversed = true_0 as boolean;
        }
        if !kmerOccurence.is_null() {
            if reversed == 0 {
                node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                coord = getKmerOccurencePosition(kmerOccurence);
            } else {
                node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                coord =
                    getNodeLength(node) - getKmerOccurencePosition(kmerOccurence) - 1 as Coordinate;
            }
        } else {
            node = ::core::ptr::null_mut::<Node>();
            if !previousNode.is_null() {
                break;
            }
        }
        if !node.is_null() {
            lockNode(node);
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode != node || previousCoord != coord - 1 as Coordinate {
                if isNodeMemorized(node, nodePile) == 0 {
                    addReadStart(node, seqID, coord, graph, kmerIndex);
                    memorizeNode(node, &raw mut nodePile);
                } else {
                    blurLastShortReadMarker(node, graph);
                }
            }
            unLockNode(node);
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if (category as ::core::ffi::c_int / 2 as ::core::ffi::c_int) < CATEGORIES {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn fillUpConnectedGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
) {
    let mut refCount: IDnum = 0 as IDnum;
    let mut readIndex: IDnum = 0;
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
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    readIndex = refCount;
    while readIndex < (*reads).readCount {
        let mut category: Category = 0;
        let mut second_in_pair: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Ghost Threading through reads %ld / %ld\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                readIndex as ::core::ffi::c_long,
                (*reads).readCount as ::core::ffi::c_long,
            );
        }
        category = *(*reads).categories.offset(readIndex as isize);
        second_in_pair = (*(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int
            & 1 as ::core::ffi::c_int
            != 0
            && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as boolean;
        ghostThreadSequenceThroughGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category,
            readTracking,
            double_strand,
            ::core::ptr::null_mut::<ReferenceMapping>(),
            0 as Coordinate,
            0 as IDnum,
            ::core::ptr::null_mut::<Annotation>(),
            0 as IDnum,
            second_in_pair,
        );
        readIndex += 1;
    }
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Ghost-Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    readIndex = 0 as ::core::ffi::c_int as IDnum;
    while readIndex < (*reads).readCount {
        let mut category_0: Category = 0;
        let mut second_in_pair_0: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Adding reads %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                readIndex as ::core::ffi::c_long,
                (*reads).readCount as ::core::ffi::c_long,
            );
        }
        category_0 = *(*reads).categories.offset(readIndex as isize);
        second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int
            % 2 as ::core::ffi::c_int
            != 0
            && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as boolean;
        addReadsToGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category_0,
            readTracking,
            double_strand,
            second_in_pair_0,
        );
        readIndex += 1;
    }
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn fillUpConnectedGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
) {
    let mut refCount: IDnum = 0 as IDnum;
    let mut readIndex: IDnum = 0;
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
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    initSmallNodeListMemory();
    createNodeLocks(graph);
    crate::omp::for_each(
        refCount,
        (i64::from((*reads).readCount) - i64::from(refCount)).max(0),
        1,
        0 as u32,
        |readIndex| {
            let mut category: Category = 0;
            let mut second_in_pair: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Ghost Threading through reads %ld / %ld\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    readIndex as ::core::ffi::c_long,
                    (*reads).readCount as ::core::ffi::c_long,
                );
            }
            category = *(*reads).categories.offset(readIndex as isize);
            second_in_pair = (*(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int
                & 1 as ::core::ffi::c_int
                != 0
                && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
                as ::core::ffi::c_int as boolean;
            ghostThreadSequenceThroughGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category,
                readTracking,
                double_strand,
                ::core::ptr::null_mut::<ReferenceMapping>(),
                0 as Coordinate,
                0 as IDnum,
                ::core::ptr::null_mut::<Annotation>(),
                0 as IDnum,
                second_in_pair,
            );
        },
    );
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Ghost-Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    let mut threads: ::core::ffi::c_int = omp_get_max_threads();
    if threads > 32 as ::core::ffi::c_int {
        threads = 32 as ::core::ffi::c_int;
    }
    crate::omp::for_each(
        0 as ::core::ffi::c_int as IDnum,
        (i64::from((*reads).readCount) - i64::from(0 as ::core::ffi::c_int as IDnum)).max(0),
        1,
        threads as u32,
        |readIndex| {
            let mut category_0: Category = 0;
            let mut second_in_pair_0: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Adding reads %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                    readIndex as ::core::ffi::c_long,
                    (*reads).readCount as ::core::ffi::c_long,
                );
            }
            category_0 = *(*reads).categories.offset(readIndex as isize);
            second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize)
                as ::core::ffi::c_int
                % 2 as ::core::ffi::c_int
                != 0
                && isSecondInPair(reads, readIndex) as ::core::ffi::c_int != 0)
                as ::core::ffi::c_int as boolean;
            addReadsToGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category_0,
                readTracking,
                double_strand,
                second_in_pair_0,
            );
        },
    );
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Threaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    free(nodeLocks as *mut ::core::ffi::c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

#[no_mangle]
pub unsafe extern "C" fn importConnectedGraph(
    mut connectedGraphFilename: *mut ::core::ffi::c_char,
    mut reads: *mut ReadSet,
    mut roadmapFilename: *mut ::core::ffi::c_char,
    mut readTracking: boolean,
    mut accelerationBits: ::core::ffi::c_short,
) -> *mut Graph {
    let mut double_strand: boolean = false_0 as boolean;
    let mut graph: *mut Graph =
        readConnectedGraphFile(connectedGraphFilename, &raw mut double_strand);
    if nodeCount(graph) == 0 as IDnum {
        return graph;
    }
    if readTracking != 0 {
        let mut referenceMappingCount: Coordinate = 0 as Coordinate;
        let mut nodeMasks: *mut NodeMask = ::core::ptr::null_mut::<NodeMask>();
        let mut kmerTable: *mut KmerOccurenceTable = referenceGraphKmers(
            connectedGraphFilename,
            accelerationBits,
            graph,
            doubleStrandedGraph(graph),
            nodeMasks,
            referenceMappingCount,
        );
        fillUpConnectedGraph(reads, kmerTable, graph, readTracking, double_strand);
    }
    return graph;
}

pub use crate::src::globals::CATEGORIES;

pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::kmerOccurenceTable::kmerOccurenceTable_st;
pub use crate::src::kmerOccurenceTable::kmerOccurence_st;
pub use crate::src::recycleBin::recycleBin_st;
pub use crate::src::roadMap::annotation_st;
pub use crate::src::roadMap::roadmap_st;
