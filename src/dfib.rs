// Rust translation of Velvet src/dfib.c. See LICENSE.txt and CREDITS.txt.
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
 *	$Id: dfib.c,v 1.12 2007/10/19 13:09:26 zerbino Exp $
 *
 */

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};

pub type RecycleBin = recycleBin_st;
pub use crate::src::globals::boolean;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Time;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct dfibheap {
    pub nodeMemory: *mut RecycleBin,
    pub dfh_cons: *mut *mut DFibHeapNode,
    pub dfh_min: *mut DFibHeapNode,
    pub dfh_root: *mut DFibHeapNode,
    pub dfh_n: IDnum,
    pub dfh_Dl: IDnum,
}
pub type DFibHeapNode = dfibheap_el;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct dfibheap_el {
    pub dfhe_p: *mut DFibHeapNode,
    pub dfhe_child: *mut DFibHeapNode,
    pub dfhe_left: *mut DFibHeapNode,
    pub dfhe_right: *mut DFibHeapNode,
    pub dfhe_data: *mut c_void,
    pub dfhe_key: Time,
    pub dfhe_degree: c_int,
    pub dfhe_mark: boolean,
}
pub type DFibHeap = dfibheap;
pub const BLOCKSIZE: c_int = 10000;
unsafe fn allocateDFibHeapNode(mut heap: *mut DFibHeap) -> *mut DFibHeapNode {
    return allocatePointer((*heap).nodeMemory) as *mut DFibHeapNode;
}
unsafe fn deallocateDFibHeapNode(mut a: *mut DFibHeapNode, mut heap: *mut DFibHeap) {
    deallocatePointer((*heap).nodeMemory, a as *mut c_void);
}
pub unsafe fn dfibheap_getSize(mut heap: *mut DFibHeap) -> IDnum {
    return (*heap).dfh_n;
}
pub const INT_BITS: usize = (size_of::<IDnum>() as usize).wrapping_mul(8 as usize);
#[inline]
unsafe fn ceillog2(mut a: IDnum) -> IDnum {
    let mut oa: IDnum = 0;
    let mut i: IDnum = 0;
    let mut b: IDnum = 0;
    let mut cons: IDnum = 0;
    oa = a;
    b = INT_BITS.wrapping_div(2 as usize) as IDnum;
    i = 0 as IDnum;
    while b != 0 {
        i = i << 1 as c_int;
        cons = (1 as c_int as IDnum) << b;
        if a >= cons {
            a = (a as IDnum / cons as IDnum) as IDnum;
            i = i | 1 as IDnum;
        } else {
            a = (a as IDnum & (cons - 1 as IDnum) as IDnum) as IDnum;
        }
        b = (b as IDnum / 2 as IDnum) as IDnum;
    }
    if (1 as c_int as IDnum) << i == oa {
        return i;
    } else {
        return i + 1 as IDnum;
    };
}
pub unsafe fn dfh_makekeyheap() -> *mut DFibHeap {
    let mut n: *mut DFibHeap = ::core::ptr::null_mut::<DFibHeap>();
    n = malloc(size_of::<DFibHeap>() as size_t) as *mut DFibHeap;
    if n.is_null() {
        return ::core::ptr::null_mut::<DFibHeap>();
    }
    (*n).nodeMemory = newRecycleBin(size_of::<DFibHeapNode>() as size_t, BLOCKSIZE);
    (*n).dfh_n = 0 as IDnum;
    (*n).dfh_Dl = -(1) as IDnum;
    (*n).dfh_cons = ::core::ptr::null_mut::<*mut DFibHeapNode>();
    (*n).dfh_min = ::core::ptr::null_mut::<DFibHeapNode>();
    (*n).dfh_root = ::core::ptr::null_mut::<DFibHeapNode>();
    return n;
}
pub unsafe fn dfh_deleteheap(mut h: *mut DFibHeap) {
    destroyRecycleBin((*h).nodeMemory);
    if !(*h).dfh_cons.is_null() {
        free((*h).dfh_cons as *mut c_void);
    }
    free(h as *mut c_void);
}
pub unsafe fn dfh_insertkey(
    mut h: *mut DFibHeap,
    mut key: Time,
    mut data: *mut c_void,
) -> *mut DFibHeapNode {
    let mut x: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    x = dfhe_newelem(h);
    if x.is_null() {
        return ::core::ptr::null_mut::<DFibHeapNode>();
    }
    (*x).dfhe_data = data;
    (*x).dfhe_key = key;
    dfh_insertel(h, x);
    return x;
}
pub unsafe fn dfh_replacekey(
    mut h: *mut DFibHeap,
    mut x: *mut DFibHeapNode,
    mut key: Time,
) -> Time {
    let mut ret: Time = 0.;
    ret = (*x).dfhe_key;
    dfh_replacekeydata(h, x, key, (*x).dfhe_data);
    return ret;
}
pub unsafe fn dfh_replacekeydata(
    mut h: *mut DFibHeap,
    mut x: *mut DFibHeapNode,
    mut key: Time,
    mut data: *mut c_void,
) -> *mut c_void {
    let mut odata: *mut c_void = ::core::ptr::null_mut::<c_void>();
    let mut okey: Time = 0.;
    let mut y: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut r: c_int = 0;
    odata = (*x).dfhe_data;
    okey = (*x).dfhe_key;
    r = dfh_comparedata(h, key, data, x);
    if r > 0 {
        abort();
    }
    (*x).dfhe_data = data;
    (*x).dfhe_key = key;
    if r == 0 {
        return odata;
    }
    y = (*x).dfhe_p;
    if okey == key {
        return odata;
    }
    if !y.is_null() && dfh_compare(h, x, y) <= 0 {
        dfh_cut(h, x, y);
        dfh_cascading_cut(h, y);
    }
    if dfh_compare(h, x, (*h).dfh_min) <= 0 {
        (*h).dfh_min = x;
    }
    return odata;
}
pub unsafe fn dfh_extractmin(mut h: *mut DFibHeap) -> *mut c_void {
    let mut z: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut ret: *mut c_void = ::core::ptr::null_mut::<c_void>();
    ret = NULL;
    if !(*h).dfh_min.is_null() {
        z = dfh_extractminel(h);
        ret = (*z).dfhe_data;
        deallocateDFibHeapNode(z, h);
    }
    return ret;
}
pub unsafe fn dfh_replacedata(mut x: *mut DFibHeapNode, mut data: *mut c_void) -> *mut c_void {
    let mut odata: *mut c_void = (*x).dfhe_data;
    (*x).dfhe_data = data;
    return odata;
}
pub unsafe fn dfh_delete(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) -> *mut c_void {
    let mut k: *mut c_void = ::core::ptr::null_mut::<c_void>();
    k = (*x).dfhe_data;
    dfh_replacekey(h, x, INT_MIN as Time);
    dfh_extractmin(h);
    return k;
}
unsafe fn dfh_extractminel(mut h: *mut DFibHeap) -> *mut DFibHeapNode {
    let mut ret: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut x: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut y: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut orig: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    ret = (*h).dfh_min;
    orig = ::core::ptr::null_mut::<DFibHeapNode>();
    x = (*ret).dfhe_child;
    while x != orig && !x.is_null() {
        if orig.is_null() {
            orig = x;
        }
        y = (*x).dfhe_right;
        (*x).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
        dfh_insertrootlist(h, x);
        x = y;
    }
    dfh_removerootlist(h, ret);
    (*h).dfh_n -= 1;
    if (*h).dfh_n == 0 as IDnum {
        (*h).dfh_min = ::core::ptr::null_mut::<DFibHeapNode>();
    } else {
        (*h).dfh_min = (*ret).dfhe_right;
        dfh_consolidate(h);
    }
    return ret;
}
unsafe fn dfh_insertrootlist(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) {
    if (*h).dfh_root.is_null() {
        (*h).dfh_root = x;
        (*x).dfhe_left = x;
        (*x).dfhe_right = x;
        return;
    }
    dfhe_insertafter((*h).dfh_root, x);
}
unsafe fn dfh_removerootlist(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) {
    if (*x).dfhe_left == x {
        (*h).dfh_root = ::core::ptr::null_mut::<DFibHeapNode>();
    } else {
        (*h).dfh_root = dfhe_remove(x);
    };
}
unsafe fn dfh_consolidate(mut h: *mut DFibHeap) {
    let mut a: *mut *mut DFibHeapNode = ::core::ptr::null_mut::<*mut DFibHeapNode>();
    let mut w: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut y: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut x: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut i: IDnum = 0;
    let mut d: IDnum = 0;
    let mut D: IDnum = 0;
    dfh_checkcons(h);
    D = consSize((*h).dfh_Dl);
    a = (*h).dfh_cons;
    i = 0 as IDnum;
    while i < D {
        let ref mut fresh0 = *a.offset(i as isize);
        *fresh0 = ::core::ptr::null_mut::<DFibHeapNode>();
        i += 1;
    }
    loop {
        w = (*h).dfh_root;
        if w.is_null() {
            break;
        }
        x = w;
        dfh_removerootlist(h, w);
        d = (*x).dfhe_degree as IDnum;
        while !(*a.offset(d as isize)).is_null() {
            y = *a.offset(d as isize);
            if dfh_compare(h, x, y) > 0 {
                let mut c: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
                c = x;
                x = y;
                y = c;
            }
            dfh_heaplink(h, y, x);
            let ref mut fresh1 = *a.offset(d as isize);
            *fresh1 = ::core::ptr::null_mut::<DFibHeapNode>();
            d += 1;
        }
        let ref mut fresh2 = *a.offset(d as isize);
        *fresh2 = x;
    }
    (*h).dfh_min = ::core::ptr::null_mut::<DFibHeapNode>();
    i = 0 as IDnum;
    while i < D {
        if !(*a.offset(i as isize)).is_null() {
            dfh_insertrootlist(h, *a.offset(i as isize));
            if (*h).dfh_min.is_null() || dfh_compare(h, *a.offset(i as isize), (*h).dfh_min) < 0 {
                (*h).dfh_min = *a.offset(i as isize);
            }
        }
        i += 1;
    }
}
unsafe fn dfh_heaplink(mut h: *mut DFibHeap, mut y: *mut DFibHeapNode, mut x: *mut DFibHeapNode) {
    if (*x).dfhe_child.is_null() {
        (*x).dfhe_child = y;
    } else {
        dfhe_insertbefore((*x).dfhe_child, y);
    }
    (*y).dfhe_p = x;
    (*x).dfhe_degree += 1;
    (*y).dfhe_mark = 0 as boolean;
}
unsafe fn dfh_cut(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode, mut y: *mut DFibHeapNode) {
    dfhe_remove(x);
    (*y).dfhe_degree -= 1;
    dfh_insertrootlist(h, x);
    (*x).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
    (*x).dfhe_mark = 0 as boolean;
}
unsafe fn dfh_cascading_cut(mut h: *mut DFibHeap, mut y: *mut DFibHeapNode) {
    let mut z: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    loop {
        z = (*y).dfhe_p;
        if z.is_null() {
            break;
        }
        if (*y).dfhe_mark as c_int == 0 {
            (*y).dfhe_mark = 1 as boolean;
            return;
        } else {
            dfh_cut(h, y, z);
            y = z;
        }
    }
}
unsafe fn dfhe_newelem(mut h: *mut DFibHeap) -> *mut DFibHeapNode {
    let mut e: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    e = allocateDFibHeapNode(h);
    if e.is_null() {
        return ::core::ptr::null_mut::<DFibHeapNode>();
    }
    (*e).dfhe_degree = 0;
    (*e).dfhe_mark = 0 as boolean;
    (*e).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
    (*e).dfhe_child = ::core::ptr::null_mut::<DFibHeapNode>();
    (*e).dfhe_left = e;
    (*e).dfhe_right = e;
    (*e).dfhe_data = NULL;
    return e;
}
unsafe fn dfhe_insertafter(mut a: *mut DFibHeapNode, mut b: *mut DFibHeapNode) {
    if a == (*a).dfhe_right {
        (*a).dfhe_right = b;
        (*a).dfhe_left = b;
        (*b).dfhe_right = a;
        (*b).dfhe_left = a;
    } else {
        (*b).dfhe_right = (*a).dfhe_right;
        (*(*a).dfhe_right).dfhe_left = b;
        (*a).dfhe_right = b;
        (*b).dfhe_left = a;
    };
}
#[inline]
unsafe fn dfhe_insertbefore(mut a: *mut DFibHeapNode, mut b: *mut DFibHeapNode) {
    dfhe_insertafter((*a).dfhe_left, b);
}
unsafe fn dfhe_remove(mut x: *mut DFibHeapNode) -> *mut DFibHeapNode {
    let mut ret: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    if x == (*x).dfhe_left {
        ret = ::core::ptr::null_mut::<DFibHeapNode>();
    } else {
        ret = (*x).dfhe_left;
    }
    if !(*x).dfhe_p.is_null() && (*(*x).dfhe_p).dfhe_child == x {
        (*(*x).dfhe_p).dfhe_child = ret;
    }
    (*(*x).dfhe_right).dfhe_left = (*x).dfhe_left;
    (*(*x).dfhe_left).dfhe_right = (*x).dfhe_right;
    (*x).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
    (*x).dfhe_left = x;
    (*x).dfhe_right = x;
    return ret;
}
/// Room for every degree in a heap of up to 2^Dl nodes. Once keys were
/// decreased, a degree is only bounded by 1.44 Dl.
fn consSize(Dl: IDnum) -> IDnum {
    Dl + Dl / 2 + 2 as IDnum
}
unsafe fn dfh_checkcons(mut h: *mut DFibHeap) {
    let mut oDl: IDnum = 0;
    if (*h).dfh_Dl == -(1 as IDnum) || (*h).dfh_n > (1 as IDnum) << (*h).dfh_Dl {
        oDl = (*h).dfh_Dl;
        (*h).dfh_Dl = ceillog2((*h).dfh_n) + 1 as IDnum;
        if (*h).dfh_Dl < 8 as IDnum {
            (*h).dfh_Dl = 8 as IDnum;
        }
        if oDl != (*h).dfh_Dl {
            (*h).dfh_cons = realloc(
                (*h).dfh_cons as *mut c_void,
                (size_of::<*mut DFibHeapNode>() as size_t)
                    .wrapping_mul(consSize((*h).dfh_Dl) as size_t),
            ) as *mut *mut DFibHeapNode;
        }
        if (*h).dfh_cons.is_null() {
            abort();
        }
    }
}
unsafe fn dfh_compare(
    mut h: *mut DFibHeap,
    mut a: *mut DFibHeapNode,
    mut b: *mut DFibHeapNode,
) -> c_int {
    if (*a).dfhe_key < (*b).dfhe_key {
        return -(1);
    }
    if (*a).dfhe_key == (*b).dfhe_key {
        return 0;
    }
    return 1;
}
unsafe fn dfh_comparedata(
    mut h: *mut DFibHeap,
    mut key: Time,
    mut data: *mut c_void,
    mut b: *mut DFibHeapNode,
) -> c_int {
    let mut a: DFibHeapNode = DFibHeapNode {
        dfhe_p: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_child: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_left: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_right: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_data: ::core::ptr::null_mut::<c_void>(),
        dfhe_key: 0.,
        dfhe_degree: 0,
        dfhe_mark: 0,
    };
    a.dfhe_key = key;
    a.dfhe_data = data;
    return dfh_compare(h, &raw mut a, b);
}
unsafe fn dfh_insertel(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) {
    dfh_insertrootlist(h, x);
    if (*h).dfh_min.is_null() || (*x).dfhe_key < (*(*h).dfh_min).dfhe_key {
        (*h).dfh_min = x;
    }
    (*h).dfh_n += 1;
}
pub unsafe fn dfibheap_el_getKey(mut node: *mut DFibHeapNode) -> Time {
    return (*node).dfhe_key;
}
pub const __INT_MAX__: c_int = 2147483647;
pub const INT_MIN: c_int = -__INT_MAX__ - 1;

pub use crate::src::recycleBin::recycleBin_st;
