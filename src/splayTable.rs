// Rust translation of Velvet src/splayTable.c. See LICENSE.txt and CREDITS.txt.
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
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn ungetc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn convertSequences(rs: *mut ReadSet);
    fn isSecondInPair(reads: *mut ReadSet, index: IDnum) -> boolean;
    fn isCreateBinary() -> boolean;
    fn destroyAllSplayTrees();
    fn findOrInsertOccurenceInSplayTree(
        kmer: *mut Kmer,
        seqID: *mut IDnum,
        position: *mut Coordinate,
        T: *mut *mut SplayTree,
    ) -> boolean;
    fn getLength(tString: *mut TightString) -> IDnum;
    fn getNucleotide(nucleotideIndex: Coordinate, tString: *mut TightString) -> Nucleotide;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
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
    fn newStringBuffer(size: size_t) -> *mut StringBuffer;
    fn destroyStringBuffer(buffer: *mut StringBuffer, freeString: boolean);
    fn appendStringBuffer(buffer: *mut StringBuffer, str: *mut ::core::ffi::c_char);
    fn resetStringBuffer(buffer: *mut StringBuffer);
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
    fn getNextKmerOccurence(current: *mut KmerOccurence) -> *mut KmerOccurence;
    fn getKmerOccurenceNodeID(occurence: *mut KmerOccurence) -> IDnum;
    fn getKmerOccurencePosition(occurence: *mut KmerOccurence) -> Coordinate;
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn getCnySeqNucl(seqReadInfo: *mut SequencesReader, sequence: *mut uint8_t);
    fn readCnySeqUint32(seqReadInfo: *mut SequencesReader) -> uint32_t;
    fn advanceCnySeqCurrentRead(seqReadInfo: *mut SequencesReader) -> boolean;
    fn openCnySeqForRead(
        fileName: *const ::core::ffi::c_char,
        seqFileHeader: *mut CnyUnifiedSeqFileHeader,
    ) -> *mut FILE;
    fn resetCnySeqCurrentRead(seqReadInfo: *mut SequencesReader);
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
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn ungetc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_set_num_threads(_: ::core::ffi::c_int);
    fn omp_set_nested(_: ::core::ffi::c_int);
    fn omp_init_lock(_: *mut omp_lock_t);
    fn omp_set_lock(_: *mut omp_lock_t);
    fn omp_unset_lock(_: *mut omp_lock_t);
    fn convertSequences(rs: *mut ReadSet);
    fn isSecondInPair(reads: *mut ReadSet, index: IDnum) -> boolean;
    fn isCreateBinary() -> boolean;
    fn destroyAllSplayTrees();
    fn findOrInsertOccurenceInSplayTree(
        kmer: *mut Kmer,
        seqID: *mut IDnum,
        position: *mut Coordinate,
        T: *mut *mut SplayTree,
    ) -> boolean;
    fn initSplayTreeMemory();
    fn getLength(tString: *mut TightString) -> IDnum;
    fn getNucleotide(nucleotideIndex: Coordinate, tString: *mut TightString) -> Nucleotide;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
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
    fn newStringBuffer(size: size_t) -> *mut StringBuffer;
    fn destroyStringBuffer(buffer: *mut StringBuffer, freeString: boolean);
    fn appendStringBuffer(buffer: *mut StringBuffer, str: *mut ::core::ffi::c_char);
    fn resetStringBuffer(buffer: *mut StringBuffer);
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
    fn getNextKmerOccurence(current: *mut KmerOccurence) -> *mut KmerOccurence;
    fn getKmerOccurenceNodeID(occurence: *mut KmerOccurence) -> IDnum;
    fn getKmerOccurencePosition(occurence: *mut KmerOccurence) -> Coordinate;
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn getCnySeqNucl(seqReadInfo: *mut SequencesReader, sequence: *mut uint8_t);
    fn readCnySeqUint32(seqReadInfo: *mut SequencesReader) -> uint32_t;
    fn advanceCnySeqCurrentRead(seqReadInfo: *mut SequencesReader) -> boolean;
    fn openCnySeqForRead(
        fileName: *const ::core::ffi::c_char,
        seqFileHeader: *mut CnyUnifiedSeqFileHeader,
    ) -> *mut FILE;
    fn resetCnySeqCurrentRead(seqReadInfo: *mut SequencesReader);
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

pub use crate::src::kmer_h::{kmer_st, Kmer};

pub use crate::src::globals::KmerKey;

pub type Codon = ::core::ffi::c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;

pub type SequencesReader = sequencesReader_st;

pub type KmerOccurence = kmerOccurence_st;

pub type KmerOccurenceTable = kmerOccurenceTable_st;

#[cfg(not(feature = "openmp"))]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct splayTable_st {
    pub table: *mut *mut SplayTree,
    pub kmerOccurenceTable: *mut KmerOccurenceTable,
    pub WORDLENGTH: ::core::ffi::c_int,
    pub double_strand: boolean,
}

#[cfg(feature = "openmp")]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct splayTable_st {
    pub table: *mut *mut SplayTree,
    pub tableLocks: *mut omp_lock_t,
    pub kmerOccurenceTable: *mut KmerOccurenceTable,
    pub WORDLENGTH: ::core::ffi::c_int,
    pub double_strand: boolean,
}

pub type SplayTree = splayNode_st;

pub type SplayTable = splayTable_st;

pub type Mask = mask_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct StringBuffer {
    pub str_0: *mut ::core::ffi::c_char,
    pub length: size_t,
    pub allocated: size_t,
}

pub type RecycleBin = recycleBin_st;

pub type RefInfo = refInfo_st;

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

pub const REFERENCE: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int;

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

unsafe extern "C" fn newMask(mut position: Coordinate) -> *mut Mask {
    let mut mask: *mut Mask = allocateMask();
    (*mask).start = position;
    (*mask).finish = position;
    (*mask).next = ::core::ptr::null_mut::<Mask>();
    return mask;
}

#[no_mangle]
pub static mut debug: boolean = false_0 as boolean;

pub const HASH_BUCKETS_NB: ::core::ffi::c_int = 16777216 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
pub const NB_PUSH: ::core::ffi::c_int = 32 as ::core::ffi::c_int;

#[cfg(not(feature = "openmp"))]
pub const BUFFER_SIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;

#[cfg(feature = "openmp")]
pub const BUFFER_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub static mut annotationBuffer: *mut StringBuffer =
    ::core::ptr::null::<StringBuffer>() as *mut StringBuffer;

#[cfg(feature = "openmp")]
static mut annotationBuffer: *mut *mut StringBuffer =
    ::core::ptr::null::<*mut StringBuffer>() as *mut *mut StringBuffer;

#[cfg(feature = "openmp")]
static mut annotationBufferW: *mut *mut StringBuffer =
    ::core::ptr::null::<*mut StringBuffer>() as *mut *mut StringBuffer;

#[cfg(feature = "openmp")]
static mut nbPush: *mut ::core::ffi::c_int =
    ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;

#[cfg(feature = "openmp")]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "openmp")]
static PRODUCING: AtomicBool = AtomicBool::new(true);

#[cfg(feature = "openmp")]
static mut annotationReady: *mut AtomicBool = std::ptr::null_mut();

#[cfg(feature = "openmp")]
unsafe extern "C" fn initAnnotationBuffers() {
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    n = omp_get_max_threads();
    annotationReady = callocOrExit3(
        n as size_t,
        std::mem::size_of::<AtomicBool>(),
        c"annotation readiness".as_ptr(),
    )
    .cast();
    annotationBuffer = callocOrExit3(
        n as size_t,
        ::core::mem::size_of::<*mut StringBuffer>() as size_t,
        b"StringBuffer*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut StringBuffer;
    annotationBufferW = callocOrExit3(
        n as size_t,
        ::core::mem::size_of::<*mut StringBuffer>() as size_t,
        b"StringBuffer*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut StringBuffer;
    nbPush = callocOrExit3(
        n as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        b"int\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < n {
        let ref mut fresh6 = *annotationBuffer.offset(i as isize);
        *fresh6 = newStringBuffer(BUFFER_SIZE as size_t);
        let ref mut fresh7 = *annotationBufferW.offset(i as isize);
        *fresh7 = newStringBuffer(BUFFER_SIZE as size_t);
        i += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn destroyAnnotationBuffers() {
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    n = omp_get_max_threads();
    i = 0 as ::core::ffi::c_int;
    while i < n {
        destroyStringBuffer(*annotationBuffer.offset(i as isize), 1 as boolean);
        destroyStringBuffer(*annotationBufferW.offset(i as isize), 1 as boolean);
        i += 1;
    }
    free(annotationBuffer as *mut ::core::ffi::c_void);
    free(annotationBufferW as *mut ::core::ffi::c_void);
    free(nbPush as *mut ::core::ffi::c_void);
    free(annotationReady.cast());
    annotationReady = std::ptr::null_mut();
    annotationBuffer = ::core::ptr::null_mut::<*mut StringBuffer>();
    annotationBufferW = ::core::ptr::null_mut::<*mut StringBuffer>();
    nbPush = ::core::ptr::null_mut::<::core::ffi::c_int>();
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn pushBufferCommit(mut thread: ::core::ffi::c_int) {
    let slot = thread as usize;
    let ready = &*annotationReady.add(slot);
    while ready.load(Ordering::Acquire) {
        std::hint::spin_loop();
    }
    std::ptr::swap(annotationBuffer.add(slot), annotationBufferW.add(slot));
    ready.store(true, Ordering::Release);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn pushBuffer(mut thread: ::core::ffi::c_int) {
    let ref mut fresh10 = *nbPush.offset(thread as isize);
    *fresh10 += 1;
    if *fresh10 == NB_PUSH {
        *nbPush.offset(thread as isize) = 0 as ::core::ffi::c_int;
        pushBufferCommit(thread);
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn writeBuffers(mut outFile: *mut FILE, mut nbThreads: ::core::ffi::c_int) {
    for slot in 0..nbThreads as usize {
        let ready = &*annotationReady.add(slot);
        if ready.load(Ordering::Acquire) {
            let buffer = *annotationBufferW.add(slot);
            if *(*buffer).str_0 != 0 {
                velvetFprintf(outFile, c"%s".as_ptr(), (*buffer).str_0);
                resetStringBuffer(buffer);
            }
            ready.store(false, Ordering::Release);
        }
    }
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn bufferWritter(mut outFile: *mut FILE) {
    let mut n: ::core::ffi::c_int = 0;
    n = omp_get_max_threads();
    while PRODUCING.load(Ordering::Acquire) {
        writeBuffers(outFile, n);
    }
    writeBuffers(outFile, n);
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn appendLine(
    mut line: *mut ::core::ffi::c_char,
    mut thread: ::core::ffi::c_int,
) {
    appendStringBuffer(annotationBuffer, line);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn appendLine(
    mut line: *mut ::core::ffi::c_char,
    mut thread: ::core::ffi::c_int,
) {
    appendStringBuffer(*annotationBuffer.offset(thread as isize), line);
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn newSplayTable(
    mut WORDLENGTH: ::core::ffi::c_int,
    mut double_strand: boolean,
) -> *mut SplayTable {
    let mut splayTable: *mut SplayTable = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<SplayTable>() as size_t,
        b"SplayTable\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut SplayTable;
    (*splayTable).WORDLENGTH = WORDLENGTH;
    (*splayTable).table = callocOrExit3(
        16777216 as ::core::ffi::c_int as size_t,
        ::core::mem::size_of::<*mut SplayTree>() as size_t,
        b"SplayTree *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut SplayTree;
    (*splayTable).kmerOccurenceTable = ::core::ptr::null_mut::<KmerOccurenceTable>();
    (*splayTable).double_strand = double_strand;
    return splayTable;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn newSplayTable(
    mut WORDLENGTH: ::core::ffi::c_int,
    mut double_strand: boolean,
) -> *mut SplayTable {
    let mut splayTable: *mut SplayTable = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<SplayTable>() as size_t,
        b"SplayTable\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut SplayTable;
    (*splayTable).WORDLENGTH = WORDLENGTH;
    (*splayTable).table = callocOrExit3(
        16777216 as ::core::ffi::c_int as size_t,
        ::core::mem::size_of::<*mut SplayTree>() as size_t,
        b"SplayTree *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut SplayTree;
    (*splayTable).kmerOccurenceTable = ::core::ptr::null_mut::<KmerOccurenceTable>();
    (*splayTable).double_strand = double_strand;
    (*splayTable).tableLocks = mallocOrExit3(
        16777216 as ::core::ffi::c_int as size_t,
        ::core::mem::size_of::<omp_lock_t>() as size_t,
        b"omp_lock_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut omp_lock_t;
    let mut i: ::core::ffi::c_int = 0;
    crate::omp::for_each(
        0 as ::core::ffi::c_int,
        (i64::from(HASH_BUCKETS_NB) - i64::from(0 as ::core::ffi::c_int)).max(0),
        1,
        0 as u32,
        |i| {
            omp_init_lock((*splayTable).tableLocks.offset(i as isize));
        },
    );
    initSplayTreeMemory();
    return splayTable;
}

#[no_mangle]
pub unsafe extern "C" fn destroySplayTable(mut splayTable: *mut SplayTable) {
    velvetLog(b"Destroying splay table\n\0" as *const u8 as *const ::core::ffi::c_char);
    destroyAllSplayTrees();
    free((*splayTable).table as *mut ::core::ffi::c_void);
    destroyKmerOccurenceTable((*splayTable).kmerOccurenceTable);
    free(splayTable as *mut ::core::ffi::c_void);
    velvetLog(b"Splay table destroyed\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn hash_kmer(kmer: *mut Kmer) -> KmerKey {
    use crate::src::kmer_h::{KMER_INTS, KMER_LONGLONGS, KMER_LONGS};
    if KMER_LONGLONGS != 0 {
        let mut key = (*kmer).longlongs[0];
        if KMER_LONGLONGS > 1 {
            key ^= (*kmer).longlongs[1];
        }
        if KMER_LONGLONGS > 2 {
            key ^= (*kmer).longlongs[2];
        }
        key = (!key).wrapping_add(key << 21);
        key ^= key >> 24;
        key = key.wrapping_add(key << 3).wrapping_add(key << 8);
        key ^= key >> 14;
        key = key.wrapping_add(key << 2).wrapping_add(key << 4);
        key ^= key >> 28;
        key = key.wrapping_add(key << 31);
        return key % HASH_BUCKETS_NB as u64;
    }
    if KMER_LONGS != 0 {
        let mut key = u64::from((*kmer).longs[0]);
        key = key.wrapping_add(!(key << 15));
        key ^= key >> 10;
        key = key.wrapping_add(key << 3);
        key ^= key >> 6;
        key = key.wrapping_add(!(key << 11));
        key ^= key >> 16;
        return key % HASH_BUCKETS_NB as u64;
    }
    let key = if KMER_INTS != 0 {
        u64::from((*kmer).ints[0])
    } else {
        u64::from((*kmer).chars[0])
    };
    key % HASH_BUCKETS_NB as u64
}

unsafe extern "C" fn getNearestHSPIndex(
    mut position: Coordinate,
    mut sequenceIDs: *mut IDnum,
    mut sequenceLength: Coordinate,
) -> Coordinate {
    let mut back_offset: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    let mut front_offset: Coordinate = -(1 as ::core::ffi::c_int) as Coordinate;
    back_offset = 1 as Coordinate;
    while position - back_offset > 0 as Coordinate {
        if *sequenceIDs.offset((position - back_offset) as isize) != 0 {
            break;
        }
        back_offset += 1;
    }
    front_offset = 1 as Coordinate;
    while position + front_offset < sequenceLength {
        if *sequenceIDs.offset((position + front_offset) as isize) != 0 {
            break;
        }
        front_offset += 1;
    }
    if back_offset == position && position + front_offset == sequenceLength {
        return -(1 as ::core::ffi::c_int) as Coordinate;
    } else if back_offset == position {
        return position + front_offset;
    } else if front_offset + position == sequenceLength {
        return position - back_offset;
    } else {
        return if back_offset < front_offset {
            position - back_offset
        } else {
            position + front_offset
        };
    };
}

unsafe extern "C" fn getMostAppropriateHit(
    mut readCoord: Coordinate,
    mut readLength: Coordinate,
    mut direct: boolean,
    mut kmerOccurence: *mut KmerOccurence,
    mut mapCount: IDnum,
    mut mapSequenceID: *mut IDnum,
    mut mapCoord: *mut Coordinate,
    mut wordLength: ::core::ffi::c_int,
) -> *mut KmerOccurence {
    let mut current: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut best: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut expectedPosition: Coordinate = 0;
    let mut positionError: Coordinate = 0;
    let mut mapIndex: IDnum = 0;
    if getNextKmerOccurence(kmerOccurence).is_null() {
        return kmerOccurence;
    }
    if mapCount == 0 as IDnum {
        return ::core::ptr::null_mut::<KmerOccurence>();
    }
    current = kmerOccurence;
    while !current.is_null() {
        mapIndex = 0 as ::core::ffi::c_int as IDnum;
        while mapIndex < mapCount {
            if !(direct as ::core::ffi::c_int != 0
                && getKmerOccurenceNodeID(current) != *mapSequenceID.offset(mapIndex as isize)
                || direct == 0
                    && getKmerOccurenceNodeID(current) != -*mapSequenceID.offset(mapIndex as isize))
            {
                if *mapSequenceID.offset(mapIndex as isize) < 0 as IDnum {
                    expectedPosition = *mapCoord.offset(mapIndex as isize) + readLength
                        - readCoord
                        - 1 as Coordinate;
                } else {
                    expectedPosition = *mapCoord.offset(mapIndex as isize) + readCoord
                        - wordLength as Coordinate
                        + 1 as Coordinate;
                }
                positionError = getKmerOccurencePosition(current) - expectedPosition;
                if positionError < 1 as Coordinate
                    && positionError > -(1 as ::core::ffi::c_int) as Coordinate
                {
                    if !best.is_null() {
                        return ::core::ptr::null_mut::<KmerOccurence>();
                    } else {
                        best = current;
                    }
                }
            }
            mapIndex += 1;
        }
        current = getNextKmerOccurence(current);
    }
    return best;
}

#[cfg(not(feature = "openmp"))]
#[inline]
unsafe extern "C" fn doFindOrInsertOccurenceInSplayTree(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut table: *mut SplayTable,
) -> boolean {
    return findOrInsertOccurenceInSplayTree(
        kmer,
        seqID,
        position,
        (*table)
            .table
            .offset((hash_kmer as unsafe extern "C" fn(*mut Kmer) -> KmerKey)(kmer) as isize)
            as *mut *mut SplayTree,
    );
}

#[cfg(feature = "openmp")]
#[inline]
unsafe extern "C" fn doFindOrInsertOccurenceInSplayTree(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut table: *mut SplayTable,
) -> boolean {
    let kmerHash: KmerKey = hash_kmer(kmer) as KmerKey;
    let mut ret: boolean = 0;
    omp_set_lock((*table).tableLocks.offset(kmerHash as isize));
    ret = findOrInsertOccurenceInSplayTree(
        kmer,
        seqID,
        position,
        (*table).table.offset(kmerHash as isize),
    );
    omp_unset_lock((*table).tableLocks.offset(kmerHash as isize));
    return ret;
}

unsafe extern "C" fn findOrInsertOccurenceInSplayTable(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut table: *mut SplayTable,
    mut sequenceIDs: *mut IDnum,
    mut coords: *mut Coordinate,
    mut readIndex: Coordinate,
    mut readLength: Coordinate,
    mut direct: boolean,
) -> boolean {
    let mut hit: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut HSPIndex: Coordinate = 0;
    if !sequenceIDs.is_null() && *sequenceIDs.offset(readIndex as isize) != 0 {
        if direct != 0 {
            *seqID = *sequenceIDs.offset(readIndex as isize);
        } else {
            *seqID = -*sequenceIDs.offset(readIndex as isize);
        }
        if *sequenceIDs.offset(readIndex as isize) > 0 as IDnum {
            *position = *coords.offset(readIndex as isize) + readIndex;
        } else {
            *position =
                *coords.offset(readIndex as isize) - readIndex + readLength - 1 as Coordinate;
        }
        return true_0 as boolean;
    } else if !coords.is_null() && *coords.offset(readIndex as isize) != 0 {
        return doFindOrInsertOccurenceInSplayTree(kmer, seqID, position, table);
    }
    if debug != 0 {
        abort();
    }
    if !(*table).kmerOccurenceTable.is_null() && {
        hit = findKmerInKmerOccurenceTable(kmer, (*table).kmerOccurenceTable);
        !hit.is_null()
    } {
        if getNextKmerOccurence(hit).is_null() {
            *seqID = getKmerOccurenceNodeID(hit);
            *position = getKmerOccurencePosition(hit);
            return true_0 as boolean;
        } else {
            HSPIndex = getNearestHSPIndex(*position, sequenceIDs, readLength);
            if HSPIndex > 0 as Coordinate {
                hit = getMostAppropriateHit(
                    readIndex,
                    readLength,
                    direct,
                    hit,
                    1 as IDnum,
                    sequenceIDs.offset(HSPIndex as isize) as *mut IDnum,
                    coords.offset(HSPIndex as isize) as *mut Coordinate,
                    (*table).WORDLENGTH,
                );
                if !hit.is_null() {
                    *seqID = getKmerOccurenceNodeID(hit);
                    *position = getKmerOccurencePosition(hit);
                    return true_0 as boolean;
                }
            }
        }
    }
    return doFindOrInsertOccurenceInSplayTree(kmer, seqID, position, table);
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn printAnnotations(
    mut sequenceIDs: *mut IDnum,
    mut coords: *mut Coordinate,
    mut array: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut second_in_pair: boolean,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut writeNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut annotationClosed: boolean = true_0 as boolean;
    let mut sequenceID: IDnum = 0;
    let mut coord: Coordinate = 0;
    let mut found: boolean = 0;
    let mut position: Coordinate = 0 as Coordinate;
    let mut start: Coordinate = 0 as Coordinate;
    let mut finish: Coordinate = 0 as Coordinate;
    let mut referenceSequenceID: IDnum = 0 as IDnum;
    let mut nucleotide: Nucleotide = 0;
    let mut lineBuffer: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut tString: *mut TightString = getTightStringInArray(array, seqID - 1 as IDnum);
    let mut thread: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    if debug != 0 {
        abort();
    }
    sprintf(
        &raw mut lineBuffer as *mut ::core::ffi::c_char,
        b"ROADMAP %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        seqID as ::core::ffi::c_long,
    );
    appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        velvetFprintf(
            file,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*annotationBuffer).str_0,
        );
        resetStringBuffer(annotationBuffer);
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        sequenceID = seqID;
        coord = writeNucleotideIndex;
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut word,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                );
            } else {
                sequenceID = -sequenceID;
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut antiWord,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                );
                sequenceID = -sequenceID;
            }
        } else if second_in_pair == 0 {
            found = findOrInsertOccurenceInSplayTable(
                &raw mut word,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                true_0 as boolean,
            );
        } else {
            sequenceID = -sequenceID;
            found = findOrInsertOccurenceInSplayTable(
                &raw mut antiWord,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                false_0 as boolean,
            );
            sequenceID = -sequenceID;
        }
        if found == 0 {
            writeNucleotideIndex += 1;
            if annotationClosed == 0 {
                sprintf(
                    &raw mut lineBuffer as *mut ::core::ffi::c_char,
                    b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                    referenceSequenceID as ::core::ffi::c_long,
                    position as ::core::ffi::c_longlong,
                    start as ::core::ffi::c_longlong,
                    finish as ::core::ffi::c_longlong,
                );
                appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
            }
            annotationClosed = true_0 as boolean;
        } else {
            if sequenceID == 0 as IDnum {
                break;
            }
            if annotationClosed != 0 {
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
                annotationClosed = false_0 as boolean;
            } else if sequenceID == referenceSequenceID && coord == finish {
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            } else {
                sprintf(
                    &raw mut lineBuffer as *mut ::core::ffi::c_char,
                    b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                    referenceSequenceID as ::core::ffi::c_long,
                    position as ::core::ffi::c_longlong,
                    start as ::core::ffi::c_longlong,
                    finish as ::core::ffi::c_longlong,
                );
                appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            }
        }
        readNucleotideIndex += 1;
    }
    if annotationClosed == 0 {
        sprintf(
            &raw mut lineBuffer as *mut ::core::ffi::c_char,
            b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            referenceSequenceID as ::core::ffi::c_long,
            position as ::core::ffi::c_longlong,
            start as ::core::ffi::c_longlong,
            finish as ::core::ffi::c_longlong,
        );
        appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
    }
    velvetFprintf(
        file,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        (*annotationBuffer).str_0,
    );
    resetStringBuffer(annotationBuffer);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn printAnnotations(
    mut sequenceIDs: *mut IDnum,
    mut coords: *mut Coordinate,
    mut array: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut second_in_pair: boolean,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut writeNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut annotationClosed: boolean = true_0 as boolean;
    let mut sequenceID: IDnum = 0;
    let mut coord: Coordinate = 0;
    let mut found: boolean = 0;
    let mut position: Coordinate = 0 as Coordinate;
    let mut start: Coordinate = 0 as Coordinate;
    let mut finish: Coordinate = 0 as Coordinate;
    let mut referenceSequenceID: IDnum = 0 as IDnum;
    let mut nucleotide: Nucleotide = 0;
    let mut lineBuffer: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut tString: *mut TightString = getTightStringInArray(array, seqID - 1 as IDnum);
    let mut thread: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    thread = omp_get_thread_num();
    if debug != 0 {
        abort();
    }
    sprintf(
        &raw mut lineBuffer as *mut ::core::ffi::c_char,
        b"ROADMAP %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        seqID as ::core::ffi::c_long,
    );
    appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        pushBuffer(thread);
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        sequenceID = seqID;
        coord = writeNucleotideIndex;
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut word,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                );
            } else {
                sequenceID = -sequenceID;
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut antiWord,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                );
                sequenceID = -sequenceID;
            }
        } else if second_in_pair == 0 {
            found = findOrInsertOccurenceInSplayTable(
                &raw mut word,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                true_0 as boolean,
            );
        } else {
            sequenceID = -sequenceID;
            found = findOrInsertOccurenceInSplayTable(
                &raw mut antiWord,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                false_0 as boolean,
            );
            sequenceID = -sequenceID;
        }
        if found == 0 {
            writeNucleotideIndex += 1;
            if annotationClosed == 0 {
                sprintf(
                    &raw mut lineBuffer as *mut ::core::ffi::c_char,
                    b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                    referenceSequenceID as ::core::ffi::c_long,
                    position as ::core::ffi::c_longlong,
                    start as ::core::ffi::c_longlong,
                    finish as ::core::ffi::c_longlong,
                );
                appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
            }
            annotationClosed = true_0 as boolean;
        } else {
            if sequenceID == 0 as IDnum {
                break;
            }
            if annotationClosed != 0 {
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
                annotationClosed = false_0 as boolean;
            } else if sequenceID == referenceSequenceID && coord == finish {
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            } else {
                sprintf(
                    &raw mut lineBuffer as *mut ::core::ffi::c_char,
                    b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                    referenceSequenceID as ::core::ffi::c_long,
                    position as ::core::ffi::c_longlong,
                    start as ::core::ffi::c_longlong,
                    finish as ::core::ffi::c_longlong,
                );
                appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            }
        }
        readNucleotideIndex += 1;
    }
    if annotationClosed == 0 {
        sprintf(
            &raw mut lineBuffer as *mut ::core::ffi::c_char,
            b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            referenceSequenceID as ::core::ffi::c_long,
            position as ::core::ffi::c_longlong,
            start as ::core::ffi::c_longlong,
            finish as ::core::ffi::c_longlong,
        );
        appendLine(&raw mut lineBuffer as *mut ::core::ffi::c_char, thread);
    }
    pushBuffer(thread);
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn computeClearHSPs(
    mut array: *mut TightString,
    mut second_in_pair: boolean,
    mut table: *mut SplayTable,
    mut sequenceIDs: *mut *mut IDnum,
    mut coords: *mut *mut Coordinate,
    mut mapReferenceIDs: *mut IDnum,
    mut mapCoords: *mut Coordinate,
    mut mapCount: Coordinate,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut polyA: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut hit: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut penalty: ::core::ffi::c_int = 0;
    let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut length: Coordinate = 0;
    clearKmer(&raw mut polyA);
    tString = getTightStringInArray(array, seqID - 1 as IDnum);
    length = getLength(tString) as Coordinate;
    *sequenceIDs = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    *coords = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate
        && (compareKmers(&raw mut antiWord, &raw mut polyA) == 0 as ::core::ffi::c_int
            || compareKmers(&raw mut word, &raw mut polyA) == 0 as ::core::ffi::c_int)
    {
        let fresh6 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh6, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        true_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        getKmerOccurenceNodeID(hit);
                }
            } else {
                hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        false_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        -getKmerOccurenceNodeID(hit);
                }
            }
        } else if second_in_pair == 0 {
            hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = getKmerOccurenceNodeID(hit);
            }
        } else {
            hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = -getKmerOccurenceNodeID(hit);
            }
        }
        if *(*sequenceIDs).offset(readNucleotideIndex as isize) != 0 {
            if *(*sequenceIDs).offset(readNucleotideIndex as isize) > 0 as IDnum {
                *(*coords).offset(readNucleotideIndex as isize) =
                    getKmerOccurencePosition(hit) - readNucleotideIndex;
            } else {
                *(*coords).offset(readNucleotideIndex as isize) = getKmerOccurencePosition(hit)
                    + readNucleotideIndex
                    - getLength(tString) as Coordinate
                    + 1 as Coordinate;
            }
        }
        if *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize) != 0 as IDnum
            && (*(*sequenceIDs).offset(readNucleotideIndex as isize)
                != *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize)
                || *(*coords).offset(readNucleotideIndex as isize)
                    != *(*coords).offset((readNucleotideIndex - 1 as Coordinate) as isize))
        {
            *(*sequenceIDs).offset(readNucleotideIndex as isize) = 0 as ::core::ffi::c_int as IDnum;
            *(*coords).offset(readNucleotideIndex as isize) =
                -(1 as ::core::ffi::c_int) as Coordinate;
            readNucleotideIndex += 1;
            penalty = 0 as ::core::ffi::c_int;
            while penalty < (*table).WORDLENGTH - 1 as ::core::ffi::c_int
                && readNucleotideIndex < getLength(tString) as Coordinate
            {
                nucleotide = getNucleotide(readNucleotideIndex, tString);
                pushNucleotide(&raw mut word, nucleotide);
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
                *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                    0 as ::core::ffi::c_int as IDnum;
                *(*coords).offset(readNucleotideIndex as isize) =
                    -(1 as ::core::ffi::c_int) as Coordinate;
                readNucleotideIndex += 1;
                penalty += 1;
            }
        } else {
            readNucleotideIndex += 1;
        }
    }
    free(mapReferenceIDs as *mut ::core::ffi::c_void);
    free(mapCoords as *mut ::core::ffi::c_void);
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn computeClearHSPs(
    mut array: *mut TightString,
    mut second_in_pair: boolean,
    mut table: *mut SplayTable,
    mut sequenceIDs: *mut *mut IDnum,
    mut coords: *mut *mut Coordinate,
    mut mapReferenceIDs: *mut IDnum,
    mut mapCoords: *mut Coordinate,
    mut mapCount: Coordinate,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut polyA: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut hit: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut penalty: ::core::ffi::c_int = 0;
    let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut length: Coordinate = 0;
    clearKmer(&raw mut polyA);
    tString = getTightStringInArray(array, seqID - 1 as IDnum);
    length = getLength(tString) as Coordinate;
    *sequenceIDs = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    *coords = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate
        && (compareKmers(&raw mut antiWord, &raw mut polyA) == 0 as ::core::ffi::c_int
            || compareKmers(&raw mut word, &raw mut polyA) == 0 as ::core::ffi::c_int)
    {
        let fresh11 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh11, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        true_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        getKmerOccurenceNodeID(hit);
                }
            } else {
                hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        false_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        -getKmerOccurenceNodeID(hit);
                }
            }
        } else if second_in_pair == 0 {
            hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = getKmerOccurenceNodeID(hit);
            }
        } else {
            hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = -getKmerOccurenceNodeID(hit);
            }
        }
        if *(*sequenceIDs).offset(readNucleotideIndex as isize) != 0 {
            if *(*sequenceIDs).offset(readNucleotideIndex as isize) > 0 as IDnum {
                *(*coords).offset(readNucleotideIndex as isize) =
                    getKmerOccurencePosition(hit) - readNucleotideIndex;
            } else {
                *(*coords).offset(readNucleotideIndex as isize) = getKmerOccurencePosition(hit)
                    + readNucleotideIndex
                    - getLength(tString) as Coordinate
                    + 1 as Coordinate;
            }
        }
        if *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize) != 0 as IDnum
            && (*(*sequenceIDs).offset(readNucleotideIndex as isize)
                != *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize)
                || *(*coords).offset(readNucleotideIndex as isize)
                    != *(*coords).offset((readNucleotideIndex - 1 as Coordinate) as isize))
        {
            *(*sequenceIDs).offset(readNucleotideIndex as isize) = 0 as ::core::ffi::c_int as IDnum;
            *(*coords).offset(readNucleotideIndex as isize) =
                -(1 as ::core::ffi::c_int) as Coordinate;
            readNucleotideIndex += 1;
            penalty = 0 as ::core::ffi::c_int;
            while penalty < (*table).WORDLENGTH - 1 as ::core::ffi::c_int
                && readNucleotideIndex < getLength(tString) as Coordinate
            {
                nucleotide = getNucleotide(readNucleotideIndex, tString);
                pushNucleotide(&raw mut word, nucleotide);
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
                *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                    0 as ::core::ffi::c_int as IDnum;
                *(*coords).offset(readNucleotideIndex as isize) =
                    -(1 as ::core::ffi::c_int) as Coordinate;
                readNucleotideIndex += 1;
                penalty += 1;
            }
        } else {
            readNucleotideIndex += 1;
        }
    }
    free(mapReferenceIDs as *mut ::core::ffi::c_void);
    free(mapCoords as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn inputSequenceIntoSplayTable(
    mut array: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut second_in_pair: boolean,
    mut mapReferenceIDs: *mut IDnum,
    mut mapCoords: *mut Coordinate,
    mut mapCount: Coordinate,
    mut seqID: IDnum,
) {
    let mut sequenceIDs: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut coords: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    if !(*table).kmerOccurenceTable.is_null() {
        computeClearHSPs(
            array,
            second_in_pair,
            table,
            &raw mut sequenceIDs,
            &raw mut coords,
            mapReferenceIDs,
            mapCoords,
            mapCount,
            seqID,
        );
    }
    printAnnotations(
        sequenceIDs,
        coords,
        array,
        table,
        file,
        second_in_pair,
        seqID,
    );
    if !sequenceIDs.is_null() {
        free(sequenceIDs as *mut ::core::ffi::c_void);
        free(coords as *mut ::core::ffi::c_void);
    }
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn inputReferenceIntoSplayTable(
    mut tString: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut seqID: IDnum,
    mut mask: *mut Mask,
) {
    let mut currentIndex: IDnum = 0;
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut kmerIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut currentMask: *mut Mask = mask;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    currentIndex = seqID;
    velvetFprintf(
        file,
        b"ROADMAP %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        currentIndex as ::core::ffi::c_long,
    );
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if !currentMask.is_null()
            && (*currentMask).start - (*table).WORDLENGTH as Coordinate + 1 as Coordinate
                <= readNucleotideIndex
        {
            while !currentMask.is_null()
                && ((*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate)
                    < readNucleotideIndex
            {
                currentMask = (*currentMask).next;
            }
            if !currentMask.is_null()
                && (*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate
                    >= readNucleotideIndex
            {
                readNucleotideIndex += 1;
                kmerIndex += 1;
                continue;
            }
        }
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                recordKmerOccurence(
                    &raw mut word,
                    currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            } else {
                recordKmerOccurence(
                    &raw mut antiWord,
                    -currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            }
        } else {
            recordKmerOccurence(
                &raw mut word,
                currentIndex,
                kmerIndex,
                (*table).kmerOccurenceTable,
            );
        }
        readNucleotideIndex += 1;
        kmerIndex += 1;
    }
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn inputReferenceIntoSplayTable(
    mut tString: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut seqID: IDnum,
    mut mask: *mut Mask,
) {
    let mut currentIndex: IDnum = 0;
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut kmerIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut currentMask: *mut Mask = mask;
    let mut lineBuffer: [::core::ffi::c_char; 5000] = [0; 5000];
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    currentIndex = seqID;
    sprintf(
        &raw mut lineBuffer as *mut ::core::ffi::c_char,
        b"ROADMAP %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        currentIndex as ::core::ffi::c_long,
    );
    appendLine(
        &raw mut lineBuffer as *mut ::core::ffi::c_char,
        omp_get_thread_num(),
    );
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1 as ::core::ffi::c_int) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if !currentMask.is_null()
            && (*currentMask).start - (*table).WORDLENGTH as Coordinate + 1 as Coordinate
                <= readNucleotideIndex
        {
            while !currentMask.is_null()
                && ((*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate)
                    < readNucleotideIndex
            {
                currentMask = (*currentMask).next;
            }
            if !currentMask.is_null()
                && (*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate
                    >= readNucleotideIndex
            {
                readNucleotideIndex += 1;
                kmerIndex += 1;
                continue;
            }
        }
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 as ::core::ffi::c_int {
                recordKmerOccurence(
                    &raw mut word,
                    currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            } else {
                recordKmerOccurence(
                    &raw mut antiWord,
                    -currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            }
        } else {
            recordKmerOccurence(
                &raw mut word,
                currentIndex,
                kmerIndex,
                (*table).kmerOccurenceTable,
            );
        }
        readNucleotideIndex += 1;
        kmerIndex += 1;
    }
}

unsafe extern "C" fn countReferenceKmers(
    mut reads: *mut ReadSet,
    mut wordLength: ::core::ffi::c_int,
) -> Coordinate {
    let mut readIndex: IDnum = 0;
    let mut length: Coordinate = 0 as Coordinate;
    readIndex = 0 as ::core::ffi::c_int as IDnum;
    while readIndex < (*reads).readCount
        && *(*reads).categories.offset(readIndex as isize) as ::core::ffi::c_int == REFERENCE
    {
        let mut tmpLength: Coordinate =
            getLength(getTightStringInArray((*reads).tSequences, readIndex)) as Coordinate;
        if tmpLength >= wordLength as Coordinate {
            length = (length as ::core::ffi::c_long
                + (tmpLength - wordLength as Coordinate + 1 as Coordinate) as ::core::ffi::c_long)
                as Coordinate;
        }
        readIndex += 1;
    }
    return length;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn scanReferenceSequences(
    mut file: *mut FILE,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        ::core::mem::size_of::<*mut Mask>() as size_t,
        b"Mask*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut position: Coordinate = 0 as Coordinate;
        let mut openMask: boolean = false_0 as boolean;
        fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file);
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c != 0) {
                break;
            }
            if c as ::core::ffi::c_int == EOF || c as ::core::ffi::c_int == '>' as i32 {
                break;
            }
            if c as ::core::ffi::c_int == '\r' as i32 || c as ::core::ffi::c_int == '\n' as i32 {
                continue;
            }
            if c as ::core::ffi::c_int == 'n' as i32 || c as ::core::ffi::c_int == 'N' as i32 {
                if openMask != 0 {
                    (*current).finish += 1;
                } else if (*referenceMasks.offset(index as isize)).is_null() {
                    let ref mut fresh7 = *referenceMasks.offset(index as isize);
                    *fresh7 = newMask(position);
                    current = *referenceMasks.offset(index as isize);
                } else {
                    (*current).next = newMask(position);
                    current = (*current).next;
                }
                openMask = true_0 as boolean;
                position += 1;
            } else {
                openMask = false_0 as boolean;
                position += 1;
            }
        }
        index += 1;
    }
    if c as ::core::ffi::c_int != '\0' as i32 {
        ungetc(c as ::core::ffi::c_int, file);
    }
    return referenceMasks;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn scanReferenceSequences(
    mut file: *mut FILE,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        ::core::mem::size_of::<*mut Mask>() as size_t,
        b"Mask*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut position: Coordinate = 0 as Coordinate;
        let mut openMask: boolean = false_0 as boolean;
        fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file);
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c != 0) {
                break;
            }
            if c as ::core::ffi::c_int == EOF || c as ::core::ffi::c_int == '>' as i32 {
                break;
            }
            if c as ::core::ffi::c_int == '\r' as i32 || c as ::core::ffi::c_int == '\n' as i32 {
                continue;
            }
            if c as ::core::ffi::c_int == 'n' as i32 || c as ::core::ffi::c_int == 'N' as i32 {
                if openMask != 0 {
                    (*current).finish += 1;
                } else if (*referenceMasks.offset(index as isize)).is_null() {
                    let ref mut fresh12 = *referenceMasks.offset(index as isize);
                    *fresh12 = newMask(position);
                    current = *referenceMasks.offset(index as isize);
                } else {
                    (*current).next = newMask(position);
                    current = (*current).next;
                }
                openMask = true_0 as boolean;
                position += 1;
            } else {
                openMask = false_0 as boolean;
                position += 1;
            }
        }
        index += 1;
    }
    if c as ::core::ffi::c_int != '\0' as i32 {
        ungetc(c as ::core::ffi::c_int, file);
    }
    return referenceMasks;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn scanBinaryReferenceSequences(
    mut seqReadInfo: *mut SequencesReader,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        ::core::mem::size_of::<*mut Mask>() as size_t,
        b"Mask*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    let mut file: *mut FILE = fopen(
        (*seqReadInfo).m_namesFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Couldn't read file %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*seqReadInfo).m_namesFilename,
        );
    } else {
        velvetLog(
            b"Reading mapping info from %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*seqReadInfo).m_namesFilename,
        );
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut start: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
        let mut finish: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
        let mut number: ::core::ffi::c_long = 0;
        let mut cat: ::core::ffi::c_long = 0;
        c = getc(file) as ::core::ffi::c_char;
        if c as ::core::ffi::c_int != '>' as i32 {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"names line did not start with >\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file);
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%*[^\t]\t%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut number,
            &raw mut cat,
        );
        if number as IDnum != index + 1 as IDnum {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"sequence %ld != expected %ld\0" as *const u8 as *const ::core::ffi::c_char,
                number,
                index as ::core::ffi::c_long,
            );
        }
        if cat as Category as ::core::ffi::c_int != REFERENCE {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"unexpected category %ld\0" as *const u8 as *const ::core::ffi::c_char,
                cat,
            );
        }
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c != 0) {
                break;
            }
            if c as ::core::ffi::c_int == EOF || c as ::core::ffi::c_int == '>' as i32 {
                break;
            }
            ungetc(c as ::core::ffi::c_int, file);
            fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file);
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut start,
                &raw mut finish,
            );
            if (*referenceMasks.offset(index as isize)).is_null() {
                let ref mut fresh8 = *referenceMasks.offset(index as isize);
                *fresh8 = newMask(start as Coordinate);
                (**referenceMasks.offset(index as isize)).finish = finish as Coordinate;
                current = *referenceMasks.offset(index as isize);
            } else {
                (*current).next = newMask(start as Coordinate);
                (*(*current).next).finish = finish as Coordinate;
                current = (*current).next;
            }
        }
        ungetc(c as ::core::ffi::c_int, file);
        index += 1;
    }
    fclose(file);
    return referenceMasks;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn scanBinaryReferenceSequences(
    mut seqReadInfo: *mut SequencesReader,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        ::core::mem::size_of::<*mut Mask>() as size_t,
        b"Mask*\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    let mut file: *mut FILE = fopen(
        (*seqReadInfo).m_namesFilename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if file.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Couldn't read file %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*seqReadInfo).m_namesFilename,
        );
    } else {
        velvetLog(
            b"Reading mapping info from %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*seqReadInfo).m_namesFilename,
        );
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut start: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
        let mut finish: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
        let mut number: ::core::ffi::c_long = 0;
        let mut cat: ::core::ffi::c_long = 0;
        c = getc(file) as ::core::ffi::c_char;
        if c as ::core::ffi::c_int != '>' as i32 {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"names line did not start with >\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file);
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%*[^\t]\t%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut number,
            &raw mut cat,
        );
        if number as IDnum != index + 1 as IDnum {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"sequence %ld != expected %ld\0" as *const u8 as *const ::core::ffi::c_char,
                number,
                index as ::core::ffi::c_long,
            );
        }
        if cat as Category as ::core::ffi::c_int != REFERENCE {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"unexpected category %ld\0" as *const u8 as *const ::core::ffi::c_char,
                cat,
            );
        }
        loop {
            c = getc(file) as ::core::ffi::c_char;
            if !(c != 0) {
                break;
            }
            if c as ::core::ffi::c_int == EOF || c as ::core::ffi::c_int == '>' as i32 {
                break;
            }
            ungetc(c as ::core::ffi::c_int, file);
            fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, file);
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut start,
                &raw mut finish,
            );
            if (*referenceMasks.offset(index as isize)).is_null() {
                let ref mut fresh13 = *referenceMasks.offset(index as isize);
                *fresh13 = newMask(start as Coordinate);
                (**referenceMasks.offset(index as isize)).finish = finish as Coordinate;
                current = *referenceMasks.offset(index as isize);
            } else {
                (*current).next = newMask(start as Coordinate);
                (*(*current).next).finish = finish as Coordinate;
                current = (*current).next;
            }
        }
        ungetc(c as ::core::ffi::c_int, file);
        index += 1;
    }
    fclose(file);
    return referenceMasks;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn inputSequenceArrayIntoSplayTableAndArchive(
    mut reads: *mut ReadSet,
    mut table: *mut SplayTable,
    mut filename: *mut ::core::ffi::c_char,
    mut seqFilename: *mut ::core::ffi::c_char,
) {
    let mut index: IDnum = 0;
    let mut sequenceCount: IDnum = (*reads).readCount;
    let mut array: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut outfile: *mut FILE = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    let mut seqFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut kmerCount: IDnum = 0;
    let mut referenceSequenceCount: IDnum = 0 as IDnum;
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
    let mut seqReadInfo: SequencesReader = SequencesReader {
        m_seqFilename: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        m_pFile: ::core::ptr::null_mut::<FILE>(),
        m_sequences: ::core::ptr::null_mut::<ReadSet>(),
        m_bIsBinary: 0,
        m_namesFilename: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader {
            m_numCategories: 0,
            m_magic: 0,
            m_bDoubleStrand: 0,
            m_bColor: 0,
            m_sequenceCnt: 0,
            m_timeStamp: 0,
            m_seqNuclStoreSize: 0,
            m_minSeqLen: 0,
            m_maxSeqLen: 0,
            m_totalSeqLen: 0,
            m_bFileWriteCompleted: 0,
        },
        m_numCategories: 0,
        m_currCategory: 0,
        m_minSeqLen: 0,
        m_maxSeqLen: 0,
        m_pReadBuffer: ::core::ptr::null_mut::<uint8_t>(),
        m_pReadBufEnd: ::core::ptr::null_mut::<uint8_t>(),
        m_readBufPos: 0,
        m_pCurrentReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_pNextReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_currentNuclReadIdx: 0,
        m_currentReadLength: 0,
        m_refCnt: 0,
        m_bIsRef: 0,
        m_ppCurrString: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    };
    memset(
        &raw mut seqReadInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<SequencesReader>() as size_t,
    );
    if isCreateBinary() != 0 {
        seqReadInfo.m_bIsBinary = true_0 as boolean;
        seqReadInfo.m_pFile =
            openCnySeqForRead(seqFilename, &raw mut seqReadInfo.m_unifiedSeqFileHeader);
        if seqReadInfo.m_pFile.is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
                seqFilename,
            );
        }
        seqReadInfo.m_namesFilename = mallocOrExit3(
            strlen(seqFilename)
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        sprintf(
            seqReadInfo.m_namesFilename,
            b"%s.names\0" as *const u8 as *const ::core::ffi::c_char,
            seqFilename,
        );
        seqReadInfo.m_numCategories = seqReadInfo.m_unifiedSeqFileHeader.m_numCategories;
        seqReadInfo.m_minSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_minSeqLen;
        seqReadInfo.m_maxSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_maxSeqLen;
        seqReadInfo.m_bIsRef = false_0 as boolean;
        seqReadInfo.m_pReadBuffer = mallocOrExit3(
            (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
            ::core::mem::size_of::<uint8_t>() as size_t,
            b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut uint8_t;
        seqReadInfo.m_pReadBufEnd = ::core::ptr::null_mut::<uint8_t>();
        seqReadInfo.m_pCurrentReadPtr = seqReadInfo.m_pReadBufEnd;
        resetCnySeqCurrentRead(&raw mut seqReadInfo);
    } else {
        seqReadInfo.m_bIsBinary = false_0 as boolean;
    }
    let mut mapReferenceIDs: *mut *mut IDnum = ::core::ptr::null_mut::<*mut IDnum>();
    let mut mapCoords: *mut *mut Coordinate = ::core::ptr::null_mut::<*mut Coordinate>();
    let mut mapCount: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = 0;
    let mut seqID: IDnum = 0 as IDnum;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut maxCount: Coordinate = 20 as Coordinate;
    let mut counter: Coordinate = 0 as Coordinate;
    let mut referenceMasks: *mut *mut Mask = ::core::ptr::null_mut::<*mut Mask>();
    if outfile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Couldn't write to file %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        velvetLog(
            b"Writing into roadmap file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount
        && *(*reads).categories.offset(index as isize) as ::core::ffi::c_int == REFERENCE
    {
        referenceSequenceCount += 1;
        index += 1;
    }
    velvetFprintf(
        outfile,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        sequenceCount as ::core::ffi::c_long,
        referenceSequenceCount as ::core::ffi::c_long,
        (*table).WORDLENGTH,
        (*table).double_strand as ::core::ffi::c_short as ::core::ffi::c_int,
    );
    if (*reads).tSequences.is_null() {
        convertSequences(reads);
    }
    gettimeofday(&raw mut start, NULL_0);
    array = (*reads).tSequences;
    annotationBuffer = newStringBuffer(BUFFER_SIZE as size_t);
    if referenceSequenceCount != 0 && {
        kmerCount = countReferenceKmers(reads, (*table).WORDLENGTH) as IDnum;
        kmerCount > 0 as IDnum
    } {
        (*table).kmerOccurenceTable =
            newKmerOccurenceTable(24 as ::core::ffi::c_short, (*table).WORDLENGTH);
        allocateKmerOccurences(kmerCount, (*table).kmerOccurenceTable);
        if seqReadInfo.m_bIsBinary != 0 {
            referenceMasks =
                scanBinaryReferenceSequences(&raw mut seqReadInfo, referenceSequenceCount);
            index = 0 as ::core::ffi::c_int as IDnum;
            while index < referenceSequenceCount {
                let mut cmpString: TightString = TightString {
                    sequence: ::core::ptr::null_mut::<Codon>(),
                    length: 0,
                };
                cmpString.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    ::core::mem::size_of::<uint8_t>() as size_t,
                    b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (::core::mem::size_of::<RefInfo>() as usize)
                            .wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    let mut refElem: RefInfo = RefInfo {
                        m_referenceID: 0,
                        m_pos: 0,
                    };
                    let mut refIdx: uint32_t = 0;
                    refIdx = 0 as uint32_t;
                    while refIdx < seqReadInfo.m_refCnt {
                        refElem.m_referenceID = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refElem.m_pos = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx = refIdx.wrapping_add(1);
                    }
                }
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                free(cmpString.sequence as *mut ::core::ffi::c_void);
                index += 1;
            }
        } else {
            seqFile = fopen(
                seqFilename,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if seqFile.is_null() {
                exitErrorf(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    b"Couldn't write to file %s\0" as *const u8 as *const ::core::ffi::c_char,
                    seqFilename,
                );
            } else {
                velvetLog(
                    b"Reading mapping info from file %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    seqFilename,
                );
            }
            seqReadInfo.m_pFile = seqFile;
            referenceMasks = scanReferenceSequences(seqFile, referenceSequenceCount);
        }
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < referenceSequenceCount {
            inputReferenceIntoSplayTable(
                getTightStringInArray(array, index),
                table,
                outfile,
                index + 1 as IDnum,
                *referenceMasks.offset(index as isize),
            );
            index += 1;
        }
        if !maskMemory.is_null() {
            destroyRecycleBin(maskMemory);
        }
        maskMemory = ::core::ptr::null_mut::<RecycleBin>();
        sortKmerOccurenceTable((*table).kmerOccurenceTable);
    }
    velvetLog(b"Inputting sequences...\n\0" as *const u8 as *const ::core::ffi::c_char);
    if !(*table).kmerOccurenceTable.is_null() {
        mapReferenceIDs = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<*mut IDnum>() as size_t,
            b"IDnum*\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut IDnum;
        mapCoords = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<*mut Coordinate>() as size_t,
            b"Coordinate *\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut Coordinate;
        mapCount = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<Coordinate>() as size_t,
            b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Coordinate;
        let mut refArray: *mut RefInfo = ::core::ptr::null_mut::<RefInfo>();
        if seqReadInfo.m_bIsBinary != 0 {
            let mut cmpString_0: TightString = TightString {
                sequence: ::core::ptr::null_mut::<Codon>(),
                length: 0,
            };
            seqID = referenceSequenceCount + 1 as IDnum;
            while seqID < sequenceCount + 1 as IDnum {
                cmpString_0.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString_0.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    ::core::mem::size_of::<uint8_t>() as size_t,
                    b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString_0.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (::core::mem::size_of::<RefInfo>() as usize)
                            .wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    refArray = callocOrExit3(
                        seqReadInfo.m_refCnt as size_t,
                        ::core::mem::size_of::<RefInfo>() as size_t,
                        b"RefInfo\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut RefInfo;
                    let mut refIdx_0: uint32_t = 0;
                    refIdx_0 = 0 as uint32_t;
                    while refIdx_0 < seqReadInfo.m_refCnt {
                        (*refArray.offset(refIdx_0 as isize)).m_referenceID =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        (*refArray.offset(refIdx_0 as isize)).m_pos =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx_0 = refIdx_0.wrapping_add(1);
                    }
                }
                free(cmpString_0.sequence as *mut ::core::ffi::c_void);
                *mapCount.offset((seqID - 1 as IDnum) as isize) = counter;
                counter = 0 as Coordinate;
                maxCount = 20 as Coordinate;
                let ref mut fresh9 = *mapReferenceIDs.offset(seqID as isize);
                *fresh9 = callocOrExit3(
                    maxCount as size_t,
                    ::core::mem::size_of::<IDnum>() as size_t,
                    b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut IDnum;
                let ref mut fresh10 = *mapCoords.offset(seqID as isize);
                *fresh10 = callocOrExit3(
                    maxCount as size_t,
                    ::core::mem::size_of::<Coordinate>() as size_t,
                    b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut Coordinate;
                if seqReadInfo.m_bIsRef != 0 {
                    while counter < seqReadInfo.m_refCnt as Coordinate {
                        *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_referenceID as IDnum;
                        *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_pos as Coordinate;
                        counter += 1;
                        if counter == maxCount {
                            maxCount = (maxCount as ::core::ffi::c_long * 2 as ::core::ffi::c_long)
                                as Coordinate;
                            let ref mut fresh11 = *mapReferenceIDs.offset(seqID as isize);
                            *fresh11 = reallocOrExit4(
                                *mapReferenceIDs.offset(seqID as isize) as *mut ::core::ffi::c_void,
                                maxCount as size_t,
                                ::core::mem::size_of::<IDnum>() as size_t,
                                b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut IDnum;
                            let ref mut fresh12 = *mapCoords.offset(seqID as isize);
                            *fresh12 = reallocOrExit4(
                                *mapCoords.offset(seqID as isize) as *mut ::core::ffi::c_void,
                                maxCount as size_t,
                                ::core::mem::size_of::<Coordinate>() as size_t,
                                b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut Coordinate;
                        }
                    }
                    free(refArray as *mut ::core::ffi::c_void);
                }
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                seqID += 1;
            }
        } else {
            while !seqFile.is_null() && {
                c = getc(seqFile) as ::core::ffi::c_char;
                c as ::core::ffi::c_int != EOF
            } {
                if c as ::core::ffi::c_int == '>' as i32 {
                    *mapCount.offset(seqID as isize) = counter;
                    counter = 0 as Coordinate;
                    maxCount = 20 as Coordinate;
                    fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, seqFile);
                    sscanf(
                        &raw mut line as *mut ::core::ffi::c_char,
                        b"%*[^\t]\t%li\t\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut long_var,
                    );
                    seqID = long_var as IDnum;
                    let ref mut fresh13 = *mapReferenceIDs.offset(seqID as isize);
                    *fresh13 = callocOrExit3(
                        maxCount as size_t,
                        ::core::mem::size_of::<IDnum>() as size_t,
                        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut IDnum;
                    let ref mut fresh14 = *mapCoords.offset(seqID as isize);
                    *fresh14 = callocOrExit3(
                        maxCount as size_t,
                        ::core::mem::size_of::<Coordinate>() as size_t,
                        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut Coordinate;
                } else if c as ::core::ffi::c_int == 'M' as i32 {
                    fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, seqFile);
                    sscanf(
                        &raw mut line as *mut ::core::ffi::c_char,
                        b"\t%li\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut long_var,
                        &raw mut longlong_var,
                    );
                    *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                        long_var as IDnum;
                    *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                        longlong_var as Coordinate;
                    counter += 1;
                    if counter == maxCount {
                        maxCount = (maxCount as ::core::ffi::c_long * 2 as ::core::ffi::c_long)
                            as Coordinate;
                        let ref mut fresh15 = *mapReferenceIDs.offset(seqID as isize);
                        *fresh15 = reallocOrExit4(
                            *mapReferenceIDs.offset(seqID as isize) as *mut ::core::ffi::c_void,
                            maxCount as size_t,
                            ::core::mem::size_of::<IDnum>() as size_t,
                            b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut IDnum;
                        let ref mut fresh16 = *mapCoords.offset(seqID as isize);
                        *fresh16 = reallocOrExit4(
                            *mapCoords.offset(seqID as isize) as *mut ::core::ffi::c_void,
                            maxCount as size_t,
                            ::core::mem::size_of::<Coordinate>() as size_t,
                            b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut Coordinate;
                    }
                }
            }
        }
    }
    if !seqFile.is_null() {
        fclose(seqFile);
    }
    if seqReadInfo.m_bIsBinary != 0 {
        if !seqReadInfo.m_pReadBuffer.is_null() {
            free(seqReadInfo.m_pReadBuffer as *mut ::core::ffi::c_void);
        }
        fclose(seqReadInfo.m_pFile);
    }
    index = referenceSequenceCount;
    while index < sequenceCount {
        let mut second_in_pair: boolean = 0;
        if index % 1000000 as IDnum == 0 as IDnum {
            velvetLog(
                b"Inputting sequence %li / %li\n\0" as *const u8 as *const ::core::ffi::c_char,
                index as ::core::ffi::c_long,
                sequenceCount as ::core::ffi::c_long,
            );
            fflush(stdout);
        }
        if *(*reads).categories.offset(index as isize) as ::core::ffi::c_int == REFERENCE {
            velvetLog(
                b"Reference sequence placed after a non-reference read!\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            velvetLog(
                b">> Please re-order the filenames in your command line so as to have the reference sequence files before all the others\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            crate::src::globals::exit_debug(0 as ::core::ffi::c_int);
        }
        second_in_pair = (*(*reads).categories.offset(index as isize) as ::core::ffi::c_int
            % 2 as ::core::ffi::c_int
            != 0
            && isSecondInPair(reads, index) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as boolean;
        if !(*table).kmerOccurenceTable.is_null() {
            inputSequenceIntoSplayTable(
                array,
                table,
                outfile,
                second_in_pair,
                *mapReferenceIDs.offset((index + 1 as IDnum) as isize),
                *mapCoords.offset((index + 1 as IDnum) as isize),
                *mapCount.offset((index + 1 as IDnum) as isize),
                index + 1 as IDnum,
            );
        } else {
            inputSequenceIntoSplayTable(
                array,
                table,
                outfile,
                second_in_pair,
                ::core::ptr::null_mut::<IDnum>(),
                ::core::ptr::null_mut::<Coordinate>(),
                0 as Coordinate,
                index + 1 as IDnum,
            );
        }
        index += 1;
    }
    destroyStringBuffer(annotationBuffer, 1 as boolean);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Sequences loaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    fclose(outfile);
    if !mapReferenceIDs.is_null() {
        free(mapReferenceIDs as *mut ::core::ffi::c_void);
        free(mapCoords as *mut ::core::ffi::c_void);
        free(mapCount as *mut ::core::ffi::c_void);
    }
    if !referenceMasks.is_null() {
        free(referenceMasks as *mut ::core::ffi::c_void);
    }
    if !seqReadInfo.m_namesFilename.is_null() {
        free(seqReadInfo.m_namesFilename as *mut ::core::ffi::c_void);
    }
    velvetLog(b"Done inputting sequences\n\0" as *const u8 as *const ::core::ffi::c_char);
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn inputSequenceArrayIntoSplayTableAndArchive(
    mut reads: *mut ReadSet,
    mut table: *mut SplayTable,
    mut filename: *mut ::core::ffi::c_char,
    mut seqFilename: *mut ::core::ffi::c_char,
) {
    let mut index: IDnum = 0;
    let mut sequenceCount: IDnum = (*reads).readCount;
    let mut array: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut outfile: *mut FILE = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    let mut seqFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut kmerCount: IDnum = 0;
    let mut referenceSequenceCount: IDnum = 0 as IDnum;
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
    let mut seqReadInfo: SequencesReader = SequencesReader {
        m_seqFilename: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        m_pFile: ::core::ptr::null_mut::<FILE>(),
        m_sequences: ::core::ptr::null_mut::<ReadSet>(),
        m_bIsBinary: 0,
        m_namesFilename: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader {
            m_numCategories: 0,
            m_magic: 0,
            m_bDoubleStrand: 0,
            m_bColor: 0,
            m_sequenceCnt: 0,
            m_timeStamp: 0,
            m_seqNuclStoreSize: 0,
            m_minSeqLen: 0,
            m_maxSeqLen: 0,
            m_totalSeqLen: 0,
            m_bFileWriteCompleted: 0,
        },
        m_numCategories: 0,
        m_currCategory: 0,
        m_minSeqLen: 0,
        m_maxSeqLen: 0,
        m_pReadBuffer: ::core::ptr::null_mut::<uint8_t>(),
        m_pReadBufEnd: ::core::ptr::null_mut::<uint8_t>(),
        m_readBufPos: 0,
        m_pCurrentReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_pNextReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_currentNuclReadIdx: 0,
        m_currentReadLength: 0,
        m_refCnt: 0,
        m_bIsRef: 0,
        m_ppCurrString: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    };
    memset(
        &raw mut seqReadInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<SequencesReader>() as size_t,
    );
    if isCreateBinary() != 0 {
        seqReadInfo.m_bIsBinary = true_0 as boolean;
        seqReadInfo.m_pFile =
            openCnySeqForRead(seqFilename, &raw mut seqReadInfo.m_unifiedSeqFileHeader);
        if seqReadInfo.m_pFile.is_null() {
            exitErrorf(
                EXIT_FAILURE,
                true_0 as boolean,
                b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
                seqFilename,
            );
        }
        seqReadInfo.m_namesFilename = mallocOrExit3(
            strlen(seqFilename)
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        sprintf(
            seqReadInfo.m_namesFilename,
            b"%s.names\0" as *const u8 as *const ::core::ffi::c_char,
            seqFilename,
        );
        seqReadInfo.m_numCategories = seqReadInfo.m_unifiedSeqFileHeader.m_numCategories;
        seqReadInfo.m_minSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_minSeqLen;
        seqReadInfo.m_maxSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_maxSeqLen;
        seqReadInfo.m_bIsRef = false_0 as boolean;
        seqReadInfo.m_pReadBuffer = mallocOrExit3(
            (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
            ::core::mem::size_of::<uint8_t>() as size_t,
            b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut uint8_t;
        seqReadInfo.m_pReadBufEnd = ::core::ptr::null_mut::<uint8_t>();
        seqReadInfo.m_pCurrentReadPtr = seqReadInfo.m_pReadBufEnd;
        resetCnySeqCurrentRead(&raw mut seqReadInfo);
    } else {
        seqReadInfo.m_bIsBinary = false_0 as boolean;
    }
    let mut mapReferenceIDs: *mut *mut IDnum = ::core::ptr::null_mut::<*mut IDnum>();
    let mut mapCoords: *mut *mut Coordinate = ::core::ptr::null_mut::<*mut Coordinate>();
    let mut mapCount: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut c: ::core::ffi::c_char = 0;
    let mut seqID: IDnum = 0 as IDnum;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut maxCount: Coordinate = 20 as Coordinate;
    let mut counter: Coordinate = 0 as Coordinate;
    let mut referenceMasks: *mut *mut Mask = ::core::ptr::null_mut::<*mut Mask>();
    if outfile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Couldn't write to file %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        velvetLog(
            b"Writing into roadmap file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount
        && *(*reads).categories.offset(index as isize) as ::core::ffi::c_int == REFERENCE
    {
        referenceSequenceCount += 1;
        index += 1;
    }
    velvetFprintf(
        outfile,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        sequenceCount as ::core::ffi::c_long,
        referenceSequenceCount as ::core::ffi::c_long,
        (*table).WORDLENGTH,
        (*table).double_strand as ::core::ffi::c_short as ::core::ffi::c_int,
    );
    if (*reads).tSequences.is_null() {
        convertSequences(reads);
    }
    gettimeofday(&raw mut start, NULL_0);
    array = (*reads).tSequences;
    if omp_get_max_threads() == 1 as ::core::ffi::c_int {
        omp_set_num_threads(2 as ::core::ffi::c_int);
        omp_set_nested(0 as ::core::ffi::c_int);
    } else {
        omp_set_nested(1 as ::core::ffi::c_int);
    }
    initAnnotationBuffers();
    if referenceSequenceCount != 0 && {
        kmerCount = countReferenceKmers(reads, (*table).WORDLENGTH) as IDnum;
        kmerCount > 0 as IDnum
    } {
        (*table).kmerOccurenceTable =
            newKmerOccurenceTable(24 as ::core::ffi::c_short, (*table).WORDLENGTH);
        allocateKmerOccurences(kmerCount, (*table).kmerOccurenceTable);
        if seqReadInfo.m_bIsBinary != 0 {
            referenceMasks =
                scanBinaryReferenceSequences(&raw mut seqReadInfo, referenceSequenceCount);
            index = 0 as ::core::ffi::c_int as IDnum;
            while index < referenceSequenceCount {
                let mut cmpString: TightString = TightString {
                    sequence: ::core::ptr::null_mut::<Codon>(),
                    length: 0,
                };
                cmpString.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    ::core::mem::size_of::<uint8_t>() as size_t,
                    b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (::core::mem::size_of::<RefInfo>() as usize)
                            .wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    let mut refElem: RefInfo = RefInfo {
                        m_referenceID: 0,
                        m_pos: 0,
                    };
                    let mut refIdx: uint32_t = 0;
                    refIdx = 0 as uint32_t;
                    while refIdx < seqReadInfo.m_refCnt {
                        refElem.m_referenceID = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refElem.m_pos = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx = refIdx.wrapping_add(1);
                    }
                }
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                free(cmpString.sequence as *mut ::core::ffi::c_void);
                index += 1;
            }
        } else {
            seqFile = fopen(
                seqFilename,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if seqFile.is_null() {
                exitErrorf(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    b"Couldn't write to file %s\0" as *const u8 as *const ::core::ffi::c_char,
                    seqFilename,
                );
            } else {
                velvetLog(
                    b"Reading mapping info from file %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    seqFilename,
                );
            }
            seqReadInfo.m_pFile = seqFile;
            referenceMasks = scanReferenceSequences(seqFile, referenceSequenceCount);
        }
        PRODUCING.store(true, Ordering::Release);
        crate::omp::sections(|section| {
            if section == 1 {
                bufferWritter(outfile);
            } else {
                crate::omp::for_each(
                    0 as ::core::ffi::c_int as IDnum,
                    (i64::from(referenceSequenceCount)
                        - i64::from(0 as ::core::ffi::c_int as IDnum))
                    .max(0),
                    1,
                    0 as u32,
                    |index| {
                        inputReferenceIntoSplayTable(
                            getTightStringInArray(array, index),
                            table,
                            outfile,
                            index + 1 as IDnum,
                            *referenceMasks.offset(index as isize),
                        );
                    },
                );
                for worker in (0..omp_get_max_threads()).rev() {
                    pushBufferCommit(worker);
                }
                PRODUCING.store(false, Ordering::Release);
            }
        });
        if !maskMemory.is_null() {
            destroyRecycleBin(maskMemory);
        }
        maskMemory = ::core::ptr::null_mut::<RecycleBin>();
        sortKmerOccurenceTable((*table).kmerOccurenceTable);
    }
    velvetLog(b"Inputting sequences...\n\0" as *const u8 as *const ::core::ffi::c_char);
    if !(*table).kmerOccurenceTable.is_null() {
        mapReferenceIDs = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<*mut IDnum>() as size_t,
            b"IDnum*\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut IDnum;
        mapCoords = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<*mut Coordinate>() as size_t,
            b"Coordinate *\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut Coordinate;
        mapCount = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            ::core::mem::size_of::<Coordinate>() as size_t,
            b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Coordinate;
        let mut refArray: *mut RefInfo = ::core::ptr::null_mut::<RefInfo>();
        if seqReadInfo.m_bIsBinary != 0 {
            let mut cmpString_0: TightString = TightString {
                sequence: ::core::ptr::null_mut::<Codon>(),
                length: 0,
            };
            seqID = referenceSequenceCount + 1 as IDnum;
            while seqID < sequenceCount + 1 as IDnum {
                cmpString_0.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString_0.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    ::core::mem::size_of::<uint8_t>() as size_t,
                    b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString_0.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (::core::mem::size_of::<RefInfo>() as usize)
                            .wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    refArray = callocOrExit3(
                        seqReadInfo.m_refCnt as size_t,
                        ::core::mem::size_of::<RefInfo>() as size_t,
                        b"RefInfo\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut RefInfo;
                    let mut refIdx_0: uint32_t = 0;
                    refIdx_0 = 0 as uint32_t;
                    while refIdx_0 < seqReadInfo.m_refCnt {
                        (*refArray.offset(refIdx_0 as isize)).m_referenceID =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        (*refArray.offset(refIdx_0 as isize)).m_pos =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx_0 = refIdx_0.wrapping_add(1);
                    }
                }
                free(cmpString_0.sequence as *mut ::core::ffi::c_void);
                *mapCount.offset((seqID - 1 as IDnum) as isize) = counter;
                counter = 0 as Coordinate;
                maxCount = 20 as Coordinate;
                let ref mut fresh14 = *mapReferenceIDs.offset(seqID as isize);
                *fresh14 = callocOrExit3(
                    maxCount as size_t,
                    ::core::mem::size_of::<IDnum>() as size_t,
                    b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut IDnum;
                let ref mut fresh15 = *mapCoords.offset(seqID as isize);
                *fresh15 = callocOrExit3(
                    maxCount as size_t,
                    ::core::mem::size_of::<Coordinate>() as size_t,
                    b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut Coordinate;
                if seqReadInfo.m_bIsRef != 0 {
                    while counter < seqReadInfo.m_refCnt as Coordinate {
                        *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_referenceID as IDnum;
                        *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_pos as Coordinate;
                        counter += 1;
                        if counter == maxCount {
                            maxCount = (maxCount as ::core::ffi::c_long * 2 as ::core::ffi::c_long)
                                as Coordinate;
                            let ref mut fresh16 = *mapReferenceIDs.offset(seqID as isize);
                            *fresh16 = reallocOrExit4(
                                *mapReferenceIDs.offset(seqID as isize) as *mut ::core::ffi::c_void,
                                maxCount as size_t,
                                ::core::mem::size_of::<IDnum>() as size_t,
                                b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut IDnum;
                            let ref mut fresh17 = *mapCoords.offset(seqID as isize);
                            *fresh17 = reallocOrExit4(
                                *mapCoords.offset(seqID as isize) as *mut ::core::ffi::c_void,
                                maxCount as size_t,
                                ::core::mem::size_of::<Coordinate>() as size_t,
                                b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut Coordinate;
                        }
                    }
                    free(refArray as *mut ::core::ffi::c_void);
                }
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                seqID += 1;
            }
        } else {
            while !seqFile.is_null() && {
                c = getc(seqFile) as ::core::ffi::c_char;
                c as ::core::ffi::c_int != EOF
            } {
                if c as ::core::ffi::c_int == '>' as i32 {
                    *mapCount.offset(seqID as isize) = counter;
                    counter = 0 as Coordinate;
                    maxCount = 20 as Coordinate;
                    fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, seqFile);
                    sscanf(
                        &raw mut line as *mut ::core::ffi::c_char,
                        b"%*[^\t]\t%li\t\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut long_var,
                    );
                    seqID = long_var as IDnum;
                    let ref mut fresh18 = *mapReferenceIDs.offset(seqID as isize);
                    *fresh18 = callocOrExit3(
                        maxCount as size_t,
                        ::core::mem::size_of::<IDnum>() as size_t,
                        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut IDnum;
                    let ref mut fresh19 = *mapCoords.offset(seqID as isize);
                    *fresh19 = callocOrExit3(
                        maxCount as size_t,
                        ::core::mem::size_of::<Coordinate>() as size_t,
                        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut Coordinate;
                } else if c as ::core::ffi::c_int == 'M' as i32 {
                    fgets(&raw mut line as *mut ::core::ffi::c_char, MAXLINE, seqFile);
                    sscanf(
                        &raw mut line as *mut ::core::ffi::c_char,
                        b"\t%li\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut long_var,
                        &raw mut longlong_var,
                    );
                    *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                        long_var as IDnum;
                    *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                        longlong_var as Coordinate;
                    counter += 1;
                    if counter == maxCount {
                        maxCount = (maxCount as ::core::ffi::c_long * 2 as ::core::ffi::c_long)
                            as Coordinate;
                        let ref mut fresh20 = *mapReferenceIDs.offset(seqID as isize);
                        *fresh20 = reallocOrExit4(
                            *mapReferenceIDs.offset(seqID as isize) as *mut ::core::ffi::c_void,
                            maxCount as size_t,
                            ::core::mem::size_of::<IDnum>() as size_t,
                            b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut IDnum;
                        let ref mut fresh21 = *mapCoords.offset(seqID as isize);
                        *fresh21 = reallocOrExit4(
                            *mapCoords.offset(seqID as isize) as *mut ::core::ffi::c_void,
                            maxCount as size_t,
                            ::core::mem::size_of::<Coordinate>() as size_t,
                            b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut Coordinate;
                    }
                }
            }
        }
    }
    if !seqFile.is_null() {
        fclose(seqFile);
    }
    if seqReadInfo.m_bIsBinary != 0 {
        if !seqReadInfo.m_pReadBuffer.is_null() {
            free(seqReadInfo.m_pReadBuffer as *mut ::core::ffi::c_void);
        }
        fclose(seqReadInfo.m_pFile);
    }
    PRODUCING.store(true, Ordering::Release);
    crate::omp::sections(|section| {
        if section == 1 {
            bufferWritter(outfile);
        } else {
            crate::omp::for_each(
                referenceSequenceCount,
                (i64::from(sequenceCount) - i64::from(referenceSequenceCount)).max(0),
                1,
                0 as u32,
                |index| {
                    let mut second_in_pair: boolean = 0;
                    if index % 1000000 as IDnum == 0 as IDnum {
                        velvetLog(
                            b"Inputting sequence %li / %li\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            index as ::core::ffi::c_long,
                            sequenceCount as ::core::ffi::c_long,
                        );
                        fflush(stdout);
                    }
                    if *(*reads).categories.offset(index as isize) as ::core::ffi::c_int
                        == REFERENCE
                    {
                        velvetLog(
                            b"Reference sequence placed after a non-reference read!\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        velvetLog(
                        b">> Please re-order the filenames in your command line so as to have the reference sequence files before all the others\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                        crate::src::globals::exit_debug(0 as ::core::ffi::c_int);
                    }
                    second_in_pair = (*(*reads).categories.offset(index as isize)
                        as ::core::ffi::c_int
                        % 2 as ::core::ffi::c_int
                        != 0
                        && isSecondInPair(reads, index) as ::core::ffi::c_int != 0)
                        as ::core::ffi::c_int as boolean;
                    if !(*table).kmerOccurenceTable.is_null() {
                        inputSequenceIntoSplayTable(
                            array,
                            table,
                            outfile,
                            second_in_pair,
                            *mapReferenceIDs.offset((index + 1 as IDnum) as isize),
                            *mapCoords.offset((index + 1 as IDnum) as isize),
                            *mapCount.offset((index + 1 as IDnum) as isize),
                            index + 1 as IDnum,
                        );
                    } else {
                        inputSequenceIntoSplayTable(
                            array,
                            table,
                            outfile,
                            second_in_pair,
                            ::core::ptr::null_mut::<IDnum>(),
                            ::core::ptr::null_mut::<Coordinate>(),
                            0 as Coordinate,
                            index + 1 as IDnum,
                        );
                    }
                },
            );
            for worker in (0..omp_get_max_threads()).rev() {
                pushBufferCommit(worker);
            }
            PRODUCING.store(false, Ordering::Release);
        }
    });
    destroyAnnotationBuffers();
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as ::core::ffi::c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as ::core::ffi::c_long;
    }
    velvetLog(
        b" === Sequences loaded in %ld.%06ld s\n\0" as *const u8 as *const ::core::ffi::c_char,
        diff.tv_sec,
        diff.tv_usec,
    );
    fclose(outfile);
    if !mapReferenceIDs.is_null() {
        free(mapReferenceIDs as *mut ::core::ffi::c_void);
        free(mapCoords as *mut ::core::ffi::c_void);
        free(mapCount as *mut ::core::ffi::c_void);
    }
    if !referenceMasks.is_null() {
        free(referenceMasks as *mut ::core::ffi::c_void);
    }
    if !seqReadInfo.m_namesFilename.is_null() {
        free(seqReadInfo.m_namesFilename as *mut ::core::ffi::c_void);
    }
    velvetLog(b"Done inputting sequences\n\0" as *const u8 as *const ::core::ffi::c_char);
}

pub use crate::src::globals::CATEGORIES;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphStats::mask_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::kmerOccurenceTable::kmerOccurenceTable_st;
pub use crate::src::kmerOccurenceTable::kmerOccurence_st;
pub use crate::src::readSet::refInfo_st;
pub use crate::src::recycleBin::recycleBin_st;
pub use crate::src::splay::splayNode_st;
