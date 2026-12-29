// Rust translation of Velvet src/fibHeap.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::fib::{
    fh_delete, fh_deleteheap, fh_extractmin, fh_insertkey, fh_makekeyheap, fh_minkey,
    fh_replacedata, fh_replacekey,
};

pub use crate::src::globals::boolean;
pub use crate::src::globals::Coordinate;
pub type Node = node_st;
pub type FibHeap = fibheap;
pub type FibHeapNode = fibheap_el;

pub unsafe fn newFibHeap() -> *mut FibHeap {
    let mut heap: *mut FibHeap = fh_makekeyheap();
    if heap.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Can't allocate FibHeap".as_ptr(),
        );
    }
    return heap;
}
pub unsafe fn insertNodeIntoHeap(
    mut heap: *mut FibHeap,
    mut key: Coordinate,
    mut node: *mut node_st,
) -> *mut FibHeapNode {
    return fh_insertkey(heap, key, node as *mut c_void);
}
pub unsafe fn minKeyOfHeap(mut heap: *mut FibHeap) -> Coordinate {
    return fh_minkey(heap);
}
pub unsafe fn replaceKeyInHeap(
    mut heap: *mut FibHeap,
    mut node: *mut FibHeapNode,
    mut newKey: Coordinate,
) -> Coordinate {
    return fh_replacekey(heap, node, newKey);
}
pub unsafe fn removeNextNodeFromHeap(mut heap: *mut FibHeap) -> *mut node_st {
    return fh_extractmin(heap) as *mut node_st;
}
pub unsafe fn destroyHeap(mut heap: *mut FibHeap) {
    fh_deleteheap(heap);
}
pub unsafe fn replaceValueInHeap(mut node: *mut FibHeapNode, mut newValue: *mut Node) {
    fh_replacedata(node, newValue as *mut c_void);
}
pub unsafe fn destroyNodeInHeap(mut node: *mut FibHeapNode, mut heap: *mut FibHeap) {
    fh_delete(heap, node);
}

pub use crate::src::fib::fibheap;
pub use crate::src::fib::fibheap_el;
pub use crate::src::graph::node_st;
