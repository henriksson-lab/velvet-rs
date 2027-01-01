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

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::kmer::{compareKmers, copyKmers};
#[allow(unused_imports)]
use crate::src::recycleBin::{allocatePointer, destroyRecycleBin, newRecycleBin};
#[cfg(feature = "openmp")]
#[allow(unused_imports)]
use crate::src::recycleBin::{destroyRecycleBinArray, getRecycleBinInArray, newRecycleBinArray};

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

pub const CHUNKSIZE: c_int = 10000;

static mut treeMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

#[cfg(feature = "openmp")]
pub unsafe fn initSplayTreeMemory() {
    let mut n: c_int = 0;
    n = omp_get_max_threads();
    crate::omp::critical(|| {
        if treeMemory.is_null() {
            treeMemory =
                newRecycleBinArray(n as c_uint, size_of::<SplayNode>() as size_t, CHUNKSIZE);
        }
    });
}

#[cfg(not(feature = "openmp"))]
unsafe fn allocateSplayNode() -> *mut SplayNode {
    if treeMemory.is_null() {
        treeMemory = newRecycleBin(size_of::<SplayNode>() as size_t, CHUNKSIZE);
    }
    return allocatePointer(treeMemory) as *mut SplayNode;
}

#[cfg(feature = "openmp")]
unsafe fn allocateSplayNode() -> *mut SplayNode {
    return allocatePointer(getRecycleBinInArray(treeMemory, omp_get_thread_num()))
        as *mut SplayNode;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn destroyAllSplayTrees() {
    destroyRecycleBin(treeMemory);
    treeMemory = ::core::ptr::null_mut::<RecycleBin>();
}

#[cfg(feature = "openmp")]
pub unsafe fn destroyAllSplayTrees() {
    destroyRecycleBinArray(treeMemory);
    treeMemory = ::core::ptr::null_mut::<RecycleBin>();
}

unsafe fn SingleRotateWithLeft(mut K2: *mut SplayNode) -> *mut SplayNode {
    let mut K1: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    K1 = (*K2).left as *mut SplayNode;
    (*K2).left = (*K1).right;
    (*K1).right = K2 as *mut splayNode_st;
    return K1;
}

unsafe fn SingleRotateWithRight(mut K1: *mut SplayNode) -> *mut SplayNode {
    let mut K2: *mut SplayNode = ::core::ptr::null_mut::<SplayNode>();
    K2 = (*K1).right as *mut SplayNode;
    (*K1).right = (*K2).left;
    (*K2).left = K1 as *mut splayNode_st;
    return K2;
}

unsafe fn Splay(mut kmer: *mut Kmer, mut T: *mut SplayTree) -> *mut SplayTree {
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
        if compareKmers(kmer, &raw mut (*T).kmer) < 0 {
            if (*T).left.is_null() {
                break;
            }
            if compareKmers(kmer, &raw mut (*(*T).left).kmer) < 0 {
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
            if compareKmers(kmer, &raw mut (*(*T).right).kmer) > 0 {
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

pub unsafe fn findInTree(mut X: *mut Kmer, mut T: *mut *mut SplayTree) -> *mut Kmer {
    *T = Splay(X, *T);
    return &raw mut (**T).kmer;
}

pub unsafe fn insertIntoTree(mut kmer: *mut Kmer, mut T: *mut *mut SplayTree) {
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
    if compareKmers(kmer, &raw mut (**T).kmer) < 0 {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).left = (**T).left;
        (*newNode).right = *T as *mut splayNode_st;
        (**T).left = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
    } else if compareKmers(&raw mut (**T).kmer, kmer) < 0 {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).right = (**T).right;
        (*newNode).left = *T as *mut splayNode_st;
        (**T).right = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
    }
}

pub unsafe fn findOrInsertOccurenceInSplayTree(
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
    if compareKmers(kmer, &raw mut (**T).kmer) < 0 {
        newNode = allocateSplayNode();
        copyKmers(&raw mut (*newNode).kmer, kmer);
        (*newNode).seqID = *seqID;
        (*newNode).position = *position;
        (*newNode).left = (**T).left;
        (*newNode).right = *T as *mut splayNode_st;
        (**T).left = ::core::ptr::null_mut::<splayNode_st>();
        *T = newNode as *mut SplayTree;
        return false_0 as boolean;
    } else if compareKmers(kmer, &raw mut (**T).kmer) > 0 {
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

/// Like `findOrInsertOccurenceInSplayTree`, for sequences that are not taken in order:
/// the k-mer goes to the occurrence that comes first in the input, by sequence and then
/// position. Returns its node, which may still change hands.
#[cfg(feature = "openmp")]
pub(crate) unsafe fn claimOccurenceInSplayTree(
    kmer: *mut Kmer,
    seqID: IDnum,
    position: Coordinate,
    T: *mut *mut SplayTree,
) -> *mut SplayNode {
    let (mut owner, mut ownerPosition) = (seqID, position);
    findOrInsertOccurenceInSplayTree(kmer, &raw mut owner, &raw mut ownerPosition, T);
    // A sequence is hashed from its start, so its own earlier position stays.
    if owner.abs() > seqID.abs() {
        (**T).seqID = seqID;
        (**T).position = position;
    }
    *T
}

pub use crate::src::recycleBin::recycleBin_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    treeMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
}
