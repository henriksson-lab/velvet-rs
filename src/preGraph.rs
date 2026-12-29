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

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::allocArray::{
    allocArrayAllocate, allocArrayFree, destroyAllocArray, newAllocArray,
};
#[cfg(feature = "openmp")]
#[allow(unused_imports)]
use crate::src::allocArray::{
    allocArrayArrayAllocate, allocArrayArrayFree, destroyAllocArrayArray, newAllocArrayArray,
};
#[allow(unused_imports)]
use crate::src::kmer::{copyKmers, popNucleotide, pushNucleotide};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3, reallocOrExit4};

pub type C2RustUnnamed = c_uint;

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

pub type Codon = c_uchar;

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
    pub wordLength: c_int,
    pub double_strand: boolean,
    /// One bit per preNode stored as the reverse complement of its sequence,
    /// see `flipPreNode_pg`. Null unless the graph is strand specific.
    pub flippedPreNodes: *mut c_uchar,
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

pub const NULL_IDX: c_int = 0;

pub const EOF: c_int = -(1);

pub const ADENINE: c_int = 0;

pub const CYTOSINE: c_int = 1;

pub const GUANINE: c_int = 2;

pub const THYMINE: c_int = 3;

static mut preArcMemory: *mut AllocArray = ::core::ptr::null::<AllocArray>() as *mut AllocArray;

#[inline]
unsafe fn PREARC_I2P(mut idx: ArrayIdx) -> *mut PreArc {
    if idx != NULL_IDX as ArrayIdx {
        return PREARC_FI2P(idx);
    }
    return ::core::ptr::null_mut::<PreArc>();
}

#[inline]
unsafe fn PREARC_FI2P(mut idx: ArrayIdx) -> *mut PreArc {
    let i: ArrayIdx = idx.wrapping_sub(1 as ArrayIdx);
    let blockIdx: ArrayIdx = (i as size_t).wrapping_div((*preArcMemory).maxElements) as ArrayIdx;
    let elementIdx: ArrayIdx = (i as size_t).wrapping_rem((*preArcMemory).maxElements) as ArrayIdx;
    return (*(*preArcMemory).blocks.offset(blockIdx as isize) as *mut PreArc)
        .offset(elementIdx as isize) as *mut PreArc;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn allocatePreArc_pg() -> PreArcI {
    if preArcMemory.is_null() {
        preArcMemory = newAllocArray(
            size_of::<PreArc>() as size_t,
            c"PreArc".as_ptr() as *mut c_char,
        );
    }
    return allocArrayAllocate(preArcMemory) as PreArcI;
}

#[cfg(feature = "openmp")]
pub unsafe fn allocatePreArc_pg() -> PreArcI {
    return allocArrayArrayAllocate(preArcMemory) as PreArcI;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn deallocatePreArc_pg(mut preArc: PreArcI) {
    allocArrayFree(preArcMemory, preArc as ArrayIdx);
}

#[cfg(feature = "openmp")]
pub unsafe fn deallocatePreArc_pg(mut preArc: PreArcI) {
    allocArrayArrayFree(preArcMemory, preArc as ArrayIdx);
}

pub unsafe fn getPreNodeLength_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) -> Coordinate {
    let mut ID: IDnum = preNodeID;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    return (*(*preGraph).preNodes.offset(ID as isize)).length as Coordinate;
}

pub unsafe fn preNodeCount_pg(mut preGraph: *mut PreGraph) -> IDnum {
    return (*preGraph).preNodeCount;
}

pub unsafe fn sequenceCount_pg(mut preGraph: *mut PreGraph) -> IDnum {
    return (*preGraph).sequenceCount;
}

pub unsafe fn getPreArcBetweenPreNodes_pg(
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

unsafe fn addPreArcToPreNode_pg(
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
        (*preArcVal).nextLeft = preArcPtr.read_unaligned();
        preArcPtr.write_unaligned(preArc);
    }
    if preNodeID == (*preArcVal).preNodeIDRight {
        (*preArcVal).nextRight = preArcPtr.read_unaligned();
        preArcPtr.write_unaligned(preArc);
    }
}

pub unsafe fn createPreArc_pg(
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
    (*preArcVal).multiplicity = 1 as IDnum;
    addPreArcToPreNode_pg(preArc, originPreNodeID, preGraph);
    if destinationPreNodeID == -originPreNodeID {
        (*preArcVal).multiplicity += 1;
        return preArc;
    }
    addPreArcToPreNode_pg(preArc, -destinationPreNodeID, preGraph);
    return preArc;
}

pub unsafe fn createAnalogousPreArc_pg(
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

unsafe fn setNextPreArc_pg(mut preArc: PreArcI, mut preNodeID: IDnum, mut nextPreArc: PreArcI) {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        (*preArcVal).nextLeft = nextPreArc;
    }
    if preNodeID == (*preArcVal).preNodeIDRight {
        (*preArcVal).nextRight = nextPreArc;
    }
}

pub unsafe fn removePreArcFromList_pg(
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
    if preArcPtr.read_unaligned() == preArc {
        preArcPtr.write_unaligned(getNextPreArc_pg(preArc, preNodeID));
        return;
    }
    tempPreArc = preArcPtr.read_unaligned();
    while tempPreArc != NULL_IDX as PreArcI {
        if getNextPreArc_pg(tempPreArc, preNodeID) == preArc {
            setNextPreArc_pg(tempPreArc, preNodeID, getNextPreArc_pg(preArc, preNodeID));
        }
        tempPreArc = getNextPreArc_pg(tempPreArc, preNodeID);
    }
}

pub unsafe fn destroyPreArc_pg(mut preArc: PreArcI, mut preGraph: *mut PreGraph) {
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

pub unsafe fn destroyPreNode_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) {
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
        index = 0 as IDnum;
        while index < *(*preGraph).nodeReferenceMarkerCounts.offset(ID as isize) {
            preMarker = (*(*preGraph).nodeReferenceMarkers.offset(ID as isize))
                .offset(index as isize) as *mut PreMarker;
            if !(*preMarker).previous.is_null() {
                (*(*preMarker).previous).next = ::core::ptr::null_mut::<PreMarker>();
            }
            if !(*preMarker).next.is_null() {
                (*(*preMarker).next).previous = ::core::ptr::null_mut::<PreMarker>();
            }
            (*preMarker).preNodeID = 0 as IDnum;
            (*preMarker).referenceID = 0 as IDnum;
            index += 1;
        }
        if !(*(*preGraph).nodeReferenceMarkers.offset(ID as isize)).is_null() {
            free(*(*preGraph).nodeReferenceMarkers.offset(ID as isize) as *mut c_void);
        }
        let ref mut fresh6 = *(*preGraph).nodeReferenceMarkers.offset(ID as isize);
        *fresh6 = ::core::ptr::null_mut::<PreMarker>();
        *(*preGraph).nodeReferenceMarkerCounts.offset(ID as isize) = 0 as IDnum;
    }
    free((*preNode).descriptor as *mut c_void);
    (*preNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn destroyPreGraph_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut preNode: *mut PreNode = (*preGraph).preNodes.offset(1 as isize) as *mut PreNode;
    index = 1 as IDnum;
    while index <= (*preGraph).preNodeCount {
        free((*preNode).descriptor as *mut c_void);
        preNode = preNode.offset(1);
        index += 1;
    }
    destroyAllocArray(preArcMemory);
    preArcMemory = ::core::ptr::null_mut::<AllocArray>();
    free((*preGraph).preNodes as *mut c_void);
    if !(*preGraph).nodeReferenceMarkerCounts.is_null() {
        index = 1 as IDnum;
        while index <= (*preGraph).preNodeCount {
            free(*(*preGraph).nodeReferenceMarkers.offset(index as isize) as *mut c_void);
            index += 1;
        }
        free((*preGraph).nodeReferenceMarkerCounts as *mut c_void);
        free((*preGraph).nodeReferenceMarkers as *mut c_void);
    }
    free(preGraph as *mut c_void);
}

#[cfg(feature = "openmp")]
pub unsafe fn destroyPreGraph_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut preNode: *mut PreNode = (*preGraph).preNodes.offset(1 as isize) as *mut PreNode;
    index = 1 as IDnum;
    while index <= (*preGraph).preNodeCount {
        free((*preNode).descriptor as *mut c_void);
        preNode = preNode.offset(1);
        index += 1;
    }
    destroyAllocArrayArray(preArcMemory);
    preArcMemory = ::core::ptr::null_mut::<AllocArray>();
    free((*preGraph).preNodes as *mut c_void);
    if !(*preGraph).nodeReferenceMarkerCounts.is_null() {
        index = 1 as IDnum;
        while index <= (*preGraph).preNodeCount {
            free(*(*preGraph).nodeReferenceMarkers.offset(index as isize) as *mut c_void);
            index += 1;
        }
        free((*preGraph).nodeReferenceMarkerCounts as *mut c_void);
        free((*preGraph).nodeReferenceMarkers as *mut c_void);
    }
    free(preGraph as *mut c_void);
}

unsafe fn getNucleotideInDescriptor_pg(
    mut descriptor: *mut Descriptor,
    mut i: Coordinate,
) -> Nucleotide {
    let mut fourMer: *mut Descriptor = descriptor.offset((i / 4 as Coordinate) as isize);
    match i % 4 as Coordinate {
        0 => {
            return (*fourMer as c_int & 3) as Nucleotide;
        }
        1 => {
            return ((*fourMer as c_int & 12) >> 2) as Nucleotide;
        }
        2 => {
            return ((*fourMer as c_int & 48) >> 4) as Nucleotide;
        }
        3 => {
            return ((*fourMer as c_int & 192) >> 6) as Nucleotide;
        }
        _ => {}
    }
    return 0 as Nucleotide;
}

pub unsafe fn getPreNodeInPreGraph_pg(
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

pub unsafe fn getPreArc_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) -> PreArcI {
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

pub unsafe fn getNextPreArc_pg(mut preArc: PreArcI, mut preNodeID: IDnum) -> PreArcI {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        return (*preArcVal).nextLeft;
    } else {
        return (*preArcVal).nextRight;
    };
}

pub unsafe fn getMultiplicity_pg(mut preArc: PreArcI) -> IDnum {
    if preArc == NULL_IDX as PreArcI {
        return 0 as IDnum;
    }
    return (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity;
}

pub unsafe fn getOtherEnd_pg(mut preArc: PreArcI, mut preNodeID: IDnum) -> IDnum {
    let mut preArcVal: *mut PreArc = ::core::ptr::null_mut::<PreArc>();
    preArcVal = PREARC_FI2P(preArc as ArrayIdx);
    if preNodeID == (*preArcVal).preNodeIDLeft {
        return (*preArcVal).preNodeIDRight;
    } else {
        return (*preArcVal).preNodeIDLeft;
    };
}

pub unsafe fn getDestination_pg(mut preArc: PreArcI, mut preNodeID: IDnum) -> IDnum {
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

unsafe fn writeNucleotideInDescriptor_pg(
    mut nucleotide: Nucleotide,
    mut descriptor: *mut Descriptor,
    mut i: Coordinate,
) {
    let mut fourMer: *mut Descriptor = descriptor.offset((i / 4 as Coordinate) as isize);
    match i % 4 as Coordinate {
        3 => {
            *fourMer = (*fourMer as c_int & 63) as Descriptor;
            *fourMer = (*fourMer as c_int + ((nucleotide as c_int) << 6 as c_int)) as Descriptor;
            return;
        }
        2 => {
            *fourMer = (*fourMer as c_int & 207) as Descriptor;
            *fourMer = (*fourMer as c_int + ((nucleotide as c_int) << 4 as c_int)) as Descriptor;
            return;
        }
        1 => {
            *fourMer = (*fourMer as c_int & 243) as Descriptor;
            *fourMer = (*fourMer as c_int + ((nucleotide as c_int) << 2 as c_int)) as Descriptor;
            return;
        }
        0 => {
            *fourMer = (*fourMer as c_int & 252) as Descriptor;
            *fourMer = (*fourMer as c_int + nucleotide as c_int) as Descriptor;
        }
        _ => {}
    };
}

#[inline]
unsafe fn mergeDescriptors_pg(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut wordLength: c_int,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0 as Descriptor;
    let mut readOffset: c_int = 0;
    let mut writeOffset: c_int = 0;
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
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while (index as size_t) < arrayLength {
        *new.offset(index as isize) = 0 as Descriptor;
        index += 1;
    }
    readPtr = descr;
    writePtr = new;
    writeOffset = 0;
    index = 0 as Coordinate;
    while index < destinationLength + wordLength as Coordinate - 1 as Coordinate {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        if writeOffset == 0 {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as c_int + ((readCopy as c_int & 3) << 6 as c_int)) as Descriptor;
        readCopy = (readCopy as c_int >> 2) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            readPtr = readPtr.offset(1);
            writeOffset = 0;
        }
        index += 1;
    }
    readPtr = copy.offset(((wordLength - 1) / 4) as isize) as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = (wordLength - 1) % 4;
    readCopy = (readCopy as c_int >> readOffset * 2) as Descriptor;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        if readOffset == 0 {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as c_int + ((readCopy as c_int & 3) << 6 as c_int)) as Descriptor;
        readCopy = (readCopy as c_int >> 2) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            writeOffset = 0;
        }
        readOffset += 1;
        if readOffset == 4 {
            readPtr = readPtr.offset(1);
            readOffset = 0;
        }
        index += 1;
    }
    if writeOffset != 0 {
        while writeOffset != 4 {
            *writePtr = (*writePtr as c_int >> 2) as Descriptor;
            writeOffset += 1;
        }
    }
    return new;
}

#[inline]
unsafe fn mergeDescriptorsH2H_pg(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut wordLength: c_int,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0;
    let mut readOffset: c_int = 0;
    let mut writeOffset: c_int = 0;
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
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while (index as size_t) < arrayLength {
        *new.offset(index as isize) = 0 as Descriptor;
        index += 1;
    }
    readPtr = descr;
    readCopy = *readPtr;
    writePtr = new;
    writeOffset = 0;
    readOffset = 0;
    index = 0 as Coordinate;
    while index < destinationLength + wordLength as Coordinate - 1 as Coordinate {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        if writeOffset == 0 {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as c_int + ((readCopy as c_int & 3) << 6 as c_int)) as Descriptor;
        readCopy = (readCopy as c_int >> 2) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            readPtr = readPtr.offset(1);
            writeOffset = 0;
        }
        index += 1;
    }
    readPtr = copy.offset(((sourceLength - 1 as Coordinate) / 4 as Coordinate) as isize)
        as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = ((sourceLength - 1 as Coordinate) % 4 as Coordinate) as c_int;
    readCopy = ((readCopy as c_int) << (3 as c_int - readOffset) * 2 as c_int) as Descriptor;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        if readOffset == 3 {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as c_int
            + (if cfg!(feature = "color") {
                readCopy & 192
            } else {
                192 - (readCopy & 192)
            }) as c_int) as Descriptor;
        readCopy = ((readCopy as c_int) << 2 as c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            writeOffset = 0;
        }
        readOffset -= 1;
        if readOffset == -(1) {
            readPtr = readPtr.offset(-1);
            readOffset = 3;
        }
        index += 1;
    }
    if writeOffset != 0 {
        while writeOffset != 4 {
            *writePtr = (*writePtr as c_int >> 2) as Descriptor;
            writeOffset += 1;
        }
    }
    return new;
}

#[inline]
unsafe fn mergeDescriptorsF2F_pg(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut wordLength: c_int,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0;
    let mut readOffset: c_int = 0;
    let mut writeOffset: c_int = 0;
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
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while (index as size_t) < arrayLength {
        *new.offset(index as isize) = 0 as Descriptor;
        index += 1;
    }
    writePtr = new;
    writeOffset = 0;
    readPtr = copy.offset(
        ((sourceLength + wordLength as Coordinate - 2 as Coordinate) / 4 as Coordinate) as isize,
    ) as *mut Descriptor;
    readCopy = *readPtr;
    readOffset =
        ((sourceLength + wordLength as Coordinate - 2 as Coordinate) % 4 as Coordinate) as c_int;
    readCopy = ((readCopy as c_int) << (3 as c_int - readOffset) * 2 as c_int) as Descriptor;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        if readOffset == 3 {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as c_int
            + (if cfg!(feature = "color") {
                readCopy & 192
            } else {
                192 - (readCopy & 192)
            }) as c_int) as Descriptor;
        readCopy = ((readCopy as c_int) << 2 as c_int) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            writeOffset = 0;
        }
        readOffset -= 1;
        if readOffset == -(1) {
            readPtr = readPtr.offset(-1);
            readOffset = 3;
        }
        index += 1;
    }
    readPtr = descr;
    readCopy = *readPtr;
    readOffset = 0;
    index = 0 as Coordinate;
    while index < destinationLength + wordLength as Coordinate - 1 as Coordinate {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        if readOffset == 0 {
            readCopy = *readPtr;
        }
        *writePtr = (*writePtr as c_int + ((readCopy as c_int & 3) << 6 as c_int)) as Descriptor;
        readCopy = (readCopy as c_int >> 2) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            writeOffset = 0;
        }
        readOffset += 1;
        if readOffset == 4 {
            readPtr = readPtr.offset(1);
            readOffset = 0;
        }
        index += 1;
    }
    if writeOffset != 0 {
        while writeOffset != 4 {
            *writePtr = (*writePtr as c_int >> 2) as Descriptor;
            writeOffset += 1;
        }
    }
    return new;
}

pub unsafe fn setMultiplicity_pg(mut preArc: PreArcI, mut mult: IDnum) {
    (*PREARC_FI2P(preArc as ArrayIdx)).multiplicity = mult;
}

unsafe fn updatePreArcData_pg(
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

pub unsafe fn renumberPreNodes_pg(mut preGraph: *mut PreGraph) {
    let mut preNodeIndex: IDnum = 0;
    let mut currentPreNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut destinationPreNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut counter: IDnum = 0 as IDnum;
    let mut preNodes: IDnum = (*preGraph).preNodeCount;
    let mut newIndex: IDnum = 0;
    let mut preMarkerIndex: IDnum = 0;
    let mut preMarker: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut preArc: PreArcI = 0;
    velvetLog!(c"Renumbering preNodes\n".as_ptr());
    velvetLog!(
        c"Initial preNode count %li\n".as_ptr(),
        (*preGraph).preNodeCount as c_long,
    );
    preNodeIndex = 1 as IDnum;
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
                preMarkerIndex = 0 as IDnum;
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
        (*preGraph).preNodes as *mut c_void,
        ((*preGraph).preNodeCount + 1 as IDnum) as size_t,
        size_of::<PreNode>() as size_t,
        c"PreNode".as_ptr(),
    ) as *mut PreNode;
    velvetLog!(c"Destroyed %li preNodes\n".as_ptr(), counter as c_long,);
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn emptyPreGraph_pg(
    mut sequenceCount: IDnum,
    mut referenceCount: IDnum,
    mut wordLength: c_int,
    mut double_strand: boolean,
) -> *mut PreGraph {
    let mut newPreGraph: *mut PreGraph = mallocOrExit3(
        1 as size_t,
        size_of::<PreGraph>() as size_t,
        c"PreGraph".as_ptr(),
    ) as *mut PreGraph;
    (*newPreGraph).sequenceCount = sequenceCount;
    (*newPreGraph).wordLength = wordLength;
    (*newPreGraph).preNodeCount = 0 as IDnum;
    (*newPreGraph).double_strand = double_strand;
    (*newPreGraph).referenceCount = referenceCount;
    (*newPreGraph).preNodes = ::core::ptr::null_mut::<PreNode>();
    (*newPreGraph).nodeReferenceMarkerCounts = ::core::ptr::null_mut::<IDnum>();
    (*newPreGraph).nodeReferenceMarkers = ::core::ptr::null_mut::<*mut PreMarker>();
    (*newPreGraph).flippedPreNodes = ::core::ptr::null_mut::<c_uchar>();
    return newPreGraph;
}

#[cfg(feature = "openmp")]
pub unsafe fn emptyPreGraph_pg(
    mut sequenceCount: IDnum,
    mut referenceCount: IDnum,
    mut wordLength: c_int,
    mut double_strand: boolean,
) -> *mut PreGraph {
    let mut newPreGraph: *mut PreGraph = mallocOrExit3(
        1 as size_t,
        size_of::<PreGraph>() as size_t,
        c"PreGraph".as_ptr(),
    ) as *mut PreGraph;
    (*newPreGraph).sequenceCount = sequenceCount;
    (*newPreGraph).wordLength = wordLength;
    (*newPreGraph).preNodeCount = 0 as IDnum;
    (*newPreGraph).double_strand = double_strand;
    (*newPreGraph).referenceCount = referenceCount;
    (*newPreGraph).preNodes = ::core::ptr::null_mut::<PreNode>();
    (*newPreGraph).nodeReferenceMarkerCounts = ::core::ptr::null_mut::<IDnum>();
    (*newPreGraph).nodeReferenceMarkers = ::core::ptr::null_mut::<*mut PreMarker>();
    (*newPreGraph).flippedPreNodes = ::core::ptr::null_mut::<c_uchar>();
    preArcMemory = newAllocArrayArray(
        omp_get_max_threads() as c_uint,
        size_of::<PreArc>() as size_t,
        c"PreArc".as_ptr() as *mut c_char,
    );
    return newPreGraph;
}

/// Next letter of the current sequence of a Sequences file.
#[inline]
pub unsafe fn readNextLetter_pg(mut file: *mut FILE) -> c_int {
    let mut letter: c_int = getc(file);
    while !isalpha(letter) {
        if letter == '>' as i32 || letter == EOF {
            exitErrorf!(
                EXIT_FAILURE,
                0,
                c"Sequence shorter than expected: are you sure your Sequences and Roadmaps files come from the same source?".as_ptr(),
            );
        }
        letter = getc(file);
    }
    return letter;
}

unsafe fn newDescriptor_pg(
    mut length: Coordinate,
    mut seqReadInfo: *mut SequencesReader,
    mut initialKmer: *mut Kmer,
    mut wordLength: c_int,
) -> *mut Descriptor {
    let mut letter: c_int = 0;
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
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    copyKmers(&raw mut kmerCopy, initialKmer);
    index = (wordLength - 2) as Coordinate;
    while index >= 0 as Coordinate {
        writeNucleotideInDescriptor_pg(popNucleotide(&raw mut kmerCopy), res, index);
        index -= 1;
    }
    index = (wordLength - 1) as Coordinate;
    while index < totalLength {
        if (*seqReadInfo).m_bIsBinary != 0 {
            letter = **(*seqReadInfo).m_ppCurrString as c_int;
            *(*seqReadInfo).m_ppCurrString = (*(*seqReadInfo).m_ppCurrString).offset(1 as isize);
        } else {
            letter = readNextLetter_pg((*seqReadInfo).m_pFile);
        }
        match letter {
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
                abort();
            }
        }
        writeNucleotideInDescriptor_pg(nucleotide, res, index);
        pushNucleotide(initialKmer, nucleotide);
        index += 1;
    }
    return res;
}

pub unsafe fn allocatePreNodeSpace_pg(mut preGraph: *mut PreGraph, mut preNodeCount: IDnum) {
    (*preGraph).preNodes = callocOrExit3(
        (preNodeCount + 1 as IDnum) as size_t,
        size_of::<PreNode>() as size_t,
        c"PreNode".as_ptr(),
    ) as *mut PreNode;
    (*preGraph).preNodeCount = preNodeCount;
    if (*preGraph).double_strand == 0 {
        (*preGraph).flippedPreNodes = callocOrExit3(
            preNodeCount as size_t / 8 + 1,
            size_of::<c_uchar>() as size_t,
            c"unsigned char".as_ptr(),
        ) as *mut c_uchar;
    }
}

/// Reverse complements a preNode. In a strand specific graph all preNodes must
/// be on the strand of the first reads, but those made from the second read of
/// a pair are not: k-mers would later be searched on the wrong strand.
pub unsafe fn flipPreNode_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) {
    let mut length: Coordinate = getPreNodeLength_pg(preNodeID, preGraph);
    let mut totalLength: Coordinate =
        length + getWordLength_pg(preGraph) as Coordinate - 1 as Coordinate;
    let mut descr: *mut Descriptor = callocOrExit3(
        (totalLength as size_t).div_ceil(4),
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    let mut ptr: *mut Descriptor = descr;
    let mut writeOffset: c_int = 0;
    appendDescriptors_pg(
        &raw mut ptr,
        &raw mut writeOffset,
        -preNodeID,
        preGraph,
        true_0 as boolean,
    );
    if writeOffset != 0 {
        *ptr = (*ptr as c_int >> ((4 - writeOffset) * 2)) as Descriptor;
    }
    setPreNodeDescriptor_pg(descr, length, preNodeID, preGraph);
    *(*preGraph).flippedPreNodes.offset((preNodeID / 8) as isize) |= 1 << (preNodeID & 7);
}

/// ID under which to connect a preNode crossed in the direction of `preNodeID`.
pub unsafe fn orientedPreNodeID_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) -> IDnum {
    let mut ID: IDnum = preNodeID.abs();
    if !(*preGraph).flippedPreNodes.is_null()
        && *(*preGraph).flippedPreNodes.offset((ID / 8) as isize) & 1 << (ID & 7) != 0
    {
        return -preNodeID;
    }
    return preNodeID;
}

pub unsafe fn allocatePreMarkerCountSpace_pg(mut preGraph: *mut PreGraph) {
    (*preGraph).nodeReferenceMarkerCounts = callocOrExit3(
        ((*preGraph).preNodeCount + 1 as IDnum) as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    (*preGraph).nodeReferenceMarkers = callocOrExit3(
        ((*preGraph).preNodeCount + 1 as IDnum) as size_t,
        size_of::<*mut PreMarker>() as size_t,
        c"PreMarker *".as_ptr(),
    ) as *mut *mut PreMarker;
}

pub unsafe fn incrementNodeReferenceMarkerCount_pg(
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

pub unsafe fn allocatePreMarkerSpace_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    if (*preGraph).nodeReferenceMarkers.is_null() {
        return;
    }
    index = 1 as IDnum;
    while index <= (*preGraph).preNodeCount {
        if *(*preGraph).nodeReferenceMarkerCounts.offset(index as isize) != 0 {
            let ref mut fresh8 = *(*preGraph).nodeReferenceMarkers.offset(index as isize);
            *fresh8 = callocOrExit3(
                *(*preGraph).nodeReferenceMarkerCounts.offset(index as isize) as size_t,
                size_of::<PreMarker>() as size_t,
                c"PreMarker".as_ptr(),
            ) as *mut PreMarker;
        } else {
            let ref mut fresh9 = *(*preGraph).nodeReferenceMarkers.offset(index as isize);
            *fresh9 = ::core::ptr::null_mut::<PreMarker>();
        }
        *(*preGraph).nodeReferenceMarkerCounts.offset(index as isize) = 0 as IDnum;
        index += 1;
    }
}

pub unsafe fn addPreMarker_pg(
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
    (*preMarker).preNodeStart = 0 as IDnum;
    (*preMarker).preNodeID = nodeID;
    (*preMarker).referenceID = seqID;
    *start = (*start as c_long + (*preMarker).length as c_long) as Coordinate;
    return preMarker;
}

pub unsafe fn addPreNodeToPreGraph_pg(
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

unsafe fn exportPreNode_pg(
    mut outfile: *mut FILE,
    mut preNode: *mut PreNode,
    mut ID: IDnum,
    mut wordLength: c_int,
) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if preNode.is_null() {
        return;
    }
    velvetFprintf!(
        outfile,
        c"NODE\t%ld\t%lld\n".as_ptr(),
        ID as c_long,
        (*preNode).length as c_longlong,
    );
    if (*preNode).length == 0 as IDnum {
        velvetFprintf!(outfile, c"\n".as_ptr());
        return;
    }
    index = 0 as Coordinate;
    while index < ((*preNode).length + wordLength as IDnum - 1 as IDnum) as Coordinate {
        nucleotide = getNucleotideInDescriptor_pg((*preNode).descriptor, index);
        match nucleotide as c_int {
            ADENINE => {
                velvetFprintf!(outfile, c"A".as_ptr());
            }
            CYTOSINE => {
                velvetFprintf!(outfile, c"C".as_ptr());
            }
            GUANINE => {
                velvetFprintf!(outfile, c"G".as_ptr());
            }
            THYMINE => {
                velvetFprintf!(outfile, c"T".as_ptr());
            }
            _ => {}
        }
        index += 1;
    }
    velvetFprintf!(outfile, c"\n".as_ptr());
}

unsafe fn exportPreMarker(mut outfile: *mut FILE, mut preMarker: *mut PreMarker) {
    velvetFprintf!(
        outfile,
        c"%li\t%lli\t%lli\t%lli\n".as_ptr(),
        (*preMarker).preNodeID as c_long,
        (*preMarker).preNodeStart as c_longlong,
        (*preMarker).referenceStart as c_longlong,
        (*preMarker).length as c_longlong,
    );
}

unsafe fn exportPreReference_pg(
    mut outfile: *mut FILE,
    mut refIndex: IDnum,
    mut preGraph: *mut PreGraph,
) {
    let mut preMarker: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
    let mut nodeID: IDnum = 0;
    let mut index: IDnum = 0;
    velvetFprintf!(outfile, c"SEQ\t%li\n".as_ptr(), refIndex as c_long,);
    nodeID = 1 as IDnum;
    while nodeID <= (*preGraph).preNodeCount {
        index = 0 as IDnum;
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

pub unsafe fn exportPreGraph_pg(mut filename: *mut c_char, mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut wordLength: c_int = getWordLength_pg(preGraph);
    if preGraph.is_null() {
        return;
    }
    outfile = fopen(filename, c"w".as_ptr());
    if outfile.is_null() {
        velvetLog!(c"Couldn't open file, sorry\n".as_ptr());
        return;
    } else {
        velvetLog!(c"Writing into pregraph file %s...\n".as_ptr(), filename,);
    }
    velvetFprintf!(
        outfile,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        (*preGraph).preNodeCount as c_long,
        (*preGraph).sequenceCount as c_long,
        (*preGraph).wordLength,
        (*preGraph).double_strand as c_short as c_int,
    );
    index = 1 as IDnum;
    while index <= (*preGraph).preNodeCount {
        preNode = getPreNodeInPreGraph_pg(preGraph, index);
        exportPreNode_pg(outfile, preNode, index, wordLength);
        index += 1;
    }
    index = 1 as IDnum;
    while index <= (*preGraph).referenceCount {
        exportPreReference_pg(outfile, index, preGraph);
        index += 1;
    }
    fclose(outfile);
}

pub unsafe fn getWordLength_pg(mut preGraph: *mut PreGraph) -> c_int {
    return (*preGraph).wordLength;
}

pub unsafe fn hasSinglePreArc_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) -> boolean {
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
        && getNextPreArc_pg(preArc, preNodeID) == NULL_IDX as PreArcI) as c_int
        as boolean;
}

pub unsafe fn simplePreArcCount_pg(mut preNodeID: IDnum, mut preGraph: *mut PreGraph) -> c_int {
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut preArc: PreArcI = 0;
    let mut count: c_int = 0;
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

pub unsafe fn isLoop_pg(mut preArc: PreArcI) -> boolean {
    let mut preArcVal: *mut PreArc = PREARC_FI2P(preArc as ArrayIdx);
    return ((*preArcVal).preNodeIDLeft == (*preArcVal).preNodeIDRight
        || (*preArcVal).preNodeIDLeft == -(*preArcVal).preNodeIDRight) as c_int
        as boolean;
}

pub unsafe fn setPreNodeDescriptor_pg(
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
    free((*preNode).descriptor as *mut c_void);
    (*preNode).descriptor = descr;
    (*preNode).length = length as IDnum;
}

unsafe fn appendPositiveDescriptor_pg(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut c_int,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
    mut initial: boolean,
) {
    let mut preNode: *mut PreNode = getPreNodeInPreGraph_pg(preGraph, preNodeID);
    let mut readPtr: *mut Descriptor = (*preNode).descriptor;
    let mut readCopy: Descriptor = 0;
    let mut wordLength: c_int = getWordLength_pg(preGraph);
    let mut length: Coordinate = (*preNode).length as Coordinate;
    let mut index: Coordinate = 0;
    let mut readOffset: c_int = 0;
    if initial != 0 {
        index = 0 as Coordinate;
        readPtr = (*preNode).descriptor;
        readCopy = *readPtr;
        readOffset = 0;
    } else {
        index = (wordLength - 1) as Coordinate;
        readPtr = (*preNode)
            .descriptor
            .offset(((wordLength - 1) / 4) as isize) as *mut Descriptor;
        readCopy = *readPtr;
        readOffset = (wordLength - 1) % 4;
        readCopy = (readCopy as c_int >> readOffset * 2) as Descriptor;
    }
    while index < length + wordLength as Coordinate - 1 as Coordinate {
        **writePtr = (**writePtr as c_int >> 2) as Descriptor;
        if readOffset == 0 {
            readCopy = *readPtr;
        }
        **writePtr = (**writePtr as c_int + ((readCopy as c_int & 3) << 6 as c_int)) as Descriptor;
        readCopy = (readCopy as c_int >> 2) as Descriptor;
        *writeOffset += 1;
        if *writeOffset == 4 {
            *writePtr = (*writePtr).offset(1);
            *writeOffset = 0;
        }
        readOffset += 1;
        if readOffset == 4 {
            readPtr = readPtr.offset(1);
            readOffset = 0;
        }
        index += 1;
    }
}

unsafe fn appendNegativeDescriptor_pg(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut c_int,
    mut preNodeID: IDnum,
    mut preGraph: *mut PreGraph,
    mut initial: boolean,
) {
    let mut preNode: *mut PreNode = getPreNodeInPreGraph_pg(preGraph, preNodeID);
    let mut readPtr: *mut Descriptor = (*preNode).descriptor;
    let mut readCopy: Descriptor = 0;
    let mut wordLength: c_int = getWordLength_pg(preGraph);
    let mut length: Coordinate = (*preNode).length as Coordinate;
    let mut index: Coordinate = 0;
    let mut readOffset: c_int = 0;
    if initial != 0 {
        length = (length as c_long + (wordLength - 1) as c_long) as Coordinate;
    }
    readPtr = (*preNode)
        .descriptor
        .offset(((length - 1 as Coordinate) / 4 as Coordinate) as isize)
        as *mut Descriptor;
    readCopy = *readPtr;
    readOffset = ((length - 1 as Coordinate) % 4 as Coordinate) as c_int;
    readCopy = ((readCopy as c_int) << (3 as c_int - readOffset) * 2 as c_int) as Descriptor;
    index = 0 as Coordinate;
    while index < length {
        **writePtr = (**writePtr as c_int >> 2) as Descriptor;
        if readOffset == 3 {
            readCopy = *readPtr;
        }
        **writePtr = (**writePtr as c_int
            + (if cfg!(feature = "color") {
                readCopy & 192
            } else {
                192 - (readCopy & 192)
            }) as c_int) as Descriptor;
        readCopy = ((readCopy as c_int) << 2 as c_int) as Descriptor;
        *writeOffset += 1;
        if *writeOffset == 4 {
            *writePtr = (*writePtr).offset(1);
            *writeOffset = 0;
        }
        readOffset -= 1;
        if readOffset == -(1) {
            readPtr = readPtr.offset(-1);
            readOffset = 3;
        }
        index += 1;
    }
}

pub unsafe fn appendDescriptors_pg(
    mut start: *mut *mut Descriptor,
    mut writeOffset: *mut c_int,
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

pub unsafe fn referenceMarkersAreActivated_pg(mut preGraph: *mut PreGraph) -> boolean {
    return ((*preGraph).nodeReferenceMarkers != NULL_0 as *mut *mut PreMarker) as c_int as boolean;
}

unsafe fn copyPreMarker(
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
    (*source).referenceID = 0 as IDnum;
    (*source).preNodeID = 0 as IDnum;
    (*source).previous = ::core::ptr::null_mut::<PreMarker>();
    (*source).next = ::core::ptr::null_mut::<PreMarker>();
}

unsafe fn reallocOrExitReferenceMarkers(
    mut preGraph: *mut PreGraph,
    mut preNodeID: IDnum,
    mut length: IDnum,
) -> *mut PreMarker {
    let mut array: *mut PreMarker = callocOrExit3(
        length as size_t,
        size_of::<PreMarker>() as size_t,
        c"PreMarker".as_ptr(),
    ) as *mut PreMarker;
    let mut writer: *mut PreMarker = array;
    let mut reader: *mut PreMarker = *(*preGraph).nodeReferenceMarkers.offset(preNodeID as isize);
    let mut index: IDnum = 0;
    index = 0 as IDnum;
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
    free(*(*preGraph).nodeReferenceMarkers.offset(preNodeID as isize) as *mut c_void);
    return array;
}

unsafe fn concatenateReferenceMarkers_H2T_pg(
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
    index = 0 as IDnum;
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
                    (*next).referenceID = 0 as IDnum;
                    (*next).preNodeID = 0 as IDnum;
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
    index = 0 as IDnum;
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
            size_of::<PreMarker>() as size_t,
            c"PreMarker".as_ptr(),
        ) as *mut PreMarker;
    }
    index = 0 as IDnum;
    while index < countB {
        markerB = (*(*preGraph).nodeReferenceMarkers.offset(preNodeBID as isize))
            .offset(index as isize) as *mut PreMarker;
        if (*markerB).referenceID != 0 {
            let fresh23 = countA;
            countA = countA + 1;
            markerA = (*(*preGraph).nodeReferenceMarkers.offset(preNodeAID as isize))
                .offset(fresh23 as isize) as *mut PreMarker;
            copyPreMarker(markerA, markerB, preNodeAID, preGraph);
            (*markerA).preNodeStart =
                ((*markerA).preNodeStart as c_long + lengthA as c_long) as IDnum;
        }
        index += 1;
    }
    *(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(preNodeAID as isize) = countA;
}

unsafe fn concatenateReferenceMarkers_H2H_pg(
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
    index = 0 as IDnum;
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
            (*next).referenceID = 0 as IDnum;
            (*next).preNodeID = 0 as IDnum;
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
    index = 0 as IDnum;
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
            size_of::<PreMarker>() as size_t,
            c"PreMarker".as_ptr(),
        ) as *mut PreMarker;
    }
    index = 0 as IDnum;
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

unsafe fn concatenateReferenceMarkers_T2T_pg(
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
    index = 0 as IDnum;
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
            (*markerA).preNodeStart =
                ((*markerA).preNodeStart as c_long + lengthB as c_long) as IDnum;
        } else {
            (*next).referenceID = 0 as IDnum;
            (*next).preNodeID = 0 as IDnum;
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
    index = 0 as IDnum;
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
            size_of::<PreMarker>() as size_t,
            c"PreMarker".as_ptr(),
        ) as *mut PreMarker;
    }
    index = 0 as IDnum;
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

unsafe fn concatenateReferenceMarkers_T2H_pg(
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
    index = 0 as IDnum;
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
            (*markerA).preNodeStart =
                ((*markerA).preNodeStart as c_long + lengthB as c_long) as IDnum;
        } else {
            (*next).referenceID = 0 as IDnum;
            (*next).preNodeID = 0 as IDnum;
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
    index = 0 as IDnum;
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
            size_of::<PreMarker>() as size_t,
            c"PreMarker".as_ptr(),
        ) as *mut PreMarker;
    }
    index = 0 as IDnum;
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

pub unsafe fn concatenateReferenceMarkers_pg(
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

pub unsafe fn hasPreMarkers(mut nodeID: IDnum, mut preGraph: *mut PreGraph) -> boolean {
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    return (*(*preGraph)
        .nodeReferenceMarkerCounts
        .offset(nodeID as isize)
        > 0 as IDnum) as c_int as boolean;
}

pub use crate::src::allocArray_h::AllocArray_st;

pub use crate::src::allocArray::AllocArrayFreeElement_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    preArcMemory = ::core::ptr::null::<AllocArray>() as *mut AllocArray;
}
