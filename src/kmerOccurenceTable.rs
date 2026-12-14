// Rust translation of Velvet src/kmerOccurenceTable.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2010 Daniel Zerbino (zerbino@ebi.ac.uk)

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
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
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
    fn copyKmers(k1: *mut Kmer, k2: *mut Kmer);
    fn compareKmers(k1: *mut Kmer, k2: *mut Kmer) -> ::core::ffi::c_int;
    fn getKmerKey(kmer: *mut Kmer) -> KmerKey;
    fn resetKeyFilter(keyLength: ::core::ffi::c_int);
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

pub type __uint16_t = u16;

pub type __int32_t = i32;

pub type __uint32_t = u32;

pub type __int64_t = i64;

pub type __uint64_t = u64;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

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

pub type uint64_t = __uint64_t;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::kmer_h::{kmer_st, Kmer};

pub use crate::src::globals::KmerKey;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct kmerOccurence_st {
    pub position: IDnum,
    pub nodeID: IDnum,
    pub offset: IDnum,
    pub kmer: Kmer,
}

pub type KmerOccurence = kmerOccurence_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmerOccurenceTable_st {
    pub kmerTable: *mut KmerOccurence,
    pub kmerOccurencePtr: *mut KmerOccurence,
    pub accelerationTable: *mut IDnum,
    pub kmerTableSize: IDnum,
    pub kmerOccurenceIndex: IDnum,
    pub accelerationShift: ::core::ffi::c_short,
    pub accelerationBits: ::core::ffi::c_short,
}

pub type KmerOccurenceTable = kmerOccurenceTable_st;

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

#[no_mangle]
pub unsafe extern "C" fn compareKmerOccurences(
    mut A: *const ::core::ffi::c_void,
    mut B: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: *mut KmerOccurence = A as *mut KmerOccurence;
    let mut b: *mut KmerOccurence = B as *mut KmerOccurence;
    return compareKmers(&raw mut (*a).kmer, &raw mut (*b).kmer);
}

#[inline]
unsafe extern "C" fn keyInAccelerationTable(
    mut kmer: *mut Kmer,
    mut table: *mut KmerOccurenceTable,
) -> KmerKey {
    return getKmerKey(kmer);
}

#[no_mangle]
pub unsafe extern "C" fn findKmerInKmerOccurenceTable(
    mut kmer: *mut Kmer,
    mut table: *mut KmerOccurenceTable,
) -> *mut KmerOccurence {
    let mut array: *mut KmerOccurence = (*table).kmerTable;
    let mut key: KmerKey = keyInAccelerationTable(kmer, table);
    let mut leftIndex: Coordinate = 0;
    let mut rightIndex: Coordinate = 0;
    let mut middleIndex: Coordinate = 0;
    let mut diff: ::core::ffi::c_int = 0;
    if !(*table).accelerationTable.is_null() {
        leftIndex = *(*table).accelerationTable.offset(key as isize) as Coordinate;
        rightIndex = *(*table)
            .accelerationTable
            .offset(key.wrapping_add(1 as KmerKey) as isize) as Coordinate;
    } else {
        leftIndex = 0 as Coordinate;
        rightIndex = (*table).kmerTableSize as Coordinate;
    }
    loop {
        middleIndex = (rightIndex + leftIndex) / 2 as Coordinate;
        if leftIndex >= rightIndex {
            return ::core::ptr::null_mut::<KmerOccurence>();
        }
        diff = compareKmers(&raw mut (*array.offset(middleIndex as isize)).kmer, kmer);
        if diff == 0 as ::core::ffi::c_int {
            middleIndex = (middleIndex as ::core::ffi::c_long
                - (*array.offset(middleIndex as isize)).offset as ::core::ffi::c_long)
                as Coordinate;
            return array.offset(middleIndex as isize) as *mut KmerOccurence;
        } else if leftIndex == middleIndex {
            return ::core::ptr::null_mut::<KmerOccurence>();
        } else if diff > 0 as ::core::ffi::c_int {
            rightIndex = middleIndex;
        } else {
            leftIndex = middleIndex;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn newKmerOccurenceTable(
    mut accelerationBits: ::core::ffi::c_short,
    mut wordLength: ::core::ffi::c_int,
) -> *mut KmerOccurenceTable {
    let mut kmerTable: *mut KmerOccurenceTable = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<KmerOccurenceTable>() as size_t,
        b"KmerOccurenceTable\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut KmerOccurenceTable;
    if accelerationBits as ::core::ffi::c_int > 2 as ::core::ffi::c_int * wordLength {
        accelerationBits = (2 as ::core::ffi::c_int * wordLength) as ::core::ffi::c_short;
    }
    if accelerationBits as ::core::ffi::c_int > 32 as ::core::ffi::c_int {
        accelerationBits = 32 as ::core::ffi::c_short;
    }
    if accelerationBits as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
        resetKeyFilter(accelerationBits as ::core::ffi::c_int);
        (*kmerTable).accelerationBits = accelerationBits;
        (*kmerTable).accelerationTable = callocOrExit3(
            ((1 as ::core::ffi::c_int as size_t) << accelerationBits as ::core::ffi::c_int)
                .wrapping_add(1 as size_t),
            ::core::mem::size_of::<IDnum>() as size_t,
            b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut IDnum;
        (*kmerTable).accelerationShift =
            (2 as ::core::ffi::c_int as ::core::ffi::c_short as ::core::ffi::c_int * wordLength
                - accelerationBits as ::core::ffi::c_int) as ::core::ffi::c_short;
    } else {
        (*kmerTable).accelerationBits = 0 as ::core::ffi::c_short;
        (*kmerTable).accelerationTable = ::core::ptr::null_mut::<IDnum>();
        (*kmerTable).accelerationShift = 0 as ::core::ffi::c_short;
    }
    return kmerTable;
}

#[no_mangle]
pub unsafe extern "C" fn allocateKmerOccurences(
    mut kmerCount: IDnum,
    mut table: *mut KmerOccurenceTable,
) {
    let mut kmerOccurences: *mut KmerOccurence = callocOrExit3(
        (kmerCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<KmerOccurence>() as size_t,
        b"KmerOccurence\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut KmerOccurence;
    (*kmerOccurences.offset(kmerCount as isize)).position = -(1 as ::core::ffi::c_int) as IDnum;
    (*kmerOccurences.offset(kmerCount as isize)).nodeID = 0 as ::core::ffi::c_int as IDnum;
    (*table).kmerTable = kmerOccurences;
    (*table).kmerTableSize = kmerCount;
    (*table).kmerOccurencePtr = kmerOccurences;
    (*table).kmerOccurenceIndex = 0 as ::core::ffi::c_int as IDnum;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn recordKmerOccurence(
    mut kmer: *mut Kmer,
    mut nodeID: IDnum,
    mut position: Coordinate,
    mut table: *mut KmerOccurenceTable,
) {
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let fresh6 = (*table).kmerOccurencePtr;
    (*table).kmerOccurencePtr = (*table).kmerOccurencePtr.offset(1);
    kmerOccurence = fresh6;
    (*table).kmerOccurenceIndex += 1;
    copyKmers(&raw mut (*kmerOccurence).kmer, kmer);
    (*kmerOccurence).nodeID = nodeID;
    (*kmerOccurence).position = position as IDnum;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn recordKmerOccurence(
    mut kmer: *mut Kmer,
    mut nodeID: IDnum,
    mut position: Coordinate,
    mut table: *mut KmerOccurenceTable,
) {
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    crate::omp::critical(|| {
        let fresh6 = (*table).kmerOccurencePtr;
        (*table).kmerOccurencePtr = (*table).kmerOccurencePtr.offset(1);
        kmerOccurence = fresh6;
        (*table).kmerOccurenceIndex += 1;
    });
    copyKmers(&raw mut (*kmerOccurence).kmer, kmer);
    (*kmerOccurence).nodeID = nodeID;
    (*kmerOccurence).position = position as IDnum;
}

#[no_mangle]
pub unsafe extern "C" fn sortKmerOccurenceTable(mut table: *mut KmerOccurenceTable) {
    let mut lastHeader: KmerKey = 0 as KmerKey;
    let mut header: KmerKey = 0;
    let mut accelPtr: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut kmerOccurenceIndex: IDnum = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut previous: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    velvetLog(b"Sorting kmer occurence table ... \n\0" as *const u8 as *const ::core::ffi::c_char);
    qsort(
        (*table).kmerTable as *mut ::core::ffi::c_void,
        (*table).kmerTableSize as size_t,
        ::core::mem::size_of::<KmerOccurence>() as size_t,
        Some(
            compareKmerOccurences
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    velvetLog(b"Sorting done.\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetLog(b"Computing acceleration table... \n\0" as *const u8 as *const ::core::ffi::c_char);
    if !(*table).accelerationTable.is_null() {
        accelPtr = (*table).accelerationTable;
        *accelPtr = 0 as ::core::ffi::c_int as IDnum;
        kmerOccurenceIndex = 0 as ::core::ffi::c_int as IDnum;
        while kmerOccurenceIndex < (*table).kmerTableSize {
            header = keyInAccelerationTable(
                &raw mut (*(*table).kmerTable.offset(kmerOccurenceIndex as isize)).kmer,
                table,
            );
            while lastHeader < header {
                lastHeader = lastHeader.wrapping_add(1);
                accelPtr = accelPtr.offset(1);
                *accelPtr = kmerOccurenceIndex;
            }
            kmerOccurenceIndex += 1;
        }
        while lastHeader
            < (1 as ::core::ffi::c_int as KmerKey)
                << (*table).accelerationBits as ::core::ffi::c_int
        {
            lastHeader = lastHeader.wrapping_add(1);
            accelPtr = accelPtr.offset(1);
            *accelPtr = (*table).kmerTableSize;
        }
    }
    velvetLog(b"Computing offsets... \n\0" as *const u8 as *const ::core::ffi::c_char);
    kmerOccurence = (*table).kmerTable;
    previous = ::core::ptr::null_mut::<KmerOccurence>();
    kmerOccurenceIndex = 1 as ::core::ffi::c_int as IDnum;
    while kmerOccurenceIndex < (*table).kmerTableSize {
        if !previous.is_null()
            && compareKmerOccurences(
                kmerOccurence as *const ::core::ffi::c_void,
                previous as *const ::core::ffi::c_void,
            ) == 0 as ::core::ffi::c_int
        {
            (*kmerOccurence).offset = (*previous).offset + 1 as IDnum;
        }
        previous = kmerOccurence;
        kmerOccurence = kmerOccurence.offset(1);
        kmerOccurenceIndex += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn getNextKmerOccurence(
    mut current: *mut KmerOccurence,
) -> *mut KmerOccurence {
    let mut next: *mut KmerOccurence = current.offset(1 as ::core::ffi::c_int as isize);
    if (*next).nodeID == 0 as IDnum || (*next).offset == 0 as IDnum {
        return ::core::ptr::null_mut::<KmerOccurence>();
    } else {
        return next;
    };
}

#[no_mangle]
pub unsafe extern "C" fn destroyKmerOccurenceTable(mut kmerTable: *mut KmerOccurenceTable) {
    if kmerTable.is_null() {
        return;
    }
    free((*kmerTable).kmerTable as *mut ::core::ffi::c_void);
    free((*kmerTable).accelerationTable as *mut ::core::ffi::c_void);
    free(kmerTable as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn getKmerOccurenceNodeID(mut occurence: *mut KmerOccurence) -> IDnum {
    return (*occurence).nodeID;
}

#[no_mangle]
pub unsafe extern "C" fn getKmerOccurencePosition(mut occurence: *mut KmerOccurence) -> Coordinate {
    return (*occurence).position as Coordinate;
}

pub use crate::c_abi::_IO_FILE;
