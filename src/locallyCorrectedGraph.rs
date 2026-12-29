// Rust translation of Velvet src/locallyCorrectedGraph.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::dfibHeap::{
    destroyDHeap, insertNodeIntoDHeap, newDFibHeap, removeNextNodeFromDHeap, replaceKeyInDHeap,
};
#[allow(unused_imports)]
use crate::src::graph::{
    appendNodeSequence, getArc, getDestination, getMultiplicity, getNextArc, getNodeID,
    getNodeLength, getNodeStatus, getTwinNode, getUniqueness, getWordLength, nodeCount,
};
#[allow(unused_imports)]
use crate::src::passageMarker::{
    addUncertainPassageMarker, connectPassageMarkers, destroyPassageMarker, getNextInSequence,
    getNode, isTerminal, setPassageMarkerStatus,
};
#[allow(unused_imports)]
use crate::src::shortReadPairs::{getMarkedNodeList, handicapNode};
#[allow(unused_imports)]
use crate::src::tightString::{
    destroyTightString, getLength, getNucleotide, newTightString, setTightStringLength,
};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Nucleotide;
pub use crate::src::globals::Time;

pub type Codon = c_uchar;
pub type TightString = tString_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type PassageMarkerI = ArrayIdx;
pub type DFibHeap = dfibheap;
pub type DFibHeapNode = dfibheap_el;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct nodeList_st {
    pub node: *mut Node,
    pub previous: *mut NodeList,
    pub next: *mut NodeList,
}
pub type NodeList = nodeList_st;
pub const NULL_IDX: c_int = 0;
static INDEL: Time = 0 as Time;
static SIM: [[Time; 4]; 4] = [
    [1 as Time, 0 as Time, 0 as Time, 0 as Time],
    [0 as Time, 1 as Time, 0 as Time, 0 as Time],
    [0 as Time, 0 as Time, 1 as Time, 0 as Time],
    [0 as Time, 0 as Time, 0 as Time, 1 as Time],
];
static mut MAXREADLENGTH: c_int = 100;
static mut MAXNODELENGTH: c_int = 200;
static mut MAXDIVERGENCE: c_double = 0.2f64;
static mut MAXGAPS: c_int = 3;
static mut times: *mut Time = ::core::ptr::null::<Time>() as *mut Time;
static mut previous: *mut *mut Node = ::core::ptr::null::<*mut Node>() as *mut *mut Node;
static mut dheapNodes: *mut *mut DFibHeapNode =
    ::core::ptr::null::<*mut DFibHeapNode>() as *mut *mut DFibHeapNode;
static mut dheap: *mut DFibHeap = ::core::ptr::null::<DFibHeap>() as *mut DFibHeap;
static mut fastSequence: *mut TightString = ::core::ptr::null::<TightString>() as *mut TightString;
static mut slowSequence: *mut TightString = ::core::ptr::null::<TightString>() as *mut TightString;
static mut WORDLENGTH: c_int = 0;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut start: *mut Node = ::core::ptr::null::<Node>() as *mut Node;
static mut fastPath: PassageMarkerI = 0;
static mut slowPath: PassageMarkerI = 0;
static mut Fmatrix: *mut *mut c_double = ::core::ptr::null::<*mut c_double>() as *mut *mut c_double;
unsafe fn setNodeTime(mut node: *mut Node, mut time: Time) {
    *times.offset((getNodeID(node) + nodeCount(graph)) as isize) = time;
}
unsafe fn getNodeTime(mut node: *mut Node) -> Time {
    return *times.offset((getNodeID(node) + nodeCount(graph)) as isize);
}
unsafe fn getNodePrevious(mut node: *mut Node) -> *mut Node {
    return *previous.offset((getNodeID(node) + nodeCount(graph)) as isize);
}
unsafe fn isPreviousToNode(mut previous_0: *mut Node, mut target: *mut Node) -> boolean {
    let mut currentNode: *mut Node = target;
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut targetTime: Time = getNodeTime(target);
    loop {
        if currentNode == previous_0 {
            return true_0 as boolean;
        }
        if currentNode == previousNode {
            return false_0 as boolean;
        }
        if getNodeID(currentNode) > nodeCount(graph) || getNodeID(currentNode) < -nodeCount(graph) {
            velvetLog!(
                c"Node ID??? %li %li\n".as_ptr(),
                getNodeID(currentNode) as c_long,
                getNodeID(previousNode) as c_long,
            );
        }
        if getNodeTime(currentNode) != targetTime {
            return false_0 as boolean;
        }
        previousNode = currentNode;
        currentNode = getNodePrevious(currentNode);
    }
}
unsafe fn extractSequence(mut path: PassageMarkerI, mut sequence: *mut TightString) -> boolean {
    let mut marker: PassageMarkerI = 0;
    let mut seqLength: Coordinate = 0 as Coordinate;
    let mut writeIndex: Coordinate = 0 as Coordinate;
    marker = getNextInSequence(path);
    while isTerminal(marker) == 0 {
        seqLength = (seqLength as c_long + getNodeLength(getNode(marker)) as c_long) as Coordinate;
        marker = getNextInSequence(marker);
    }
    if seqLength > MAXREADLENGTH as Coordinate {
        return false_0 as boolean;
    } else {
        setTightStringLength(sequence, seqLength);
    }
    marker = getNextInSequence(path);
    while isTerminal(marker) == 0 {
        appendNodeSequence(getNode(marker), sequence, writeIndex);
        writeIndex =
            (writeIndex as c_long + getNodeLength(getNode(marker)) as c_long) as Coordinate;
        marker = getNextInSequence(marker);
    }
    return true_0 as boolean;
}
unsafe fn max(mut A: Time, mut B: Time, mut C: Time) -> Time {
    if A >= B && A >= C {
        return A;
    } else if B >= C {
        return B;
    } else {
        return C;
    };
}
unsafe fn compareSequences(
    mut sequence1: *mut TightString,
    mut sequence2: *mut TightString,
) -> boolean {
    let mut i: Coordinate = 0;
    let mut j: Coordinate = 0;
    let mut length1: Coordinate = getLength(sequence1) as Coordinate;
    let mut length2: Coordinate = getLength(sequence2) as Coordinate;
    let mut maxLength: Coordinate = 0;
    let mut Choice1: Time = 0.;
    let mut Choice2: Time = 0.;
    let mut Choice3: Time = 0.;
    let mut maxScore: Time = 0.;
    if length1 == 0 as Coordinate || length2 == 0 as Coordinate {
        return false_0 as boolean;
    }
    maxLength = if length1 > length2 { length1 } else { length2 };
    if length1 < WORDLENGTH as Coordinate || length2 < WORDLENGTH as Coordinate {
        if maxLength - length1 > MAXGAPS as Coordinate
            || maxLength - length2 > MAXGAPS as Coordinate
        {
            return false_0 as boolean;
        }
    }
    i = 0 as Coordinate;
    while i <= length1 {
        *(*Fmatrix.offset(i as isize)).offset(0 as isize) = 0 as c_double;
        i += 1;
    }
    j = 0 as Coordinate;
    while j <= length2 {
        *(*Fmatrix.offset(0 as isize)).offset(j as isize) = 0 as c_double;
        j += 1;
    }
    i = 1 as Coordinate;
    while i <= length1 {
        j = 1 as Coordinate;
        while j <= length2 {
            Choice1 = *(*Fmatrix.offset((i - 1 as Coordinate) as isize))
                .offset((j - 1 as Coordinate) as isize) as Time
                + SIM[getNucleotide(i - 1 as Coordinate, sequence1) as c_int as usize]
                    [getNucleotide(j - 1 as Coordinate, sequence2) as c_int as usize];
            Choice2 = *(*Fmatrix.offset((i - 1 as Coordinate) as isize)).offset(j as isize) as Time
                + INDEL;
            Choice3 = *(*Fmatrix.offset(i as isize)).offset((j - 1 as Coordinate) as isize) as Time
                + INDEL;
            *(*Fmatrix.offset(i as isize)).offset(j as isize) =
                max(Choice1, Choice2, Choice3) as c_double;
            j += 1;
        }
        i += 1;
    }
    maxScore = *(*Fmatrix.offset(length1 as isize)).offset(length2 as isize) as Time;
    if maxScore < (maxLength - MAXGAPS as Coordinate) as c_double {
        return false_0 as boolean;
    }
    if 1 as c_double - maxScore as c_double / maxLength as c_double > MAXDIVERGENCE {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
unsafe fn destroyPaths() {
    let mut marker: PassageMarkerI = 0;
    while slowPath != NULL_IDX as PassageMarkerI {
        marker = slowPath;
        slowPath = getNextInSequence(marker);
        destroyPassageMarker(marker);
    }
    while fastPath != NULL_IDX as PassageMarkerI {
        marker = fastPath;
        fastPath = getNextInSequence(marker);
        destroyPassageMarker(marker);
    }
}
unsafe fn cleanUpRedundancy_local() {
    let mut current: PassageMarkerI = 0;
    current = getNextInSequence(slowPath);
    while isTerminal(current) == 0 {
        handicapNode(getNode(current));
        current = getNextInSequence(current);
    }
    destroyPaths();
}
unsafe fn comparePaths_local(mut destination: *mut Node, mut origin: *mut Node) {
    let mut slowLength: IDnum = 0;
    let mut fastLength: IDnum = 0;
    let mut fastNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut slowNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut i: IDnum = 0;
    let mut marker: PassageMarkerI = 0;
    fastLength = 0 as IDnum;
    slowLength = fastLength;
    fastNode = destination;
    slowNode = origin;
    while fastNode != slowNode {
        if getNodeTime(fastNode) > getNodeTime(slowNode) {
            fastLength += 1;
            fastNode = getNodePrevious(fastNode);
        } else if getNodeTime(fastNode) < getNodeTime(slowNode) {
            slowLength += 1;
            slowNode = getNodePrevious(slowNode);
        } else if isPreviousToNode(slowNode, fastNode) != 0 {
            while fastNode != slowNode {
                fastLength += 1;
                fastNode = getNodePrevious(fastNode);
            }
        } else if isPreviousToNode(fastNode, slowNode) != 0 {
            while slowNode != fastNode {
                slowLength += 1;
                slowNode = getNodePrevious(slowNode);
            }
        } else {
            fastLength += 1;
            fastNode = getNodePrevious(fastNode);
            slowLength += 1;
            slowNode = getNodePrevious(slowNode);
        }
        if slowLength > MAXNODELENGTH as IDnum || fastLength > MAXNODELENGTH as IDnum {
            return;
        }
    }
    if fastLength == 0 as IDnum {
        return;
    }
    fastPath = addUncertainPassageMarker(1 as IDnum, destination);
    setPassageMarkerStatus(fastPath, true_0 as boolean);
    i = 0 as IDnum;
    while i < fastLength {
        marker = addUncertainPassageMarker(1 as IDnum, getNodePrevious(getNode(fastPath)));
        setPassageMarkerStatus(marker, true_0 as boolean);
        connectPassageMarkers(marker, fastPath, graph);
        fastPath = marker;
        i += 1;
    }
    slowPath = addUncertainPassageMarker(2 as IDnum, destination);
    setPassageMarkerStatus(slowPath, true_0 as boolean);
    marker = addUncertainPassageMarker(2 as IDnum, origin);
    setPassageMarkerStatus(marker, true_0 as boolean);
    connectPassageMarkers(marker, slowPath, graph);
    slowPath = marker;
    i = 0 as IDnum;
    while i < slowLength {
        marker = addUncertainPassageMarker(2 as IDnum, getNodePrevious(getNode(slowPath)));
        setPassageMarkerStatus(marker, true_0 as boolean);
        connectPassageMarkers(marker, slowPath, graph);
        slowPath = marker;
        i += 1;
    }
    if extractSequence(fastPath, fastSequence) == 0 || extractSequence(slowPath, slowSequence) == 0
    {
        destroyPaths();
        return;
    }
    if compareSequences(fastSequence, slowSequence) != 0 {
        cleanUpRedundancy_local();
        return;
    }
    destroyPaths();
}
unsafe fn tourBusArc_local(mut origin: *mut Node, mut arc: *mut Arc, mut originTime: Time) {
    let mut destination: *mut Node = getDestination(arc);
    let mut arcTime: Time = 0.;
    let mut totalTime: Time = 0.;
    let mut destinationTime: Time = 0.;
    let mut nodeIndex: IDnum = getNodeID(destination) + nodeCount(graph);
    let mut oldPrevious: *mut Node = *previous.offset(nodeIndex as isize);
    if oldPrevious == origin {
        return;
    }
    arcTime = getNodeLength(origin) as Time / getMultiplicity(arc) as Time;
    totalTime = originTime + arcTime;
    destinationTime = *times.offset(nodeIndex as isize);
    if destinationTime == -(1) as c_double {
        setNodeTime(destination, totalTime);
        let ref mut fresh13 = *dheapNodes.offset(nodeIndex as isize);
        *fresh13 = insertNodeIntoDHeap(dheap, totalTime, destination);
        let ref mut fresh14 = *previous.offset(nodeIndex as isize);
        *fresh14 = origin;
        return;
    } else if destinationTime > totalTime {
        if (*dheapNodes.offset(nodeIndex as isize)).is_null() {
            return;
        }
        setNodeTime(destination, totalTime);
        replaceKeyInDHeap(dheap, *dheapNodes.offset(nodeIndex as isize), totalTime);
        let ref mut fresh15 = *previous.offset(nodeIndex as isize);
        *fresh15 = origin;
        comparePaths_local(destination, oldPrevious);
        return;
    } else {
        comparePaths_local(destination, origin);
    };
}
unsafe fn tourBusNode_local(mut node: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nodeTime: Time = getNodeTime(node);
    arc = getArc(node);
    while !arc.is_null() {
        if !(getNodeStatus(getDestination(arc)) as c_int != 1) {
            tourBusArc_local(node, arc, nodeTime);
            if getNodeStatus(node) as c_int != 1 {
                break;
            }
        }
        arc = getNextArc(arc);
    }
}
unsafe fn isLocalDeadEnd(mut node: *mut Node) -> boolean {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    arc = getArc(node);
    while !arc.is_null() {
        if getNodeStatus(getDestination(arc)) as c_int == 1 {
            return false_0 as boolean;
        }
        arc = getNextArc(arc);
    }
    return true_0 as boolean;
}
unsafe fn isLocalTwinDeadEnd(mut node: *mut Node) -> boolean {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    arc = getArc(getTwinNode(node));
    while !arc.is_null() {
        if getNodeStatus(getTwinNode(getDestination(arc))) as c_int == 1 {
            return false_0 as boolean;
        }
        arc = getNextArc(arc);
    }
    return true_0 as boolean;
}
unsafe fn clipTipsVeryHardLocally() {
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut next: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut current: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut modified: boolean = true_0 as boolean;
    while modified != 0 {
        modified = false_0 as boolean;
        nodeList = getMarkedNodeList();
        while !nodeList.is_null() {
            next = (*nodeList).next;
            current = (*nodeList).node;
            if !(current.is_null() || getNodeStatus(current) as c_int != 1) {
                if !(getUniqueness(current) != 0) {
                    if isLocalDeadEnd(current) as c_int != 0
                        || isLocalTwinDeadEnd(current) as c_int != 0
                    {
                        handicapNode(current);
                        modified = true_0 as boolean;
                    }
                }
            }
            nodeList = next;
        }
    }
}
unsafe fn tourBus_local(mut startingPoint: *mut Node) {
    let mut currentNode: *mut Node = startingPoint;
    let mut nodeID: IDnum = getNodeID(startingPoint) + nodeCount(graph);
    *times.offset(nodeID as isize) = 0 as Time;
    let ref mut fresh11 = *previous.offset(nodeID as isize);
    *fresh11 = currentNode;
    while !currentNode.is_null() {
        let ref mut fresh12 =
            *dheapNodes.offset((getNodeID(currentNode) + nodeCount(graph)) as isize);
        *fresh12 = ::core::ptr::null_mut::<DFibHeapNode>();
        tourBusNode_local(currentNode);
        currentNode = removeNextNodeFromDHeap(dheap);
    }
}
pub unsafe fn prepareGraphForLocalCorrections(mut argGraph: *mut Graph) {
    let mut nodes: IDnum = nodeCount(argGraph);
    let mut index: IDnum = 0;
    graph = argGraph;
    WORDLENGTH = getWordLength(graph);
    velvetLog!(
        c"Preparing to correct graph with cutoff %f\n".as_ptr(),
        MAXDIVERGENCE,
    );
    times = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        size_of::<Time>() as size_t,
        c"Time".as_ptr(),
    ) as *mut Time;
    previous = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        size_of::<*mut Node>() as size_t,
        c"Node *".as_ptr(),
    ) as *mut *mut Node;
    dheapNodes = mallocOrExit3(
        (2 as IDnum * nodes + 1 as IDnum) as size_t,
        size_of::<*mut DFibHeapNode>() as size_t,
        c"DFibHeapNode *".as_ptr(),
    ) as *mut *mut DFibHeapNode;
    dheap = newDFibHeap();
    fastSequence = newTightString(MAXREADLENGTH as Coordinate);
    slowSequence = newTightString(MAXREADLENGTH as Coordinate);
    index = 0 as IDnum;
    while index < 2 as IDnum * nodeCount(graph) + 1 as IDnum {
        *times.offset(index as isize) = -(1) as Time;
        let ref mut fresh6 = *dheapNodes.offset(index as isize);
        *fresh6 = ::core::ptr::null_mut::<DFibHeapNode>();
        let ref mut fresh7 = *previous.offset(index as isize);
        *fresh7 = ::core::ptr::null_mut::<Node>();
        index += 1;
    }
    Fmatrix = callocOrExit3(
        MAXREADLENGTH as size_t + 1,
        size_of::<*mut c_double>() as size_t,
        c"double *".as_ptr(),
    ) as *mut *mut c_double;
    index = 0 as IDnum;
    while index <= MAXREADLENGTH as IDnum {
        let ref mut fresh8 = *Fmatrix.offset(index as isize);
        *fresh8 = callocOrExit3(
            MAXREADLENGTH as size_t + 1,
            size_of::<c_double>() as size_t,
            c"double".as_ptr(),
        ) as *mut c_double;
        index += 1;
    }
}
pub unsafe fn correctGraphLocally(mut argStart: *mut Node) {
    let mut nodeIndex: IDnum = 0;
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    start = argStart;
    clipTipsVeryHardLocally();
    nodeList = getMarkedNodeList();
    while !nodeList.is_null() {
        nodeIndex = getNodeID((*nodeList).node) + nodeCount(graph);
        *times.offset(nodeIndex as isize) = -(1) as Time;
        let ref mut fresh9 = *dheapNodes.offset(nodeIndex as isize);
        *fresh9 = ::core::ptr::null_mut::<DFibHeapNode>();
        let ref mut fresh10 = *previous.offset(nodeIndex as isize);
        *fresh10 = ::core::ptr::null_mut::<Node>();
        nodeList = (*nodeList).next;
    }
    tourBus_local(start);
}
pub unsafe fn deactivateLocalCorrectionSettings() {
    velvetLog!(c"Deactivating local correction settings\n".as_ptr(),);
    let mut index: IDnum = 0;
    index = 0 as IDnum;
    while index <= MAXREADLENGTH as IDnum {
        free(*Fmatrix.offset(index as isize) as *mut c_void);
        index += 1;
    }
    free(Fmatrix as *mut c_void);
    free(times as *mut c_void);
    free(previous as *mut c_void);
    free(dheapNodes as *mut c_void);
    destroyDHeap(dheap);
    destroyTightString(fastSequence);
    destroyTightString(slowSequence);
}
pub unsafe fn setLocalMaxReadLength(mut value: c_int) {
    MAXREADLENGTH = value;
    MAXNODELENGTH = value.saturating_mul(2);
}
pub unsafe fn setLocalMaxGaps(mut value: c_int) {
    MAXGAPS = value;
}
pub unsafe fn setLocalMaxDivergence(mut value: c_double) {
    MAXDIVERGENCE = value;
}

pub use crate::src::dfib::dfibheap;
pub use crate::src::dfib::dfibheap_el;
pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphStats::tString_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    MAXREADLENGTH = 100;
    MAXNODELENGTH = 200;
    MAXDIVERGENCE = 0.2f64;
    MAXGAPS = 3;
    times = ::core::ptr::null::<Time>() as *mut Time;
    previous = ::core::ptr::null::<*mut Node>() as *mut *mut Node;
    dheapNodes = ::core::ptr::null::<*mut DFibHeapNode>() as *mut *mut DFibHeapNode;
    dheap = ::core::ptr::null::<DFibHeap>() as *mut DFibHeap;
    fastSequence = ::core::ptr::null::<TightString>() as *mut TightString;
    slowSequence = ::core::ptr::null::<TightString>() as *mut TightString;
    WORDLENGTH = 0;
    graph = ::core::ptr::null::<Graph>() as *mut Graph;
    start = ::core::ptr::null::<Node>() as *mut Node;
    fastPath = 0;
    slowPath = 0;
    Fmatrix = ::core::ptr::null::<*mut c_double>() as *mut *mut c_double;
}
