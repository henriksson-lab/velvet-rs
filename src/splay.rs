// Rust translation of Velvet src/splay.c. See LICENSE.txt and CREDITS.txt.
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
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn copyKmers(k1: *mut Kmer, k2: *mut Kmer);
    fn compareKmers(k1: *mut Kmer, k2: *mut Kmer) -> ::core::ffi::c_int;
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
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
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
    fn copyKmers(k1: *mut Kmer, k2: *mut Kmer);
    fn compareKmers(k1: *mut Kmer, k2: *mut Kmer) -> ::core::ffi::c_int;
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

pub type uint64_t = __uint64_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::kmer_h::{kmer_st, Kmer};

pub type RecycleBin = recycleBin_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct splayNode_st {
    pub kmer: Kmer,
    pub position: Coordinate,
    pub left: *mut splayNode_st,
    pub right: *mut splayNode_st,
    pub seqID: IDnum,
}

pub type SplayNode = splayNode_st;

pub type SplayTree = splayNode_st;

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

pub const CHUNKSIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;

static mut treeMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn initSplayTreeMemory() {
    let mut n: ::core::ffi::c_int = 0;
    n = omp_get_max_threads();
    crate::omp::critical(|| {
        if treeMemory.is_null() {
            treeMemory = newRecycleBinArray(
                n as ::core::ffi::c_uint,
                ::core::mem::size_of::<SplayNode>() as size_t,
                CHUNKSIZE,
            );
        }
    });
}

#[cfg(not(feature = "openmp"))]
unsafe extern "C" fn allocateSplayNode() -> *mut SplayNode {
    if treeMemory.is_null() {
        treeMemory = newRecycleBin(::core::mem::size_of::<SplayNode>() as size_t, CHUNKSIZE);
    }
    return allocatePointer(treeMemory) as *mut SplayNode;
}

#[cfg(feature = "openmp")]
unsafe extern "C" fn allocateSplayNode() -> *mut SplayNode {
    return allocatePointer(getRecycleBinInArray(treeMemory, omp_get_thread_num()))
        as *mut SplayNode;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn destroyAllSplayTrees() {
    destroyRecycleBin(treeMemory);
    treeMemory = ::core::ptr::null_mut::<RecycleBin>();
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn destroyAllSplayTrees() {
    destroyRecycleBinArray(treeMemory);
    treeMemory = ::core::ptr::null_mut::<RecycleBin>();
}

unsafe extern "C" fn SingleRotateWithLeft(mut K2: *mut SplayNode) -> *mut SplayNode {
    let mut K1: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    K1 = (*K2).left as *mut SplayNode;
    (*K2).left = (*K1).right;
    (*K1).right = K2 as *mut splayNode_st;
    return K1;
}

unsafe extern "C" fn SingleRotateWithRight(mut K1: *mut SplayNode) -> *mut SplayNode {
    let mut K2: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    K2 = (*K1).right as *mut SplayNode;
    (*K1).right = (*K2).left;
    (*K2).left = K1 as *mut splayNode_st;
    return K2;
}

unsafe extern "C" fn Splay(mut kmer: *mut Kmer, mut T: *mut SplayTree) -> *mut SplayTree {
    let mut Header: SplayNode = SplayNode {
        kmer: Kmer::ZERO,
        position: 0,
        left: ::core::ptr::null_mut::<splayNode_st>(),
        right: ::core::ptr::null_mut::<splayNode_st>(),
        seqID: 0,
    };
    let mut LeftTreeMax: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    let mut RightTreeMin: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    if T.is_null() {
        return ::core::ptr::null_mut::<SplayTree>();
    }
    Header.right = ::core::ptr::null_mut::<splayNode_st>();
    Header.left = Header.right;
    RightTreeMin = &raw mut Header;
    LeftTreeMax = RightTreeMin;
    while compareKmers(kmer, &raw mut (*T).kmer) != 0 {
        if compareKmers(kmer, &raw mut (*T).kmer) < 0 as ::core::ffi::c_int {
            if (*T).left.is_null() {
                break;
            }
            if compareKmers(kmer, &raw mut (*(*T).left).kmer) < 0 as ::core::ffi::c_int {
                T = SingleRotateWithLeft(T as *mut SplayNode) as *mut SplayTree;
            }
            if (*T).left.is_null() {
                break;
            }
            (*RightTreeMin).left = T as *mut splayNode_st;
            RightTreeMin = T as *mut SplayNode;
            T = (*T).left as *mut SplayTree;
        } else {
            if (*T).right.is_null() {
                break;
            }
            if compareKmers(kmer, &raw mut (*(*T).right).kmer) > 0 as ::core::ffi::c_int {
                T = SingleRotateWithRight(T as *mut SplayNode) as *mut SplayTree;
            }
            if (*T).right.is_null() {
                break;
            }
            (*LeftTreeMax).right = T as *mut splayNode_st;
            LeftTreeMax = T as *mut SplayNode;
            T = (*T).right as *mut SplayTree;
        }
    }
    (*LeftTreeMax).right = (*T).left;
    (*RightTreeMin).left = (*T).right;
    (*T).left = Header.right;
    (*T).right = Header.left;
    return T;
}

#[no_mangle]
pub unsafe extern "C" fn findInTree(mut X: *mut Kmer, mut T: *mut *mut SplayTree) -> *mut Kmer {
    *T = Splay(X, *T);
    return &raw mut (**T).kmer;
}

#[no_mangle]
pub unsafe extern "C" fn insertIntoTree(mut kmer: *mut Kmer, mut T: *mut *mut SplayTree) {
    let mut newNode: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    if (*T).is_null() {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).right = ::core::ptr::null_mut::<splayNode_st>();
        (*newNode).left = (*newNode).right;
        *T = newNode as *mut SplayTree;
        return;
    }
    *T = Splay(kmer, *T);
    if compareKmers(kmer, &raw mut (**T).kmer) < 0 as ::core::ffi::c_int {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).left = (**T).left;
        (*newNode).right = *T as *mut splayNode_st;
        (**T).left = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
    } else if compareKmers(&raw mut (**T).kmer, kmer) < 0 as ::core::ffi::c_int {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).right = (**T).right;
        (*newNode).left = *T as *mut splayNode_st;
        (**T).right = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
    }
}

#[no_mangle]
pub unsafe extern "C" fn findOrInsertOccurenceInSplayTree(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut T: *mut *mut SplayTree,
) -> boolean {
    let mut newNode: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    if (*T).is_null() {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).seqID = *seqID;
        (*newNode).position = *position;
        (*newNode).right = ::core::ptr::null_mut::<splayNode_st>();
        (*newNode).left = (*newNode).right;
        *T = newNode as *mut SplayTree;
        return false_0 as boolean;
    }
    *T = Splay(kmer, *T);
    if compareKmers(kmer, &raw mut (**T).kmer) < 0 as ::core::ffi::c_int {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).seqID = *seqID;
        (*newNode).position = *position;
        (*newNode).left = (**T).left;
        (*newNode).right = *T as *mut splayNode_st;
        (**T).left = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
        return false_0 as boolean;
    } else if compareKmers(kmer, &raw mut (**T).kmer) > 0 as ::core::ffi::c_int {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).seqID = *seqID;
        (*newNode).position = *position;
        (*newNode).right = (**T).right;
        (*newNode).left = *T as *mut splayNode_st;
        (**T).right = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
        return false_0 as boolean;
    } else {
        *seqID = (**T).seqID;
        *position = (**T).position;
        return true_0 as boolean;
    };
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::recycleBin::recycleBin_st;
