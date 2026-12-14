// Rust translation of Velvet src/preGraph.c. See LICENSE.txt and CREDITS.txt.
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
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn newAllocArray(elementSize: size_t, name: *mut ::core::ffi::c_char) -> *mut AllocArray;
    fn destroyAllocArray(array: *mut AllocArray);
    fn allocArrayAllocate(array: *mut AllocArray) -> ArrayIdx;
    fn allocArrayFree(array: *mut AllocArray, idx: ArrayIdx);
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
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
    fn copyKmers(k1: *mut Kmer, k2: *mut Kmer);
    fn pushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide);
    fn popNucleotide(kmer: *mut Kmer) -> Nucleotide;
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
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn newAllocArrayArray(
        n: ::core::ffi::c_uint,
        elementSize: size_t,
        name: *mut ::core::ffi::c_char,
    ) -> *mut AllocArray;
    fn destroyAllocArrayArray(allocArray: *mut AllocArray);
    fn allocArrayArrayAllocate(array: *mut AllocArray) -> ArrayIdx;
    fn allocArrayArrayFree(array: *mut AllocArray, idx: ArrayIdx);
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
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
    fn copyKmers(k1: *mut Kmer, k2: *mut Kmer);
    fn pushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide);
    fn popNucleotide(kmer: *mut Kmer) -> Nucleotide;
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

pub type uint8_t = __uint8_t;

pub type uint32_t = __uint32_t;

pub type uint64_t = __uint64_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

pub use crate::src::globals::Descriptor;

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

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct preMarker_st {
    pub previous: *mut PreMarker,
    pub next: *mut PreMarker,
    pub referenceStart: IDnum,
    pub preNodeStart: IDnum,
    pub length: IDnum,
    pub referenceID: IDnum,
    pub preNodeID: IDnum,
}

pub type PreMarker = preMarker_st;

pub type PreArcI = ArrayIdx;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct preNode_st {
    pub preArcLeft: PreArcI,
    pub preArcRight: PreArcI,
    pub descriptor: *mut Descriptor,
    pub length: IDnum,
}

pub type PreNode = preNode_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct preGraph_st {
    pub preNodes: *mut PreNode,
    pub nodeReferenceMarkerCounts: *mut IDnum,
    pub nodeReferenceMarkers: *mut *mut PreMarker,
    pub sequenceCount: IDnum,
    pub referenceCount: IDnum,
    pub preNodeCount: IDnum,
    pub wordLength: ::core::ffi::c_int,
    pub double_strand: boolean,
}

pub type PreGraph = preGraph_st;

pub type AllocArrayFreeElement = AllocArrayFreeElement_st;

pub type AllocArray = AllocArray_st;

pub type PreArc = preArc_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct preArc_st {
    pub nextLeft: PreArcI,
    pub nextRight: PreArcI,
    pub multiplicity: IDnum,
    pub preNodeIDLeft: IDnum,
    pub preNodeIDRight: IDnum,
}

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

pub const NULL_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const ADENINE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const CYTOSINE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const GUANINE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const THYMINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

static mut preArcMemory: *mut AllocArray = ::core::ptr::null::<AllocArray>() as *mut AllocArray;

#[inline]
unsafe extern "C" fn PREARC_I2P(mut idx: ArrayIdx) -> *mut PreArc {
    if idx != NULL_IDX as ArrayIdx {
        return PREARC_FI2P(idx);
    }
    return ::core::ptr::null_mut::<PreArc>();
}

#[inline]
unsafe extern "C" fn PREARC_FI2P(mut idx: ArrayIdx) -> *mut PreArc {
    let i: ArrayIdx = idx.wrapping_sub(1 as ArrayIdx);
    let blockIdx: ArrayIdx = (i as size_t).wrapping_div((*preArcMemory).maxElements) as ArrayIdx;
    let elementIdx: ArrayIdx = (i as size_t).wrapping_rem((*preArcMemory).maxElements) as ArrayIdx;
    return (*(*preArcMemory).blocks.offset(blockIdx as isize) as *mut PreArc)
        .offset(elementIdx as isize) as *mut PreArc;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn allocatePreArc_pg() -> PreArcI {
    if preArcMemory.is_null() {
        preArcMemory = newAllocArray(
            ::core::mem::size_of::<PreArc>() as size_t,
            b"PreArc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    return allocArrayAllocate(preArcMemory) as PreArcI;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn allocatePreArc_pg() -> PreArcI {
    return allocArrayArrayAllocate(preArcMemory) as PreArcI;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn deallocatePreArc_pg(mut preArc: PreArcI) {
    allocArrayFree(preArcMemory, preArc as ArrayIdx);
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn deallocatePreArc_pg(mut preArc: PreArcI) {
    allocArrayArrayFree(preArcMemory, preArc as ArrayIdx);
}

#[no_mangle]
pub unsafe extern "C" fn getPreNodeLength_pg(
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) -> Coordinate {
    let mut ID: IDnum = preNodeID;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    return (*(*preGraph).preNodes.offset(ID as isize)).length as Coordinate;
}

#[no_mangle]
pub unsafe extern "C" fn preNodeCount_pg(mut preGraph: *mut PreGraph) -> IDnum {
    return (*preGraph).preNodeCount;
}

#[no_mangle]
pub unsafe extern "C" fn sequenceCount_pg(mut preGraph: *mut PreGraph) -> IDnum {
    return (*preGraph).sequenceCount;
}

#[no_mangle]
pub unsafe extern "C" fn getPreArcBetweenPreNodes_pg(
    mut originPreNodeID: IDnum,
    mut destinationPreNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) -> PreArcI {
    let mut preArc: PreArcI = 0;
    if originPreNodeID == 0 as IDnum || destinationPreNodeID == 0 as IDnum {
        return NULL_IDX as PreArcI;
    }
    preArc = getPreArc_pg(originPreNodeID, preGraph);
    while preArc != NULL_IDX as PreArcI {
        if getDestination_pg(preArc, originPreNodeID) == destinationPreNodeID {
            return preArc;
        }
        preArc = getNextPreArc_pg(preArc, originPreNodeID);
    }
    return NULL_IDX as PreArcI;
}

unsafe extern "C" fn addPreArcToPreNode_pg(
    mut preArc: PreArcI,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) {
    let mut ID: IDnum = preNodeID;
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut preArcPtr: *mut PreArcI = ::core::ptr::null_mut::<PreArcI>();
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    if ID < 0 as IDnum {
        ID = -ID;
    }
    preNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    if preNodeID > 0 as IDnum {
        preArcPtr = &raw mut (*preNode).preArcRight;
    } else {
        preArcPtr = &raw mut (*preNode).preArcLeft;
    }
    preArcVal = PREARC_I2P(preArc as ArrayIdx);
    preArcVal = PREARC_I2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        (*preArcVal).nextLeft = *preArcPtr;
        *preArcPtr = preArc;
    }
    if preNodeID == (*preArcVal).preNodeIDRight {
        (*preArcVal).nextRight = *preArcPtr;
        *preArcPtr = preArc;
    }
}

#[no_mangle]
pub unsafe extern "C" fn createPreArc_pg(
    mut originPreNodeID: IDnum,
    mut destinationPreNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) -> PreArcI {
    let mut preArc: PreArcI = 0;
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    if originPreNodeID == 0 as IDnum || destinationPreNodeID == 0 as IDnum {
        return NULL_IDX as PreArcI;
    }
    preArc = getPreArcBetweenPreNodes_pg(originPreNodeID, destinationPreNodeID, preGraph);
    if preArc != NULL_IDX as PreArcI {
        let fresh24 = &raw mut (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity;
        fresh24.write_unaligned(fresh24.read_unaligned() + 1);
        if destinationPreNodeID == -originPreNodeID {
            let fresh25 = &raw mut (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity;
            fresh25.write_unaligned(fresh25.read_unaligned() + 1);
        }
        return preArc;
    }
    preArc = allocatePreArc_pg();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    (*preArcVal).preNodeIDLeft = originPreNodeID;
    (*preArcVal).preNodeIDRight = -destinationPreNodeID;
    (*preArcVal).multiplicity = 1 as ::core::ffi::c_int as IDnum;
    addPreArcToPreNode_pg(preArc, originPreNodeID, preGraph);
    if destinationPreNodeID == -originPreNodeID {
        (*preArcVal).multiplicity += 1;
        return preArc;
    }
    addPreArcToPreNode_pg(preArc, -destinationPreNodeID, preGraph);
    return preArc;
}

#[no_mangle]
pub unsafe extern "C" fn createAnalogousPreArc_pg(
    mut originPreNodeID: IDnum,
    mut destinationPreNodeID: IDnum,
    mut refPreArc: PreArcI,
    mut preGraph: *mut PreGraph,
) {
    let mut preArc: PreArcI = 0;
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    if originPreNodeID == 0 as IDnum || destinationPreNodeID == 0 as IDnum {
        return;
    }
    preArc = getPreArcBetweenPreNodes_pg(originPreNodeID, destinationPreNodeID, preGraph);
    if preArc != NULL_IDX as PreArcI {
        let fresh26 = &raw mut (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity;
        fresh26.write_unaligned(
            (fresh26.read_unaligned() as IDnum
                + (*PREARC_FI2P(refPreArc as ArrayIdx)).multiplicity as IDnum) as IDnum,
        );
        return;
    }
    preArc = allocatePreArc_pg();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    (*preArcVal).preNodeIDLeft = originPreNodeID;
    (*preArcVal).preNodeIDRight = -destinationPreNodeID;
    (*preArcVal).multiplicity = (*PREARC_FI2P(refPreArc as ArrayIdx)).multiplicity;
    addPreArcToPreNode_pg(preArc, originPreNodeID, preGraph);
    if destinationPreNodeID == -originPreNodeID {
        return;
    }
    addPreArcToPreNode_pg(preArc, -destinationPreNodeID, preGraph);
}

unsafe extern "C" fn setNextPreArc_pg(
    mut preArc: PreArcI,
    mut preNodeID: IDnum,
    mut nextPreArc: PreArcI,
) {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        (*preArcVal).nextLeft = nextPreArc;
    }
    if preNodeID == (*preArcVal).preNodeIDRight {
        (*preArcVal).nextRight = nextPreArc;
    }
}

#[no_mangle]
pub unsafe extern "C" fn removePreArcFromList_pg(
    mut preArc: PreArcI,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) {
    let mut ID: IDnum = preNodeID;
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut preArcPtr: *mut PreArcI = ::core::ptr::null_mut::<PreArcI>();
    let mut tempPreArc: PreArcI = 0;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    preNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    if preNodeID > 0 as IDnum {
        preArcPtr = &raw mut (*preNode).preArcRight;
    } else {
        preArcPtr = &raw mut (*preNode).preArcLeft;
    }
    if *preArcPtr == preArc {
        *preArcPtr = getNextPreArc_pg(preArc, preNodeID);
        return;
    }
    tempPreArc = *preArcPtr;
    while tempPreArc != NULL_IDX as PreArcI {
        if getNextPreArc_pg(tempPreArc, preNodeID) == preArc {
            setNextPreArc_pg(tempPreArc, preNodeID, getNextPreArc_pg(preArc, preNodeID));
        }
        tempPreArc = getNextPreArc_pg(tempPreArc, preNodeID);
    }
}

#[no_mangle]
pub unsafe extern "C" fn destroyPreArc_pg(mut preArc: PreArcI, mut preGraph: *mut PreGraph) {
    let mut leftID: IDnum = 0;
    let mut rightID: IDnum = 0;
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    if preArc == NULL_IDX as PreArcI {
        return;
    }
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    leftID = (*preArcVal).preNodeIDLeft;
    rightID = (*preArcVal).preNodeIDRight;
    removePreArcFromList_pg(preArc, leftID, preGraph);
    if rightID != leftID {
        removePreArcFromList_pg(preArc, rightID, preGraph);
    }
    deallocatePreArc_pg(preArc);
}

#[no_mangle]
pub unsafe extern "C" fn destroyPreNode_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) {
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut ID: IDnum = preNodeID;
    let mut index: IDnum = 0;
    let mut preMarker: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    if ID < 0 as IDnum {
        ID = -ID;
    }
    preNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    while (*preNode).preArcLeft != NULL_IDX as PreArcI {
        destroyPreArc_pg((*preNode).preArcLeft, preGraph);
    }
    while (*preNode).preArcRight != NULL_IDX as PreArcI {
        destroyPreArc_pg((*preNode).preArcRight, preGraph);
    }
    if !(*preGraph).nodeReferenceMarkers.is_null() {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < *(*preGraph).nodeReferenceMarkerCounts.offset(ID as isize) {
            preMarker = (*(*preGraph).nodeReferenceMarkers.offset(ID as isize))
                .offset(index as isize) as *mut PreMarker;
            if !(*preMarker).previous.is_null() {
                (*(*preMarker).previous).next = ::core::ptr::null_mut::<PreMarker>();
            }
            if !(*preMarker).next.is_null() {
                (*(*preMarker).next).previous = ::core::ptr::null_mut::<PreMarker>();
            }
            (*preMarker).preNodeID = 0 as ::core::ffi::c_int as IDnum;
            (*preMarker).referenceID = 0 as ::core::ffi::c_int as IDnum;
            index += 1;
        }
        if !(*(*preGraph).nodeReferenceMarkers.offset(ID as isize)).is_null() {
            free(*(*preGraph).nodeReferenceMarkers.offset(ID as isize) as *mut ::core::ffi::c_void);
        }
        let ref mut fresh6 = *(*preGraph).nodeReferenceMarkers.offset(ID as isize);
        *fresh6 = ::core::ptr::null_mut::<PreMarker>();
        *(*preGraph).nodeReferenceMarkerCounts.offset(ID as isize) =
            0 as ::core::ffi::c_int as IDnum;
    }
    free((*preNode).descriptor as *mut ::core::ffi::c_void);
    (*preNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn destroyPreGraph_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut preNode: *mut PreNode = (*preGraph)
        .preNodes
        .offset(1 as ::core::ffi::c_int as isize)
        as *mut PreNode;
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*preGraph).preNodeCount {
        free((*preNode).descriptor as *mut ::core::ffi::c_void);
        preNode = preNode.offset(1);
        index += 1;
    }
    destroyAllocArray(preArcMemory);
    free((*preGraph).preNodes as *mut ::core::ffi::c_void);
    if !(*preGraph).nodeReferenceMarkerCounts.is_null() {
        free((*preGraph).nodeReferenceMarkerCounts as *mut ::core::ffi::c_void);
        free((*preGraph).nodeReferenceMarkers as *mut ::core::ffi::c_void);
    }
    free(preGraph as *mut ::core::ffi::c_void);
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn destroyPreGraph_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut preNode: *mut PreNode = (*preGraph)
        .preNodes
        .offset(1 as ::core::ffi::c_int as isize)
        as *mut PreNode;
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*preGraph).preNodeCount {
        free((*preNode).descriptor as *mut ::core::ffi::c_void);
        preNode = preNode.offset(1);
        index += 1;
    }
    destroyAllocArrayArray(preArcMemory);
    free((*preGraph).preNodes as *mut ::core::ffi::c_void);
    if !(*preGraph).nodeReferenceMarkerCounts.is_null() {
        free((*preGraph).nodeReferenceMarkerCounts as *mut ::core::ffi::c_void);
        free((*preGraph).nodeReferenceMarkers as *mut ::core::ffi::c_void);
    }
    free(preGraph as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn getNucleotideInDescriptor_pg(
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
pub unsafe extern "C" fn getPreNodeInPreGraph_pg(
    mut preGraph: *mut PreGraph,
    mut preNodeID: IDnum,
) -> *mut PreNode {
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    if preNodeID <= 0 as IDnum {
        abort();
    } else {
        preNode = (*preGraph).preNodes.offset(preNodeID as isize) as *mut PreNode;
        if !(*preNode).descriptor.is_null() {
            return preNode;
        } else {
            return ::core::ptr::null_mut::<PreNode>();
        }
    };
}

#[no_mangle]
pub unsafe extern "C" fn getPreArc_pg(
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) -> PreArcI {
    let mut ID: IDnum = preNodeID;
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    if ID < 0 as IDnum {
        ID = -ID;
    }
    preNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    if preNodeID > 0 as IDnum {
        return (*preNode).preArcRight;
    } else {
        return (*preNode).preArcLeft;
    };
}

#[no_mangle]
pub unsafe extern "C" fn getNextPreArc_pg(mut preArc: PreArcI, mut preNodeID: IDnum) -> PreArcI {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        return (*preArcVal).nextLeft;
    } else {
        return (*preArcVal).nextRight;
    };
}

#[no_mangle]
pub unsafe extern "C" fn getMultiplicity_pg(mut preArc: PreArcI) -> IDnum {
    if preArc == NULL_IDX as PreArcI {
        return 0 as IDnum;
    }
    return (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity;
}

#[no_mangle]
pub unsafe extern "C" fn getOtherEnd_pg(mut preArc: PreArcI, mut preNodeID: IDnum) -> IDnum {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        return (*preArcVal).preNodeIDRight;
    } else {
        return (*preArcVal).preNodeIDLeft;
    };
}

#[no_mangle]
pub unsafe extern "C" fn getDestination_pg(mut preArc: PreArcI, mut preNodeID: IDnum) -> IDnum {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    if preArc == NULL_IDX as PreArcI {
        return 0 as IDnum;
    }
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        return -(*preArcVal).preNodeIDRight;
    } else {
        return -(*preArcVal).preNodeIDLeft;
    };
}

unsafe extern "C" fn writeNucleotideInDescriptor_pg(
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
unsafe extern "C" fn mergeDescriptors_pg(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut wordLength: ::core::ffi::c_int,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0 as Descriptor;
    let mut readOffset: ::core::ffi::c_int = 0;
    let mut writeOffset: ::core::ffi::c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut newLength: Coordinate =
        destinationLength + sourceLength + wordLength as Coordinate - 1 as Coordinate;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut index: Coordinate = 0;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while (index as size_t) < arrayLength {
        *new.offset(index as isize) = 0 as Descriptor;
        index += 1;
    }
    readPtr = descr;
    writePtr = new;
    writeOffset = 0 as ::core::ffi::c_int;
    index = 0 as Coordinate;
    while index < destinationLength + wordLength as Coordinate - 1 as Coordinate {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if writeOffset == 0 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as ::core::ffi::c_int
            + ((readCopy as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int)) as Descriptor;
        readCopy = (readCopy as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 as ::core::ffi::c_int {
            writePtr = writePtr.offset(1);
            readPtr = readPtr.offset(1);
            writeOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
    readPtr = copy
        .offset(((wordLength - 1 as ::core::ffi::c_int) / 4 as ::core::ffi::c_int) as isize)
        as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = (wordLength - 1 as ::core::ffi::c_int) % 4 as ::core::ffi::c_int;
    readCopy =
        (readCopy as ::core::ffi::c_int >> readOffset * 2 as ::core::ffi::c_int) as Descriptor;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if readOffset == 0 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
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

#[inline]
unsafe extern "C" fn mergeDescriptorsH2H_pg(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut wordLength: ::core::ffi::c_int,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0;
    let mut readOffset: ::core::ffi::c_int = 0;
    let mut writeOffset: ::core::ffi::c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut newLength: Coordinate =
        destinationLength + sourceLength + wordLength as Coordinate - 1 as Coordinate;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut index: Coordinate = 0;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while (index as size_t) < arrayLength {
        *new.offset(index as isize) = 0 as Descriptor;
        index += 1;
    }
    readPtr = descr;
    readCopy = *readPtr;
    writePtr = new;
    writeOffset = 0 as ::core::ffi::c_int;
    readOffset = 0 as ::core::ffi::c_int;
    index = 0 as Coordinate;
    while index < destinationLength + wordLength as Coordinate - 1 as Coordinate {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if writeOffset == 0 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as ::core::ffi::c_int
            + ((readCopy as ::core::ffi::c_int & 3 as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int)) as Descriptor;
        readCopy = (readCopy as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 as ::core::ffi::c_int {
            writePtr = writePtr.offset(1);
            readPtr = readPtr.offset(1);
            writeOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
    readPtr = copy.offset(((sourceLength - 1 as Coordinate) / 4 as Coordinate) as isize)
        as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = ((sourceLength - 1 as Coordinate) % 4 as Coordinate) as ::core::ffi::c_int;
    readCopy = ((readCopy as ::core::ffi::c_int)
        << (3 as ::core::ffi::c_int - readOffset) * 2 as ::core::ffi::c_int)
        as Descriptor;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if readOffset == 3 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as ::core::ffi::c_int
            + (if cfg!(feature = "color") {
                readCopy & 192
            } else {
                192 - (readCopy & 192)
            }) as ::core::ffi::c_int) as Descriptor;
        readCopy = ((readCopy as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 as ::core::ffi::c_int {
            writePtr = writePtr.offset(1);
            writeOffset = 0 as ::core::ffi::c_int;
        }
        readOffset -= 1;
        if readOffset == -(1 as ::core::ffi::c_int) {
            readPtr = readPtr.offset(-1);
            readOffset = 3 as ::core::ffi::c_int;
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

#[inline]
unsafe extern "C" fn mergeDescriptorsF2F_pg(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut wordLength: ::core::ffi::c_int,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0;
    let mut readOffset: ::core::ffi::c_int = 0;
    let mut writeOffset: ::core::ffi::c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut newLength: Coordinate =
        destinationLength + sourceLength + wordLength as Coordinate - 1 as Coordinate;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut index: Coordinate = 0;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while (index as size_t) < arrayLength {
        *new.offset(index as isize) = 0 as Descriptor;
        index += 1;
    }
    writePtr = new;
    writeOffset = 0 as ::core::ffi::c_int;
    readPtr = copy.offset(
        ((sourceLength + wordLength as Coordinate - 2 as Coordinate) / 4 as Coordinate) as isize,
    ) as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = ((sourceLength + wordLength as Coordinate - 2 as Coordinate) % 4 as Coordinate)
        as ::core::ffi::c_int;
    readCopy = ((readCopy as ::core::ffi::c_int)
        << (3 as ::core::ffi::c_int - readOffset) * 2 as ::core::ffi::c_int)
        as Descriptor;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if readOffset == 3 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as ::core::ffi::c_int
            + (if cfg!(feature = "color") {
                readCopy & 192
            } else {
                192 - (readCopy & 192)
            }) as ::core::ffi::c_int) as Descriptor;
        readCopy = ((readCopy as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 as ::core::ffi::c_int {
            writePtr = writePtr.offset(1);
            writeOffset = 0 as ::core::ffi::c_int;
        }
        readOffset -= 1;
        if readOffset == -(1 as ::core::ffi::c_int) {
            readPtr = readPtr.offset(-1);
            readOffset = 3 as ::core::ffi::c_int;
        }
        index += 1;
    }
    readPtr = descr;
    readCopy = *readPtr;
    readOffset = 0 as ::core::ffi::c_int;
    index = 0 as Coordinate;
    while index < destinationLength + wordLength as Coordinate - 1 as Coordinate {
        *writePtr = (*writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if readOffset == 0 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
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

#[no_mangle]
pub unsafe extern "C" fn setMultiplicity_pg(mut preArc: PreArcI, mut mult: IDnum) {
    (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity = mult;
}

unsafe extern "C" fn updatePreArcData_pg(
    mut preArc: PreArcI,
    mut oldPreNodeID: IDnum,
    mut newPreNodeID: IDnum,
) {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if (*preArcVal).preNodeIDLeft == oldPreNodeID {
        (*preArcVal).preNodeIDLeft = newPreNodeID;
    }
    if (*preArcVal).preNodeIDRight == oldPreNodeID {
        (*preArcVal).preNodeIDRight = newPreNodeID;
    }
}

#[no_mangle]
pub unsafe extern "C" fn renumberPreNodes_pg(mut preGraph: *mut PreGraph) {
    let mut preNodeIndex: IDnum = 0;
    let mut currentPreNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut destinationPreNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut counter: IDnum = 0 as IDnum;
    let mut preNodes: IDnum = (*preGraph).preNodeCount;
    let mut newIndex: IDnum = 0;
    let mut preMarkerIndex: IDnum = 0;
    let mut preMarker: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut preArc: PreArcI = 0;
    velvetLog(b"Renumbering preNodes\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetLog(
        b"Initial preNode count %li\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*preGraph).preNodeCount as ::core::ffi::c_long,
    );
    preNodeIndex = 1 as ::core::ffi::c_int as IDnum;
    while preNodeIndex <= preNodes {
        currentPreNode = (*preGraph).preNodes.offset(preNodeIndex as isize) as *mut PreNode;
        if (*currentPreNode).descriptor.is_null() {
            counter += 1;
        } else if counter != 0 as IDnum {
            newIndex = preNodeIndex - counter;
            destinationPreNode = (*preGraph).preNodes.offset(newIndex as isize) as *mut PreNode;
            (*destinationPreNode).preArcLeft = (*currentPreNode).preArcLeft;
            (*destinationPreNode).preArcRight = (*currentPreNode).preArcRight;
            (*destinationPreNode).descriptor = (*currentPreNode).descriptor;
            (*destinationPreNode).length = (*currentPreNode).length;
            preArc = getPreArc_pg(newIndex, preGraph);
            while preArc != NULL_IDX as PreArcI {
                updatePreArcData_pg(preArc, preNodeIndex, newIndex);
                preArc = getNextPreArc_pg(preArc, newIndex);
            }
            preArc = getPreArc_pg(-newIndex, preGraph);
            while preArc != NULL_IDX as PreArcI {
                updatePreArcData_pg(preArc, -preNodeIndex, -newIndex);
                preArc = getNextPreArc_pg(preArc, -newIndex);
            }
            if !(*preGraph).nodeReferenceMarkers.is_null() {
                *(*preGraph)
                    .nodeReferenceMarkerCounts
                    .offset(newIndex as isize) = *(*preGraph)
                    .nodeReferenceMarkerCounts
                    .offset(preNodeIndex as isize);
                let ref mut fresh27 = *(*preGraph).nodeReferenceMarkers.offset(newIndex as isize);
                *fresh27 = *(*preGraph)
                    .nodeReferenceMarkers
                    .offset(preNodeIndex as isize);
                preMarkerIndex = 0 as ::core::ffi::c_int as IDnum;
                while preMarkerIndex
                    < *(*preGraph)
                        .nodeReferenceMarkerCounts
                        .offset(newIndex as isize)
                {
                    preMarker = (*(*preGraph).nodeReferenceMarkers.offset(newIndex as isize))
                        .offset(preMarkerIndex as isize)
                        as *mut PreMarker;
                    if (*preMarker).preNodeID == preNodeIndex {
                        (*preMarker).preNodeID = newIndex;
                    } else if (*preMarker).preNodeID == -preNodeIndex {
                        (*preMarker).preNodeID = -newIndex;
                    } else {
                        abort();
                    }
                    preMarkerIndex += 1;
                }
            }
        }
        preNodeIndex += 1;
    }
    (*preGraph).preNodeCount = ((*preGraph).preNodeCount as IDnum - counter as IDnum) as IDnum;
    (*preGraph).preNodes = reallocOrExit4(
        (*preGraph).preNodes as *mut ::core::ffi::c_void,
        ((*preGraph).preNodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<PreNode>() as size_t,
        b"PreNode\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut PreNode;
    velvetLog(
        b"Destroyed %li preNodes\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn emptyPreGraph_pg(
    mut sequenceCount: IDnum,
    mut referenceCount: IDnum,
    mut wordLength: ::core::ffi::c_int,
    mut double_strand: boolean,
) -> *mut PreGraph {
    let mut newPreGraph: *mut PreGraph = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<PreGraph>() as size_t,
        b"PreGraph\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut PreGraph;
    (*newPreGraph).sequenceCount = sequenceCount;
    (*newPreGraph).wordLength = wordLength;
    (*newPreGraph).preNodeCount = 0 as ::core::ffi::c_int as IDnum;
    (*newPreGraph).double_strand = double_strand;
    (*newPreGraph).referenceCount = referenceCount;
    (*newPreGraph).preNodes = ::core::ptr::null_mut::<PreNode>();
    (*newPreGraph).nodeReferenceMarkerCounts = ::core::ptr::null_mut::<IDnum>();
    (*newPreGraph).nodeReferenceMarkers = ::core::ptr::null_mut::<*mut PreMarker>();
    return newPreGraph;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn emptyPreGraph_pg(
    mut sequenceCount: IDnum,
    mut referenceCount: IDnum,
    mut wordLength: ::core::ffi::c_int,
    mut double_strand: boolean,
) -> *mut PreGraph {
    let mut newPreGraph: *mut PreGraph = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<PreGraph>() as size_t,
        b"PreGraph\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut PreGraph;
    (*newPreGraph).sequenceCount = sequenceCount;
    (*newPreGraph).wordLength = wordLength;
    (*newPreGraph).preNodeCount = 0 as ::core::ffi::c_int as IDnum;
    (*newPreGraph).double_strand = double_strand;
    (*newPreGraph).referenceCount = referenceCount;
    (*newPreGraph).preNodes = ::core::ptr::null_mut::<PreNode>();
    (*newPreGraph).nodeReferenceMarkerCounts = ::core::ptr::null_mut::<IDnum>();
    (*newPreGraph).nodeReferenceMarkers = ::core::ptr::null_mut::<*mut PreMarker>();
    preArcMemory = newAllocArrayArray(
        omp_get_max_threads() as ::core::ffi::c_uint,
        ::core::mem::size_of::<PreArc>() as size_t,
        b"PreArc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    return newPreGraph;
}

unsafe extern "C" fn newDescriptor_pg(
    mut length: Coordinate,
    mut seqReadInfo: *mut SequencesReader,
    mut initialKmer: *mut Kmer,
    mut wordLength: ::core::ffi::c_int,
) -> *mut Descriptor {
    let mut letter: ::core::ffi::c_char = 0;
    let mut nucleotide: Nucleotide = 0;
    let mut totalLength: Coordinate = length + wordLength as Coordinate - 1 as Coordinate;
    let mut arrayLength: size_t = (totalLength / 4 as Coordinate) as size_t;
    let mut res: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut index: Coordinate = 0;
    let mut kmerCopy: Kmer = Kmer::ZERO;
    if totalLength % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    res = callocOrExit3(
        arrayLength,
        ::core::mem::size_of::<Descriptor>() as size_t,
        b"Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Descriptor;
    copyKmers(&raw mut kmerCopy, initialKmer);
    index = (wordLength - 2 as ::core::ffi::c_int) as Coordinate;
    while index >= 0 as Coordinate {
        writeNucleotideInDescriptor_pg(popNucleotide(&raw mut kmerCopy), res, index);
        index -= 1;
    }
    index = (wordLength - 1 as ::core::ffi::c_int) as Coordinate;
    while index < totalLength {
        if (*seqReadInfo).m_bIsBinary != 0 {
            letter = **(*seqReadInfo).m_ppCurrString;
            *(*seqReadInfo).m_ppCurrString =
                (*(*seqReadInfo).m_ppCurrString).offset(1 as ::core::ffi::c_int as isize);
        } else {
            letter = getc((*seqReadInfo).m_pFile) as ::core::ffi::c_char;
            while *(*__ctype_b_loc()).offset(letter as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
            {
                letter = getc((*seqReadInfo).m_pFile) as ::core::ffi::c_char;
            }
        }
        match letter as ::core::ffi::c_int {
            78 | 65 => {
                nucleotide = ADENINE as Nucleotide;
            }
            67 => {
                nucleotide = CYTOSINE as Nucleotide;
            }
            71 => {
                nucleotide = GUANINE as Nucleotide;
            }
            84 => {
                nucleotide = THYMINE as Nucleotide;
            }
            _ => {
                fflush(stdout);
                abort();
            }
        }
        writeNucleotideInDescriptor_pg(nucleotide, res, index);
        pushNucleotide(initialKmer, nucleotide);
        index += 1;
    }
    return res;
}

#[no_mangle]
pub unsafe extern "C" fn allocatePreNodeSpace_pg(
    mut preGraph: *mut PreGraph,
    mut preNodeCount: IDnum,
) {
    (*preGraph).preNodes = callocOrExit3(
        (preNodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<PreNode>() as size_t,
        b"PreNode\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut PreNode;
    (*preGraph).preNodeCount = preNodeCount;
}

#[no_mangle]
pub unsafe extern "C" fn allocatePreMarkerCountSpace_pg(mut preGraph: *mut PreGraph) {
    (*preGraph).nodeReferenceMarkerCounts = callocOrExit3(
        ((*preGraph).preNodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    (*preGraph).nodeReferenceMarkers = callocOrExit3(
        ((*preGraph).preNodeCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<*mut PreMarker>() as size_t,
        b"PreMarker *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut PreMarker;
}

#[no_mangle]
pub unsafe extern "C" fn incrementNodeReferenceMarkerCount_pg(
    mut preGraph: *mut PreGraph,
    mut preNodeID: IDnum,
) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    let ref mut fresh7 = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeID as isize);
    *fresh7 += 1;
}

#[no_mangle]
pub unsafe extern "C" fn allocatePreMarkerSpace_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    if (*preGraph).nodeReferenceMarkers.is_null() {
        return;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*preGraph).preNodeCount {
        if *(*preGraph).nodeReferenceMarkerCounts.offset(index as isize) != 0 {
            let ref mut fresh8 = *(*preGraph).nodeReferenceMarkers.offset(index as isize);
            *fresh8 = callocOrExit3(
                *(*preGraph).nodeReferenceMarkerCounts.offset(index as isize) as size_t,
                ::core::mem::size_of::<PreMarker>() as size_t,
                b"PreMarker\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut PreMarker;
        } else {
            let ref mut fresh9 = *(*preGraph).nodeReferenceMarkers.offset(index as isize);
            *fresh9 = ::core::ptr::null_mut::<PreMarker>();
        }
        *(*preGraph).nodeReferenceMarkerCounts.offset(index as isize) =
            0 as ::core::ffi::c_int as IDnum;
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn addPreMarker_pg(
    mut preGraph: *mut PreGraph,
    mut nodeID: IDnum,
    mut seqID: IDnum,
    mut start: *mut Coordinate,
    mut previous: *mut PreMarker,
) -> *mut PreMarker {
    let mut preMarker: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut positive_nodeID: IDnum = 0;
    if nodeID < 0 as IDnum {
        abort();
    } else {
        positive_nodeID = nodeID;
    }
    let ref mut fresh10 = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(positive_nodeID as isize);
    let fresh11 = *fresh10;
    *fresh10 = *fresh10 + 1;
    preMarker = (*(*preGraph)
        .nodeReferenceMarkers
        .offset(positive_nodeID as isize))
    .offset(fresh11 as isize) as *mut PreMarker;
    (*preMarker).previous = previous;
    if !previous.is_null() {
        (*previous).next = preMarker;
    }
    (*preMarker).next = ::core::ptr::null_mut::<PreMarker>();
    (*preMarker).referenceStart = *start as IDnum;
    (*preMarker).length = (*(*preGraph).preNodes.offset(positive_nodeID as isize)).length;
    (*preMarker).preNodeStart = 0 as ::core::ffi::c_int as IDnum;
    (*preMarker).preNodeID = nodeID;
    (*preMarker).referenceID = seqID;
    *start =
        (*start as ::core::ffi::c_long + (*preMarker).length as ::core::ffi::c_long) as Coordinate;
    return preMarker;
}

#[no_mangle]
pub unsafe extern "C" fn addPreNodeToPreGraph_pg(
    mut preGraph: *mut PreGraph,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut seqReadInfo: *mut SequencesReader,
    mut initialKmer: *mut Kmer,
    mut ID: IDnum,
) {
    let mut newnd: *mut PreNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    (*newnd).preArcLeft = NULL_IDX as PreArcI;
    (*newnd).preArcRight = NULL_IDX as PreArcI;
    (*newnd).length = (finish - start) as IDnum;
    (*newnd).descriptor = newDescriptor_pg(
        (*newnd).length as Coordinate,
        seqReadInfo,
        initialKmer,
        (*preGraph).wordLength,
    );
}

unsafe extern "C" fn exportPreNode_pg(
    mut outfile: *mut FILE,
    mut preNode: *mut PreNode,
    mut ID: IDnum,
    mut wordLength: ::core::ffi::c_int,
) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if preNode.is_null() {
        return;
    }
    velvetFprintf(
        outfile,
        b"NODE\t%ld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        ID as ::core::ffi::c_long,
        (*preNode).length as ::core::ffi::c_longlong,
    );
    if (*preNode).length == 0 as IDnum {
        velvetFprintf(outfile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        return;
    }
    index = 0 as Coordinate;
    while index < ((*preNode).length + wordLength as IDnum - 1 as IDnum) as Coordinate {
        nucleotide = getNucleotideInDescriptor_pg((*preNode).descriptor, index);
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

unsafe extern "C" fn exportPreMarker(mut outfile: *mut FILE, mut preMarker: *mut PreMarker) {
    velvetFprintf(
        outfile,
        b"%li\t%lli\t%lli\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*preMarker).preNodeID as ::core::ffi::c_long,
        (*preMarker).preNodeStart as ::core::ffi::c_longlong,
        (*preMarker).referenceStart as ::core::ffi::c_longlong,
        (*preMarker).length as ::core::ffi::c_longlong,
    );
}

unsafe extern "C" fn exportPreReference_pg(
    mut outfile: *mut FILE,
    mut refIndex: IDnum,
    mut preGraph: *mut PreGraph,
) {
    let mut preMarker: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut nodeID: IDnum = 0;
    let mut index: IDnum = 0;
    velvetFprintf(
        outfile,
        b"SEQ\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        refIndex as ::core::ffi::c_long,
    );
    nodeID = 1 as ::core::ffi::c_int as IDnum;
    while nodeID <= (*preGraph).preNodeCount {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index
            < *(*preGraph)
                .nodeReferenceMarkerCounts
                .offset(nodeID as isize)
        {
            preMarker = (*(*preGraph).nodeReferenceMarkers.offset(nodeID as isize))
                .offset(index as isize) as *mut PreMarker;
            if (*preMarker).referenceID == refIndex && (*preMarker).previous.is_null() {
                while !preMarker.is_null() {
                    exportPreMarker(outfile, preMarker);
                    preMarker = (*preMarker).next;
                }
            }
            index += 1;
        }
        nodeID += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn exportPreGraph_pg(
    mut filename: *mut ::core::ffi::c_char,
    mut preGraph: *mut PreGraph,
) {
    let mut index: IDnum = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut wordLength: ::core::ffi::c_int = getWordLength_pg(preGraph);
    if preGraph.is_null() {
        return;
    }
    outfile = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if outfile.is_null() {
        velvetLog(b"Couldn't open file, sorry\n\0" as *const u8 as *const ::core::ffi::c_char);
        return;
    } else {
        velvetLog(
            b"Writing into pregraph file %s...\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    velvetFprintf(
        outfile,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*preGraph).preNodeCount as ::core::ffi::c_long,
        (*preGraph).sequenceCount as ::core::ffi::c_long,
        (*preGraph).wordLength,
        (*preGraph).double_strand as ::core::ffi::c_short as ::core::ffi::c_int,
    );
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*preGraph).preNodeCount {
        preNode = getPreNodeInPreGraph_pg(preGraph, index);
        exportPreNode_pg(outfile, preNode, index, wordLength);
        index += 1;
    }
    index = 1 as ::core::ffi::c_int as IDnum;
    while index <= (*preGraph).referenceCount {
        exportPreReference_pg(outfile, index, preGraph);
        index += 1;
    }
    fclose(outfile);
}

#[no_mangle]
pub unsafe extern "C" fn getWordLength_pg(mut preGraph: *mut PreGraph) -> ::core::ffi::c_int {
    return (*preGraph).wordLength;
}

#[no_mangle]
pub unsafe extern "C" fn hasSinglePreArc_pg(
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) -> boolean {
    let mut ID: IDnum = preNodeID;
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut preArc: PreArcI = 0;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    preNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    if preNodeID > 0 as IDnum {
        preArc = (*preNode).preArcRight;
    } else {
        preArc = (*preNode).preArcLeft;
    }
    return (preArc != NULL_IDX as PreArcI
        && getNextPreArc_pg(preArc, preNodeID) == NULL_IDX as PreArcI)
        as ::core::ffi::c_int as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn simplePreArcCount_pg(
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) -> ::core::ffi::c_char {
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut preArc: PreArcI = 0;
    let mut count: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    let mut ID: IDnum = preNodeID;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    preNode = (*preGraph).preNodes.offset(ID as isize) as *mut PreNode;
    if preNodeID > 0 as IDnum {
        preArc = (*preNode).preArcRight;
    } else {
        preArc = (*preNode).preArcLeft;
    }
    while preArc != NULL_IDX as PreArcI {
        count += 1;
        preArc = getNextPreArc_pg(preArc, preNodeID);
    }
    return count;
}

#[no_mangle]
pub unsafe extern "C" fn isLoop_pg(mut preArc: PreArcI) -> boolean {
    let mut preArcVal: *mut PreArc = PREARC_FI2P(preArc as ArrayIdx);
    return ((*preArcVal).preNodeIDLeft == (*preArcVal).preNodeIDRight
        || (*preArcVal).preNodeIDLeft == -(*preArcVal).preNodeIDRight)
        as ::core::ffi::c_int as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn setPreNodeDescriptor_pg(
    mut descr: *mut Descriptor,
    mut length: Coordinate,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
) {
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    preNode = getPreNodeInPreGraph_pg(preGraph, preNodeID);
    free((*preNode).descriptor as *mut ::core::ffi::c_void);
    (*preNode).descriptor = descr;
    (*preNode).length = length as IDnum;
}

unsafe extern "C" fn appendPositiveDescriptor_pg(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut ::core::ffi::c_int,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
    mut initial: boolean,
) {
    let mut preNode: *mut PreNode = getPreNodeInPreGraph_pg(preGraph, preNodeID);
    let mut readPtr: *mut Descriptor = (*preNode).descriptor;
    let mut readCopy: Descriptor = 0;
    let mut wordLength: ::core::ffi::c_int = getWordLength_pg(preGraph);
    let mut length: Coordinate = (*preNode).length as Coordinate;
    let mut index: Coordinate = 0;
    let mut readOffset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if initial != 0 {
        index = 0 as Coordinate;
        readPtr = (*preNode).descriptor;
        readCopy = *readPtr;
        readOffset = 0 as ::core::ffi::c_int;
    } else {
        index = (wordLength - 1 as ::core::ffi::c_int) as Coordinate;
        readPtr = (*preNode)
            .descriptor
            .offset(((wordLength - 1 as ::core::ffi::c_int) / 4 as ::core::ffi::c_int) as isize)
            as *mut Descriptor;
        readCopy = *readPtr;
        readOffset = (wordLength - 1 as ::core::ffi::c_int) % 4 as ::core::ffi::c_int;
        readCopy =
            (readCopy as ::core::ffi::c_int >> readOffset * 2 as ::core::ffi::c_int) as Descriptor;
    }
    while index < length + wordLength as Coordinate - 1 as Coordinate {
        **writePtr = (**writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if readOffset == 0 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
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
            readOffset = 0 as ::core::ffi::c_int;
        }
        index += 1;
    }
}

unsafe extern "C" fn appendNegativeDescriptor_pg(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut ::core::ffi::c_int,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
    mut initial: boolean,
) {
    let mut preNode: *mut PreNode = getPreNodeInPreGraph_pg(preGraph, preNodeID);
    let mut readPtr: *mut Descriptor = (*preNode).descriptor;
    let mut readCopy: Descriptor = 0;
    let mut wordLength: ::core::ffi::c_int = getWordLength_pg(preGraph);
    let mut length: Coordinate = (*preNode).length as Coordinate;
    let mut index: Coordinate = 0;
    let mut readOffset: ::core::ffi::c_int = 0;
    if initial != 0 {
        length = (length as ::core::ffi::c_long
            + (wordLength - 1 as ::core::ffi::c_int) as ::core::ffi::c_long)
            as Coordinate;
    }
    readPtr = (*preNode)
        .descriptor
        .offset(((length - 1 as Coordinate) / 4 as Coordinate) as isize)
        as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = ((length - 1 as Coordinate) % 4 as Coordinate) as ::core::ffi::c_int;
    readCopy = ((readCopy as ::core::ffi::c_int)
        << (3 as ::core::ffi::c_int - readOffset) * 2 as ::core::ffi::c_int)
        as Descriptor;
    index = 0 as Coordinate;
    while index < length {
        **writePtr = (**writePtr as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as Descriptor;
        if readOffset == 3 as ::core::ffi::c_int {
            readCopy = *readPtr;
        }
        **writePtr = (**writePtr as ::core::ffi::c_int
            + (if cfg!(feature = "color") {
                readCopy & 192
            } else {
                192 - (readCopy & 192)
            }) as ::core::ffi::c_int) as Descriptor;
        readCopy = ((readCopy as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as Descriptor;
        *writeOffset += 1;
        if *writeOffset == 4 as ::core::ffi::c_int {
            *writePtr = (*writePtr).offset(1);
            *writeOffset = 0 as ::core::ffi::c_int;
        }
        readOffset -= 1;
        if readOffset == -(1 as ::core::ffi::c_int) {
            readPtr = readPtr.offset(-1);
            readOffset = 3 as ::core::ffi::c_int;
        }
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn appendDescriptors_pg(
    mut start: *mut *mut Descriptor,
    mut writeOffset: *mut ::core::ffi::c_int,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
    mut initial: boolean,
) {
    if preNodeID > 0 as IDnum {
        appendPositiveDescriptor_pg(start, writeOffset, preNodeID, preGraph, initial);
    } else {
        appendNegativeDescriptor_pg(start, writeOffset, -preNodeID, preGraph, initial);
    };
}

#[no_mangle]
pub unsafe extern "C" fn referenceMarkersAreActivated_pg(mut preGraph: *mut PreGraph) -> boolean {
    return ((*preGraph).nodeReferenceMarkers != NULL_0 as *mut *mut PreMarker) as ::core::ffi::c_int
        as boolean;
}

unsafe extern "C" fn copyPreMarker(
    mut dest: *mut PreMarker,
    mut source: *mut PreMarker,
    mut preNodeAID: IDnum,
    mut preGraph: *mut PreGraph,
) {
    (*dest).previous = (*source).previous;
    (*dest).next = (*source).next;
    (*dest).preNodeStart = (*source).preNodeStart;
    (*dest).length = (*source).length;
    (*dest).referenceID = (*source).referenceID;
    (*dest).referenceStart = (*source).referenceStart;
    if (*source).preNodeID > 0 as IDnum {
        (*dest).preNodeID = preNodeAID;
    } else {
        (*dest).preNodeID = -preNodeAID;
    }
    if !(*source).previous.is_null() {
        (*(*source).previous).next = dest;
    }
    if !(*source).next.is_null() {
        (*(*source).next).previous = dest;
    }
    (*source).referenceID = 0 as ::core::ffi::c_int as IDnum;
    (*source).preNodeID = 0 as ::core::ffi::c_int as IDnum;
    (*source).previous = ::core::ptr::null_mut::<PreMarker>();
    (*source).next = ::core::ptr::null_mut::<PreMarker>();
}

unsafe extern "C" fn reallocOrExitReferenceMarkers(
    mut preGraph: *mut PreGraph,
    mut preNodeID: IDnum,
    mut length: IDnum,
) -> *mut PreMarker {
    let mut array: *mut PreMarker = callocOrExit3(
        length as size_t,
        ::core::mem::size_of::<PreMarker>() as size_t,
        b"PreMarker\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut PreMarker;
    let mut writer: *mut PreMarker = array;
    let mut reader: *mut PreMarker = *(*preGraph).nodeReferenceMarkers.offset(preNodeID as isize);
    let mut index: IDnum = 0;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index
        < *(*preGraph)
            .nodeReferenceMarkerCounts
            .offset(preNodeID as isize)
    {
        copyPreMarker(writer, reader, preNodeID, preGraph);
        writer = writer.offset(1);
        reader = reader.offset(1);
        index += 1;
    }
    free(*(*preGraph).nodeReferenceMarkers.offset(preNodeID as isize) as *mut ::core::ffi::c_void);
    return array;
}

unsafe extern "C" fn concatenateReferenceMarkers_H2T_pg(
    mut preNodeAID: IDnum,
    mut preNodeBID: IDnum,
    mut preGraph: *mut PreGraph,
    mut totalOffset: Coordinate,
) {
    let mut index: IDnum = 0;
    let mut countA: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize);
    let mut countB: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeBID as isize);
    let mut lengthA: Coordinate =
        (*(*preGraph).preNodes.offset(preNodeAID as isize)).length as Coordinate + totalOffset;
    let mut markerA: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut next: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut markerB: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut counter: IDnum = 0 as IDnum;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countA {
        markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerA).preNodeID > 0 as IDnum {
            next = (*markerA).next;
        } else {
            next = (*markerA).previous;
        }
        if !next.is_null() {
            if !((*markerA).preNodeID == preNodeAID && (*next).preNodeID != preNodeBID) {
                if !((*markerA).preNodeID == -preNodeAID && (*next).preNodeID != -preNodeBID) {
                    (*next).referenceID = 0 as ::core::ffi::c_int as IDnum;
                    (*next).preNodeID = 0 as ::core::ffi::c_int as IDnum;
                    (*markerA).length =
                        ((*markerA).length as IDnum + (*next).length as IDnum) as IDnum;
                    if (*markerA).preNodeID > 0 as IDnum {
                        (*markerA).next = (*next).next;
                        if !(*next).next.is_null() {
                            (*(*next).next).previous = markerA;
                        }
                    } else {
                        (*markerA).previous = (*next).previous;
                        if !(*next).previous.is_null() {
                            (*(*next).previous).next = markerA;
                        }
                        (*markerA).referenceStart = (*next).referenceStart;
                    }
                    (*next).next = ::core::ptr::null_mut::<PreMarker>();
                    (*next).previous = ::core::ptr::null_mut::<PreMarker>();
                }
            }
        }
        index += 1;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        if (*(*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize)).offset(index as isize))
            .referenceID
            != 0
        {
            counter += 1;
        }
        index += 1;
    }
    if counter == 0 as IDnum {
        return;
    }
    if countA != 0 {
        let ref mut fresh21 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh21 = reallocOrExitReferenceMarkers(preGraph, preNodeAID, countA + counter);
    } else {
        let ref mut fresh22 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh22 = callocOrExit3(
            counter as size_t,
            ::core::mem::size_of::<PreMarker>() as size_t,
            b"PreMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut PreMarker;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        markerB = (*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerB).referenceID != 0 {
            let fresh23 = countA;
            countA = countA + 1;
            markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
                .offset(fresh23 as isize) as *mut PreMarker;
            copyPreMarker(markerA, markerB, preNodeAID, preGraph);
            (*markerA).preNodeStart = ((*markerA).preNodeStart as ::core::ffi::c_long
                + lengthA as ::core::ffi::c_long) as IDnum;
        }
        index += 1;
    }
    *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize) = countA;
}

unsafe extern "C" fn concatenateReferenceMarkers_H2H_pg(
    mut preNodeAID: IDnum,
    mut preNodeBID: IDnum,
    mut preGraph: *mut PreGraph,
    mut totalOffset: Coordinate,
) {
    let mut index: IDnum = 0;
    let mut countA: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize);
    let mut countB: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeBID as isize);
    let mut lengthA: Coordinate =
        (*(*preGraph).preNodes.offset(preNodeAID as isize)).length as Coordinate + totalOffset;
    let mut lengthB: Coordinate =
        (*(*preGraph).preNodes.offset(preNodeBID as isize)).length as Coordinate;
    let mut markerA: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut next: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut markerB: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut counter: IDnum = 0 as IDnum;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countA {
        markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerA).preNodeID > 0 as IDnum {
            next = (*markerA).next;
        } else {
            next = (*markerA).previous;
        }
        if !(next.is_null()
            || (*markerA).preNodeID == preNodeAID && (*next).preNodeID != -preNodeBID
            || (*markerA).preNodeID == -preNodeAID && (*next).preNodeID != preNodeBID)
        {
            (*next).referenceID = 0 as ::core::ffi::c_int as IDnum;
            (*next).preNodeID = 0 as ::core::ffi::c_int as IDnum;
            (*markerA).length = ((*markerA).length as IDnum + (*next).length as IDnum) as IDnum;
            if (*markerA).preNodeID > 0 as IDnum {
                (*markerA).next = (*next).next;
                if !(*next).next.is_null() {
                    (*(*next).next).previous = markerA;
                }
            } else {
                (*markerA).previous = (*next).previous;
                if !(*next).previous.is_null() {
                    (*(*next).previous).next = markerA;
                }
                (*markerA).referenceStart = (*next).referenceStart;
            }
            (*next).next = ::core::ptr::null_mut::<PreMarker>();
            (*next).previous = ::core::ptr::null_mut::<PreMarker>();
        }
        index += 1;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        if (*(*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize)).offset(index as isize))
            .referenceID
            != 0
        {
            counter += 1;
        }
        index += 1;
    }
    if counter == 0 as IDnum {
        return;
    }
    if countA != 0 {
        let ref mut fresh18 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh18 = reallocOrExitReferenceMarkers(preGraph, preNodeAID, countA + counter);
    } else {
        let ref mut fresh19 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh19 = callocOrExit3(
            counter as size_t,
            ::core::mem::size_of::<PreMarker>() as size_t,
            b"PreMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut PreMarker;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        markerB = (*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerB).referenceID != 0 {
            let fresh20 = countA;
            countA = countA + 1;
            markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
                .offset(fresh20 as isize) as *mut PreMarker;
            copyPreMarker(markerA, markerB, preNodeAID, preGraph);
            (*markerA).preNodeID = ((*markerA).preNodeID as IDnum * -(1 as IDnum)) as IDnum;
            (*markerA).preNodeStart = (lengthA + lengthB
                - (*markerA).preNodeStart as Coordinate
                - (*markerA).length as Coordinate) as IDnum;
        }
        index += 1;
    }
    *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize) = countA;
}

unsafe extern "C" fn concatenateReferenceMarkers_T2T_pg(
    mut preNodeAID: IDnum,
    mut preNodeBID: IDnum,
    mut preGraph: *mut PreGraph,
    mut totalOffset: Coordinate,
) {
    let mut index: IDnum = 0;
    let mut countA: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize);
    let mut countB: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeBID as isize);
    let mut lengthB: Coordinate =
        (*(*preGraph).preNodes.offset(preNodeBID as isize)).length as Coordinate;
    let mut markerA: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut next: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut markerB: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut counter: IDnum = 0 as IDnum;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countA {
        markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerA).preNodeID < 0 as IDnum {
            next = (*markerA).next;
        } else {
            next = (*markerA).previous;
        }
        if next.is_null()
            || (*markerA).preNodeID == preNodeAID && (*next).preNodeID != -preNodeBID
            || (*markerA).preNodeID == -preNodeAID && (*next).preNodeID != preNodeBID
        {
            (*markerA).preNodeStart = ((*markerA).preNodeStart as ::core::ffi::c_long
                + lengthB as ::core::ffi::c_long) as IDnum;
        } else {
            (*next).referenceID = 0 as ::core::ffi::c_int as IDnum;
            (*next).preNodeID = 0 as ::core::ffi::c_int as IDnum;
            (*markerA).length = ((*markerA).length as IDnum + (*next).length as IDnum) as IDnum;
            (*markerA).preNodeStart = (lengthB
                - (*next).preNodeStart as Coordinate
                - (*next).length as Coordinate) as IDnum;
            if (*markerA).preNodeID < 0 as IDnum {
                (*markerA).next = (*next).next;
                if !(*next).next.is_null() {
                    (*(*next).next).previous = markerA;
                }
            } else {
                (*markerA).previous = (*next).previous;
                if !(*next).previous.is_null() {
                    (*(*next).previous).next = markerA;
                }
                (*markerA).referenceStart = (*next).referenceStart;
            }
            (*next).next = ::core::ptr::null_mut::<PreMarker>();
            (*next).previous = ::core::ptr::null_mut::<PreMarker>();
        }
        index += 1;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        if (*(*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize)).offset(index as isize))
            .referenceID
            != 0
        {
            counter += 1;
        }
        index += 1;
    }
    if counter == 0 as IDnum {
        return;
    }
    if countA != 0 {
        let ref mut fresh15 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh15 = reallocOrExitReferenceMarkers(preGraph, preNodeAID, countA + counter);
    } else {
        let ref mut fresh16 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh16 = callocOrExit3(
            counter as size_t,
            ::core::mem::size_of::<PreMarker>() as size_t,
            b"PreMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut PreMarker;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        markerB = (*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerB).referenceID != 0 {
            let fresh17 = countA;
            countA = countA + 1;
            markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
                .offset(fresh17 as isize) as *mut PreMarker;
            copyPreMarker(markerA, markerB, preNodeAID, preGraph);
            (*markerA).preNodeID = ((*markerA).preNodeID as IDnum * -(1 as IDnum)) as IDnum;
            (*markerA).preNodeStart = (lengthB
                - (*markerA).preNodeStart as Coordinate
                - (*markerA).length as Coordinate) as IDnum;
        }
        index += 1;
    }
    *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize) = countA;
}

unsafe extern "C" fn concatenateReferenceMarkers_T2H_pg(
    mut preNodeAID: IDnum,
    mut preNodeBID: IDnum,
    mut preGraph: *mut PreGraph,
    mut totalOffset: Coordinate,
) {
    let mut index: IDnum = 0;
    let mut countA: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize);
    let mut countB: IDnum = *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeBID as isize);
    let mut markerA: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut next: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut markerB: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut lengthB: Coordinate =
        (*(*preGraph).preNodes.offset(preNodeBID as isize)).length as Coordinate;
    let mut counter: IDnum = 0 as IDnum;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countA {
        markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerA).preNodeID < 0 as IDnum {
            next = (*markerA).next;
        } else {
            next = (*markerA).previous;
        }
        if next.is_null()
            || (*markerA).preNodeID == preNodeAID && (*next).preNodeID != preNodeBID
            || (*markerA).preNodeID == -preNodeAID && (*next).preNodeID != -preNodeBID
        {
            (*markerA).preNodeStart = ((*markerA).preNodeStart as ::core::ffi::c_long
                + lengthB as ::core::ffi::c_long) as IDnum;
        } else {
            (*next).referenceID = 0 as ::core::ffi::c_int as IDnum;
            (*next).preNodeID = 0 as ::core::ffi::c_int as IDnum;
            (*markerA).length = ((*markerA).length as IDnum + (*next).length as IDnum) as IDnum;
            (*markerA).preNodeStart = (*next).preNodeStart;
            if (*markerA).preNodeID < 0 as IDnum {
                (*markerA).next = (*next).next;
                if !(*next).next.is_null() {
                    (*(*next).next).previous = markerA;
                }
            } else {
                (*markerA).previous = (*next).previous;
                if !(*next).previous.is_null() {
                    (*(*next).previous).next = markerA;
                }
                (*markerA).referenceStart = (*next).referenceStart;
            }
            (*next).next = ::core::ptr::null_mut::<PreMarker>();
            (*next).previous = ::core::ptr::null_mut::<PreMarker>();
        }
        index += 1;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        if (*(*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize)).offset(index as isize))
            .referenceID
            != 0
        {
            counter += 1;
        }
        index += 1;
    }
    if counter == 0 as IDnum {
        return;
    }
    if countA != 0 {
        let ref mut fresh12 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh12 = reallocOrExitReferenceMarkers(preGraph, preNodeAID, countA + counter);
    } else {
        let ref mut fresh13 = *(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize);
        *fresh13 = callocOrExit3(
            counter as size_t,
            ::core::mem::size_of::<PreMarker>() as size_t,
            b"PreMarker\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut PreMarker;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < countB {
        markerB = (*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerB).referenceID != 0 {
            let fresh14 = countA;
            countA = countA + 1;
            markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
                .offset(fresh14 as isize) as *mut PreMarker;
            copyPreMarker(markerA, markerB, preNodeAID, preGraph);
        }
        index += 1;
    }
    *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize) = countA;
}

#[no_mangle]
pub unsafe extern "C" fn concatenateReferenceMarkers_pg(
    mut preNodeAID: IDnum,
    mut preNodeBID: IDnum,
    mut preGraph: *mut PreGraph,
    mut totalOffset: Coordinate,
) {
    if referenceMarkersAreActivated_pg(preGraph) == 0 {
        return;
    }
    if preNodeAID > 0 as IDnum && preNodeBID > 0 as IDnum {
        concatenateReferenceMarkers_H2T_pg(preNodeAID, preNodeBID, preGraph, totalOffset);
    } else if preNodeAID > 0 as IDnum {
        concatenateReferenceMarkers_H2H_pg(preNodeAID, -preNodeBID, preGraph, totalOffset);
    } else if preNodeBID > 0 as IDnum {
        concatenateReferenceMarkers_T2T_pg(-preNodeAID, preNodeBID, preGraph, totalOffset);
    } else {
        concatenateReferenceMarkers_T2H_pg(-preNodeAID, -preNodeBID, preGraph, totalOffset);
    };
}

#[no_mangle]
pub unsafe extern "C" fn hasPreMarkers(mut nodeID: IDnum, mut preGraph: *mut PreGraph) -> boolean {
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    return (*(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(nodeID as isize)
        > 0 as IDnum) as ::core::ffi::c_int as boolean;
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::allocArray_h::AllocArray_st;

pub use crate::src::allocArray::AllocArrayFreeElement_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
