// Rust translation of Velvet src/passageMarker.c. See LICENSE.txt and CREDITS.txt.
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
#[allow(unused_imports)]
use crate::src::graph::{
    getMarker, getNodeID, getNodeLength, getTwinNode, insertPassageMarker, setMarker,
};
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ArrayIdx;

pub type Codon = c_uchar;

pub type TightString = tString_st;

pub type Node = node_st;

pub type Graph = graph_st;

pub type PassageMarkerI = ArrayIdx;

pub type PassageMarkerList = passageList_st;

pub type AllocArrayFreeElement = AllocArrayFreeElement_st;

pub type AllocArray = AllocArray_st;

pub type RecycleBin = recycleBin_st;

pub type PassageMarker = passage_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct passage_st {
    pub node: *mut node_st,
    pub nextInNode: PassageMarkerI,
    pub previousInNode: PassageMarkerI,
    pub twinMarker: PassageMarkerI,
    pub nextInSequence: PassageMarkerI,
    pub start: IDnum,
    pub finishOffset: IDnum,
    pub sequenceID: IDnum,
    pub status: boolean,
}

pub const NULL_IDX: c_int = 0;

static mut markerMemory: *mut AllocArray = ::core::ptr::null::<AllocArray>() as *mut AllocArray;

#[inline]
unsafe fn PM_FI2P(mut idx: ArrayIdx) -> *mut PassageMarker {
    let i: ArrayIdx = idx.wrapping_sub(1 as ArrayIdx);
    let blockIdx: ArrayIdx = (i as size_t).wrapping_div((*markerMemory).maxElements) as ArrayIdx;
    let elementIdx: ArrayIdx = (i as size_t).wrapping_rem((*markerMemory).maxElements) as ArrayIdx;
    return (*(*markerMemory).blocks.offset(blockIdx as isize) as *mut PassageMarker)
        .offset(elementIdx as isize) as *mut PassageMarker;
}

#[inline]
unsafe fn PM_I2P(mut idx: ArrayIdx) -> *mut PassageMarker {
    if idx != NULL_IDX as ArrayIdx {
        return PM_FI2P(idx);
    }
    return ::core::ptr::null_mut::<PassageMarker>();
}

static mut listMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static LISTBLOCKSIZE: c_int = 10000;

pub unsafe fn allocatePassageMarker() -> PassageMarkerI {
    if markerMemory.is_null() {
        markerMemory = newAllocArray(
            size_of::<PassageMarker>() as size_t,
            c"PassageMarker".as_ptr() as *mut c_char,
        );
    }
    return allocArrayAllocate(markerMemory) as PassageMarkerI;
}

unsafe fn deallocatePassageMarker(mut marker: PassageMarkerI) {
    allocArrayFree(markerMemory, marker as ArrayIdx);
}

pub unsafe fn allocatePassageMarkerList() -> *mut PassageMarkerList {
    if listMemory.is_null() {
        listMemory = newRecycleBin(size_of::<PassageMarkerList>() as size_t, LISTBLOCKSIZE);
    }
    return allocatePointer(listMemory) as *mut PassageMarkerList;
}

pub unsafe fn deallocatePassageMarkerList(mut marker: *mut PassageMarkerList) {
    deallocatePointer(listMemory, marker as *mut c_void);
}

pub unsafe fn setNextInSequence(mut previous: PassageMarkerI, mut next: PassageMarkerI) {
    if previous == NULL_IDX as PassageMarkerI {
        return;
    }
    (*PM_FI2P(previous as ArrayIdx)).nextInSequence = next;
}

pub unsafe fn extractPassageMarker(mut marker: PassageMarkerI) {
    let mut twin: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    if (*markerVal).node.is_null() {
        return;
    }
    if (*markerVal).previousInNode == marker {
        setMarker((*markerVal).node as *mut Node, (*markerVal).nextInNode);
    } else {
        setNextInNode((*markerVal).previousInNode, (*markerVal).nextInNode);
    }
    (*markerVal).previousInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).node = ::core::ptr::null_mut::<node_st>();
    twin = PM_FI2P((*markerVal).twinMarker as ArrayIdx);
    (*twin).nextInNode = NULL_IDX as PassageMarkerI;
    (*twin).previousInNode = NULL_IDX as PassageMarkerI;
    (*twin).node = ::core::ptr::null_mut::<node_st>();
}

pub unsafe fn destroyPassageMarker(mut marker: PassageMarkerI) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twin: PassageMarkerI = 0;
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    twin = (*markerVal).twinMarker;
    extractPassageMarker(marker);
    if (*markerVal).nextInSequence != NULL_IDX as PassageMarkerI
        && (*PM_FI2P((*PM_FI2P((*markerVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence
            == twin
    {
        (*PM_FI2P((*PM_FI2P((*markerVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence = NULL_IDX as PassageMarkerI;
    }
    twinVal = PM_FI2P(twin as ArrayIdx);
    if (*twinVal).nextInSequence != NULL_IDX as PassageMarkerI
        && (*PM_FI2P((*PM_FI2P((*twinVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence
            == marker
    {
        (*PM_FI2P((*PM_FI2P((*twinVal).nextInSequence as ArrayIdx)).twinMarker as ArrayIdx))
            .nextInSequence = NULL_IDX as PassageMarkerI;
    }
    deallocatePassageMarker(twin);
    deallocatePassageMarker(marker);
}

pub unsafe fn destroyAllPassageMarkers() {
    if !markerMemory.is_null() {
        destroyAllocArray(markerMemory);
    }
    if !listMemory.is_null() {
        destroyRecycleBin(listMemory);
    }
}

pub unsafe fn setPreviousInSequence(mut previous: PassageMarkerI, mut next: PassageMarkerI) {
    if next == NULL_IDX as PassageMarkerI {
        return;
    } else if previous == NULL_IDX as PassageMarkerI {
        (*PM_FI2P((*PM_FI2P(next as ArrayIdx)).twinMarker as ArrayIdx)).nextInSequence =
            NULL_IDX as PassageMarkerI;
    } else {
        (*PM_FI2P((*PM_FI2P(next as ArrayIdx)).twinMarker as ArrayIdx)).nextInSequence =
            (*PM_FI2P(previous as ArrayIdx)).twinMarker;
    };
}

pub unsafe fn disconnectNextPassageMarker(mut marker: PassageMarkerI, mut graph: *mut Graph) {
    let mut middle: PassageMarkerI = getNextInSequence(marker);
    let mut next: PassageMarkerI = getNextInSequence(middle);
    setPreviousInSequence(marker, next);
    concatenatePassageMarkers(marker, middle);
    setNextInSequence(middle, NULL_IDX as PassageMarkerI);
    setPreviousInSequence(NULL_IDX as PassageMarkerI, middle);
}

pub unsafe fn deleteNextPassageMarker(mut marker: PassageMarkerI, mut graph: *mut Graph) {
    let mut middle: PassageMarkerI = getNextInSequence(marker);
    let mut next: PassageMarkerI = getNextInSequence(middle);
    setPreviousInSequence(marker, next);
    setNextInSequence(marker, next);
    setNextInSequence(middle, NULL_IDX as PassageMarkerI);
    setPreviousInSequence(NULL_IDX as PassageMarkerI, middle);
}

pub unsafe fn getNextInNode(mut marker: PassageMarkerI) -> PassageMarkerI {
    if marker == NULL_IDX as PassageMarkerI {
        return NULL_IDX as PassageMarkerI;
    }
    return (*PM_FI2P(marker as ArrayIdx)).nextInNode;
}

pub unsafe fn setNextInNode(mut marker: PassageMarkerI, mut next: PassageMarkerI) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    if next == marker || next == getTwinMarker(marker) {
        abort();
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    if next == NULL_IDX as PassageMarkerI {
        (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
        (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).nextInNode = NULL_IDX as PassageMarkerI;
    } else {
        let mut nextVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
        if (*markerVal).twinMarker == NULL_IDX as PassageMarkerI {
            velvetLog!(
                c"Dead marker in node %li %li\n".as_ptr(),
                getNodeID(getNode(marker)) as c_long,
                getPassageMarkerSequenceID(marker) as c_long,
            );
            abort();
        }
        nextVal = PM_FI2P(next as ArrayIdx);
        (*markerVal).nextInNode = next;
        (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).nextInNode = (*nextVal).twinMarker;
        (*nextVal).previousInNode = marker;
        (*PM_FI2P((*nextVal).twinMarker as ArrayIdx)).previousInNode = (*markerVal).twinMarker;
    };
}

pub unsafe fn setTopOfTheNode(mut marker: PassageMarkerI) {
    if marker == NULL_IDX as PassageMarkerI {
        return;
    }
    (*PM_FI2P(marker as ArrayIdx)).previousInNode = marker;
}

pub unsafe fn getNextInSequence(mut marker: PassageMarkerI) -> PassageMarkerI {
    if marker != NULL_IDX as PassageMarkerI {
        let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
        markerVal = PM_FI2P(marker as ArrayIdx);
        if (*markerVal).nextInSequence == NULL_IDX as PassageMarkerI {
            return NULL_IDX as PassageMarkerI;
        }
        return (*markerVal).nextInSequence;
    }
    return NULL_IDX as PassageMarkerI;
}

pub unsafe fn getPreviousInSequence(mut marker: PassageMarkerI) -> PassageMarkerI {
    let mut twinVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return NULL_IDX as PassageMarkerI;
    }
    twinVal = PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx);
    if (*twinVal).nextInSequence == NULL_IDX as PassageMarkerI {
        return NULL_IDX as PassageMarkerI;
    }
    return (*PM_FI2P((*twinVal).nextInSequence as ArrayIdx)).twinMarker;
}

pub unsafe fn connectPassageMarkers(
    mut previous: PassageMarkerI,
    mut next: PassageMarkerI,
    mut graph: *mut Graph,
) {
    if previous != NULL_IDX as PassageMarkerI {
        setNextInSequence(previous, next);
    }
    if next != NULL_IDX as PassageMarkerI {
        setPreviousInSequence(previous, next);
    }
}

pub unsafe fn readPassageMarker(mut marker: PassageMarkerI) -> *mut c_char {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut s: *mut c_char = callocOrExit3(
        200 as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    if marker == NULL_IDX as PassageMarkerI {
        return s;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    sprintf!(
        s,
        c"MARKER %ld (%lld -> %lld):".as_ptr(),
        (*markerVal).sequenceID as c_long,
        (*markerVal).start as c_longlong,
        getPassageMarkerFinish(marker) as c_longlong,
    );
    if getPreviousInSequence(marker) == NULL_IDX as PassageMarkerI {
        sprintf!(
            s,
            c"%s START -> %ld".as_ptr(),
            s,
            getNodeID(getNode(marker)) as c_long,
        );
    } else {
        sprintf!(
            s,
            c"%s %ld -> %ld".as_ptr(),
            s,
            getNodeID(getNode(getPreviousInSequence(marker))) as c_long,
            getNodeID(getNode(marker)) as c_long,
        );
    }
    if getNextInSequence(marker) == NULL_IDX as PassageMarkerI {
        sprintf!(s, c"%s -> FINISH".as_ptr(), s,);
    } else {
        sprintf!(
            s,
            c"%s -> %ld ".as_ptr(),
            s,
            getNodeID(getNode(getNextInSequence(marker))) as c_long,
        );
    }
    return s;
}

pub unsafe fn addPassageMarker(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut node: *mut Node,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = allocatePassageMarker();
    let mut twinMarker: PassageMarkerI = allocatePassageMarker();
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinVal = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = sequenceID;
    (*markerVal).start = start as IDnum;
    (*markerVal).node = node as *mut node_st;
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).finishOffset = 0 as IDnum;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).status = false_0 as boolean;
    (*twinVal).sequenceID = -sequenceID;
    (*twinVal).start = (start + getNodeLength(node)) as IDnum;
    (*twinVal).node = getTwinNode(node) as *mut node_st;
    (*twinVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinVal).finishOffset = 0 as IDnum;
    (*twinVal).twinMarker = marker;
    (*twinVal).status = false_0 as boolean;
    setNextInNode(marker, getMarker(node));
    setMarker(node, marker);
    return marker;
}

pub unsafe fn copyPassageMarkerList(mut list: *mut PassageMarkerList) -> *mut PassageMarkerList {
    let mut copy: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut result: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut pointer: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    if list.is_null() {
        return ::core::ptr::null_mut::<PassageMarkerList>();
    }
    pointer = list;
    while !pointer.is_null() {
        copy = allocatePassageMarkerList();
        (*copy).marker = (*pointer).marker;
        (*copy).next = result;
        result = copy;
        pointer = (*pointer).next;
    }
    return result;
}

pub unsafe fn incrementFinishOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    let fresh7 = &raw mut (*PM_FI2P(marker as ArrayIdx)).finishOffset;
    fresh7.write_unaligned((fresh7.read_unaligned() as c_long + offset as c_long) as IDnum);
}

pub unsafe fn incrementStartOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    let fresh6 =
        &raw mut (*PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx)).finishOffset;
    fresh6.write_unaligned((fresh6.read_unaligned() as c_long + offset as c_long) as IDnum);
}

pub unsafe fn getFinishOffset(mut marker: PassageMarkerI) -> Coordinate {
    return (*PM_FI2P(marker as ArrayIdx)).finishOffset as Coordinate;
}

pub unsafe fn setFinishOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    (*PM_FI2P(marker as ArrayIdx)).finishOffset = offset as IDnum;
}

pub unsafe fn getStartOffset(mut marker: PassageMarkerI) -> Coordinate {
    return (*PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx)).finishOffset
        as Coordinate;
}

pub unsafe fn setStartOffset(mut marker: PassageMarkerI, mut offset: Coordinate) {
    (*PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx)).finishOffset =
        offset as IDnum;
}

pub unsafe fn transposePassageMarker(mut marker: PassageMarkerI, mut node: *mut Node) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P((*markerVal).twinMarker as ArrayIdx);
    insertPassageMarker(marker, node);
    (*markerVal).node = node as *mut node_st;
    insertPassageMarker((*markerVal).twinMarker, getTwinNode(node));
    (*twinMarkerVal).node = getTwinNode(node) as *mut node_st;
}

pub unsafe fn getTwinMarker(mut marker: PassageMarkerI) -> PassageMarkerI {
    return (*PM_FI2P(marker as ArrayIdx)).twinMarker;
}

pub unsafe fn getPassageMarkerSequenceID(mut marker: PassageMarkerI) -> IDnum {
    return (*PM_FI2P(marker as ArrayIdx)).sequenceID;
}

pub unsafe fn getAbsolutePassMarkerSeqID(mut marker: PassageMarkerI) -> IDnum {
    let mut ID: IDnum = (*PM_FI2P(marker as ArrayIdx)).sequenceID;
    if ID > 0 as IDnum {
        return ID;
    } else {
        return -ID;
    };
}

pub unsafe fn getNode(mut marker: PassageMarkerI) -> *mut Node {
    if marker == NULL_IDX as PassageMarkerI {
        return ::core::ptr::null_mut::<Node>();
    }
    return (*PM_FI2P(marker as ArrayIdx)).node as *mut Node;
}

pub unsafe fn concatenatePassageMarkers(mut marker: PassageMarkerI, mut next: PassageMarkerI) {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut nextVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI || next == NULL_IDX as PassageMarkerI {
        return;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    nextVal = PM_FI2P(next as ArrayIdx);
    (*markerVal).finishOffset = (*nextVal).finishOffset;
    (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).start =
        (*PM_FI2P((*nextVal).twinMarker as ArrayIdx)).start;
    (*markerVal).nextInSequence = (*nextVal).nextInSequence;
}

pub unsafe fn getPassageMarkerStatus(mut marker: PassageMarkerI) -> boolean {
    return (*PM_FI2P(marker as ArrayIdx)).status;
}

pub unsafe fn setPassageMarkerStatus(mut marker: PassageMarkerI, mut status: boolean) {
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    (*markerVal).status = status;
    (*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).status = status;
}

pub unsafe fn isDestinationToMarker(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    if (*markerVal).nextInSequence == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    return ((*PM_FI2P((*markerVal).nextInSequence as ArrayIdx)).node == node) as c_int as boolean;
}

pub unsafe fn isTerminal(mut marker: PassageMarkerI) -> boolean {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    return ((*markerVal).nextInSequence == NULL_IDX as PassageMarkerI) as c_int as boolean;
}

pub unsafe fn isInitial(mut marker: PassageMarkerI) -> boolean {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    if marker == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    markerVal = PM_FI2P(marker as ArrayIdx);
    if (*markerVal).twinMarker == NULL_IDX as PassageMarkerI {
        velvetLog!(
            c"Unpaired marker seq %ld start %lld node %ld\n".as_ptr(),
            (*markerVal).sequenceID as c_long,
            (*markerVal).start as c_longlong,
            getNodeID((*markerVal).node as *mut Node) as c_long,
        );
        velvetLog!(c"SNAFU\n".as_ptr());
        abort();
    }
    return ((*PM_FI2P((*markerVal).twinMarker as ArrayIdx)).nextInSequence
        == NULL_IDX as PassageMarkerI) as c_int as boolean;
}

pub unsafe fn getPassageMarkerStart(mut marker: PassageMarkerI) -> Coordinate {
    return (*PM_FI2P(marker as ArrayIdx)).start as Coordinate;
}

pub unsafe fn setPassageMarkerStart(mut marker: PassageMarkerI, mut start: Coordinate) {
    (*PM_FI2P(marker as ArrayIdx)).start = start as IDnum;
}

pub unsafe fn getPassageMarkerFinish(mut marker: PassageMarkerI) -> Coordinate {
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    twinMarkerVal = PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx);
    if (*twinMarkerVal).start == -(10 as IDnum) {
        return -(10) as Coordinate;
    }
    return (*twinMarkerVal).start as Coordinate;
}

pub unsafe fn setPassageMarkerFinish(mut marker: PassageMarkerI, mut finish: Coordinate) {
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    twinMarkerVal = PM_FI2P((*PM_FI2P(marker as ArrayIdx)).twinMarker as ArrayIdx);
    if finish == -(10) as Coordinate {
        (*twinMarkerVal).start = -(10) as IDnum;
    }
    (*twinMarkerVal).start = finish as IDnum;
}

pub unsafe fn getPassageMarkerLength(mut marker: PassageMarkerI) -> Coordinate {
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P((*markerVal).twinMarker as ArrayIdx);
    if (*markerVal).start == -(10 as IDnum) || (*twinMarkerVal).start == -(10 as IDnum) {
        return 0 as Coordinate;
    } else if (*markerVal).sequenceID > 0 as IDnum {
        return ((*twinMarkerVal).start - (*markerVal).start) as Coordinate;
    } else {
        return ((*markerVal).start - (*twinMarkerVal).start) as Coordinate;
    };
}

pub unsafe fn passageMarkerDirection(mut marker: PassageMarkerI) -> c_int {
    if (*PM_FI2P(marker as ArrayIdx)).sequenceID > 0 as IDnum {
        return 1;
    } else {
        return -(1);
    };
}

pub unsafe fn addUncertainPassageMarker(
    mut sequenceID: IDnum,
    mut node: *mut Node,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = allocatePassageMarker();
    let mut twinMarker: PassageMarkerI = allocatePassageMarker();
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    let mut twinMarkerVal: *mut PassageMarker = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = sequenceID;
    (*markerVal).start = -(10) as IDnum;
    (*markerVal).node = node as *mut node_st;
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).finishOffset = 0 as IDnum;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).status = false_0 as boolean;
    (*twinMarkerVal).sequenceID = -sequenceID;
    (*twinMarkerVal).start = -(10) as IDnum;
    if node.is_null() {
        (*twinMarkerVal).node = ::core::ptr::null_mut::<node_st>();
    } else {
        (*twinMarkerVal).node = getTwinNode(node) as *mut node_st;
    }
    (*twinMarkerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).finishOffset = 0 as IDnum;
    (*twinMarkerVal).twinMarker = marker;
    (*twinMarkerVal).status = false_0 as boolean;
    if !node.is_null() {
        setNextInNode(marker, getMarker(node));
        setMarker(node, marker);
    }
    return marker;
}

pub unsafe fn newPassageMarkerList(
    mut marker: PassageMarkerI,
    mut next: *mut PassageMarkerList,
) -> *mut PassageMarkerList {
    let mut list: *mut PassageMarkerList = allocatePassageMarkerList();
    (*list).marker = marker;
    (*list).next = next;
    return list;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn newPassageMarker(
    mut seqID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut startOffset: Coordinate,
    mut finishOffset: Coordinate,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = 0;
    let mut twinMarker: PassageMarkerI = 0;
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    marker = allocatePassageMarker();
    twinMarker = allocatePassageMarker();
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = seqID;
    (*markerVal).node = ::core::ptr::null_mut::<node_st>();
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).status = false_0 as boolean;
    (*twinMarkerVal).sequenceID = -seqID;
    (*twinMarkerVal).node = ::core::ptr::null_mut::<node_st>();
    (*twinMarkerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).twinMarker = marker;
    (*twinMarkerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).status = false_0 as boolean;
    setPassageMarkerStart(marker, start);
    setPassageMarkerFinish(marker, finish);
    setStartOffset(marker, startOffset);
    setFinishOffset(marker, finishOffset);
    if getPassageMarkerLength(marker) < 0 as Coordinate {
        velvetLog!(
            c"Negative marker %ld %lld %lld %lld\n".as_ptr(),
            getPassageMarkerSequenceID(marker) as c_long,
            getPassageMarkerStart(marker) as c_longlong,
            getPassageMarkerFinish(marker) as c_longlong,
            getPassageMarkerLength(marker) as c_longlong,
        );
        abort();
    }
    return marker;
}

#[cfg(feature = "openmp")]
pub unsafe fn newPassageMarker(
    mut seqID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut startOffset: Coordinate,
    mut finishOffset: Coordinate,
) -> PassageMarkerI {
    let mut marker: PassageMarkerI = 0;
    let mut twinMarker: PassageMarkerI = 0;
    let mut markerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    let mut twinMarkerVal: *mut PassageMarker = ::core::ptr::null_mut::<PassageMarker>();
    crate::omp::critical(|| {
        marker = allocatePassageMarker();
        twinMarker = allocatePassageMarker();
    });
    markerVal = PM_FI2P(marker as ArrayIdx);
    twinMarkerVal = PM_FI2P(twinMarker as ArrayIdx);
    (*markerVal).sequenceID = seqID;
    (*markerVal).node = ::core::ptr::null_mut::<node_st>();
    (*markerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*markerVal).twinMarker = twinMarker;
    (*markerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*markerVal).status = false_0 as boolean;
    (*twinMarkerVal).sequenceID = -seqID;
    (*twinMarkerVal).node = ::core::ptr::null_mut::<node_st>();
    (*twinMarkerVal).nextInSequence = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).twinMarker = marker;
    (*twinMarkerVal).nextInNode = NULL_IDX as PassageMarkerI;
    (*twinMarkerVal).status = false_0 as boolean;
    setPassageMarkerStart(marker, start);
    setPassageMarkerFinish(marker, finish);
    setStartOffset(marker, startOffset);
    setFinishOffset(marker, finishOffset);
    if getPassageMarkerLength(marker) < 0 as Coordinate {
        velvetLog!(
            c"Negative marker %ld %lld %lld %lld\n".as_ptr(),
            getPassageMarkerSequenceID(marker) as c_long,
            getPassageMarkerStart(marker) as c_longlong,
            getPassageMarkerFinish(marker) as c_longlong,
            getPassageMarkerLength(marker) as c_longlong,
        );
        abort();
    }
    return marker;
}

pub unsafe fn exportMarker(
    mut outfile: *mut FILE,
    mut marker: PassageMarkerI,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
) {
    let mut markerVal: *mut PassageMarker = PM_FI2P(marker as ArrayIdx);
    let mut current: PassageMarkerI = 0;
    if (*markerVal).sequenceID > 0 as IDnum {
        if isInitial(marker) == 0 {
            return;
        }
        current = marker;
    } else {
        if isTerminal(marker) == 0 {
            return;
        }
        current = (*markerVal).twinMarker;
    }
    velvetFprintf!(
        outfile,
        c"SEQ\t%li\n".as_ptr(),
        (*PM_FI2P(current as ArrayIdx)).sequenceID as c_long,
    );
    while current != NULL_IDX as PassageMarkerI {
        velvetFprintf!(
            outfile,
            c"%ld\t%lld\t%lld\t%lld\t%lld".as_ptr(),
            getNodeID((*PM_FI2P(current as ArrayIdx)).node as *mut Node) as c_long,
            getStartOffset(current) as c_longlong,
            getPassageMarkerStart(current) as c_longlong,
            getPassageMarkerFinish(current) as c_longlong,
            getFinishOffset(current) as c_longlong,
        );
        velvetFprintf!(outfile, c"\n".as_ptr());
        current = (*PM_FI2P(current as ArrayIdx)).nextInSequence;
    }
}

pub use crate::src::allocArray_h::AllocArray_st;

pub use crate::src::allocArray::AllocArrayFreeElement_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphStats::passageList_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    markerMemory = ::core::ptr::null::<AllocArray>() as *mut AllocArray;
    listMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
}
