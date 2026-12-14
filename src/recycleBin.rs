// Rust translation of Velvet src/recycleBin.c. See LICENSE.txt and CREDITS.txt.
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
/****************************************************************\
*                                                                *
*  Efficient Memory Allocation Routines                          *
*                                                                *
*  Guy St.C. Slater..   mailto:guy@ebi.ac.uk                     *
*  Copyright (C) 2000-2005.  All Rights Reserved.                *
*                                                                *
*  This source code is distributed under the terms of the        *
*  GNU Lesser General Public License. See the file COPYING       *
*  or http://www.fsf.org/copyleft/lesser.html for details        *
*                                                                *
*  If you use this code, please keep this notice intact.         *
*                                                                *
\****************************************************************/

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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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

pub type __uint16_t = u16;

pub type __uint32_t = u32;

pub type __uint64_t = u64;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;

pub type _IO_lock_t = ();

pub type FILE = _IO_FILE;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct recycleBin_st {
    pub chunk_list: *mut Chunk,
    pub recycle: *mut RecycleBin_Node,
    pub node_size: size_t,
    pub chunk_pos: ::core::ffi::c_int,
    pub nodes_per_chunk: ::core::ffi::c_int,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct RecycleBin_Node {
    pub next: *mut RecycleBin_Node,
}

pub type Chunk = chunk_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct chunk_st {
    pub next: *mut chunk_st,
}

pub type RecycleBin = recycleBin_st;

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

unsafe extern "C" fn initRecycleBin(
    mut recycleBin: *mut RecycleBin,
    mut node_size: size_t,
    mut nodes_per_chunk: ::core::ffi::c_int,
) {
    let mut chunckSize: size_t = 0;
    let mut allocSize: size_t = 0;
    chunckSize = (::core::mem::size_of::<Chunk>() as usize)
        .wrapping_add((nodes_per_chunk as usize).wrapping_mul(node_size as usize))
        as size_t;
    allocSize = 1 as size_t;
    while allocSize < chunckSize {
        allocSize <<= 1 as ::core::ffi::c_int;
    }
    nodes_per_chunk = allocSize
        .wrapping_sub(::core::mem::size_of::<Chunk>() as size_t)
        .wrapping_div(node_size) as ::core::ffi::c_int;
    (*recycleBin).chunk_list = ::core::ptr::null_mut::<Chunk>();
    (*recycleBin).chunk_pos = nodes_per_chunk;
    (*recycleBin).nodes_per_chunk = nodes_per_chunk;
    (*recycleBin).node_size = node_size;
    (*recycleBin).recycle = ::core::ptr::null_mut::<RecycleBin_Node>();
}

#[no_mangle]
pub unsafe extern "C" fn newRecycleBin(
    mut node_size: size_t,
    mut nodes_per_chunk: ::core::ffi::c_int,
) -> *mut RecycleBin {
    let mut recycleBin: *mut RecycleBin = ::core::ptr::null_mut::<RecycleBin>();
    if node_size < ::core::mem::size_of::<RecycleBin_Node>() as usize {
        velvetLog(
            b"Too small elements to create a recycle bin!\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        crate::src::globals::exit_debug(-(1 as ::core::ffi::c_int));
    }
    recycleBin = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<RecycleBin>() as size_t,
        b"RecycleBin\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut RecycleBin;
    initRecycleBin(recycleBin, node_size, nodes_per_chunk);
    return recycleBin;
}

unsafe extern "C" fn destroyRecycleBinChunks(mut recycleBin: *mut RecycleBin) {
    while !(*recycleBin).chunk_list.is_null() {
        let mut chunk: *mut Chunk = ::core::ptr::null_mut::<Chunk>();
        chunk = (*recycleBin).chunk_list;
        (*recycleBin).chunk_list = (*(*recycleBin).chunk_list).next as *mut Chunk;
        free(chunk as *mut ::core::ffi::c_void);
    }
}

#[no_mangle]
pub unsafe extern "C" fn destroyRecycleBin(mut recycleBin: *mut RecycleBin) {
    if recycleBin.is_null() {
        return;
    }
    destroyRecycleBinChunks(recycleBin);
    free(recycleBin as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn allocatePointer(
    mut recycle_bin: *mut RecycleBin,
) -> *mut ::core::ffi::c_void {
    let mut node: *mut RecycleBin_Node = ::core::ptr::null_mut::<RecycleBin_Node>();
    let mut chunk: *mut Chunk = ::core::ptr::null_mut::<Chunk>();
    if recycle_bin.is_null() {
        velvetLog(b"Null recycle bin!\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(-(1 as ::core::ffi::c_int));
    }
    if !(*recycle_bin).recycle.is_null() {
        node = (*recycle_bin).recycle;
        (*recycle_bin).recycle = (*node).next as *mut RecycleBin_Node;
        return node as *mut ::core::ffi::c_void;
    }
    if (*recycle_bin).chunk_pos == (*recycle_bin).nodes_per_chunk {
        chunk = malloc((::core::mem::size_of::<Chunk>() as size_t).wrapping_add(
            ((*recycle_bin).nodes_per_chunk as size_t).wrapping_mul((*recycle_bin).node_size),
        )) as *mut Chunk;
        if chunk.is_null() {
            velvetLog(
                b"No more memory for memory chunk!\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            crate::src::globals::exit_debug(-(1 as ::core::ffi::c_int));
        }
        (*chunk).next = (*recycle_bin).chunk_list as *mut chunk_st;
        (*recycle_bin).chunk_list = chunk;
        (*recycle_bin).chunk_pos = 1 as ::core::ffi::c_int;
        return (chunk as *mut ::core::ffi::c_void as size_t)
            .wrapping_add(::core::mem::size_of::<Chunk>() as size_t)
            as *mut RecycleBin_Node as *mut ::core::ffi::c_void;
    }
    chunk = (*recycle_bin).chunk_list;
    let fresh6 = (*recycle_bin).chunk_pos;
    (*recycle_bin).chunk_pos = (*recycle_bin).chunk_pos + 1;
    return (chunk as *mut ::core::ffi::c_void as size_t)
        .wrapping_add(::core::mem::size_of::<Chunk>() as size_t)
        .wrapping_add((*recycle_bin).node_size.wrapping_mul(fresh6 as size_t))
        as *mut RecycleBin_Node as *mut ::core::ffi::c_void;
}

#[no_mangle]
pub unsafe extern "C" fn deallocatePointer(
    mut recycle_bin: *mut RecycleBin,
    mut data: *mut ::core::ffi::c_void,
) {
    let mut node: *mut RecycleBin_Node = data as *mut RecycleBin_Node;
    (*node).next = (*recycle_bin).recycle as *mut RecycleBin_Node;
    (*recycle_bin).recycle = node;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn newRecycleBinArray(
    mut n: ::core::ffi::c_uint,
    mut node_size: size_t,
    mut nodes_per_chunk: ::core::ffi::c_int,
) -> *mut RecycleBin {
    let mut recycleBin: *mut RecycleBin = ::core::ptr::null_mut::<RecycleBin>();
    let mut i: ::core::ffi::c_int = 0;
    recycleBin = mallocOrExit3(
        n.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
        ::core::mem::size_of::<RecycleBin>() as size_t,
        b"RecycleBin\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut RecycleBin;
    i = 0 as ::core::ffi::c_int;
    while (i as ::core::ffi::c_uint) < n {
        initRecycleBin(recycleBin.offset(i as isize), node_size, nodes_per_chunk);
        i += 1;
    }
    (*recycleBin.offset(n as isize)).node_size = 0 as size_t;
    return recycleBin;
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn destroyRecycleBinArray(mut recycleBin: *mut RecycleBin) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (*recycleBin.offset(i as isize)).node_size != 0 as size_t {
        destroyRecycleBinChunks(recycleBin.offset(i as isize));
        i += 1;
    }
    free(recycleBin as *mut ::core::ffi::c_void);
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn getRecycleBinInArray(
    mut recycleBin: *mut RecycleBin,
    mut position: ::core::ffi::c_int,
) -> *mut RecycleBin {
    return recycleBin.offset(position as isize);
}

pub use crate::c_abi::_IO_FILE;
