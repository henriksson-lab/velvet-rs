// Rust translation of Velvet src/graphStats.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::concatenatedGraph::concatenateGraph;
#[allow(unused_imports)]
use crate::src::fibHeap::{destroyHeap, insertNodeIntoHeap, newFibHeap, removeNextNodeFromHeap};
#[cfg(not(feature = "single-coverage"))]
#[allow(unused_imports)]
use crate::src::graph::getOriginalVirtualCoverage;
#[allow(unused_imports)]
use crate::src::graph::{
    appendNodeSequence, arcCount, checkReadCount, destroyArc, destroyNode, expandNode,
    expandNodeFragment, getArc, getDestination, getGap, getGapFinish, getGapStart, getInsertLength,
    getInsertLength_var, getMarker, getMultiplicity, getNextArc, getNextGap, getNodeID,
    getNodeInGraph, getNodeLength, getNodeReadCount, getNodeReads, getNodeStatus, getOrigin,
    getShortReadMarkerAtIndex, getShortReadMarkerID, getShortReadMarkerOffset,
    getShortReadMarkerPosition, getTotalCoverage, getTwinNode, getVirtualCoverage, getWordLength,
    markerCount, nodeCount, readStartsAreActivated, sequenceCount, setSingleNodeStatus,
    simpleArcCount,
};
#[allow(unused_imports)]
use crate::src::passageMarker::{
    deallocatePassageMarkerList, deleteNextPassageMarker, destroyPassageMarker,
    getAbsolutePassMarkerSeqID, getFinishOffset, getNextInNode, getNextInSequence, getNode,
    getPassageMarkerFinish, getPassageMarkerLength, getPassageMarkerSequenceID,
    getPassageMarkerStart, getPreviousInSequence, getStartOffset, getTwinMarker,
    isDestinationToMarker, isInitial, isTerminal, newPassageMarkerList,
};
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};
#[allow(unused_imports)]
use crate::src::tightString::{
    destroyTightString, exportTightString, getLength, getNucleotideChar, getTightStringInArray,
    newTightString, readTightString, readTightStringFragment,
};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::boolean;
pub use crate::src::globals::ArrayIdx;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Probability;
pub use crate::src::globals::Quality;
pub use crate::src::globals::ShortLength;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct tString_st {
    pub sequence: *mut Codon,
    pub length: IDnum,
}
pub type Codon = c_uchar;
pub type TightString = tString_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct readSet_st {
    pub sequences: *mut *mut c_char,
    pub tSequences: *mut TightString,
    pub labels: *mut *mut c_char,
    pub tSeqMem: *mut c_char,
    pub confidenceScores: *mut *mut Quality,
    pub kmerProbabilities: *mut *mut Probability,
    pub mateReads: *mut IDnum,
    pub categories: *mut Category,
    pub secondInPair: *mut c_uchar,
    pub readCount: IDnum,
}
pub type ReadSet = readSet_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sequencesReader_st {
    pub m_seqFilename: *mut c_char,
    pub m_pFile: *mut FILE,
    pub m_sequences: *mut ReadSet,
    pub m_bIsBinary: boolean,
    pub m_namesFilename: *mut c_char,
    pub m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader,
    pub m_numCategories: Category,
    pub m_currCategory: Category,
    pub m_minSeqLen: uint64_t,
    pub m_maxSeqLen: uint64_t,
    pub m_pReadBuffer: *mut uint8_t,
    pub m_pReadBufEnd: *mut uint8_t,
    pub m_readBufPos: uint64_t,
    pub m_pCurrentReadPtr: *mut uint8_t,
    pub m_pNextReadPtr: *mut uint8_t,
    pub m_currentNuclReadIdx: uint64_t,
    pub m_currentReadLength: uint64_t,
    pub m_refCnt: uint32_t,
    pub m_bIsRef: boolean,
    pub m_ppCurrString: *mut *mut c_char,
}
pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;
pub type SequencesReader = sequencesReader_st;
pub type Arc = arc_st;
pub type Node = node_st;
pub type Graph = graph_st;
pub type ShortReadMarker = shortReadMarker_st;
pub type PassageMarkerI = ArrayIdx;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct passageList_st {
    pub marker: PassageMarkerI,
    pub next: *mut PassageMarkerList,
}
pub type PassageMarkerList = passageList_st;
pub type GapMarker = gapMarker_st;
pub type FibHeap = fibheap;
pub type FibHeapNode = fibheap_el;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mask_st {
    pub start: Coordinate,
    pub finish: Coordinate,
    pub next: *mut Mask,
}
pub type Mask = mask_st;
pub type RecycleBin = recycleBin_st;
pub type ReferenceCoord = referenceCoord_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct referenceCoord_st {
    pub start: IDnum,
    pub finish: IDnum,
    pub name: *mut c_char,
    pub positive_strand: boolean,
}
pub type ReferenceMapping = refMap_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct refMap_st {
    pub start: IDnum,
    pub finish: IDnum,
    pub refID: IDnum,
    pub refStart: IDnum,
    pub refFinish: IDnum,
}
pub const MAXLINE: c_int = 5000;
pub const REFERENCE: c_int = 2 * CATEGORIES + 2;
pub const NULL_IDX: c_int = 0;
unsafe fn copyMarkers(mut node: *mut Node) -> *mut PassageMarkerList {
    let mut list: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut new: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut currentMarker: PassageMarkerI = 0;
    currentMarker = getMarker(node);
    while currentMarker != NULL_IDX as PassageMarkerI {
        new = newPassageMarkerList(currentMarker, list);
        list = new;
        currentMarker = getNextInNode(currentMarker);
    }
    return list;
}
unsafe fn removeDead(mut list: *mut *mut PassageMarkerList) -> boolean {
    let mut current: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut next: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut removed: boolean = false_0 as boolean;
    if (*list).is_null() {
        return false_0 as boolean;
    }
    current = *list;
    while !(*current).next.is_null() {
        next = (*current).next;
        if isTerminal((*next).marker) != 0 {
            removed = true_0 as boolean;
            (*current).next = (*next).next;
            deallocatePassageMarkerList(next);
        } else {
            current = (*current).next;
        }
    }
    current = *list;
    if isTerminal((*current).marker) != 0 {
        removed = true_0 as boolean;
        *list = (*current).next;
        deallocatePassageMarkerList(current);
    }
    return removed;
}
unsafe fn chooseDestination(mut list: *mut PassageMarkerList) -> *mut Node {
    let mut current: *mut PassageMarkerList = list;
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    destination = getNode(getNextInSequence((*current).marker));
    while !current.is_null() {
        if getNode(getNextInSequence((*current).marker)) != destination {
            return ::core::ptr::null_mut::<Node>();
        }
        current = (*current).next;
    }
    return destination;
}
unsafe fn destroyPassageMarkerList(mut list: *mut *mut PassageMarkerList) {
    let mut ptr: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    while !(*list).is_null() {
        ptr = *list;
        *list = (*ptr).next;
        deallocatePassageMarkerList(ptr);
    }
}
unsafe fn updateMarkers(mut list: *mut PassageMarkerList) {
    let mut current: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    current = list;
    while !current.is_null() {
        (*current).marker = getNextInSequence((*current).marker);
        current = (*current).next;
    }
}
pub unsafe fn computeSubsequentNodesLength(mut node: *mut Node) -> Coordinate {
    let mut list: *mut PassageMarkerList = ::core::ptr::null_mut::<PassageMarkerList>();
    let mut nextNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut uncertain: boolean = false_0 as boolean;
    list = copyMarkers(node);
    loop {
        if removeDead(&raw mut list) != 0 {
            uncertain = true_0 as boolean;
        }
        if uncertain as c_int != 0 && simpleArcCount(node) > 1 {
            destroyPassageMarkerList(&raw mut list);
            return totalLength;
        }
        if list.is_null() {
            return totalLength;
        }
        nextNode = chooseDestination(list);
        if nextNode.is_null() {
            destroyPassageMarkerList(&raw mut list);
            return totalLength;
        }
        totalLength = (totalLength as c_long + getNodeLength(nextNode) as c_long) as Coordinate;
        updateMarkers(list);
    }
}
pub unsafe fn computeVirtualNodeLength(mut node: *mut Node) -> Coordinate {
    let mut virtualLength: Coordinate = 0;
    if node.is_null() {
        return 0 as Coordinate;
    }
    virtualLength = getNodeLength(node);
    virtualLength =
        (virtualLength as c_long + computeSubsequentNodesLength(node) as c_long) as Coordinate;
    virtualLength = (virtualLength as c_long
        + computeSubsequentNodesLength(getTwinNode(node)) as c_long)
        as Coordinate;
    return virtualLength;
}
pub unsafe fn nodeGenomicMultiplicity(mut node: *mut Node, mut firstStrain: IDnum) -> c_int {
    let mut counter: c_int = 0;
    let mut marker: PassageMarkerI = 0;
    if node.is_null() {
        return 0;
    }
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            counter += 1;
        }
        marker = getNextInNode(marker);
    }
    return counter;
}
pub unsafe fn isOnlyGenome(mut node: *mut Node, mut firstStrain: IDnum) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) >= firstStrain {
            return false_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return true_0 as boolean;
}
pub unsafe fn isOnlyStrain(mut node: *mut Node, mut firstStrain: IDnum) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            return false_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return true_0 as boolean;
}
pub unsafe fn isSNP(mut node: *mut Node, mut firstStrain: IDnum, mut WORDLENGTH: c_int) -> boolean {
    let mut sequence: IDnum = 0;
    let mut position: Coordinate = 0;
    if getNodeLength(node) != WORDLENGTH as Coordinate {
        return false_0 as boolean;
    }
    if getMarker(node) == NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    if getAbsolutePassMarkerSeqID(getMarker(node)) >= firstStrain {
        return false_0 as boolean;
    }
    if getNextInNode(getMarker(node)) != NULL_IDX as PassageMarkerI {
        return false_0 as boolean;
    }
    if arcCount(node) != 1 {
        return false_0 as boolean;
    }
    if arcCount(getTwinNode(node)) != 1 {
        return false_0 as boolean;
    }
    if isOnlyGenome(getDestination(getArc(node)), firstStrain) != 0 {
        return false_0 as boolean;
    }
    if isOnlyGenome(getDestination(getArc(getTwinNode(node))), firstStrain) != 0 {
        return false_0 as boolean;
    }
    sequence = getPassageMarkerSequenceID(getMarker(node));
    if sequence >= 0 as IDnum {
        position = getPassageMarkerStart(getMarker(node));
    } else {
        sequence = -sequence;
        position = getPassageMarkerFinish(getMarker(node));
    }
    velvetLog!(
        c"SNP\t%lld\t%ld\n".as_ptr(),
        position as c_longlong,
        sequence as c_long,
    );
    return true_0 as boolean;
}
pub unsafe fn removeStrainMarkers(mut node: *mut Node, mut firstStrain: IDnum) {
    let mut marker: PassageMarkerI = 0;
    let mut tmp: PassageMarkerI = NULL_IDX as PassageMarkerI;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        tmp = getNextInNode(marker);
        if getAbsolutePassMarkerSeqID(marker) >= firstStrain {
            destroyPassageMarker(marker);
        }
        marker = tmp;
    }
}
pub unsafe fn commonLength(mut node: *mut Node, mut firstStrain: IDnum) -> Coordinate {
    let mut marker: PassageMarkerI = getMarker(node);
    let mut orig: c_int = 0;
    let mut strain: c_int = 0;
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            orig += 1;
        } else {
            strain += 1;
        }
        marker = getNextInNode(marker);
    }
    if orig == 0 || strain == 0 {
        return 0 as Coordinate;
    }
    return orig as Coordinate * getNodeLength(node);
}
pub unsafe fn isMixed(mut node: *mut Node, mut firstStrain: IDnum) -> boolean {
    return (isOnlyStrain(node, firstStrain) == 0 && isOnlyGenome(node, firstStrain) == 0) as c_int
        as boolean;
}
pub unsafe fn countLocalBreakpoints(mut marker: PassageMarkerI, mut firstStrain: IDnum) -> c_int {
    let mut localMarker: PassageMarkerI = 0;
    let mut sequenceID: IDnum = getAbsolutePassMarkerSeqID(marker);
    let mut localSeqID: IDnum = 0;
    let mut start: Coordinate = getPassageMarkerStart(marker);
    let mut localNode: *mut Node = getNode(marker);
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut arcCount_0: c_int = 0;
    let mut arcIndex: c_int = 0;
    let mut arcStatus: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut counter: c_int = 0;
    if isMixed(localNode, firstStrain) == 0 {
        return 0;
    }
    arc = getArc(localNode);
    while !arc.is_null() {
        arcCount_0 += 1;
        arc = getNextArc(arc);
    }
    arcStatus = callocOrExit3(
        arcCount_0 as size_t,
        size_of::<boolean>() as size_t,
        c"boolean".as_ptr(),
    ) as *mut boolean;
    localMarker = getMarker(localNode);
    while localMarker != NULL_IDX as PassageMarkerI {
        localSeqID = getAbsolutePassMarkerSeqID(localMarker);
        if !(localSeqID >= firstStrain) {
            if localSeqID < sequenceID {
                return 0;
            }
            if localSeqID == sequenceID && getPassageMarkerStart(localMarker) < start {
                return 0;
            }
            destination = getNode(getNextInSequence(localMarker));
            arcIndex = 0;
            arc = getArc(localNode);
            while getDestination(arc) != destination {
                arcIndex += 1;
                arc = getNextArc(arc);
            }
            *arcStatus.offset(arcIndex as isize) = true_0 as boolean;
        }
        localMarker = getNextInNode(localMarker);
    }
    arcIndex = 0;
    arc = getArc(localNode);
    while !arc.is_null() {
        if *arcStatus.offset(arcIndex as isize) == 0
            && isMixed(getDestination(arc), firstStrain) as c_int != 0
        {
            counter += 1;
        }
        arcIndex += 1;
        arc = getNextArc(arc);
    }
    free(arcStatus as *mut c_void);
    return counter;
}
pub unsafe fn genomeMarkerCount(mut node: *mut Node, mut firstStrain: IDnum) -> IDnum {
    let mut marker: PassageMarkerI = 0;
    let mut counter: IDnum = 0 as IDnum;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            counter += 1;
        }
        marker = getNextInNode(marker);
    }
    return counter;
}
pub unsafe fn readCoverage(mut node: *mut Node) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut sum: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getTwinMarker(marker) == NULL_IDX as PassageMarkerI {
            velvetLog!(c"Node %li screwed up\n".as_ptr(), getNodeID(node) as c_long,);
            velvetLog!(
                c"Sequence %li\n".as_ptr(),
                getPassageMarkerSequenceID(marker) as c_long,
            );
            abort();
        }
        sum = (sum as c_long + getPassageMarkerLength(marker) as c_long) as Coordinate;
        marker = getNextInNode(marker);
    }
    return sum;
}
pub unsafe fn refReadCoverage(mut node: *mut Node, mut firstStrain: IDnum) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut sum: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            sum = (sum as c_long + getPassageMarkerLength(marker) as c_long) as Coordinate;
        }
        marker = getNextInNode(marker);
    }
    return sum;
}
pub unsafe fn newReadCoverage(mut node: *mut Node, mut firstStrain: IDnum) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut sum: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) >= firstStrain {
            sum = (sum as c_long + getPassageMarkerLength(marker) as c_long) as Coordinate;
            if getPassageMarkerLength(marker) < 0 as Coordinate {
                velvetLog!(
                    c"Bizarre marker %li at node %li\n".as_ptr(),
                    getPassageMarkerSequenceID(marker) as c_long,
                    getNodeID(node) as c_long,
                );
            }
        }
        marker = getNextInNode(marker);
    }
    return sum;
}
unsafe fn printShortCounts(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
) {
    let mut counts: [IDnum; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut cat: Category = 0;
    let mut shortReadIndex: IDnum = 0;
    let mut readID: IDnum = 0;
    let mut shortReadCount: IDnum = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut twinArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut twinIndex: IDnum = 0;
    let mut twinCount: IDnum = 0;
    if readStartsAreActivated(graph) == 0 {
        cat = 0 as Category;
        while (cat as c_int) < CATEGORIES {
            velvetFprintf!(outfile, c"\tN/A".as_ptr(),);
            cat += 1;
        }
        return;
    }
    shortReadCount = getNodeReadCount(node, graph);
    array = getNodeReads(node, graph);
    twinCount = getNodeReadCount(getTwinNode(node), graph);
    twinArray = getNodeReads(getTwinNode(node), graph);
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        counts[cat as usize] = 0 as IDnum;
        cat += 1;
    }
    // Reads of either strand, in order of ID; one that lies on both counts once
    shortReadIndex = 0 as IDnum;
    while shortReadIndex < shortReadCount || twinIndex < twinCount {
        readID = IDnum::MAX;
        if shortReadIndex < shortReadCount {
            readID = getShortReadMarkerID(getShortReadMarkerAtIndex(array, shortReadIndex));
        }
        if twinIndex < twinCount {
            let twinID = getShortReadMarkerID(getShortReadMarkerAtIndex(twinArray, twinIndex));
            if twinID <= readID {
                twinIndex += 1;
            }
            if twinID >= readID {
                shortReadIndex += 1;
            }
            readID = readID.min(twinID);
        } else {
            shortReadIndex += 1;
        }
        cat =
            (*(*reads).categories.offset((readID - 1 as IDnum) as isize) as c_int / 2) as Category;
        counts[cat as usize] += 1;
    }
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        velvetFprintf!(outfile, c"\t%li".as_ptr(), counts[cat as usize] as c_long,);
        cat += 1;
    }
}
#[cfg(not(feature = "single-coverage"))]
pub unsafe fn displayGeneralStatistics(
    mut graph: *mut Graph,
    mut filename: *mut c_char,
    mut reads: *mut ReadSet,
) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut cat: Category = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    outfile = fopen(filename, c"w".as_ptr());
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing into stats file %s...\n".as_ptr(), filename,);
    }
    velvetFprintf!(outfile, c"ID\tlgth\tout\tin\tlong_cov".as_ptr(),);
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        velvetFprintf!(outfile, c"\tshort%i_cov".as_ptr(), cat as c_int + 1,);
        velvetFprintf!(outfile, c"\tshort%i_Ocov".as_ptr(), cat as c_int + 1,);
        cat += 1;
    }
    velvetFprintf!(outfile, c"\tlong_nb".as_ptr(),);
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        velvetFprintf!(outfile, c"\tshort%i_nb".as_ptr(), cat as c_int + 1,);
        cat += 1;
    }
    velvetFprintf!(outfile, c"\n".as_ptr());
    nodeIndex = 1 as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            velvetFprintf!(
                outfile,
                c"%ld\t%lld\t%i\t%i".as_ptr(),
                getNodeID(node) as c_long,
                getNodeLength(node) as c_longlong,
                arcCount(node),
                arcCount(getTwinNode(node)),
            );
            if getNodeLength(node) > 0 as Coordinate {
                velvetFprintf!(
                    outfile,
                    c"\t%f".as_ptr(),
                    readCoverage(node) as c_double / getNodeLength(node) as c_double,
                );
                cat = 0 as Category;
                while (cat as c_int) < CATEGORIES {
                    velvetFprintf!(
                        outfile,
                        c"\t%f".as_ptr(),
                        getVirtualCoverage(node, cat) as c_double / getNodeLength(node) as c_double,
                    );
                    velvetFprintf!(
                        outfile,
                        c"\t%f".as_ptr(),
                        getOriginalVirtualCoverage(node, cat) as c_double
                            / getNodeLength(node) as c_double,
                    );
                    cat += 1;
                }
            } else {
                velvetFprintf!(outfile, c"\tInf".as_ptr(),);
                cat = 0 as Category;
                while (cat as c_int) < CATEGORIES {
                    velvetFprintf!(outfile, c"\tInf\tInf".as_ptr(),);
                    cat += 1;
                }
            }
            velvetFprintf!(outfile, c"\t%li".as_ptr(), markerCount(node) as c_long,);
            printShortCounts(outfile, node, graph, reads);
            velvetFprintf!(outfile, c"\n".as_ptr());
        }
        nodeIndex += 1;
    }
    fclose(outfile);
}

#[cfg(feature = "single-coverage")]
pub unsafe fn displayGeneralStatistics(
    mut graph: *mut Graph,
    mut filename: *mut c_char,
    mut reads: *mut ReadSet,
) {
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut cat: Category = 0;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    outfile = fopen(filename, c"w".as_ptr());
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing into stats file %s...\n".as_ptr(), filename,);
    }
    velvetFprintf!(outfile, c"ID\tlgth\tout\tin\tlong_cov".as_ptr(),);
    velvetFprintf!(outfile, c"\tshort_cov".as_ptr(),);
    velvetFprintf!(outfile, c"\tlong_nb".as_ptr(),);
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        velvetFprintf!(outfile, c"\tshort%i_nb".as_ptr(), cat as c_int + 1,);
        cat += 1;
    }
    velvetFprintf!(outfile, c"\n".as_ptr());
    nodeIndex = 1 as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !node.is_null() {
            velvetFprintf!(
                outfile,
                c"%ld\t%lld\t%i\t%i".as_ptr(),
                getNodeID(node) as c_long,
                getNodeLength(node) as c_longlong,
                arcCount(node),
                arcCount(getTwinNode(node)),
            );
            if getNodeLength(node) > 0 as Coordinate {
                velvetFprintf!(
                    outfile,
                    c"\t%f".as_ptr(),
                    readCoverage(node) as c_double / getNodeLength(node) as c_double,
                );
                velvetFprintf!(
                    outfile,
                    c"\t%f".as_ptr(),
                    getVirtualCoverage(node) as c_double / getNodeLength(node) as c_double,
                );
            } else {
                velvetFprintf!(outfile, c"\tInf".as_ptr(),);
                velvetFprintf!(outfile, c"\tInf".as_ptr(),);
            }
            velvetFprintf!(outfile, c"\t%li".as_ptr(), markerCount(node) as c_long,);
            printShortCounts(outfile, node, graph, reads);
            velvetFprintf!(outfile, c"\n".as_ptr());
        }
        nodeIndex += 1;
    }
    fclose(outfile);
}
pub unsafe fn displayLocalBreakpoint(
    mut strainMarker: PassageMarkerI,
    mut firstStrain: IDnum,
    mut genomeMarker_0: PassageMarkerI,
    mut genomeDestination: *mut *mut Node,
    mut strainDestination: *mut *mut Node,
    mut counter: *mut IDnum,
    mut nodeCount_0: IDnum,
) {
    let mut isTranslocation: boolean = 0;
    let mut marker: PassageMarkerI = 0;
    let mut destination: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destinationA: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination2: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut destination2A: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut node1: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut node2: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut localID: IDnum = getNodeID(getNode(strainMarker));
    if strainMarker == genomeMarker_0 {
        return;
    }
    destinationA = getNode(getNextInSequence(strainMarker));
    if destinationA.is_null() {
        return;
    }
    if isDestinationToMarker(genomeMarker_0, destinationA) != 0 {
        return;
    }
    destination2A = getNode(getNextInSequence(genomeMarker_0));
    if destination2A.is_null() {
        return;
    }
    velvetLog!(
        c"Lengths %lld %lld\n".as_ptr(),
        getNodeLength(destinationA) as c_longlong,
        getNodeLength(destination2A) as c_longlong,
    );
    destination = getNode(getNextInSequence(getNextInSequence(strainMarker)));
    if destination.is_null() {
        return;
    }
    if nodeGenomicMultiplicity(destination, firstStrain) != 1 {
        return;
    }
    destination2 = getNode(getNextInSequence(getNextInSequence(genomeMarker_0)));
    if destination2.is_null() {
        return;
    }
    if destination == destination2 {
        return;
    }
    if isOnlyGenome(destination2, firstStrain) != 0 {
        return;
    }
    setSingleNodeStatus(getNode(strainMarker), true_0 as boolean);
    let ref mut fresh18 = *strainDestination.offset((localID + nodeCount_0) as isize);
    *fresh18 = destination;
    let ref mut fresh19 = *genomeDestination.offset((localID + nodeCount_0) as isize);
    *fresh19 = destination2;
    velvetLog!(
        c"lengths %lld\t%lld\n".as_ptr(),
        getNodeLength(destinationA) as c_longlong,
        getNodeLength(destination2A) as c_longlong,
    );
    isTranslocation = true_0 as boolean;
    marker = getMarker(destination);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) == getAbsolutePassMarkerSeqID(genomeMarker_0) {
            isTranslocation = false_0 as boolean;
            break;
        } else {
            marker = getNextInNode(marker);
        }
    }
    if isTranslocation != 0 {
        velvetLog!(
            c"BREAK TRANS\t%ld\t%lld\t%lld\t%lld\n".as_ptr(),
            getAbsolutePassMarkerSeqID(genomeMarker_0) as c_long,
            getPassageMarkerStart(genomeMarker_0) as c_longlong,
            getNodeLength(destinationA) as c_longlong,
            getNodeLength(destination2A) as c_longlong,
        );
        let ref mut fresh20 = *counter.offset(2 as isize);
        *fresh20 += 1;
        return;
    }
    velvetLog!(
        c"BREAK INTRA\t%ld\t%lld\t%lld\t%lld\n".as_ptr(),
        getAbsolutePassMarkerSeqID(genomeMarker_0) as c_long,
        getPassageMarkerStart(genomeMarker_0) as c_longlong,
        getNodeLength(destinationA) as c_longlong,
        getNodeLength(destination2A) as c_longlong,
    );
    let ref mut fresh21 = *counter.offset(1 as isize);
    *fresh21 += 1;
    if getPassageMarkerSequenceID(marker) != -getPassageMarkerSequenceID(genomeMarker_0) {
        return;
    }
    node1 = getTwinNode(destination);
    if getNodeStatus(node1) != 0 {
        node2 = getTwinNode(*genomeDestination.offset((getNodeID(node1) + nodeCount_0) as isize));
        if getNodeStatus(node2) != 0 {
            if *strainDestination.offset((getNodeID(node2) + nodeCount_0) as isize) == destination2
            {
                let ref mut fresh22 = *counter.offset(1 as isize);
                *fresh22 = (*fresh22 as IDnum - 4 as IDnum) as IDnum;
                let ref mut fresh23 = *counter.offset(0 as isize);
                *fresh23 += 1;
            }
        }
    }
}
pub unsafe fn genomeMarker(mut node: *mut Node, mut firstStrain: IDnum) -> PassageMarkerI {
    let mut marker: PassageMarkerI = 0;
    if genomeMarkerCount(node, firstStrain) != 1 as IDnum {
        return NULL_IDX as PassageMarkerI;
    }
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if getAbsolutePassMarkerSeqID(marker) < firstStrain {
            return marker;
        }
        marker = getNextInNode(marker);
    }
    return NULL_IDX as PassageMarkerI;
}
pub unsafe fn exportArcSequence(
    mut arc: *mut Arc,
    mut outfile: *mut FILE,
    mut WORDLENGTH: c_int,
    mut sequences: *mut *mut TightString,
) {
    let mut str: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut output: *mut TightString =
        newTightString(getNodeLength(getOrigin(arc)) + getNodeLength(getDestination(arc)));
    appendNodeSequence(getOrigin(arc), output, 0 as Coordinate);
    appendNodeSequence(getDestination(arc), output, getNodeLength(getOrigin(arc)));
    str = readTightString(output);
    velvetFprintf!(
        outfile,
        c"> ARC from NODE %li".as_ptr(),
        getNodeID(getOrigin(arc)) as c_long,
    );
    velvetFprintf!(outfile, c"%s\n".as_ptr(), str,);
    destroyTightString(output);
    free(str as *mut c_void);
}
pub unsafe fn projectGraphToFile(
    mut graph: *mut Graph,
    mut filename: *mut c_char,
    mut WORDLENGTH: c_int,
    mut sequences: *mut *mut TightString,
) {
    let mut outfile: *mut FILE = fopen(filename, c"w".as_ptr());
    let mut index: IDnum = 0;
    let mut currentNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if outfile.is_null() {
        velvetLog!(c"Could not open %s, sorry\n".as_ptr(), filename,);
        return;
    }
    index = 1 as IDnum;
    while index < nodeCount(graph) {
        currentNode = getNodeInGraph(graph, index);
        arc = getArc(currentNode);
        while !arc.is_null() {
            exportArcSequence(arc, outfile, WORDLENGTH, sequences);
            arc = getNextArc(arc);
        }
        arc = getArc(getTwinNode(currentNode));
        while !arc.is_null() {
            exportArcSequence(arc, outfile, WORDLENGTH, sequences);
            arc = getNextArc(arc);
        }
        index += 1;
    }
    fclose(outfile);
}
static mut maskMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
unsafe fn allocateMask() -> *mut Mask {
    if maskMemory.is_null() {
        maskMemory = newRecycleBin(size_of::<Mask>() as size_t, 10000);
    }
    return allocatePointer(maskMemory) as *mut Mask;
}
unsafe fn deallocateMask(mut mask: *mut Mask) {
    deallocatePointer(maskMemory, mask as *mut c_void);
}
unsafe fn newMask(mut position: Coordinate) -> *mut Mask {
    let mut mask: *mut Mask = allocateMask();
    (*mask).start = position;
    (*mask).finish = position;
    (*mask).next = ::core::ptr::null_mut::<Mask>();
    return mask;
}
unsafe fn lowCoverageRegions(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut length: size_t,
    mut cutoff: IDnum,
    mut nodeLength: Coordinate,
) -> *mut Mask {
    let mut indexStart: size_t = 0 as size_t;
    let mut indexStop: size_t = 0 as size_t;
    let mut currentValue: c_int = 0;
    // A region holds the positions from start up to, not including, finish.
    // The one before the first read is open until enough reads have started.
    let mut regions: *mut Mask = newMask(0 as Coordinate);
    let mut lastRegion: *mut Mask = regions;
    let mut openMask: boolean = true_0 as boolean;
    while indexStop < length {
        if indexStart < length
            && *starts.offset(indexStart as isize) <= *stops.offset(indexStop as isize)
        {
            if currentValue as IDnum == cutoff - 1 as IDnum && openMask != 0 {
                (*lastRegion).finish = *starts.offset(indexStart as isize);
                openMask = false_0 as boolean;
            }
            currentValue += 1;
            indexStart = indexStart.wrapping_add(1);
        } else {
            // The stop is the last position that the read covers
            if currentValue as IDnum == cutoff
                && *stops.offset(indexStop as isize) + (1 as Coordinate) < nodeLength
            {
                (*lastRegion).next = newMask(*stops.offset(indexStop as isize) + 1 as Coordinate);
                lastRegion = (*lastRegion).next;
                openMask = true_0 as boolean;
            }
            currentValue -= 1;
            indexStop = indexStop.wrapping_add(1);
        }
    }
    if openMask != 0 {
        (*lastRegion).finish = nodeLength;
    }
    free(starts as *mut c_void);
    free(stops as *mut c_void);
    return regions;
}
unsafe extern "C" fn compareCoords(mut A: *const c_void, mut B: *const c_void) -> c_int {
    let mut a_p: *mut Coordinate = A as *mut Coordinate;
    let mut b_p: *mut Coordinate = B as *mut Coordinate;
    let mut a: Coordinate = *a_p;
    let mut b: Coordinate = *b_p;
    if a < b {
        return -(1);
    } else if a > b {
        return 1;
    } else {
        return 0;
    };
}
unsafe fn sortCoords(mut array: *mut Coordinate, mut length: IDnum) {
    qsort(array as *mut Coordinate, length as size_t, compareCoords);
}
unsafe fn getShortReadCoords(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut readLengths: *mut ShortLength,
) {
    let mut markers: *mut ShortReadMarker = getNodeReads(node, graph);
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    index = 0 as IDnum;
    while index < getNodeReadCount(node, graph) {
        marker = getShortReadMarkerAtIndex(markers, index);
        *starts.offset(index as isize) = getShortReadMarkerPosition(marker);
        *stops.offset(index as isize) = *starts.offset(index as isize)
            - getShortReadMarkerOffset(marker) as Coordinate
            + *readLengths.offset((getShortReadMarkerID(marker) - 1 as IDnum) as isize)
                as Coordinate
            - 1 as Coordinate;
        index += 1;
    }
}
unsafe fn getShortReadTwinCoords(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut readLengths: *mut ShortLength,
    mut offset: IDnum,
) {
    let mut markers: *mut ShortReadMarker = getNodeReads(getTwinNode(node), graph);
    let mut marker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: IDnum = 0;
    index = 0 as IDnum;
    while index < getNodeReadCount(getTwinNode(node), graph) {
        marker = getShortReadMarkerAtIndex(markers, index);
        *stops.offset((index + offset) as isize) =
            getNodeLength(node) - 1 as Coordinate - getShortReadMarkerPosition(marker);
        *starts.offset((index + offset) as isize) = *stops.offset((index + offset) as isize)
            + getShortReadMarkerOffset(marker) as Coordinate
            - *readLengths.offset((getShortReadMarkerID(marker) - 1 as IDnum) as isize)
                as Coordinate
            + 1 as Coordinate;
        index += 1;
    }
}
unsafe fn getLongReadCoords(
    mut starts: *mut Coordinate,
    mut stops: *mut Coordinate,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut offset: IDnum,
) {
    let mut marker: PassageMarkerI = 0;
    let mut index: IDnum = offset;
    marker = getMarker(node);
    while marker != 0 {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize) as c_int
            != REFERENCE
        {
            *starts.offset(index as isize) = getStartOffset(marker);
            let fresh6 = index;
            index = index + 1;
            *stops.offset(fresh6 as isize) =
                getNodeLength(node) - 1 as Coordinate - getFinishOffset(marker);
        } else {
            *starts.offset(index as isize) = -(5) as Coordinate;
            let fresh7 = index;
            index = index + 1;
            *stops.offset(fresh7 as isize) = -(10) as Coordinate;
        }
        marker = getNextInNode(marker);
    }
}
unsafe fn findLowCoverageRegions(
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut cutoff: IDnum,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
) -> *mut Mask {
    let mut nodeReads: IDnum = getNodeReadCount(node, graph);
    let mut twinReads: IDnum = getNodeReadCount(getTwinNode(node), graph);
    let mut longReads: IDnum = markerCount(node);
    let mut length: IDnum = nodeReads + twinReads + longReads;
    let mut starts: *mut Coordinate = callocOrExit3(
        length as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    let mut stops: *mut Coordinate = callocOrExit3(
        length as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    getShortReadCoords(starts, stops, node, graph, readLengths);
    getShortReadTwinCoords(starts, stops, node, graph, readLengths, nodeReads);
    getLongReadCoords(starts, stops, node, graph, reads, nodeReads + twinReads);
    sortCoords(starts, length);
    sortCoords(stops, length);
    return lowCoverageRegions(starts, stops, length as size_t, cutoff, getNodeLength(node));
}
/// The bases of a contig: N in gaps, and lower case where fewer than `cutoff`
/// reads cover them.
unsafe fn longNodeSequence(
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
    mut cutoff: IDnum,
) -> Vec<u8> {
    let mut WORDLENGTH: c_int = getWordLength(graph);
    let mut mask: *mut Mask = ::core::ptr::null_mut::<Mask>();
    if readStartsAreActivated(graph) as c_int != 0 && cutoff > 0 as IDnum {
        mask = findLowCoverageRegions(node, graph, cutoff, reads, readLengths);
    }
    let mut tString: *mut TightString = expandNode(node, WORDLENGTH);
    let mut gap: *mut GapMarker = getGap(node, graph);
    let length = getLength(tString) as Coordinate;
    let mut bases = Vec::with_capacity(length as usize);
    for position in 0..length {
        let nucleotide = getNucleotideChar(position, tString) as u8;
        // The first word lies before the coordinates of the node.
        let coordinate = position - WORDLENGTH as Coordinate + 1 as Coordinate;
        if coordinate < 1 {
            bases.push(nucleotide);
            continue;
        }
        while !gap.is_null() && coordinate >= getGapFinish(gap) {
            gap = getNextGap(gap);
        }
        while !mask.is_null() && coordinate >= (*mask).finish {
            let next = (*mask).next;
            deallocateMask(mask);
            mask = next;
        }
        if !gap.is_null() && coordinate >= getGapStart(gap) {
            bases.push(b'N');
        } else if !mask.is_null() && coordinate >= (*mask).start {
            bases.push(nucleotide.to_ascii_lowercase());
        } else {
            bases.push(nucleotide);
        }
    }
    destroyTightString(tString);
    bases
}

unsafe fn nodeCoverage(mut node: *mut Node) -> c_double {
    ((getTotalCoverage(node) + readCoverage(node)) as c_float / getNodeLength(node) as c_float)
        as c_double
}

/// The contigs that `exportLongNodeSequences` writes: node, coverage and bases.
pub(crate) unsafe fn longNodeSequences(
    graph: *mut Graph,
    minLength: Coordinate,
    reads: *mut ReadSet,
    readLengths: *mut ShortLength,
    minCov: IDnum,
) -> Vec<(IDnum, c_double, Vec<u8>)> {
    let mut contigs = Vec::new();
    for nodeIndex in 1..=nodeCount(graph) {
        let node = getNodeInGraph(graph, nodeIndex);
        if !(node.is_null() || getNodeLength(node) < minLength) {
            let bases = longNodeSequence(node, graph, reads, readLengths, minCov);
            contigs.push((nodeIndex, nodeCoverage(node), bases));
        }
    }
    if !maskMemory.is_null() {
        destroyRecycleBin(maskMemory);
    }
    maskMemory = ::core::ptr::null_mut::<RecycleBin>();
    contigs
}

unsafe fn exportLongNodeSequence(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
    mut cutoff: IDnum,
) {
    let bases = longNodeSequence(node, graph, reads, readLengths, cutoff);
    velvetFprintf!(
        outfile,
        c">NODE_%ld_length_%lld_cov_%f\n".as_ptr(),
        getNodeID(node) as c_long,
        getNodeLength(node) as c_longlong,
        nodeCoverage(node),
    );
    for line in bases.chunks(60) {
        fwrite(line.as_ptr() as *const c_void, 1, line.len(), outfile);
        velvetFprintf!(outfile, c"\n".as_ptr());
    }
}
pub unsafe fn exportLongNodeSequences(
    mut filename: *mut c_char,
    mut graph: *mut Graph,
    mut minLength: Coordinate,
    mut reads: *mut ReadSet,
    mut readLengths: *mut ShortLength,
    mut minCov: IDnum,
) {
    let mut outfile: *mut FILE = fopen(filename, c"w".as_ptr());
    let mut nodeIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing contigs into %s...\n".as_ptr(), filename,);
    }
    nodeIndex = 1 as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !(node.is_null() || getNodeLength(node) < minLength) {
            exportLongNodeSequence(outfile, node, graph, reads, readLengths, minCov);
        }
        nodeIndex += 1;
    }
    if !maskMemory.is_null() {
        destroyRecycleBin(maskMemory);
    }
    maskMemory = ::core::ptr::null_mut::<RecycleBin>();
    fclose(outfile);
}
pub unsafe fn maxLength(mut graph: *mut Graph) -> Coordinate {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut max: Coordinate = 0 as Coordinate;
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() && getNodeLength(node) > max {
            max = getNodeLength(node);
        }
        index += 1;
    }
    return max;
}
pub unsafe fn n50(mut graph: *mut Graph) -> Coordinate {
    let mut heap: *mut FibHeap = newFibHeap();
    let mut index: IDnum = 0;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut sumLength: Coordinate = 0 as Coordinate;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    if nodeCount(graph) == 0 as IDnum {
        velvetLog!(c"EMPTY GRAPH\n".as_ptr());
        destroyHeap(heap);
        return 0 as Coordinate;
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            insertNodeIntoHeap(heap, getNodeLength(node), node);
            totalLength = (totalLength as c_long + getNodeLength(node) as c_long) as Coordinate;
        }
        index += 1;
    }
    totalLength = (totalLength as c_long / 2 as c_long) as Coordinate;
    node = removeNextNodeFromHeap(heap);
    while !node.is_null() {
        sumLength = (sumLength as c_long + getNodeLength(node) as c_long) as Coordinate;
        if sumLength >= totalLength {
            break;
        }
        node = removeNextNodeFromHeap(heap);
    }
    destroyHeap(heap);
    return getNodeLength(node);
}
pub unsafe extern "C" fn compareNodeCovs(mut A: *const c_void, mut B: *const c_void) -> c_int {
    let mut nodeA: *mut Node = *(A as *mut *mut Node);
    let mut nodeB: *mut Node = *(B as *mut *mut Node);
    let mut covA: c_double = 0.;
    let mut covB: c_double = 0.;
    if getNodeLength(nodeA) == 0 as Coordinate {
        nodeA = ::core::ptr::null_mut::<Node>();
    }
    if getNodeLength(nodeB) == 0 as Coordinate {
        nodeB = ::core::ptr::null_mut::<Node>();
    }
    if nodeA.is_null() && nodeB.is_null() {
        return 0;
    }
    if nodeA.is_null() {
        return 1;
    }
    if nodeB.is_null() {
        return -(1);
    }
    covA = getTotalCoverage(nodeA) as c_double / getNodeLength(nodeA) as c_double;
    covB = getTotalCoverage(nodeB) as c_double / getNodeLength(nodeB) as c_double;
    if covA > covB {
        return 1;
    }
    if covA == covB {
        return 0;
    }
    return -(1);
}
/// Null without a directory, as in the library.
unsafe fn openLog(directory: *mut c_char) -> *mut FILE {
    if directory.is_null() {
        return ::core::ptr::null_mut();
    }
    let logFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    strcpy(logFilename, directory);
    strcat(logFilename, c"/Log".as_ptr());
    let logFile = fopen(logFilename, c"a".as_ptr());
    if logFile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            logFilename,
        );
    }
    free(logFilename as *mut c_void);
    logFile
}
pub unsafe fn estimated_cov(mut graph: *mut Graph, mut directory: *mut c_char) -> c_double {
    let mut nodeArray: *mut *mut Node = callocOrExit3(
        nodeCount(graph) as size_t,
        size_of::<*mut Node>() as size_t,
        c"Node*".as_ptr(),
    ) as *mut *mut Node;
    let mut index: IDnum = 0;
    let mut halfTotalLength: Coordinate = 0 as Coordinate;
    let mut sumLength: Coordinate = 0 as Coordinate;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut logFile: *mut FILE = openLog(directory);
    velvetLog!(c"Measuring median coverage depth...\n".as_ptr());
    if nodeCount(graph) == 0 as IDnum {
        velvetLog!(c"EMPTY GRAPH\n".as_ptr());
        free(nodeArray as *mut c_void);
        fclose(logFile);
        return 0 as c_double;
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        let ref mut fresh8 = *nodeArray.offset((index - 1 as IDnum) as isize);
        *fresh8 = node;
        if !node.is_null() {
            halfTotalLength =
                (halfTotalLength as c_long + getNodeLength(node) as c_long) as Coordinate;
        }
        index += 1;
    }
    halfTotalLength = (halfTotalLength as c_long / 2 as c_long) as Coordinate;
    qsort(
        nodeArray as *mut *mut Node,
        nodeCount(graph) as size_t,
        compareNodeCovs,
    );
    index = 0 as IDnum;
    while index < nodeCount(graph) {
        node = *nodeArray.offset(index as isize);
        sumLength = (sumLength as c_long + getNodeLength(node) as c_long) as Coordinate;
        if sumLength >= halfTotalLength {
            velvetLog!(
                c"Median coverage depth = %f\n".as_ptr(),
                getTotalCoverage(node) as c_double / getNodeLength(node) as c_double,
            );
            if !logFile.is_null() {
                velvetFprintf!(
                    logFile,
                    c"Median coverage depth = %f\n".as_ptr(),
                    getTotalCoverage(node) as c_double / getNodeLength(node) as c_double,
                );
            }
            free(nodeArray as *mut c_void);
            fclose(logFile);
            return getTotalCoverage(node) as c_double / getNodeLength(node) as c_double;
        }
        index += 1;
    }
    free(nodeArray as *mut c_void);
    fclose(logFile);
    return -(1) as c_double;
}
unsafe fn terminalReferenceMarker(mut node: *mut Node, mut reads: *mut ReadSet) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != 0 {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize) as c_int
            == REFERENCE
            && (getNextInSequence(marker) == 0 || getPreviousInSequence(marker) == 0)
        {
            return true_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return false_0 as boolean;
}
unsafe fn hasReferenceMarker(mut node: *mut Node, mut reads: *mut ReadSet) -> boolean {
    let mut marker: PassageMarkerI = 0;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        if *(*reads)
            .categories
            .offset((getAbsolutePassMarkerSeqID(marker) - 1 as IDnum) as isize) as c_int
            == REFERENCE
        {
            return true_0 as boolean;
        }
        marker = getNextInNode(marker);
    }
    return false_0 as boolean;
}
#[inline]
unsafe fn destroyNodePassageMarkers(mut graph: *mut Graph, mut node: *mut Node) {
    let mut marker: PassageMarkerI = 0;
    loop {
        marker = getMarker(node);
        if !(marker != NULL_IDX as PassageMarkerI) {
            break;
        }
        if isInitial(marker) == 0 && isTerminal(marker) == 0 {
            deleteNextPassageMarker(getPreviousInSequence(marker), graph);
        }
        destroyPassageMarker(marker);
    }
}
#[inline]
unsafe fn removeNodeAndDenounceDubiousReads(
    mut graph: *mut Graph,
    mut node: *mut Node,
    mut denounceReads: boolean,
    mut res: *mut boolean,
    mut minLength: Coordinate,
    mut outfile: *mut FILE,
) {
    if denounceReads != 0 {
        let mut nodeArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
        let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
        let mut maxIndex: IDnum = 0;
        let mut index: IDnum = 0;
        let mut readID: IDnum = 0;
        nodeArray = getNodeReads(node, graph);
        maxIndex = getNodeReadCount(node, graph);
        index = 0 as IDnum;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
            readID = getShortReadMarkerID(shortMarker);
            if readID > 0 as IDnum {
                *res.offset((readID - 1 as IDnum) as isize) = true_0 as boolean;
            } else {
                *res.offset((-readID - 1 as IDnum) as isize) = true_0 as boolean;
            }
            index += 1;
        }
        nodeArray = getNodeReads(getTwinNode(node), graph);
        maxIndex = getNodeReadCount(getTwinNode(node), graph);
        index = 0 as IDnum;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(nodeArray, index);
            readID = getShortReadMarkerID(shortMarker);
            if readID > 0 as IDnum {
                *res.offset((readID - 1 as IDnum) as isize) = true_0 as boolean;
            } else {
                *res.offset((-readID - 1 as IDnum) as isize) = true_0 as boolean;
            }
            index += 1;
        }
    }
    destroyNodePassageMarkers(graph, node);
    if !outfile.is_null() && getNodeLength(node) > minLength {
        exportLongNodeSequence(
            outfile,
            node,
            graph,
            ::core::ptr::null_mut::<ReadSet>(),
            ::core::ptr::null_mut::<ShortLength>(),
            -(1 as IDnum),
        );
    }
    destroyNode(node, graph);
}
/// A graph file does not hold the reads, so what it says about them can only be
/// checked once both are loaded.
unsafe fn checkGraphReads(mut graph: *mut Graph, mut reads: *mut ReadSet) {
    let mut wordShift: Coordinate = getWordLength(graph) as Coordinate - 1 as Coordinate;
    let mut nodeID: IDnum = 0;
    let mut index: IDnum = 0;
    let mut seqID: IDnum = 0;
    let mut length: Coordinate = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut array: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    checkReadCount(graph, reads);
    nodeID = -nodeCount(graph);
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        nodeID += 1;
        if node.is_null() {
            continue;
        }
        marker = getMarker(node);
        while marker != NULL_IDX as PassageMarkerI {
            seqID = getPassageMarkerSequenceID(marker);
            if seqID > 0 as IDnum {
                length = getLength(getTightStringInArray(
                    (*reads).tSequences,
                    seqID - 1 as IDnum,
                )) as Coordinate
                    - wordShift;
                if getPassageMarkerStart(marker) > length || getPassageMarkerFinish(marker) > length
                {
                    exitErrorf!(
                        EXIT_FAILURE,
                        false_0 as boolean,
                        c"The graph file places sequence %li beyond its end: the files are corrupt or do not belong together".as_ptr(),
                        seqID as c_long,
                    );
                }
            }
            marker = getNextInNode(marker);
        }
        if readStartsAreActivated(graph) != 0 {
            array = getNodeReads(node, graph);
            index = 0 as IDnum;
            while index < getNodeReadCount(node, graph) {
                seqID = getShortReadMarkerID(getShortReadMarkerAtIndex(array, index));
                if *(*reads).categories.offset((seqID - 1 as IDnum) as isize) as c_int / 2
                    >= CATEGORIES
                {
                    exitErrorf!(
                        EXIT_FAILURE,
                        false_0 as boolean,
                        c"The graph file lists sequence %li as a short read: the files are corrupt or do not belong together".as_ptr(),
                        seqID as c_long,
                    );
                }
                index += 1;
            }
        }
    }
}
pub unsafe fn removeLowCoverageNodesAndDenounceDubiousReads(
    mut graph: *mut Graph,
    mut minCov: c_double,
    mut reads: *mut ReadSet,
    mut export: boolean,
    mut minLength: Coordinate,
    mut filename: *mut c_char,
) -> *mut boolean {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut denounceReads: boolean = readStartsAreActivated(graph);
    let mut res: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    checkGraphReads(graph, reads);
    velvetLog!(c"Removing contigs with coverage < %f...\n".as_ptr(), minCov,);
    if denounceReads != 0 {
        res = callocOrExit3(
            sequenceCount(graph) as size_t,
            size_of::<boolean>() as size_t,
            c"boolean".as_ptr(),
        ) as *mut boolean;
    }
    if export != 0 {
        outfile = fopen(filename, c"w".as_ptr());
        if outfile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not write to %s".as_ptr(),
                filename,
            );
        } else {
            velvetLog!(c"Writing contigs into %s...\n".as_ptr(), filename,);
        }
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if (getTotalCoverage(node) as c_double / getNodeLength(node) as c_double) < minCov
                && hasReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    concatenateGraph(graph);
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if (getTotalCoverage(node) as c_double / getNodeLength(node) as c_double) < minCov
                && terminalReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    if export != 0 {
        fclose(outfile);
    }
    concatenateGraph(graph);
    return res;
}
unsafe fn getLongCoverage(mut node: *mut Node) -> Coordinate {
    let mut marker: PassageMarkerI = 0;
    let mut total: Coordinate = 0 as Coordinate;
    marker = getMarker(node);
    while marker != 0 {
        total = (total as c_long + getPassageMarkerLength(marker) as c_long) as Coordinate;
        marker = getNextInNode(marker);
    }
    return total;
}
pub unsafe fn removeLowCoverageReferenceNodes(
    mut graph: *mut Graph,
    mut minCov: c_double,
    mut minLongCov: c_double,
    mut reads: *mut ReadSet,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    velvetLog!(
        c"Removing reference contigs with coverage < %f...\n".as_ptr(),
        minCov,
    );
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if ((getTotalCoverage(node) as c_double / getNodeLength(node) as c_double) < minCov
                || (getLongCoverage(node) as c_double / getNodeLength(node) as c_double)
                    < minLongCov)
                && hasReferenceMarker(node, reads) as c_int != 0
            {
                destroyNodePassageMarkers(graph, node);
                destroyNode(node, graph);
            }
        }
        index += 1;
    }
    concatenateGraph(graph);
}
pub unsafe fn removeLowLongCoverageNodesAndDenounceDubiousReads(
    mut graph: *mut Graph,
    mut minCov: c_double,
    mut reads: *mut ReadSet,
    mut res: *mut boolean,
    mut export: boolean,
    mut minLength: Coordinate,
    mut filename: *mut c_char,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut denounceReads: boolean = readStartsAreActivated(graph);
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if minCov < 0 as c_double {
        return;
    }
    velvetLog!(c"Removing contigs with coverage < %f...\n".as_ptr(), minCov,);
    if export != 0 {
        outfile = fopen(filename, c"a".as_ptr());
        if outfile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not write to %s".as_ptr(),
                filename,
            );
        } else {
            velvetLog!(c"Writing contigs into %s...\n".as_ptr(), filename,);
        }
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if (getLongCoverage(node) as c_double / getNodeLength(node) as c_double) < minCov
                && hasReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    concatenateGraph(graph);
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !(getNodeLength(node) == 0 as Coordinate) {
            if (getLongCoverage(node) as c_double / getNodeLength(node) as c_double) < minCov
                && terminalReferenceMarker(node, reads) == 0
            {
                removeNodeAndDenounceDubiousReads(
                    graph,
                    node,
                    denounceReads,
                    res,
                    minLength,
                    outfile,
                );
            }
        }
        index += 1;
    }
    if export != 0 {
        fclose(outfile);
    }
    concatenateGraph(graph);
}
pub unsafe fn removeHighCoverageNodes(
    mut graph: *mut Graph,
    mut maxCov: c_double,
    mut export: boolean,
    mut minLength: Coordinate,
    mut filename: *mut c_char,
) {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if maxCov < 0 as c_double {
        return;
    }
    velvetLog!(
        c"Applying an upper coverage cutoff of %f...\n".as_ptr(),
        maxCov,
    );
    if export != 0 {
        outfile = fopen(filename, c"w".as_ptr());
        if outfile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not write to %s".as_ptr(),
                filename,
            );
        } else {
            velvetLog!(c"Writing contigs into %s...\n".as_ptr(), filename,);
        }
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if getNodeLength(node) > 0 as Coordinate
            && getTotalCoverage(node) as c_double / getNodeLength(node) as c_double > maxCov
        {
            destroyNodePassageMarkers(graph, node);
            if export as c_int != 0 && getNodeLength(node) > minLength {
                exportLongNodeSequence(
                    outfile,
                    node,
                    graph,
                    ::core::ptr::null_mut::<ReadSet>(),
                    ::core::ptr::null_mut::<ShortLength>(),
                    -(1 as IDnum),
                );
            }
            destroyNode(node, graph);
        }
        index += 1;
    }
    if export != 0 {
        fclose(outfile);
    }
    concatenateGraph(graph);
}
unsafe fn exportAMOSLib(mut outfile: *mut FILE, mut graph: *mut Graph, mut cat: Category) {
    let mut distance: Coordinate = getInsertLength(graph, (cat as c_int * 2) as Category);
    let mut variance: c_double = getInsertLength_var(graph, (cat as c_int * 2) as Category);
    if distance == -(1) as Coordinate {
        return;
    }
    velvetFprintf!(outfile, c"{LIB\n".as_ptr(),);
    velvetFprintf!(outfile, c"iid:%d\n".as_ptr(), cat as c_int + 1,);
    velvetFprintf!(outfile, c"{DST\n".as_ptr(),);
    velvetFprintf!(outfile, c"mea:%lld\n".as_ptr(), distance as c_longlong,);
    velvetFprintf!(
        outfile,
        c"std:%lld\n".as_ptr(),
        sqrt(variance) as c_longlong,
    );
    velvetFprintf!(outfile, c"}\n".as_ptr());
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
unsafe fn exportAMOSMarker(
    mut outfile: *mut FILE,
    mut marker: PassageMarkerI,
    mut nodeLength: Coordinate,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut wordShift: c_int,
) {
    let mut sequenceStart: Coordinate = 0;
    let mut sequenceFinish: Coordinate = 0;
    if getStartOffset(marker) >= finish || getFinishOffset(marker) > nodeLength - start {
        return;
    }
    sequenceStart = getPassageMarkerStart(marker);
    if start > getStartOffset(marker) {
        if getPassageMarkerSequenceID(marker) > 0 as IDnum {
            sequenceStart = (sequenceStart as c_long + (start - getStartOffset(marker)) as c_long)
                as Coordinate;
        } else {
            sequenceStart = (sequenceStart as c_long - (start - getStartOffset(marker)) as c_long)
                as Coordinate;
        }
    }
    sequenceFinish = getPassageMarkerFinish(marker);
    if nodeLength - finish > getFinishOffset(marker) {
        if getPassageMarkerSequenceID(marker) > 0 as IDnum {
            sequenceFinish = (sequenceFinish as c_long
                - (nodeLength - finish - getFinishOffset(marker)) as c_long)
                as Coordinate;
        } else {
            sequenceFinish = (sequenceFinish as c_long
                + (nodeLength - finish - getFinishOffset(marker)) as c_long)
                as Coordinate;
        }
    }
    if getPassageMarkerSequenceID(marker) > 0 as IDnum {
        sequenceFinish = (sequenceFinish as c_long + wordShift as c_long) as Coordinate;
    } else {
        sequenceStart = (sequenceStart as c_long + wordShift as c_long) as Coordinate;
    }
    velvetFprintf!(outfile, c"{TLE\n".as_ptr(),);
    velvetFprintf!(
        outfile,
        c"src:%li\n".as_ptr(),
        getAbsolutePassMarkerSeqID(marker) as c_long,
    );
    if getStartOffset(marker) > start {
        velvetFprintf!(
            outfile,
            c"off:%lld\n".as_ptr(),
            (getStartOffset(marker) - start) as c_longlong,
        );
    } else {
        velvetFprintf!(outfile, c"off:0\n".as_ptr(),);
    }
    velvetFprintf!(
        outfile,
        c"clr:%lld,%lld\n".as_ptr(),
        sequenceStart as c_longlong,
        sequenceFinish as c_longlong,
    );
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
unsafe fn exportAMOSShortMarker(
    mut outfile: *mut FILE,
    mut marker: *mut ShortReadMarker,
    mut reads: *mut ReadSet,
    mut start: Coordinate,
    mut finish: Coordinate,
) {
    let mut offset: Coordinate =
        getShortReadMarkerPosition(marker) - getShortReadMarkerOffset(marker) as Coordinate;
    let mut sequence: *mut TightString = getTightStringInArray(
        (*reads).tSequences,
        getShortReadMarkerID(marker) - 1 as IDnum,
    );
    if getShortReadMarkerPosition(marker) == -(1) as Coordinate {
        return;
    }
    if offset >= finish || (offset + getLength(sequence) as Coordinate) < start {
        return;
    }
    velvetFprintf!(outfile, c"{TLE\n".as_ptr(),);
    velvetFprintf!(
        outfile,
        c"src:%li\n".as_ptr(),
        getShortReadMarkerID(marker) as c_long,
    );
    velvetFprintf!(
        outfile,
        c"off:%lld\n".as_ptr(),
        (offset - start) as c_longlong,
    );
    velvetFprintf!(
        outfile,
        c"clr:0,%lld\n".as_ptr(),
        getLength(sequence) as c_longlong,
    );
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
unsafe fn exportAMOSReverseShortMarker(
    mut outfile: *mut FILE,
    mut marker: *mut ShortReadMarker,
    mut nodeLength: Coordinate,
    mut wordShift: c_int,
    mut reads: *mut ReadSet,
    mut start: Coordinate,
    mut finish: Coordinate,
) {
    let mut sequence: *mut TightString = getTightStringInArray(
        (*reads).tSequences,
        getShortReadMarkerID(marker) - 1 as IDnum,
    );
    let mut offset: Coordinate = nodeLength - getShortReadMarkerPosition(marker)
        + getShortReadMarkerOffset(marker) as Coordinate
        - getLength(sequence) as Coordinate
        + wordShift as Coordinate;
    if getShortReadMarkerPosition(marker) == -(1) as Coordinate {
        return;
    }
    if offset >= finish || (offset + getLength(sequence) as Coordinate) < start {
        return;
    }
    velvetFprintf!(outfile, c"{TLE\n".as_ptr(),);
    velvetFprintf!(
        outfile,
        c"src:%li\n".as_ptr(),
        getShortReadMarkerID(marker) as c_long,
    );
    velvetFprintf!(
        outfile,
        c"off:%lld\n".as_ptr(),
        (offset - start) as c_longlong,
    );
    velvetFprintf!(
        outfile,
        c"clr:%lld,0\n".as_ptr(),
        getLength(sequence) as c_longlong,
    );
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
unsafe fn exportAMOSContig(
    mut outfile: *mut FILE,
    mut reads: *mut ReadSet,
    mut node: *mut Node,
    mut graph: *mut Graph,
    mut contigStart: Coordinate,
    mut contigFinish: Coordinate,
    mut iid: IDnum,
    mut internalIndex: IDnum,
) {
    let mut start: Coordinate = 0;
    let mut str: [c_char; 100] = [0; 100];
    let mut marker: PassageMarkerI = 0;
    let mut shortMarkerArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut index: Coordinate = 0;
    let mut maxIndex: Coordinate = 0;
    let mut wordShift: c_int = getWordLength(graph) - 1;
    let mut string: *mut c_char =
        expandNodeFragment(node, contigStart, contigFinish, getWordLength(graph));
    let mut length: Coordinate = fragmentLength(contigStart, contigFinish, wordShift);
    velvetFprintf!(outfile, c"{CTG\n".as_ptr(),);
    velvetFprintf!(outfile, c"iid:%li\n".as_ptr(), iid as c_long,);
    velvetFprintf!(
        outfile,
        c"eid:%li-%li\n".as_ptr(),
        getNodeID(node) as c_long,
        internalIndex as c_long,
    );
    velvetFprintf!(outfile, c"seq:\n".as_ptr(),);
    start = 0 as Coordinate;
    while start <= length {
        strncpy(
            &raw mut str as *mut c_char,
            string.offset(start as isize) as *mut c_char,
            60 as size_t,
        );
        str[60 as usize] = '\0' as i32 as c_char;
        velvetFprintf!(outfile, c"%s\n".as_ptr(), &raw mut str as *mut c_char,);
        start = (start as c_long + 60 as c_long) as Coordinate;
    }
    velvetFprintf!(outfile, c".\n".as_ptr());
    velvetFprintf!(outfile, c"qlt:\n".as_ptr(),);
    start = 0 as Coordinate;
    while start <= length {
        strncpy(
            &raw mut str as *mut c_char,
            string.offset(start as isize) as *mut c_char,
            60 as size_t,
        );
        str[60 as usize] = '\0' as i32 as c_char;
        velvetFprintf!(outfile, c"%s\n".as_ptr(), &raw mut str as *mut c_char,);
        start = (start as c_long + 60 as c_long) as Coordinate;
    }
    velvetFprintf!(outfile, c".\n".as_ptr());
    free(string as *mut c_void);
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        exportAMOSMarker(
            outfile,
            marker,
            getNodeLength(node),
            contigStart,
            contigFinish,
            wordShift,
        );
        marker = getNextInNode(marker);
    }
    if readStartsAreActivated(graph) != 0 {
        shortMarkerArray = getNodeReads(node, graph);
        maxIndex = getNodeReadCount(node, graph) as Coordinate;
        index = 0 as Coordinate;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(shortMarkerArray, index as IDnum);
            exportAMOSShortMarker(outfile, shortMarker, reads, contigStart, contigFinish);
            index += 1;
        }
        shortMarkerArray = getNodeReads(getTwinNode(node), graph);
        maxIndex = getNodeReadCount(getTwinNode(node), graph) as Coordinate;
        index = 0 as Coordinate;
        while index < maxIndex {
            shortMarker = getShortReadMarkerAtIndex(shortMarkerArray, index as IDnum);
            exportAMOSReverseShortMarker(
                outfile,
                shortMarker,
                getNodeLength(node),
                wordShift,
                reads,
                contigStart,
                contigFinish,
            );
            index += 1;
        }
    }
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
/// The length of the string that expandNodeFragment returns.
unsafe fn fragmentLength(
    mut start: Coordinate,
    mut finish: Coordinate,
    mut wordShift: c_int,
) -> Coordinate {
    if finish - start < wordShift as Coordinate {
        return finish - start;
    }
    return finish - start + wordShift as Coordinate;
}

/// Local to the next function in upstream.
static mut amosIid: IDnum = 1 as IDnum;

unsafe fn exportAMOSNode(
    mut outfile: *mut FILE,
    mut reads: *mut ReadSet,
    mut node: *mut Node,
    mut graph: *mut Graph,
) {
    let mut start: Coordinate = 0 as Coordinate;
    let mut finish: Coordinate = 0;
    let mut gap: *mut GapMarker = ::core::ptr::null_mut::<GapMarker>();
    let mut smallIndex: IDnum = 0 as IDnum;
    let mut contigIndex: IDnum = amosIid;
    let mut wordShift: c_int = getWordLength(graph) - 1;
    gap = getGap(node, graph);
    while !gap.is_null() {
        finish = getGapStart(gap);
        let fresh9 = amosIid;
        amosIid = amosIid + 1;
        let fresh10 = smallIndex;
        smallIndex = smallIndex + 1;
        exportAMOSContig(outfile, reads, node, graph, start, finish, fresh9, fresh10);
        start = getGapFinish(gap);
        gap = getNextGap(gap);
    }
    finish = getNodeLength(node);
    let fresh11 = amosIid;
    amosIid = amosIid + 1;
    exportAMOSContig(
        outfile, reads, node, graph, start, finish, fresh11, smallIndex,
    );
    if getGap(node, graph).is_null() {
        return;
    }
    start = 0 as Coordinate;
    velvetFprintf!(outfile, c"{SCF\n".as_ptr(),);
    velvetFprintf!(outfile, c"eid:%li\n".as_ptr(), getNodeID(node) as c_long,);
    gap = getGap(node, graph);
    while !gap.is_null() {
        finish = getGapStart(gap);
        velvetFprintf!(outfile, c"{TLE\n".as_ptr(),);
        velvetFprintf!(outfile, c"off:%lld\n".as_ptr(), start as c_longlong,);
        velvetFprintf!(
            outfile,
            c"clr:0,%lld\n".as_ptr(),
            fragmentLength(start, finish, wordShift) as c_longlong,
        );
        let fresh12 = contigIndex;
        contigIndex = contigIndex + 1;
        velvetFprintf!(outfile, c"src:%li\n".as_ptr(), fresh12 as c_long,);
        velvetFprintf!(outfile, c"}\n".as_ptr());
        start = getGapFinish(gap);
        gap = getNextGap(gap);
    }
    finish = getNodeLength(node);
    velvetFprintf!(outfile, c"{TLE\n".as_ptr(),);
    velvetFprintf!(outfile, c"off:%lld\n".as_ptr(), start as c_longlong,);
    velvetFprintf!(
        outfile,
        c"clr:0,%lld\n".as_ptr(),
        fragmentLength(start, finish, wordShift) as c_longlong,
    );
    let fresh13 = contigIndex;
    contigIndex = contigIndex + 1;
    velvetFprintf!(outfile, c"src:%li\n".as_ptr(), fresh13 as c_long,);
    velvetFprintf!(outfile, c"}\n".as_ptr());
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
unsafe fn exportAMOSRead(
    mut outfile: *mut FILE,
    mut tString: *mut TightString,
    mut index: IDnum,
    mut frg_index: IDnum,
) {
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut str: [c_char; 100] = [0; 100];
    velvetFprintf!(outfile, c"{RED\n".as_ptr(),);
    velvetFprintf!(outfile, c"iid:%li\n".as_ptr(), index as c_long,);
    velvetFprintf!(outfile, c"eid:%li\n".as_ptr(), index as c_long,);
    if frg_index > 0 as IDnum {
        velvetFprintf!(outfile, c"frg:%li\n".as_ptr(), frg_index as c_long,);
    }
    velvetFprintf!(outfile, c"seq:\n".as_ptr(),);
    start = 0 as Coordinate;
    while start <= getLength(tString) as Coordinate {
        finish = start + 60 as Coordinate;
        readTightStringFragment(tString, start, finish, &raw mut str as *mut c_char);
        velvetFprintf!(outfile, c"%s\n".as_ptr(), &raw mut str as *mut c_char,);
        start = finish;
    }
    velvetFprintf!(outfile, c".\n".as_ptr());
    velvetFprintf!(outfile, c"qlt:\n".as_ptr(),);
    start = 0 as Coordinate;
    while start <= getLength(tString) as Coordinate {
        finish = start + 60 as Coordinate;
        readTightStringFragment(tString, start, finish, &raw mut str as *mut c_char);
        velvetFprintf!(outfile, c"%s\n".as_ptr(), &raw mut str as *mut c_char,);
        start = finish;
    }
    velvetFprintf!(outfile, c".\n".as_ptr());
    velvetFprintf!(outfile, c"}\n".as_ptr());
}
pub unsafe fn exportAMOSContigs(
    mut filename: *mut c_char,
    mut graph: *mut Graph,
    mut cutoff_length: Coordinate,
    mut reads: *mut ReadSet,
) {
    let mut index: IDnum = 0;
    let mut cat: Category = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    velvetLog!(c"Writing into AMOS file %s...\n".as_ptr(), filename,);
    outfile = fopen(filename, c"w".as_ptr());
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to AMOS file %s".as_ptr(),
            filename,
        );
    }
    cat = 0 as Category;
    while cat as c_int <= CATEGORIES {
        exportAMOSLib(outfile, graph, cat);
        cat += 1;
    }
    index = 1 as IDnum;
    while index <= (*reads).readCount {
        // The last read of an odd number of paired reads has no mate
        if index < (*reads).readCount
            && *(*reads).categories.offset((index - 1 as IDnum) as isize) as c_int % 2 != 0
            && getInsertLength(
                graph,
                *(*reads).categories.offset((index - 1 as IDnum) as isize),
            ) >= 0 as Coordinate
        {
            velvetFprintf!(outfile, c"{FRG\n".as_ptr(),);
            velvetFprintf!(
                outfile,
                c"lib:%d\n".as_ptr(),
                *(*reads).categories.offset((index - 1 as IDnum) as isize) as c_int / 2 + 1,
            );
            velvetFprintf!(
                outfile,
                c"rds:%li,%li\n".as_ptr(),
                index as c_long,
                index as c_long + 1 as c_long,
            );
            velvetFprintf!(outfile, c"eid:%li\n".as_ptr(), index as c_long,);
            velvetFprintf!(outfile, c"iid:%li\n".as_ptr(), index as c_long,);
            velvetFprintf!(outfile, c"typ:I\n".as_ptr(),);
            velvetFprintf!(outfile, c"}\n".as_ptr());
            index += 1;
        }
        index += 1;
    }
    index = 1 as IDnum;
    while index <= (*reads).readCount {
        // The last read of an odd number of paired reads has no mate
        if index < (*reads).readCount
            && *(*reads).categories.offset((index - 1 as IDnum) as isize) as c_int % 2 != 0
            && getInsertLength(
                graph,
                *(*reads).categories.offset((index - 1 as IDnum) as isize),
            ) >= 0 as Coordinate
        {
            exportAMOSRead(
                outfile,
                getTightStringInArray((*reads).tSequences, index - 1 as IDnum),
                index,
                index,
            );
            index += 1;
            exportAMOSRead(
                outfile,
                getTightStringInArray((*reads).tSequences, index - 1 as IDnum),
                index,
                index - 1 as IDnum,
            );
        } else {
            exportAMOSRead(
                outfile,
                getTightStringInArray((*reads).tSequences, index - 1 as IDnum),
                index,
                -(1 as IDnum),
            );
        }
        index += 1;
    }
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            if getNodeLength(node) >= cutoff_length {
                exportAMOSNode(outfile, reads, node, graph);
            }
        }
        index += 1;
    }
    fclose(outfile);
}
pub unsafe fn totalAssemblyLength(mut graph: *mut Graph) -> Coordinate {
    let mut index: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut total: Coordinate = 0 as Coordinate;
    index = 1 as IDnum;
    while index <= nodeCount(graph) {
        node = getNodeInGraph(graph, index);
        if !node.is_null() {
            total = (total as c_long + getNodeLength(node) as c_long) as Coordinate;
        }
        index += 1;
    }
    return total;
}
pub unsafe fn usedReads(mut graph: *mut Graph, mut minContigLength: Coordinate) -> IDnum {
    let mut res: IDnum = 0 as IDnum;
    let mut used: *mut boolean = callocOrExit3(
        (sequenceCount(graph) + 1 as IDnum) as size_t,
        size_of::<boolean>() as size_t,
        c"boolean".as_ptr(),
    ) as *mut boolean;
    let mut nodeID: IDnum = 0;
    let mut readID: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut shortReadArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadCount: IDnum = 0;
    let mut shortReadIndex: IDnum = 0;
    nodeID = 1 as IDnum;
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        if !(node.is_null() || getNodeLength(node) < minContigLength) {
            marker = getMarker(node);
            while marker != NULL_IDX as PassageMarkerI {
                readID = getPassageMarkerSequenceID(marker);
                if readID < 0 as IDnum {
                    readID = -readID;
                }
                *used.offset(readID as isize) = true_0 as boolean;
                marker = getNextInNode(marker);
            }
            if !(readStartsAreActivated(graph) == 0) {
                shortReadArray = getNodeReads(node, graph);
                shortReadCount = getNodeReadCount(node, graph);
                shortReadIndex = 0 as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
                shortReadArray = getNodeReads(getTwinNode(node), graph);
                shortReadCount = getNodeReadCount(getTwinNode(node), graph);
                shortReadIndex = 0 as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
            }
        }
        nodeID += 1;
    }
    readID = 1 as IDnum;
    while readID <= sequenceCount(graph) {
        if *used.offset(readID as isize) != 0 {
            res += 1;
        }
        readID += 1;
    }
    free(used as *mut c_void);
    return res;
}
pub unsafe fn logFinalStats(
    mut graph: *mut Graph,
    mut minContigKmerLength: Coordinate,
    mut directory: *mut c_char,
) {
    let mut logFilename: *mut c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut statsLine: *mut c_char = mallocOrExit3(
        5000 as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut logFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    strcpy(logFilename, directory);
    strcat(logFilename, c"/Log".as_ptr());
    logFile = fopen(logFilename, c"a".as_ptr());
    if logFile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            logFilename,
        );
    }
    sprintf!(
        statsLine,
        c"Final graph has %ld nodes and n50 of %lld, max %lld, total %lld, using %ld/%ld reads\n"
            .as_ptr(),
        nodeCount(graph) as c_long,
        n50(graph) as c_longlong,
        maxLength(graph) as c_longlong,
        totalAssemblyLength(graph) as c_longlong,
        usedReads(graph, minContigKmerLength) as c_long,
        sequenceCount(graph) as c_long,
    );
    velvetFprintf!(logFile, c"%s".as_ptr(), statsLine,);
    printf!(c"%s".as_ptr(), statsLine,);
    fclose(logFile);
    free(logFilename as *mut c_void);
    free(statsLine as *mut c_void);
}
/// For each read ID, whether a contig of at least this length holds the read.
pub(crate) unsafe fn findUsedReads(
    mut graph: *mut Graph,
    mut minContigKmerLength: Coordinate,
) -> *mut boolean {
    let mut used: *mut boolean = callocOrExit3(
        (sequenceCount(graph) + 1 as IDnum) as size_t,
        size_of::<boolean>() as size_t,
        c"boolean".as_ptr(),
    ) as *mut boolean;
    let mut nodeID: IDnum = 0;
    let mut readID: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut marker: PassageMarkerI = 0;
    let mut shortReadArray: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadMarker: *mut ShortReadMarker = ::core::ptr::null_mut::<ShortReadMarker>();
    let mut shortReadCount: IDnum = 0;
    let mut shortReadIndex: IDnum = 0;
    nodeID = 1 as IDnum;
    while nodeID <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeID);
        if !(node.is_null() || getNodeLength(node) < minContigKmerLength) {
            marker = getMarker(node);
            while marker != NULL_IDX as PassageMarkerI {
                readID = getPassageMarkerSequenceID(marker);
                if readID < 0 as IDnum {
                    readID = -readID;
                }
                *used.offset(readID as isize) = true_0 as boolean;
                marker = getNextInNode(marker);
            }
            if !(readStartsAreActivated(graph) == 0) {
                shortReadArray = getNodeReads(node, graph);
                shortReadCount = getNodeReadCount(node, graph);
                shortReadIndex = 0 as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
                shortReadArray = getNodeReads(getTwinNode(node), graph);
                shortReadCount = getNodeReadCount(getTwinNode(node), graph);
                shortReadIndex = 0 as IDnum;
                while shortReadIndex < shortReadCount {
                    shortReadMarker = getShortReadMarkerAtIndex(shortReadArray, shortReadIndex);
                    readID = getShortReadMarkerID(shortReadMarker);
                    *used.offset(readID as isize) = true_0 as boolean;
                    shortReadIndex += 1;
                }
            }
        }
        nodeID += 1;
    }
    used
}
pub unsafe fn exportUnusedReads(
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut minContigKmerLength: Coordinate,
    mut directory: *mut c_char,
) {
    let mut outFilename: *mut c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut used: *mut boolean = findUsedReads(graph, minContigKmerLength);
    let mut readID: IDnum = 0;
    strcpy(outFilename, directory);
    strcat(outFilename, c"/UnusedReads.fa".as_ptr());
    outfile = fopen(outFilename, c"w".as_ptr());
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            outFilename,
        );
    }
    velvetLog!(c"Printing unused reads into %s\n".as_ptr(), outFilename,);
    readID = 1 as IDnum;
    while readID <= sequenceCount(graph) {
        if *used.offset(readID as isize) == 0 {
            exportTightString(
                outfile,
                getTightStringInArray((*reads).tSequences, readID - 1 as IDnum),
                readID,
            );
        }
        readID += 1;
    }
    free(outFilename as *mut c_void);
    free(used as *mut c_void);
    fclose(outfile);
}
unsafe fn getReferenceCount(mut reads: *mut ReadSet) -> IDnum {
    let mut index: IDnum = 0;
    index = 0 as IDnum;
    while index < (*reads).readCount {
        if *(*reads).categories.offset(index as isize) as c_int != REFERENCE {
            break;
        }
        index += 1;
    }
    return index;
}
unsafe fn collectReferenceCoords(
    mut seqReadInfo: *mut SequencesReader,
    mut referenceCount: IDnum,
) -> *mut ReferenceCoord {
    let mut refCoords: *mut ReferenceCoord = callocOrExit3(
        referenceCount as size_t,
        size_of::<ReferenceCoord>() as size_t,
        c"ReferenceCoord".as_ptr(),
    ) as *mut ReferenceCoord;
    let mut refIndex: IDnum = 0 as IDnum;
    let mut filename: *mut c_char = mallocOrExit3(
        strlen((*seqReadInfo).m_seqFilename).wrapping_add(10 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    strcpy(filename, (*seqReadInfo).m_seqFilename);
    if (*seqReadInfo).m_bIsBinary != 0 {
        // The binary file has no headers; they are kept in one next to it
        strcat(filename, c".names".as_ptr());
    }
    let mut file: *mut FILE = fopen(filename, c"r".as_ptr());
    free(filename as *mut c_void);
    if (*seqReadInfo).m_bIsBinary != 0 && file.is_null() {
        velvetLog!(c"Creating placeholder reference headers\n".as_ptr(),);
        loop {
            (*refCoords.offset(refIndex as isize)).name = callocOrExit3(
                (size_of::<[c_char; 29]>() as size_t).wrapping_add(20 as size_t),
                size_of::<c_char>() as size_t,
                c"char".as_ptr(),
            ) as *mut c_char;
            sprintf!(
                (*refCoords.offset(refIndex as isize)).name,
                c"PLACEHLDR.%ld PLACEHOLDER000".as_ptr(),
                refIndex as int64_t + 1 as int64_t,
            );
            (*refCoords.offset(refIndex as isize)).start = 1 as IDnum;
            (*refCoords.offset(refIndex as isize)).finish = -(1) as IDnum;
            (*refCoords.offset(refIndex as isize)).positive_strand = true_0 as boolean;
            refIndex += 1;
            if !(refIndex < referenceCount) {
                break;
            }
        }
    } else {
        let mut line: [c_char; 5000] = [0; 5000];
        let mut name: [c_char; 5000] = [0; 5000];
        let mut start: Coordinate = 0;
        let mut finish: Coordinate = 0;
        let mut longlongvar: c_longlong = 0;
        let mut longlongvar2: c_longlong = 0;
        let mut colon: *mut c_char = ::core::ptr::null_mut::<c_char>();
        let mut i: c_int = 0;
        while !fgets(&raw mut line as *mut c_char, MAXLINE, file).is_null() {
            if !(line[0 as usize] as c_int == '>' as i32) {
                continue;
            }
            // The name may itself hold colons and dashes
            colon = strchr(&raw mut line as *mut c_char, ':' as i32);
            while !colon.is_null()
                && sscanf!(
                    colon,
                    c":%lli -%lli".as_ptr(),
                    &raw mut longlongvar,
                    &raw mut longlongvar2,
                ) != 2
            {
                colon = strchr(colon.offset(1), ':' as i32);
            }
            if !colon.is_null() {
                *colon = '\0' as i32 as c_char;
                i = 0;
                while line[i as usize + 1] != 0 && !isspace(line[i as usize + 1] as c_int) {
                    name[i as usize] = line[i as usize + 1];
                    i += 1;
                }
                name[i as usize] = '\0' as i32 as c_char;
                start = longlongvar as Coordinate;
                finish = longlongvar2 as Coordinate;
                (*refCoords.offset(refIndex as isize)).name = callocOrExit3(
                    strlen(&raw mut name as *mut c_char).wrapping_add(1 as size_t),
                    size_of::<c_char>() as size_t,
                    c"char".as_ptr(),
                ) as *mut c_char;
                if start <= finish {
                    strcpy(
                        (*refCoords.offset(refIndex as isize)).name,
                        &raw mut name as *mut c_char,
                    );
                    (*refCoords.offset(refIndex as isize)).start = start as IDnum;
                    (*refCoords.offset(refIndex as isize)).finish = finish as IDnum;
                    (*refCoords.offset(refIndex as isize)).positive_strand = true_0 as boolean;
                } else {
                    strcpy(
                        (*refCoords.offset(refIndex as isize)).name,
                        &raw mut name as *mut c_char,
                    );
                    (*refCoords.offset(refIndex as isize)).start = finish as IDnum;
                    (*refCoords.offset(refIndex as isize)).finish = start as IDnum;
                    (*refCoords.offset(refIndex as isize)).positive_strand = false_0 as boolean;
                }
            } else {
                // velveth adds the number and category after a tab
                i = 0;
                while line[i as usize] != 0
                    && line[i as usize] as c_int != '\t' as i32
                    && line[i as usize] as c_int != '\n' as i32
                    && line[i as usize] as c_int != '\r' as i32
                {
                    i += 1;
                }
                line[i as usize] = '\0' as i32 as c_char;
                strcpy(
                    &raw mut name as *mut c_char,
                    (&raw mut line as *mut c_char).offset(1 as isize),
                );
                (*refCoords.offset(refIndex as isize)).name = callocOrExit3(
                    strlen(&raw mut name as *mut c_char).wrapping_add(1 as size_t),
                    size_of::<c_char>() as size_t,
                    c"char".as_ptr(),
                ) as *mut c_char;
                strcpy(
                    (*refCoords.offset(refIndex as isize)).name,
                    &raw mut name as *mut c_char,
                );
                (*refCoords.offset(refIndex as isize)).start = 1 as IDnum;
                (*refCoords.offset(refIndex as isize)).finish = -(1) as IDnum;
                (*refCoords.offset(refIndex as isize)).positive_strand = true_0 as boolean;
            }
            refIndex += 1;
            if refIndex == referenceCount {
                break;
            }
        }
        fclose(file);
    }
    return refCoords;
}
unsafe extern "C" fn compareReferenceMappings(mut A: *const c_void, mut B: *const c_void) -> c_int {
    let mut refMapA: *mut ReferenceMapping = A as *mut ReferenceMapping;
    let mut refMapB: *mut ReferenceMapping = B as *mut ReferenceMapping;
    if (*refMapA).start < (*refMapB).start {
        return -(1);
    } else if (*refMapA).start == (*refMapB).start {
        return 0;
    } else {
        return 1;
    };
}
unsafe fn initializeReferenceMapping(
    mut refMap: *mut ReferenceMapping,
    mut marker: PassageMarkerI,
    mut node: *mut Node,
) {
    (*refMap).start = getStartOffset(marker) as IDnum;
    (*refMap).finish = (getNodeLength(node) - getFinishOffset(marker)) as IDnum;
    (*refMap).refID = getPassageMarkerSequenceID(marker);
    (*refMap).refStart = getPassageMarkerStart(marker) as IDnum;
    (*refMap).refFinish = getPassageMarkerFinish(marker) as IDnum;
}
unsafe fn velvetFprintfReferenceMapping(
    mut file: *mut FILE,
    mut mapping: *mut ReferenceMapping,
    mut refCoords: *mut ReferenceCoord,
    mut wordLength: c_int,
) {
    let mut refCoord: *mut ReferenceCoord = ::core::ptr::null_mut::<ReferenceCoord>();
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    if (*mapping).refID > 0 as IDnum {
        refCoord =
            refCoords.offset(((*mapping).refID - 1 as IDnum) as isize) as *mut ReferenceCoord;
    } else {
        refCoord =
            refCoords.offset((-(*mapping).refID - 1 as IDnum) as isize) as *mut ReferenceCoord;
    }
    // The marker counts k-mers: it holds those from start up to, not including, finish,
    // or on the other strand those before start down to finish itself. The first and
    // last base are those of the contig, counted along the reference sequence.
    if (*mapping).refID > 0 as IDnum {
        start = (*mapping).refStart as Coordinate;
        finish = (*mapping).refFinish as Coordinate + wordLength as Coordinate - 2 as Coordinate;
    } else {
        start = (*mapping).refStart as Coordinate + wordLength as Coordinate - 2 as Coordinate;
        finish = (*mapping).refFinish as Coordinate;
    }
    if (*refCoord).positive_strand != 0 {
        start = (*refCoord).start as Coordinate + start;
        finish = (*refCoord).start as Coordinate + finish;
    } else {
        start = (*refCoord).finish as Coordinate - start;
        finish = (*refCoord).finish as Coordinate - finish;
    }
    velvetFprintf!(
        file,
        c"%lli\t%lli\t%s\t%lli\t%lli\n".as_ptr(),
        (*mapping).start as c_longlong + 1 as c_longlong,
        (*mapping).finish as c_longlong + wordLength as c_longlong - 1 as c_longlong,
        (*refCoord).name,
        start as c_longlong,
        finish as c_longlong,
    );
}
unsafe fn exportLongNodeMapping(
    mut outfile: *mut FILE,
    mut node: *mut Node,
    mut refCoords: *mut ReferenceCoord,
    mut refCoordCount: IDnum,
    mut wordLength: c_int,
) {
    let mut marker: PassageMarkerI = 0;
    let mut referenceMappings: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut index: IDnum = 0;
    let mut referenceCount: IDnum = 0 as IDnum;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        // Only the references at the start of the file have coordinates
        if getAbsolutePassMarkerSeqID(marker) <= refCoordCount {
            referenceCount += 1;
        }
        marker = getNextInNode(marker);
    }
    velvetFprintf!(
        outfile,
        c">contig_%li\n".as_ptr(),
        getNodeID(node) as c_long,
    );
    referenceMappings = callocOrExit3(
        referenceCount as size_t,
        size_of::<ReferenceMapping>() as size_t,
        c"ReferenceMapping".as_ptr(),
    ) as *mut ReferenceMapping;
    referenceCount = 0 as IDnum;
    marker = getMarker(node);
    while marker != NULL_IDX as PassageMarkerI {
        // Only the references at the start of the file have coordinates
        if getAbsolutePassMarkerSeqID(marker) <= refCoordCount {
            let fresh14 = referenceCount;
            referenceCount = referenceCount + 1;
            initializeReferenceMapping(
                referenceMappings.offset(fresh14 as isize) as *mut ReferenceMapping,
                marker,
                node,
            );
        }
        marker = getNextInNode(marker);
    }
    qsort(
        referenceMappings as *mut ReferenceMapping,
        referenceCount as size_t,
        compareReferenceMappings,
    );
    index = 0 as IDnum;
    while index < referenceCount {
        velvetFprintfReferenceMapping(
            outfile,
            referenceMappings.offset(index as isize) as *mut ReferenceMapping,
            refCoords,
            wordLength,
        );
        index += 1;
    }
    free(referenceMappings as *mut c_void);
}
pub unsafe fn exportLongNodeMappings(
    mut filename: *mut c_char,
    mut graph: *mut Graph,
    mut reads: *mut ReadSet,
    mut minLength: Coordinate,
    mut seqReadInfo: *mut SequencesReader,
) {
    let mut outfile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut nodeIndex: IDnum = 0;
    let mut refIndex: IDnum = 0;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut refCoords: *mut ReferenceCoord = ::core::ptr::null_mut::<ReferenceCoord>();
    let mut referenceCount: IDnum = getReferenceCount(reads);
    if referenceCount == 0 as IDnum {
        return;
    }
    refCoords = collectReferenceCoords(seqReadInfo, referenceCount);
    outfile = fopen(filename, c"w".as_ptr());
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not write to %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing contigs into %s...\n".as_ptr(), filename,);
    }
    nodeIndex = 1 as IDnum;
    while nodeIndex <= nodeCount(graph) {
        node = getNodeInGraph(graph, nodeIndex);
        if !(node.is_null() || getNodeLength(node) < minLength) {
            exportLongNodeMapping(
                outfile,
                node,
                refCoords,
                referenceCount,
                getWordLength(graph),
            );
        }
        nodeIndex += 1;
    }
    refIndex = 0 as IDnum;
    while refIndex < referenceCount {
        free((*refCoords.offset(refIndex as isize)).name as *mut c_void);
        refIndex += 1;
    }
    free(refCoords as *mut c_void);
    fclose(outfile);
}
unsafe fn removeLowArcsFromNode(mut node: *mut Node, mut graph: *mut Graph, mut cutoff: c_double) {
    let mut arc: *mut Arc = ::core::ptr::null_mut::<Arc>();
    let mut next: *mut Arc = ::core::ptr::null_mut::<Arc>();
    if node.is_null() {
        return;
    }
    arc = getArc(node);
    while !arc.is_null() {
        next = getNextArc(arc);
        if getMultiplicity(arc) as c_double <= cutoff {
            destroyArc(arc, graph);
        }
        arc = next;
    }
}
pub unsafe fn removeLowArcs(mut graph: *mut Graph, mut cutoff: c_double) {
    velvetLog!(c"Removing single arcs\n".as_ptr());
    let mut index: IDnum = 0;
    index = -nodeCount(graph);
    while index <= nodeCount(graph) {
        removeLowArcsFromNode(getNodeInGraph(graph, index), graph, cutoff);
        index += 1;
    }
    concatenateGraph(graph);
}
pub use crate::src::globals::CATEGORIES;

pub use crate::src::fib::fibheap;
pub use crate::src::fib::fibheap_el;
pub use crate::src::graph::arc_st;
pub use crate::src::graph::gapMarker_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graph::shortReadMarker_st;
pub use crate::src::recycleBin::recycleBin_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    maskMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
    amosIid = 1 as IDnum;
}
