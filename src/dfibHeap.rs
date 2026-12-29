// Rust translation of Velvet src/dfibHeap.c. See LICENSE.txt and CREDITS.txt.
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

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::dfib::{
    dfh_delete, dfh_deleteheap, dfh_extractmin, dfh_insertkey, dfh_makekeyheap, dfh_replacedata,
    dfh_replacekey, dfibheap_el_getKey,
};

pub use crate::src::globals::boolean;
pub use crate::src::globals::Time;
pub type Node = node_st;
pub type DFibHeap = dfibheap;
pub type DFibHeapNode = dfibheap_el;
pub unsafe fn newDFibHeap() -> *mut DFibHeap {
    let mut dheap: *mut DFibHeap = dfh_makekeyheap();
    if dheap.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Can't allocate DFibHeap".as_ptr(),
        );
    }
    return dheap;
}
pub unsafe fn insertNodeIntoDHeap(
    mut heap: *mut DFibHeap,
    mut key: Time,
    mut node: *mut node_st,
) -> *mut DFibHeapNode {
    let mut res: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    res = dfh_insertkey(heap, key, node as *mut c_void);
    return res;
}
pub unsafe fn replaceKeyInDHeap(
    mut heap: *mut DFibHeap,
    mut node: *mut DFibHeapNode,
    mut newKey: Time,
) -> Time {
    let mut res: Time = 0.;
    res = dfh_replacekey(heap, node, newKey);
    return res;
}
pub unsafe fn removeNextNodeFromDHeap(mut heap: *mut DFibHeap) -> *mut Node {
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    node = dfh_extractmin(heap) as *mut Node;
    return node;
}
pub unsafe fn destroyDHeap(mut heap: *mut DFibHeap) {
    dfh_deleteheap(heap);
}
pub unsafe fn replaceValueInDHeap(mut node: *mut DFibHeapNode, mut newValue: *mut Node) {
    dfh_replacedata(node, newValue as *mut c_void);
}
pub unsafe fn destroyNodeInDHeap(mut node: *mut DFibHeapNode, mut heap: *mut DFibHeap) {
    dfh_delete(heap, node);
}
pub unsafe fn getKey(mut node: *mut DFibHeapNode) -> Time {
    return dfibheap_el_getKey(node);
}

pub use crate::src::dfib::dfibheap;
pub use crate::src::dfib::dfibheap_el;
pub use crate::src::graph::node_st;
