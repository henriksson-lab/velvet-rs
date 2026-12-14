// Rust translation of Velvet src/fib.c. See LICENSE.txt and CREDITS.txt.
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
/*-
 * Copyright 1997-2003 John-Mark Gurney.
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 *
 * THIS SOFTWARE IS PROVIDED BY THE AUTHOR AND CONTRIBUTORS ``AS IS'' AND
 * ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
 * OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
 * HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
 * LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
 * OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
 * SUCH DAMAGE.
 *
 *	$Id: fib.c,v 1.10 2007/10/19 13:09:26 zerbino Exp $
 *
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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn deallocatePointer(recycle_bin: *mut RecycleBin, data: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int8_t = __int8_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub use crate::src::globals::boolean;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fibheap {
    pub fh_cmp_fnct: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> Coordinate,
    >,
    pub nodeMemory: *mut RecycleBin,
    pub fh_n: IDnum,
    pub fh_Dl: IDnum,
    pub fh_cons: *mut *mut FibHeapNode,
    pub fh_min: *mut FibHeapNode,
    pub fh_root: *mut FibHeapNode,
    pub fh_neginf: *mut ::core::ffi::c_void,
    pub fh_keys: boolean,
}
pub type FibHeapNode = fibheap_el;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fibheap_el {
    pub fhe_p: *mut FibHeapNode,
    pub fhe_child: *mut FibHeapNode,
    pub fhe_left: *mut FibHeapNode,
    pub fhe_right: *mut FibHeapNode,
    pub fhe_data: *mut ::core::ffi::c_void,
    pub fhe_key: Coordinate,
    pub fhe_degree: ::core::ffi::c_int,
    pub fhe_mark: boolean,
}
pub type RecycleBin = recycleBin_st;
pub type FibHeap = fibheap;
pub type voidcmp =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> Coordinate>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
pub const BLOCKSIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
unsafe extern "C" fn allocateFibHeapEl(mut heap: *mut FibHeap) -> *mut FibHeapNode {
    return allocatePointer((*heap).nodeMemory) as *mut FibHeapNode;
}
unsafe extern "C" fn deallocateFibHeapEl(mut a: *mut FibHeapNode, mut heap: *mut FibHeap) {
    deallocatePointer((*heap).nodeMemory, a as *mut ::core::ffi::c_void);
}
pub const INT_BITS: usize = (::core::mem::size_of::<IDnum>() as usize).wrapping_mul(8 as usize);
#[inline]
unsafe extern "C" fn ceillog2(mut a: IDnum) -> IDnum {
    let mut oa: IDnum = 0;
    let mut i: IDnum = 0;
    let mut b: IDnum = 0;
    let mut cons: IDnum = 0;
    oa = a;
    b = INT_BITS.wrapping_div(2 as usize) as IDnum;
    i = 0 as ::core::ffi::c_int as IDnum;
    while b != 0 {
        i = i << 1 as ::core::ffi::c_int;
        cons = (1 as ::core::ffi::c_int as IDnum) << b;
        if a >= cons {
            a = (a as IDnum / cons as IDnum) as IDnum;
            i = i | 1 as IDnum;
        } else {
            a = (a as IDnum & (cons - 1 as IDnum) as IDnum) as IDnum;
        }
        b = (b as IDnum / 2 as IDnum) as IDnum;
    }
    if (1 as ::core::ffi::c_int as IDnum) << i == oa {
        return i;
    } else {
        return i + 1 as IDnum;
    };
}
unsafe extern "C" fn fh_initheap(mut new: *mut FibHeap) {
    (*new).fh_cmp_fnct = None;
    (*new).nodeMemory = newRecycleBin(::core::mem::size_of::<FibHeapNode>() as size_t, BLOCKSIZE);
    (*new).fh_neginf = NULL;
    (*new).fh_n = 0 as ::core::ffi::c_int as IDnum;
    (*new).fh_Dl = -(1 as ::core::ffi::c_int) as IDnum;
    (*new).fh_cons = ::core::ptr::null_mut::<*mut FibHeapNode>();
    (*new).fh_min = ::core::ptr::null_mut::<FibHeapNode>();
    (*new).fh_root = ::core::ptr::null_mut::<FibHeapNode>();
    (*new).fh_keys = 0 as boolean;
}
unsafe extern "C" fn fh_destroyheap(mut h: *mut FibHeap) {
    (*h).fh_cmp_fnct = None;
    (*h).fh_neginf = NULL;
    if !(*h).fh_cons.is_null() {
        free((*h).fh_cons as *mut ::core::ffi::c_void);
    }
    (*h).fh_cons = ::core::ptr::null_mut::<*mut FibHeapNode>();
    free(h as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn fh_makekeyheap() -> *mut FibHeap {
    let mut n: *mut FibHeap = ::core::ptr::null_mut::<FibHeap>();
    n = malloc(::core::mem::size_of::<FibHeap>() as size_t) as *mut FibHeap;
    if n.is_null() {
        return ::core::ptr::null_mut::<FibHeap>();
    }
    fh_initheap(n);
    (*n).fh_keys = 1 as boolean;
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn fh_makeheap() -> *mut FibHeap {
    let mut n: *mut FibHeap = ::core::ptr::null_mut::<FibHeap>();
    n = malloc(::core::mem::size_of::<FibHeap>() as size_t) as *mut FibHeap;
    if n.is_null() {
        return ::core::ptr::null_mut::<FibHeap>();
    }
    fh_initheap(n);
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn fh_setcmp(mut h: *mut FibHeap, mut fnct: voidcmp) -> voidcmp {
    let mut oldfnct: voidcmp = None;
    oldfnct = (*h).fh_cmp_fnct as voidcmp;
    (*h).fh_cmp_fnct = fnct as Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> Coordinate,
    >;
    return oldfnct;
}
#[no_mangle]
pub unsafe extern "C" fn fh_setneginf(
    mut h: *mut FibHeap,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut old: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    old = (*h).fh_neginf;
    (*h).fh_neginf = data;
    return old;
}
#[no_mangle]
pub unsafe extern "C" fn fh_union(mut ha: *mut FibHeap, mut hb: *mut FibHeap) -> *mut FibHeap {
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    if (*ha).fh_root.is_null() || (*hb).fh_root.is_null() {
        if (*ha).fh_root.is_null() {
            fh_destroyheap(ha);
            return hb;
        } else {
            fh_destroyheap(hb);
            return ha;
        }
    }
    (*(*(*ha).fh_root).fhe_left).fhe_right = (*hb).fh_root;
    (*(*(*hb).fh_root).fhe_left).fhe_right = (*ha).fh_root;
    x = (*(*ha).fh_root).fhe_left;
    (*(*ha).fh_root).fhe_left = (*(*hb).fh_root).fhe_left;
    (*(*hb).fh_root).fhe_left = x;
    (*ha).fh_n = ((*ha).fh_n as IDnum + (*hb).fh_n as IDnum) as IDnum;
    if fh_compare(ha, (*hb).fh_min, (*ha).fh_min) < 0 as ::core::ffi::c_int {
        (*ha).fh_min = (*hb).fh_min;
    }
    fh_destroyheap(hb);
    return ha;
}
#[no_mangle]
pub unsafe extern "C" fn fh_deleteheap(mut h: *mut FibHeap) {
    destroyRecycleBin((*h).nodeMemory);
    fh_destroyheap(h);
}
#[no_mangle]
pub unsafe extern "C" fn fh_insertkey(
    mut h: *mut FibHeap,
    mut key: Coordinate,
    mut data: *mut ::core::ffi::c_void,
) -> *mut FibHeapNode {
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    x = fhe_newelem(h);
    if x.is_null() {
        return ::core::ptr::null_mut::<FibHeapNode>();
    }
    (*x).fhe_data = data;
    (*x).fhe_key = key;
    fh_insertel(h, x);
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn fh_minkey(mut h: *mut FibHeap) -> Coordinate {
    if (*h).fh_min.is_null() {
        return INT_MIN as Coordinate;
    }
    return (*(*h).fh_min).fhe_key;
}
#[no_mangle]
pub unsafe extern "C" fn fh_replacekey(
    mut h: *mut FibHeap,
    mut x: *mut FibHeapNode,
    mut key: Coordinate,
) -> Coordinate {
    let mut ret: Coordinate = 0;
    ret = (*x).fhe_key;
    fh_replacekeydata(h, x, key, (*x).fhe_data);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fh_replacekeydata(
    mut h: *mut FibHeap,
    mut x: *mut FibHeapNode,
    mut key: Coordinate,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut odata: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut okey: Coordinate = 0;
    let mut y: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut r: ::core::ffi::c_int = 0;
    odata = (*x).fhe_data;
    okey = (*x).fhe_key;
    r = fh_comparedata(h, key, data, x);
    if r > 0 as ::core::ffi::c_int {
        abort();
    }
    (*x).fhe_data = data;
    (*x).fhe_key = key;
    if r == 0 as ::core::ffi::c_int {
        return odata;
    }
    y = (*x).fhe_p;
    if (*h).fh_keys as ::core::ffi::c_int != 0 && okey == key {
        return odata;
    }
    if !y.is_null() && fh_compare(h, x, y) <= 0 as ::core::ffi::c_int {
        fh_cut(h, x, y);
        fh_cascading_cut(h, y);
    }
    if fh_compare(h, x, (*h).fh_min) <= 0 as ::core::ffi::c_int {
        (*h).fh_min = x;
    }
    return odata;
}
#[no_mangle]
pub unsafe extern "C" fn fh_insert(
    mut h: *mut FibHeap,
    mut data: *mut ::core::ffi::c_void,
) -> *mut FibHeapNode {
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    x = fhe_newelem(h);
    if x.is_null() {
        return ::core::ptr::null_mut::<FibHeapNode>();
    }
    (*x).fhe_data = data;
    fh_insertel(h, x);
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn fh_min(mut h: *mut FibHeap) -> *mut ::core::ffi::c_void {
    if (*h).fh_min.is_null() {
        return NULL;
    }
    return (*(*h).fh_min).fhe_data;
}
#[no_mangle]
pub unsafe extern "C" fn fh_extractmin(mut h: *mut FibHeap) -> *mut ::core::ffi::c_void {
    let mut z: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    ret = NULL;
    if !(*h).fh_min.is_null() {
        z = fh_extractminel(h);
        ret = (*z).fhe_data;
        deallocateFibHeapEl(z, h);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fh_replacedata(
    mut x: *mut FibHeapNode,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut odata: *mut ::core::ffi::c_void = (*x).fhe_data;
    (*x).fhe_data = data;
    return odata;
}
#[no_mangle]
pub unsafe extern "C" fn fh_delete(
    mut h: *mut FibHeap,
    mut x: *mut FibHeapNode,
) -> *mut ::core::ffi::c_void {
    let mut k: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    k = (*x).fhe_data;
    if (*h).fh_keys == 0 {
        fh_replacedata(x, (*h).fh_neginf);
    } else {
        fh_replacekey(h, x, INT_MIN as Coordinate);
    }
    fh_extractmin(h);
    return k;
}
unsafe extern "C" fn fh_extractminel(mut h: *mut FibHeap) -> *mut FibHeapNode {
    let mut ret: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut y: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut orig: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    ret = (*h).fh_min;
    orig = ::core::ptr::null_mut::<FibHeapNode>();
    x = (*ret).fhe_child;
    while x != orig && !x.is_null() {
        if orig.is_null() {
            orig = x;
        }
        y = (*x).fhe_right;
        (*x).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
        fh_insertrootlist(h, x);
        x = y;
    }
    fh_removerootlist(h, ret);
    (*h).fh_n -= 1;
    if (*h).fh_n == 0 as IDnum {
        (*h).fh_min = ::core::ptr::null_mut::<FibHeapNode>();
    } else {
        (*h).fh_min = (*ret).fhe_right;
        fh_consolidate(h);
    }
    return ret;
}
unsafe extern "C" fn fh_insertrootlist(mut h: *mut FibHeap, mut x: *mut FibHeapNode) {
    if (*h).fh_root.is_null() {
        (*h).fh_root = x;
        (*x).fhe_left = x;
        (*x).fhe_right = x;
        return;
    }
    fhe_insertafter((*h).fh_root, x);
}
unsafe extern "C" fn fh_removerootlist(mut h: *mut FibHeap, mut x: *mut FibHeapNode) {
    if (*x).fhe_left == x {
        (*h).fh_root = ::core::ptr::null_mut::<FibHeapNode>();
    } else {
        (*h).fh_root = fhe_remove(x);
    };
}
unsafe extern "C" fn fh_consolidate(mut h: *mut FibHeap) {
    let mut a: *mut *mut FibHeapNode = ::core::ptr::null_mut::<*mut FibHeapNode>();
    let mut w: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut y: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut i: IDnum = 0;
    let mut d: IDnum = 0;
    let mut D: IDnum = 0;
    fh_checkcons(h);
    D = (*h).fh_Dl + 1 as IDnum;
    a = (*h).fh_cons;
    i = 0 as ::core::ffi::c_int as IDnum;
    while i < D {
        let ref mut fresh0 = *a.offset(i as isize);
        *fresh0 = ::core::ptr::null_mut::<FibHeapNode>();
        i += 1;
    }
    loop {
        w = (*h).fh_root;
        if w.is_null() {
            break;
        }
        x = w;
        fh_removerootlist(h, w);
        d = (*x).fhe_degree as IDnum;
        while !(*a.offset(d as isize)).is_null() {
            y = *a.offset(d as isize);
            if fh_compare(h, x, y) > 0 as ::core::ffi::c_int {
                let mut c: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
                c = x;
                x = y;
                y = c;
            }
            fh_heaplink(h, y, x);
            let ref mut fresh1 = *a.offset(d as isize);
            *fresh1 = ::core::ptr::null_mut::<FibHeapNode>();
            d += 1;
        }
        let ref mut fresh2 = *a.offset(d as isize);
        *fresh2 = x;
    }
    (*h).fh_min = ::core::ptr::null_mut::<FibHeapNode>();
    i = 0 as ::core::ffi::c_int as IDnum;
    while i < D {
        if !(*a.offset(i as isize)).is_null() {
            fh_insertrootlist(h, *a.offset(i as isize));
            if (*h).fh_min.is_null()
                || fh_compare(h, *a.offset(i as isize), (*h).fh_min) < 0 as ::core::ffi::c_int
            {
                (*h).fh_min = *a.offset(i as isize);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn fh_heaplink(
    mut h: *mut FibHeap,
    mut y: *mut FibHeapNode,
    mut x: *mut FibHeapNode,
) {
    if (*x).fhe_child.is_null() {
        (*x).fhe_child = y;
    } else {
        fhe_insertbefore((*x).fhe_child, y);
    }
    (*y).fhe_p = x;
    (*x).fhe_degree += 1;
    (*y).fhe_mark = 0 as boolean;
}
unsafe extern "C" fn fh_cut(mut h: *mut FibHeap, mut x: *mut FibHeapNode, mut y: *mut FibHeapNode) {
    fhe_remove(x);
    (*y).fhe_degree -= 1;
    fh_insertrootlist(h, x);
    (*x).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
    (*x).fhe_mark = 0 as boolean;
}
unsafe extern "C" fn fh_cascading_cut(mut h: *mut FibHeap, mut y: *mut FibHeapNode) {
    let mut z: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    loop {
        z = (*y).fhe_p;
        if z.is_null() {
            break;
        }
        if (*y).fhe_mark as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (*y).fhe_mark = 1 as boolean;
            return;
        } else {
            fh_cut(h, y, z);
            y = z;
        }
    }
}
unsafe extern "C" fn fhe_newelem(mut h: *mut FibHeap) -> *mut FibHeapNode {
    let mut e: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    e = allocateFibHeapEl(h);
    if e.is_null() {
        return ::core::ptr::null_mut::<FibHeapNode>();
    }
    fhe_initelem(e);
    return e;
}
unsafe extern "C" fn fhe_initelem(mut e: *mut FibHeapNode) {
    (*e).fhe_degree = 0 as ::core::ffi::c_int;
    (*e).fhe_mark = 0 as boolean;
    (*e).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
    (*e).fhe_child = ::core::ptr::null_mut::<FibHeapNode>();
    (*e).fhe_left = e;
    (*e).fhe_right = e;
    (*e).fhe_data = NULL;
}
unsafe extern "C" fn fhe_insertafter(mut a: *mut FibHeapNode, mut b: *mut FibHeapNode) {
    if a == (*a).fhe_right {
        (*a).fhe_right = b;
        (*a).fhe_left = b;
        (*b).fhe_right = a;
        (*b).fhe_left = a;
    } else {
        (*b).fhe_right = (*a).fhe_right;
        (*(*a).fhe_right).fhe_left = b;
        (*a).fhe_right = b;
        (*b).fhe_left = a;
    };
}
#[inline]
unsafe extern "C" fn fhe_insertbefore(mut a: *mut FibHeapNode, mut b: *mut FibHeapNode) {
    fhe_insertafter((*a).fhe_left, b);
}
unsafe extern "C" fn fhe_remove(mut x: *mut FibHeapNode) -> *mut FibHeapNode {
    let mut ret: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    if x == (*x).fhe_left {
        ret = ::core::ptr::null_mut::<FibHeapNode>();
    } else {
        ret = (*x).fhe_left;
    }
    if !(*x).fhe_p.is_null() && (*(*x).fhe_p).fhe_child == x {
        (*(*x).fhe_p).fhe_child = ret;
    }
    (*(*x).fhe_right).fhe_left = (*x).fhe_left;
    (*(*x).fhe_left).fhe_right = (*x).fhe_right;
    (*x).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
    (*x).fhe_left = x;
    (*x).fhe_right = x;
    return ret;
}
unsafe extern "C" fn fh_checkcons(mut h: *mut FibHeap) {
    let mut oDl: IDnum = 0;
    if (*h).fh_Dl == -(1 as IDnum) || (*h).fh_n > (1 as IDnum) << (*h).fh_Dl {
        oDl = (*h).fh_Dl;
        (*h).fh_Dl = ceillog2((*h).fh_n) + 1 as IDnum;
        if (*h).fh_Dl < 8 as IDnum {
            (*h).fh_Dl = 8 as ::core::ffi::c_int as IDnum;
        }
        if oDl != (*h).fh_Dl {
            (*h).fh_cons = realloc(
                (*h).fh_cons as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut FibHeapNode>() as size_t)
                    .wrapping_mul(((*h).fh_Dl + 1 as IDnum) as size_t),
            ) as *mut *mut FibHeapNode;
        }
        if (*h).fh_cons.is_null() {
            abort();
        }
    }
}
unsafe extern "C" fn fh_compare(
    mut h: *mut FibHeap,
    mut a: *mut FibHeapNode,
    mut b: *mut FibHeapNode,
) -> ::core::ffi::c_int {
    if (*a).fhe_key < (*b).fhe_key {
        return -(1 as ::core::ffi::c_int);
    }
    if (*a).fhe_key == (*b).fhe_key {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn fh_comparedata(
    mut h: *mut FibHeap,
    mut key: Coordinate,
    mut data: *mut ::core::ffi::c_void,
    mut b: *mut FibHeapNode,
) -> ::core::ffi::c_int {
    let mut a: FibHeapNode = FibHeapNode {
        fhe_p: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_child: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_left: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_right: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        fhe_key: 0,
        fhe_degree: 0,
        fhe_mark: 0,
    };
    a.fhe_key = key;
    a.fhe_data = data;
    return fh_compare(h, &raw mut a, b);
}
unsafe extern "C" fn fh_insertel(mut h: *mut FibHeap, mut x: *mut FibHeapNode) {
    fh_insertrootlist(h, x);
    if (*h).fh_min.is_null()
        || (if (*h).fh_keys as ::core::ffi::c_int != 0 {
            ((*x).fhe_key < (*(*h).fh_min).fhe_key) as ::core::ffi::c_int
        } else {
            ((*h).fh_cmp_fnct.expect("non-null function pointer")(
                (*x).fhe_data,
                (*(*h).fh_min).fhe_data,
            ) < 0 as Coordinate) as ::core::ffi::c_int
        }) != 0
    {
        (*h).fh_min = x;
    }
    (*h).fh_n += 1;
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;

pub use crate::src::recycleBin::recycleBin_st;
