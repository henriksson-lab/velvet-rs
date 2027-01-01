// Rust translation of Velvet src/graph.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::kmer::resetWordFilter;
#[allow(unused_imports)]
use crate::src::passageMarker::{
    connectPassageMarkers, destroyAllPassageMarkers, destroyPassageMarker, exportMarker,
    getNextInNode, getNode, getPassageMarkerFinish, getPassageMarkerLength,
    getPassageMarkerSequenceID, getPassageMarkerStart, getPreviousInSequence, getTwinMarker,
    newPassageMarker, setNextInNode, setTopOfTheNode, transposePassageMarker,
};
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};
#[allow(unused_imports)]
use crate::src::tightString::{
    getNucleotide, getTightStringInArray, newTightString, writeNucleotideAtPosition,
};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3, reallocOrExit4};

pub use crate::src::graphStats::readSet_st;

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

pub use crate::src::globals::Descriptor;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Category;

pub use crate::src::globals::ArrayIdx;

pub type Codon = c_uchar;

pub type TightString = tString_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct arc_st {
    pub twinArc: *mut Arc,
    pub next: *mut Arc,
    pub previous: *mut Arc,
    pub nextInLookupTable: *mut Arc,
    pub destination: *mut Node,
    pub multiplicity: IDnum,
}

pub type Node = node_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct node_st {
    pub twinNode: *mut Node,
    pub arc: *mut Arc,
    pub descriptor: *mut Descriptor,
    pub marker: PassageMarkerI,
    pub length: IDnum,
    #[cfg(not(feature = "single-coverage"))]
    pub virtualCoverage: [IDnum; CATEGORIES as usize],
    #[cfg(not(feature = "single-coverage"))]
    pub originalVirtualCoverage: [IDnum; CATEGORIES as usize],
    #[cfg(feature = "single-coverage")]
    pub virtualCoverage: IDnum,
    pub ID: IDnum,
    pub arcCount: IDnum,
    pub status: boolean,
    pub uniqueness: boolean,
}

pub type PassageMarkerI = ArrayIdx;

pub type Arc = arc_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct graph_st {
    pub nodes: *mut *mut Node,
    pub arcLookupTable: *mut *mut Arc,
    pub nodeReads: *mut *mut ShortReadMarker,
    pub nodeReadCounts: *mut IDnum,
    pub gapMarkers: *mut *mut GapMarker,
    pub insertLengths: [Coordinate; CATEGORIES as usize + 1],
    pub insertLengths_var: [c_double; CATEGORIES as usize + 1],
    pub sequenceCount: IDnum,
    pub nodeCount: IDnum,
    pub wordLength: c_int,
    pub double_stranded: boolean,
}

pub type GapMarker = gapMarker_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct gapMarker_st {
    pub next: *mut GapMarker,
    pub position: IDnum,
    pub length: IDnum,
}

pub type ShortReadMarker = shortReadMarker_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct shortReadMarker_st {
    pub position: IDnum,
    pub readID: IDnum,
    pub offset: ShortLength,
}

pub type Graph = graph_st;

pub type RecycleBin = recycleBin_st;

pub const EOF: c_int = -(1);

pub const MAXLINE: c_int = 5000;

pub const NULL_IDX: c_int = 0;

pub const ADENINE: c_int = 0;

pub const CYTOSINE: c_int = 1;

pub const GUANINE: c_int = 2;

pub const THYMINE: c_int = 3;

static mut arcMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static mut nodeMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

static mut gapMarkerMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

pub const BLOCKSIZE: c_int = 50;

pub const GAPBLOCKSIZE: c_int = 10000;

pub unsafe fn allocateArc() -> *mut Arc {
    if arcMemory.is_null() {
        arcMemory = newRecycleBin(size_of::<Arc>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(arcMemory) as *mut Arc;
}

pub unsafe fn deallocateArc(mut arc: *mut Arc) {
    deallocatePointer(arcMemory, arc as *mut c_void);
}

pub unsafe fn allocateNode() -> *mut Node {
    if nodeMemory.is_null() {
        nodeMemory = newRecycleBin(size_of::<Node>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(nodeMemory) as *mut Node;
}

pub unsafe fn deallocateNode(mut node: *mut Node) {
    deallocatePointer(nodeMemory, node as *mut c_void);
}

pub unsafe fn getTwinNode(mut node: *mut Node) -> *mut Node {
    return (*node).twinNode;
}

pub unsafe fn insertPassageMarker(mut marker: PassageMarkerI, mut destination: *mut Node) {
    setTopOfTheNode(marker);
    setNextInNode(marker, (*destination).marker);
    (*destination).marker = marker;
}

pub unsafe fn getNodeLength(mut node: *mut Node) -> Coordinate {
    return (*node).length as Coordinate;
}

pub unsafe extern "C" fn nodeCount(mut graph: *mut Graph) -> IDnum {
    return (*graph).nodeCount;
}

pub unsafe fn sequenceCount(mut graph: *mut Graph) -> IDnum {
    return (*graph).sequenceCount;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn createArc(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut graph: *mut Graph,
) -> *mut Arc {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destinationTwin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut lookupIndex: IDnum = 0;
    if originNode.is_null() || destinationNode.is_null() {
        return ::core::ptr::null_mut::<Arc>();
    }
    arc = getArcBetweenNodes(originNode, destinationNode, graph);
    if !arc.is_null() {
        (*arc).multiplicity = (*arc).multiplicity.saturating_add(1);
        (*(*arc).twinArc).multiplicity = (*(*arc).twinArc).multiplicity.saturating_add(1);
        return arc;
    }
    arc = allocateArc();
    (*arc).destination = destinationNode;
    (*arc).multiplicity = 1 as IDnum;
    (*arc).previous = ::core::ptr::null_mut::<Arc>();
    (*arc).next = (*originNode).arc;
    if !(*originNode).arc.is_null() {
        (*(*originNode).arc).previous = arc;
    }
    (*originNode).arc = arc;
    (*originNode).arcCount += 1;
    destinationTwin = (*destinationNode).twinNode;
    if destinationTwin == originNode {
        (*arc).multiplicity = (*arc).multiplicity.saturating_add(1);
        (*arc).twinArc = arc;
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex = 2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount;
            (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            let ref mut fresh35 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh35 = arc;
        }
        return arc;
    }
    twinArc = allocateArc();
    (*twinArc).destination = (*originNode).twinNode;
    (*twinArc).multiplicity = 1 as IDnum;
    (*twinArc).previous = ::core::ptr::null_mut::<Arc>();
    (*twinArc).next = (*destinationTwin).arc;
    if !(*destinationTwin).arc.is_null() {
        (*(*destinationTwin).arc).previous = twinArc;
    }
    (*destinationTwin).arc = twinArc;
    (*destinationTwin).arcCount += 1;
    (*arc).twinArc = twinArc;
    (*twinArc).twinArc = arc;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*originNode).ID + (*destinationNode).ID + 3 as IDnum * (*graph).nodeCount;
        (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh36 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh36 = arc;
        lookupIndex = -(2 as IDnum) * (*destinationNode).ID - (*originNode).ID
            + 3 as IDnum * (*graph).nodeCount;
        (*twinArc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh37 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh37 = twinArc;
    }
    return arc;
}

#[cfg(feature = "openmp")]
pub unsafe fn createArc(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut graph: *mut Graph,
) -> *mut Arc {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destinationTwin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut lookupIndex: IDnum = 0;
    if originNode.is_null() || destinationNode.is_null() {
        return ::core::ptr::null_mut::<Arc>();
    }
    arc = getArcBetweenNodes(originNode, destinationNode, graph);
    if !arc.is_null() {
        (*arc).multiplicity = (*arc).multiplicity.saturating_add(1);
        (*(*arc).twinArc).multiplicity = (*(*arc).twinArc).multiplicity.saturating_add(1);
        return arc;
    }
    arc = crate::omp::critical(|| allocateArc());
    (*arc).destination = destinationNode;
    (*arc).multiplicity = 1 as IDnum;
    (*arc).previous = ::core::ptr::null_mut::<Arc>();
    (*arc).next = (*originNode).arc;
    if !(*originNode).arc.is_null() {
        (*(*originNode).arc).previous = arc;
    }
    (*originNode).arc = arc;
    (*originNode).arcCount += 1;
    destinationTwin = (*destinationNode).twinNode;
    if destinationTwin == originNode {
        (*arc).multiplicity = (*arc).multiplicity.saturating_add(1);
        (*arc).twinArc = arc;
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex = 2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount;
            (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            let ref mut fresh35 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh35 = arc;
        }
        return arc;
    }
    twinArc = crate::omp::critical(|| allocateArc());
    (*twinArc).destination = (*originNode).twinNode;
    (*twinArc).multiplicity = 1 as IDnum;
    (*twinArc).previous = ::core::ptr::null_mut::<Arc>();
    (*twinArc).next = (*destinationTwin).arc;
    if !(*destinationTwin).arc.is_null() {
        (*(*destinationTwin).arc).previous = twinArc;
    }
    (*destinationTwin).arc = twinArc;
    (*destinationTwin).arcCount += 1;
    (*arc).twinArc = twinArc;
    (*twinArc).twinArc = arc;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*originNode).ID + (*destinationNode).ID + 3 as IDnum * (*graph).nodeCount;
        (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh36 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh36 = arc;
        lookupIndex = -(2 as IDnum) * (*destinationNode).ID - (*originNode).ID
            + 3 as IDnum * (*graph).nodeCount;
        (*twinArc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh37 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh37 = twinArc;
    }
    return arc;
}

pub unsafe fn createAnalogousArc(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut refArc: *mut Arc,
    mut graph: *mut Graph,
) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut destinationTwin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut lookupIndex: IDnum = 0;
    if originNode.is_null() || destinationNode.is_null() {
        return;
    }
    arc = getArcBetweenNodes(originNode, destinationNode, graph);
    if !arc.is_null() {
        if (*refArc).twinArc != refArc {
            (*arc).multiplicity = (*arc).multiplicity.saturating_add(getMultiplicity(refArc));
            (*(*arc).twinArc).multiplicity = (*(*arc).twinArc)
                .multiplicity
                .saturating_add(getMultiplicity(refArc));
        } else {
            (*arc).multiplicity = (*arc)
                .multiplicity
                .saturating_add(getMultiplicity(refArc) / 2);
            (*(*arc).twinArc).multiplicity = (*(*arc).twinArc)
                .multiplicity
                .saturating_add(getMultiplicity(refArc) / 2);
        }
        return;
    }
    arc = allocateArc();
    (*arc).destination = destinationNode;
    (*arc).multiplicity = getMultiplicity(refArc);
    (*arc).previous = ::core::ptr::null_mut::<Arc>();
    (*arc).next = (*originNode).arc;
    if !(*originNode).arc.is_null() {
        (*(*originNode).arc).previous = arc;
    }
    (*originNode).arc = arc;
    (*originNode).arcCount += 1;
    destinationTwin = (*destinationNode).twinNode;
    if destinationTwin == originNode {
        (*arc).twinArc = arc;
        if (*refArc).twinArc != refArc {
            (*arc).multiplicity = (*arc).multiplicity.saturating_mul(2);
        }
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex = 2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount;
            (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            let ref mut fresh38 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh38 = arc;
        }
        return;
    }
    twinArc = allocateArc();
    (*twinArc).destination = (*originNode).twinNode;
    (*twinArc).multiplicity = getMultiplicity(refArc);
    (*twinArc).previous = ::core::ptr::null_mut::<Arc>();
    (*twinArc).next = (*destinationTwin).arc;
    if !(*destinationTwin).arc.is_null() {
        (*(*destinationTwin).arc).previous = twinArc;
    }
    (*destinationTwin).arc = twinArc;
    (*destinationTwin).arcCount += 1;
    (*arc).twinArc = twinArc;
    (*twinArc).twinArc = arc;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*originNode).ID + (*destinationNode).ID + 3 as IDnum * (*graph).nodeCount;
        (*arc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh39 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh39 = arc;
        lookupIndex = -(2 as IDnum) * (*destinationNode).ID - (*originNode).ID
            + 3 as IDnum * (*graph).nodeCount;
        (*twinArc).nextInLookupTable = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        let ref mut fresh40 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        *fresh40 = twinArc;
    }
}

pub unsafe fn getArcBetweenNodes(
    mut originNode: *mut Node,
    mut destinationNode: *mut Node,
    mut graph: *mut Graph,
) -> *mut Arc {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut twinDestination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twinOrigin: *mut Node = ::core::ptr::null_mut::<Node>();
    if originNode.is_null() || destinationNode.is_null() {
        return ::core::ptr::null_mut::<Arc>();
    }
    if !(*graph).arcLookupTable.is_null() {
        arc = *(*graph).arcLookupTable.offset(
            (2 as IDnum * (*originNode).ID
                + (*destinationNode).ID
                + 3 as IDnum * (*graph).nodeCount) as isize,
        );
        while !arc.is_null() {
            if (*arc).destination == destinationNode {
                return arc;
            }
            arc = (*arc).nextInLookupTable;
        }
        return ::core::ptr::null_mut::<Arc>();
    }
    twinDestination = (*destinationNode).twinNode;
    if (*originNode).arcCount <= (*twinDestination).arcCount {
        arc = (*originNode).arc;
        while !arc.is_null() {
            if (*arc).destination == destinationNode {
                return arc;
            }
            arc = (*arc).next;
        }
        return ::core::ptr::null_mut::<Arc>();
    }
    twinOrigin = (*originNode).twinNode;
    arc = (*twinDestination).arc;
    while !arc.is_null() {
        if (*arc).destination == twinOrigin {
            return (*arc).twinArc;
        }
        arc = (*arc).next;
    }
    return ::core::ptr::null_mut::<Arc>();
}

pub unsafe fn destroyArc(mut arc: *mut Arc, mut graph: *mut Graph) {
    let mut origin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twinArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut currentArc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut lookupIndex: IDnum = 0;
    if arc.is_null() {
        return;
    }
    twinArc = (*arc).twinArc;
    origin = (*(*twinArc).destination).twinNode;
    destination = (*(*arc).destination).twinNode;
    if (*origin).arc == arc {
        (*origin).arc = (*arc).next;
        if !(*origin).arc.is_null() {
            (*(*origin).arc).previous = ::core::ptr::null_mut::<Arc>();
        }
    } else {
        (*(*arc).previous).next = (*arc).next;
        if !(*arc).next.is_null() {
            (*(*arc).next).previous = (*arc).previous;
        }
    }
    (*origin).arcCount -= 1;
    if destination == origin {
        if !(*graph).arcLookupTable.is_null() {
            lookupIndex =
                2 as IDnum * (*origin).ID - (*destination).ID + 3 as IDnum * (*graph).nodeCount;
            currentArc = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            if currentArc == arc {
                let ref mut fresh9 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
                *fresh9 = (*arc).nextInLookupTable;
            } else {
                while (*currentArc).nextInLookupTable != arc {
                    currentArc = (*currentArc).nextInLookupTable;
                }
                (*currentArc).nextInLookupTable = (*twinArc).nextInLookupTable;
            }
        }
        deallocateArc(arc);
        return;
    }
    if (*destination).arc == twinArc {
        (*destination).arc = (*twinArc).next;
        if !(*destination).arc.is_null() {
            (*(*destination).arc).previous = ::core::ptr::null_mut::<Arc>();
        }
    } else {
        (*(*twinArc).previous).next = (*twinArc).next;
        if !(*twinArc).next.is_null() {
            (*(*twinArc).next).previous = (*twinArc).previous;
        }
    }
    (*destination).arcCount -= 1;
    if !(*graph).arcLookupTable.is_null() {
        lookupIndex =
            2 as IDnum * (*origin).ID - (*destination).ID + 3 as IDnum * (*graph).nodeCount;
        currentArc = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        if currentArc == arc {
            let ref mut fresh10 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh10 = (*arc).nextInLookupTable;
        } else {
            while (*currentArc).nextInLookupTable != arc {
                currentArc = (*currentArc).nextInLookupTable;
            }
            (*currentArc).nextInLookupTable = (*arc).nextInLookupTable;
        }
        lookupIndex =
            2 as IDnum * (*destination).ID - (*origin).ID + 3 as IDnum * (*graph).nodeCount;
        currentArc = *(*graph).arcLookupTable.offset(lookupIndex as isize);
        if currentArc == twinArc {
            let ref mut fresh11 = *(*graph).arcLookupTable.offset(lookupIndex as isize);
            *fresh11 = (*twinArc).nextInLookupTable;
        } else {
            while (*currentArc).nextInLookupTable != twinArc {
                currentArc = (*currentArc).nextInLookupTable;
            }
            (*currentArc).nextInLookupTable = (*twinArc).nextInLookupTable;
        }
    }
    deallocateArc(arc);
    deallocateArc(twinArc);
}

pub unsafe fn destroyNode(mut node: *mut Node, mut graph: *mut Graph) {
    let mut twin: *mut Node = (*node).twinNode;
    let mut ID: IDnum = (*node).ID;
    let mut index: IDnum = 0;
    if ID < 0 as IDnum {
        ID = -ID;
    }
    while !(*node).arc.is_null() {
        destroyArc((*node).arc, graph);
    }
    while !(*twin).arc.is_null() {
        destroyArc((*twin).arc, graph);
    }
    free((*node).descriptor as *mut c_void);
    free((*twin).descriptor as *mut c_void);
    while (*node).marker != NULL_IDX as PassageMarkerI {
        destroyPassageMarker((*node).marker);
    }
    if !(*graph).nodeReads.is_null() {
        index = ID + (*graph).nodeCount;
        free(*(*graph).nodeReads.offset(index as isize) as *mut c_void);
        let ref mut fresh6 = *(*graph).nodeReads.offset(index as isize);
        *fresh6 = ::core::ptr::null_mut::<ShortReadMarker>();
        *(*graph).nodeReadCounts.offset(index as isize) = 0 as IDnum;
        index = -ID + (*graph).nodeCount;
        free(*(*graph).nodeReads.offset(index as isize) as *mut c_void);
        let ref mut fresh7 = *(*graph).nodeReads.offset(index as isize);
        *fresh7 = ::core::ptr::null_mut::<ShortReadMarker>();
        *(*graph).nodeReadCounts.offset(index as isize) = 0 as IDnum;
    }
    let ref mut fresh8 = *(*graph).nodes.offset(ID as isize);
    *fresh8 = ::core::ptr::null_mut::<Node>();
    deallocateNode(node);
    deallocateNode(twin);
}

pub unsafe fn outDegree(mut node: *mut Node) -> c_int {
    let mut result: c_int = 0;
    let mut arc: *mut Arc = (*node).arc;
    while !arc.is_null() {
        result += (*arc).multiplicity as c_int;
        arc = (*arc).next;
    }
    return result;
}

pub unsafe fn simpleArcCount(mut node: *mut Node) -> c_int {
    return (*node).arcCount as c_int;
}

pub unsafe fn arcCount(mut node: *mut Node) -> c_int {
    let mut result: c_int = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if node.is_null() {
        return result;
    }
    arc = (*node).arc;
    while !arc.is_null() {
        result += 1;
        if (*arc).destination == (*node).twinNode {
            result += 1;
        }
        arc = (*arc).next;
    }
    return result;
}

unsafe fn getNucleotideInDescriptor(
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

pub unsafe fn getNucleotideInNode(mut node: *mut Node, mut index: Coordinate) -> Nucleotide {
    return getNucleotideInDescriptor((*node).descriptor, index);
}

pub unsafe fn getMarker(mut node: *mut Node) -> PassageMarkerI {
    return (*node).marker;
}

pub unsafe fn setMarker(mut node: *mut Node, mut marker: PassageMarkerI) {
    if node.is_null() {
        return;
    }
    if marker == NULL_IDX as PassageMarkerI {
        (*node).marker = NULL_IDX as PassageMarkerI;
        (*(*node).twinNode).marker = NULL_IDX as PassageMarkerI;
        return;
    }
    (*node).marker = marker;
    setTopOfTheNode(marker);
    (*(*node).twinNode).marker = getTwinMarker(marker);
    setTopOfTheNode(getTwinMarker(marker));
}

pub unsafe fn setNodeStatus(mut node: *mut Node, mut status: boolean) {
    (*node).status = status;
    (*(*node).twinNode).status = status;
}

pub unsafe fn setSingleNodeStatus(mut node: *mut Node, mut status: boolean) {
    (*node).status = status;
}

pub unsafe fn getNodeStatus(mut node: *mut Node) -> boolean {
    if node.is_null() {
        return false_0 as boolean;
    }
    return (*node).status;
}

pub unsafe extern "C" fn getNodeID(mut node: *mut Node) -> IDnum {
    if node.is_null() {
        return 0 as IDnum;
    }
    return (*node).ID;
}

pub unsafe fn resetNodeStatus(mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    nodeIndex = 1 as IDnum;
    while nodeIndex <= (*graph).nodeCount {
        node = *(*graph).nodes.offset(nodeIndex as isize);
        if !node.is_null() {
            (*node).status = false_0 as boolean;
            (*(*node).twinNode).status = false_0 as boolean;
        }
        nodeIndex += 1;
    }
}

pub unsafe fn getNodeInGraph(mut graph: *mut Graph, mut nodeID: IDnum) -> *mut Node {
    if nodeID == 0 as IDnum {
        return ::core::ptr::null_mut::<Node>();
    } else if nodeID > 0 as IDnum {
        return *(*graph).nodes.offset(nodeID as isize);
    } else if (*(*graph).nodes.offset(-nodeID as isize)).is_null() {
        return ::core::ptr::null_mut::<Node>();
    } else {
        return (**(*graph).nodes.offset(-nodeID as isize)).twinNode;
    };
}

pub unsafe fn getArc(mut node: *mut Node) -> *mut Arc {
    return (*node).arc;
}

pub unsafe fn getNextArc(mut arc: *mut Arc) -> *mut Arc {
    return (*arc).next;
}

pub unsafe fn getMultiplicity(mut arc: *mut Arc) -> IDnum {
    if arc.is_null() {
        return 0 as IDnum;
    }
    return (*arc).multiplicity;
}

pub unsafe fn getOrigin(mut arc: *mut Arc) -> *mut Node {
    if arc.is_null() {
        return ::core::ptr::null_mut::<Node>();
    }
    return (*(*(*arc).twinArc).destination).twinNode;
}

pub unsafe fn getDestination(mut arc: *mut Arc) -> *mut Node {
    if arc.is_null() {
        return ::core::ptr::null_mut::<Node>();
    }
    return (*arc).destination;
}

pub unsafe fn markerCount(mut node: *mut Node) -> IDnum {
    let mut count: IDnum = 0 as IDnum;
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        count += 1;
        marker = getNextInNode(marker);
    }
    return count;
}

pub unsafe fn appendNodeSequence(
    mut node: *mut Node,
    mut sequence: *mut TightString,
    mut writeIndex: Coordinate,
) {
    let mut i: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    i = 0 as Coordinate;
    while i < getNodeLength(node) {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, i);
        writeNucleotideAtPosition(nucleotide, i + writeIndex, sequence);
        i += 1;
    }
}

unsafe fn writeNucleotideInDescriptor(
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
unsafe fn mergeDescriptors(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut arrayLength: size_t,
) -> *mut Descriptor {
    let mut readPtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writePtr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut readCopy: Descriptor = 0;
    let mut readOffset: c_int = 0;
    let mut writeOffset: c_int = 0;
    let mut new: *mut Descriptor = callocOrExit3(
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    let mut index: Coordinate = 0;
    readPtr = descr;
    readCopy = *readPtr;
    writePtr = new;
    writeOffset = 0;
    index = 0 as Coordinate;
    while index < destinationLength {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
        *writePtr = (*writePtr as c_int + ((readCopy as c_int & 3) << 6 as c_int)) as Descriptor;
        readCopy = (readCopy as c_int >> 2) as Descriptor;
        writeOffset += 1;
        if writeOffset == 4 {
            writePtr = writePtr.offset(1);
            readPtr = readPtr.offset(1);
            if index < destinationLength - 1 as Coordinate {
                readCopy = *readPtr;
            }
            writeOffset = 0;
        }
        index += 1;
    }
    readPtr = copy;
    readCopy = *readPtr;
    readOffset = 0;
    index = 0 as Coordinate;
    while index < sourceLength {
        *writePtr = (*writePtr as c_int >> 2) as Descriptor;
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
            if index < sourceLength - 1 as Coordinate {
                readCopy = *readPtr;
            }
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

unsafe fn addBufferToDescriptor(mut node: *mut Node, mut length: Coordinate) {
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut newLength: Coordinate = 0;
    let mut arrayLength: size_t = 0;
    let mut twinNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut index: Coordinate = 0;
    let mut old_descriptor: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    if node.is_null() {
        return;
    }
    twinNode = (*node).twinNode;
    descr = (*node).descriptor;
    if descr.is_null() {
        arrayLength = (length / 4 as Coordinate) as size_t;
        if length % 4 as Coordinate != 0 as Coordinate {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        (*node).length = length as IDnum;
        (*twinNode).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        (*twinNode).length = length as IDnum;
        return;
    }
    newLength = (*node).length as Coordinate + length;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    (*node).descriptor = reallocOrExit4(
        (*node).descriptor as *mut c_void,
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = (*node).length as Coordinate;
    while index < newLength {
        writeNucleotideInDescriptor(ADENINE as Nucleotide, (*node).descriptor, index);
        index += 1;
    }
    (*node).length = newLength as IDnum;
    old_descriptor = (*twinNode).descriptor;
    (*twinNode).descriptor = callocOrExit3(
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while index < (*twinNode).length as Coordinate {
        writeNucleotideInDescriptor(
            getNucleotideInDescriptor(old_descriptor, index),
            (*twinNode).descriptor,
            index + length,
        );
        index += 1;
    }
    index = 0 as Coordinate;
    while index < length {
        writeNucleotideInDescriptor(THYMINE as Nucleotide, (*twinNode).descriptor, index);
        index += 1;
    }
    free(old_descriptor as *mut c_void);
    (*twinNode).length = newLength as IDnum;
}

pub unsafe fn appendDescriptors(mut destination: *mut Node, mut source: *mut Node) {
    let mut copy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinCopy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDescr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut newLength: Coordinate = 0;
    let mut destinationLength: Coordinate = 0;
    let mut sourceLength: Coordinate = 0;
    let mut arrayLength: size_t = 0;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDestination: *mut Node = ::core::ptr::null_mut::<Node>();
    if source.is_null() || destination.is_null() {
        return;
    }
    twinDestination = (*destination).twinNode;
    descr = (*destination).descriptor;
    twinDescr = (*twinDestination).descriptor;
    copy = (*source).descriptor;
    twinCopy = (*(*source).twinNode).descriptor;
    if getNodeLength(source) == 0 as Coordinate {
        return;
    }
    if getNodeLength(destination) == 0 as Coordinate {
        (*destination).descriptor = copy;
        (*twinDestination).descriptor = twinCopy;
        (*source).descriptor = ::core::ptr::null_mut::<Descriptor>();
        (*(*source).twinNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
        (*destination).length = (*source).length;
        (*(*destination).twinNode).length = (*source).length;
        (*source).length = 0 as IDnum;
        (*(*source).twinNode).length = 0 as IDnum;
        return;
    }
    destinationLength = (*destination).length as Coordinate;
    sourceLength = (*source).length as Coordinate;
    newLength = destinationLength + sourceLength;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = mergeDescriptors(descr, destinationLength, copy, sourceLength, arrayLength);
    free(descr as *mut c_void);
    (*destination).descriptor = new;
    (*destination).length = newLength as IDnum;
    new = mergeDescriptors(
        twinCopy,
        sourceLength,
        twinDescr,
        destinationLength,
        arrayLength,
    );
    free(twinDescr as *mut c_void);
    (*twinDestination).descriptor = new;
    (*twinDestination).length = newLength as IDnum;
}

unsafe fn catDescriptors(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    index = 0 as Coordinate;
    while index < sourceLength {
        nucleotide = getNucleotideInDescriptor(copy, index);
        writeNucleotideInDescriptor(nucleotide, descr, index + destinationLength);
        index += 1;
    }
}

unsafe fn reverseCatDescriptors(
    mut descr: *mut Descriptor,
    mut destinationLength: Coordinate,
    mut copy: *mut Descriptor,
    mut sourceLength: Coordinate,
    mut totalLength: Coordinate,
) {
    let mut shift: Coordinate = totalLength - destinationLength - sourceLength;
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    index = 0 as Coordinate;
    while index < sourceLength {
        nucleotide = getNucleotideInDescriptor(copy, index);
        writeNucleotideInDescriptor(nucleotide, descr, index + shift);
        index += 1;
    }
}

pub unsafe fn directlyAppendDescriptors(
    mut destination: *mut Node,
    mut source: *mut Node,
    mut totalLength: Coordinate,
) {
    let mut copy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinCopy: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDescr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut destinationLength: Coordinate = 0;
    let mut sourceLength: Coordinate = 0;
    if source.is_null() || destination.is_null() {
        return;
    }
    descr = (*destination).descriptor;
    twinDescr = (*(*destination).twinNode).descriptor;
    copy = (*source).descriptor;
    twinCopy = (*(*source).twinNode).descriptor;
    if getNodeLength(source) == 0 as Coordinate {
        return;
    }
    destinationLength = (*destination).length as Coordinate;
    sourceLength = (*source).length as Coordinate;
    catDescriptors(descr, destinationLength, copy, sourceLength);
    reverseCatDescriptors(
        twinDescr,
        destinationLength,
        twinCopy,
        sourceLength,
        totalLength,
    );
    (*destination).length = ((*destination).length as IDnum + (*source).length as IDnum) as IDnum;
    (*(*destination).twinNode).length =
        ((*(*destination).twinNode).length as IDnum + (*source).length as IDnum) as IDnum;
}

unsafe fn copyDownDescriptor(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut c_int,
    mut source: *mut Descriptor,
    mut length: Coordinate,
) {
    let mut readPtr: *mut Descriptor = source;
    let mut readCopy: Descriptor = *readPtr;
    let mut readOffset: c_int = 0;
    let mut index: Coordinate = 0;
    index = 0 as Coordinate;
    while index < length {
        **writePtr = (**writePtr as c_int >> 2) as Descriptor;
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
            if index < length - 1 as Coordinate {
                readCopy = *readPtr;
            }
            readOffset = 0;
        }
        index += 1;
    }
}

unsafe fn copyDownSequence(
    mut writePtr: *mut *mut Descriptor,
    mut writeOffset: *mut c_int,
    mut sequence: *mut TightString,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut WORDLENGTH: c_int,
) {
    let mut forward: boolean = (start < finish) as c_int as boolean;
    let mut sourceLength: Coordinate = finish - start;
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if forward == 0 {
        sourceLength = (sourceLength as c_long * -(1) as c_long) as Coordinate;
    }
    index = 0 as Coordinate;
    while index < sourceLength {
        if forward != 0 {
            nucleotide = getNucleotide(
                start + WORDLENGTH as Coordinate - 1 as Coordinate + index,
                sequence,
            );
        } else {
            nucleotide = crate::src::globals::reverse_symbol(getNucleotide(
                start - index - 1 as Coordinate,
                sequence,
            ));
        }
        **writePtr = (**writePtr as c_int >> 2) as Descriptor;
        **writePtr = (**writePtr as c_int + ((nucleotide as c_int) << 6 as c_int)) as Descriptor;
        *writeOffset += 1;
        if *writeOffset == 4 {
            *writePtr = (*writePtr).offset(1);
            *writeOffset = 0;
        }
        index += 1;
    }
}

unsafe fn appendSequenceToDescriptor(
    mut descr: *mut Descriptor,
    mut nodeLength: Coordinate,
    mut marker: PassageMarkerI,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
    mut arrayLength: size_t,
    mut downStream: boolean,
) -> *mut Descriptor {
    let mut writeOffset: c_int = 0;
    let mut new: *mut Descriptor = callocOrExit3(
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    let mut writePtr: *mut Descriptor = new;
    let mut sequence: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut sequenceID: IDnum = getPassageMarkerSequenceID(marker);
    let mut start: Coordinate = getPassageMarkerStart(marker);
    let mut finish: Coordinate = getPassageMarkerFinish(marker);
    if sequenceID > 0 as IDnum {
        sequence = getTightStringInArray(sequences, sequenceID - 1 as IDnum);
    } else {
        sequence = getTightStringInArray(sequences, -sequenceID - 1 as IDnum);
    }
    if downStream != 0 {
        copyDownDescriptor(&raw mut writePtr, &raw mut writeOffset, descr, nodeLength);
    }
    copyDownSequence(
        &raw mut writePtr,
        &raw mut writeOffset,
        sequence,
        start,
        finish,
        WORDLENGTH,
    );
    if downStream == 0 {
        copyDownDescriptor(&raw mut writePtr, &raw mut writeOffset, descr, nodeLength);
    }
    if writeOffset != 0 {
        while writeOffset != 4 {
            *writePtr = (*writePtr as c_int >> 2) as Descriptor;
            writeOffset += 1;
        }
    }
    return new;
}

pub unsafe fn appendSequence(
    mut node: *mut Node,
    mut reads: *mut TightString,
    mut guide: PassageMarkerI,
    mut graph: *mut Graph,
) {
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinDescr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut newLength: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    let mut sourceLength: Coordinate = 0;
    let mut arrayLength: size_t = 0;
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut twinNode: *mut Node = ::core::ptr::null_mut::<Node>();
    if node.is_null() {
        return;
    }
    twinNode = (*node).twinNode;
    descr = (*node).descriptor;
    twinDescr = (*twinNode).descriptor;
    nodeLength = (*node).length as Coordinate;
    sourceLength = getPassageMarkerLength(guide);
    if sourceLength == 0 as Coordinate {
        return;
    }
    newLength = nodeLength + sourceLength;
    arrayLength = (newLength / 4 as Coordinate) as size_t;
    if newLength % 4 as Coordinate != 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    new = appendSequenceToDescriptor(
        descr,
        nodeLength,
        guide,
        reads,
        getWordLength(graph),
        arrayLength,
        true_0 as boolean,
    );
    free(descr as *mut c_void);
    (*node).descriptor = new;
    (*node).length = newLength as IDnum;
    new = appendSequenceToDescriptor(
        twinDescr,
        nodeLength,
        getTwinMarker(guide),
        reads,
        getWordLength(graph),
        arrayLength,
        false_0 as boolean,
    );
    free(twinDescr as *mut c_void);
    (*twinNode).descriptor = new;
    (*twinNode).length = newLength as IDnum;
}

pub unsafe fn setMultiplicity(mut arc: *mut Arc, mut mult: IDnum) {
    (*arc).multiplicity = mult;
    (*(*arc).twinArc).multiplicity = mult;
}

pub unsafe fn renumberNodes(mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = 0;
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counter: IDnum = 0 as IDnum;
    let mut nodes: IDnum = (*graph).nodeCount;
    let mut newIndex: IDnum = 0;
    velvetLog!(c"Renumbering nodes\n".as_ptr());
    velvetLog!(
        c"Initial node count %li\n".as_ptr(),
        (*graph).nodeCount as c_long,
    );
    nodeIndex = 1 as IDnum;
    while nodeIndex <= nodes {
        currentNode = getNodeInGraph(graph, nodeIndex);
        if currentNode.is_null() {
            counter += 1;
        } else if counter != 0 as IDnum {
            newIndex = nodeIndex - counter;
            (*currentNode).ID = newIndex;
            (*(*currentNode).twinNode).ID = -newIndex;
            let ref mut fresh43 = *(*graph).nodes.offset(newIndex as isize);
            *fresh43 = currentNode;
            if !(*graph).nodeReads.is_null() {
                let ref mut fresh44 = *(*graph).nodeReads.offset((newIndex + nodes) as isize);
                *fresh44 = *(*graph).nodeReads.offset((nodeIndex + nodes) as isize);
                *(*graph).nodeReadCounts.offset((newIndex + nodes) as isize) =
                    *(*graph).nodeReadCounts.offset((nodeIndex + nodes) as isize);
                let ref mut fresh45 = *(*graph).nodeReads.offset((nodeIndex + nodes) as isize);
                *fresh45 = ::core::ptr::null_mut::<ShortReadMarker>();
                *(*graph).nodeReadCounts.offset((nodeIndex + nodes) as isize) = 0 as IDnum;
                let ref mut fresh46 = *(*graph).nodeReads.offset((-newIndex + nodes) as isize);
                *fresh46 = *(*graph).nodeReads.offset((-nodeIndex + nodes) as isize);
                *(*graph).nodeReadCounts.offset((-newIndex + nodes) as isize) = *(*graph)
                    .nodeReadCounts
                    .offset((-nodeIndex + nodes) as isize);
                let ref mut fresh47 = *(*graph).nodeReads.offset((-nodeIndex + nodes) as isize);
                *fresh47 = ::core::ptr::null_mut::<ShortReadMarker>();
                *(*graph)
                    .nodeReadCounts
                    .offset((-nodeIndex + nodes) as isize) = 0 as IDnum;
            }
            if !(*graph).gapMarkers.is_null() {
                let ref mut fresh48 = *(*graph).gapMarkers.offset(newIndex as isize);
                *fresh48 = *(*graph).gapMarkers.offset(nodeIndex as isize);
                let ref mut fresh49 = *(*graph).gapMarkers.offset(nodeIndex as isize);
                *fresh49 = ::core::ptr::null_mut::<GapMarker>();
            }
        }
        nodeIndex += 1;
    }
    if !(*graph).nodeReads.is_null() && counter != 0 as IDnum {
        nodeIndex = counter;
        while nodeIndex <= 2 as IDnum * nodes - counter {
            let ref mut fresh50 = *(*graph).nodeReads.offset((nodeIndex - counter) as isize);
            *fresh50 = *(*graph).nodeReads.offset(nodeIndex as isize);
            *(*graph)
                .nodeReadCounts
                .offset((nodeIndex - counter) as isize) =
                *(*graph).nodeReadCounts.offset(nodeIndex as isize);
            nodeIndex += 1;
        }
    }
    (*graph).nodeCount = ((*graph).nodeCount as IDnum - counter as IDnum) as IDnum;
    (*graph).nodes = reallocOrExit4(
        (*graph).nodes as *mut c_void,
        ((*graph).nodeCount + 1 as IDnum) as size_t,
        size_of::<*mut Node>() as size_t,
        c"Node *".as_ptr(),
    ) as *mut *mut Node;
    if !(*graph).nodeReads.is_null() {
        (*graph).nodeReads = reallocOrExit4(
            (*graph).nodeReads as *mut c_void,
            (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
            size_of::<*mut ShortReadMarker>() as size_t,
            c"ShortReadMarker *".as_ptr(),
        ) as *mut *mut ShortReadMarker;
        (*graph).nodeReadCounts = reallocOrExit4(
            (*graph).nodeReadCounts as *mut c_void,
            (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
            size_of::<IDnum>() as size_t,
            c"IDnum".as_ptr(),
        ) as *mut IDnum;
    }
    if !(*graph).gapMarkers.is_null() {
        (*graph).gapMarkers = reallocOrExit4(
            (*graph).gapMarkers as *mut c_void,
            ((*graph).nodeCount + 1 as IDnum) as size_t,
            size_of::<*mut GapMarker>() as size_t,
            c"GapMarker *".as_ptr(),
        ) as *mut *mut GapMarker;
    }
    velvetLog!(c"Removed %li null nodes\n".as_ptr(), counter as c_long,);
}

pub unsafe fn splitNodeDescriptor(
    mut source: *mut Node,
    mut target: *mut Node,
    mut offset: Coordinate,
) {
    let mut originalLength: Coordinate = (*source).length as Coordinate;
    let mut backLength: Coordinate = originalLength - offset;
    let mut index: Coordinate = 0;
    let mut descriptor: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut new: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut arrayLength: size_t = 0;
    let mut nucleotide: Nucleotide = 0;
    (*source).length = offset as IDnum;
    (*(*source).twinNode).length = offset as IDnum;
    if !target.is_null() {
        (*target).length = backLength as IDnum;
        (*(*target).twinNode).length = backLength as IDnum;
        free((*target).descriptor as *mut c_void);
        free((*(*target).twinNode).descriptor as *mut c_void);
        (*target).descriptor = ::core::ptr::null_mut::<Descriptor>();
        (*(*target).twinNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    }
    if backLength == 0 as Coordinate {
        return;
    }
    descriptor = (*source).descriptor;
    arrayLength = (backLength / 4 as Coordinate) as size_t;
    if backLength % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    if !target.is_null() {
        new = mallocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        (*target).descriptor = new;
        index = 0 as Coordinate;
        while index < backLength {
            nucleotide = getNucleotideInDescriptor(descriptor, index);
            writeNucleotideInDescriptor(nucleotide, new, index);
            index += 1;
        }
    }
    index = backLength;
    while index < originalLength {
        nucleotide = getNucleotideInDescriptor(descriptor, index);
        writeNucleotideInDescriptor(nucleotide, descriptor, index - backLength);
        index += 1;
    }
    if target.is_null() {
        return;
    }
    descriptor = (*(*source).twinNode).descriptor;
    new = mallocOrExit3(
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    (*(*target).twinNode).descriptor = new;
    index = offset;
    while index < originalLength {
        nucleotide = getNucleotideInDescriptor(descriptor, index);
        writeNucleotideInDescriptor(nucleotide, new, index - offset);
        index += 1;
    }
}

pub unsafe fn reduceNode(mut node: *mut Node) {
    free((*node).descriptor as *mut c_void);
    (*node).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*node).length = 0 as IDnum;
    free((*(*node).twinNode).descriptor as *mut c_void);
    (*(*node).twinNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*(*node).twinNode).length = 0 as IDnum;
}

pub unsafe fn emptyGraph(mut sequenceCount_0: IDnum, mut wordLength: c_int) -> *mut Graph {
    let mut newGraph: *mut Graph =
        mallocOrExit3(1 as size_t, size_of::<Graph>() as size_t, c"Graph".as_ptr()) as *mut Graph;
    (*newGraph).sequenceCount = sequenceCount_0;
    (*newGraph).arcLookupTable = ::core::ptr::null_mut::<*mut Arc>();
    (*newGraph).nodeReads = ::core::ptr::null_mut::<*mut ShortReadMarker>();
    (*newGraph).nodeReadCounts = ::core::ptr::null_mut::<IDnum>();
    (*newGraph).wordLength = wordLength;
    (*newGraph).gapMarkers = ::core::ptr::null_mut::<*mut GapMarker>();
    return newGraph;
}

unsafe fn newPositiveDescriptor(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
) -> *mut Descriptor {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    let mut tString: *mut TightString = getTightStringInArray(sequences, sequenceID - 1 as IDnum);
    let mut length: Coordinate = finish - start;
    let mut res: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut arrayLength: size_t = (length / 4 as Coordinate) as size_t;
    if length % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    res = mallocOrExit3(
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while index < length {
        nucleotide = getNucleotide(
            start + index + WORDLENGTH as Coordinate - 1 as Coordinate,
            tString,
        );
        writeNucleotideInDescriptor(nucleotide, res, index);
        index += 1;
    }
    return res;
}

unsafe fn newNegativeDescriptor(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
) -> *mut Descriptor {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    let mut tString: *mut TightString = getTightStringInArray(sequences, -sequenceID - 1 as IDnum);
    let mut length: Coordinate = start - finish;
    let mut res: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut arrayLength: size_t = (length / 4 as Coordinate) as size_t;
    if length % 4 as Coordinate > 0 as Coordinate {
        arrayLength = arrayLength.wrapping_add(1);
    }
    res = mallocOrExit3(
        arrayLength,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = 0 as Coordinate;
    while index < length {
        nucleotide = getNucleotide(start - index, tString);
        writeNucleotideInDescriptor(crate::src::globals::reverse_symbol(nucleotide), res, index);
        index += 1;
    }
    return res;
}

unsafe fn newDescriptor(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
) -> *mut Descriptor {
    if sequenceID > 0 as IDnum {
        return newPositiveDescriptor(sequenceID, start, finish, sequences, WORDLENGTH);
    } else {
        return newNegativeDescriptor(sequenceID, start, finish, sequences, WORDLENGTH);
    };
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn newNode(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut offset: Coordinate,
    mut ID: IDnum,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
) -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = ID;
    (*newnd).descriptor = newDescriptor(
        sequenceID,
        start + offset,
        finish + offset,
        sequences,
        WORDLENGTH,
    );
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).status = false_0 as boolean;
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        (*newnd).virtualCoverage[cat as usize] = 0 as IDnum;
        (*newnd).originalVirtualCoverage[cat as usize] = 0 as IDnum;
        cat += 1;
    }
    (*antiNode).ID = -ID;
    (*antiNode).descriptor = newDescriptor(
        -sequenceID,
        finish + offset - 1 as Coordinate,
        start + offset - 1 as Coordinate,
        sequences,
        WORDLENGTH,
    );
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).status = false_0 as boolean;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        (*antiNode).virtualCoverage[cat as usize] = 0 as IDnum;
        (*antiNode).originalVirtualCoverage[cat as usize] = 0 as IDnum;
        cat += 1;
    }
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    if sequenceID > 0 as IDnum {
        (*newnd).length = (finish - start) as IDnum;
        (*antiNode).length = (finish - start) as IDnum;
    } else {
        (*newnd).length = (start - finish) as IDnum;
        (*antiNode).length = (start - finish) as IDnum;
    }
    return newnd;
}

#[cfg(feature = "single-coverage")]
pub unsafe fn newNode(
    mut sequenceID: IDnum,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut offset: Coordinate,
    mut ID: IDnum,
    mut sequences: *mut TightString,
    mut WORDLENGTH: c_int,
) -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = ID;
    (*newnd).descriptor = newDescriptor(
        sequenceID,
        start + offset,
        finish + offset,
        sequences,
        WORDLENGTH,
    );
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).status = false_0 as boolean;
    (*newnd).virtualCoverage = 0 as IDnum;
    (*antiNode).ID = -ID;
    (*antiNode).descriptor = newDescriptor(
        -sequenceID,
        finish + offset - 1 as Coordinate,
        start + offset - 1 as Coordinate,
        sequences,
        WORDLENGTH,
    );
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).status = false_0 as boolean;
    (*antiNode).virtualCoverage = 0 as IDnum;
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    if sequenceID > 0 as IDnum {
        (*newnd).length = (finish - start) as IDnum;
        (*antiNode).length = (finish - start) as IDnum;
    } else {
        (*newnd).length = (start - finish) as IDnum;
        (*antiNode).length = (start - finish) as IDnum;
    }
    return newnd;
}

pub unsafe fn allocateNodeSpace(mut graph: *mut Graph, mut nodeCount_0: IDnum) {
    (*graph).nodes = callocOrExit3(
        (nodeCount_0 + 1 as IDnum) as size_t,
        size_of::<*mut Node>() as size_t,
        c"Node *".as_ptr(),
    ) as *mut *mut Node;
    (*graph).nodeCount = nodeCount_0;
}

pub unsafe fn getUniqueness(mut node: *mut Node) -> boolean {
    return (*node).uniqueness;
}

pub unsafe fn setUniqueness(mut node: *mut Node, mut value: boolean) {
    (*node).uniqueness = value;
    (*(*node).twinNode).uniqueness = value;
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn emptyNode() -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = 0 as IDnum;
    (*newnd).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).length = 0 as IDnum;
    (*newnd).uniqueness = false_0 as boolean;
    (*newnd).status = false_0 as boolean;
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        (*newnd).virtualCoverage[cat as usize] = 0 as IDnum;
        (*newnd).originalVirtualCoverage[cat as usize] = 0 as IDnum;
        cat += 1;
    }
    (*antiNode).ID = 0 as IDnum;
    (*antiNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).length = 0 as IDnum;
    (*antiNode).uniqueness = false_0 as boolean;
    (*antiNode).status = false_0 as boolean;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        (*antiNode).virtualCoverage[cat as usize] = 0 as IDnum;
        (*antiNode).originalVirtualCoverage[cat as usize] = 0 as IDnum;
        cat += 1;
    }
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    return newnd;
}

#[cfg(feature = "single-coverage")]
pub unsafe fn emptyNode() -> *mut Node {
    let mut newnd: *mut Node = allocateNode();
    let mut antiNode: *mut Node = allocateNode();
    (*newnd).ID = 0 as IDnum;
    (*newnd).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*newnd).arc = ::core::ptr::null_mut::<Arc>();
    (*newnd).arcCount = 0 as IDnum;
    (*newnd).marker = NULL_IDX as PassageMarkerI;
    (*newnd).length = 0 as IDnum;
    (*newnd).uniqueness = false_0 as boolean;
    (*newnd).status = false_0 as boolean;
    (*newnd).virtualCoverage = 0 as IDnum;
    (*antiNode).ID = 0 as IDnum;
    (*antiNode).descriptor = ::core::ptr::null_mut::<Descriptor>();
    (*antiNode).arc = ::core::ptr::null_mut::<Arc>();
    (*antiNode).arcCount = 0 as IDnum;
    (*antiNode).marker = NULL_IDX as PassageMarkerI;
    (*antiNode).length = 0 as IDnum;
    (*antiNode).uniqueness = false_0 as boolean;
    (*antiNode).status = false_0 as boolean;
    (*antiNode).virtualCoverage = 0 as IDnum;
    (*newnd).twinNode = antiNode;
    (*antiNode).twinNode = newnd;
    return newnd;
}

pub unsafe fn addEmptyNodeToGraph(mut graph: *mut Graph, mut ID: IDnum) -> *mut Node {
    let mut newnd: *mut Node = emptyNode();
    (*newnd).ID = ID;
    (*(*newnd).twinNode).ID = -ID;
    let ref mut fresh42 = *(*graph).nodes.offset(ID as isize);
    *fresh42 = newnd;
    return newnd;
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn setVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).virtualCoverage[category as usize] = coverage as IDnum;
    (*(*node).twinNode).virtualCoverage[category as usize] =
        (*node).virtualCoverage[category as usize];
}

#[cfg(feature = "single-coverage")]
pub unsafe fn setVirtualCoverage(mut node: *mut Node, mut coverage: Coordinate) {
    (*node).virtualCoverage = coverage as IDnum;
    (*(*node).twinNode).virtualCoverage = coverage as IDnum;
}

/// A very deeply covered node can hold more k-mers than fit in an IDnum; the
/// sum must not wrap to a negative coverage, which gets the node removed.
fn addCoverage(mut current: IDnum, mut coverage: Coordinate) -> IDnum {
    return (current as Coordinate + coverage).min(IDnum::MAX as Coordinate) as IDnum;
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn incrementVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).virtualCoverage[category as usize] =
        addCoverage((*node).virtualCoverage[category as usize], coverage);
    (*(*node).twinNode).virtualCoverage[category as usize] =
        (*node).virtualCoverage[category as usize];
}

#[cfg(feature = "single-coverage")]
pub unsafe fn incrementVirtualCoverage(mut node: *mut Node, mut coverage: Coordinate) {
    (*node).virtualCoverage = addCoverage((*node).virtualCoverage, coverage);
    (*(*node).twinNode).virtualCoverage =
        addCoverage((*(*node).twinNode).virtualCoverage, coverage);
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn getVirtualCoverage(mut node: *mut Node, mut category: Category) -> Coordinate {
    return (*node).virtualCoverage[category as usize] as Coordinate;
}

#[cfg(feature = "single-coverage")]
pub unsafe fn getVirtualCoverage(mut node: *mut Node) -> Coordinate {
    return (*node).virtualCoverage as Coordinate;
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn getTotalCoverage(mut node: *mut Node) -> Coordinate {
    let mut cat: Category = 0;
    let mut coverage: Coordinate = 0 as Coordinate;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        coverage =
            (coverage as c_long + (*node).virtualCoverage[cat as usize] as c_long) as Coordinate;
        cat += 1;
    }
    return coverage;
}

#[cfg(feature = "single-coverage")]
pub unsafe fn getTotalCoverage(mut node: *mut Node) -> Coordinate {
    return (*node).virtualCoverage as Coordinate;
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn setOriginalVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).originalVirtualCoverage[category as usize] = coverage as IDnum;
    (*(*node).twinNode).originalVirtualCoverage[category as usize] =
        (*node).originalVirtualCoverage[category as usize];
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn incrementOriginalVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
    mut coverage: Coordinate,
) {
    (*node).originalVirtualCoverage[category as usize] =
        addCoverage((*node).originalVirtualCoverage[category as usize], coverage);
    (*(*node).twinNode).originalVirtualCoverage[category as usize] =
        (*node).originalVirtualCoverage[category as usize];
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn getOriginalVirtualCoverage(
    mut node: *mut Node,
    mut category: Category,
) -> Coordinate {
    return (*node).originalVirtualCoverage[category as usize] as Coordinate;
}

pub unsafe fn hasSingleArc(mut node: *mut Node) -> boolean {
    return ((*node).arcCount == 1 as IDnum) as c_int as boolean;
}

pub unsafe fn activateArcLookupTable(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nodes: IDnum = (*graph).nodeCount;
    let mut twinOriginID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut hash: IDnum = 0;
    let mut table: *mut *mut Arc = ::core::ptr::null_mut::<*mut Arc>();
    velvetLog!(c"Activating arc lookup table\n".as_ptr());
    // The table is indexed with an IDnum
    if nodes as i64 > (IDnum::MAX as i64 - 1) / 6 {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Too many nodes (%li); please compile with the big-assembly feature".as_ptr(),
            nodes as c_long,
        );
    }
    (*graph).arcLookupTable = callocOrExit3(
        (6 as IDnum * nodes + 1 as IDnum) as size_t,
        size_of::<*mut Arc>() as size_t,
        c"Arc *".as_ptr(),
    ) as *mut *mut Arc;
    table = (*graph).arcLookupTable;
    index = -nodes;
    while index <= nodes {
        if !(index == 0 as IDnum) {
            node = getNodeInGraph(graph, index);
            if !node.is_null() {
                arc = getArc(node);
                while !arc.is_null() {
                    twinOriginID = (*(*(*arc).twinArc).destination).ID;
                    destinationID = (*(*arc).destination).ID;
                    hash = 3 as IDnum * nodes - 2 as IDnum * twinOriginID + destinationID;
                    (*arc).nextInLookupTable = *table.offset(hash as isize);
                    let ref mut fresh41 = *table.offset(hash as isize);
                    *fresh41 = arc;
                    arc = getNextArc(arc);
                }
            }
        }
        index += 1;
    }
    velvetLog!(c"Done activating arc lookup table\n".as_ptr());
}

pub unsafe fn deactivateArcLookupTable(mut graph: *mut Graph) {
    free((*graph).arcLookupTable as *mut c_void);
    (*graph).arcLookupTable = ::core::ptr::null_mut::<*mut Arc>();
}

#[cfg(not(feature = "single-coverage"))]
unsafe fn exportNode(mut outfile: *mut FILE, mut node: *mut Node, mut withSequence: *mut c_void) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if node.is_null() {
        return;
    }
    velvetFprintf!(
        outfile,
        c"NODE\t%ld\t%lld".as_ptr(),
        (*node).ID as c_long,
        (*node).length as c_longlong,
    );
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        velvetFprintf!(
            outfile,
            c"\t%lld\t%lld".as_ptr(),
            (*node).virtualCoverage[cat as usize] as c_longlong,
            (*node).originalVirtualCoverage[cat as usize] as c_longlong,
        );
        cat += 1;
    }
    velvetFprintf!(outfile, c"\n".as_ptr());
    if withSequence.is_null() {
        return;
    }
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, index);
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
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*(*node).twinNode).descriptor, index);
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

#[cfg(feature = "single-coverage")]
unsafe fn exportNode(mut outfile: *mut FILE, mut node: *mut Node, mut withSequence: *mut c_void) {
    let mut index: Coordinate = 0;
    let mut nucleotide: Nucleotide = 0;
    if node.is_null() {
        return;
    }
    velvetFprintf!(
        outfile,
        c"NODE\t%ld\t%lld".as_ptr(),
        (*node).ID as c_long,
        (*node).length as c_longlong,
    );
    velvetFprintf!(
        outfile,
        c"\t%lld\n".as_ptr(),
        (*node).virtualCoverage as c_longlong,
    );
    if withSequence.is_null() {
        return;
    }
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, index);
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
    index = 0 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*(*node).twinNode).descriptor, index);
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

unsafe fn exportArc(mut outfile: *mut FILE, mut arc: *mut Arc) {
    let mut originID: IDnum = 0;
    let mut destinationID: IDnum = 0;
    let mut absOriginID: IDnum = 0;
    let mut absDestinationID: IDnum = 0;
    if arc.is_null() {
        return;
    }
    originID = -(*(*(*arc).twinArc).destination).ID;
    absOriginID = originID;
    destinationID = (*(*arc).destination).ID;
    absDestinationID = destinationID;
    if absOriginID < 0 as IDnum {
        absOriginID = -absOriginID;
    }
    if absDestinationID < 0 as IDnum {
        absDestinationID = -absDestinationID;
    }
    if absDestinationID < absOriginID {
        return;
    }
    if originID == destinationID && originID < 0 as IDnum {
        return;
    }
    velvetFprintf!(
        outfile,
        c"ARC\t%li\t%li\t%li\n".as_ptr(),
        originID as c_long,
        destinationID as c_long,
        (*arc).multiplicity as c_long,
    );
}

unsafe fn mergeArcLists(mut left: *mut Arc, mut right: *mut Arc) -> *mut Arc {
    let mut mergedList: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut tail: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if (*(*left).destination).ID <= (*(*right).destination).ID {
        mergedList = left;
        tail = left;
        left = (*left).next;
    } else {
        mergedList = right;
        tail = right;
        right = (*right).next;
    }
    while !left.is_null() && !right.is_null() {
        if (*(*left).destination).ID <= (*(*right).destination).ID {
            (*tail).next = left;
            (*left).previous = tail;
            left = (*left).next;
        } else {
            (*tail).next = right;
            (*right).previous = tail;
            right = (*right).next;
        }
        tail = (*tail).next;
    }
    if !left.is_null() {
        (*tail).next = left;
        (*left).previous = tail;
    }
    if !right.is_null() {
        (*tail).next = right;
        (*right).previous = tail;
    }
    return mergedList;
}

unsafe fn arcMergeSort(mut arcPtr: *mut *mut Arc, mut count: IDnum) {
    let mut half: IDnum = count / 2 as IDnum;
    let mut left: *mut Arc = *arcPtr;
    let mut ptr: *mut Arc = left;
    let mut right: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut index: IDnum = 0;
    if count == 0 as IDnum || count == 1 as IDnum {
        return;
    }
    if count == 2 as IDnum {
        if (*(**arcPtr).destination).ID > (*(*(**arcPtr).next).destination).ID {
            (*(**arcPtr).next).next = *arcPtr;
            (**arcPtr).previous = (**arcPtr).next;
            *arcPtr = (**arcPtr).next;
            (*(**arcPtr).next).next = ::core::ptr::null_mut::<Arc>();
            (**arcPtr).previous = ::core::ptr::null_mut::<Arc>();
        }
        return;
    }
    index = 0 as IDnum;
    while index < half - 1 as IDnum {
        ptr = (*ptr).next;
        if ptr.is_null() {
            return;
        }
        index += 1;
    }
    right = (*ptr).next;
    (*ptr).next = ::core::ptr::null_mut::<Arc>();
    (*right).previous = ::core::ptr::null_mut::<Arc>();
    arcMergeSort(&raw mut left, half);
    arcMergeSort(&raw mut right, count - half);
    *arcPtr = mergeArcLists(left, right);
}

unsafe fn sortNodeArcs(mut node: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut count: IDnum = 0 as IDnum;
    arc = getArc(node);
    while !arc.is_null() {
        count += 1;
        arc = getNextArc(arc);
    }
    if count == 0 as IDnum {
        return;
    }
    arc = getArc(node);
    arcMergeSort(&raw mut arc, count);
    (*node).arc = arc;
}

/// Puts the arcs of all nodes in the order in which `exportGraph` writes them, whichever
/// thread made them first.
pub(crate) unsafe fn sortArcs(graph: *mut Graph) {
    for nodeID in -(*graph).nodeCount..=(*graph).nodeCount {
        let node = getNodeInGraph(graph, nodeID);
        if !node.is_null() {
            sortNodeArcs(node);
        }
    }
}

unsafe fn mergeGapMarkerLists(
    mut left: *mut GapMarker,
    mut right: *mut GapMarker,
) -> *mut GapMarker {
    let mut mergedList: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut tail: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    if (*left).position <= (*right).position {
        mergedList = left;
        tail = left;
        left = (*left).next;
    } else {
        mergedList = right;
        tail = right;
        right = (*right).next;
    }
    while !left.is_null() && !right.is_null() {
        if (*left).position <= (*right).position {
            (*tail).next = left;
            left = (*left).next;
        } else {
            (*tail).next = right;
            right = (*right).next;
        }
        tail = (*tail).next;
    }
    if !left.is_null() {
        (*tail).next = left;
    }
    if !right.is_null() {
        (*tail).next = right;
    }
    return mergedList;
}

unsafe fn gapMergeSort(mut gapPtr: *mut *mut GapMarker, mut count: IDnum) {
    let mut half: IDnum = count / 2 as IDnum;
    let mut left: *mut GapMarker = *gapPtr;
    let mut ptr: *mut GapMarker = left;
    let mut right: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut index: IDnum = 0;
    if count == 0 as IDnum || count == 1 as IDnum {
        return;
    }
    if count == 2 as IDnum {
        if (**gapPtr).position > (*(**gapPtr).next).position {
            (*(**gapPtr).next).next = *gapPtr;
            *gapPtr = (**gapPtr).next;
            (*(**gapPtr).next).next = ::core::ptr::null_mut::<GapMarker>();
        }
        return;
    }
    index = 0 as IDnum;
    while index < half - 1 as IDnum {
        ptr = (*ptr).next;
        if ptr.is_null() {
            return;
        }
        index += 1;
    }
    right = (*ptr).next;
    (*ptr).next = ::core::ptr::null_mut::<GapMarker>();
    gapMergeSort(&raw mut left, half);
    gapMergeSort(&raw mut right, count - half);
    *gapPtr = mergeGapMarkerLists(left, right);
}

unsafe fn sortNodeGapMarkers(mut node: *mut Node, mut graph: *mut Graph) {
    let mut gap: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut count: IDnum = 0 as IDnum;
    let mut ID: IDnum = getNodeID(node);
    if ID < 0 as IDnum {
        ID = -ID;
    }
    gap = *(*graph).gapMarkers.offset(ID as isize);
    while !gap.is_null() {
        count += 1;
        gap = (*gap).next;
    }
    if count == 0 as IDnum {
        return;
    }
    gap = *(*graph).gapMarkers.offset(ID as isize);
    gapMergeSort(&raw mut gap, count);
    let ref mut fresh62 = *(*graph).gapMarkers.offset(ID as isize);
    *fresh62 = gap;
}

pub unsafe fn sortGapMarkers(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if (*graph).gapMarkers.is_null() {
        return;
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            sortNodeGapMarkers(node, graph);
        }
        index += 1;
    }
}

pub unsafe fn exportGraph(
    mut filename: *mut c_char,
    mut graph: *mut Graph,
    mut sequences: *mut TightString,
) {
    let mut index: IDnum = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut marker: PassageMarkerI = 0;
    let mut reads: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut readCount: IDnum = 0;
    let mut readIndex: IDnum = 0;
    if graph.is_null() {
        return;
    }
    outfile = fopen(filename, c"w".as_ptr());
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing into graph file %s...\n".as_ptr(), filename,);
    }
    velvetFprintf!(
        outfile,
        c"%li\t%li\t%i\t%i\n".as_ptr(),
        (*graph).nodeCount as c_long,
        (*graph).sequenceCount as c_long,
        (*graph).wordLength,
        (*graph).double_stranded as c_int,
    );
    index = 1 as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        exportNode(outfile, node, sequences as *mut c_void);
        index += 1;
    }
    index = 1 as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            sortNodeArcs(node);
            sortNodeArcs(getTwinNode(node));
            arc = (*node).arc;
            while !arc.is_null() {
                exportArc(outfile, arc);
                arc = (*arc).next;
            }
            arc = (*(*node).twinNode).arc;
            while !arc.is_null() {
                exportArc(outfile, arc);
                arc = (*arc).next;
            }
        }
        index += 1;
    }
    index = 1 as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            marker = (*node).marker;
            while marker != NULL_IDX as PassageMarkerI {
                exportMarker(outfile, marker, sequences, (*graph).wordLength);
                marker = getNextInNode(marker);
            }
        }
        index += 1;
    }
    if readStartsAreActivated(graph) != 0 {
        index = 0 as IDnum;
        while index <= (*graph).nodeCount * 2 as IDnum {
            readCount = *(*graph).nodeReadCounts.offset(index as isize);
            if !(readCount == 0 as IDnum) {
                velvetFprintf!(
                    outfile,
                    c"NR\t%li\t%li\n".as_ptr(),
                    (index - (*graph).nodeCount) as c_long,
                    readCount as c_long,
                );
                reads = *(*graph).nodeReads.offset(index as isize);
                readIndex = 0 as IDnum;
                while readIndex < readCount {
                    velvetFprintf!(
                        outfile,
                        c"%ld\t%lld\t%d\n".as_ptr(),
                        (*reads.offset(readIndex as isize)).readID as c_long,
                        (*reads.offset(readIndex as isize)).position as c_longlong,
                        (*reads.offset(readIndex as isize)).offset as c_int,
                    );
                    readIndex += 1;
                }
            }
            index += 1;
        }
    }
    fclose(outfile);
}

unsafe fn graphFileCorrupt(mut filename: *mut c_char, mut what: *const c_char) -> ! {
    exitErrorf!(
        EXIT_FAILURE,
        false_0 as boolean,
        c"%s is corrupt or incomplete: %s".as_ptr(),
        filename,
        what,
    );
}

/// The graph refers to the reads by their index.
pub unsafe fn checkReadCount(mut graph: *mut Graph, mut reads: *mut readSet_st) {
    if (*graph).sequenceCount != (*reads).readCount {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"The graph file was made from %li sequences, but there are %li: the files are corrupt or do not belong together".as_ptr(),
            (*graph).sequenceCount as c_long,
            (*reads).readCount as c_long,
        );
    }
}

unsafe fn checkGraphHeader(
    mut filename: *mut c_char,
    mut sCount: c_int,
    mut nodeCounter: c_long,
    mut sequenceCounter: c_long,
    mut wordLength: c_int,
) {
    // Arrays of 2 * nodeCount + 1 items are indexed with an IDnum
    if sCount != 4
        || nodeCounter < 0
        || nodeCounter as i64 > (IDnum::MAX as i64 - 1) / 2
        || sequenceCounter < 0
        || sequenceCounter as i64 >= IDnum::MAX as i64
        || wordLength < 1
    {
        graphFileCorrupt(filename, c"invalid header".as_ptr());
    }
}

/// Reads the next field of the `NODE` line given to `strtok`.
unsafe fn readNodeField(mut filename: *mut c_char) -> c_longlong {
    let mut field: *mut c_char = strtok(::core::ptr::null_mut::<c_char>(), c"\t\n".as_ptr());
    let mut value: c_longlong = 0;
    if field.is_null() || sscanf!(field, c"%lld".as_ptr(), &raw mut value) != 1 {
        graphFileCorrupt(filename, c"invalid NODE line".as_ptr());
    }
    return value;
}

unsafe fn addNodeFromFile(
    mut graph: *mut Graph,
    mut nodeID: c_longlong,
    mut length: c_longlong,
    mut filename: *mut c_char,
) -> *mut Node {
    if nodeID < 1
        || nodeID > (*graph).nodeCount as c_longlong
        || !(*(*graph).nodes.offset(nodeID as isize)).is_null()
        || length < 0
        || length > IDnum::MAX as c_longlong
    {
        graphFileCorrupt(filename, c"invalid node ID or length".as_ptr());
    }
    let mut node: *mut Node = addEmptyNodeToGraph(graph, nodeID as IDnum);
    (*node).length = length as IDnum;
    (*(*node).twinNode).length = length as IDnum;
    return node;
}

unsafe fn getNodeFromFile(
    mut graph: *mut Graph,
    mut nodeID: c_long,
    mut filename: *mut c_char,
) -> *mut Node {
    if nodeID == 0
        || nodeID < -((*graph).nodeCount as c_long)
        || nodeID > (*graph).nodeCount as c_long
    {
        graphFileCorrupt(filename, c"invalid node ID".as_ptr());
    }
    return getNodeInGraph(graph, nodeID as IDnum);
}

unsafe fn checkAllNodesRead(mut graph: *mut Graph, mut filename: *mut c_char) {
    let mut index: IDnum = 1 as IDnum;
    while index <= (*graph).nodeCount {
        if (*(*graph).nodes.offset(index as isize)).is_null() {
            graphFileCorrupt(filename, c"missing nodes".as_ptr());
        }
        index += 1;
    }
}

unsafe fn readNodeSequence(mut file: *mut FILE, mut node: *mut Node, mut filename: *mut c_char) {
    let mut nodeLength: Coordinate = (*node).length as Coordinate;
    let mut index: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut c: c_int = 0;
    loop {
        c = fgetc(file);
        if !(c != '\n' as i32 && c != EOF) {
            break;
        }
        if c == 'A' as i32 {
            nucleotide = ADENINE as Nucleotide;
        } else if c == 'C' as i32 {
            nucleotide = CYTOSINE as Nucleotide;
        } else if c == 'G' as i32 {
            nucleotide = GUANINE as Nucleotide;
        } else if c == 'T' as i32 {
            nucleotide = THYMINE as Nucleotide;
        } else {
            continue;
        }
        if index >= nodeLength {
            graphFileCorrupt(filename, c"sequence longer than its node".as_ptr());
        }
        writeNucleotideInDescriptor(nucleotide, (*node).descriptor, index);
        index += 1;
    }
    if index != nodeLength {
        graphFileCorrupt(filename, c"sequence shorter than its node".as_ptr());
    }
}

/// Reads a line that holds the first k-mer and then one base per position, and
/// sets the descriptors of the node and of its twin.
unsafe fn readPreNodeSequence(
    mut file: *mut FILE,
    mut node: *mut Node,
    mut wordShift: c_int,
    mut filename: *mut c_char,
) {
    let mut twin: *mut Node = (*node).twinNode;
    let mut nodeLength: Coordinate = (*node).length as Coordinate;
    let mut index: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut c: c_int = 0;
    loop {
        c = getc(file);
        if !(c != '\n' as i32 && c != EOF) {
            break;
        }
        if index - wordShift as Coordinate >= nodeLength {
            graphFileCorrupt(filename, c"sequence longer than its node".as_ptr());
        }
        if c == 'A' as i32 {
            nucleotide = ADENINE as Nucleotide;
        } else if c == 'C' as i32 {
            nucleotide = CYTOSINE as Nucleotide;
        } else if c == 'G' as i32 {
            nucleotide = GUANINE as Nucleotide;
        } else if c == 'T' as i32 {
            nucleotide = THYMINE as Nucleotide;
        } else {
            graphFileCorrupt(filename, c"invalid base in a node".as_ptr());
        }
        if index - wordShift as Coordinate >= 0 as Coordinate {
            writeNucleotideInDescriptor(
                nucleotide,
                (*node).descriptor,
                index - wordShift as Coordinate,
            );
        }
        if nodeLength - index - 1 as Coordinate >= 0 as Coordinate {
            writeNucleotideInDescriptor(
                crate::src::globals::reverse_symbol(nucleotide),
                (*twin).descriptor,
                nodeLength - index - 1 as Coordinate,
            );
        }
        index += 1;
    }
    // Empty nodes are written without their first k-mer
    if nodeLength > 0 as Coordinate && index != nodeLength + wordShift as Coordinate {
        graphFileCorrupt(filename, c"sequence shorter than its node".as_ptr());
    }
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn importGraph(mut filename: *mut c_char) -> *mut Graph {
    let mut file: *mut FILE = fopen(filename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut coverage: Coordinate = 0;
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut multiplicity: IDnum = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut marker: PassageMarkerI = 0;
    let mut nodeID: IDnum = 0;
    let mut seqID: IDnum = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut startOffset: Coordinate = 0;
    let mut finishOffset: Coordinate = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut arrayLength: size_t = 0;
    let mut readCount: IDnum = 0;
    let mut nodeReadCount: IDnum = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut wordLength: c_int = 0;
    let mut sCount: c_int = 0;
    let mut length: ShortLength = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut long_var3: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    let mut longlong_var2: c_longlong = 0;
    let mut longlong_var3: c_longlong = 0;
    let mut longlong_var4: c_longlong = 0;
    let mut short_var: c_short = 0;
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    velvetLog!(c"Reading graph file %s\n".as_ptr(), filename,);
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Graph file incomplete".as_ptr(),
        );
    }
    sCount = sscanf!(
        &raw mut line as *mut c_char,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    checkGraphHeader(filename, sCount, long_var, long_var2, wordLength);
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = short_var as boolean;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog!(
        c"Graph has %ld nodes and %ld sequences\n".as_ptr(),
        nodeCounter as c_long,
        sequenceCount_0 as c_long,
    );
    if nodeCounter == 0 as IDnum {
        fclose(file);
        return graph;
    }
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Graph file incomplete".as_ptr(),
        );
    }
    while finished == 0 && strncmp(&raw mut line as *mut c_char, c"NODE".as_ptr(), 4 as size_t) == 0
    {
        strtok(&raw mut line as *mut c_char, c"\t\n".as_ptr());
        longlong_var = readNodeField(filename);
        node = addNodeFromFile(graph, longlong_var, readNodeField(filename), filename);
        let mut cat: Category = 0;
        let mut originalCoverage: Coordinate = 0;
        cat = 0 as Category;
        while (cat as c_int) < CATEGORIES {
            coverage = readNodeField(filename) as Coordinate;
            setVirtualCoverage(node, cat, coverage);
            originalCoverage = readNodeField(filename) as Coordinate;
            setOriginalVirtualCoverage(node, cat, originalCoverage);
            cat += 1;
        }
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readNodeSequence(file, node, filename);
        twin = (*node).twinNode;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readNodeSequence(file, twin, filename);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    checkAllNodesRead(graph, filename);
    while finished == 0 && line[0 as usize] as c_int == 'A' as i32 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"ARC\t%ld\t%ld\t%ld\n".as_ptr(),
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        if sCount != 3 {
            graphFileCorrupt(filename, c"invalid ARC line".as_ptr());
        }
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeFromFile(graph, long_var, filename),
            getNodeFromFile(graph, long_var2, filename),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    // The order that exportGraph left in the graph it wrote: what follows depends on
    // it, and a run from the file must give the same contigs as the one that wrote it
    nodeID = -nodeCounter;
    while nodeID <= nodeCounter {
        node = getNodeInGraph(graph, nodeID);
        if !node.is_null() {
            sortNodeArcs(node);
        }
        nodeID += 1;
    }
    while finished == 0 && line[0 as usize] as c_int != 'N' as i32 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"SEQ\t%ld\n".as_ptr(),
            &raw mut long_var,
        );
        if sCount != 1 || long_var < 1 || long_var > sequenceCount_0 as c_long {
            graphFileCorrupt(filename, c"invalid SEQ line".as_ptr());
        }
        seqID = long_var as IDnum;
        marker = NULL_IDX as PassageMarkerI;
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Graph file incomplete".as_ptr(),
            );
        }
        while finished == 0
            && line[0 as usize] as c_int != 'N' as i32
            && line[0 as usize] as c_int != 'S' as i32
        {
            sCount = sscanf!(
                &raw mut line as *mut c_char,
                c"%ld\t%lld\t%lld\t%lld\t%lld\n".as_ptr(),
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
                &raw mut longlong_var4,
            );
            startOffset = longlong_var as Coordinate;
            start = longlong_var2 as Coordinate;
            finish = longlong_var3 as Coordinate;
            finishOffset = longlong_var4 as Coordinate;
            if sCount != 5 {
                velvetLog!(
                    c"ERROR: reading in graph - only %d items read for line '%s'".as_ptr(),
                    sCount,
                    &raw mut line as *mut c_char,
                );
                crate::src::globals::exit_debug(1);
            }
            if longlong_var < 0
                || longlong_var2 < 0
                || longlong_var3 < longlong_var2
                || longlong_var4 < 0
                || longlong_var.max(longlong_var3).max(longlong_var4) > IDnum::MAX as c_longlong
            {
                graphFileCorrupt(filename, c"invalid position in a SEQ block".as_ptr());
            }
            newMarker = newPassageMarker(seqID, start, finish, startOffset, finishOffset);
            transposePassageMarker(newMarker, getNodeFromFile(graph, long_var, filename));
            connectPassageMarkers(marker, newMarker, graph);
            marker = newMarker;
            if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
    }
    while finished == 0 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"NR\t%ld\t%ld\n".as_ptr(),
            &raw mut long_var,
            &raw mut long_var2,
        );
        if sCount != 2 || long_var2 < 1 || long_var2 as i64 > IDnum::MAX as i64 {
            graphFileCorrupt(filename, c"invalid NR line".as_ptr());
        }
        getNodeFromFile(graph, long_var, filename);
        nodeID = long_var as IDnum;
        nodeReadCount = long_var2 as IDnum;
        if readStartsAreActivated(graph) == 0 {
            activateReadStarts(graph);
        }
        *(*graph)
            .nodeReadCounts
            .offset((nodeID + (*graph).nodeCount) as isize) = nodeReadCount;
        array = mallocOrExit3(
            nodeReadCount as size_t,
            size_of::<ShortReadMarker>() as size_t,
            c"ShortReadMarker".as_ptr(),
        ) as *mut ShortReadMarker;
        let ref mut fresh59 = *(*graph)
            .nodeReads
            .offset((nodeID + (*graph).nodeCount) as isize);
        if !(*fresh59).is_null() {
            graphFileCorrupt(filename, c"repeated NR block".as_ptr());
        }
        *fresh59 = array;
        readCount = 0 as IDnum;
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Graph file incomplete".as_ptr(),
            );
        }
        while finished == 0 && line[0 as usize] as c_int != 'N' as i32 {
            sCount = sscanf!(
                &raw mut line as *mut c_char,
                c"%ld\t%lld\t%lld\n".as_ptr(),
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
            );
            if sCount != 3
                || readCount >= nodeReadCount
                || long_var < 1
                || long_var > sequenceCount_0 as c_long
                || !(-100..=i32::MAX as c_longlong / 2).contains(&longlong_var)
            {
                graphFileCorrupt(filename, c"invalid read in an NR block".as_ptr());
            }
            seqID = long_var as IDnum;
            startOffset = longlong_var as Coordinate;
            length = longlong_var2 as ShortLength;
            (*array.offset(readCount as isize)).readID = seqID;
            (*array.offset(readCount as isize)).position = startOffset as IDnum;
            (*array.offset(readCount as isize)).offset = length;
            readCount += 1;
            if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
        if readCount != nodeReadCount {
            graphFileCorrupt(filename, c"NR block with missing reads".as_ptr());
        }
    }
    fclose(file);
    return graph;
}

#[cfg(feature = "single-coverage")]
pub unsafe fn importGraph(mut filename: *mut c_char) -> *mut Graph {
    let mut file: *mut FILE = fopen(filename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut coverage: Coordinate = 0;
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut multiplicity: IDnum = 0;
    let mut newMarker: PassageMarkerI = 0;
    let mut marker: PassageMarkerI = 0;
    let mut nodeID: IDnum = 0;
    let mut seqID: IDnum = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut startOffset: Coordinate = 0;
    let mut finishOffset: Coordinate = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut arrayLength: size_t = 0;
    let mut readCount: IDnum = 0;
    let mut nodeReadCount: IDnum = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut wordLength: c_int = 0;
    let mut sCount: c_int = 0;
    let mut length: ShortLength = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut long_var3: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    let mut longlong_var2: c_longlong = 0;
    let mut longlong_var3: c_longlong = 0;
    let mut longlong_var4: c_longlong = 0;
    let mut short_var: c_short = 0;
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    velvetLog!(c"Reading graph file %s\n".as_ptr(), filename,);
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Graph file incomplete".as_ptr(),
        );
    }
    sCount = sscanf!(
        &raw mut line as *mut c_char,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    checkGraphHeader(filename, sCount, long_var, long_var2, wordLength);
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = short_var as boolean;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog!(
        c"Graph has %ld nodes and %ld sequences\n".as_ptr(),
        nodeCounter as c_long,
        sequenceCount_0 as c_long,
    );
    if nodeCounter == 0 as IDnum {
        fclose(file);
        return graph;
    }
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Graph file incomplete".as_ptr(),
        );
    }
    while finished == 0 && strncmp(&raw mut line as *mut c_char, c"NODE".as_ptr(), 4 as size_t) == 0
    {
        strtok(&raw mut line as *mut c_char, c"\t\n".as_ptr());
        longlong_var = readNodeField(filename);
        node = addNodeFromFile(graph, longlong_var, readNodeField(filename), filename);
        coverage = readNodeField(filename) as Coordinate;
        setVirtualCoverage(node, coverage);
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readNodeSequence(file, node, filename);
        twin = (*node).twinNode;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readNodeSequence(file, twin, filename);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    checkAllNodesRead(graph, filename);
    while finished == 0 && line[0 as usize] as c_int == 'A' as i32 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"ARC\t%ld\t%ld\t%ld\n".as_ptr(),
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        if sCount != 3 {
            graphFileCorrupt(filename, c"invalid ARC line".as_ptr());
        }
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeFromFile(graph, long_var, filename),
            getNodeFromFile(graph, long_var2, filename),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    // The order that exportGraph left in the graph it wrote: what follows depends on
    // it, and a run from the file must give the same contigs as the one that wrote it
    nodeID = -nodeCounter;
    while nodeID <= nodeCounter {
        node = getNodeInGraph(graph, nodeID);
        if !node.is_null() {
            sortNodeArcs(node);
        }
        nodeID += 1;
    }
    while finished == 0 && line[0 as usize] as c_int != 'N' as i32 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"SEQ\t%ld\n".as_ptr(),
            &raw mut long_var,
        );
        if sCount != 1 || long_var < 1 || long_var > sequenceCount_0 as c_long {
            graphFileCorrupt(filename, c"invalid SEQ line".as_ptr());
        }
        seqID = long_var as IDnum;
        marker = NULL_IDX as PassageMarkerI;
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Graph file incomplete".as_ptr(),
            );
        }
        while finished == 0
            && line[0 as usize] as c_int != 'N' as i32
            && line[0 as usize] as c_int != 'S' as i32
        {
            sCount = sscanf!(
                &raw mut line as *mut c_char,
                c"%ld\t%lld\t%lld\t%lld\t%lld\n".as_ptr(),
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
                &raw mut longlong_var4,
            );
            startOffset = longlong_var as Coordinate;
            start = longlong_var2 as Coordinate;
            finish = longlong_var3 as Coordinate;
            finishOffset = longlong_var4 as Coordinate;
            if sCount != 5 {
                velvetLog!(
                    c"ERROR: reading in graph - only %d items read for line '%s'".as_ptr(),
                    sCount,
                    &raw mut line as *mut c_char,
                );
                crate::src::globals::exit_debug(1);
            }
            if longlong_var < 0
                || longlong_var2 < 0
                || longlong_var3 < longlong_var2
                || longlong_var4 < 0
                || longlong_var.max(longlong_var3).max(longlong_var4) > IDnum::MAX as c_longlong
            {
                graphFileCorrupt(filename, c"invalid position in a SEQ block".as_ptr());
            }
            newMarker = newPassageMarker(seqID, start, finish, startOffset, finishOffset);
            transposePassageMarker(newMarker, getNodeFromFile(graph, long_var, filename));
            connectPassageMarkers(marker, newMarker, graph);
            marker = newMarker;
            if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
    }
    while finished == 0 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"NR\t%ld\t%ld\n".as_ptr(),
            &raw mut long_var,
            &raw mut long_var2,
        );
        if sCount != 2 || long_var2 < 1 || long_var2 as i64 > IDnum::MAX as i64 {
            graphFileCorrupt(filename, c"invalid NR line".as_ptr());
        }
        getNodeFromFile(graph, long_var, filename);
        nodeID = long_var as IDnum;
        nodeReadCount = long_var2 as IDnum;
        if readStartsAreActivated(graph) == 0 {
            activateReadStarts(graph);
        }
        *(*graph)
            .nodeReadCounts
            .offset((nodeID + (*graph).nodeCount) as isize) = nodeReadCount;
        array = mallocOrExit3(
            nodeReadCount as size_t,
            size_of::<ShortReadMarker>() as size_t,
            c"ShortReadMarker".as_ptr(),
        ) as *mut ShortReadMarker;
        let ref mut fresh59 = *(*graph)
            .nodeReads
            .offset((nodeID + (*graph).nodeCount) as isize);
        if !(*fresh59).is_null() {
            graphFileCorrupt(filename, c"repeated NR block".as_ptr());
        }
        *fresh59 = array;
        readCount = 0 as IDnum;
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Graph file incomplete".as_ptr(),
            );
        }
        while finished == 0 && line[0 as usize] as c_int != 'N' as i32 {
            sCount = sscanf!(
                &raw mut line as *mut c_char,
                c"%ld\t%lld\t%lld\n".as_ptr(),
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
            );
            if sCount != 3
                || readCount >= nodeReadCount
                || long_var < 1
                || long_var > sequenceCount_0 as c_long
                || !(-100..=i32::MAX as c_longlong / 2).contains(&longlong_var)
            {
                graphFileCorrupt(filename, c"invalid read in an NR block".as_ptr());
            }
            seqID = long_var as IDnum;
            startOffset = longlong_var as Coordinate;
            length = longlong_var2 as ShortLength;
            (*array.offset(readCount as isize)).readID = seqID;
            (*array.offset(readCount as isize)).position = startOffset as IDnum;
            (*array.offset(readCount as isize)).offset = length;
            readCount += 1;
            if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
                finished = true_0 as boolean;
            }
        }
        if readCount != nodeReadCount {
            graphFileCorrupt(filename, c"NR block with missing reads".as_ptr());
        }
    }
    fclose(file);
    return graph;
}

pub unsafe fn readPreGraphFile(
    mut preGraphFilename: *mut c_char,
    mut double_strand: *mut boolean,
) -> *mut Graph {
    let mut file: *mut FILE = fopen(preGraphFilename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nodeID: IDnum = 0 as IDnum;
    let mut wordLength: c_int = 0;
    let mut wordShift: c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut short_var: c_short = 0;
    let mut sCount: c_int = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            preGraphFilename,
        );
    }
    velvetLog!(c"Reading pre-graph file %s\n".as_ptr(), preGraphFilename,);
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    sCount = sscanf!(
        &raw mut line as *mut c_char,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    checkGraphHeader(preGraphFilename, sCount, long_var, long_var2, wordLength);
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    *double_strand = short_var as boolean;
    wordShift = wordLength - 1;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = *double_strand;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog!(
        c"Graph has %ld nodes and %ld sequences\n".as_ptr(),
        nodeCounter as c_long,
        sequenceCount_0 as c_long,
    );
    if nodeCounter == 0 as IDnum {
        fclose(file);
        return graph;
    }
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    while line[0 as usize] as c_int == 'N' as i32 {
        nodeID += 1;
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"%*s\t%*i\t%lli\n".as_ptr(),
            &raw mut longlong_var,
        );
        if sCount != 1 {
            graphFileCorrupt(preGraphFilename, c"invalid NODE line".as_ptr());
        }
        node = addNodeFromFile(graph, nodeID as c_longlong, longlong_var, preGraphFilename);
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        twin = (*node).twinNode;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readPreNodeSequence(file, node, wordShift, preGraphFilename);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            break;
        }
    }
    checkAllNodesRead(graph, preGraphFilename);
    fclose(file);
    return graph;
}

#[cfg(not(feature = "single-coverage"))]
pub unsafe fn readConnectedGraphFile(
    mut connectedGraphFilename: *mut c_char,
    mut double_strand: *mut boolean,
) -> *mut Graph {
    let mut file: *mut FILE = fopen(connectedGraphFilename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut coverage: Coordinate = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut multiplicity: IDnum = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut long_var3: c_long = 0;
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut wordLength: c_int = 0;
    let mut wordShift: c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut short_var: c_short = 0;
    let mut sCount: c_int = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            connectedGraphFilename,
        );
    }
    velvetLog!(
        c"Reading connected graph file %s\n".as_ptr(),
        connectedGraphFilename,
    );
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    sCount = sscanf!(
        &raw mut line as *mut c_char,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    checkGraphHeader(
        connectedGraphFilename,
        sCount,
        long_var,
        long_var2,
        wordLength,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    *double_strand = short_var as boolean;
    wordShift = wordLength - 1;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = *double_strand;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog!(
        c"Graph has %ld nodes and %ld sequences\n".as_ptr(),
        nodeCounter as c_long,
        sequenceCount_0 as c_long,
    );
    if nodeCounter == 0 as IDnum {
        fclose(file);
        return graph;
    }
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    while finished == 0 && strncmp(&raw mut line as *mut c_char, c"NODE".as_ptr(), 4 as size_t) == 0
    {
        strtok(&raw mut line as *mut c_char, c"\t\n".as_ptr());
        longlong_var = readNodeField(connectedGraphFilename);
        node = addNodeFromFile(
            graph,
            longlong_var,
            readNodeField(connectedGraphFilename),
            connectedGraphFilename,
        );
        let mut cat: Category = 0;
        let mut originalCoverage: Coordinate = 0;
        cat = 0 as Category;
        while (cat as c_int) < CATEGORIES {
            coverage = readNodeField(connectedGraphFilename) as Coordinate;
            setVirtualCoverage(node, cat, coverage);
            originalCoverage = readNodeField(connectedGraphFilename) as Coordinate;
            setOriginalVirtualCoverage(node, cat, originalCoverage);
            cat += 1;
        }
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        twin = (*node).twinNode;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readPreNodeSequence(file, node, wordShift, connectedGraphFilename);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    checkAllNodesRead(graph, connectedGraphFilename);
    while finished == 0 && line[0 as usize] as c_int == 'A' as i32 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"ARC\t%ld\t%ld\t%ld\n".as_ptr(),
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        if sCount != 3 {
            graphFileCorrupt(connectedGraphFilename, c"invalid ARC line".as_ptr());
        }
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeFromFile(graph, long_var, connectedGraphFilename),
            getNodeFromFile(graph, long_var2, connectedGraphFilename),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    fclose(file);
    return graph;
}

#[cfg(feature = "single-coverage")]
pub unsafe fn readConnectedGraphFile(
    mut connectedGraphFilename: *mut c_char,
    mut double_strand: *mut boolean,
) -> *mut Graph {
    let mut file: *mut FILE = fopen(connectedGraphFilename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut coverage: Coordinate = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut multiplicity: IDnum = 0;
    let mut finished: boolean = false_0 as boolean;
    let mut long_var3: c_long = 0;
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut nodeCounter: IDnum = 0;
    let mut sequenceCount_0: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut wordLength: c_int = 0;
    let mut wordShift: c_int = 0;
    let mut arrayLength: size_t = 0;
    let mut short_var: c_short = 0;
    let mut sCount: c_int = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            connectedGraphFilename,
        );
    }
    velvetLog!(
        c"Reading connected graph file %s\n".as_ptr(),
        connectedGraphFilename,
    );
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    sCount = sscanf!(
        &raw mut line as *mut c_char,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut wordLength,
        &raw mut short_var,
    );
    checkGraphHeader(
        connectedGraphFilename,
        sCount,
        long_var,
        long_var2,
        wordLength,
    );
    nodeCounter = long_var as IDnum;
    sequenceCount_0 = long_var2 as IDnum;
    *double_strand = short_var as boolean;
    wordShift = wordLength - 1;
    graph = emptyGraph(sequenceCount_0, wordLength);
    (*graph).double_stranded = *double_strand;
    resetWordFilter(wordLength);
    allocateNodeSpace(graph, nodeCounter);
    velvetLog!(
        c"Graph has %ld nodes and %ld sequences\n".as_ptr(),
        nodeCounter as c_long,
        sequenceCount_0 as c_long,
    );
    if nodeCounter == 0 as IDnum {
        fclose(file);
        return graph;
    }
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    while finished == 0 && strncmp(&raw mut line as *mut c_char, c"NODE".as_ptr(), 4 as size_t) == 0
    {
        strtok(&raw mut line as *mut c_char, c"\t\n".as_ptr());
        longlong_var = readNodeField(connectedGraphFilename);
        node = addNodeFromFile(
            graph,
            longlong_var,
            readNodeField(connectedGraphFilename),
            connectedGraphFilename,
        );
        coverage = readNodeField(connectedGraphFilename) as Coordinate;
        setVirtualCoverage(node, coverage);
        arrayLength = ((*node).length / 4 as IDnum) as size_t;
        if (*node).length % 4 as IDnum > 0 as IDnum {
            arrayLength = arrayLength.wrapping_add(1);
        }
        (*node).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        twin = (*node).twinNode;
        (*twin).descriptor = callocOrExit3(
            arrayLength,
            size_of::<Descriptor>() as size_t,
            c"Descriptor".as_ptr(),
        ) as *mut Descriptor;
        readPreNodeSequence(file, node, wordShift, connectedGraphFilename);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    checkAllNodesRead(graph, connectedGraphFilename);
    while finished == 0 && line[0 as usize] as c_int == 'A' as i32 {
        sCount = sscanf!(
            &raw mut line as *mut c_char,
            c"ARC\t%ld\t%ld\t%ld\n".as_ptr(),
            &raw mut long_var,
            &raw mut long_var2,
            &raw mut long_var3,
        );
        if sCount != 3 {
            graphFileCorrupt(connectedGraphFilename, c"invalid ARC line".as_ptr());
        }
        multiplicity = long_var3 as IDnum;
        arc = createArc(
            getNodeFromFile(graph, long_var, connectedGraphFilename),
            getNodeFromFile(graph, long_var2, connectedGraphFilename),
            graph,
        );
        setMultiplicity(arc, multiplicity);
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            finished = true_0 as boolean;
        }
    }
    fclose(file);
    return graph;
}

pub unsafe fn DOTNode(mut node: *mut Node, mut outfile: *mut FILE) {
    let mut ID: IDnum = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut otherNode: *mut Node = ::core::ptr::null_mut::<Node>();
    ID = (*node).ID;
    if ID < 0 as IDnum {
        return;
    }
    velvetFprintf!(
        outfile,
        c"\t%li [label=\"<left>|%li|<right>\"]\n".as_ptr(),
        ID as c_long,
        ID as c_long,
    );
    arc = (*node).arc;
    while !arc.is_null() {
        otherNode = (*arc).destination;
        if (*otherNode).ID >= ID || (*otherNode).ID <= -ID {
            if (*otherNode).ID > 0 as IDnum {
                velvetFprintf!(
                    outfile,
                    c"\t%li:right -> %li:left\n".as_ptr(),
                    ID as c_long,
                    (*otherNode).ID as c_long,
                );
            } else {
                velvetFprintf!(
                    outfile,
                    c"\t%li:right -> %li:right\n".as_ptr(),
                    ID as c_long,
                    -(*otherNode).ID as c_long,
                );
            }
        }
        arc = (*arc).next;
    }
    arc = (*(*node).twinNode).arc;
    while !arc.is_null() {
        otherNode = (*arc).destination;
        if (*otherNode).ID >= ID || (*otherNode).ID <= -ID {
            if (*otherNode).ID > 0 as IDnum {
                velvetFprintf!(
                    outfile,
                    c"\t%li:left -> %li:left\n".as_ptr(),
                    ID as c_long,
                    (*otherNode).ID as c_long,
                );
            } else {
                velvetFprintf!(
                    outfile,
                    c"\t%li:left -> %li:right\n".as_ptr(),
                    ID as c_long,
                    -(*otherNode).ID as c_long,
                );
            }
        }
        arc = (*arc).next;
    }
}

pub unsafe fn expandNode(mut node: *mut Node, mut WORDLENGTH: c_int) -> *mut TightString {
    let mut nucleotide: Nucleotide = 0;
    let mut index: Coordinate = 0;
    let mut tString: *mut TightString =
        newTightString(((*node).length + WORDLENGTH as IDnum - 1 as IDnum) as Coordinate);
    let mut twin: *mut Node = (*node).twinNode;
    let mut length: Coordinate = (*node).length as Coordinate;
    index = 0 as Coordinate;
    while index < WORDLENGTH as Coordinate {
        nucleotide =
            getNucleotideInDescriptor((*twin).descriptor, length - index - 1 as Coordinate);
        writeNucleotideAtPosition(
            crate::src::globals::reverse_symbol(nucleotide),
            index,
            tString,
        );
        index += 1;
    }
    index = 1 as Coordinate;
    while index < (*node).length as Coordinate {
        nucleotide = getNucleotideInDescriptor((*node).descriptor, index);
        writeNucleotideAtPosition(
            nucleotide,
            index + WORDLENGTH as Coordinate - 1 as Coordinate,
            tString,
        );
        index += 1;
    }
    return tString;
}

pub unsafe fn expandNodeFragment(
    mut node: *mut Node,
    mut contigStart: Coordinate,
    mut contigFinish: Coordinate,
    mut wordLength: c_int,
) -> *mut c_char {
    let mut nucleotide: Nucleotide = 0;
    let mut index: Coordinate = 0;
    let mut twin: *mut Node = (*node).twinNode;
    let mut length: Coordinate = contigFinish - contigStart;
    let mut wordShift: c_int = wordLength - 1;
    let mut string: *mut c_char = ::core::ptr::null_mut::<c_char>();
    if length >= wordShift as Coordinate {
        string = callocOrExit3(
            (length + wordLength as Coordinate) as size_t,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        index = 0 as Coordinate;
        while index < wordShift as Coordinate {
            nucleotide = getNucleotideInDescriptor(
                (*twin).descriptor,
                (*twin).length as Coordinate - contigStart - index - 1 as Coordinate,
            );
            nucleotide = crate::src::globals::reverse_symbol(nucleotide);
            match nucleotide as c_int {
                ADENINE => {
                    *string.offset(index as isize) = 'A' as i32 as c_char;
                }
                CYTOSINE => {
                    *string.offset(index as isize) = 'C' as i32 as c_char;
                }
                GUANINE => {
                    *string.offset(index as isize) = 'G' as i32 as c_char;
                }
                THYMINE => {
                    *string.offset(index as isize) = 'T' as i32 as c_char;
                }
                _ => {}
            }
            index += 1;
        }
        index = 0 as Coordinate;
        while index < length {
            nucleotide = getNucleotideInDescriptor((*node).descriptor, contigStart + index);
            match nucleotide as c_int {
                ADENINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'A' as i32 as c_char;
                }
                CYTOSINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'C' as i32 as c_char;
                }
                GUANINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'G' as i32 as c_char;
                }
                THYMINE => {
                    *string.offset((index + wordShift as Coordinate) as isize) =
                        'T' as i32 as c_char;
                }
                _ => {}
            }
            index += 1;
        }
        *string.offset((length + wordShift as Coordinate) as isize) = '\0' as i32 as c_char;
    } else {
        string = callocOrExit3(
            (length + 1 as Coordinate) as size_t,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        index = 0 as Coordinate;
        while index < length {
            nucleotide = getNucleotideInDescriptor((*node).descriptor, contigStart + index);
            match nucleotide as c_int {
                ADENINE => {
                    *string.offset(index as isize) = 'A' as i32 as c_char;
                }
                CYTOSINE => {
                    *string.offset(index as isize) = 'C' as i32 as c_char;
                }
                GUANINE => {
                    *string.offset(index as isize) = 'G' as i32 as c_char;
                }
                THYMINE => {
                    *string.offset(index as isize) = 'T' as i32 as c_char;
                }
                _ => {}
            }
            index += 1;
        }
        *string.offset(length as isize) = '\0' as i32 as c_char;
    }
    return string;
}

pub unsafe fn readStartsAreActivated(mut graph: *mut Graph) -> boolean {
    return ((*graph).nodeReads != NULL_0 as *mut *mut ShortReadMarker) as c_int as boolean;
}

pub unsafe fn activateReadStarts(mut graph: *mut Graph) {
    (*graph).nodeReads = callocOrExit3(
        (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
        size_of::<*mut ShortReadMarker>() as size_t,
        c"ShortReadMarker *".as_ptr(),
    ) as *mut *mut ShortReadMarker;
    (*graph).nodeReadCounts = callocOrExit3(
        (2 as IDnum * (*graph).nodeCount + 1 as IDnum) as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
}

pub unsafe fn deactivateReadStarts(mut graph: *mut Graph) {
    free((*graph).nodeReads as *mut c_void);
    free((*graph).nodeReadCounts as *mut c_void);
    (*graph).nodeReads = ::core::ptr::null_mut::<*mut ShortReadMarker>();
    (*graph).nodeReadCounts = ::core::ptr::null_mut::<IDnum>();
}

pub unsafe fn findIDnumInArray(
    mut query: IDnum,
    mut array: *mut IDnum,
    mut arrayLength: IDnum,
) -> boolean {
    let mut leftIndex: IDnum = 0 as IDnum;
    let mut rightIndex: IDnum = arrayLength;
    let mut middleIndex: IDnum = 0;
    if arrayLength == 0 as IDnum {
        return false_0 as boolean;
    }
    loop {
        middleIndex = leftIndex + (rightIndex - leftIndex) / 2 as IDnum;
        if *array.offset(middleIndex as isize) == query {
            return true_0 as boolean;
        } else if leftIndex >= rightIndex {
            return false_0 as boolean;
        } else if *array.offset(middleIndex as isize) > query {
            rightIndex = middleIndex;
        } else if leftIndex == middleIndex {
            leftIndex += 1;
        } else {
            leftIndex = middleIndex;
        }
    }
}

#[inline]
unsafe extern "C" fn compareShortReadMarkers(mut A: *const c_void, mut B: *const c_void) -> c_int {
    let mut a: IDnum = (*(A as *mut ShortReadMarker)).readID;
    let mut b: IDnum = (*(B as *mut ShortReadMarker)).readID;
    if a > b {
        return 1;
    }
    if a == b {
        return 0;
    }
    return -(1);
}

#[inline]
unsafe fn compareIDnums(mut A: *const c_void, mut B: *const c_void) -> c_int {
    let mut a: IDnum = *(A as *mut IDnum);
    let mut b: IDnum = *(B as *mut IDnum);
    if a > b {
        return 1;
    }
    if a == b {
        return 0;
    }
    return -(1);
}

pub unsafe fn incrementReadStartCount(mut node: *mut Node, mut graph: *mut Graph) {
    let ref mut fresh12 = *(*graph)
        .nodeReadCounts
        .offset(((*node).ID + (*graph).nodeCount) as isize);
    *fresh12 += 1;
}

pub unsafe fn createNodeReadStartArrays(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    if (*graph).nodeReads.is_null() {
        return;
    }
    index = 0 as IDnum;
    while index <= 2 as IDnum * (*graph).nodeCount {
        if *(*graph).nodeReadCounts.offset(index as isize) != 0 as IDnum {
            let ref mut fresh60 = *(*graph).nodeReads.offset(index as isize);
            *fresh60 = mallocOrExit3(
                *(*graph).nodeReadCounts.offset(index as isize) as size_t,
                size_of::<ShortReadMarker>() as size_t,
                c"ShortReadMarker".as_ptr(),
            ) as *mut ShortReadMarker;
            *(*graph).nodeReadCounts.offset(index as isize) = 0 as IDnum;
        } else {
            let ref mut fresh61 = *(*graph).nodeReads.offset(index as isize);
            *fresh61 = ::core::ptr::null_mut::<ShortReadMarker>();
        }
        index += 1;
    }
}

pub unsafe fn orderNodeReadStartArrays(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    if (*graph).nodeReads.is_null() {
        return;
    }
    index = 0 as IDnum;
    while index <= 2 as IDnum * (*graph).nodeCount {
        if *(*graph).nodeReadCounts.offset(index as isize) != 0 as IDnum {
            qsort(
                *(*graph).nodeReads.offset(index as isize) as *mut ShortReadMarker,
                *(*graph).nodeReadCounts.offset(index as isize) as size_t,
                compareShortReadMarkers,
            );
        }
        index += 1;
    }
}

pub unsafe fn addReadStart(
    mut node: *mut Node,
    mut seqID: IDnum,
    mut position: Coordinate,
    mut graph: *mut Graph,
    mut offset: Coordinate,
) {
    let mut nodeIndex: IDnum = getNodeID(node) + (*graph).nodeCount;
    let mut array: *mut ShortReadMarker = *(*graph).nodeReads.offset(nodeIndex as isize);
    let mut arrayLength: IDnum = *(*graph).nodeReadCounts.offset(nodeIndex as isize);
    (*array.offset(arrayLength as isize)).readID = seqID;
    (*array.offset(arrayLength as isize)).position = position as IDnum;
    (*array.offset(arrayLength as isize)).offset = offset as ShortLength;
    let ref mut fresh13 = *(*graph).nodeReadCounts.offset(nodeIndex as isize);
    *fresh13 += 1;
}

pub unsafe fn blurLastShortReadMarker(
    mut node: *mut Node,
    mut seqID: IDnum,
    mut graph: *mut Graph,
) {
    let mut nodeIndex: IDnum = getNodeID(node) + nodeCount(graph);
    let mut index: IDnum = *(*graph).nodeReadCounts.offset(nodeIndex as isize) - 1 as IDnum;
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    // Another thread may have appended a marker since the one of this read
    while index >= 0 as IDnum {
        marker = (*(*graph).nodeReads.offset(nodeIndex as isize)).offset(index as isize)
            as *mut ShortReadMarker;
        if (*marker).readID == seqID {
            break;
        }
        index -= 1;
    }
    if index < 0 as IDnum {
        abort();
    }
    setShortReadMarkerPosition(marker, -(1) as Coordinate);
}

pub unsafe fn commonNodeReads(
    mut nodeA: *mut Node,
    mut nodeB: *mut Node,
    mut graph: *mut Graph,
    mut length: *mut IDnum,
) -> *mut ShortReadMarker {
    let mut targetID: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut targetIndex: IDnum = 0;
    let mut targetVal: IDnum = 0;
    let mut sourceID: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut sourceVal: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if (*graph).nodeReads.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if nodeA.is_null() || nodeB.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    targetID = getNodeID(nodeA) + (*graph).nodeCount;
    targetArray = *(*graph).nodeReads.offset(targetID as isize);
    targetLength = *(*graph).nodeReadCounts.offset(targetID as isize);
    sourceID = getNodeID(nodeB) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() || targetArray.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergeLength = 0 as IDnum;
    sourceIndex = 0 as IDnum;
    targetIndex = 0 as IDnum;
    sourceVal = (*sourceArray.offset(0 as isize)).readID;
    targetVal = (*targetArray.offset(0 as isize)).readID;
    while sourceIndex < sourceLength && targetIndex < targetLength {
        match compareIDnums(
            &raw mut sourceVal as *const c_void,
            &raw mut targetVal as *const c_void,
        ) {
            -1 => {
                (*mergeArray.offset(mergeLength as isize)).readID = sourceVal;
                (*mergeArray.offset(mergeLength as isize)).position = -(1) as IDnum;
                (*mergeArray.offset(mergeLength as isize)).offset = -(1) as ShortLength;
                mergeLength += 1;
                sourceIndex += 1;
                if sourceIndex < sourceLength {
                    sourceVal = (*sourceArray.offset(sourceIndex as isize)).readID;
                }
            }
            0 => {
                (*mergeArray.offset(mergeLength as isize)).readID = sourceVal;
                (*mergeArray.offset(mergeLength as isize)).position = -(1) as IDnum;
                (*mergeArray.offset(mergeLength as isize)).offset = -(1) as ShortLength;
                mergeLength += 1;
                sourceIndex += 1;
                if sourceIndex < sourceLength {
                    sourceVal = (*sourceArray.offset(sourceIndex as isize)).readID;
                }
                targetIndex += 1;
                if targetIndex < targetLength {
                    targetVal = (*targetArray.offset(targetIndex as isize)).readID;
                }
            }
            1 => {
                (*mergeArray.offset(mergeLength as isize)).readID = targetVal;
                (*mergeArray.offset(mergeLength as isize)).position = -(1) as IDnum;
                (*mergeArray.offset(mergeLength as isize)).offset = -(1) as ShortLength;
                mergeLength += 1;
                targetIndex += 1;
                if targetIndex < targetLength {
                    targetVal = (*targetArray.offset(targetIndex as isize)).readID;
                }
            }
            _ => {}
        }
    }
    while sourceIndex < sourceLength {
        (*mergeArray.offset(mergeLength as isize)).readID =
            (*sourceArray.offset(sourceIndex as isize)).readID;
        (*mergeArray.offset(mergeLength as isize)).position = -(1) as IDnum;
        (*mergeArray.offset(mergeLength as isize)).offset = -(1) as ShortLength;
        mergeLength += 1;
        sourceIndex += 1;
    }
    while targetIndex < targetLength {
        (*mergeArray.offset(mergeLength as isize)).readID =
            (*targetArray.offset(targetIndex as isize)).readID;
        (*mergeArray.offset(mergeLength as isize)).position = -(1) as IDnum;
        (*mergeArray.offset(mergeLength as isize)).offset = -(1) as ShortLength;
        mergeLength += 1;
        targetIndex += 1;
    }
    *length = mergeLength;
    return mergeArray;
}

pub unsafe fn extractFrontOfNodeReads(
    mut node: *mut Node,
    mut breakpoint: Coordinate,
    mut graph: *mut Graph,
    mut length: *mut IDnum,
    mut sourceMarker: PassageMarkerI,
    mut lengths: *mut ShortLength,
) -> *mut ShortReadMarker {
    let mut sourceID: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut newLength: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut finish: Coordinate = 0;
    let mut revBreakpoint: Coordinate = 0;
    if (*graph).nodeReads.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if node.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if breakpoint == 0 as Coordinate {
        return commonNodeReads(
            node,
            getTwinNode(getNode(getPreviousInSequence(sourceMarker))),
            graph,
            length,
        );
    }
    sourceID = getNodeID(node) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    revBreakpoint = (*node).length as Coordinate - breakpoint;
    mergeLength = 0 as IDnum;
    newLength = 0 as IDnum;
    sourcePtr = sourceArray;
    sourceIndex = 0 as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            newLength += 1;
            mergeLength += 1;
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < revBreakpoint {
                newLength += 1;
            }
            if finish > revBreakpoint {
                mergeLength += 1;
            }
        }
        sourcePtr = sourcePtr.offset(1);
        sourceIndex += 1;
    }
    newArray = mallocOrExit3(
        newLength as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergeArray = mallocOrExit3(
        mergeLength as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    newPtr = newArray;
    sourcePtr = sourceArray;
    mergeLength = 0 as IDnum;
    newLength = 0 as IDnum;
    sourceIndex = 0 as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            (*mergePtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            mergePtr = mergePtr.offset(1);
            mergeLength += 1;
            (*newPtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(newPtr, -(1) as Coordinate);
            setShortReadMarkerOffset(newPtr, -(1) as ShortLength);
            newPtr = newPtr.offset(1);
            newLength += 1;
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < revBreakpoint {
                (*newPtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(newPtr, (*sourcePtr).position as Coordinate);
                setShortReadMarkerOffset(newPtr, (*sourcePtr).offset);
                newPtr = newPtr.offset(1);
                newLength += 1;
                if finish > revBreakpoint {
                    (*mergePtr).readID = (*sourcePtr).readID;
                    setShortReadMarkerPosition(mergePtr, 0 as Coordinate);
                    setShortReadMarkerOffset(
                        mergePtr,
                        ((*sourcePtr).offset as Coordinate + revBreakpoint
                            - (*sourcePtr).position as Coordinate)
                            as ShortLength,
                    );
                    mergePtr = mergePtr.offset(1);
                    mergeLength += 1;
                }
            } else if finish > revBreakpoint {
                (*mergePtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(
                    mergePtr,
                    (*sourcePtr).position as Coordinate - revBreakpoint,
                );
                setShortReadMarkerOffset(mergePtr, (*sourcePtr).offset);
                mergePtr = mergePtr.offset(1);
                mergeLength += 1;
            }
        }
        sourcePtr = sourcePtr.offset(1);
        sourceIndex += 1;
    }
    free(sourceArray as *mut c_void);
    *(*graph).nodeReadCounts.offset(sourceID as isize) = newLength;
    if newLength > 0 as IDnum {
        let ref mut fresh16 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh16 = newArray;
    } else {
        let ref mut fresh17 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh17 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    *length = mergeLength;
    return mergeArray;
}

pub unsafe fn extractBackOfNodeReads(
    mut node: *mut Node,
    mut breakpoint: Coordinate,
    mut graph: *mut Graph,
    mut length: *mut IDnum,
    mut sourceMarker: PassageMarkerI,
    mut lengths: *mut ShortLength,
) -> *mut ShortReadMarker {
    let mut sourceID: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut newLength: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut newPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut finish: Coordinate = 0;
    if (*graph).nodeReads.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if node.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    if breakpoint == 0 as Coordinate {
        return commonNodeReads(
            getNode(getPreviousInSequence(sourceMarker)),
            node,
            graph,
            length,
        );
    }
    sourceID = getNodeID(node) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        *length = 0 as IDnum;
        return ::core::ptr::null_mut::<ShortReadMarker>();
    }
    mergeLength = 0 as IDnum;
    newLength = 0 as IDnum;
    sourcePtr = sourceArray;
    sourceIndex = 0 as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            mergeLength += 1;
            newLength += 1;
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < breakpoint {
                mergeLength += 1;
            }
            if finish > breakpoint {
                newLength += 1;
            }
        }
        sourcePtr = sourcePtr.offset(1);
        sourceIndex += 1;
    }
    newArray = mallocOrExit3(
        newLength as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergeArray = mallocOrExit3(
        mergeLength as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    newPtr = newArray;
    sourcePtr = sourceArray;
    sourceIndex = 0 as IDnum;
    while sourceIndex < sourceLength {
        if (*sourcePtr).position == -(1 as IDnum) {
            (*mergePtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            mergePtr = mergePtr.offset(1);
            (*newPtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(newPtr, -(1) as Coordinate);
            setShortReadMarkerOffset(newPtr, -(1) as ShortLength);
            newPtr = newPtr.offset(1);
            sourcePtr = sourcePtr.offset(1);
        } else {
            finish = ((*sourcePtr).position - (*sourcePtr).offset as IDnum
                + *lengths.offset(((*sourcePtr).readID - 1 as IDnum) as isize) as IDnum)
                as Coordinate;
            if ((*sourcePtr).position as Coordinate) < breakpoint {
                (*mergePtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(mergePtr, (*sourcePtr).position as Coordinate);
                setShortReadMarkerOffset(mergePtr, (*sourcePtr).offset);
                mergePtr = mergePtr.offset(1);
                if finish > breakpoint {
                    (*newPtr).readID = (*sourcePtr).readID;
                    setShortReadMarkerPosition(newPtr, 0 as Coordinate);
                    setShortReadMarkerOffset(
                        newPtr,
                        ((*sourcePtr).offset as Coordinate + breakpoint
                            - (*sourcePtr).position as Coordinate)
                            as ShortLength,
                    );
                    newPtr = newPtr.offset(1);
                }
            } else if finish > breakpoint {
                (*newPtr).readID = (*sourcePtr).readID;
                setShortReadMarkerPosition(
                    newPtr,
                    (*sourcePtr).position as Coordinate - breakpoint,
                );
                setShortReadMarkerOffset(newPtr, (*sourcePtr).offset);
                newPtr = newPtr.offset(1);
            }
            sourcePtr = sourcePtr.offset(1);
        }
        sourceIndex += 1;
    }
    free(sourceArray as *mut c_void);
    *(*graph).nodeReadCounts.offset(sourceID as isize) = newLength;
    if newLength > 0 as IDnum {
        let ref mut fresh14 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh14 = newArray;
    } else {
        let ref mut fresh15 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh15 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    *length = mergeLength;
    return mergeArray;
}

pub unsafe fn spreadReadIDs(
    mut reads: *mut ShortReadMarker,
    mut readCount: IDnum,
    mut node: *mut Node,
    mut graph: *mut Graph,
) {
    let mut targetID: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut targetIndex: IDnum = 0;
    let mut targetVal: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut sourceVal: IDnum = 0;
    let mut mergeLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetPosition: Coordinate = 0;
    let mut targetOffset: ShortLength = 0;
    if (*graph).nodeReads.is_null() || reads.is_null() || node.is_null() || readCount == 0 as IDnum
    {
        return;
    }
    targetID = getNodeID(node) + (*graph).nodeCount;
    targetArray = *(*graph).nodeReads.offset(targetID as isize);
    targetLength = *(*graph).nodeReadCounts.offset(targetID as isize);
    targetPtr = targetArray;
    sourceArray = reads;
    sourceLength = readCount;
    sourcePtr = sourceArray;
    if targetArray.is_null() {
        mergeArray = mallocOrExit3(
            sourceLength as size_t,
            size_of::<ShortReadMarker>() as size_t,
            c"ShortReadMarker".as_ptr(),
        ) as *mut ShortReadMarker;
        mergePtr = mergeArray;
        sourceIndex = 0 as IDnum;
        while sourceIndex < sourceLength {
            (*mergePtr).readID = (*sourcePtr).readID;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            mergePtr = mergePtr.offset(1);
            sourcePtr = sourcePtr.offset(1);
            sourceIndex += 1;
        }
        *(*graph).nodeReadCounts.offset(targetID as isize) = sourceLength;
        if sourceLength > 0 as IDnum {
            let ref mut fresh22 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh22 = mergeArray;
        } else {
            let ref mut fresh23 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh23 = ::core::ptr::null_mut::<ShortReadMarker>();
        }
        return;
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    mergeLength = 0 as IDnum;
    sourceIndex = 0 as IDnum;
    targetIndex = 0 as IDnum;
    sourceVal = (*sourcePtr).readID;
    targetVal = (*targetPtr).readID;
    targetPosition = (*targetPtr).position as Coordinate;
    targetOffset = (*targetPtr).offset;
    while sourceIndex < sourceLength && targetIndex < targetLength {
        if sourceVal < targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
        } else if sourceVal == targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        } else {
            (*mergePtr).readID = targetVal;
            setShortReadMarkerPosition(mergePtr, targetPosition);
            setShortReadMarkerOffset(mergePtr, targetOffset);
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        }
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
    }
    while sourceIndex < sourceLength {
        (*mergePtr).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
        setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        sourceIndex += 1;
        sourcePtr = sourcePtr.offset(1);
    }
    while targetIndex < targetLength {
        (*mergePtr).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr, (*targetPtr).position as Coordinate);
        setShortReadMarkerOffset(mergePtr, (*targetPtr).offset);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        targetIndex += 1;
        targetPtr = targetPtr.offset(1);
    }
    free(targetArray as *mut c_void);
    *(*graph).nodeReadCounts.offset(targetID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh24 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh24 = mergeArray;
    } else {
        let ref mut fresh25 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh25 = ::core::ptr::null_mut::<ShortReadMarker>();
    };
}

#[inline]
pub unsafe fn injectShortReads(
    mut sourceArray: *mut ShortReadMarker,
    mut sourceLength: IDnum,
    mut target: *mut Node,
    mut graph: *mut Graph,
) {
    let mut targetID: IDnum = getNodeID(target) + (*graph).nodeCount;
    let mut targetArray: *mut ShortReadMarker = *(*graph).nodeReads.offset(targetID as isize);
    let mut targetLength: IDnum = *(*graph).nodeReadCounts.offset(targetID as isize);
    let mut targetPtr: *mut ShortReadMarker = targetArray;
    let mut sourcePtr: *mut ShortReadMarker = sourceArray;
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeLength: IDnum = 0;
    let mut targetPosition: Coordinate = 0;
    let mut sourcePosition: Coordinate = 0;
    let mut targetOffset: ShortLength = 0;
    let mut sourceOffset: ShortLength = 0;
    let mut targetIndex: IDnum = 0;
    let mut targetVal: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut sourceVal: IDnum = 0;
    if sourceLength == 0 as IDnum {
        free(sourceArray as *mut c_void);
        return;
    }
    if targetLength == 0 as IDnum {
        free(targetArray as *mut c_void);
        *(*graph).nodeReadCounts.offset(targetID as isize) = sourceLength;
        if sourceLength > 0 as IDnum {
            let ref mut fresh26 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh26 = sourceArray;
        } else {
            let ref mut fresh27 = *(*graph).nodeReads.offset(targetID as isize);
            *fresh27 = ::core::ptr::null_mut::<ShortReadMarker>();
        }
        return;
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    mergeLength = 0 as IDnum;
    sourceIndex = 0 as IDnum;
    targetIndex = 0 as IDnum;
    targetVal = (*targetPtr).readID;
    targetPosition = (*targetPtr).position as Coordinate;
    targetOffset = (*targetPtr).offset;
    sourceVal = (*sourcePtr).readID;
    sourcePosition = (*sourcePtr).position as Coordinate;
    sourceOffset = (*sourcePtr).offset;
    while sourceIndex < sourceLength && targetIndex < targetLength {
        if sourceVal < targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, sourcePosition);
            setShortReadMarkerOffset(mergePtr, sourceOffset);
            sourceIndex += 1;
            if sourceIndex < sourceLength {
                sourcePtr = sourcePtr.offset(1);
                sourceVal = (*sourcePtr).readID;
                sourcePosition = (*sourcePtr).position as Coordinate;
                sourceOffset = (*sourcePtr).offset;
            }
        } else if sourceVal == targetVal {
            (*mergePtr).readID = sourceVal;
            if sourcePosition == -(1) as Coordinate && targetPosition == -(1) as Coordinate {
                setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
                setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            } else if sourcePosition == -(1) as Coordinate {
                setShortReadMarkerPosition(mergePtr, targetPosition);
                setShortReadMarkerOffset(mergePtr, targetOffset);
            } else if targetPosition == -(1) as Coordinate {
                setShortReadMarkerPosition(mergePtr, sourcePosition);
                setShortReadMarkerOffset(mergePtr, sourceOffset);
            } else {
                // Position and offset belong together
                if (sourceOffset, sourcePosition) < (targetOffset, targetPosition) {
                    setShortReadMarkerPosition(mergePtr, sourcePosition);
                    setShortReadMarkerOffset(mergePtr, sourceOffset);
                } else {
                    setShortReadMarkerPosition(mergePtr, targetPosition);
                    setShortReadMarkerOffset(mergePtr, targetOffset);
                }
            }
            sourceIndex += 1;
            if sourceIndex < sourceLength {
                sourcePtr = sourcePtr.offset(1);
                sourceVal = (*sourcePtr).readID;
                sourcePosition = (*sourcePtr).position as Coordinate;
                sourceOffset = (*sourcePtr).offset;
            }
            targetIndex += 1;
            if targetIndex < targetLength {
                targetPtr = targetPtr.offset(1);
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        } else {
            (*mergePtr).readID = targetVal;
            setShortReadMarkerPosition(mergePtr, targetPosition);
            setShortReadMarkerOffset(mergePtr, targetOffset);
            targetIndex += 1;
            if targetIndex < targetLength {
                targetPtr = targetPtr.offset(1);
                targetVal = (*targetPtr).readID;
                targetPosition = (*targetPtr).position as Coordinate;
                targetOffset = (*targetPtr).offset;
            }
        }
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
    }
    while sourceIndex < sourceLength {
        (*mergePtr).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr, (*sourcePtr).position as Coordinate);
        setShortReadMarkerOffset(mergePtr, (*sourcePtr).offset);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        sourceIndex += 1;
        sourcePtr = sourcePtr.offset(1);
    }
    while targetIndex < targetLength {
        (*mergePtr).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr, (*targetPtr).position as Coordinate);
        setShortReadMarkerOffset(mergePtr, (*targetPtr).offset);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        targetIndex += 1;
        targetPtr = targetPtr.offset(1);
    }
    free(targetArray as *mut c_void);
    *(*graph).nodeReadCounts.offset(targetID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh28 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh28 = mergeArray;
    } else {
        let ref mut fresh29 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh29 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    free(sourceArray as *mut c_void);
}

pub unsafe fn mergeNodeReads(mut target: *mut Node, mut source: *mut Node, mut graph: *mut Graph) {
    let mut sourceID: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if (*graph).nodeReads.is_null() || source.is_null() || target.is_null() {
        return;
    }
    sourceID = getNodeID(source) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        return;
    }
    let ref mut fresh30 = *(*graph).nodeReads.offset(sourceID as isize);
    *fresh30 = ::core::ptr::null_mut::<ShortReadMarker>();
    *(*graph).nodeReadCounts.offset(sourceID as isize) = 0 as IDnum;
    injectShortReads(sourceArray, sourceLength, target, graph);
}

pub unsafe fn foldSymmetricalNodeReads(mut node: *mut Node, mut graph: *mut Graph) {
    let mut targetID: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut targetIndex: IDnum = 0;
    let mut sourceID: IDnum = 0;
    let mut sourceLength: IDnum = 0;
    let mut sourceIndex: IDnum = 0;
    let mut targetVal: IDnum = 0 as IDnum;
    let mut sourceVal: IDnum = 0 as IDnum;
    let mut mergeLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergeArray2: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourcePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetPtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut mergePtr2: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    if (*graph).nodeReads.is_null() || node.is_null() {
        return;
    }
    sourceID = getNodeID(node) + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    sourcePtr = sourceArray;
    targetID = -getNodeID(node) + (*graph).nodeCount;
    targetArray = *(*graph).nodeReads.offset(targetID as isize);
    targetLength = *(*graph).nodeReadCounts.offset(targetID as isize);
    targetPtr = targetArray;
    if sourceArray.is_null() && targetArray.is_null() {
        return;
    }
    mergeArray = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergeArray2 = mallocOrExit3(
        (sourceLength + targetLength) as size_t,
        size_of::<ShortReadMarker>() as size_t,
        c"ShortReadMarker".as_ptr(),
    ) as *mut ShortReadMarker;
    mergePtr = mergeArray;
    mergePtr2 = mergeArray2;
    mergeLength = 0 as IDnum;
    sourceIndex = 0 as IDnum;
    targetIndex = 0 as IDnum;
    if targetIndex < targetLength {
        targetVal = (*targetPtr).readID;
    }
    if sourceIndex < sourceLength {
        sourceVal = (*sourcePtr).readID;
    }
    while sourceIndex < sourceLength && targetIndex < targetLength {
        if sourceVal < targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            (*mergePtr2).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr2, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr2, -(1) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
        } else if sourceVal == targetVal {
            (*mergePtr).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            (*mergePtr2).readID = sourceVal;
            setShortReadMarkerPosition(mergePtr2, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr2, -(1) as ShortLength);
            sourceIndex += 1;
            sourcePtr = sourcePtr.offset(1);
            if sourceIndex < sourceLength {
                sourceVal = (*sourcePtr).readID;
            }
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
            }
        } else {
            (*mergePtr).readID = targetVal;
            setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
            (*mergePtr2).readID = targetVal;
            setShortReadMarkerPosition(mergePtr2, -(1) as Coordinate);
            setShortReadMarkerOffset(mergePtr2, -(1) as ShortLength);
            targetIndex += 1;
            targetPtr = targetPtr.offset(1);
            if targetIndex < targetLength {
                targetVal = (*targetPtr).readID;
            }
        }
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        mergePtr2 = mergePtr2.offset(1);
    }
    while sourceIndex < sourceLength {
        (*mergePtr).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
        setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
        (*mergePtr2).readID = (*sourcePtr).readID;
        setShortReadMarkerPosition(mergePtr2, -(1) as Coordinate);
        setShortReadMarkerOffset(mergePtr2, -(1) as ShortLength);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        mergePtr2 = mergePtr2.offset(1);
        sourceIndex += 1;
        sourcePtr = sourcePtr.offset(1);
    }
    while targetIndex < targetLength {
        (*mergePtr).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr, -(1) as Coordinate);
        setShortReadMarkerOffset(mergePtr, -(1) as ShortLength);
        (*mergePtr2).readID = (*targetPtr).readID;
        setShortReadMarkerPosition(mergePtr2, -(1) as Coordinate);
        setShortReadMarkerOffset(mergePtr2, -(1) as ShortLength);
        mergeLength += 1;
        mergePtr = mergePtr.offset(1);
        mergePtr2 = mergePtr2.offset(1);
        targetIndex += 1;
        targetPtr = targetPtr.offset(1);
    }
    free(targetArray as *mut c_void);
    *(*graph).nodeReadCounts.offset(targetID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh18 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh18 = mergeArray;
    } else {
        let ref mut fresh19 = *(*graph).nodeReads.offset(targetID as isize);
        *fresh19 = ::core::ptr::null_mut::<ShortReadMarker>();
    }
    free(sourceArray as *mut c_void);
    *(*graph).nodeReadCounts.offset(sourceID as isize) = mergeLength;
    if mergeLength > 0 as IDnum {
        let ref mut fresh20 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh20 = mergeArray2;
    } else {
        let ref mut fresh21 = *(*graph).nodeReads.offset(sourceID as isize);
        *fresh21 = ::core::ptr::null_mut::<ShortReadMarker>();
    };
}

pub unsafe fn shareReadStarts(mut target: *mut Node, mut source: *mut Node, mut graph: *mut Graph) {
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut sourceLength: IDnum = 0;
    let mut sourceID: IDnum = 0;
    if (*graph).nodeReads.is_null() {
        return;
    }
    if target.is_null() || source.is_null() {
        return;
    }
    sourceID = (*source).ID + (*graph).nodeCount;
    sourceArray = *(*graph).nodeReads.offset(sourceID as isize);
    sourceLength = *(*graph).nodeReadCounts.offset(sourceID as isize);
    if sourceArray.is_null() {
        return;
    }
    spreadReadIDs(sourceArray, sourceLength, target, graph);
}

pub unsafe fn getNodeToReadMappings(mut graph: *mut Graph) -> *mut *mut ShortReadMarker {
    return (*graph).nodeReads;
}

pub unsafe fn getShortReadMarkerID(mut marker: *mut ShortReadMarker) -> IDnum {
    return (*marker).readID;
}

#[inline]
pub unsafe fn getShortReadMarkerOffset(mut marker: *mut ShortReadMarker) -> ShortLength {
    return (*marker).offset;
}

#[inline]
pub unsafe fn setShortReadMarkerOffset(mut marker: *mut ShortReadMarker, mut offset: ShortLength) {
    (*marker).offset = offset;
}

pub unsafe fn getNodeReadCounts(mut graph: *mut Graph) -> *mut IDnum {
    return (*graph).nodeReadCounts;
}

pub unsafe fn getWordLength(mut graph: *mut Graph) -> c_int {
    return (*graph).wordLength;
}

pub unsafe fn getNodeReads(mut node: *mut Node, mut graph: *mut Graph) -> *mut ShortReadMarker {
    let mut id: IDnum = (*node).ID + (*graph).nodeCount;
    return *(*graph).nodeReads.offset(id as isize);
}

pub unsafe fn getNodeReadCount(mut node: *mut Node, mut graph: *mut Graph) -> IDnum {
    let mut id: IDnum = (*node).ID + (*graph).nodeCount;
    return *(*graph).nodeReadCounts.offset(id as isize);
}

#[inline]
pub unsafe fn getShortReadMarkerPosition(mut marker: *mut ShortReadMarker) -> Coordinate {
    return (*marker).position as Coordinate;
}

#[inline]
pub unsafe fn setShortReadMarkerPosition(
    mut marker: *mut ShortReadMarker,
    mut position: Coordinate,
) {
    if position < -(100) as Coordinate {
        return;
    }
    (*marker).position = position as IDnum;
}

pub unsafe fn getShortReadMarkerAtIndex(
    mut array: *mut ShortReadMarker,
    mut index: IDnum,
) -> *mut ShortReadMarker {
    return array.offset(index as isize) as *mut ShortReadMarker;
}

pub unsafe fn destroyGraph(mut graph: *mut Graph) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    index = 1 as IDnum;
    while index <= (*graph).nodeCount {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            destroyNode(node, graph);
        }
        index += 1;
    }
    if !(*graph).gapMarkers.is_null() {
        deactivateGapMarkers(graph);
    }
    free((*graph).nodes as *mut c_void);
    destroyRecycleBin(nodeMemory);
    destroyRecycleBin(arcMemory);
    destroyAllPassageMarkers();
    free((*graph).arcLookupTable as *mut c_void);
    free((*graph).nodeReads as *mut c_void);
    free((*graph).nodeReadCounts as *mut c_void);
    free(graph as *mut c_void);
}

pub unsafe fn setInsertLengths(
    mut graph: *mut Graph,
    mut cat: Category,
    mut insertLength: Coordinate,
    mut insertLength_std_dev: Coordinate,
) {
    // Also keeps the square below within a Coordinate
    if insertLength.unsigned_abs() as u64 > i32::MAX as u64
        || insertLength_std_dev.unsigned_abs() as u64 > i32::MAX as u64
    {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Insert length %lli with standard deviation %lli is out of range".as_ptr(),
            insertLength as c_longlong,
            insertLength_std_dev as c_longlong,
        );
    }
    (*graph).insertLengths[cat as usize] = insertLength;
    (*graph).insertLengths_var[cat as usize] =
        (insertLength_std_dev * insertLength_std_dev) as c_double;
}

pub unsafe fn getInsertLength(mut graph: *mut Graph, mut cat: Category) -> Coordinate {
    return (*graph).insertLengths[(cat as c_int / 2) as usize];
}

pub unsafe fn getInsertLength_var(mut graph: *mut Graph, mut cat: Category) -> c_double {
    return (*graph).insertLengths_var[(cat as c_int / 2) as usize];
}

pub unsafe fn activateGapMarkers(mut graph: *mut Graph) {
    (*graph).gapMarkers = callocOrExit3(
        ((*graph).nodeCount + 1 as IDnum) as size_t,
        size_of::<*mut GapMarker>() as size_t,
        c"GapMarker *".as_ptr(),
    ) as *mut *mut GapMarker;
    gapMarkerMemory = newRecycleBin(size_of::<GapMarker>() as size_t, GAPBLOCKSIZE);
}

pub unsafe fn deactivateGapMarkers(mut graph: *mut Graph) {
    free((*graph).gapMarkers as *mut c_void);
    (*graph).gapMarkers = ::core::ptr::null_mut::<*mut GapMarker>();
    destroyRecycleBin(gapMarkerMemory);
    gapMarkerMemory = ::core::ptr::null_mut::<RecycleBin>();
}

unsafe fn allocateGapMarker() -> *mut GapMarker {
    return allocatePointer(gapMarkerMemory) as *mut GapMarker;
}

pub unsafe fn appendGap(mut node: *mut Node, mut length: Coordinate, mut graph: *mut Graph) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut marker: *mut GapMarker = allocateGapMarker();
    let mut tmp: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    (*marker).length = length as IDnum;
    if nodeID > 0 as IDnum {
        (*marker).position = (*node).length;
        (*marker).next = *(*graph).gapMarkers.offset(nodeID as isize);
        let ref mut fresh31 = *(*graph).gapMarkers.offset(nodeID as isize);
        *fresh31 = marker;
    } else {
        tmp = *(*graph).gapMarkers.offset(-nodeID as isize);
        while !tmp.is_null() {
            (*tmp).position = ((*tmp).position as c_long + length as c_long) as IDnum;
            tmp = (*tmp).next;
        }
        (*marker).position = 0 as IDnum;
        (*marker).next = *(*graph).gapMarkers.offset(-nodeID as isize);
        let ref mut fresh32 = *(*graph).gapMarkers.offset(-nodeID as isize);
        *fresh32 = marker;
    }
    addBufferToDescriptor(node, length);
}

pub unsafe fn appendNodeGaps(
    mut destination: *mut Node,
    mut source: *mut Node,
    mut graph: *mut Graph,
) {
    let mut destinationID: IDnum = getNodeID(destination);
    let mut sourceID: IDnum = getNodeID(source);
    let mut marker: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    if (*graph).gapMarkers.is_null() {
        return;
    }
    if destinationID > 0 as IDnum && sourceID > 0 as IDnum {
        marker = *(*graph).gapMarkers.offset(sourceID as isize);
        while !marker.is_null() {
            (*marker).position =
                ((*marker).position as IDnum + (*destination).length as IDnum) as IDnum;
            marker = (*marker).next;
        }
    } else if destinationID > 0 as IDnum && sourceID < 0 as IDnum {
        sourceID = -sourceID;
        marker = *(*graph).gapMarkers.offset(sourceID as isize);
        while !marker.is_null() {
            (*marker).position =
                (*source).length + (*destination).length - (*marker).position - (*marker).length;
            marker = (*marker).next;
        }
    } else if destinationID < 0 as IDnum && sourceID > 0 as IDnum {
        destinationID = -destinationID;
        marker = *(*graph).gapMarkers.offset(destinationID as isize);
        while !marker.is_null() {
            (*marker).position = ((*marker).position as IDnum + (*source).length as IDnum) as IDnum;
            marker = (*marker).next;
        }
        marker = *(*graph).gapMarkers.offset(sourceID as isize);
        while !marker.is_null() {
            (*marker).position = (*source).length - (*marker).position - (*marker).length;
            marker = (*marker).next;
        }
    } else {
        destinationID = -destinationID;
        sourceID = -sourceID;
        marker = *(*graph).gapMarkers.offset(destinationID as isize);
        while !marker.is_null() {
            (*marker).position = ((*marker).position as IDnum + (*source).length as IDnum) as IDnum;
            marker = (*marker).next;
        }
    }
    if (*(*graph).gapMarkers.offset(destinationID as isize)).is_null() {
        let ref mut fresh33 = *(*graph).gapMarkers.offset(destinationID as isize);
        *fresh33 = *(*graph).gapMarkers.offset(sourceID as isize);
    } else {
        marker = *(*graph).gapMarkers.offset(destinationID as isize);
        while !(*marker).next.is_null() {
            marker = (*marker).next;
        }
        (*marker).next = *(*graph).gapMarkers.offset(sourceID as isize);
    }
    let ref mut fresh34 = *(*graph).gapMarkers.offset(sourceID as isize);
    *fresh34 = ::core::ptr::null_mut::<GapMarker>();
}

pub unsafe fn getGap(mut node: *mut Node, mut graph: *mut Graph) -> *mut GapMarker {
    let mut nodeID: IDnum = getNodeID(node);
    if (*graph).gapMarkers.is_null() {
        return ::core::ptr::null_mut::<GapMarker>();
    }
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    return *(*graph).gapMarkers.offset(nodeID as isize);
}

pub unsafe fn getNextGap(mut marker: *mut GapMarker) -> *mut GapMarker {
    return (*marker).next;
}

pub unsafe fn getGapStart(mut marker: *mut GapMarker) -> Coordinate {
    return (*marker).position as Coordinate;
}

pub unsafe fn getGapFinish(mut marker: *mut GapMarker) -> Coordinate {
    return ((*marker).position + (*marker).length) as Coordinate;
}

pub unsafe fn reallocateNodeDescriptor(mut node: *mut Node, mut length: Coordinate) {
    let mut arrayLength: Coordinate = 0;
    let mut index: Coordinate = 0;
    let mut shift: Coordinate = 0;
    let mut twin: *mut Node = (*node).twinNode;
    let mut array: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut nucleotide: Nucleotide = 0;
    if length < (*node).length as Coordinate {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Sum of node lengths smaller than first!".as_ptr(),
        );
    }
    shift = length - (*node).length as Coordinate;
    arrayLength = length / 4 as Coordinate;
    if length % 4 as Coordinate != 0 {
        arrayLength += 1;
    }
    (*node).descriptor = reallocOrExit4(
        (*node).descriptor as *mut c_void,
        arrayLength as size_t,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    array = callocOrExit3(
        arrayLength as size_t,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    index = ((*node).length - 1 as IDnum) as Coordinate;
    while index >= 0 as Coordinate {
        nucleotide = getNucleotideInDescriptor((*twin).descriptor, index);
        writeNucleotideInDescriptor(nucleotide, array, index + shift);
        index -= 1;
    }
    free((*twin).descriptor as *mut c_void);
    (*twin).descriptor = array;
}

pub unsafe fn doubleStrandedGraph(mut graph: *mut Graph) -> boolean {
    return (*graph).double_stranded;
}

pub use crate::src::globals::CATEGORIES;

pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    arcMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
    nodeMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
    gapMarkerMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
}
