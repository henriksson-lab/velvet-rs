// Rust translation of Velvet src/concatenatedPreGraph.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::preGraph::{
    appendDescriptors_pg, concatenateReferenceMarkers_pg, createAnalogousPreArc_pg,
    destroyPreNode_pg, getDestination_pg, getMultiplicity_pg, getNextPreArc_pg, getOtherEnd_pg,
    getPreArc_pg, getPreNodeInPreGraph_pg, getPreNodeLength_pg, getWordLength_pg, hasPreMarkers,
    hasSinglePreArc_pg, isLoop_pg, preNodeCount_pg, referenceMarkersAreActivated_pg,
    renumberPreNodes_pg, setPreNodeDescriptor_pg, simplePreArcCount_pg,
};
#[allow(unused_imports)]
use crate::src::utility::callocOrExit3;

pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::Descriptor;
pub use crate::src::globals::IDnum;
pub type PreArcI = ArrayIdx;
pub type PreNode = preNode_st;
pub type PreGraph = preGraph_st;
pub const NULL_IDX: c_int = 0;
unsafe fn concatenatePreNodes(
    mut preNodeAID: IDnum,
    mut oldPreArc: PreArcI,
    mut preGraph: *mut PreGraph,
) {
    let mut preNodeBID: IDnum = preNodeAID;
    let mut currentPreNodeID: IDnum = 0;
    let mut nextPreNodeID: IDnum = 0;
    let mut preArc: PreArcI = oldPreArc;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut arrayLength: Coordinate = 0;
    let mut descr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut ptr: *mut Descriptor = ::core::ptr::null_mut::<Descriptor>();
    let mut writeOffset: c_int = 0;
    let mut wordLength: c_int = getWordLength_pg(preGraph);
    let mut totalOffset: Coordinate = 0 as Coordinate;
    while hasSinglePreArc_pg(preNodeBID, preGraph) as c_int != 0
        && hasSinglePreArc_pg(getOtherEnd_pg(preArc, preNodeBID), preGraph) as c_int != 0
        && isLoop_pg(preArc) == 0
        && getDestination_pg(preArc, preNodeBID) != preNodeAID
    {
        totalLength = (totalLength as c_long + getPreNodeLength_pg(preNodeBID, preGraph) as c_long)
            as Coordinate;
        preNodeBID = getDestination_pg(preArc, preNodeBID);
        preArc = getPreArc_pg(preNodeBID, preGraph);
    }
    totalLength =
        (totalLength as c_long + getPreNodeLength_pg(preNodeBID, preGraph) as c_long) as Coordinate;
    totalLength = (totalLength as c_long + (wordLength - 1) as c_long) as Coordinate;
    if referenceMarkersAreActivated_pg(preGraph) != 0 {
        currentPreNodeID = preNodeAID;
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        while currentPreNodeID != preNodeBID {
            concatenateReferenceMarkers_pg(preNodeAID, currentPreNodeID, preGraph, totalOffset);
            preArc = getPreArc_pg(currentPreNodeID, preGraph);
            totalOffset = (totalOffset as c_long
                + getPreNodeLength_pg(currentPreNodeID, preGraph) as c_long)
                as Coordinate;
            currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        }
        concatenateReferenceMarkers_pg(preNodeAID, currentPreNodeID, preGraph, totalOffset);
    }
    arrayLength = totalLength / 4 as Coordinate;
    if totalLength % 4 as Coordinate != 0 {
        arrayLength += 1;
    }
    descr = callocOrExit3(
        arrayLength as size_t,
        size_of::<Descriptor>() as size_t,
        c"Descriptor".as_ptr(),
    ) as *mut Descriptor;
    ptr = descr;
    if preNodeAID > 0 as IDnum {
        currentPreNodeID = preNodeAID;
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            true_0 as boolean,
        );
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        while currentPreNodeID != preNodeBID {
            appendDescriptors_pg(
                &raw mut ptr,
                &raw mut writeOffset,
                currentPreNodeID,
                preGraph,
                false_0 as boolean,
            );
            preArc = getPreArc_pg(currentPreNodeID, preGraph);
            currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        }
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            false_0 as boolean,
        );
    } else {
        currentPreNodeID = -preNodeBID;
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            true_0 as boolean,
        );
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        while currentPreNodeID != -preNodeAID {
            appendDescriptors_pg(
                &raw mut ptr,
                &raw mut writeOffset,
                currentPreNodeID,
                preGraph,
                false_0 as boolean,
            );
            preArc = getPreArc_pg(currentPreNodeID, preGraph);
            currentPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        }
        appendDescriptors_pg(
            &raw mut ptr,
            &raw mut writeOffset,
            currentPreNodeID,
            preGraph,
            false_0 as boolean,
        );
    }
    if writeOffset != 0 {
        loop {
            let fresh6 = writeOffset;
            writeOffset = writeOffset + 1;
            if !(fresh6 != 4) {
                break;
            }
            *ptr = (*ptr as c_int >> 2) as Descriptor;
        }
    }
    setPreNodeDescriptor_pg(
        descr,
        totalLength - wordLength as Coordinate + 1 as Coordinate,
        preNodeAID,
        preGraph,
    );
    preArc = getPreArc_pg(preNodeBID, preGraph);
    while preArc != NULL_IDX as PreArcI {
        if getDestination_pg(preArc, preNodeBID) != -preNodeBID {
            createAnalogousPreArc_pg(
                preNodeAID,
                getDestination_pg(preArc, preNodeBID),
                preArc,
                preGraph,
            );
        } else {
            createAnalogousPreArc_pg(preNodeAID, -preNodeAID, preArc, preGraph);
        }
        preArc = getNextPreArc_pg(preArc, preNodeBID);
    }
    currentPreNodeID = -preNodeBID;
    while currentPreNodeID != -preNodeAID {
        preArc = getPreArc_pg(currentPreNodeID, preGraph);
        nextPreNodeID = getDestination_pg(preArc, currentPreNodeID);
        destroyPreNode_pg(currentPreNodeID, preGraph);
        currentPreNodeID = nextPreNodeID;
    }
}
pub unsafe fn concatenatePreGraph_pg(mut preGraph: *mut PreGraph) {
    let mut preNodeIndex: IDnum = 0;
    let mut preArc: PreArcI = 0;
    let mut preNode: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    velvetLog!(c"Concatenation...\n".as_ptr());
    preNodeIndex = 1 as IDnum;
    while preNodeIndex < preNodeCount_pg(preGraph) {
        preNode = getPreNodeInPreGraph_pg(preGraph, preNodeIndex);
        if !preNode.is_null() {
            preArc = getPreArc_pg(preNodeIndex, preGraph);
            while hasSinglePreArc_pg(preNodeIndex, preGraph) as c_int != 0
                && hasSinglePreArc_pg(getOtherEnd_pg(preArc, preNodeIndex), preGraph) as c_int != 0
            {
                if isLoop_pg(preArc) != 0 {
                    break;
                }
                concatenatePreNodes(preNodeIndex, preArc, preGraph);
                preArc = getPreArc_pg(preNodeIndex, preGraph);
            }
            preArc = getPreArc_pg(-preNodeIndex, preGraph);
            while hasSinglePreArc_pg(-preNodeIndex, preGraph) as c_int != 0
                && hasSinglePreArc_pg(getOtherEnd_pg(preArc, -preNodeIndex), preGraph) as c_int != 0
            {
                if isLoop_pg(preArc) != 0 {
                    break;
                }
                concatenatePreNodes(-preNodeIndex, preArc, preGraph);
                preArc = getPreArc_pg(-preNodeIndex, preGraph);
            }
        }
        preNodeIndex += 1;
    }
    renumberPreNodes_pg(preGraph);
    velvetLog!(c"Concatenation over!\n".as_ptr());
}
unsafe fn isEligibleTip(
    mut index: IDnum,
    mut preGraph: *mut PreGraph,
    mut cutoffLength: Coordinate,
) -> boolean {
    let mut currentIndex: IDnum = -index;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut activeArc: PreArcI = NULL_IDX as PreArcI;
    let mut arc: PreArcI = 0;
    let mut mult: IDnum = 0 as IDnum;
    if getPreArc_pg(index, preGraph) != NULL_IDX as PreArcI {
        return false_0 as boolean;
    }
    while currentIndex != 0 as IDnum
        && simplePreArcCount_pg(-currentIndex, preGraph) < 2
        && simplePreArcCount_pg(currentIndex, preGraph) < 2
        && (referenceMarkersAreActivated_pg(preGraph) == 0
            || hasPreMarkers(currentIndex, preGraph) == 0)
    {
        totalLength = (totalLength as c_long
            + getPreNodeLength_pg(currentIndex, preGraph) as c_long)
            as Coordinate;
        activeArc = getPreArc_pg(currentIndex, preGraph);
        currentIndex = getDestination_pg(activeArc, currentIndex);
    }
    if totalLength >= cutoffLength {
        return false_0 as boolean;
    }
    if currentIndex == 0 as IDnum {
        return true_0 as boolean;
    }
    if simplePreArcCount_pg(-currentIndex, preGraph) < 2 {
        return false_0 as boolean;
    }
    if getMultiplicity_pg(activeArc) == 1 as IDnum {
        return true_0 as boolean;
    }
    arc = getPreArc_pg(-currentIndex, preGraph);
    while arc != NULL_IDX as PreArcI {
        if getMultiplicity_pg(arc) > mult {
            mult = getMultiplicity_pg(arc);
        }
        arc = getNextPreArc_pg(arc, -currentIndex);
    }
    return (mult > getMultiplicity_pg(activeArc)) as c_int as boolean;
}
pub unsafe fn clipTips_pg(mut preGraph: *mut PreGraph) {
    let mut index: IDnum = 0;
    let mut current: *mut PreNode = ::core::ptr::null_mut::<PreNode>();
    let mut modified: boolean = true_0 as boolean;
    let mut cutoffLength: Coordinate = (getWordLength_pg(preGraph) * 2) as Coordinate;
    let mut counter: IDnum = 0 as IDnum;
    velvetLog!(c"Clipping short tips off preGraph\n".as_ptr());
    while modified != 0 {
        modified = false_0 as boolean;
        index = 1 as IDnum;
        while index <= preNodeCount_pg(preGraph) {
            current = getPreNodeInPreGraph_pg(preGraph, index);
            if !current.is_null() {
                if isEligibleTip(index, preGraph, cutoffLength) as c_int != 0
                    || isEligibleTip(-index, preGraph, cutoffLength) as c_int != 0
                {
                    counter += 1;
                    destroyPreNode_pg(index, preGraph);
                    modified = true_0 as boolean;
                }
            }
            index += 1;
        }
    }
    concatenatePreGraph_pg(preGraph);
    velvetLog!(c"%li tips cut off\n".as_ptr(), counter as c_long,);
    velvetLog!(
        c"%li nodes left\n".as_ptr(),
        preNodeCount_pg(preGraph) as c_long,
    );
}

pub use crate::src::preGraph::preGraph_st;
pub use crate::src::preGraph::preNode_st;
