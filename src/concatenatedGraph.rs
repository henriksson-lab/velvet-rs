// Rust translation of Velvet src/concatenatedGraph.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::graph::{
    appendNodeGaps, createAnalogousArc, destroyNode, directlyAppendDescriptors, getArc,
    getDestination, getMarker, getNextArc, getNodeInGraph, getNodeLength, getNodeReadCount,
    getNodeReads, getShortReadMarkerAtIndex, getShortReadMarkerPosition, getTwinNode,
    getUniqueness, getVirtualCoverage, incrementVirtualCoverage, mergeNodeReads, nodeCount,
    readStartsAreActivated, reallocateNodeDescriptor, renumberNodes, setShortReadMarkerPosition,
    setUniqueness, simpleArcCount, sortGapMarkers,
};
#[cfg(not(feature = "single-coverage"))]
#[allow(unused_imports)]
use crate::src::graph::{getOriginalVirtualCoverage, incrementOriginalVirtualCoverage};
#[allow(unused_imports)]
use crate::src::passageMarker::{
    disconnectNextPassageMarker, extractPassageMarker, getFinishOffset, getNextInNode,
    getNextInSequence, getNode, getPassageMarkerFinish, getPassageMarkerStart,
    getPreviousInSequence, getStartOffset, getTwinMarker, incrementFinishOffset,
    transposePassageMarker,
};

pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;
pub const NULL_IDX: c_int = 0;
unsafe fn isLocallyInitial(mut marker: PassageMarkerI) -> boolean {
    let mut previous: PassageMarkerI = getPreviousInSequence(marker);
    return (previous == NULL_IDX as PassageMarkerI
        || getPassageMarkerFinish(previous) != getPassageMarkerStart(marker)) as c_int
        as boolean;
}
pub unsafe fn concatenateReadStarts(
    mut target: *mut Node,
    mut source: *mut Node,
    mut graph: *mut Graph,
) {
    let mut sourceLength: IDnum = 0;
    let mut targetLength: IDnum = 0;
    let mut sourceArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut nodeLength: Coordinate = 0;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    if target.is_null() || source.is_null() {
        return;
    }
    sourceArray = getNodeReads(source, graph);
    sourceLength = getNodeReadCount(source, graph);
    nodeLength = getNodeLength(target);
    index = 0 as IDnum;
    while index < sourceLength {
        marker = getShortReadMarkerAtIndex(sourceArray, index);
        position = getShortReadMarkerPosition(marker);
        if position != -(1) as Coordinate {
            position = (position as c_long + nodeLength as c_long) as Coordinate;
            setShortReadMarkerPosition(marker, position);
        }
        index += 1;
    }
    targetArray = getNodeReads(getTwinNode(target), graph);
    targetLength = getNodeReadCount(getTwinNode(target), graph);
    nodeLength = getNodeLength(source);
    index = 0 as IDnum;
    while index < targetLength {
        marker = getShortReadMarkerAtIndex(targetArray, index);
        position = getShortReadMarkerPosition(marker);
        if position != -(1) as Coordinate {
            position = (position as c_long + nodeLength as c_long) as Coordinate;
            setShortReadMarkerPosition(marker, position);
        }
        index += 1;
    }
    mergeNodeReads(target, source, graph);
    mergeNodeReads(getTwinNode(target), getTwinNode(source), graph);
}
#[cfg(not(feature = "single-coverage"))]
pub unsafe fn concatenateStringOfNodes(mut nodeA: *mut Node, mut graph: *mut Graph) {
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut nodeB: *mut Node = nodeA;
    let mut twinB: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nextNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    while simpleArcCount(nodeB) == 1
        && simpleArcCount(getTwinNode(getDestination(getArc(nodeB)))) == 1
        && getDestination(getArc(nodeB)) != getTwinNode(nodeB)
        && getDestination(getArc(nodeB)) != nodeA
    {
        totalLength = (totalLength as c_long + getNodeLength(nodeB) as c_long) as Coordinate;
        nodeB = getDestination(getArc(nodeB));
    }
    twinB = getTwinNode(nodeB);
    totalLength = (totalLength as c_long + getNodeLength(nodeB) as c_long) as Coordinate;
    reallocateNodeDescriptor(nodeA, totalLength);
    currentNode = nodeA;
    while currentNode != nodeB {
        currentNode = getDestination(getArc(currentNode));
        marker = getMarker(nodeA);
        while marker != NULL_IDX as PassageMarkerI {
            if getNode(getNextInSequence(marker)) != currentNode
                || getFinishOffset(marker) != 0 as Coordinate
                || getStartOffset(getNextInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerFinish(marker)
                    != getPassageMarkerStart(getNextInSequence(marker))
            {
                incrementFinishOffset(marker, getNodeLength(currentNode));
            }
            marker = getNextInNode(marker);
        }
        marker = getMarker(currentNode);
        while marker != NULL_IDX as PassageMarkerI {
            tmpMarker = getNextInNode(marker);
            if isLocallyInitial(marker) as c_int != 0
                || getNode(getPreviousInSequence(marker)) != nodeA
                || getStartOffset(marker) != 0 as Coordinate
                || getFinishOffset(getPreviousInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerStart(marker)
                    != getPassageMarkerFinish(getPreviousInSequence(marker))
            {
                extractPassageMarker(marker);
                incrementFinishOffset(getTwinMarker(marker), getNodeLength(nodeA));
                transposePassageMarker(marker, nodeA);
            } else {
                disconnectNextPassageMarker(getPreviousInSequence(marker), graph);
            }
            marker = tmpMarker;
        }
        concatenateReadStarts(nodeA, currentNode, graph);
        appendNodeGaps(nodeA, currentNode, graph);
        setUniqueness(
            nodeA,
            (getUniqueness(nodeA) as c_int != 0 || getUniqueness(currentNode) as c_int != 0)
                as c_int as boolean,
        );
        let mut cat: Category = 0;
        cat = 0 as Category;
        while (cat as c_int) < CATEGORIES {
            incrementVirtualCoverage(nodeA, cat, getVirtualCoverage(currentNode, cat));
            incrementOriginalVirtualCoverage(
                nodeA,
                cat,
                getOriginalVirtualCoverage(currentNode, cat),
            );
            cat += 1;
        }
        directlyAppendDescriptors(nodeA, currentNode, totalLength);
    }
    arc = getArc(nodeB);
    while !arc.is_null() {
        if getDestination(arc) != twinB {
            createAnalogousArc(nodeA, getDestination(arc), arc, graph);
        } else {
            createAnalogousArc(nodeA, twinA, arc, graph);
        }
        arc = getNextArc(arc);
    }
    currentNode = getTwinNode(nodeB);
    while currentNode != getTwinNode(nodeA) {
        arc = getArc(currentNode);
        nextNode = getDestination(arc);
        destroyNode(currentNode, graph);
        currentNode = nextNode;
    }
}

#[cfg(feature = "single-coverage")]
pub unsafe fn concatenateStringOfNodes(mut nodeA: *mut Node, mut graph: *mut Graph) {
    let mut twinA: *mut Node = getTwinNode(nodeA);
    let mut nodeB: *mut Node = nodeA;
    let mut twinB: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut nextNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    while simpleArcCount(nodeB) == 1
        && simpleArcCount(getTwinNode(getDestination(getArc(nodeB)))) == 1
        && getDestination(getArc(nodeB)) != getTwinNode(nodeB)
        && getDestination(getArc(nodeB)) != nodeA
    {
        totalLength = (totalLength as c_long + getNodeLength(nodeB) as c_long) as Coordinate;
        nodeB = getDestination(getArc(nodeB));
    }
    twinB = getTwinNode(nodeB);
    totalLength = (totalLength as c_long + getNodeLength(nodeB) as c_long) as Coordinate;
    reallocateNodeDescriptor(nodeA, totalLength);
    currentNode = nodeA;
    while currentNode != nodeB {
        currentNode = getDestination(getArc(currentNode));
        marker = getMarker(nodeA);
        while marker != NULL_IDX as PassageMarkerI {
            if getNode(getNextInSequence(marker)) != currentNode
                || getFinishOffset(marker) != 0 as Coordinate
                || getStartOffset(getNextInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerFinish(marker)
                    != getPassageMarkerStart(getNextInSequence(marker))
            {
                incrementFinishOffset(marker, getNodeLength(currentNode));
            }
            marker = getNextInNode(marker);
        }
        marker = getMarker(currentNode);
        while marker != NULL_IDX as PassageMarkerI {
            tmpMarker = getNextInNode(marker);
            if isLocallyInitial(marker) as c_int != 0
                || getNode(getPreviousInSequence(marker)) != nodeA
                || getStartOffset(marker) != 0 as Coordinate
                || getFinishOffset(getPreviousInSequence(marker)) != 0 as Coordinate
                || getPassageMarkerStart(marker)
                    != getPassageMarkerFinish(getPreviousInSequence(marker))
            {
                extractPassageMarker(marker);
                incrementFinishOffset(getTwinMarker(marker), getNodeLength(nodeA));
                transposePassageMarker(marker, nodeA);
            } else {
                disconnectNextPassageMarker(getPreviousInSequence(marker), graph);
            }
            marker = tmpMarker;
        }
        concatenateReadStarts(nodeA, currentNode, graph);
        appendNodeGaps(nodeA, currentNode, graph);
        setUniqueness(
            nodeA,
            (getUniqueness(nodeA) as c_int != 0 || getUniqueness(currentNode) as c_int != 0)
                as c_int as boolean,
        );
        incrementVirtualCoverage(nodeA, getVirtualCoverage(currentNode));
        directlyAppendDescriptors(nodeA, currentNode, totalLength);
    }
    arc = getArc(nodeB);
    while !arc.is_null() {
        if getDestination(arc) != twinB {
            createAnalogousArc(nodeA, getDestination(arc), arc, graph);
        } else {
            createAnalogousArc(nodeA, twinA, arc, graph);
        }
        arc = getNextArc(arc);
    }
    currentNode = getTwinNode(nodeB);
    while currentNode != getTwinNode(nodeA) {
        arc = getArc(currentNode);
        nextNode = getDestination(arc);
        destroyNode(currentNode, graph);
        currentNode = nextNode;
    }
}
pub unsafe fn concatenateGraph(mut graph: *mut Graph) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut twin: *mut Node = ::core::ptr::null_mut::<Node>();
    velvetLog!(c"Concatenation...\n".as_ptr());
    nodeIndex = 1 as IDnum;
    while nodeIndex < nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            twin = getTwinNode(node);
            while simpleArcCount(node) == 1
                && simpleArcCount(getTwinNode(getDestination(getArc(node)))) == 1
            {
                if getDestination(getArc(node)) == twin || getDestination(getArc(node)) == node {
                    break;
                }
                concatenateStringOfNodes(node, graph);
            }
            while simpleArcCount(twin) == 1
                && simpleArcCount(getTwinNode(getDestination(getArc(twin)))) == 1
            {
                if getDestination(getArc(twin)) == node || getDestination(getArc(twin)) == twin {
                    break;
                }
                concatenateStringOfNodes(twin, graph);
            }
        }
        nodeIndex += 1;
    }
    renumberNodes(graph);
    sortGapMarkers(graph);
    velvetLog!(c"Concatenation over!\n".as_ptr());
}
pub use crate::src::globals::CATEGORIES;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
