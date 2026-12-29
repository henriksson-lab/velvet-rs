// Rust translation of Velvet src/shortReadPairs.c. See LICENSE.txt and CREDITS.txt.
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
    appendDescriptors, appendGap, appendNodeGaps, createAnalogousArc, destroyArc, destroyNode,
    getArc, getDestination, getMarker, getNextArc, getNodeID, getNodeInGraph, getNodeLength,
    getNodeReadCount, getNodeReads, getNodeStatus, getShortReadMarkerAtIndex,
    getShortReadMarkerPosition, getTwinNode, getUniqueness, getVirtualCoverage,
    incrementVirtualCoverage, nodeCount, readStartsAreActivated, resetNodeStatus,
    setShortReadMarkerPosition, setSingleNodeStatus, sortGapMarkers,
};
#[cfg(not(feature = "single-coverage"))]
#[allow(unused_imports)]
use crate::src::graph::{getOriginalVirtualCoverage, incrementOriginalVirtualCoverage};
#[allow(unused_imports)]
use crate::src::locallyCorrectedGraph::{
    correctGraphLocally, deactivateLocalCorrectionSettings, prepareGraphForLocalCorrections,
};
#[allow(unused_imports)]
use crate::src::passageMarker::{
    concatenatePassageMarkers, destroyPassageMarker, extractPassageMarker, getFinishOffset,
    getNextInNode, getNextInSequence, getNode, getPassageMarkerLength, getPreviousInSequence,
    getStartOffset, getTwinMarker, incrementFinishOffset, incrementStartOffset, readPassageMarker,
    setNextInSequence, setPreviousInSequence, transposePassageMarker,
};
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};
#[allow(unused_imports)]
use crate::src::scaffold::{
    buildScaffold, cleanScaffoldMemory, createNewConnection, destroyConnection, getConnection,
    getConnectionDestination, getConnectionDirectCount, getConnectionDistance,
    getConnectionPairedCount, getConnectionVariance, getNextConnection, getTwinConnection,
    incrementConnectionDistance, readjustConnection,
};
#[allow(unused_imports)]
use crate::src::utility::callocOrExit3;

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

pub type NodeList = nodeList_st;
pub type RecycleBin = recycleBin_st;
pub type Connection = connection_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct miniConnection_st {
    pub frontReference: *mut Connection,
    pub backReference: *mut Connection,
    pub nodeList: *mut NodeList,
    pub variance: c_float,
    pub distance: IDnum,
}
pub type MiniConnection = miniConnection_st;
pub const NULL_IDX: c_int = 0;
pub const BLOCK_SIZE: c_int = 100000;
pub const BACKTRACK_CUTOFF: c_int = 100;
static mut graph: *mut Graph = ::core::ptr::null::<Graph>() as *mut Graph;
static mut markedNodes: *mut NodeList = ::core::ptr::null::<NodeList>() as *mut NodeList;
static mut nodeListMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
static mut localScaffold: *mut MiniConnection =
    ::core::ptr::null::<MiniConnection>() as *mut MiniConnection;
unsafe fn allocateNodeList() -> *mut NodeList {
    if nodeListMemory.is_null() {
        nodeListMemory = newRecycleBin(size_of::<NodeList>() as size_t, BLOCK_SIZE);
    }
    return allocatePointer(nodeListMemory) as *mut NodeList;
}
unsafe fn deallocateNodeList(mut nodeList: *mut NodeList) {
    deallocatePointer(nodeListMemory, nodeList as *mut c_void);
}
unsafe fn recordNode(mut node: *mut Node) -> *mut NodeList {
    let mut nodeList: *mut NodeList = allocateNodeList();
    (*nodeList).node = node;
    (*nodeList).next = markedNodes;
    (*nodeList).previous = ::core::ptr::null_mut::<NodeList>();
    if !markedNodes.is_null() {
        (*markedNodes).previous = nodeList;
    }
    markedNodes = nodeList;
    return nodeList;
}
unsafe fn destroyNodeList(mut nodeList: *mut NodeList) {
    if !(*nodeList).previous.is_null() {
        (*(*nodeList).previous).next = (*nodeList).next;
    } else {
        markedNodes = (*nodeList).next;
    }
    if !(*nodeList).next.is_null() {
        (*(*nodeList).next).previous = (*nodeList).previous;
    }
    (*nodeList).next = ::core::ptr::null_mut::<NodeList>();
    (*nodeList).previous = (*nodeList).next;
    deallocateNodeList(nodeList);
}
unsafe fn popNodeRecord() -> *mut Node {
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut nodeList: *mut NodeList = markedNodes;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if markedNodes.is_null() {
        return ::core::ptr::null_mut::<Node>();
    }
    node = (*nodeList).node;
    markedNodes = (*nodeList).next;
    if !markedNodes.is_null() {
        (*markedNodes).previous = ::core::ptr::null_mut::<NodeList>();
    }
    localConnect = localScaffold.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)((*nodeList).node)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut MiniConnection;
    (*localConnect).nodeList = ::core::ptr::null_mut::<NodeList>();
    deallocateNodeList(nodeList);
    return node;
}
unsafe fn resetMiniConnection(
    mut node: *mut Node,
    mut localConnect: *mut MiniConnection,
    mut distance: Coordinate,
    mut variance: c_double,
    mut frontReference: *mut Connection,
    mut backReference: *mut Connection,
    mut status: boolean,
) {
    setSingleNodeStatus(node, status);
    (*localConnect).distance = distance as IDnum;
    (*localConnect).variance = variance as c_float;
    (*localConnect).frontReference = frontReference;
    (*localConnect).backReference = backReference;
    (*localConnect).nodeList = recordNode(node);
}
unsafe fn setEmptyMiniConnection(mut node: *mut Node) {
    let mut localConnect: *mut MiniConnection = localScaffold.offset(
        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(node)
            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
    ) as *mut MiniConnection;
    (*localConnect).distance = 0 as IDnum;
    (*localConnect).variance = 1 as c_float;
    (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
    (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
    (*localConnect).nodeList = recordNode(node);
    setSingleNodeStatus(node, true_0 as boolean);
}
unsafe fn readjustMiniConnection(
    mut node: *mut Node,
    mut localConnect: *mut MiniConnection,
    mut distance: Coordinate,
    mut min_distance: Coordinate,
    mut variance: c_double,
    mut frontReference: *mut Connection,
    mut backReference: *mut Connection,
) {
    (*localConnect).distance = ((variance * (*localConnect).distance as c_double
        + (distance as c_float * (*localConnect).variance) as c_double)
        / (variance + (*localConnect).variance as c_double))
        as IDnum;
    (*localConnect).variance = (variance * (*localConnect).variance as c_double
        / (variance + (*localConnect).variance as c_double))
        as c_float;
    if !frontReference.is_null() {
        (*localConnect).frontReference = frontReference;
    }
    if !backReference.is_null() {
        (*localConnect).backReference = backReference;
    }
    if (*localConnect).distance as Coordinate > min_distance {
        setSingleNodeStatus(node, 1 as boolean);
    } else {
        setSingleNodeStatus(node, -(1) as boolean);
    };
}
unsafe fn integrateDerivativeDistances(
    mut connect: *mut Connection,
    mut min_distance: Coordinate,
    mut direction: boolean,
) {
    let mut reference: *mut Node = getConnectionDestination(connect);
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destinationID: IDnum = 0;
    let mut distance: Coordinate = 0;
    let mut baseDistance: Coordinate = 0;
    let mut variance: c_double = 0.;
    let mut baseVariance: c_double = 0.;
    let mut connect2: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut counter: IDnum = 0 as IDnum;
    if getUniqueness(reference) == 0 {
        return;
    }
    baseDistance = getConnectionDistance(connect);
    baseVariance = getConnectionVariance(connect);
    connect2 = getConnection(reference);
    while !connect2.is_null() {
        if !(connect2 == getTwinConnection(connect)) {
            destination = getConnectionDestination(connect2);
            if direction == 0 {
                destination = getTwinNode(destination);
            }
            destinationID = getNodeID(destination);
            if direction != 0 {
                distance = baseDistance - getConnectionDistance(connect2);
            } else {
                distance = getConnectionDistance(connect2) - baseDistance;
            }
            variance = getConnectionVariance(connect2) + baseVariance;
            localConnect = localScaffold.offset(
                (destinationID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(distance < min_distance) {
                counter += 1;
                if getNodeStatus(destination) != 0 {
                    readjustMiniConnection(
                        destination,
                        localConnect,
                        distance,
                        min_distance,
                        variance,
                        ::core::ptr::null_mut::<Connection>(),
                        ::core::ptr::null_mut::<Connection>(),
                    );
                } else {
                    resetMiniConnection(
                        destination,
                        localConnect,
                        distance,
                        variance,
                        ::core::ptr::null_mut::<Connection>(),
                        ::core::ptr::null_mut::<Connection>(),
                        true_0 as boolean,
                    );
                }
            }
        }
        connect2 = getNextConnection(connect2);
    }
}
unsafe fn markInterestingNodes(mut node: *mut Node) {
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    setEmptyMiniConnection(node);
    connect = getConnection(node);
    while !connect.is_null() {
        destination = getTwinNode(getConnectionDestination(connect));
        localConnect = localScaffold.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(destination)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut MiniConnection;
        if getNodeStatus(destination) != 0 {
            readjustMiniConnection(
                destination,
                localConnect,
                getConnectionDistance(connect),
                min_distance,
                getConnectionVariance(connect),
                connect,
                ::core::ptr::null_mut::<Connection>(),
            );
            (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
        } else {
            resetMiniConnection(
                destination,
                localConnect,
                getConnectionDistance(connect),
                getConnectionVariance(connect),
                connect,
                ::core::ptr::null_mut::<Connection>(),
                true_0 as boolean,
            );
        }
        integrateDerivativeDistances(connect, min_distance, true_0 as boolean);
        connect = getNextConnection(connect);
    }
    connect = getConnection(getTwinNode(node));
    while !connect.is_null() {
        destination = getConnectionDestination(connect);
        localConnect = localScaffold.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(destination)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut MiniConnection;
        if getNodeStatus(destination) != 0 {
            readjustMiniConnection(
                destination,
                localConnect,
                -getConnectionDistance(connect),
                min_distance,
                getConnectionVariance(connect),
                ::core::ptr::null_mut::<Connection>(),
                connect,
            );
        } else {
            resetMiniConnection(
                destination,
                localConnect,
                -getConnectionDistance(connect),
                getConnectionVariance(connect),
                ::core::ptr::null_mut::<Connection>(),
                connect,
                -(1) as boolean,
            );
        }
        integrateDerivativeDistances(connect, min_distance, false_0 as boolean);
        connect = getNextConnection(connect);
    }
}
pub unsafe fn unmarkNode(mut node: *mut Node, mut localConnect: *mut MiniConnection) {
    if !(*localConnect).frontReference.is_null() || !(*localConnect).backReference.is_null() {
        if getNodeStatus(node) as c_int > 0 {
            setSingleNodeStatus(node, 10 as boolean);
        } else {
            setSingleNodeStatus(node, -(10) as boolean);
        }
    } else {
        setSingleNodeStatus(node, false_0 as boolean);
        if !(*localConnect).nodeList.is_null() {
            destroyNodeList((*localConnect).nodeList);
        }
        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).nodeList = ::core::ptr::null_mut::<NodeList>();
    };
}
pub unsafe fn handicapNode(mut node: *mut Node) {
    if getNodeStatus(node) as c_int > 0 {
        setSingleNodeStatus(node, 10 as boolean);
    } else {
        setSingleNodeStatus(node, -(10) as boolean);
    };
}
unsafe fn absorbExtension(mut node: *mut Node, mut extension: *mut Node) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    appendNodeGaps(node, extension, graph);
    appendDescriptors(node, extension);
    while !getArc(node).is_null() {
        destroyArc(getArc(node), graph);
    }
    arc = getArc(extension);
    while !arc.is_null() {
        createAnalogousArc(node, getDestination(arc), arc, graph);
        arc = getNextArc(arc);
    }
}
pub unsafe fn getMarkedNodeList() -> *mut NodeList {
    return markedNodes;
}
unsafe fn absorbExtensionInScaffold(mut node: *mut Node, mut source: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut sourceID: IDnum = getNodeID(source);
    let mut sourceIndex: IDnum = sourceID + nodeCount(graph);
    let mut twinSource: *mut Node = getTwinNode(source);
    let mut twinSourceIndex: IDnum = getNodeID(twinSource) + nodeCount(graph);
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut original: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destinationID: IDnum = 0;
    let mut distance_shift: Coordinate =
        (getNodeLength(node) - getNodeLength(source)) / 2 as Coordinate;
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut distance: Coordinate = 0;
    let mut variance: c_double = 0.;
    let mut direct_count: IDnum = 0;
    let mut paired_count: IDnum = 0;
    loop {
        connect = getConnection(source);
        if connect.is_null() {
            break;
        }
        destination = getTwinNode(getConnectionDestination(connect));
        if destination == getTwinNode(node) {
            localConnect = localScaffold.offset(twinSourceIndex as isize) as *mut MiniConnection;
            (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(twinSource, localConnect);
            destroyConnection(connect, sourceID);
        } else if destination == node {
            localConnect = localScaffold.offset(sourceIndex as isize) as *mut MiniConnection;
            (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(source, localConnect);
            destroyConnection(connect, sourceID);
        } else {
            destinationID = getNodeID(destination);
            localConnect = localScaffold.offset(
                (destinationID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            incrementConnectionDistance(connect, distance_shift);
            distance = getConnectionDistance(connect);
            variance = getConnectionVariance(connect);
            direct_count = getConnectionDirectCount(connect);
            paired_count = getConnectionPairedCount(connect);
            if getNodeStatus(destination) != 0 {
                readjustMiniConnection(
                    destination,
                    localConnect,
                    distance,
                    min_distance,
                    variance,
                    ::core::ptr::null_mut::<Connection>(),
                    ::core::ptr::null_mut::<Connection>(),
                );
                original = (*localConnect).frontReference;
                if !original.is_null() {
                    readjustConnection(original, distance, variance, direct_count, paired_count);
                } else {
                    (*localConnect).frontReference = createNewConnection(
                        nodeID,
                        -destinationID,
                        direct_count,
                        paired_count,
                        distance,
                        variance,
                    );
                }
            } else {
                resetMiniConnection(
                    destination,
                    localConnect,
                    distance,
                    variance,
                    createNewConnection(
                        nodeID,
                        -destinationID,
                        direct_count,
                        paired_count,
                        distance,
                        variance,
                    ),
                    ::core::ptr::null_mut::<Connection>(),
                    true_0 as boolean,
                );
            }
            integrateDerivativeDistances(connect, min_distance, true_0 as boolean);
            destroyConnection(connect, sourceID);
        }
    }
    loop {
        connect = getConnection(getTwinNode(source));
        if connect.is_null() {
            break;
        }
        destination = getConnectionDestination(connect);
        if destination == node {
            localConnect = localScaffold.offset(sourceIndex as isize) as *mut MiniConnection;
            (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(source, localConnect);
            destroyConnection(connect, -sourceID);
        } else if destination == getTwinNode(node) {
            localConnect = localScaffold.offset(twinSourceIndex as isize) as *mut MiniConnection;
            (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(twinSource, localConnect);
            destroyConnection(connect, -sourceID);
        } else {
            destinationID = getNodeID(destination);
            localConnect = localScaffold.offset(
                (destinationID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            incrementConnectionDistance(connect, -distance_shift);
            distance = getConnectionDistance(connect);
            variance = getConnectionVariance(connect);
            direct_count = getConnectionDirectCount(connect);
            paired_count = getConnectionPairedCount(connect);
            if distance > min_distance && (getNodeStatus(destination) as c_int) < 0 {
                readjustMiniConnection(
                    destination,
                    localConnect,
                    -distance,
                    min_distance,
                    variance,
                    ::core::ptr::null_mut::<Connection>(),
                    ::core::ptr::null_mut::<Connection>(),
                );
                original = (*localConnect).backReference;
                if !original.is_null() {
                    readjustConnection(original, distance, variance, direct_count, paired_count);
                }
            } else if (getNodeStatus(destination) as c_int) < 0 {
                original = (*localConnect).backReference;
                if !original.is_null() {
                    destroyConnection(original, -nodeID);
                    (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                }
                unmarkNode(destination, localConnect);
            } else if getNodeStatus(destination) as c_int > 0 {
                original = (*localConnect).frontReference;
                if !original.is_null() {
                    destroyConnection(original, nodeID);
                    (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                }
                unmarkNode(destination, localConnect);
            } else if distance > min_distance {
                resetMiniConnection(
                    destination,
                    localConnect,
                    -distance,
                    variance,
                    ::core::ptr::null_mut::<Connection>(),
                    createNewConnection(
                        -nodeID,
                        destinationID,
                        direct_count,
                        paired_count,
                        distance,
                        variance,
                    ),
                    -(1) as boolean,
                );
                integrateDerivativeDistances(connect, min_distance, false_0 as boolean);
            }
            destroyConnection(connect, -sourceID);
        }
    }
}
unsafe fn recenterNode(mut node: *mut Node, mut oldLength: Coordinate) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut connect: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut next: *mut Connection = ::core::ptr::null_mut::<Connection>();
    let mut distance_shift: Coordinate = (getNodeLength(node) - oldLength) / 2 as Coordinate;
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    connect = getConnection(node);
    while !connect.is_null() {
        next = getNextConnection(connect);
        incrementConnectionDistance(connect, -distance_shift);
        if getConnectionDistance(connect) < min_distance {
            localConnect = localScaffold.offset(
                (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(
                    (getConnectionDestination
                        as unsafe extern "C" fn(*mut Connection) -> *mut Node)(
                        connect
                    ),
                ) + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            unmarkNode(getTwinNode(getConnectionDestination(connect)), localConnect);
            destroyConnection(connect, nodeID);
        } else if !getTwinConnection(connect).is_null() {
            incrementConnectionDistance(getTwinConnection(connect), -distance_shift);
        }
        connect = next;
    }
    connect = getConnection(getTwinNode(node));
    while !connect.is_null() {
        next = getNextConnection(connect);
        incrementConnectionDistance(connect, distance_shift);
        if !getTwinConnection(connect).is_null() {
            incrementConnectionDistance(getTwinConnection(connect), distance_shift);
        }
        connect = next;
    }
}
unsafe fn recenterLocalScaffold(mut node: *mut Node, mut oldLength: Coordinate) {
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut distance_shift: Coordinate = (getNodeLength(node) - oldLength) / 2 as Coordinate;
    let mut min_distance: Coordinate =
        getNodeLength(node) / 2 as Coordinate - BACKTRACK_CUTOFF as Coordinate;
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut next: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut node2ID: IDnum = 0;
    let mut node2: *mut Node = ::core::ptr::null_mut::<Node>();
    nodeList = markedNodes;
    while !nodeList.is_null() {
        next = (*nodeList).next;
        node2 = (*nodeList).node;
        if node2 == node {
            setSingleNodeStatus(node2, 1 as boolean);
        } else {
            node2ID = getNodeID(node2);
            localConnect = localScaffold.offset(
                (node2ID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            (*localConnect).distance =
                ((*localConnect).distance as c_long - distance_shift as c_long) as IDnum;
            if ((*localConnect).distance as Coordinate) < min_distance
                && (*localConnect).backReference.is_null()
                && (*localConnect).frontReference.is_null()
            {
                unmarkNode(node2, localConnect);
            } else if getNodeStatus(node2) as c_int > 0 {
                setSingleNodeStatus(node2, 1 as boolean);
            } else if (getNodeStatus(node2) as c_int) < 0 {
                setSingleNodeStatus(node2, -(1) as boolean);
            }
        }
        nodeList = next;
    }
}
unsafe fn adjustShortReads(mut target: *mut Node, mut source: *mut Node) {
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
}
unsafe fn adjustLongReads(mut target: *mut Node, mut nodeLength: Coordinate) {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(target);
    while marker != NULL_IDX as PassageMarkerI {
        incrementFinishOffset(marker, nodeLength);
        marker = getNextInNode(marker);
    }
}
unsafe fn goesToNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut current: PassageMarkerI = 0;
    let mut start: *mut Node = getNode(marker);
    current = getNextInSequence(marker);
    while current != NULL_IDX as PassageMarkerI {
        if getNode(current) == node {
            return true_0 as boolean;
        } else if getNode(current) == start || getUniqueness(getNode(current)) != 0 {
            // From start on, a later marker of the read is the one that leads there.
            return false_0 as boolean;
        }
        current = getNextInSequence(current);
    }
    return false_0 as boolean;
}
unsafe fn comesFromNode(mut marker: PassageMarkerI, mut node: *mut Node) -> boolean {
    let mut source: *mut Node = getNode(getTwinMarker(marker));
    let mut target: *mut Node = getTwinNode(node);
    let mut current: PassageMarkerI = 0;
    current = getNextInSequence(getTwinMarker(marker));
    while current != NULL_IDX as PassageMarkerI {
        if getNode(current) == target {
            return true_0 as boolean;
        } else {
            if !(getNode(current) == source) {
                if getUniqueness(getNode(current)) != 0 {
                    return false_0 as boolean;
                }
            }
            current = getNextInSequence(current);
        }
    }
    return false_0 as boolean;
}
unsafe fn reconnectPassageMarker(
    mut marker: PassageMarkerI,
    mut node: *mut Node,
    mut ptr: *mut PassageMarkerI,
) {
    let mut current: PassageMarkerI = 0;
    let mut next: PassageMarkerI = getNextInSequence(marker);
    let mut tmpMarker: PassageMarkerI = 0;
    current = marker;
    while getNode(current) != node {
        current = getPreviousInSequence(current);
    }
    setPreviousInSequence(current, next);
    concatenatePassageMarkers(current, marker);
    while marker != current {
        tmpMarker = getPreviousInSequence(marker);
        if *ptr == marker || *ptr == getTwinMarker(marker) {
            *ptr = getNextInNode(*ptr);
        }
        setNextInSequence(marker, NULL_IDX as PassageMarkerI);
        setPreviousInSequence(NULL_IDX as PassageMarkerI, marker);
        destroyPassageMarker(marker);
        marker = tmpMarker;
    }
}
pub unsafe fn checkNode(mut node: *mut Node) {
    let mut marker1: PassageMarkerI = getMarker(node);
    if marker1 == NULL_IDX as PassageMarkerI {
        return;
    }
    let mut marker2: PassageMarkerI = getNextInNode(marker1);
    if marker2 == NULL_IDX as PassageMarkerI {
        return;
    }
    if getStartOffset(marker1) == getStartOffset(marker2) {
        abort();
    }
    if getFinishOffset(marker1) == getFinishOffset(marker2) {
        abort();
    }
    printf!(c">>>> Node %li\n".as_ptr(), getNodeID(node) as c_long,);
    printf!(
        c"Marker1: %li - %li > %li (%li) \n".as_ptr(),
        getStartOffset(marker1) as c_long,
        getPassageMarkerLength(marker1) as c_long,
        (getNodeLength(node) - getFinishOffset(marker1)) as c_long,
        getFinishOffset(marker1) as c_long,
    );
    printf!(c"%s\n".as_ptr(), readPassageMarker(marker1),);
    printf!(
        c"Marker2: %li - %li > %li (%li) \n".as_ptr(),
        getStartOffset(marker2) as c_long,
        getPassageMarkerLength(marker2) as c_long,
        (getNodeLength(node) - getFinishOffset(marker2)) as c_long,
        getFinishOffset(marker2) as c_long,
    );
    printf!(c"%s\n".as_ptr(), readPassageMarker(marker2),);
    let _ = getStartOffset(marker1) < getNodeLength(node) - getFinishOffset(marker2)
        && getStartOffset(marker2) < getNodeLength(node) - getFinishOffset(marker1);
}
unsafe fn concatenateLongReads(
    mut node: *mut Node,
    mut candidate: *mut Node,
    mut graph_0: *mut Graph,
) {
    let mut marker: PassageMarkerI = 0;
    let mut tmpMarker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if goesToNode(marker, candidate) == 0 {
            incrementFinishOffset(marker, getNodeLength(candidate));
        }
        marker = getNextInNode(marker);
    }
    marker = getMarker(candidate);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        if comesFromNode(marker, node) != 0 {
            reconnectPassageMarker(marker, node, &raw mut tmpMarker);
        }
        marker = tmpMarker;
    }
    // Only now, or the next marker of a read that passes the candidate twice
    // would seem to come from node.
    marker = getMarker(candidate);
    while marker != NULL_IDX as PassageMarkerI {
        tmpMarker = getNextInNode(marker);
        extractPassageMarker(marker);
        incrementStartOffset(marker, getNodeLength(node));
        transposePassageMarker(marker, node);
        marker = tmpMarker;
    }
}
unsafe fn adjustShortReadsByLength(mut target: *mut Node, mut nodeLength: Coordinate) {
    let mut targetArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut targetLength: IDnum = 0;
    let mut index: IDnum = 0;
    let mut position: Coordinate = 0;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    targetArray = getNodeReads(getTwinNode(target), graph);
    targetLength = getNodeReadCount(getTwinNode(target), graph);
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
}
unsafe fn abs_bool(mut val: boolean) -> boolean {
    return (if val as c_int >= 0 {
        val as c_int
    } else {
        -(val as c_int)
    }) as boolean;
}
unsafe fn abs_ID(mut val: IDnum) -> IDnum {
    return if val >= 0 as IDnum { val } else { -val };
}
unsafe fn pathIsClear(
    mut node: *mut Node,
    mut oppositeNode: *mut Node,
    mut distance: Coordinate,
) -> *mut NodeList {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut candidate: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut dest: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut current: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut extension_distance: Coordinate = 0 as Coordinate;
    let mut maxRepeat: boolean = 1 as boolean;
    let mut repeatEntrance: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut counter: IDnum = 0 as IDnum;
    let mut path: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut tail: *mut NodeList = path;
    setSingleNodeStatus(node, 2 as boolean);
    current = node;
    loop {
        candidate = ::core::ptr::null_mut::<Node>();
        arc = getArc(current);
        while !arc.is_null() {
            dest = getDestination(arc);
            if !(dest == node || dest == getTwinNode(node)) {
                if !(getNodeStatus(dest) as c_int <= 0) {
                    if candidate.is_null()
                        || getNodeStatus(candidate) as c_int > getNodeStatus(dest) as c_int
                        || getNodeStatus(candidate) as c_int == getNodeStatus(dest) as c_int
                            && extension_distance
                                > (*localScaffold
                                    .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                                .distance as Coordinate
                                    - getNodeLength(dest) / 2 as Coordinate
                    {
                        extension_distance = (*localScaffold
                            .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                        .distance as Coordinate
                            - getNodeLength(dest) / 2 as Coordinate;
                        candidate = dest;
                    }
                }
            }
            arc = getNextArc(arc);
        }
        if candidate.is_null() {
            arc = getArc(current);
            while !arc.is_null() {
                dest = getDestination(arc);
                if !(getNodeStatus(dest) as c_int == 0) {
                    if !(dest == node || dest == getTwinNode(node)) {
                        if candidate.is_null()
                            || (getNodeStatus(candidate) as c_int) < getNodeStatus(dest) as c_int
                            || getNodeStatus(candidate) as c_int == getNodeStatus(dest) as c_int
                                && extension_distance
                                    < (*localScaffold
                                        .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                                    .distance as Coordinate
                                        - getNodeLength(dest) / 2 as Coordinate
                        {
                            extension_distance = (*localScaffold
                                .offset((getNodeID(dest) + nodeCount(graph)) as isize))
                            .distance
                                as Coordinate
                                - getNodeLength(dest) / 2 as Coordinate;
                            candidate = dest;
                        }
                    }
                }
                arc = getNextArc(arc);
            }
        }
        if candidate.is_null() {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        }
        if candidate == repeatEntrance
            && abs_bool(getNodeStatus(candidate)) as c_int == maxRepeat as c_int + 1
        {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        } else if abs_bool(getNodeStatus(candidate)) as c_int > maxRepeat as c_int {
            maxRepeat = abs_bool(getNodeStatus(candidate));
            repeatEntrance = candidate;
        } else if abs_bool(getNodeStatus(candidate)) as c_int == 1 {
            maxRepeat = 1 as boolean;
            repeatEntrance = ::core::ptr::null_mut::<Node>();
        }
        if getNodeStatus(candidate) as c_int > 0 {
            setSingleNodeStatus(
                candidate,
                (getNodeStatus(candidate) as c_int + 1) as boolean,
            );
        } else {
            setSingleNodeStatus(
                candidate,
                (getNodeStatus(candidate) as c_int - 1) as boolean,
            );
        }
        if abs_bool(getNodeStatus(candidate)) as c_int > 100 || counter > nodeCount(graph) {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        }
        if getUniqueness(candidate) as c_int != 0
            && !oppositeNode.is_null()
            && candidate != oppositeNode
            && extension_distance > distance
        {
            while !path.is_null() {
                tail = (*path).next;
                deallocateNodeList(path);
                path = tail;
            }
            return ::core::ptr::null_mut::<NodeList>();
        }
        if path.is_null() {
            path = allocateNodeList();
            (*path).next = ::core::ptr::null_mut::<NodeList>();
            (*path).node = candidate;
            tail = path;
        } else {
            (*tail).next = allocateNodeList();
            tail = (*tail).next;
            (*tail).node = candidate;
            (*tail).next = ::core::ptr::null_mut::<NodeList>();
        }
        if getUniqueness(candidate) != 0 {
            return path;
        }
        current = candidate;
    }
}
#[cfg(not(feature = "single-coverage"))]
unsafe fn pushNeighbours(
    mut node: *mut Node,
    mut oppositeNode: *mut Node,
    mut distance: Coordinate,
    mut force_jumps: boolean,
) -> boolean {
    let mut candidate: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut oldLength: Coordinate = getNodeLength(node);
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut path: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut tmp: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    path = pathIsClear(node, oppositeNode, distance);
    if !path.is_null() {
        while !path.is_null() {
            candidate = (*path).node;
            tmp = (*path).next;
            deallocateNodeList(path);
            path = tmp;
            if getUniqueness(candidate) != 0 {
                concatenateReadStarts(node, candidate, graph);
                concatenateLongReads(node, candidate, graph);
                absorbExtension(node, candidate);
                recenterNode(node, oldLength);
                recenterLocalScaffold(node, oldLength);
                absorbExtensionInScaffold(node, candidate);
                let mut cat: Category = 0;
                cat = 0 as Category;
                while (cat as c_int) < CATEGORIES {
                    incrementVirtualCoverage(node, cat, getVirtualCoverage(candidate, cat));
                    incrementOriginalVirtualCoverage(
                        node,
                        cat,
                        getOriginalVirtualCoverage(candidate, cat),
                    );
                    cat += 1;
                }
                if getNodeStatus(candidate) != 0 {
                    localConnect = localScaffold.offset(
                        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(candidate, localConnect);
                }
                if getNodeStatus(getTwinNode(candidate)) != 0 {
                    localConnect = localScaffold.offset(
                        (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(getTwinNode(candidate), localConnect);
                }
                destroyNode(candidate, graph);
                return true_0 as boolean;
            } else {
                adjustShortReads(node, candidate);
                adjustLongReads(node, getNodeLength(candidate));
                absorbExtension(node, candidate);
            }
        }
    }
    if force_jumps as c_int != 0
        && !oppositeNode.is_null()
        && abs_ID(getNodeID(oppositeNode)) < abs_ID(getNodeID(node))
    {
        distance =
            (distance as c_long - (getNodeLength(node) / 2 as Coordinate) as c_long) as Coordinate;
        distance = (distance as c_long - (getNodeLength(oppositeNode) / 2 as Coordinate) as c_long)
            as Coordinate;
        if distance > IDnum::MAX as Coordinate - getNodeLength(node) - getNodeLength(oppositeNode) {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Scaffolding gap of %lli is too long, please check the insert lengths".as_ptr(),
                distance as c_longlong,
            );
        }
        if distance > 10 as Coordinate {
            adjustShortReadsByLength(node, distance);
            adjustLongReads(node, distance);
            appendGap(node, distance, graph);
        } else {
            adjustShortReadsByLength(node, 10 as Coordinate);
            adjustLongReads(node, 10 as Coordinate);
            appendGap(node, 10 as Coordinate, graph);
        }
        concatenateReadStarts(node, oppositeNode, graph);
        concatenateLongReads(node, oppositeNode, graph);
        absorbExtension(node, oppositeNode);
        recenterNode(node, oldLength);
        recenterLocalScaffold(node, oldLength);
        absorbExtensionInScaffold(node, oppositeNode);
        let mut cat_0: Category = 0;
        cat_0 = 0 as Category;
        while (cat_0 as c_int) < CATEGORIES {
            incrementVirtualCoverage(node, cat_0, getVirtualCoverage(oppositeNode, cat_0));
            incrementOriginalVirtualCoverage(
                node,
                cat_0,
                getOriginalVirtualCoverage(oppositeNode, cat_0),
            );
            cat_0 += 1;
        }
        if getNodeStatus(oppositeNode) != 0 {
            localConnect = localScaffold.offset(
                ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(oppositeNode, localConnect);
        }
        if getNodeStatus(getTwinNode(oppositeNode)) != 0 {
            localConnect = localScaffold.offset(
                (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(getTwinNode(oppositeNode), localConnect);
        }
        destroyNode(oppositeNode, graph);
    }
    return false_0 as boolean;
}

#[cfg(feature = "single-coverage")]
unsafe fn pushNeighbours(
    mut node: *mut Node,
    mut oppositeNode: *mut Node,
    mut distance: Coordinate,
    mut force_jumps: boolean,
) -> boolean {
    let mut candidate: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut oldLength: Coordinate = getNodeLength(node);
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut path: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut tmp: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    path = pathIsClear(node, oppositeNode, distance);
    if !path.is_null() {
        while !path.is_null() {
            candidate = (*path).node;
            tmp = (*path).next;
            deallocateNodeList(path);
            path = tmp;
            if getUniqueness(candidate) != 0 {
                concatenateReadStarts(node, candidate, graph);
                concatenateLongReads(node, candidate, graph);
                absorbExtension(node, candidate);
                recenterNode(node, oldLength);
                recenterLocalScaffold(node, oldLength);
                absorbExtensionInScaffold(node, candidate);
                incrementVirtualCoverage(node, getVirtualCoverage(candidate));
                if getNodeStatus(candidate) != 0 {
                    localConnect = localScaffold.offset(
                        ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(candidate, localConnect);
                }
                if getNodeStatus(getTwinNode(candidate)) != 0 {
                    localConnect = localScaffold.offset(
                        (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(candidate)
                            + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                            as isize,
                    ) as *mut MiniConnection;
                    if !(*localConnect).frontReference.is_null() {
                        destroyConnection((*localConnect).frontReference, getNodeID(node));
                        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
                    }
                    if !(*localConnect).backReference.is_null() {
                        destroyConnection((*localConnect).backReference, -getNodeID(node));
                        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
                    }
                    unmarkNode(getTwinNode(candidate), localConnect);
                }
                destroyNode(candidate, graph);
                return true_0 as boolean;
            } else {
                adjustShortReads(node, candidate);
                adjustLongReads(node, getNodeLength(candidate));
                absorbExtension(node, candidate);
            }
        }
    }
    if force_jumps as c_int != 0
        && !oppositeNode.is_null()
        && abs_ID(getNodeID(oppositeNode)) < abs_ID(getNodeID(node))
    {
        distance =
            (distance as c_long - (getNodeLength(node) / 2 as Coordinate) as c_long) as Coordinate;
        distance = (distance as c_long - (getNodeLength(oppositeNode) / 2 as Coordinate) as c_long)
            as Coordinate;
        if distance > IDnum::MAX as Coordinate - getNodeLength(node) - getNodeLength(oppositeNode) {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Scaffolding gap of %lli is too long, please check the insert lengths".as_ptr(),
                distance as c_longlong,
            );
        }
        if distance > 10 as Coordinate {
            adjustShortReadsByLength(node, distance);
            adjustLongReads(node, distance);
            appendGap(node, distance, graph);
        } else {
            adjustShortReadsByLength(node, 10 as Coordinate);
            adjustLongReads(node, 10 as Coordinate);
            appendGap(node, 10 as Coordinate, graph);
        }
        concatenateReadStarts(node, oppositeNode, graph);
        concatenateLongReads(node, oppositeNode, graph);
        absorbExtension(node, oppositeNode);
        recenterNode(node, oldLength);
        recenterLocalScaffold(node, oldLength);
        absorbExtensionInScaffold(node, oppositeNode);
        incrementVirtualCoverage(node, getVirtualCoverage(oppositeNode));
        if getNodeStatus(oppositeNode) != 0 {
            localConnect = localScaffold.offset(
                ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(oppositeNode, localConnect);
        }
        if getNodeStatus(getTwinNode(oppositeNode)) != 0 {
            localConnect = localScaffold.offset(
                (-(getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(oppositeNode)
                    + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                    as isize,
            ) as *mut MiniConnection;
            if !(*localConnect).frontReference.is_null() {
                destroyConnection((*localConnect).frontReference, getNodeID(node));
                (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
            }
            if !(*localConnect).backReference.is_null() {
                destroyConnection((*localConnect).backReference, -getNodeID(node));
                (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
            }
            unmarkNode(getTwinNode(oppositeNode), localConnect);
        }
        destroyNode(oppositeNode, graph);
    }
    return false_0 as boolean;
}
unsafe fn unmarkInterestingNodes() {
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    loop {
        node = popNodeRecord();
        if node.is_null() {
            break;
        }
        setSingleNodeStatus(node, false_0 as boolean);
        localConnect = localScaffold.offset(
            ((getNodeID as unsafe extern "C" fn(*mut Node) -> IDnum)(node)
                + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph))
                as isize,
        ) as *mut MiniConnection;
        (*localConnect).frontReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).backReference = ::core::ptr::null_mut::<Connection>();
        (*localConnect).nodeList = ::core::ptr::null_mut::<NodeList>();
    }
}
unsafe fn findOppositeNode(
    mut node: *mut Node,
    mut oppositeNode: *mut *mut Node,
    mut distance: *mut Coordinate,
) {
    let mut nodeList: *mut NodeList = ::core::ptr::null_mut::<NodeList>();
    let mut localConnect: *mut MiniConnection = ::core::ptr::null_mut::<MiniConnection>();
    let mut node2: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut node2ID: IDnum = 0;
    *oppositeNode = ::core::ptr::null_mut::<Node>();
    *distance = 0 as Coordinate;
    nodeList = markedNodes;
    while !nodeList.is_null() {
        node2 = (*nodeList).node;
        node2ID = getNodeID(node2);
        localConnect = localScaffold.offset(
            (node2ID + (nodeCount as unsafe extern "C" fn(*mut Graph) -> IDnum)(graph)) as isize,
        ) as *mut MiniConnection;
        if !(node2 == node) {
            if !(getUniqueness(node2) == 0) {
                if !((*localConnect).distance < 0 as IDnum) {
                    if (*oppositeNode).is_null()
                        || *distance > (*localConnect).distance as Coordinate
                    {
                        *oppositeNode = node2;
                        *distance = (*localConnect).distance as Coordinate;
                    }
                }
            }
        }
        nodeList = (*nodeList).next;
    }
}
unsafe fn expandLongNode(mut node: *mut Node, mut force_jumps: boolean) -> boolean {
    let mut hit: boolean = true_0 as boolean;
    let mut modified: boolean = false_0 as boolean;
    let mut oppositeNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut distance: Coordinate = 0 as Coordinate;
    markInterestingNodes(node);
    while hit != 0 {
        correctGraphLocally(node);
        findOppositeNode(node, &raw mut oppositeNode, &raw mut distance);
        hit = pushNeighbours(node, oppositeNode, distance, force_jumps);
        modified = (modified as c_int != 0 || hit as c_int != 0) as c_int as boolean;
    }
    unmarkInterestingNodes();
    return modified;
}
unsafe fn expandLongNodes(mut force_jumps: boolean) -> boolean {
    let mut nodeID: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut modified: boolean = false_0 as boolean;
    nodeID = 1 as IDnum;
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        if !node.is_null() && getUniqueness(node) as c_int != 0 {
            modified = (expandLongNode(node, force_jumps) as c_int != 0 || modified as c_int != 0)
                as c_int as boolean;
            modified = (expandLongNode(getTwinNode(node), force_jumps) as c_int != 0
                || modified as c_int != 0) as c_int as boolean;
        }
        nodeID += 1;
    }
    return modified;
}
unsafe fn cleanMemory() {
    velvetLog!(c"Cleaning memory\n".as_ptr());
    cleanScaffoldMemory();
    destroyRecycleBin(nodeListMemory);
    nodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    free(localScaffold as *mut c_void);
}
pub unsafe fn exploitShortReadPairs(
    mut argGraph: *mut Graph,
    mut reads: *mut ReadSet,
    mut dubious: *mut boolean,
    mut shadows: *mut boolean,
    mut force_jumps: boolean,
) {
    let mut modified: boolean = true_0 as boolean;
    graph = argGraph;
    if readStartsAreActivated(graph) == 0 {
        return;
    }
    velvetLog!(c"Starting pebble resolution...\n".as_ptr());
    resetNodeStatus(graph);
    buildScaffold(graph, reads, dubious, shadows);
    prepareGraphForLocalCorrections(graph);
    localScaffold = callocOrExit3(
        (2 as IDnum * nodeCount(graph) + 1 as IDnum) as size_t,
        size_of::<MiniConnection>() as size_t,
        c"MiniConnection".as_ptr(),
    ) as *mut MiniConnection;
    while modified != 0 {
        modified = expandLongNodes(force_jumps);
    }
    cleanMemory();
    deactivateLocalCorrectionSettings();
    sortGapMarkers(graph);
    velvetLog!(c"Pebble done.\n".as_ptr());
}
pub use crate::src::globals::CATEGORIES;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::locallyCorrectedGraph::nodeList_st;
pub use crate::src::recycleBin::recycleBin_st;
pub use crate::src::scaffold::connection_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    graph = ::core::ptr::null::<Graph>() as *mut Graph;
    markedNodes = ::core::ptr::null::<NodeList>() as *mut NodeList;
    nodeListMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
    localScaffold = ::core::ptr::null::<MiniConnection>() as *mut MiniConnection;
}
