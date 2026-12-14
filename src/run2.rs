// Rust translation of Velvet src/run2.c. See LICENSE.txt and CREDITS.txt.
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
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn access(__name: *const ::core::ffi::c_char, __type: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn displayGeneralStatistics(
        graph: *mut Graph,
        filename: *mut ::core::ffi::c_char,
        reads: *mut ReadSet,
    );
    fn exportLongNodeSequences(
        filename: *mut ::core::ffi::c_char,
        graph: *mut Graph,
        minLength: Coordinate,
        reads: *mut ReadSet,
        readLengths: *mut ShortLength,
        minCov: IDnum,
    );
    fn estimated_cov(
        graph: *mut Graph,
        directory: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn removeLowCoverageNodesAndDenounceDubiousReads(
        graph: *mut Graph,
        minCov: ::core::ffi::c_double,
        reads: *mut ReadSet,
        export: boolean,
        minLength: Coordinate,
        filename: *mut ::core::ffi::c_char,
    ) -> *mut boolean;
    fn removeLowLongCoverageNodesAndDenounceDubiousReads(
        graph: *mut Graph,
        minCov: ::core::ffi::c_double,
        reads: *mut ReadSet,
        dubious: *mut boolean,
        export: boolean,
        minLength: Coordinate,
        filename: *mut ::core::ffi::c_char,
    );
    fn removeLowCoverageReferenceNodes(
        graph: *mut Graph,
        minCov: ::core::ffi::c_double,
        minLongCov: ::core::ffi::c_double,
        reads: *mut ReadSet,
    );
    fn exportAMOSContigs(
        filename: *mut ::core::ffi::c_char,
        graph: *mut Graph,
        cutoff_length: Coordinate,
        reads: *mut ReadSet,
    );
    fn logFinalStats(
        graph: *mut Graph,
        minContigKmerLength: Coordinate,
        directory: *mut ::core::ffi::c_char,
    );
    fn exportUnusedReads(
        graph: *mut Graph,
        reads: *mut ReadSet,
        minContigKmerLength: Coordinate,
        filename: *mut ::core::ffi::c_char,
    );
    fn exportLongNodeMappings(
        filename: *mut ::core::ffi::c_char,
        graph: *mut Graph,
        reads: *mut ReadSet,
        minLength: Coordinate,
        seqReadInfo: *mut SequencesReader,
    );
    fn removeHighCoverageNodes(
        graph: *mut Graph,
        maxCov: ::core::ffi::c_double,
        export: boolean,
        minLength: Coordinate,
        filename: *mut ::core::ffi::c_char,
    );
    fn removeLowArcs(graph: *mut Graph, cutoff: ::core::ffi::c_double);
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
    fn setProgramName(name: *const ::core::ffi::c_char);
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn getSequenceLengths(reads: *mut ReadSet, wordLength: ::core::ffi::c_int) -> *mut ShortLength;
    fn convertSequences(rs: *mut ReadSet);
    fn importReadSet(filename: *mut ::core::ffi::c_char) -> *mut ReadSet;
    fn logInstructions(
        argc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
        directory: *mut ::core::ffi::c_char,
    );
    fn createReadPairingArray(reads: *mut ReadSet);
    fn pairedCategories(reads: *mut ReadSet) -> ::core::ffi::c_int;
    fn detachDubiousReads(reads: *mut ReadSet, dubiousReads: *mut boolean);
    fn destroyReadSet(reads: *mut ReadSet);
    fn importRoadMapArray(filename: *mut ::core::ffi::c_char) -> *mut RoadMapArray;
    fn destroyGraph(graph: *mut Graph);
    fn getWordLength(graph: *mut Graph) -> ::core::ffi::c_int;
    fn importGraph(filename: *mut ::core::ffi::c_char) -> *mut Graph;
    fn exportGraph(
        filename: *mut ::core::ffi::c_char,
        graph: *mut Graph,
        sequences: *mut TightString,
    );
    fn setInsertLengths(
        graph: *mut Graph,
        cat: Category,
        insertLength: Coordinate,
        insertLength_std_dev: Coordinate,
    );
    fn activateGapMarkers(graph: *mut Graph);
    fn setUnreliableConnectionCutoff(val: ::core::ffi::c_int);
    fn setPairedExpFraction(x: ::core::ffi::c_double);
    fn importCnyReadSet(filename: *mut ::core::ffi::c_char) -> *mut ReadSet;
    fn destroyPreGraph_pg(preGraph: *mut PreGraph);
    fn exportPreGraph_pg(filename: *mut ::core::ffi::c_char, preGraph: *mut PreGraph);
    fn newPreGraph_pg(
        rdmaps: *mut RoadMapArray,
        seqReadInfo: *mut SequencesReader,
    ) -> *mut PreGraph;
    fn concatenatePreGraph_pg(preGraph: *mut PreGraph);
    fn clipTips_pg(preGraph: *mut PreGraph);
    fn importPreGraph(
        preGraphFilename: *mut ::core::ffi::c_char,
        reads: *mut ReadSet,
        roadmapFilename: *mut ::core::ffi::c_char,
        readTracking: boolean,
        accelerationBits: ::core::ffi::c_short,
    ) -> *mut Graph;
    fn importConnectedGraph(
        connectedGraphFilename: *mut ::core::ffi::c_char,
        reads: *mut ReadSet,
        roadmapFilename: *mut ::core::ffi::c_char,
        readTracking: boolean,
        accelerationBits: ::core::ffi::c_short,
    ) -> *mut Graph;
    fn concatenateGraph(graph: *mut Graph);
    fn clipTipsHard(graph: *mut Graph, conserveLong: boolean);
    fn correctGraph(
        graph: *mut Graph,
        sequenceLengths: *mut ShortLength,
        sequenceCategories: *mut Category,
        conserveLong: boolean,
    );
    fn setMaxReadLength(value: ::core::ffi::c_int);
    fn setMaxGaps(value: ::core::ffi::c_int);
    fn setMaxDivergence(value: ::core::ffi::c_double);
    fn setLocalMaxReadLength(value: ::core::ffi::c_int);
    fn setLocalMaxGaps(value: ::core::ffi::c_int);
    fn setLocalMaxDivergence(value: ::core::ffi::c_double);
    fn readCoherentGraph(
        graph: *mut Graph,
        isUnique: Option<unsafe extern "C" fn(*mut Node) -> boolean>,
        coverage: ::core::ffi::c_double,
        reads: *mut ReadSet,
    );
    fn isUniqueSolexa(node: *mut Node) -> boolean;
    fn setMultiplicityCutoff(value: ::core::ffi::c_int);
    fn exploitShortReadPairs(
        graph: *mut Graph,
        reads: *mut ReadSet,
        dubious: *mut boolean,
        shadows: *mut boolean,
        force_jumps: boolean,
    );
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

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub type Codon = ::core::ffi::c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;

pub type SequencesReader = sequencesReader_st;

pub type Annotation = annotation_st;

pub type RoadMap = roadmap_st;

pub type RoadMapArray = roadMapArray_st;

pub type PreGraph = preGraph_st;

pub type Node = node_st;

pub type Graph = graph_st;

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

pub const R_OK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;

pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const VERSION_NUMBER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const RELEASE_NUMBER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const UPDATE_NUMBER: ::core::ffi::c_int = 10 as ::core::ffi::c_int;

pub const REFERENCE: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int;

unsafe extern "C" fn printUsage() {
    puts(b"Usage:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"./velvetg directory [options]\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\tdirectory\t\t\t: working directory name\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Standard options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t-cov_cutoff <floating-point|auto>\t: removal of low coverage nodes AFTER tour bus or allow the system to infer it\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\t\t(default: no removal)\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t-ins_length <integer>\t\t: expected distance between two paired end reads (default: no read pairing)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-read_trkg <yes|no>\t\t: tracking of short read positions in assembly (default: no tracking)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-min_contig_lgth <integer>\t: minimum contig length exported to contigs.fa file (default: hash length * 2)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-amos_file <yes|no>\t\t: export assembly to AMOS file (default: no export)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-exp_cov <floating point|auto>\t: expected coverage of unique regions or allow the system to infer it\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t\t(default: no long or paired-end read resolution)\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-long_cov_cutoff <floating-point>: removal of nodes with low long-read coverage AFTER tour bus\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\t\t(default: no removal)\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Advanced options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t-ins_length* <integer>\t\t: expected distance between two paired-end reads in the respective short-read dataset (default: no read pairing)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-ins_length_long <integer>\t: expected distance between two long paired-end reads (default: no read pairing)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-ins_length*_sd <integer>\t: est. standard deviation of respective dataset (default: 10% of corresponding length)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t\t[replace '*' by nothing, '2' or '_long' as necessary]\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-scaffolding <yes|no>\t\t: scaffolding of contigs used paired end information (default: on)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-max_branch_length <integer>\t: maximum length in base pair of bubble (default: 100)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-max_divergence <floating-point>: maximum divergence rate between two branches in a bubble (default: 0.2)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-max_gap_count <integer>\t: maximum number of gaps allowed in the alignment of the two branches of a bubble (default: 3)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-min_pair_count <integer>\t: minimum number of paired end connections to justify the scaffolding of two long contigs (default: 5)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-max_coverage <floating point>\t: removal of high coverage nodes AFTER tour bus (default: no removal)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-coverage_mask <int>\t: minimum coverage required for confident regions of contigs (default: 1)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-long_mult_cutoff <int>\t\t: minimum number of long reads required to merge contigs (default: 2)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-unused_reads <yes|no>\t\t: export unused reads in UnusedReads.fa file (default: no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-alignments <yes|no>\t\t: export a summary of contig alignment to the reference sequences (default: no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-exportFiltered <yes|no>\t: export the long nodes which were eliminated by the coverage filters (default: no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-clean <yes|no>\t\t\t: remove all the intermediary files which are useless for recalculation (default : no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-very_clean <yes|no>\t\t: remove all the intermediary files (no recalculation possible) (default: no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-paired_exp_fraction <double>\t: remove all the paired end connections which less than the specified fraction of the expected count (default: 0.1)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-shortMatePaired* <yes|no>\t: for mate-pair libraries, indicate that the library might be contaminated with paired-end reads (default no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-conserveLong <yes|no>\t\t: preserve sequences with long reads in them (default no)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Output:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\tdirectory/contigs.fa\t\t: fasta file of contigs longer than twice hash length\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\tdirectory/stats.txt\t\t: stats file (tab-spaced) useful for determining appropriate coverage cutoff\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\tdirectory/LastGraph\t\t: special formatted file with all the information on the final graph\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\tdirectory/velvet_asm.afg\t: (if requested) AMOS compatible assembly file\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}

#[cfg(not(feature = "openmp"))]
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut sequences: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut rdmaps: *mut RoadMapArray = ::core::ptr::null_mut::<RoadMapArray>();
    let mut preGraph: *mut PreGraph = ::core::ptr::null_mut::<PreGraph>();
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut graphFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut connectedGraphFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut preGraphFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut seqFilename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut roadmapFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lowCovContigsFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut highCovContigsFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut coverageCutoff: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut longCoverageCutoff: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut maxCoverageCutoff: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut expectedCoverage: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut minContigLength: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut minContigKmerLength: Coordinate = 0;
    let mut dubious: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut insertLength: [Coordinate; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut insertLengthLong: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut std_dev: [Coordinate; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut std_dev_long: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut accelerationBits: ::core::ffi::c_short = 24 as ::core::ffi::c_short;
    let mut readTracking: boolean = false_0 as boolean;
    let mut exportAssembly: boolean = false_0 as boolean;
    let mut unusedReads: boolean = false_0 as boolean;
    let mut estimateCoverage: boolean = false_0 as boolean;
    let mut estimateCutoff: boolean = false_0 as boolean;
    let mut exportAlignments: boolean = false_0 as boolean;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut arg_index: ::core::ffi::c_int = 0;
    let mut arg_int: ::core::ffi::c_int = 0;
    let mut arg_double: ::core::ffi::c_double = 0.;
    let mut arg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sequenceLengths: *mut ShortLength = ::core::ptr::null_mut::<ShortLength>();
    let mut cat: Category = 0;
    let mut scaffolding: boolean = true_0 as boolean;
    let mut pebbleRounds: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut exportFilteredNodes: boolean = false_0 as boolean;
    let mut clean: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut conserveLong: boolean = false_0 as boolean;
    let mut shadows: [boolean; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut coverageMask: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut seqReadInfo: *mut SequencesReader = ::core::ptr::null_mut::<SequencesReader>();
    setProgramName(b"velvetg\0" as *const u8 as *const ::core::ffi::c_char);
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        insertLength[cat as usize] = -(1 as ::core::ffi::c_int) as Coordinate;
        std_dev[cat as usize] = -(1 as ::core::ffi::c_int) as Coordinate;
        shadows[cat as usize] = false_0 as boolean;
        cat += 1;
    }
    if argc == 1 as ::core::ffi::c_int {
        puts(
            b"velvetg - de Bruijn graph construction, error removal and repeat resolution\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Version %i.%i.%2.2i\n\0" as *const u8 as *const ::core::ffi::c_char,
            VERSION_NUMBER,
            RELEASE_NUMBER,
            UPDATE_NUMBER,
        );
        puts(
            b"Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        puts(
            b"This is free software; see the source for copying conditions.  There is NO\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        puts(
            b"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        puts(b"Compilation settings:\0" as *const u8 as *const ::core::ffi::c_char);
        printf(
            b"CATEGORIES = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            CATEGORIES,
        );
        printf(
            b"MAXKMERLENGTH = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            MAXKMERLENGTH,
        );
        #[cfg(feature = "openmp")]
        puts(c"OPENMP".as_ptr());
        #[cfg(feature = "long-sequences")]
        puts(c"LONGSEQUENCES".as_ptr());
        #[cfg(feature = "big-assembly")]
        puts(c"BIGASSEMBLY".as_ptr());
        #[cfg(feature = "color")]
        puts(c"COLOR".as_ptr());
        #[cfg(feature = "debug-assembly")]
        puts(c"DEBUG".as_ptr());
        puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
        printUsage();
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"--help\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        printUsage();
        return 0 as ::core::ffi::c_int;
    }
    directory = *argv.offset(1 as ::core::ffi::c_int as isize);
    graphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    connectedGraphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    preGraphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    roadmapFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    seqFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    lowCovContigsFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    highCovContigsFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    arg_index = 2 as ::core::ffi::c_int;
    while arg_index < argc {
        let fresh6 = arg_index;
        arg_index = arg_index + 1;
        arg = *argv.offset(fresh6 as isize);
        if arg_index >= argc {
            velvetLog(
                b"Unusual number of arguments!\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printUsage();
            crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
        }
        if strcmp(
            arg,
            b"-cov_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"auto\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                estimateCutoff = true_0 as boolean;
            } else {
                sscanf(
                    *argv.offset(arg_index as isize),
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut coverageCutoff,
                );
            }
        } else if strcmp(
            arg,
            b"-long_cov_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longCoverageCutoff,
            );
        } else if strcmp(
            arg,
            b"-exp_cov\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"auto\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                estimateCoverage = true_0 as boolean;
                readTracking = true_0 as boolean;
            } else {
                sscanf(
                    *argv.offset(arg_index as isize),
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut expectedCoverage,
                );
                if expectedCoverage > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                    readTracking = true_0 as boolean;
                }
            }
        } else if strcmp(
            arg,
            b"-ins_length\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            insertLength[0 as ::core::ffi::c_int as usize] = longlong_var as Coordinate;
            if insertLength[0 as ::core::ffi::c_int as usize] < 0 as Coordinate {
                velvetLog(
                    b"Invalid insert length: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    insertLength[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-ins_length_sd\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            std_dev[0 as ::core::ffi::c_int as usize] = longlong_var as Coordinate;
            if std_dev[0 as ::core::ffi::c_int as usize] < 0 as Coordinate {
                velvetLog(
                    b"Invalid std deviation: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    std_dev[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-ins_length_long\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            insertLengthLong = longlong_var as Coordinate;
        } else if strcmp(
            arg,
            b"-ins_length_long_sd\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            std_dev_long = longlong_var as Coordinate;
        } else if strncmp(
            arg,
            b"-ins_length\0" as *const u8 as *const ::core::ffi::c_char,
            11 as size_t,
        ) == 0 as ::core::ffi::c_int
            && strchr(arg, 'd' as i32).is_null()
        {
            sscanf(
                arg,
                b"-ins_length%hi\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut short_var,
            );
            cat = short_var as Category;
            if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                || cat as ::core::ffi::c_int > CATEGORIES
            {
                velvetLog(
                    b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            insertLength[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
                longlong_var as Coordinate;
            if insertLength[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                < 0 as Coordinate
            {
                velvetLog(
                    b"Invalid insert length: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    insertLength[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strncmp(
            arg,
            b"-ins_length\0" as *const u8 as *const ::core::ffi::c_char,
            11 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                arg,
                b"-ins_length%hi_sd\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut short_var,
            );
            cat = short_var as Category;
            if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                || cat as ::core::ffi::c_int > CATEGORIES
            {
                velvetLog(
                    b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            std_dev[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
                longlong_var as Coordinate;
            if std_dev[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                < 0 as Coordinate
            {
                velvetLog(
                    b"Invalid std deviation: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    std_dev[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-read_trkg\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            readTracking = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-scaffolding\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            scaffolding = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-exportFiltered\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            exportFilteredNodes = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-amos_file\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            exportAssembly = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-alignments\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            exportAlignments = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-min_contig_lgth\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            minContigLength = longlong_var as Coordinate;
        } else if strcmp(
            arg,
            b"-coverage_mask\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            coverageMask = longlong_var as IDnum as ::core::ffi::c_int;
        } else if strcmp(
            arg,
            b"-accel_bits\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%hi\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut accelerationBits,
            );
            if (accelerationBits as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                velvetLog(
                    b"Illegal acceleration parameter: %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *argv.offset(arg_index as isize),
                );
                printUsage();
                return -(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-max_branch_length\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setMaxReadLength(arg_int);
            setLocalMaxReadLength(arg_int);
        } else if strcmp(
            arg,
            b"-max_divergence\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_double,
            );
            setMaxDivergence(arg_double);
            setLocalMaxDivergence(arg_double);
        } else if strcmp(
            arg,
            b"-max_gap_count\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setMaxGaps(arg_int);
            setLocalMaxGaps(arg_int);
        } else if strcmp(
            arg,
            b"-min_pair_count\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setUnreliableConnectionCutoff(arg_int);
        } else if strcmp(
            arg,
            b"-max_coverage\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut maxCoverageCutoff,
            );
        } else if strcmp(
            arg,
            b"-long_mult_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setMultiplicityCutoff(arg_int);
        } else if strcmp(
            arg,
            b"-paired_exp_fraction\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_double,
            );
            setPairedExpFraction(arg_double);
        } else if strcmp(arg, b"-clean\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                clean = 1 as ::core::ffi::c_int;
            }
        } else if strcmp(
            arg,
            b"-very_clean\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                clean = 2 as ::core::ffi::c_int;
            }
        } else if strcmp(
            arg,
            b"-conserveLong\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                conserveLong = 2 as boolean;
            }
        } else if strcmp(
            arg,
            b"-unused_reads\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            unusedReads = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
            if unusedReads != 0 {
                readTracking = true_0 as boolean;
            }
        } else if strcmp(
            arg,
            b"-shortMatePaired\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            shadows[0 as ::core::ffi::c_int as usize] =
                (strcmp(
                    *argv.offset(arg_index as isize),
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
        } else if strncmp(
            arg,
            b"-shortMatePaired\0" as *const u8 as *const ::core::ffi::c_char,
            16 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                arg,
                b"-shortMatePaired%hi\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut short_var,
            );
            cat = short_var as Category;
            if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                || cat as ::core::ffi::c_int > CATEGORIES
            {
                velvetLog(
                    b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            shadows[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
                (strcmp(
                    *argv.offset(arg_index as isize),
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
        } else if strcmp(arg, b"--help\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            printUsage();
            return 0 as ::core::ffi::c_int;
        } else {
            velvetLog(
                b"Unknown option: %s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                arg,
            );
            printUsage();
            return 1 as ::core::ffi::c_int;
        }
        arg_index += 1;
    }
    logInstructions(argc, argv, directory);
    seqReadInfo = callocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<SequencesReader>() as size_t,
        b"SequencesReader\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut SequencesReader;
    strcpy(seqFilename, directory);
    strcat(
        seqFilename,
        b"/CnyUnifiedSeq\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if access(seqFilename, R_OK) == 0 as ::core::ffi::c_int {
        (*seqReadInfo).m_bIsBinary = true_0 as boolean;
    } else {
        (*seqReadInfo).m_bIsBinary = false_0 as boolean;
        strcpy(seqFilename, directory);
        strcat(
            seqFilename,
            b"/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*seqReadInfo).m_seqFilename = seqFilename;
    strcpy(roadmapFilename, directory);
    strcat(
        roadmapFilename,
        b"/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(preGraphFilename, directory);
    strcat(
        preGraphFilename,
        b"/PreGraph\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(connectedGraphFilename, directory);
    strcat(
        connectedGraphFilename,
        b"/ConnectedGraph\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if readTracking == 0 {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph2\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    strcpy(lowCovContigsFilename, directory);
    strcat(
        lowCovContigsFilename,
        b"/lowCoverageContigs.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(highCovContigsFilename, directory);
    strcat(
        highCovContigsFilename,
        b"/highCoverageContigs.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    file = fopen(
        graphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !file.is_null() {
        fclose(file);
        graph = importGraph(graphFilename);
    } else {
        file = fopen(
            connectedGraphFilename,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !file.is_null() {
            fclose(file);
            if (*seqReadInfo).m_bIsBinary != 0 {
                sequences = importCnyReadSet(seqFilename);
            } else {
                sequences = importReadSet(seqFilename);
                convertSequences(sequences);
            }
            (*seqReadInfo).m_sequences = sequences;
            graph = importConnectedGraph(
                connectedGraphFilename,
                sequences,
                roadmapFilename,
                readTracking,
                accelerationBits,
            );
            sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
            correctGraph(
                graph,
                sequenceLengths,
                (*sequences).categories,
                conserveLong,
            );
            exportGraph(graphFilename, graph, (*sequences).tSequences);
        } else {
            file = fopen(
                preGraphFilename,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !file.is_null() {
                fclose(file);
                if (*seqReadInfo).m_bIsBinary != 0 {
                    sequences = importCnyReadSet(seqFilename);
                } else {
                    sequences = importReadSet(seqFilename);
                    convertSequences(sequences);
                }
                (*seqReadInfo).m_sequences = sequences;
                graph = importPreGraph(
                    preGraphFilename,
                    sequences,
                    roadmapFilename,
                    readTracking,
                    accelerationBits,
                );
                sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
                correctGraph(
                    graph,
                    sequenceLengths,
                    (*sequences).categories,
                    conserveLong,
                );
                exportGraph(graphFilename, graph, (*sequences).tSequences);
            } else {
                file = fopen(
                    roadmapFilename,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if !file.is_null() {
                    fclose(file);
                    rdmaps = importRoadMapArray(roadmapFilename);
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        sequences = importCnyReadSet(seqFilename);
                        (*seqReadInfo).m_sequences = sequences;
                    }
                    preGraph = newPreGraph_pg(rdmaps, seqReadInfo);
                    concatenatePreGraph_pg(preGraph);
                    if conserveLong == 0 {
                        clipTips_pg(preGraph);
                    }
                    exportPreGraph_pg(preGraphFilename, preGraph);
                    destroyPreGraph_pg(preGraph);
                    if (*seqReadInfo).m_bIsBinary == 0 {
                        sequences = importReadSet(seqFilename);
                        convertSequences(sequences);
                        (*seqReadInfo).m_sequences = sequences;
                    }
                    graph = importPreGraph(
                        preGraphFilename,
                        sequences,
                        roadmapFilename,
                        readTracking,
                        accelerationBits,
                    );
                    sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
                    correctGraph(
                        graph,
                        sequenceLengths,
                        (*sequences).categories,
                        conserveLong,
                    );
                    exportGraph(graphFilename, graph, (*sequences).tSequences);
                } else {
                    velvetLog(
                        b"No Roadmap file to build upon! Please run velveth (see manual)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        if insertLength[cat as usize] > -(1 as ::core::ffi::c_int) as Coordinate
            && std_dev[cat as usize] < 0 as Coordinate
        {
            std_dev[cat as usize] = insertLength[cat as usize] / 10 as Coordinate;
        }
        setInsertLengths(
            graph,
            cat,
            insertLength[cat as usize],
            std_dev[cat as usize],
        );
        cat += 1;
    }
    if insertLengthLong > -(1 as ::core::ffi::c_int) as Coordinate && std_dev_long < 0 as Coordinate
    {
        std_dev_long = insertLengthLong / 10 as Coordinate;
    }
    setInsertLengths(
        graph,
        CATEGORIES as Category,
        insertLengthLong,
        std_dev_long,
    );
    if expectedCoverage < 0 as ::core::ffi::c_int as ::core::ffi::c_double
        && estimateCoverage as ::core::ffi::c_int == true_0
    {
        expectedCoverage = estimated_cov(graph, directory);
        if coverageCutoff < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            coverageCutoff = expectedCoverage / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
            estimateCutoff = true_0 as boolean;
        }
    } else {
        estimateCoverage = false_0 as boolean;
        if coverageCutoff < 0 as ::core::ffi::c_int as ::core::ffi::c_double
            && estimateCutoff as ::core::ffi::c_int != 0
        {
            coverageCutoff =
                estimated_cov(graph, directory) / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
        } else {
            estimateCutoff = false_0 as boolean;
        }
    }
    if coverageCutoff < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        velvetLog(
            b"WARNING: NO COVERAGE CUTOFF PROVIDED\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"Velvet will probably leave behind many detectable errors\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"See manual for instructions on how to set the coverage cutoff parameter\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if sequences.is_null() {
        if (*seqReadInfo).m_bIsBinary != 0 {
            sequences = importCnyReadSet(seqFilename);
        } else {
            sequences = importReadSet(seqFilename);
            convertSequences(sequences);
        }
        (*seqReadInfo).m_sequences = sequences;
    }
    if minContigLength < (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate {
        minContigKmerLength = getWordLength(graph) as Coordinate;
    } else {
        minContigKmerLength =
            minContigLength - getWordLength(graph) as Coordinate + 1 as Coordinate;
    }
    dubious = removeLowCoverageNodesAndDenounceDubiousReads(
        graph,
        coverageCutoff,
        sequences,
        exportFilteredNodes,
        minContigKmerLength,
        lowCovContigsFilename,
    );
    removeLowLongCoverageNodesAndDenounceDubiousReads(
        graph,
        longCoverageCutoff,
        sequences,
        dubious,
        exportFilteredNodes,
        minContigKmerLength,
        lowCovContigsFilename,
    );
    removeHighCoverageNodes(
        graph,
        maxCoverageCutoff,
        exportFilteredNodes,
        minContigKmerLength,
        highCovContigsFilename,
    );
    clipTipsHard(graph, conserveLong);
    if (*sequences).readCount > 0 as IDnum
        && *(*sequences)
            .categories
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == REFERENCE
    {
        removeLowArcs(graph, coverageCutoff);
    }
    if expectedCoverage > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        readCoherentGraph(
            graph,
            Some(isUniqueSolexa as unsafe extern "C" fn(*mut Node) -> boolean),
            expectedCoverage,
            sequences,
        );
        createReadPairingArray(sequences);
        pebbleRounds += pairedCategories(sequences);
        detachDubiousReads(sequences, dubious);
        activateGapMarkers(graph);
        while pebbleRounds > 0 as ::core::ffi::c_int {
            exploitShortReadPairs(
                graph,
                sequences,
                dubious,
                &raw mut shadows as *mut boolean,
                scaffolding,
            );
            pebbleRounds -= 1;
        }
    } else {
        velvetLog(
            b"WARNING: NO EXPECTED COVERAGE PROVIDED\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"Velvet will be unable to resolve any repeats\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"See manual for instructions on how to set the expected coverage parameter\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if !dubious.is_null() {
        free(dubious as *mut ::core::ffi::c_void);
    }
    concatenateGraph(graph);
    removeLowCoverageReferenceNodes(graph, coverageCutoff, longCoverageCutoff, sequences);
    strcpy(graphFilename, directory);
    strcat(
        graphFilename,
        b"/contigs.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
    exportLongNodeSequences(
        graphFilename,
        graph,
        minContigKmerLength,
        sequences,
        sequenceLengths,
        coverageMask as IDnum,
    );
    if exportAlignments != 0 {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/contig-alignments.psa\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exportLongNodeMappings(
            graphFilename,
            graph,
            sequences,
            minContigKmerLength,
            seqReadInfo,
        );
    }
    strcpy(graphFilename, directory);
    strcat(
        graphFilename,
        b"/stats.txt\0" as *const u8 as *const ::core::ffi::c_char,
    );
    displayGeneralStatistics(graph, graphFilename, sequences);
    if clean == 0 as ::core::ffi::c_int {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/LastGraph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exportGraph(graphFilename, graph, (*sequences).tSequences);
    }
    if exportAssembly != 0 {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/velvet_asm.afg\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exportAMOSContigs(graphFilename, graph, minContigKmerLength, sequences);
    }
    if unusedReads != 0 {
        exportUnusedReads(graph, sequences, minContigKmerLength, directory);
    }
    if estimateCoverage != 0 {
        velvetLog(
            b"Estimated Coverage = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
            expectedCoverage,
        );
    }
    if estimateCutoff != 0 {
        velvetLog(
            b"Estimated Coverage cutoff = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
            coverageCutoff,
        );
    }
    logFinalStats(graph, minContigKmerLength, directory);
    if clean > 0 as ::core::ffi::c_int {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/LastGraph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
    }
    if clean > 1 as ::core::ffi::c_int {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph2\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
    }
    free(sequenceLengths as *mut ::core::ffi::c_void);
    destroyGraph(graph);
    free(graphFilename as *mut ::core::ffi::c_void);
    free(connectedGraphFilename as *mut ::core::ffi::c_void);
    free(preGraphFilename as *mut ::core::ffi::c_void);
    free(seqFilename as *mut ::core::ffi::c_void);
    free(roadmapFilename as *mut ::core::ffi::c_void);
    free(lowCovContigsFilename as *mut ::core::ffi::c_void);
    free(highCovContigsFilename as *mut ::core::ffi::c_void);
    destroyReadSet(sequences);
    if !seqReadInfo.is_null() {
        free(seqReadInfo as *mut ::core::ffi::c_void);
    }
    return 0 as ::core::ffi::c_int;
}

#[cfg(feature = "openmp")]
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut sequences: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut rdmaps: *mut RoadMapArray = ::core::ptr::null_mut::<RoadMapArray>();
    let mut preGraph: *mut PreGraph = ::core::ptr::null_mut::<PreGraph>();
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut graphFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut connectedGraphFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut preGraphFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut seqFilename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut roadmapFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lowCovContigsFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut highCovContigsFilename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut coverageCutoff: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut longCoverageCutoff: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut maxCoverageCutoff: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut expectedCoverage: ::core::ffi::c_double =
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    let mut minContigLength: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut minContigKmerLength: Coordinate = 0;
    let mut dubious: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut insertLength: [Coordinate; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut insertLengthLong: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut std_dev: [Coordinate; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut std_dev_long: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut accelerationBits: ::core::ffi::c_short = 24 as ::core::ffi::c_short;
    let mut readTracking: boolean = false_0 as boolean;
    let mut exportAssembly: boolean = false_0 as boolean;
    let mut unusedReads: boolean = false_0 as boolean;
    let mut estimateCoverage: boolean = false_0 as boolean;
    let mut estimateCutoff: boolean = false_0 as boolean;
    let mut exportAlignments: boolean = false_0 as boolean;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut arg_index: ::core::ffi::c_int = 0;
    let mut arg_int: ::core::ffi::c_int = 0;
    let mut arg_double: ::core::ffi::c_double = 0.;
    let mut arg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sequenceLengths: *mut ShortLength = ::core::ptr::null_mut::<ShortLength>();
    let mut cat: Category = 0;
    let mut scaffolding: boolean = true_0 as boolean;
    let mut pebbleRounds: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut exportFilteredNodes: boolean = false_0 as boolean;
    let mut clean: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut conserveLong: boolean = false_0 as boolean;
    let mut shadows: [boolean; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut coverageMask: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut seqReadInfo: *mut SequencesReader = ::core::ptr::null_mut::<SequencesReader>();
    setProgramName(b"velvetg\0" as *const u8 as *const ::core::ffi::c_char);
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        insertLength[cat as usize] = -(1 as ::core::ffi::c_int) as Coordinate;
        std_dev[cat as usize] = -(1 as ::core::ffi::c_int) as Coordinate;
        shadows[cat as usize] = false_0 as boolean;
        cat += 1;
    }
    if argc == 1 as ::core::ffi::c_int {
        puts(
            b"velvetg - de Bruijn graph construction, error removal and repeat resolution\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Version %i.%i.%2.2i\n\0" as *const u8 as *const ::core::ffi::c_char,
            VERSION_NUMBER,
            RELEASE_NUMBER,
            UPDATE_NUMBER,
        );
        puts(
            b"Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        puts(
            b"This is free software; see the source for copying conditions.  There is NO\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        puts(
            b"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        puts(b"Compilation settings:\0" as *const u8 as *const ::core::ffi::c_char);
        printf(
            b"CATEGORIES = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            CATEGORIES,
        );
        printf(
            b"MAXKMERLENGTH = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            MAXKMERLENGTH,
        );
        #[cfg(feature = "openmp")]
        puts(c"OPENMP".as_ptr());
        #[cfg(feature = "long-sequences")]
        puts(c"LONGSEQUENCES".as_ptr());
        #[cfg(feature = "big-assembly")]
        puts(c"BIGASSEMBLY".as_ptr());
        #[cfg(feature = "color")]
        puts(c"COLOR".as_ptr());
        #[cfg(feature = "debug-assembly")]
        puts(c"DEBUG".as_ptr());
        puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
        printUsage();
        return 1 as ::core::ffi::c_int;
    }
    if strcmp(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"--help\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        printUsage();
        return 0 as ::core::ffi::c_int;
    }
    directory = *argv.offset(1 as ::core::ffi::c_int as isize);
    graphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    connectedGraphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    preGraphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    roadmapFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    seqFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    lowCovContigsFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    highCovContigsFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    arg_index = 2 as ::core::ffi::c_int;
    while arg_index < argc {
        let fresh6 = arg_index;
        arg_index = arg_index + 1;
        arg = *argv.offset(fresh6 as isize);
        if arg_index >= argc {
            velvetLog(
                b"Unusual number of arguments!\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printUsage();
            crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
        }
        if strcmp(
            arg,
            b"-cov_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"auto\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                estimateCutoff = true_0 as boolean;
            } else {
                sscanf(
                    *argv.offset(arg_index as isize),
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut coverageCutoff,
                );
            }
        } else if strcmp(
            arg,
            b"-long_cov_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longCoverageCutoff,
            );
        } else if strcmp(
            arg,
            b"-exp_cov\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"auto\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                estimateCoverage = true_0 as boolean;
                readTracking = true_0 as boolean;
            } else {
                sscanf(
                    *argv.offset(arg_index as isize),
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut expectedCoverage,
                );
                if expectedCoverage > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                    readTracking = true_0 as boolean;
                }
            }
        } else if strcmp(
            arg,
            b"-ins_length\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            insertLength[0 as ::core::ffi::c_int as usize] = longlong_var as Coordinate;
            if insertLength[0 as ::core::ffi::c_int as usize] < 0 as Coordinate {
                velvetLog(
                    b"Invalid insert length: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    insertLength[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-ins_length_sd\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            std_dev[0 as ::core::ffi::c_int as usize] = longlong_var as Coordinate;
            if std_dev[0 as ::core::ffi::c_int as usize] < 0 as Coordinate {
                velvetLog(
                    b"Invalid std deviation: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    std_dev[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-ins_length_long\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            insertLengthLong = longlong_var as Coordinate;
        } else if strcmp(
            arg,
            b"-ins_length_long_sd\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            std_dev_long = longlong_var as Coordinate;
        } else if strncmp(
            arg,
            b"-ins_length\0" as *const u8 as *const ::core::ffi::c_char,
            11 as size_t,
        ) == 0 as ::core::ffi::c_int
            && strchr(arg, 'd' as i32).is_null()
        {
            sscanf(
                arg,
                b"-ins_length%hi\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut short_var,
            );
            cat = short_var as Category;
            if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                || cat as ::core::ffi::c_int > CATEGORIES
            {
                velvetLog(
                    b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            insertLength[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
                longlong_var as Coordinate;
            if insertLength[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                < 0 as Coordinate
            {
                velvetLog(
                    b"Invalid insert length: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    insertLength[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strncmp(
            arg,
            b"-ins_length\0" as *const u8 as *const ::core::ffi::c_char,
            11 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                arg,
                b"-ins_length%hi_sd\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut short_var,
            );
            cat = short_var as Category;
            if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                || cat as ::core::ffi::c_int > CATEGORIES
            {
                velvetLog(
                    b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            std_dev[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
                longlong_var as Coordinate;
            if std_dev[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                < 0 as Coordinate
            {
                velvetLog(
                    b"Invalid std deviation: %lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                    std_dev[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_longlong,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-read_trkg\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            readTracking = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-scaffolding\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            scaffolding = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-exportFiltered\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            exportFilteredNodes = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-amos_file\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            exportAssembly = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-alignments\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            exportAlignments = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
        } else if strcmp(
            arg,
            b"-min_contig_lgth\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            minContigLength = longlong_var as Coordinate;
        } else if strcmp(
            arg,
            b"-coverage_mask\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut longlong_var,
            );
            coverageMask = longlong_var as IDnum as ::core::ffi::c_int;
        } else if strcmp(
            arg,
            b"-accel_bits\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%hi\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut accelerationBits,
            );
            if (accelerationBits as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                velvetLog(
                    b"Illegal acceleration parameter: %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *argv.offset(arg_index as isize),
                );
                printUsage();
                return -(1 as ::core::ffi::c_int);
            }
        } else if strcmp(
            arg,
            b"-max_branch_length\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setMaxReadLength(arg_int);
            setLocalMaxReadLength(arg_int);
        } else if strcmp(
            arg,
            b"-max_divergence\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_double,
            );
            setMaxDivergence(arg_double);
            setLocalMaxDivergence(arg_double);
        } else if strcmp(
            arg,
            b"-max_gap_count\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setMaxGaps(arg_int);
            setLocalMaxGaps(arg_int);
        } else if strcmp(
            arg,
            b"-min_pair_count\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setUnreliableConnectionCutoff(arg_int);
        } else if strcmp(
            arg,
            b"-max_coverage\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut maxCoverageCutoff,
            );
        } else if strcmp(
            arg,
            b"-long_mult_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_int,
            );
            setMultiplicityCutoff(arg_int);
        } else if strcmp(
            arg,
            b"-paired_exp_fraction\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                *argv.offset(arg_index as isize),
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut arg_double,
            );
            setPairedExpFraction(arg_double);
        } else if strcmp(arg, b"-clean\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                clean = 1 as ::core::ffi::c_int;
            }
        } else if strcmp(
            arg,
            b"-very_clean\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                clean = 2 as ::core::ffi::c_int;
            }
        } else if strcmp(
            arg,
            b"-conserveLong\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            if strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                conserveLong = 2 as boolean;
            }
        } else if strcmp(
            arg,
            b"-unused_reads\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            unusedReads = (strcmp(
                *argv.offset(arg_index as isize),
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as boolean;
            if unusedReads != 0 {
                readTracking = true_0 as boolean;
            }
        } else if strcmp(
            arg,
            b"-shortMatePaired\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            shadows[0 as ::core::ffi::c_int as usize] =
                (strcmp(
                    *argv.offset(arg_index as isize),
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
        } else if strncmp(
            arg,
            b"-shortMatePaired\0" as *const u8 as *const ::core::ffi::c_char,
            16 as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            sscanf(
                arg,
                b"-shortMatePaired%hi\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut short_var,
            );
            cat = short_var as Category;
            if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                || cat as ::core::ffi::c_int > CATEGORIES
            {
                velvetLog(
                    b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            shadows[(cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
                (strcmp(
                    *argv.offset(arg_index as isize),
                    b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
        } else if strcmp(arg, b"--help\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            printUsage();
            return 0 as ::core::ffi::c_int;
        } else {
            velvetLog(
                b"Unknown option: %s;\n\0" as *const u8 as *const ::core::ffi::c_char,
                arg,
            );
            printUsage();
            return 1 as ::core::ffi::c_int;
        }
        arg_index += 1;
    }
    logInstructions(argc, argv, directory);
    seqReadInfo = callocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<SequencesReader>() as size_t,
        b"SequencesReader\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut SequencesReader;
    strcpy(seqFilename, directory);
    strcat(
        seqFilename,
        b"/CnyUnifiedSeq\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if access(seqFilename, R_OK) == 0 as ::core::ffi::c_int {
        (*seqReadInfo).m_bIsBinary = true_0 as boolean;
    } else {
        (*seqReadInfo).m_bIsBinary = false_0 as boolean;
        strcpy(seqFilename, directory);
        strcat(
            seqFilename,
            b"/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*seqReadInfo).m_seqFilename = seqFilename;
    strcpy(roadmapFilename, directory);
    strcat(
        roadmapFilename,
        b"/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(preGraphFilename, directory);
    strcat(
        preGraphFilename,
        b"/PreGraph\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(connectedGraphFilename, directory);
    strcat(
        connectedGraphFilename,
        b"/ConnectedGraph\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if readTracking == 0 {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph2\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    strcpy(lowCovContigsFilename, directory);
    strcat(
        lowCovContigsFilename,
        b"/lowCoverageContigs.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(highCovContigsFilename, directory);
    strcat(
        highCovContigsFilename,
        b"/highCoverageContigs.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    file = fopen(
        graphFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !file.is_null() {
        fclose(file);
        graph = importGraph(graphFilename);
    } else {
        file = fopen(
            connectedGraphFilename,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !file.is_null() {
            fclose(file);
            if (*seqReadInfo).m_bIsBinary != 0 {
                sequences = importCnyReadSet(seqFilename);
            } else {
                sequences = importReadSet(seqFilename);
                convertSequences(sequences);
            }
            (*seqReadInfo).m_sequences = sequences;
            graph = importConnectedGraph(
                connectedGraphFilename,
                sequences,
                roadmapFilename,
                readTracking,
                accelerationBits,
            );
            sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
            correctGraph(
                graph,
                sequenceLengths,
                (*sequences).categories,
                conserveLong,
            );
            exportGraph(graphFilename, graph, (*sequences).tSequences);
        } else {
            file = fopen(
                preGraphFilename,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !file.is_null() {
                fclose(file);
                if (*seqReadInfo).m_bIsBinary != 0 {
                    sequences = importCnyReadSet(seqFilename);
                } else {
                    sequences = importReadSet(seqFilename);
                    convertSequences(sequences);
                }
                (*seqReadInfo).m_sequences = sequences;
                graph = importPreGraph(
                    preGraphFilename,
                    sequences,
                    roadmapFilename,
                    readTracking,
                    accelerationBits,
                );
                sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
                correctGraph(
                    graph,
                    sequenceLengths,
                    (*sequences).categories,
                    conserveLong,
                );
                exportGraph(graphFilename, graph, (*sequences).tSequences);
            } else {
                file = fopen(
                    roadmapFilename,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if !file.is_null() {
                    fclose(file);
                    rdmaps = importRoadMapArray(roadmapFilename);
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        sequences = importCnyReadSet(seqFilename);
                        (*seqReadInfo).m_sequences = sequences;
                    }
                    preGraph = newPreGraph_pg(rdmaps, seqReadInfo);
                    concatenatePreGraph_pg(preGraph);
                    if conserveLong == 0 {
                        clipTips_pg(preGraph);
                    }
                    exportPreGraph_pg(preGraphFilename, preGraph);
                    destroyPreGraph_pg(preGraph);
                    if (*seqReadInfo).m_bIsBinary == 0 {
                        sequences = importReadSet(seqFilename);
                        convertSequences(sequences);
                        (*seqReadInfo).m_sequences = sequences;
                    }
                    graph = importPreGraph(
                        preGraphFilename,
                        sequences,
                        roadmapFilename,
                        readTracking,
                        accelerationBits,
                    );
                    sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
                    correctGraph(
                        graph,
                        sequenceLengths,
                        (*sequences).categories,
                        conserveLong,
                    );
                    exportGraph(graphFilename, graph, (*sequences).tSequences);
                } else {
                    velvetLog(
                        b"No Roadmap file to build upon! Please run velveth (see manual)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    cat = 0 as Category;
    while (cat as ::core::ffi::c_int) < CATEGORIES {
        if insertLength[cat as usize] > -(1 as ::core::ffi::c_int) as Coordinate
            && std_dev[cat as usize] < 0 as Coordinate
        {
            std_dev[cat as usize] = insertLength[cat as usize] / 10 as Coordinate;
        }
        setInsertLengths(
            graph,
            cat,
            insertLength[cat as usize],
            std_dev[cat as usize],
        );
        cat += 1;
    }
    if insertLengthLong > -(1 as ::core::ffi::c_int) as Coordinate && std_dev_long < 0 as Coordinate
    {
        std_dev_long = insertLengthLong / 10 as Coordinate;
    }
    setInsertLengths(
        graph,
        CATEGORIES as Category,
        insertLengthLong,
        std_dev_long,
    );
    if expectedCoverage < 0 as ::core::ffi::c_int as ::core::ffi::c_double
        && estimateCoverage as ::core::ffi::c_int == true_0
    {
        expectedCoverage = estimated_cov(graph, directory);
        if coverageCutoff < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            coverageCutoff = expectedCoverage / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
            estimateCutoff = true_0 as boolean;
        }
    } else {
        estimateCoverage = false_0 as boolean;
        if coverageCutoff < 0 as ::core::ffi::c_int as ::core::ffi::c_double
            && estimateCutoff as ::core::ffi::c_int != 0
        {
            coverageCutoff =
                estimated_cov(graph, directory) / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
        } else {
            estimateCutoff = false_0 as boolean;
        }
    }
    if coverageCutoff < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        velvetLog(
            b"WARNING: NO COVERAGE CUTOFF PROVIDED\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"Velvet will probably leave behind many detectable errors\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"See manual for instructions on how to set the coverage cutoff parameter\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if sequences.is_null() {
        if (*seqReadInfo).m_bIsBinary != 0 {
            sequences = importCnyReadSet(seqFilename);
        } else {
            sequences = importReadSet(seqFilename);
            convertSequences(sequences);
        }
        (*seqReadInfo).m_sequences = sequences;
    }
    if minContigLength < (2 as ::core::ffi::c_int * getWordLength(graph)) as Coordinate {
        minContigKmerLength = getWordLength(graph) as Coordinate;
    } else {
        minContigKmerLength =
            minContigLength - getWordLength(graph) as Coordinate + 1 as Coordinate;
    }
    dubious = removeLowCoverageNodesAndDenounceDubiousReads(
        graph,
        coverageCutoff,
        sequences,
        exportFilteredNodes,
        minContigKmerLength,
        lowCovContigsFilename,
    );
    removeLowLongCoverageNodesAndDenounceDubiousReads(
        graph,
        longCoverageCutoff,
        sequences,
        dubious,
        exportFilteredNodes,
        minContigKmerLength,
        lowCovContigsFilename,
    );
    removeHighCoverageNodes(
        graph,
        maxCoverageCutoff,
        exportFilteredNodes,
        minContigKmerLength,
        highCovContigsFilename,
    );
    clipTipsHard(graph, conserveLong);
    if (*sequences).readCount > 0 as IDnum
        && *(*sequences)
            .categories
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == REFERENCE
    {
        removeLowArcs(graph, coverageCutoff);
    }
    if expectedCoverage > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        readCoherentGraph(
            graph,
            Some(isUniqueSolexa as unsafe extern "C" fn(*mut Node) -> boolean),
            expectedCoverage,
            sequences,
        );
        createReadPairingArray(sequences);
        pebbleRounds += pairedCategories(sequences);
        detachDubiousReads(sequences, dubious);
        activateGapMarkers(graph);
        while pebbleRounds > 0 as ::core::ffi::c_int {
            exploitShortReadPairs(
                graph,
                sequences,
                dubious,
                &raw mut shadows as *mut boolean,
                scaffolding,
            );
            pebbleRounds -= 1;
        }
    } else {
        velvetLog(
            b"WARNING: NO EXPECTED COVERAGE PROVIDED\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"Velvet will be unable to resolve any repeats\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"See manual for instructions on how to set the expected coverage parameter\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if !dubious.is_null() {
        free(dubious as *mut ::core::ffi::c_void);
    }
    concatenateGraph(graph);
    removeLowCoverageReferenceNodes(graph, coverageCutoff, longCoverageCutoff, sequences);
    strcpy(graphFilename, directory);
    strcat(
        graphFilename,
        b"/contigs.fa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
    exportLongNodeSequences(
        graphFilename,
        graph,
        minContigKmerLength,
        sequences,
        sequenceLengths,
        coverageMask as IDnum,
    );
    if exportAlignments != 0 {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/contig-alignments.psa\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exportLongNodeMappings(
            graphFilename,
            graph,
            sequences,
            minContigKmerLength,
            seqReadInfo,
        );
    }
    strcpy(graphFilename, directory);
    strcat(
        graphFilename,
        b"/stats.txt\0" as *const u8 as *const ::core::ffi::c_char,
    );
    displayGeneralStatistics(graph, graphFilename, sequences);
    if clean == 0 as ::core::ffi::c_int {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/LastGraph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exportGraph(graphFilename, graph, (*sequences).tSequences);
    }
    if exportAssembly != 0 {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/velvet_asm.afg\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exportAMOSContigs(graphFilename, graph, minContigKmerLength, sequences);
    }
    if unusedReads != 0 {
        exportUnusedReads(graph, sequences, minContigKmerLength, directory);
    }
    if estimateCoverage != 0 {
        velvetLog(
            b"Estimated Coverage = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
            expectedCoverage,
        );
    }
    if estimateCutoff != 0 {
        velvetLog(
            b"Estimated Coverage cutoff = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
            coverageCutoff,
        );
    }
    logFinalStats(graph, minContigKmerLength, directory);
    if clean > 0 as ::core::ffi::c_int {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/LastGraph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
    }
    if clean > 1 as ::core::ffi::c_int {
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph2\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(
            graphFilename,
            b"/Graph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        remove(graphFilename);
    }
    free(sequenceLengths as *mut ::core::ffi::c_void);
    destroyGraph(graph);
    free(graphFilename as *mut ::core::ffi::c_void);
    free(connectedGraphFilename as *mut ::core::ffi::c_void);
    free(preGraphFilename as *mut ::core::ffi::c_void);
    free(seqFilename as *mut ::core::ffi::c_void);
    free(roadmapFilename as *mut ::core::ffi::c_void);
    free(lowCovContigsFilename as *mut ::core::ffi::c_void);
    free(highCovContigsFilename as *mut ::core::ffi::c_void);
    destroyReadSet(sequences);
    if !seqReadInfo.is_null() {
        free(seqReadInfo as *mut ::core::ffi::c_void);
    }
    return 0 as ::core::ffi::c_int;
}

pub use crate::src::kmer_h::MAXKMERLENGTH;

pub use crate::src::globals::CATEGORIES;

pub fn main() {
    crate::argv::run(main_0);
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphReConstruction::roadMapArray_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::preGraph::preGraph_st;
pub use crate::src::roadMap::annotation_st;
pub use crate::src::roadMap::roadmap_st;
