// Rust translation of Velvet src/preGraphConstruction.c. See LICENSE.txt and CREDITS.txt.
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
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn ungetc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn getPreNodeLength_pg(preNodeID: IDnum, preGraph: *mut PreGraph) -> Coordinate;
    fn allocatePreMarkerCountSpace_pg(preGraph: *mut PreGraph);
    fn incrementNodeReferenceMarkerCount_pg(preGraph: *mut PreGraph, preNodeID: IDnum);
    fn allocatePreMarkerSpace_pg(preGraph: *mut PreGraph);
    fn addPreMarker_pg(
        preGraph: *mut PreGraph,
        nodeID: IDnum,
        seqID: IDnum,
        start: *mut Coordinate,
        previous: *mut PreMarker,
    ) -> *mut PreMarker;
    fn createPreArc_pg(originID: IDnum, destinationID: IDnum, preGraph: *mut PreGraph) -> PreArcI;
    fn emptyPreGraph_pg(
        sequenceCount: IDnum,
        referenceCount: IDnum,
        wordLength: ::core::ffi::c_int,
        double_strand: boolean,
    ) -> *mut PreGraph;
    fn allocatePreNodeSpace_pg(preGraph: *mut PreGraph, preNodeCount: IDnum);
    fn addPreNodeToPreGraph_pg(
        preGraph: *mut PreGraph,
        start: Coordinate,
        stop: Coordinate,
        seqReadInfo: *mut SequencesReader,
        initialKmer: *mut Kmer,
        ID: IDnum,
    );
    fn preNodeCount_pg(preGraph: *mut PreGraph) -> IDnum;
    fn sequenceCount_pg(preGraph: *mut PreGraph) -> IDnum;
    fn getAnnotSequenceID(annot: *mut Annotation) -> IDnum;
    fn getFinish(annot: *mut Annotation) -> Coordinate;
    fn getStart(annot: *mut Annotation) -> Coordinate;
    fn getPosition(annot: *mut Annotation) -> Coordinate;
    fn getAnnotationLength(annot: *mut Annotation) -> Coordinate;
    fn incrementAnnotationCoordinates(annot: *mut Annotation);
    fn setStartID(annot: *mut Annotation, nodeID: IDnum);
    fn getStartID(annot: *mut Annotation) -> IDnum;
    fn setFinishID(annot: *mut Annotation, nodeID: IDnum);
    fn getFinishID(annot: *mut Annotation) -> IDnum;
    fn getNextAnnotation(annot: *mut Annotation) -> *mut Annotation;
    fn getAnnotationCount(rdmap: *mut RoadMap) -> IDnum;
    fn getRoadMapInArray(array: *mut RoadMapArray, index: IDnum) -> *mut RoadMap;
    fn destroyRoadMapArray(rdmap: *mut RoadMapArray);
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
    fn clearKmer(kmer: *mut Kmer);
    fn readTightString(tString: *mut TightString) -> *mut ::core::ffi::c_char;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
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
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn ungetc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn omp_init_lock(_: *mut omp_lock_t);
    fn omp_set_lock(_: *mut omp_lock_t);
    fn omp_unset_lock(_: *mut omp_lock_t);
    fn getPreNodeLength_pg(preNodeID: IDnum, preGraph: *mut PreGraph) -> Coordinate;
    fn allocatePreMarkerCountSpace_pg(preGraph: *mut PreGraph);
    fn incrementNodeReferenceMarkerCount_pg(preGraph: *mut PreGraph, preNodeID: IDnum);
    fn allocatePreMarkerSpace_pg(preGraph: *mut PreGraph);
    fn addPreMarker_pg(
        preGraph: *mut PreGraph,
        nodeID: IDnum,
        seqID: IDnum,
        start: *mut Coordinate,
        previous: *mut PreMarker,
    ) -> *mut PreMarker;
    fn createPreArc_pg(originID: IDnum, destinationID: IDnum, preGraph: *mut PreGraph) -> PreArcI;
    fn emptyPreGraph_pg(
        sequenceCount: IDnum,
        referenceCount: IDnum,
        wordLength: ::core::ffi::c_int,
        double_strand: boolean,
    ) -> *mut PreGraph;
    fn allocatePreNodeSpace_pg(preGraph: *mut PreGraph, preNodeCount: IDnum);
    fn addPreNodeToPreGraph_pg(
        preGraph: *mut PreGraph,
        start: Coordinate,
        stop: Coordinate,
        seqReadInfo: *mut SequencesReader,
        initialKmer: *mut Kmer,
        ID: IDnum,
    );
    fn preNodeCount_pg(preGraph: *mut PreGraph) -> IDnum;
    fn sequenceCount_pg(preGraph: *mut PreGraph) -> IDnum;
    fn getAnnotSequenceID(annot: *mut Annotation) -> IDnum;
    fn getFinish(annot: *mut Annotation) -> Coordinate;
    fn getStart(annot: *mut Annotation) -> Coordinate;
    fn getPosition(annot: *mut Annotation) -> Coordinate;
    fn getAnnotationLength(annot: *mut Annotation) -> Coordinate;
    fn incrementAnnotationCoordinates(annot: *mut Annotation);
    fn setStartID(annot: *mut Annotation, nodeID: IDnum);
    fn getStartID(annot: *mut Annotation) -> IDnum;
    fn setFinishID(annot: *mut Annotation, nodeID: IDnum);
    fn getFinishID(annot: *mut Annotation) -> IDnum;
    fn getNextAnnotation(annot: *mut Annotation) -> *mut Annotation;
    fn getAnnotationInArray(annot: *mut Annotation, index: Coordinate) -> *mut Annotation;
    fn getAnnotationCount(rdmap: *mut RoadMap) -> IDnum;
    fn getRoadMapInArray(array: *mut RoadMapArray, index: IDnum) -> *mut RoadMap;
    fn destroyRoadMapArray(rdmap: *mut RoadMapArray);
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
    fn clearKmer(kmer: *mut Kmer);
    fn readTightString(tString: *mut TightString) -> *mut ::core::ffi::c_char;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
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

pub type C2RustUnnamed = ::core::ffi::c_uint;

pub const _ISalnum: C2RustUnnamed = 8;

pub const _ISpunct: C2RustUnnamed = 4;

pub const _IScntrl: C2RustUnnamed = 2;

pub const _ISblank: C2RustUnnamed = 1;

pub const _ISgraph: C2RustUnnamed = 32768;

pub const _ISprint: C2RustUnnamed = 16384;

pub const _ISspace: C2RustUnnamed = 8192;

pub const _ISxdigit: C2RustUnnamed = 4096;

pub const _ISdigit: C2RustUnnamed = 2048;

pub const _ISalpha: C2RustUnnamed = 1024;

pub const _ISlower: C2RustUnnamed = 512;

pub const _ISupper: C2RustUnnamed = 256;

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

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;

pub type SequencesReader = sequencesReader_st;

pub type Annotation = annotation_st;

pub type RoadMap = roadmap_st;

pub type RoadMapArray = roadMapArray_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct insertionMarker_st {
    pub annot: *mut Annotation,
    pub isStart: boolean,
}

pub type InsertionMarker = insertionMarker_st;

pub type PreMarker = preMarker_st;

pub type PreArcI = ArrayIdx;

pub type PreGraph = preGraph_st;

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

pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const ADENINE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const CYTOSINE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const GUANINE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const THYMINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
#[no_mangle]
pub static mut annotationOffset: *mut Coordinate =
    ::core::ptr::null::<Coordinate>() as *mut Coordinate;

#[cfg(feature = "openmp")]
static mut nodeLocks: *mut omp_lock_t = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;

#[cfg(feature = "openmp")]
unsafe extern "C" fn createNodeLocks(mut preGraph: *mut PreGraph) {
    let mut nbNodes: IDnum = 0;
    let mut nodeIndex: IDnum = 0;
    nbNodes = preNodeCount_pg(preGraph) + 1 as IDnum;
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
unsafe extern "C" fn lockNode(mut preNodeID: IDnum) {
    omp_set_lock(nodeLocks.offset(preNodeID as isize));
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn unLockNode(mut preNodeID: IDnum) {
    omp_unset_lock(nodeLocks.offset(preNodeID as isize));
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn lockTwoNodes(mut preNodeID: IDnum, mut preNode2ID: IDnum) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    if preNode2ID < 0 as IDnum {
        preNode2ID = -preNode2ID;
    }
    if preNodeID == preNode2ID {
        omp_set_lock(nodeLocks.offset(preNodeID as isize));
    } else if preNodeID < preNode2ID {
        omp_set_lock(nodeLocks.offset(preNodeID as isize));
        omp_set_lock(nodeLocks.offset(preNode2ID as isize));
    } else {
        omp_set_lock(nodeLocks.offset(preNode2ID as isize));
        omp_set_lock(nodeLocks.offset(preNodeID as isize));
    };
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn unLockTwoNodes(mut preNodeID: IDnum, mut preNode2ID: IDnum) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    if preNode2ID < 0 as IDnum {
        preNode2ID = -preNode2ID;
    }
    omp_unset_lock(nodeLocks.offset(preNodeID as isize));
    if preNodeID != preNode2ID {
        omp_unset_lock(nodeLocks.offset(preNode2ID as isize));
    }
}

#[no_mangle]
pub unsafe extern "C" fn getInsertionMarkerPosition(
    mut marker: *mut InsertionMarker,
) -> Coordinate {
    if (*marker).isStart != 0 {
        return getStart((*marker).annot);
    } else {
        return getFinish((*marker).annot);
    };
}

#[no_mangle]
pub unsafe extern "C" fn compareInsertionMarkers(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut Apos: Coordinate = getInsertionMarkerPosition(A as *mut InsertionMarker);
    let mut Bpos: Coordinate = getInsertionMarkerPosition(B as *mut InsertionMarker);
    if Apos < Bpos {
        return -(1 as ::core::ffi::c_int);
    } else if Apos == Bpos {
        return 0 as ::core::ffi::c_int;
    } else {
        return 1 as ::core::ffi::c_int;
    };
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn orderInsertionMarkers(
    mut insMarkers: *mut *mut InsertionMarker,
    mut markerCounters: *mut IDnum,
    mut rdmaps: *mut RoadMapArray,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut sequenceCounter: IDnum = (*rdmaps).length;
    velvetLog(b"Ordering insertion markers\n\0" as *const u8 as *const ::core::ffi::c_char);
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex <= sequenceCounter {
        qsort(
            *insMarkers.offset(sequenceIndex as isize) as *mut ::core::ffi::c_void,
            *markerCounters.offset(sequenceIndex as isize) as size_t,
            ::core::mem::size_of::<InsertionMarker>() as size_t,
            Some(
                compareInsertionMarkers
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
        sequenceIndex += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn orderInsertionMarkers(
    mut insMarkers: *mut *mut InsertionMarker,
    mut markerCounters: *mut IDnum,
    mut rdmaps: *mut RoadMapArray,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut sequenceCounter: IDnum = (*rdmaps).length;
    velvetLog(b"Ordering insertion markers\n\0" as *const u8 as *const ::core::ffi::c_char);
    crate::omp::for_each(
        1 as ::core::ffi::c_int as IDnum,
        (i64::from(sequenceCounter) - i64::from(1 as ::core::ffi::c_int as IDnum) + 1).max(0),
        1,
        0 as u32,
        |sequenceIndex| {
            qsort(
                *insMarkers.offset(sequenceIndex as isize) as *mut ::core::ffi::c_void,
                *markerCounters.offset(sequenceIndex as isize) as size_t,
                ::core::mem::size_of::<InsertionMarker>() as size_t,
                Some(
                    compareInsertionMarkers
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );
        },
    );
}

unsafe extern "C" fn setInsertionMarkers(
    mut rdmaps: *mut RoadMapArray,
    mut markerCounters: *mut IDnum,
    mut veryLastMarker: *mut *mut InsertionMarker,
    mut insertionMarkers: *mut *mut InsertionMarker,
) {
    let mut sequenceCounter: IDnum = (*rdmaps).length;
    let mut sequenceIndex: IDnum = 0;
    let mut sequenceIndex2: IDnum = 0;
    let mut totalCount: Coordinate = 0 as Coordinate;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    let mut nextMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut newMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut annotIndex: IDnum = 0;
    let mut lastAnnotIndex: IDnum = 0;
    let mut insMarkers: *mut *mut InsertionMarker = callocOrExit3(
        ((*rdmaps).length + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut InsertionMarker>() as size_t,
        b"InsertionMarker *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut InsertionMarker;
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex < sequenceCounter + 1 as IDnum {
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        lastAnnotIndex = getAnnotationCount(rdmap);
        annotIndex = 0 as ::core::ffi::c_int as IDnum;
        while annotIndex < lastAnnotIndex {
            if getAnnotSequenceID(annot) > 0 as IDnum {
                let ref mut fresh6 = *markerCounters.offset(getAnnotSequenceID(annot) as isize);
                *fresh6 = (*fresh6 as IDnum + 2 as IDnum) as IDnum;
            } else {
                let ref mut fresh7 = *markerCounters.offset(-getAnnotSequenceID(annot) as isize);
                *fresh7 = (*fresh7 as IDnum + 2 as IDnum) as IDnum;
            }
            totalCount =
                (totalCount as ::core::ffi::c_long + 2 as ::core::ffi::c_long) as Coordinate;
            annot = getNextAnnotation(annot);
            annotIndex += 1;
        }
        sequenceIndex += 1;
    }
    *insertionMarkers = callocOrExit3(
        totalCount as size_t,
        ::core::mem::size_of::<InsertionMarker>() as size_t,
        b"InsertionMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut InsertionMarker;
    *veryLastMarker = (*insertionMarkers).offset(totalCount as isize);
    nextMarker = *insertionMarkers;
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex < sequenceCounter + 1 as IDnum {
        let ref mut fresh8 = *insMarkers.offset(sequenceIndex as isize);
        *fresh8 = nextMarker;
        nextMarker = nextMarker.offset(*markerCounters.offset(sequenceIndex as isize) as isize);
        *markerCounters.offset(sequenceIndex as isize) = 0 as ::core::ffi::c_int as IDnum;
        sequenceIndex += 1;
    }
    annot = (*rdmaps).annotations;
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex < sequenceCounter + 1 as IDnum {
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        lastAnnotIndex = getAnnotationCount(rdmap);
        annotIndex = 0 as ::core::ffi::c_int as IDnum;
        while annotIndex < lastAnnotIndex {
            sequenceIndex2 = getAnnotSequenceID(annot);
            if sequenceIndex2 > 0 as IDnum {
                let ref mut fresh9 = *markerCounters.offset(sequenceIndex2 as isize);
                let fresh10 = *fresh9;
                *fresh9 = *fresh9 + 1;
                newMarker = (*insMarkers.offset(sequenceIndex2 as isize)).offset(fresh10 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = true_0 as boolean;
                let ref mut fresh11 = *markerCounters.offset(sequenceIndex2 as isize);
                let fresh12 = *fresh11;
                *fresh11 = *fresh11 + 1;
                newMarker = (*insMarkers.offset(sequenceIndex2 as isize)).offset(fresh12 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = false_0 as boolean;
            } else {
                incrementAnnotationCoordinates(annot);
                let ref mut fresh13 = *markerCounters.offset(-sequenceIndex2 as isize);
                let fresh14 = *fresh13;
                *fresh13 = *fresh13 + 1;
                newMarker = (*insMarkers.offset(-sequenceIndex2 as isize)).offset(fresh14 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = true_0 as boolean;
                let ref mut fresh15 = *markerCounters.offset(-sequenceIndex2 as isize);
                let fresh16 = *fresh15;
                *fresh15 = *fresh15 + 1;
                newMarker = (*insMarkers.offset(-sequenceIndex2 as isize)).offset(fresh16 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = false_0 as boolean;
            }
            annot = getNextAnnotation(annot);
            annotIndex += 1;
        }
        sequenceIndex += 1;
    }
    orderInsertionMarkers(insMarkers, markerCounters, rdmaps);
    free(insMarkers as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn countPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut markerCounters: *mut IDnum,
    mut insertionMarkers: *mut InsertionMarker,
    mut veryLastMarker: *mut InsertionMarker,
) {
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    let mut currentMarker: *mut InsertionMarker = insertionMarkers;
    let mut markerIndex: IDnum = 0;
    let mut lastMarkerIndex: IDnum = 0;
    let mut sequenceIndex: IDnum = 0;
    let mut currentPosition: Coordinate = 0;
    let mut nextStop: Coordinate = 0;
    let mut preNodeCounter: IDnum = 0 as IDnum;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut annotIndex: IDnum = 0;
    let mut lastAnnotIndex: IDnum = 0;
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex <= sequenceCount_pg(preGraph) {
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as ::core::ffi::c_int as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        markerIndex = 0 as ::core::ffi::c_int as IDnum;
        lastMarkerIndex = *markerCounters.offset(sequenceIndex as isize);
        currentPosition = 0 as Coordinate;
        while annotIndex < lastAnnotIndex {
            if markerIndex == lastMarkerIndex
                || getPosition(annot) <= getInsertionMarkerPosition(currentMarker)
            {
                nextStop = getPosition(annot);
            } else {
                nextStop = getInsertionMarkerPosition(currentMarker);
            }
            if currentPosition != nextStop {
                preNodeCounter += 1;
                currentPosition = nextStop;
            }
            while markerIndex < lastMarkerIndex
                && getInsertionMarkerPosition(currentMarker) == currentPosition
            {
                currentMarker = currentMarker.offset(1);
                markerIndex += 1;
            }
            while annotIndex < lastAnnotIndex && getPosition(annot) == currentPosition {
                annot = getNextAnnotation(annot);
                annotIndex += 1;
            }
        }
        while markerIndex < lastMarkerIndex {
            if currentPosition == getInsertionMarkerPosition(currentMarker) {
                currentMarker = currentMarker.offset(1);
                markerIndex += 1;
            } else {
                preNodeCounter += 1;
                currentPosition = getInsertionMarkerPosition(currentMarker);
            }
        }
        sequenceIndex += 1;
    }
    allocatePreNodeSpace_pg(preGraph, preNodeCounter);
}

unsafe extern "C" fn convertInsertionMarkers(
    mut insertionMarkers: *mut InsertionMarker,
    mut veryLastMarker: *mut InsertionMarker,
    mut chains: *mut IDnum,
) {
    let mut marker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut annot: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
    marker = insertionMarkers;
    while marker != veryLastMarker {
        annot = (*marker).annot;
        if getAnnotSequenceID(annot) > 0 as IDnum {
            if (*marker).isStart != 0 {
                if getStartID(annot) == 0 as IDnum {
                    setStartID(annot, *chains.offset(getAnnotSequenceID(annot) as isize));
                } else {
                    setStartID(annot, getStartID(annot) + 1 as IDnum);
                }
            }
        } else if (*marker).isStart != 0 {
            setStartID(annot, -getStartID(annot));
        } else if getFinishID(annot) == 0 as IDnum {
            setFinishID(annot, -*chains.offset(-getAnnotSequenceID(annot) as isize));
        } else {
            setFinishID(annot, -getFinishID(annot) - 1 as IDnum);
        }
        marker = marker.offset(1);
    }
    free(insertionMarkers as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn convertMarker(mut marker: *mut InsertionMarker, mut nodeID: IDnum) {
    if (*marker).isStart != 0 {
        setStartID((*marker).annot, nodeID);
    } else {
        setFinishID((*marker).annot, nodeID);
    };
}

unsafe extern "C" fn createPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut markerCounters: *mut IDnum,
    mut insertionMarkers: *mut InsertionMarker,
    mut veryLastMarker: *mut InsertionMarker,
    mut chains: *mut IDnum,
    mut seqReadInfo: *mut SequencesReader,
    mut WORDLENGTH: ::core::ffi::c_int,
) {
    let mut sequenceFilename: *mut ::core::ffi::c_char = (*seqReadInfo).m_seqFilename;
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    let mut latestPreNodeID: IDnum = 0;
    let mut currentMarker: *mut InsertionMarker = insertionMarkers;
    let mut sequenceIndex: IDnum = 0;
    let mut currentPosition: Coordinate = 0;
    let mut nextStop: Coordinate = 0;
    let mut preNodeCounter: IDnum = 1 as IDnum;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: [::core::ffi::c_char; 50000] = [0; 50000];
    let mut lineLength: ::core::ffi::c_int = 50000 as ::core::ffi::c_int;
    let mut readIndex: Coordinate = 0;
    let mut tooShort: boolean = 0;
    let mut initialKmer: Kmer = Kmer::ZERO;
    let mut c: ::core::ffi::c_char = 0;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut annotIndex: IDnum = 0;
    let mut lastAnnotIndex: IDnum = 0;
    let mut markerIndex: IDnum = 0;
    let mut lastMarkerIndex: IDnum = 0;
    if (*seqReadInfo).m_bIsBinary == 0 {
        file = fopen(
            sequenceFilename,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if file.is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Could not read %s\0" as *const u8 as *const ::core::ffi::c_char,
                sequenceFilename,
            );
        }
        if sequenceCount_pg(preGraph) > 0 as IDnum
            && fgets(&raw mut line as *mut ::core::ffi::c_char, lineLength, file).is_null()
        {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
                sequenceFilename,
            );
        }
        (*seqReadInfo).m_pFile = file;
    }
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex <= sequenceCount_pg(preGraph) {
        if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Sequence %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                sequenceIndex as ::core::ffi::c_long,
                sequenceCount_pg(preGraph) as ::core::ffi::c_long,
            );
        }
        if (*seqReadInfo).m_bIsBinary == 0 {
            while line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != '>' as i32 {
                if fgets(&raw mut line as *mut ::core::ffi::c_char, lineLength, file).is_null() {
                    exitErrorf(
                        EXIT_FAILURE,
                        true_0 as boolean,
                        b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
                        sequenceFilename,
                    );
                }
            }
        }
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as ::core::ffi::c_int as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        markerIndex = 0 as ::core::ffi::c_int as IDnum;
        lastMarkerIndex = *markerCounters.offset(sequenceIndex as isize);
        currentPosition = 0 as Coordinate;
        tooShort = false_0 as boolean;
        clearKmer(&raw mut initialKmer);
        let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
        let mut strString: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        if (*seqReadInfo).m_bIsBinary != 0 {
            tString = getTightStringInArray(
                (*(*seqReadInfo).m_sequences).tSequences,
                sequenceIndex - 1 as IDnum,
            );
            strString = readTightString(tString);
        }
        readIndex = 0 as Coordinate;
        while readIndex < (WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
            if (*seqReadInfo).m_bIsBinary != 0 {
                if readIndex >= (*tString).length as Coordinate {
                    tooShort = true_0 as boolean;
                    break;
                } else {
                    c = *strString.offset(readIndex as isize);
                }
            } else {
                c = getc(file) as ::core::ffi::c_char;
                while c as ::core::ffi::c_int == '\n' as i32
                    || c as ::core::ffi::c_int == '\r' as i32
                {
                    c = getc(file) as ::core::ffi::c_char;
                }
                if c as ::core::ffi::c_int == '>' as i32
                    || c as ::core::ffi::c_int == 'M' as i32
                    || c as ::core::ffi::c_int == EOF
                {
                    ungetc(c as ::core::ffi::c_int, file);
                    tooShort = true_0 as boolean;
                    break;
                }
            }
            match c as ::core::ffi::c_int {
                65 | 78 => {
                    pushNucleotide(&raw mut initialKmer, ADENINE as Nucleotide);
                }
                67 => {
                    pushNucleotide(&raw mut initialKmer, CYTOSINE as Nucleotide);
                }
                71 => {
                    pushNucleotide(&raw mut initialKmer, GUANINE as Nucleotide);
                }
                84 => {
                    pushNucleotide(&raw mut initialKmer, THYMINE as Nucleotide);
                }
                _ => {
                    velvetLog(
                        b"Irregular sequence file: are you sure your Sequence and Roadmap file come from the same source?\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(stdout);
                    abort();
                }
            }
            readIndex += 1;
        }
        if tooShort != 0 {
            *chains.offset(sequenceIndex as isize) = preNodeCounter;
            if (*seqReadInfo).m_bIsBinary != 0 {
                free(strString as *mut ::core::ffi::c_void);
            } else if fgets(&raw mut line as *mut ::core::ffi::c_char, lineLength, file).is_null()
                && sequenceIndex < sequenceCount_pg(preGraph)
            {
                exitErrorf(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
                    sequenceFilename,
                );
            }
        } else {
            let mut currString: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            if (*seqReadInfo).m_bIsBinary != 0 {
                currString = strString.offset(readIndex as isize) as *mut ::core::ffi::c_char;
                (*seqReadInfo).m_ppCurrString = &raw mut currString;
            }
            latestPreNodeID = 0 as ::core::ffi::c_int as IDnum;
            while annotIndex < lastAnnotIndex {
                if markerIndex == lastMarkerIndex
                    || getPosition(annot) <= getInsertionMarkerPosition(currentMarker)
                {
                    nextStop = getPosition(annot);
                } else {
                    nextStop = getInsertionMarkerPosition(currentMarker);
                }
                if currentPosition != nextStop {
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        if readIndex >= (*tString).length as Coordinate {
                            velvetLog(
                                b"readIndex %ld beyond string len %ld\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                readIndex as uint64_t,
                                (*tString).length as uint64_t,
                            );
                            exit(1 as ::core::ffi::c_int);
                        }
                    }
                    addPreNodeToPreGraph_pg(
                        preGraph,
                        currentPosition,
                        nextStop,
                        seqReadInfo,
                        &raw mut initialKmer,
                        preNodeCounter,
                    );
                    if latestPreNodeID == 0 as IDnum {
                        *chains.offset(sequenceIndex as isize) = preNodeCounter;
                    }
                    let fresh17 = preNodeCounter;
                    preNodeCounter = preNodeCounter + 1;
                    latestPreNodeID = fresh17;
                    currentPosition = nextStop;
                }
                while markerIndex < lastMarkerIndex
                    && getInsertionMarkerPosition(currentMarker) == nextStop
                {
                    convertMarker(currentMarker, latestPreNodeID);
                    currentMarker = currentMarker.offset(1);
                    markerIndex += 1;
                }
                while annotIndex < lastAnnotIndex && getPosition(annot) == nextStop {
                    readIndex = 0 as Coordinate;
                    while readIndex < getAnnotationLength(annot) {
                        if (*seqReadInfo).m_bIsBinary != 0 {
                            c = *currString;
                            currString = currString.offset(1 as ::core::ffi::c_int as isize);
                        } else {
                            c = getc(file) as ::core::ffi::c_char;
                            while *(*__ctype_b_loc()).offset(c as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                                == 0
                            {
                                c = getc(file) as ::core::ffi::c_char;
                            }
                        }
                        match c as ::core::ffi::c_int {
                            65 | 78 => {
                                pushNucleotide(&raw mut initialKmer, ADENINE as Nucleotide);
                            }
                            67 => {
                                pushNucleotide(&raw mut initialKmer, CYTOSINE as Nucleotide);
                            }
                            71 => {
                                pushNucleotide(&raw mut initialKmer, GUANINE as Nucleotide);
                            }
                            84 => {
                                pushNucleotide(&raw mut initialKmer, THYMINE as Nucleotide);
                            }
                            _ => {
                                velvetLog(
                                    b"Irregular sequence file: are you sure your Sequence and Roadmap file come from the same source?\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                fflush(stdout);
                                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
                            }
                        }
                        readIndex += 1;
                    }
                    annot = getNextAnnotation(annot);
                    annotIndex += 1;
                }
            }
            while markerIndex < lastMarkerIndex {
                if currentPosition == getInsertionMarkerPosition(currentMarker) {
                    convertMarker(currentMarker, latestPreNodeID);
                    currentMarker = currentMarker.offset(1);
                    markerIndex += 1;
                } else {
                    nextStop = getInsertionMarkerPosition(currentMarker);
                    addPreNodeToPreGraph_pg(
                        preGraph,
                        currentPosition,
                        nextStop,
                        seqReadInfo,
                        &raw mut initialKmer,
                        preNodeCounter,
                    );
                    if latestPreNodeID == 0 as IDnum {
                        *chains.offset(sequenceIndex as isize) = preNodeCounter;
                    }
                    let fresh18 = preNodeCounter;
                    preNodeCounter = preNodeCounter + 1;
                    latestPreNodeID = fresh18;
                    currentPosition = getInsertionMarkerPosition(currentMarker);
                }
            }
            if (*seqReadInfo).m_bIsBinary != 0 {
                free(strString as *mut ::core::ffi::c_void);
            } else if fgets(&raw mut line as *mut ::core::ffi::c_char, lineLength, file).is_null()
                && sequenceIndex < sequenceCount_pg(preGraph)
            {
                exitErrorf(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
                    sequenceFilename,
                );
            }
            if latestPreNodeID == 0 as IDnum {
                *chains.offset(sequenceIndex as isize) = preNodeCounter;
            }
        }
        sequenceIndex += 1;
    }
    free(markerCounters as *mut ::core::ffi::c_void);
    if (*seqReadInfo).m_bIsBinary == 0 {
        fclose(file);
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn connectPreNodeToTheNext(
    mut currentPreNodeID: *mut IDnum,
    mut nextPreNodeID: IDnum,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut isReference: boolean,
    mut preGraph: *mut PreGraph,
) {
    if nextPreNodeID == 0 as IDnum {
        return;
    }
    if isReference != 0 {
        incrementNodeReferenceMarkerCount_pg(preGraph, nextPreNodeID);
    }
    if isReference == 0 && *currentPreNodeID != 0 as IDnum {
        createPreArc_pg(*currentPreNodeID, nextPreNodeID, preGraph);
    }
    *currentPreNodeID = nextPreNodeID;
    *currentPosition = (*currentPosition as ::core::ffi::c_long
        + getPreNodeLength_pg(*currentPreNodeID, preGraph) as ::core::ffi::c_long)
        as Coordinate;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn connectPreNodeToTheNext(
    mut currentPreNodeID: *mut IDnum,
    mut nextPreNodeID: IDnum,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut isReference: boolean,
    mut preGraph: *mut PreGraph,
) {
    if nextPreNodeID == 0 as IDnum {
        return;
    }
    lockTwoNodes(*currentPreNodeID, nextPreNodeID);
    if isReference != 0 {
        incrementNodeReferenceMarkerCount_pg(preGraph, nextPreNodeID);
    }
    if isReference == 0 && *currentPreNodeID != 0 as IDnum {
        createPreArc_pg(*currentPreNodeID, nextPreNodeID, preGraph);
    }
    unLockTwoNodes(*currentPreNodeID, nextPreNodeID);
    *currentPreNodeID = nextPreNodeID;
    *currentPosition = (*currentPosition as ::core::ffi::c_long
        + getPreNodeLength_pg(*currentPreNodeID, preGraph) as ::core::ffi::c_long)
        as Coordinate;
}

unsafe extern "C" fn chooseNextInternalPreNode(
    mut currentPreNodeID: IDnum,
    mut sequenceIndex: IDnum,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) -> IDnum {
    if currentPreNodeID >= preNodeCount_pg(preGraph) {
        return 0 as IDnum;
    }
    if sequenceIndex >= sequenceCount_pg(preGraph) {
        return currentPreNodeID + 1 as IDnum;
    }
    if (currentPreNodeID + 1 as IDnum) < *chains.offset((sequenceIndex + 1 as IDnum) as isize) {
        return currentPreNodeID + 1 as IDnum;
    }
    return 0 as IDnum;
}

unsafe extern "C" fn connectAnnotation(
    mut currentPreNodeID: *mut IDnum,
    mut annot: *mut Annotation,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut isReference: boolean,
    mut preGraph: *mut PreGraph,
) {
    let mut nextPreNodeID: IDnum = getStartID(annot);
    connectPreNodeToTheNext(
        currentPreNodeID,
        nextPreNodeID,
        currentPosition,
        sequenceIndex,
        isReference,
        preGraph,
    );
    while *currentPreNodeID != getFinishID(annot) {
        nextPreNodeID = *currentPreNodeID + 1 as IDnum;
        connectPreNodeToTheNext(
            currentPreNodeID,
            nextPreNodeID,
            currentPosition,
            sequenceIndex,
            isReference,
            preGraph,
        );
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn reConnectAnnotation(
    mut currentPreNodeID: *mut IDnum,
    mut annot: *mut Annotation,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut preGraph: *mut PreGraph,
    mut previous: *mut *mut PreMarker,
) {
    let mut nextPreNodeID: IDnum = getStartID(annot);
    *previous = addPreMarker_pg(
        preGraph,
        nextPreNodeID,
        sequenceIndex,
        currentPosition,
        *previous,
    );
    while *currentPreNodeID != getFinishID(annot) {
        nextPreNodeID = *currentPreNodeID + 1 as IDnum;
        *previous = addPreMarker_pg(
            preGraph,
            nextPreNodeID,
            sequenceIndex,
            currentPosition,
            *previous,
        );
        *currentPreNodeID = nextPreNodeID;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn reConnectAnnotation(
    mut currentPreNodeID: *mut IDnum,
    mut annot: *mut Annotation,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut preGraph: *mut PreGraph,
    mut previous: *mut *mut PreMarker,
) {
    let mut nextPreNodeID: IDnum = getStartID(annot);
    lockNode(nextPreNodeID);
    *previous = addPreMarker_pg(
        preGraph,
        nextPreNodeID,
        sequenceIndex,
        currentPosition,
        *previous,
    );
    unLockNode(nextPreNodeID);
    while *currentPreNodeID != getFinishID(annot) {
        nextPreNodeID = *currentPreNodeID + 1 as IDnum;
        lockNode(nextPreNodeID);
        *previous = addPreMarker_pg(
            preGraph,
            nextPreNodeID,
            sequenceIndex,
            currentPosition,
            *previous,
        );
        unLockNode(nextPreNodeID);
        *currentPreNodeID = nextPreNodeID;
    }
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn createPreMarkers(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex <= referenceCount {
        let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
        let mut currentPosition: Coordinate = 0;
        let mut currentInternalPosition: Coordinate = 0;
        let mut currentPreNodeID: IDnum = 0;
        let mut nextInternalPreNodeID: IDnum = 0;
        let mut annotIndex: IDnum = 0;
        let mut lastAnnotIndex: IDnum = 0;
        let mut previous: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
        if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Connecting %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                sequenceIndex as ::core::ffi::c_long,
                sequenceCount_pg(preGraph) as ::core::ffi::c_long,
            );
        }
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as ::core::ffi::c_int as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        nextInternalPreNodeID = chooseNextInternalPreNode(
            *chains.offset(sequenceIndex as isize) - 1 as IDnum,
            sequenceIndex,
            preGraph,
            chains,
        );
        previous = ::core::ptr::null_mut::<PreMarker>();
        currentPosition = 0 as Coordinate;
        currentInternalPosition = 0 as Coordinate;
        currentPreNodeID = 0 as ::core::ffi::c_int as IDnum;
        while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
            if annotIndex == lastAnnotIndex
                || nextInternalPreNodeID != 0 as IDnum
                    && currentInternalPosition < getPosition(annot)
            {
                previous = addPreMarker_pg(
                    preGraph,
                    nextInternalPreNodeID,
                    sequenceIndex,
                    &raw mut currentPosition,
                    previous,
                );
                currentPreNodeID = nextInternalPreNodeID;
                nextInternalPreNodeID =
                    chooseNextInternalPreNode(currentPreNodeID, sequenceIndex, preGraph, chains);
                currentInternalPosition = (currentInternalPosition as ::core::ffi::c_long
                    + getPreNodeLength_pg(currentPreNodeID, preGraph) as ::core::ffi::c_long)
                    as Coordinate;
            } else {
                reConnectAnnotation(
                    &raw mut currentPreNodeID,
                    annot,
                    &raw mut currentPosition,
                    sequenceIndex,
                    preGraph,
                    &raw mut previous,
                );
                annot = getNextAnnotation(annot);
                annotIndex += 1;
            }
        }
        sequenceIndex += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn createPreMarkers(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    let mut threads: ::core::ffi::c_int = omp_get_max_threads();
    if threads > 8 as ::core::ffi::c_int {
        threads = 8 as ::core::ffi::c_int;
    }
    crate::omp::for_each(
        1 as ::core::ffi::c_int as IDnum,
        (i64::from(referenceCount) - i64::from(1 as ::core::ffi::c_int as IDnum) + 1).max(0),
        1,
        threads as u32,
        |sequenceIndex| {
            let mut annot: *mut Annotation = getAnnotationInArray(
                (*rdmaps).annotations,
                *annotationOffset.offset((sequenceIndex - 1 as IDnum) as isize),
            );
            let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
            let mut currentPosition: Coordinate = 0;
            let mut currentInternalPosition: Coordinate = 0;
            let mut currentPreNodeID: IDnum = 0;
            let mut nextInternalPreNodeID: IDnum = 0;
            let mut annotIndex: IDnum = 0;
            let mut lastAnnotIndex: IDnum = 0;
            let mut previous: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
            if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Connecting %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                    sequenceIndex as ::core::ffi::c_long,
                    sequenceCount_pg(preGraph) as ::core::ffi::c_long,
                );
            }
            rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
            annotIndex = 0 as ::core::ffi::c_int as IDnum;
            lastAnnotIndex = getAnnotationCount(rdmap);
            nextInternalPreNodeID = chooseNextInternalPreNode(
                *chains.offset(sequenceIndex as isize) - 1 as IDnum,
                sequenceIndex,
                preGraph,
                chains,
            );
            previous = ::core::ptr::null_mut::<PreMarker>();
            currentPosition = 0 as Coordinate;
            currentInternalPosition = 0 as Coordinate;
            currentPreNodeID = 0 as ::core::ffi::c_int as IDnum;
            while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
                if annotIndex == lastAnnotIndex
                    || nextInternalPreNodeID != 0 as IDnum
                        && currentInternalPosition < getPosition(annot)
                {
                    lockNode(nextInternalPreNodeID);
                    previous = addPreMarker_pg(
                        preGraph,
                        nextInternalPreNodeID,
                        sequenceIndex,
                        &raw mut currentPosition,
                        previous,
                    );
                    unLockNode(nextInternalPreNodeID);
                    currentPreNodeID = nextInternalPreNodeID;
                    nextInternalPreNodeID = chooseNextInternalPreNode(
                        currentPreNodeID,
                        sequenceIndex,
                        preGraph,
                        chains,
                    );
                    currentInternalPosition = (currentInternalPosition as ::core::ffi::c_long
                        + getPreNodeLength_pg(currentPreNodeID, preGraph) as ::core::ffi::c_long)
                        as Coordinate;
                } else {
                    reConnectAnnotation(
                        &raw mut currentPreNodeID,
                        annot,
                        &raw mut currentPosition,
                        sequenceIndex,
                        preGraph,
                        &raw mut previous,
                    );
                    annot = getNextAnnotation(annot);
                    annotIndex += 1;
                }
            }
        },
    );
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn connectPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerCountSpace_pg(preGraph);
    }
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex <= sequenceCount_pg(preGraph) {
        let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
        let mut currentPosition: Coordinate = 0;
        let mut currentInternalPosition: Coordinate = 0;
        let mut currentPreNodeID: IDnum = 0;
        let mut nextInternalPreNodeID: IDnum = 0;
        let mut annotIndex: IDnum = 0;
        let mut lastAnnotIndex: IDnum = 0;
        let mut isReference: boolean = 0;
        if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Connecting %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                sequenceIndex as ::core::ffi::c_long,
                sequenceCount_pg(preGraph) as ::core::ffi::c_long,
            );
        }
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as ::core::ffi::c_int as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        nextInternalPreNodeID = chooseNextInternalPreNode(
            *chains.offset(sequenceIndex as isize) - 1 as IDnum,
            sequenceIndex,
            preGraph,
            chains,
        );
        isReference = (sequenceIndex <= referenceCount) as ::core::ffi::c_int as boolean;
        currentPosition = 0 as Coordinate;
        currentInternalPosition = 0 as Coordinate;
        currentPreNodeID = 0 as ::core::ffi::c_int as IDnum;
        while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
            if annotIndex == lastAnnotIndex
                || nextInternalPreNodeID != 0 as IDnum
                    && currentInternalPosition < getPosition(annot)
            {
                connectPreNodeToTheNext(
                    &raw mut currentPreNodeID,
                    nextInternalPreNodeID,
                    &raw mut currentPosition,
                    sequenceIndex,
                    isReference,
                    preGraph,
                );
                nextInternalPreNodeID =
                    chooseNextInternalPreNode(currentPreNodeID, sequenceIndex, preGraph, chains);
                currentInternalPosition = (currentInternalPosition as ::core::ffi::c_long
                    + getPreNodeLength_pg(currentPreNodeID, preGraph) as ::core::ffi::c_long)
                    as Coordinate;
            } else {
                connectAnnotation(
                    &raw mut currentPreNodeID,
                    annot,
                    &raw mut currentPosition,
                    sequenceIndex,
                    isReference,
                    preGraph,
                );
                annot = getNextAnnotation(annot);
                annotIndex += 1;
            }
        }
        sequenceIndex += 1;
    }
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerSpace_pg(preGraph);
        createPreMarkers(rdmaps, preGraph, chains);
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn connectPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    annotationOffset = mallocOrExit3(
        ((*rdmaps).length + 1 as IDnum) as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    *annotationOffset.offset(0 as ::core::ffi::c_int as isize) = 0 as Coordinate;
    sequenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while sequenceIndex <= (*rdmaps).length {
        *annotationOffset.offset(sequenceIndex as isize) = *annotationOffset
            .offset((sequenceIndex - 1 as IDnum) as isize)
            + getAnnotationCount(getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum))
                as Coordinate;
        sequenceIndex += 1;
    }
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerCountSpace_pg(preGraph);
    }
    let mut threads: ::core::ffi::c_int = omp_get_max_threads();
    if threads > 8 as ::core::ffi::c_int {
        threads = 8 as ::core::ffi::c_int;
    }
    crate::omp::for_each(
        1 as ::core::ffi::c_int as IDnum,
        (i64::from(sequenceCount_pg(preGraph)) - i64::from(1 as ::core::ffi::c_int as IDnum) + 1)
            .max(0),
        1,
        threads as u32,
        |sequenceIndex| {
            let mut annot: *mut Annotation = getAnnotationInArray(
                (*rdmaps).annotations,
                *annotationOffset.offset((sequenceIndex - 1 as IDnum) as isize),
            );
            let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
            let mut currentPosition: Coordinate = 0;
            let mut currentInternalPosition: Coordinate = 0;
            let mut currentPreNodeID: IDnum = 0;
            let mut nextInternalPreNodeID: IDnum = 0;
            let mut annotIndex: IDnum = 0;
            let mut lastAnnotIndex: IDnum = 0;
            let mut isReference: boolean = 0;
            if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog(
                    b"Connecting %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                    sequenceIndex as ::core::ffi::c_long,
                    sequenceCount_pg(preGraph) as ::core::ffi::c_long,
                );
            }
            rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
            annotIndex = 0 as ::core::ffi::c_int as IDnum;
            lastAnnotIndex = getAnnotationCount(rdmap);
            nextInternalPreNodeID = chooseNextInternalPreNode(
                *chains.offset(sequenceIndex as isize) - 1 as IDnum,
                sequenceIndex,
                preGraph,
                chains,
            );
            isReference = (sequenceIndex <= referenceCount) as ::core::ffi::c_int as boolean;
            currentPosition = 0 as Coordinate;
            currentInternalPosition = 0 as Coordinate;
            currentPreNodeID = 0 as ::core::ffi::c_int as IDnum;
            while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
                if annotIndex == lastAnnotIndex
                    || nextInternalPreNodeID != 0 as IDnum
                        && currentInternalPosition < getPosition(annot)
                {
                    connectPreNodeToTheNext(
                        &raw mut currentPreNodeID,
                        nextInternalPreNodeID,
                        &raw mut currentPosition,
                        sequenceIndex,
                        isReference,
                        preGraph,
                    );
                    nextInternalPreNodeID = chooseNextInternalPreNode(
                        currentPreNodeID,
                        sequenceIndex,
                        preGraph,
                        chains,
                    );
                    currentInternalPosition = (currentInternalPosition as ::core::ffi::c_long
                        + getPreNodeLength_pg(currentPreNodeID, preGraph) as ::core::ffi::c_long)
                        as Coordinate;
                } else {
                    connectAnnotation(
                        &raw mut currentPreNodeID,
                        annot,
                        &raw mut currentPosition,
                        sequenceIndex,
                        isReference,
                        preGraph,
                    );
                    annot = getNextAnnotation(annot);
                    annotIndex += 1;
                }
            }
        },
    );
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerSpace_pg(preGraph);
        createPreMarkers(rdmaps, preGraph, chains);
    }
    free(annotationOffset as *mut ::core::ffi::c_void);
    annotationOffset = ::core::ptr::null_mut::<Coordinate>();
}

unsafe extern "C" fn cleanUpMemory(
    mut preGraph: *mut PreGraph,
    mut rdmaps: *mut RoadMapArray,
    mut chains: *mut IDnum,
) {
    destroyRoadMapArray(rdmaps);
    free(chains as *mut ::core::ffi::c_void);
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn newPreGraph_pg(
    mut rdmapArray: *mut RoadMapArray,
    mut seqReadInfo: *mut SequencesReader,
) -> *mut PreGraph {
    let mut WORDLENGTH: ::core::ffi::c_int = (*rdmapArray).WORDLENGTH;
    let mut sequenceCount: IDnum = (*rdmapArray).length;
    let mut markerCounters: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut chains: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut insertionMarkers: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut veryLastMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut preGraph: *mut PreGraph = emptyPreGraph_pg(
        sequenceCount,
        (*rdmapArray).referenceCount,
        (*rdmapArray).WORDLENGTH,
        (*rdmapArray).double_strand,
    );
    velvetLog(b"Creating insertion markers\n\0" as *const u8 as *const ::core::ffi::c_char);
    setInsertionMarkers(
        rdmapArray,
        markerCounters,
        &raw mut veryLastMarker,
        &raw mut insertionMarkers,
    );
    velvetLog(b"Counting preNodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    countPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
    );
    velvetLog(
        b"%li preNodes counted, creating them now\n\0" as *const u8 as *const ::core::ffi::c_char,
        preNodeCount_pg(preGraph) as ::core::ffi::c_long,
    );
    createPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
        chains,
        seqReadInfo,
        WORDLENGTH,
    );
    velvetLog(b"Adjusting marker info...\n\0" as *const u8 as *const ::core::ffi::c_char);
    convertInsertionMarkers(insertionMarkers, veryLastMarker, chains);
    velvetLog(b"Connecting preNodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    connectPreNodes(rdmapArray, preGraph, chains);
    velvetLog(b"Cleaning up memory\n\0" as *const u8 as *const ::core::ffi::c_char);
    cleanUpMemory(preGraph, rdmapArray, chains);
    velvetLog(b"Done creating preGraph\n\0" as *const u8 as *const ::core::ffi::c_char);
    return preGraph;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn newPreGraph_pg(
    mut rdmapArray: *mut RoadMapArray,
    mut seqReadInfo: *mut SequencesReader,
) -> *mut PreGraph {
    let mut WORDLENGTH: ::core::ffi::c_int = (*rdmapArray).WORDLENGTH;
    let mut sequenceCount: IDnum = (*rdmapArray).length;
    let mut markerCounters: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut chains: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut insertionMarkers: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut veryLastMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut preGraph: *mut PreGraph = emptyPreGraph_pg(
        sequenceCount,
        (*rdmapArray).referenceCount,
        (*rdmapArray).WORDLENGTH,
        (*rdmapArray).double_strand,
    );
    velvetLog(b"Creating insertion markers\n\0" as *const u8 as *const ::core::ffi::c_char);
    setInsertionMarkers(
        rdmapArray,
        markerCounters,
        &raw mut veryLastMarker,
        &raw mut insertionMarkers,
    );
    velvetLog(b"Counting preNodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    countPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
    );
    velvetLog(
        b"%li preNodes counted, creating them now\n\0" as *const u8 as *const ::core::ffi::c_char,
        preNodeCount_pg(preGraph) as ::core::ffi::c_long,
    );
    createPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
        chains,
        seqReadInfo,
        WORDLENGTH,
    );
    velvetLog(b"Adjusting marker info...\n\0" as *const u8 as *const ::core::ffi::c_char);
    convertInsertionMarkers(insertionMarkers, veryLastMarker, chains);
    createNodeLocks(preGraph);
    velvetLog(b"Connecting preNodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    connectPreNodes(rdmapArray, preGraph, chains);
    velvetLog(b"Cleaning up memory\n\0" as *const u8 as *const ::core::ffi::c_char);
    cleanUpMemory(preGraph, rdmapArray, chains);
    free(nodeLocks as *mut ::core::ffi::c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    velvetLog(b"Done creating preGraph\n\0" as *const u8 as *const ::core::ffi::c_char);
    return preGraph;
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphReConstruction::roadMapArray_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::preGraph::preGraph_st;
pub use crate::src::preGraph::preMarker_st;
pub use crate::src::roadMap::annotation_st;
pub use crate::src::roadMap::roadmap_st;
