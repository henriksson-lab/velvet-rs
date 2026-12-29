// Rust translation of Velvet src/readCoherentGraph.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::concatenatedGraph::concatenateReadStarts;
#[allow(unused_imports)]
use crate::src::graph::{
    appendDescriptors, appendSequence, arcCount, createAnalogousArc, destroyArc, destroyNode,
    getArc, getDestination, getMarker, getNextArc, getNodeInGraph, getNodeLength, getNodeReadCount,
    getNodeReads, getNodeStatus, getShortReadMarkerAtIndex, getShortReadMarkerPosition,
    getTotalCoverage, getTwinNode, getUniqueness, getVirtualCoverage, getWordLength,
    incrementVirtualCoverage, nodeCount, readStartsAreActivated, renumberNodes, resetNodeStatus,
    setShortReadMarkerPosition, setSingleNodeStatus, setUniqueness,
};
#[cfg(not(feature = "single-coverage"))]
#[allow(unused_imports)]
use crate::src::graph::{getOriginalVirtualCoverage, incrementOriginalVirtualCoverage};
#[allow(unused_imports)]
use crate::src::passageMarker::{
    destroyPassageMarker, disconnectNextPassageMarker, extractPassageMarker, getFinishOffset,
    getNextInNode, getNextInSequence, getNode, getPassageMarkerFinish, getPassageMarkerLength,
    getPassageMarkerSequenceID, getPassageMarkerStart, getPreviousInSequence, getStartOffset,
    getTwinMarker, incrementFinishOffset, isInitial, isTerminal, newPassageMarker, setFinishOffset,
    transposePassageMarker,
};
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};

pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Probability;
pub use crate::src::globals::Quality;
pub type TightString = tString_st;

pub type ReadSet = readSet_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;

pub type PassageMarkerList = passageList_st;
pub type RecycleBin = recycleBin_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct rb_connection_st {
    pub node: *mut Node,
    pub marker: PassageMarkerI,
    pub next: *mut RBConnection,
    pub offset: Coordinate,
    pub multiplicity: IDnum,
}
pub type RBConnection = rb_connection_st;
pub const NULL_IDX: c_int = 0;
pub const LONG_NODE_CUTOFF: c_int = 50;
pub const LN2: c_double = 0.693147f64;
pub const PROBABILITY_CUTOFF: c_int = 5;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut path: PassageMarkerI = NULL_IDX as PassageMarkerI;
static mut listMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
static mut expected_coverage: c_double = 1 as c_double;
static mut sequences: *mut TightString = ::core::ptr::null::<TightString>() as *mut TightString;
static mut MULTIPLICITY_CUTOFF: c_int = 2;
static mut multCounter: IDnum = 0 as IDnum;
static mut dbgCounter: IDnum = 0 as IDnum;
static mut nullCounter: IDnum = 0 as IDnum;
static mut nodeListMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
pub const BLOCKSIZE: c_int = 1000;
unsafe fn allocateRBConnection() -> *mut RBConnection {
    if nodeListMemory.is_null() {
        nodeListMemory = newRecycleBin(size_of::<RBConnection>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(nodeListMemory) as *mut RBConnection;
}
unsafe fn deallocateRBConnection(mut nodeList: *mut RBConnection) {
    deallocatePointer(nodeListMemory, nodeList as *mut c_void);
}
pub unsafe extern "C" fn isUniqueSolexa(mut node: *mut Node) -> boolean {
    let mut nodeLength: Coordinate = getNodeLength(node);
    let mut nodeCoverage: Coordinate = 0;
    let mut nodeDensity: c_double = 0.;
    let mut probability: c_double = 0.;
    nodeCoverage = getTotalCoverage(node);
    if nodeLength > LONG_NODE_CUTOFF as Coordinate {
        nodeDensity = nodeCoverage as c_double / nodeLength as c_double;
        probability = LN2 / 2 as c_double
            + nodeLength as c_double / (2 as c_double * expected_coverage)
                * (expected_coverage * expected_coverage
                    - nodeDensity * nodeDensity / 2 as c_double);
        return (probability > PROBABILITY_CUTOFF as c_double) as c_int as boolean;
    }
    return false_0 as boolean;
}
unsafe fn identifyUniqueNodes(
    mut isUniqueFunction: Option<unsafe extern "C" fn(*mut Node) -> boolean>,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counter: IDnum = 0 as IDnum;
    velvetLog!(c"Identifying unique nodes\n".as_ptr());
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            setUniqueness(
                node,
                isUniqueFunction.expect("non-null function pointer")(node),
            );
            if getUniqueness(node) != 0 {
                counter += 1;
            }
        }
        index += 1;
    }
    velvetLog!(
        c"Done, %li unique nodes counted\n".as_ptr(),
        counter as c_long,
    );
}
unsafe fn uniqueNodesConnect(mut startingNode: *mut Node) -> boolean {
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut startMarker: PassageMarkerI = 0;
    let mut currentMarker: PassageMarkerI = 0;
    let mut newList: *mut RBConnection = ::core::ptr::null_mut::<RBConnection>();
    let mut list: *mut RBConnection = ::core::ptr::null_mut::<RBConnection>();
    let mut multipleHits: boolean = false_0 as boolean;
    if arcCount(startingNode) == 0 {
        return false_0 as boolean;
    }
    if getMarker(startingNode) == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    dbgCounter += 1;
    startMarker = getMarker(startingNode);
    while startMarker != NULL_IDX as PassageMarkerI {
        if !(getFinishOffset(startMarker) > (2 * getWordLength(graph)) as Coordinate) {
            currentMarker = getNextInSequence(startMarker);
            while currentMarker != NULL_IDX as PassageMarkerI {
                if getUniqueness(getNode(currentMarker)) == 0 {
                    currentMarker = getNextInSequence(currentMarker);
                } else if getNodeStatus(getNode(currentMarker)) != 0 {
                    if getStartOffset(currentMarker) > (2 * getWordLength(graph)) as Coordinate {
                        break;
                    }
                    newList = list;
                    while !newList.is_null() {
                        if (*newList).node == getNode(currentMarker) {
                            (*newList).multiplicity += 1;
                            // Prefer the read that leaves out the least of the two nodes
                            if getFinishOffset(startMarker) + getStartOffset(currentMarker)
                                < (*newList).offset
                            {
                                (*newList).offset =
                                    getFinishOffset(startMarker) + getStartOffset(currentMarker);
                                (*newList).marker = startMarker;
                            }
                            break;
                        } else {
                            newList = (*newList).next;
                        }
                    }
                    if newList.is_null() {
                        abort();
                    }
                    break;
                } else {
                    if getStartOffset(currentMarker) > (2 * getWordLength(graph)) as Coordinate {
                        break;
                    }
                    setSingleNodeStatus(getNode(currentMarker), true_0 as boolean);
                    newList = allocateRBConnection();
                    (*newList).node = getNode(currentMarker);
                    (*newList).multiplicity = 1 as IDnum;
                    (*newList).marker = startMarker;
                    (*newList).offset =
                        getFinishOffset(startMarker) + getStartOffset(currentMarker);
                    (*newList).next = list;
                    list = newList;
                    break;
                }
            }
        }
        startMarker = getNextInNode(startMarker);
    }
    while !list.is_null() {
        newList = list;
        list = (*newList).next;
        setSingleNodeStatus((*newList).node, false_0 as boolean);
        if (*newList).multiplicity >= MULTIPLICITY_CUTOFF as IDnum {
            if destination.is_null() {
                destination = (*newList).node;
                path = (*newList).marker;
            } else if destination != (*newList).node {
                multipleHits = true_0 as boolean;
            }
        }
        deallocateRBConnection(newList);
    }
    if multipleHits != 0 {
        multCounter += 1;
        setUniqueness(startingNode, false_0 as boolean);
        return false_0 as boolean;
    }
    if destination.is_null()
        || destination == startingNode
        || destination == getTwinNode(startingNode)
    {
        nullCounter += 1;
        return false_0 as boolean;
    }
    startMarker = getMarker(getTwinNode(destination));
    while startMarker != NULL_IDX as PassageMarkerI {
        if !(getFinishOffset(startMarker) > (2 * getWordLength(graph)) as Coordinate) {
            currentMarker = getNextInSequence(startMarker);
            while currentMarker != NULL_IDX as PassageMarkerI {
                if getUniqueness(getNode(currentMarker)) == 0 {
                    currentMarker = getNextInSequence(currentMarker);
                } else if getNodeStatus(getNode(currentMarker)) != 0 {
                    if getStartOffset(currentMarker) > (2 * getWordLength(graph)) as Coordinate {
                        break;
                    }
                    newList = list;
                    while !newList.is_null() {
                        if (*newList).node == getNode(currentMarker) {
                            (*newList).multiplicity += 1;
                            break;
                        } else {
                            newList = (*newList).next;
                        }
                    }
                    if newList.is_null() {
                        abort();
                    }
                    break;
                } else {
                    if getStartOffset(currentMarker) > (2 * getWordLength(graph)) as Coordinate {
                        break;
                    }
                    setSingleNodeStatus(getNode(currentMarker), true_0 as boolean);
                    newList = allocateRBConnection();
                    (*newList).node = getNode(currentMarker);
                    (*newList).multiplicity = 1 as IDnum;
                    (*newList).next = list;
                    list = newList;
                    break;
                }
            }
        }
        startMarker = getNextInNode(startMarker);
    }
    while !list.is_null() {
        newList = list;
        list = (*newList).next;
        setSingleNodeStatus((*newList).node, false_0 as boolean);
        if (*newList).multiplicity >= MULTIPLICITY_CUTOFF as IDnum
            && (*newList).node != getTwinNode(startingNode)
        {
            multipleHits = true_0 as boolean;
        }
        deallocateRBConnection(newList);
    }
    if multipleHits != 0 {
        multCounter += 1;
        setUniqueness(destination, false_0 as boolean);
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
unsafe fn goesToNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut current: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(marker);
    let mut twinStart: *mut Node = getTwinNode(start);
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    current = getNextInSequence(marker);
    while current != NULL_IDX as PassageMarkerI {
        currentNode = getNode(current);
        if currentNode == start || currentNode == twinStart {
            return false_0 as boolean;
        } else if currentNode == node {
            return true_0 as boolean;
        } else if getUniqueness(currentNode) != 0 {
            return false_0 as boolean;
        }
        current = getNextInSequence(current);
    }
    return false_0 as boolean;
}
/// nextLength is what the bypass grew by, nextOffset what was left out at the end
/// of nextNode: a repeat is copied from the read, which can differ from the node
/// or cover only a part of it.
unsafe fn updateMembers(
    mut bypass_0: *mut Node,
    mut nextNode: *mut Node,
    mut nextLength: Coordinate,
    mut nextOffset: Coordinate,
) {
    let mut marker: PassageMarkerI = 0;
    let mut next: PassageMarkerI = 0;
    let mut tmp: PassageMarkerI = 0;
    marker = getMarker(bypass_0);
    while marker != NULL_IDX as PassageMarkerI {
        tmp = getNextInNode(marker);
        if isTerminal(marker) == 0 && getNode(getNextInSequence(marker)) == nextNode {
            next = getNextInSequence(marker);
            // A read can come back along the other strand of the bypass.
            if tmp == getTwinMarker(next) {
                tmp = getNextInNode(tmp);
            }
            disconnectNextPassageMarker(marker, graph);
            setFinishOffset(
                marker,
                (getFinishOffset(marker) - nextOffset).clamp(0, nextLength),
            );
            destroyPassageMarker(next);
        } else if getUniqueness(nextNode) as c_int != 0
            && goesToNode(marker, nextNode) as c_int != 0
        {
            while getNode(getNextInSequence(marker)) != nextNode {
                next = getNextInSequence(marker);
                disconnectNextPassageMarker(marker, graph);
                destroyPassageMarker(next);
            }
            next = getNextInSequence(marker);
            disconnectNextPassageMarker(marker, graph);
            destroyPassageMarker(next);
        } else if isTerminal(marker) == 0 && getFinishOffset(marker) == 0 as Coordinate {
            next = getNextInSequence(marker);
            incrementFinishOffset(marker, nextLength);
        } else {
            incrementFinishOffset(marker, nextLength);
        }
        marker = tmp;
    }
}
unsafe fn admitGroupies(mut source: *mut Node, mut bypass_0: *mut Node) {
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    // The bypass already includes the source.
    let mut offset: Coordinate = getNodeLength(bypass_0) - getNodeLength(source);
    marker = getMarker(source);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        extractPassageMarker(marker);
        transposePassageMarker(marker, bypass_0);
        incrementFinishOffset(getTwinMarker(marker), offset);
        marker = tmpMarker;
    }
}
unsafe fn adjustShortReads(mut target: *mut Node, mut pathMarker: PassageMarkerI) {
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetLength: IDnum = 0;
    let mut index: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    targetArray = getNodeReads(getTwinNode(target), graph);
    targetLength = getNodeReadCount(getTwinNode(target), graph);
    nodeLength = getPassageMarkerLength(pathMarker);
    index = 0 as IDnum;
    while index < targetLength {
        marker = getShortReadMarkerAtIndex(targetArray, index);
        position = getShortReadMarkerPosition(marker);
        // -1 stands for an unknown position.
        if position != -(1) as Coordinate {
            position = (position as c_long + nodeLength as c_long) as Coordinate;
            setShortReadMarkerPosition(marker, position);
        }
        index += 1;
    }
}
/// The coverage cutoffs remove nodes from the middle of a read, whose markers on
/// either side are then linked. The nodes there need not be adjacent: the bases in
/// between, if any, are only known from the read.
unsafe fn appendSkippedSequence(mut bypass_0: *mut Node, mut nextMarker: PassageMarkerI) {
    let sequenceID = getPassageMarkerSequenceID(path);
    let direction: Coordinate = if sequenceID > 0 as IDnum { 1 } else { -1 };
    // Offsets from a damaged graph file can have overflowed
    let mut start = getPassageMarkerFinish(path) + direction * getFinishOffset(path).max(0);
    let mut finish = getPassageMarkerStart(nextMarker);
    if getUniqueness(getNode(nextMarker)) != 0 {
        finish -= direction * getStartOffset(nextMarker).max(0);
    }
    if (finish - start) * direction <= 0 {
        return;
    }
    let guide = newPassageMarker(sequenceID, start, finish, 0, 0);
    adjustShortReads(bypass_0, guide);
    appendSequence(bypass_0, sequences, guide, graph);
    destroyPassageMarker(guide);
}
#[cfg(not(feature = "single-coverage"))]
unsafe fn bypass() -> *mut Node {
    let mut bypass_0: *mut Node = getNode(path);
    let mut next: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nextMarker: PassageMarkerI = 0;
    while !getArc(bypass_0).is_null() {
        destroyArc(getArc(bypass_0), graph);
    }
    while isTerminal(path) == 0 {
        nextMarker = getNextInSequence(path);
        next = getNode(nextMarker);
        while next == bypass_0 {
            disconnectNextPassageMarker(path, graph);
            destroyPassageMarker(nextMarker);
            nextMarker = getNextInSequence(path);
            next = getNode(nextMarker);
        }
        if next.is_null() {
            return bypass_0;
        }
        let oldLength = getNodeLength(bypass_0);
        let mut nextOffset: Coordinate = 0;
        appendSkippedSequence(bypass_0, nextMarker);
        if getUniqueness(next) == 0 {
            nextOffset = getFinishOffset(nextMarker);
            adjustShortReads(bypass_0, getNextInSequence(path));
            appendSequence(bypass_0, sequences, getNextInSequence(path), graph);
        } else {
            concatenateReadStarts(bypass_0, next, graph);
            let mut cat: Category = 0;
            cat = 0 as Category;
            while (cat as c_int) < CATEGORIES {
                incrementVirtualCoverage(bypass_0, cat, getVirtualCoverage(next, cat));
                incrementOriginalVirtualCoverage(
                    bypass_0,
                    cat,
                    getOriginalVirtualCoverage(next, cat),
                );
                cat += 1;
            }
            appendDescriptors(bypass_0, next);
        }
        updateMembers(
            bypass_0,
            next,
            getNodeLength(bypass_0) - oldLength,
            nextOffset,
        );
        if isTerminal(path) as c_int != 0 || getUniqueness(next) as c_int != 0 {
            break;
        }
    }
    admitGroupies(next, bypass_0);
    arc = getArc(next);
    while !arc.is_null() {
        if !(getDestination(arc) == next) {
            if getDestination(arc) == getTwinNode(next) {
                createAnalogousArc(bypass_0, getTwinNode(bypass_0), arc, graph);
            } else {
                createAnalogousArc(bypass_0, getDestination(arc), arc, graph);
            }
        }
        arc = getNextArc(arc);
    }
    destroyNode(next, graph);
    return bypass_0;
}

#[cfg(feature = "single-coverage")]
unsafe fn bypass() -> *mut Node {
    let mut bypass_0: *mut Node = getNode(path);
    let mut next: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut nextMarker: PassageMarkerI = 0;
    while !getArc(bypass_0).is_null() {
        destroyArc(getArc(bypass_0), graph);
    }
    while isTerminal(path) == 0 {
        nextMarker = getNextInSequence(path);
        next = getNode(nextMarker);
        while next == bypass_0 {
            disconnectNextPassageMarker(path, graph);
            destroyPassageMarker(nextMarker);
            nextMarker = getNextInSequence(path);
            next = getNode(nextMarker);
        }
        if next.is_null() {
            return bypass_0;
        }
        let oldLength = getNodeLength(bypass_0);
        let mut nextOffset: Coordinate = 0;
        appendSkippedSequence(bypass_0, nextMarker);
        if getUniqueness(next) == 0 {
            nextOffset = getFinishOffset(nextMarker);
            adjustShortReads(bypass_0, getNextInSequence(path));
            appendSequence(bypass_0, sequences, getNextInSequence(path), graph);
        } else {
            concatenateReadStarts(bypass_0, next, graph);
            incrementVirtualCoverage(bypass_0, getVirtualCoverage(next));
            appendDescriptors(bypass_0, next);
        }
        updateMembers(
            bypass_0,
            next,
            getNodeLength(bypass_0) - oldLength,
            nextOffset,
        );
        if isTerminal(path) as c_int != 0 || getUniqueness(next) as c_int != 0 {
            break;
        }
    }
    admitGroupies(next, bypass_0);
    arc = getArc(next);
    while !arc.is_null() {
        if !(getDestination(arc) == next) {
            if getDestination(arc) == getTwinNode(next) {
                createAnalogousArc(bypass_0, getTwinNode(bypass_0), arc, graph);
            } else {
                createAnalogousArc(bypass_0, getDestination(arc), arc, graph);
            }
        }
        arc = getNextArc(arc);
    }
    destroyNode(next, graph);
    return bypass_0;
}
unsafe fn trimLongReadTips() {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut next: PassageMarkerI = 0;
    velvetLog!(c"Trimming read tips\n".as_ptr());
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() && getUniqueness(node) == 0 {
            marker = getMarker(node);
            while marker != NULL_IDX as PassageMarkerI {
                next = getNextInNode(marker);
                if !(isInitial(marker) == 0 && isTerminal(marker) == 0) {
                    if isTerminal(marker) != 0 {
                        marker = getTwinMarker(marker);
                    }
                    while getUniqueness(getNode(marker)) == 0 {
                        if next != NULL_IDX as PassageMarkerI
                            && (marker == next || marker == getTwinMarker(next))
                        {
                            next = getNextInNode(next);
                        }
                        if getNextInSequence(marker) != NULL_IDX as PassageMarkerI {
                            marker = getNextInSequence(marker);
                            destroyPassageMarker(getPreviousInSequence(marker));
                        } else {
                            destroyPassageMarker(marker);
                            break;
                        }
                    }
                }
                marker = next;
            }
        }
        index += 1;
    }
}
pub unsafe fn readCoherentGraph(
    mut inGraph: *mut Graph,
    mut isUnique: Option<unsafe extern "C" fn(*mut Node) -> boolean>,
    mut coverage: c_double,
    mut reads: *mut ReadSet,
) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNodeCount: IDnum = 0 as IDnum;
    graph = inGraph;
    listMemory = newRecycleBin(size_of::<PassageMarkerList>() as size_t, 100000);
    expected_coverage = coverage;
    sequences = (*reads).tSequences;
    velvetLog!(c"Read coherency...\n".as_ptr());
    resetNodeStatus(graph);
    identifyUniqueNodes(isUnique);
    trimLongReadTips();
    previousNodeCount = 0 as IDnum;
    while previousNodeCount != nodeCount(graph) {
        previousNodeCount = nodeCount(graph);
        nodeIndex = 1 as IDnum;
        while nodeIndex <= nodeCount(graph) {
            node = getNodeInGraph(graph, nodeIndex);
            if !(node.is_null() || getUniqueness(node) == 0) {
                while uniqueNodesConnect(node) != 0 {
                    node = bypass();
                }
                node = getTwinNode(node);
                while uniqueNodesConnect(node) != 0 {
                    node = bypass();
                }
            }
            nodeIndex += 1;
        }
        renumberNodes(graph);
    }
    destroyRecycleBin(listMemory);
    listMemory = ::core::ptr::null_mut::<RecycleBin>();
    destroyRecycleBin(nodeListMemory);
    nodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    velvetLog!(
        c"Confronted to %li multiple hits and %li null over %li\n".as_ptr(),
        multCounter as c_long,
        nullCounter as c_long,
        dbgCounter as c_long,
    );
    velvetLog!(c"Read coherency over!\n".as_ptr());
}
pub unsafe fn setMultiplicityCutoff(mut value: c_int) {
    if value < 0 {
        velvetLog!(
            c"Negative long read multiplicity cutoff %i!\n".as_ptr(),
            value,
        );
        velvetLog!(c"Exiting...\n".as_ptr());
        crate::src::globals::exit_debug(1);
    }
    MULTIPLICITY_CUTOFF = value;
}
pub use crate::src::globals::CATEGORIES;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::graphStats::passageList_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    graph = ::core::ptr::null::<Graph>() as *mut Graph;
    path = NULL_IDX as PassageMarkerI;
    listMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
    expected_coverage = 1 as c_double;
    sequences = ::core::ptr::null::<TightString>() as *mut TightString;
    MULTIPLICITY_CUTOFF = 2;
    multCounter = 0 as IDnum;
    dbgCounter = 0 as IDnum;
    nullCounter = 0 as IDnum;
    nodeListMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
}
