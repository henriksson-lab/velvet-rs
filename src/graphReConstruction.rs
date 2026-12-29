// Rust translation of Velvet src/graphReConstruction.c. See LICENSE.txt and CREDITS.txt.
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
#[cfg(not(feature = "single-coverage"))]
#[allow(unused_imports)]
use crate::src::graph::incrementOriginalVirtualCoverage;
#[allow(unused_imports)]
use crate::src::graph::{
    activateReadStarts, addReadStart, blurLastShortReadMarker, checkReadCount, createArc,
    createNodeReadStartArrays, doubleStrandedGraph, getNodeID, getNodeInGraph, getNodeLength,
    getNodeStatus, getWordLength, incrementReadStartCount, incrementVirtualCoverage, nodeCount,
    orderNodeReadStartArrays, readConnectedGraphFile, readPreGraphFile, readStartsAreActivated,
    resetNodeStatus, setSingleNodeStatus,
};
#[allow(unused_imports)]
use crate::src::kmer::{clearKmer, compareKmers, pushNucleotide, reversePushNucleotide};
#[allow(unused_imports)]
use crate::src::kmerOccurenceTable::{
    allocateKmerOccurences, destroyKmerOccurenceTable, findKmerInKmerOccurenceTable,
    getKmerOccurenceNodeID, getKmerOccurencePosition, newKmerOccurenceTable, recordKmerOccurence,
    sortKmerOccurenceTable,
};
#[allow(unused_imports)]
use crate::src::passageMarker::{
    connectPassageMarkers, newPassageMarker, setFinishOffset, setPassageMarkerFinish,
    transposePassageMarker,
};
#[allow(unused_imports)]
use crate::src::readSet::isSecondInPair;
#[allow(unused_imports)]
use crate::src::recycleBin::{
    allocatePointer, deallocatePointer, destroyRecycleBin, newRecycleBin,
};
#[cfg(feature = "openmp")]
#[allow(unused_imports)]
use crate::src::recycleBin::{destroyRecycleBinArray, getRecycleBinInArray, newRecycleBinArray};
#[allow(unused_imports)]
use crate::src::roadMap::{
    destroyRoadMapArray, getAnnotSequenceID, getAnnotationCount, getAnnotationInArray,
    getAnnotationLength, getNextAnnotation, getPosition, getRoadMapInArray, getStart,
    importRoadMapArray,
};
#[allow(unused_imports)]
use crate::src::tightString::{getLength, getNucleotide, getTightStringInArray};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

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

pub type KmerOccurence = kmerOccurence_st;

pub type KmerOccurenceTable = kmerOccurenceTable_st;

pub type Annotation = annotation_st;

pub type RoadMap = roadmap_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct roadMapArray_st {
    pub array: *mut RoadMap,
    pub annotations: *mut Annotation,
    pub length: IDnum,
    pub WORDLENGTH: c_int,
    pub double_strand: boolean,
    pub referenceCount: IDnum,
}

pub type RoadMapArray = roadMapArray_st;

pub type Arc = arc_st;

pub type Node = node_st;

pub type Graph = graph_st;

pub type PassageMarkerI = ArrayIdx;

pub type RecycleBin = recycleBin_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct smallNodeList_st {
    pub node: *mut Node,
    pub next: *mut SmallNodeList,
}

pub type SmallNodeList = smallNodeList_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct referenceMapping_st {
    pub referenceStart: IDnum,
    pub nodeStart: IDnum,
    pub length: IDnum,
    pub referenceID: IDnum,
    pub nodeID: IDnum,
}

pub type ReferenceMapping = referenceMapping_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct nodeMask_st {
    pub nodeID: IDnum,
    pub start: IDnum,
    pub finish: IDnum,
}

pub type NodeMask = nodeMask_st;

pub const EOF: c_int = -(1);

pub const SHRT_MAX: c_int = __SHRT_MAX__;

pub const USHRT_MAX: c_int = __SHRT_MAX__ * 2 + 1;

pub const MAXLINE: c_int = 5000;

pub const REFERENCE: c_int = 2 * CATEGORIES + 2;

pub const NULL_IDX: c_int = 0;

pub const ADENINE: c_int = 0;

pub const CYTOSINE: c_int = 1;

pub const GUANINE: c_int = 2;

pub const THYMINE: c_int = 3;

#[cfg(feature = "openmp")]
static mut nodeLocks: *mut omp_lock_t = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;

#[cfg(feature = "openmp")]
unsafe fn createNodeLocks(mut graph: *mut Graph) {
    let mut nbNodes: IDnum = 0;
    let mut nodeIndex: IDnum = 0;
    nbNodes = nodeCount(graph) + 1 as IDnum;
    if !nodeLocks.is_null() {
        free(nodeLocks as *mut c_void);
    }
    nodeLocks = mallocOrExit3(
        nbNodes as size_t,
        size_of::<omp_lock_t>() as size_t,
        c"omp_lock_t".as_ptr(),
    ) as *mut omp_lock_t;
    crate::omp::for_each(
        0 as IDnum,
        (i64::from(nbNodes) - i64::from(0 as IDnum)).max(0),
        1,
        0 as u32,
        |nodeIndex| {
            omp_init_lock(nodeLocks.offset(nodeIndex as isize));
        },
    );
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn lockNode(mut node: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    omp_set_lock(nodeLocks.offset(nodeID as isize));
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn lockTwoNodes(mut node: *mut Node, mut node2: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut node2ID: IDnum = getNodeID(node2);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    if node2ID < 0 as IDnum {
        node2ID = -node2ID;
    }
    if nodeID == node2ID {
        return;
    }
    if nodeID < node2ID {
        omp_set_lock(nodeLocks.offset(node2ID as isize));
    } else if omp_test_lock(nodeLocks.offset(node2ID as isize)) == 0 {
        omp_unset_lock(nodeLocks.offset(nodeID as isize));
        omp_set_lock(nodeLocks.offset(node2ID as isize));
        omp_set_lock(nodeLocks.offset(nodeID as isize));
    }
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn unLockTwoNodes(mut node: *mut Node, mut node2: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    let mut node2ID: IDnum = getNodeID(node2);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    if node2ID < 0 as IDnum {
        node2ID = -node2ID;
    }
    omp_unset_lock(nodeLocks.offset(nodeID as isize));
    if nodeID != node2ID {
        omp_unset_lock(nodeLocks.offset(node2ID as isize));
    }
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn unLockNode(mut node: *mut Node) {
    let mut nodeID: IDnum = getNodeID(node);
    if nodeID < 0 as IDnum {
        nodeID = -nodeID;
    }
    omp_unset_lock(nodeLocks.offset(nodeID as isize));
}

static mut smallNodeListMemory: *mut RecycleBin =
    ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

pub const BLOCKSIZE: c_int = 1000;

#[cfg(feature = "openmp")]
unsafe fn initSmallNodeListMemory() {
    let mut n: c_int = omp_get_max_threads();
    crate::omp::critical(|| {
        if smallNodeListMemory.is_null() {
            smallNodeListMemory =
                newRecycleBinArray(n as c_uint, size_of::<SmallNodeList>() as size_t, BLOCKSIZE);
        }
    });
}

#[cfg(not(feature = "openmp"))]
unsafe fn allocateSmallNodeList() -> *mut SmallNodeList {
    if smallNodeListMemory.is_null() {
        smallNodeListMemory = newRecycleBin(size_of::<SmallNodeList>() as size_t, BLOCKSIZE);
    }
    return allocatePointer(smallNodeListMemory) as *mut SmallNodeList;
}

#[cfg(feature = "openmp")]
unsafe fn allocateSmallNodeList() -> *mut SmallNodeList {
    return allocatePointer(getRecycleBinInArray(
        smallNodeListMemory,
        omp_get_thread_num(),
    )) as *mut SmallNodeList;
}

#[cfg(not(feature = "openmp"))]
unsafe fn deallocateSmallNodeList(mut smallNodeList: *mut SmallNodeList) {
    deallocatePointer(smallNodeListMemory, smallNodeList as *mut c_void);
}

#[cfg(feature = "openmp")]
unsafe fn deallocateSmallNodeList(mut smallNodeList: *mut SmallNodeList) {
    deallocatePointer(
        getRecycleBinInArray(smallNodeListMemory, omp_get_thread_num()),
        smallNodeList as *mut c_void,
    );
}

#[cfg(not(feature = "openmp"))]
unsafe fn destroySmallNodeListMemmory() {
    if !smallNodeListMemory.is_null() {
        destroyRecycleBin(smallNodeListMemory);
        smallNodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    }
}

#[cfg(feature = "openmp")]
unsafe fn destroySmallNodeListMemmory() {
    if !smallNodeListMemory.is_null() {
        destroyRecycleBinArray(smallNodeListMemory);
        smallNodeListMemory = ::core::ptr::null_mut::<RecycleBin>();
    }
}

#[cfg(not(feature = "openmp"))]
#[inline]
unsafe fn memorizeNode(mut node: *mut Node, mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = allocateSmallNodeList();
    (*list).node = node;
    (*list).next = *nodePile;
    *nodePile = list;
    setSingleNodeStatus(node, true_0 as boolean);
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn memorizeNode(mut node: *mut Node, mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = allocateSmallNodeList();
    (*list).node = node;
    (*list).next = *nodePile;
    *nodePile = list;
}

#[cfg(not(feature = "openmp"))]
#[inline]
unsafe fn isNodeMemorized(mut node: *mut Node, mut nodePile: *mut SmallNodeList) -> boolean {
    return getNodeStatus(node);
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn isNodeMemorized(mut node: *mut Node, mut nodePile: *mut SmallNodeList) -> boolean {
    let mut list: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    list = nodePile;
    while !list.is_null() {
        if (*list).node == node {
            return true_0 as boolean;
        }
        list = (*list).next;
    }
    return false_0 as boolean;
}

#[cfg(not(feature = "openmp"))]
unsafe fn unMemorizeNodes(mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    while !(*nodePile).is_null() {
        list = *nodePile;
        *nodePile = (*list).next;
        setSingleNodeStatus((*list).node, false_0 as boolean);
        deallocateSmallNodeList(list);
    }
}

#[cfg(feature = "openmp")]
unsafe fn unMemorizeNodes(mut nodePile: *mut *mut SmallNodeList) {
    let mut list: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    while !(*nodePile).is_null() {
        list = *nodePile;
        *nodePile = (*list).next;
        deallocateSmallNodeList(list);
    }
}

unsafe fn mappingsCorrupt(mut preGraphFilename: *mut c_char) -> ! {
    exitErrorf!(
        EXIT_FAILURE,
        false_0 as boolean,
        c"%s is corrupt or incomplete: invalid reference mappings".as_ptr(),
        preGraphFilename,
    );
}

unsafe fn countMappings(mut preGraphFilename: *mut c_char) -> IDnum {
    let mut file: *mut FILE = fopen(preGraphFilename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut count: IDnum = 0 as IDnum;
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if line[0 as usize] as c_int == 'S' as i32 {
            break;
        }
    }
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if line[0 as usize] as c_int != 'S' as i32 {
            count += 1;
        }
    }
    fclose(file);
    return count;
}

unsafe fn recordReferenceMappings(
    mut preGraphFilename: *mut c_char,
    mut arrayLength: IDnum,
    mut referenceCount: IDnum,
    mut graph: *mut Graph,
) -> *mut ReferenceMapping {
    let mut mappings: *mut ReferenceMapping = callocOrExit3(
        arrayLength as size_t,
        size_of::<ReferenceMapping>() as size_t,
        c"ReferenceMapping".as_ptr(),
    ) as *mut ReferenceMapping;
    let mut file: *mut FILE = fopen(preGraphFilename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut current: *mut ReferenceMapping = mappings;
    let mut referenceID: c_long = 0;
    let mut long_var: c_long = 0;
    let mut coord1: c_longlong = 0;
    let mut coord2: c_longlong = 0;
    let mut coord3: c_longlong = 0;
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if line[0 as usize] as c_int == 'S' as i32 {
            break;
        }
    }
    if sscanf!(
        &raw mut line as *mut c_char,
        c"SEQ\t%li\n".as_ptr(),
        &raw mut referenceID,
    ) != 1
    {
        mappingsCorrupt(preGraphFilename);
    }
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if line[0 as usize] as c_int != 'S' as i32 {
            if sscanf!(
                &raw mut line as *mut c_char,
                c"%li\t%lli\t%lli\t%lli\n".as_ptr(),
                &raw mut long_var,
                &raw mut coord1,
                &raw mut coord2,
                &raw mut coord3,
            ) != 4
                || referenceID < 1
                || referenceID > referenceCount as c_long
                || long_var == 0
                || long_var > nodeCount(graph) as c_long
                || long_var < -(nodeCount(graph) as c_long)
            {
                mappingsCorrupt(preGraphFilename);
            }
            let mut nodeLength: c_longlong =
                getNodeLength(getNodeInGraph(graph, long_var as IDnum)) as c_longlong;
            if coord1 < 0
                || coord3 < 1
                || coord3 > nodeLength
                || coord1 > nodeLength - coord3
                || coord2 < 0
                || coord2 > IDnum::MAX as c_longlong - coord3
            {
                mappingsCorrupt(preGraphFilename);
            }
            (*current).referenceID = referenceID as IDnum;
            (*current).nodeID = long_var as IDnum;
            (*current).nodeStart = coord1 as IDnum;
            (*current).referenceStart = coord2 as IDnum;
            (*current).length = coord3 as IDnum;
            current = current.offset(1);
        } else {
            if sscanf!(
                &raw mut line as *mut c_char,
                c"SEQ\t%li\n".as_ptr(),
                &raw mut referenceID,
            ) != 1
            {
                mappingsCorrupt(preGraphFilename);
            }
        }
    }
    fclose(file);
    // There is a SEQ line for every reference, even without mappings
    if referenceID != referenceCount as c_long {
        mappingsCorrupt(preGraphFilename);
    }
    return mappings;
}

unsafe extern "C" fn compareRefMaps(mut ptrA: *const c_void, mut ptrB: *const c_void) -> c_int {
    let mut A: *mut ReferenceMapping = ptrA as *mut ReferenceMapping;
    let mut B: *mut ReferenceMapping = ptrB as *mut ReferenceMapping;
    if (*A).referenceID > (*B).referenceID {
        return 1;
    } else if (*A).referenceID < (*B).referenceID {
        return -(1);
    } else if (*A).referenceStart >= (*B).referenceStart + (*B).length {
        return 1;
    } else if (*A).referenceStart + (*A).length <= (*B).referenceStart {
        return -(1);
    } else {
        return 0;
    };
}

unsafe fn computeReferenceMappings(
    mut preGraphFilename: *mut c_char,
    mut reads: *mut ReadSet,
    mut referenceMappingLength: *mut Coordinate,
    mut referenceCount: *mut IDnum,
    mut graph: *mut Graph,
) -> *mut ReferenceMapping {
    let mut index: IDnum = 0;
    let mut referenceMappings: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    index = 0 as IDnum;
    while index < (*reads).readCount
        && *(*reads).categories.offset(index as isize) as c_int == 2 * CATEGORIES + 2
    {
        *referenceCount += 1;
        index += 1;
    }
    if *referenceCount == 0 as IDnum {
        *referenceMappingLength = 0 as Coordinate;
        return ::core::ptr::null_mut::<ReferenceMapping>();
    }
    *referenceMappingLength = countMappings(preGraphFilename) as Coordinate;
    if *referenceMappingLength == 0 as Coordinate {
        return ::core::ptr::null_mut::<ReferenceMapping>();
    }
    referenceMappings = recordReferenceMappings(
        preGraphFilename,
        *referenceMappingLength as IDnum,
        *referenceCount,
        graph,
    );
    qsort(
        referenceMappings as *mut ReferenceMapping,
        *referenceMappingLength as size_t,
        compareRefMaps,
    );
    return referenceMappings;
}

unsafe fn findReferenceMapping(
    mut seqID: IDnum,
    mut refCoord: Coordinate,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
) -> *mut ReferenceMapping {
    let mut positive_seqID: IDnum = 0;
    let mut leftIndex: Coordinate = 0 as Coordinate;
    let mut rightIndex: Coordinate = referenceMappingCount - 1 as Coordinate;
    let mut middleIndex: Coordinate = 0;
    let mut refMap: ReferenceMapping = ReferenceMapping {
        referenceStart: 0,
        nodeStart: 0,
        length: 0,
        referenceID: 0,
        nodeID: 0,
    };
    let mut comparison: c_int = 0;
    if referenceMappingCount == 0 as Coordinate {
        return ::core::ptr::null_mut::<ReferenceMapping>();
    }
    if seqID > 0 as IDnum {
        positive_seqID = seqID;
    } else {
        positive_seqID = -seqID;
    }
    refMap.referenceID = positive_seqID;
    refMap.referenceStart = refCoord as IDnum;
    refMap.length = 1 as IDnum;
    refMap.nodeStart = 0 as IDnum;
    refMap.nodeID = 0 as IDnum;
    if compareRefMaps(
        referenceMappings.offset(leftIndex as isize) as *mut ReferenceMapping as *const c_void,
        &raw mut refMap as *const c_void,
    ) == 0
    {
        return referenceMappings.offset(leftIndex as isize) as *mut ReferenceMapping;
    }
    if compareRefMaps(
        referenceMappings.offset(rightIndex as isize) as *mut ReferenceMapping as *const c_void,
        &raw mut refMap as *const c_void,
    ) == 0
    {
        return referenceMappings.offset(rightIndex as isize) as *mut ReferenceMapping;
    }
    loop {
        middleIndex = (rightIndex + leftIndex) / 2 as Coordinate;
        comparison = compareRefMaps(
            referenceMappings.offset(middleIndex as isize) as *mut ReferenceMapping
                as *const c_void,
            &raw mut refMap as *const c_void,
        );
        if leftIndex >= rightIndex {
            return ::core::ptr::null_mut::<ReferenceMapping>();
        } else if comparison == 0 {
            return referenceMappings.offset(middleIndex as isize) as *mut ReferenceMapping;
        } else if leftIndex == middleIndex {
            return ::core::ptr::null_mut::<ReferenceMapping>();
        } else if comparison > 0 {
            rightIndex = middleIndex;
        } else {
            leftIndex = middleIndex;
        }
    }
}

unsafe extern "C" fn compareNodeMasks(mut ptrA: *const c_void, mut ptrB: *const c_void) -> c_int {
    let mut A: *mut NodeMask = ptrA as *mut NodeMask;
    let mut B: *mut NodeMask = ptrB as *mut NodeMask;
    if (*A).nodeID < (*B).nodeID {
        return -(1);
    } else if (*A).nodeID > (*B).nodeID {
        return 1;
    } else if (*A).start < (*B).start {
        return -(1);
    } else if (*A).start > (*B).start {
        return 1;
    } else {
        return 0;
    };
}

unsafe fn computeNodeMasks(
    mut referenceMappings: *mut ReferenceMapping,
    mut arrayLength: Coordinate,
    mut graph: *mut Graph,
) -> *mut NodeMask {
    let mut nodeMasks: *mut NodeMask = ::core::ptr::null_mut::<NodeMask>();
    let mut currentMask: *mut NodeMask = ::core::ptr::null_mut::<NodeMask>();
    let mut currentMapping: *mut ReferenceMapping = referenceMappings;
    let mut index: Coordinate = 0;
    if referenceMappings.is_null() {
        return ::core::ptr::null_mut::<NodeMask>();
    }
    nodeMasks = callocOrExit3(
        arrayLength as size_t,
        size_of::<NodeMask>() as size_t,
        c"NodeMask".as_ptr(),
    ) as *mut NodeMask;
    currentMask = nodeMasks;
    index = 0 as Coordinate;
    while index < arrayLength {
        if (*currentMapping).nodeID > 0 as IDnum {
            (*currentMask).nodeID = (*currentMapping).nodeID;
        } else {
            (*currentMask).nodeID = -(*currentMapping).nodeID;
        }
        (*currentMask).start = (*currentMapping).nodeStart;
        (*currentMask).finish = (*currentMapping).nodeStart + (*currentMapping).length;
        currentMask = currentMask.offset(1);
        currentMapping = currentMapping.offset(1);
        index += 1;
    }
    qsort(
        nodeMasks as *mut NodeMask,
        arrayLength as size_t,
        compareNodeMasks,
    );
    return nodeMasks;
}

unsafe fn referenceGraphKmers(
    mut preGraphFilename: *mut c_char,
    mut accelerationBits: c_short,
    mut graph: *mut Graph,
    mut double_strand: boolean,
    mut nodeMasks: *mut NodeMask,
    mut nodeMaskCount: Coordinate,
) -> *mut KmerOccurenceTable {
    let mut file: *mut FILE = fopen(preGraphFilename, c"r".as_ptr());
    let maxline: c_int = MAXLINE;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    let mut wordLength: c_int = 0;
    let mut lineLength: Coordinate = 0;
    let mut kmerCount: Coordinate = 0;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut kmerTable: *mut KmerOccurenceTable = ::core::ptr::null_mut::<KmerOccurenceTable>();
    let mut index: IDnum = 0;
    let mut nodeID: IDnum = 0 as IDnum;
    let mut nucleotide: Nucleotide = 0;
    let mut nodeMask: *mut NodeMask = nodeMasks;
    let mut nodeMaskIndex: Coordinate = 0 as Coordinate;
    let mut maskedUpTo: IDnum = 0 as IDnum;
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            preGraphFilename,
        );
    }
    velvetLog!(
        c"Scanning pre-graph file %s for k-mers\n".as_ptr(),
        preGraphFilename,
    );
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    sscanf!(
        &raw mut line as *mut c_char,
        c"%*i\t%*i\t%i\n".as_ptr(),
        &raw mut wordLength,
    );
    kmerTable = newKmerOccurenceTable(accelerationBits, wordLength);
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
    }
    kmerCount = 0 as Coordinate;
    while line[0 as usize] as c_int == 'N' as i32 {
        lineLength = 0 as Coordinate;
        loop {
            c = getc(file);
            if !(c != EOF && c != '\n' as i32) {
                break;
            }
            lineLength += 1;
        }
        kmerCount = (kmerCount as c_long
            + (lineLength - wordLength as Coordinate + 1 as Coordinate) as c_long)
            as Coordinate;
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            break;
        }
    }
    velvetLog!(c"%li kmers found\n".as_ptr(), kmerCount as c_long,);
    // Two references can cover the same k-mers, which must be subtracted once
    nodeMaskIndex = 0 as Coordinate;
    while nodeMaskIndex < nodeMaskCount {
        nodeMask = nodeMasks.offset(nodeMaskIndex as isize);
        if (*nodeMask).nodeID != nodeID {
            nodeID = (*nodeMask).nodeID;
            maskedUpTo = 0 as IDnum;
        }
        if (*nodeMask).finish > maskedUpTo {
            kmerCount -= ((*nodeMask).finish - (*nodeMask).start.max(maskedUpTo)) as Coordinate;
            maskedUpTo = (*nodeMask).finish;
        }
        nodeMaskIndex += 1;
    }
    nodeMask = nodeMasks;
    nodeID = 0 as IDnum;
    nodeMaskIndex = 0 as Coordinate;
    fclose(file);
    if kmerCount < 0 as Coordinate || kmerCount as i64 >= IDnum::MAX as i64 {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s holds %lli k-mers, which this build cannot index: recompile with the BIGASSEMBLY option (cf. manual)".as_ptr(),
            preGraphFilename,
            kmerCount as c_longlong,
        );
    }
    allocateKmerOccurences(kmerCount as IDnum, kmerTable);
    file = fopen(preGraphFilename, c"r".as_ptr());
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            preGraphFilename,
        );
    }
    if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"PreGraph file incomplete".as_ptr(),
        );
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
        clearKmer(&raw mut word);
        clearKmer(&raw mut antiWord);
        index = 0 as IDnum;
        while index < wordLength as IDnum - 1 as IDnum {
            c = getc(file);
            if c == 'A' as i32 {
                nucleotide = ADENINE as Nucleotide;
            } else if c == 'C' as i32 {
                nucleotide = CYTOSINE as Nucleotide;
            } else if c == 'G' as i32 {
                nucleotide = GUANINE as Nucleotide;
            } else if c == 'T' as i32 {
                nucleotide = THYMINE as Nucleotide;
            } else if c == '\n' as i32 || c == EOF {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"PreGraph file incomplete".as_ptr(),
                );
            } else {
                nucleotide = ADENINE as Nucleotide;
            }
            pushNucleotide(&raw mut word, nucleotide);
            if double_strand != 0 {
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
            }
            index += 1;
        }
        index = 0 as IDnum;
        loop {
            c = getc(file);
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
                nucleotide = ADENINE as Nucleotide;
            }
            pushNucleotide(&raw mut word, nucleotide);
            if double_strand != 0 {
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
            }
            while !nodeMask.is_null()
                && ((*nodeMask).nodeID < nodeID
                    || (*nodeMask).nodeID == nodeID && index >= (*nodeMask).finish)
            {
                nodeMaskIndex += 1;
                if nodeMaskIndex == nodeMaskCount {
                    nodeMask = ::core::ptr::null_mut::<NodeMask>();
                } else {
                    nodeMask = nodeMask.offset(1);
                }
            }
            if !nodeMask.is_null() {
                if (*nodeMask).nodeID == nodeID
                    && index >= (*nodeMask).start
                    && index < (*nodeMask).finish
                {
                    index += 1;
                    continue;
                }
            }
            if double_strand == 0 || compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                recordKmerOccurence(&raw mut word, nodeID, index as Coordinate, kmerTable);
            } else {
                recordKmerOccurence(
                    &raw mut antiWord,
                    -nodeID,
                    getNodeLength(getNodeInGraph(graph, nodeID))
                        - 1 as Coordinate
                        - index as Coordinate,
                    kmerTable,
                );
            }
            index += 1;
        }
        if fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
            break;
        }
    }
    fclose(file);
    sortKmerOccurenceTable(kmerTable);
    return kmerTable;
}

#[cfg(not(feature = "openmp"))]
unsafe fn ghostThreadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: c_int = getWordLength(graph);
    let mut nucleotide: Nucleotide = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut reversed: boolean = 0;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    let mut annotation: *mut Annotation = annotations;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    if readTracking == 0 && category as c_int % 2 == 0 || category as c_int / 2 >= CATEGORIES {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    if getLength(tString) > USHRT_MAX as IDnum {
        velvetLog!(
            c"Short read of length %lli, longer than limit %i\n".as_ptr(),
            getLength(tString) as c_longlong,
            SHRT_MAX,
        );
        velvetLog!(
            c"You should better declare this sequence as long, because it genuinely is!\n".as_ptr(),
        );
        crate::platform::exit(1);
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh6 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh6, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        previousNode = node;
        if !node.is_null() && isNodeMemorized(node, nodePile) == 0 {
            incrementReadStartCount(node, graph);
            memorizeNode(node, &raw mut nodePile);
        }
    }
    unMemorizeNodes(&raw mut nodePile);
}

#[cfg(feature = "openmp")]
unsafe fn ghostThreadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: c_int = getWordLength(graph);
    let mut nucleotide: Nucleotide = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut reversed: boolean = 0;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    let mut annotation: *mut Annotation = annotations;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    if readTracking == 0 && category as c_int % 2 == 0 || category as c_int / 2 >= CATEGORIES {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    if getLength(tString) > USHRT_MAX as IDnum {
        velvetLog!(
            c"Short read of length %lli, longer than limit %i\n".as_ptr(),
            getLength(tString) as c_longlong,
            SHRT_MAX,
        );
        velvetLog!(
            c"You should better declare this sequence as long, because it genuinely is!\n".as_ptr(),
        );
        crate::platform::exit(1);
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh6 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh6, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        previousNode = node;
        if !node.is_null() && isNodeMemorized(node, nodePile) == 0 {
            lockNode(node);
            incrementReadStartCount(node, graph);
            unLockNode(node);
            memorizeNode(node, &raw mut nodePile);
        }
    }
    unMemorizeNodes(&raw mut nodePile);
}

#[cfg(not(feature = "openmp"))]
unsafe fn threadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: c_int = getWordLength(graph);
    let mut marker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut previousMarker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0 as Coordinate;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut annotation: *mut Annotation = annotations;
    let mut index: Coordinate = 0 as Coordinate;
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh7 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh7, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if category as c_int == REFERENCE {
            if !referenceMappings.is_null() {
                refMap =
                    findReferenceMapping(seqID, index, referenceMappings, referenceMappingCount);
            } else {
                refMap = ::core::ptr::null_mut::<ReferenceMapping>();
            }
            if !refMap.is_null() {
                node = getNodeInGraph(graph, (*refMap).nodeID);
                if (*refMap).nodeID > 0 as IDnum {
                    coord = (*refMap).nodeStart as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                } else {
                    coord = getNodeLength(node)
                        - (*refMap).nodeStart as Coordinate
                        - (*refMap).length as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
            }
        } else if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = (*refMap).nodeStart as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    } else {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (*refMap).length as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    }
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    } else {
                        coord = ((*refMap).nodeStart + (*refMap).length) as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    }
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                    coord = getKmerOccurencePosition(kmerOccurence);
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                    coord = getNodeLength(node)
                        - getKmerOccurencePosition(kmerOccurence)
                        - 1 as Coordinate;
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        if !node.is_null() {
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode == node && previousCoord == coord - 1 as Coordinate {
                if category as c_int / 2 >= CATEGORIES {
                    setPassageMarkerFinish(marker, kmerIndex + 1 as Coordinate);
                    setFinishOffset(marker, getNodeLength(node) - coord - 1 as Coordinate);
                } else {
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                    }
                }
            } else {
                if category as c_int / 2 >= CATEGORIES {
                    marker = newPassageMarker(
                        seqID,
                        kmerIndex,
                        kmerIndex + 1 as Coordinate,
                        coord,
                        getNodeLength(node) - coord - 1 as Coordinate,
                    );
                    transposePassageMarker(marker, node);
                    connectPassageMarkers(previousMarker, marker, graph);
                    previousMarker = marker;
                } else {
                    if readTracking != 0 {
                        if isNodeMemorized(node, nodePile) == 0 {
                            addReadStart(node, seqID, coord, graph, kmerIndex);
                            memorizeNode(node, &raw mut nodePile);
                        } else {
                            blurLastShortReadMarker(node, seqID, graph);
                        }
                    }
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                    }
                }
                if category as c_int != REFERENCE {
                    createArc(previousNode, node, graph);
                }
            }
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if readTracking as c_int != 0 && (category as c_int / 2) < CATEGORIES {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(feature = "openmp")]
unsafe fn threadSequenceThroughGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut annotations: *mut Annotation,
    mut annotationCount: IDnum,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: c_int = getWordLength(graph);
    let mut marker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut previousMarker: PassageMarkerI = NULL_IDX as PassageMarkerI;
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut refID: IDnum = 0;
    let mut refCoord: Coordinate = 0 as Coordinate;
    let mut refMap: *mut ReferenceMapping = ::core::ptr::null_mut::<ReferenceMapping>();
    let mut annotation: *mut Annotation = annotations;
    let mut index: Coordinate = 0 as Coordinate;
    let mut uniqueIndex: Coordinate = 0 as Coordinate;
    let mut annotIndex: Coordinate = 0 as Coordinate;
    let mut annotCount: IDnum = 0 as IDnum;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh7 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh7, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if annotCount < annotationCount && annotIndex == getAnnotationLength(annotation) {
            annotation = getNextAnnotation(annotation);
            annotCount += 1;
            annotIndex = 0 as Coordinate;
        }
        if category as c_int == REFERENCE {
            if !referenceMappings.is_null() {
                refMap =
                    findReferenceMapping(seqID, index, referenceMappings, referenceMappingCount);
            } else {
                refMap = ::core::ptr::null_mut::<ReferenceMapping>();
            }
            if !refMap.is_null() {
                node = getNodeInGraph(graph, (*refMap).nodeID);
                if (*refMap).nodeID > 0 as IDnum {
                    coord = (*refMap).nodeStart as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                } else {
                    coord = getNodeLength(node)
                        - (*refMap).nodeStart as Coordinate
                        - (*refMap).length as Coordinate
                        + (index - (*refMap).referenceStart as Coordinate);
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
            }
        } else if annotCount < annotationCount
            && uniqueIndex >= getPosition(annotation)
            && getAnnotSequenceID(annotation) <= refCount
            && getAnnotSequenceID(annotation) >= -refCount
        {
            refID = getAnnotSequenceID(annotation);
            if refID > 0 as IDnum {
                refCoord = getStart(annotation) + annotIndex;
            } else {
                refCoord = getStart(annotation) - annotIndex;
            }
            refMap =
                findReferenceMapping(refID, refCoord, referenceMappings, referenceMappingCount);
            if !refMap.is_null() {
                if refID > 0 as IDnum {
                    node = getNodeInGraph(graph, (*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = (*refMap).nodeStart as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    } else {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (*refMap).length as Coordinate
                            + (refCoord - (*refMap).referenceStart as Coordinate);
                    }
                } else {
                    node = getNodeInGraph(graph, -(*refMap).nodeID);
                    if (*refMap).nodeID > 0 as IDnum {
                        coord = getNodeLength(node)
                            - (*refMap).nodeStart as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    } else {
                        coord = ((*refMap).nodeStart + (*refMap).length) as Coordinate
                            - (refCoord - (*refMap).referenceStart as Coordinate)
                            - 1 as Coordinate;
                    }
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        } else {
            reversed = false_0 as boolean;
            if double_strand != 0 {
                if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
                } else {
                    kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                    reversed = true_0 as boolean;
                }
            } else if second_in_pair == 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
            if !kmerOccurence.is_null() {
                if reversed == 0 {
                    node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                    coord = getKmerOccurencePosition(kmerOccurence);
                } else {
                    node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                    coord = getNodeLength(node)
                        - getKmerOccurencePosition(kmerOccurence)
                        - 1 as Coordinate;
                }
            } else {
                node = ::core::ptr::null_mut::<Node>();
                if !previousNode.is_null() {
                    break;
                }
            }
        }
        if annotCount < annotationCount && uniqueIndex >= getPosition(annotation) {
            annotIndex += 1;
        } else {
            uniqueIndex += 1;
        }
        if !node.is_null() {
            lockNode(node);
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode == node && previousCoord == coord - 1 as Coordinate {
                if category as c_int / 2 >= CATEGORIES {
                    setPassageMarkerFinish(marker, kmerIndex + 1 as Coordinate);
                    setFinishOffset(marker, getNodeLength(node) - coord - 1 as Coordinate);
                } else {
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                    }
                }
                unLockNode(node);
            } else {
                if category as c_int / 2 >= CATEGORIES {
                    marker = newPassageMarker(
                        seqID,
                        kmerIndex,
                        kmerIndex + 1 as Coordinate,
                        coord,
                        getNodeLength(node) - coord - 1 as Coordinate,
                    );
                    transposePassageMarker(marker, node);
                    connectPassageMarkers(previousMarker, marker, graph);
                    previousMarker = marker;
                } else {
                    if readTracking != 0 {
                        if isNodeMemorized(node, nodePile) == 0 {
                            addReadStart(node, seqID, coord, graph, kmerIndex);
                            memorizeNode(node, &raw mut nodePile);
                        } else {
                            blurLastShortReadMarker(node, seqID, graph);
                        }
                    }
                    #[cfg(feature = "single-coverage")]
                    incrementVirtualCoverage(node, 1 as Coordinate);
                    #[cfg(not(feature = "single-coverage"))]
                    {
                        incrementVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                        incrementOriginalVirtualCoverage(
                            node,
                            (category as c_int / 2) as Category,
                            1 as Coordinate,
                        );
                    }
                }
                lockTwoNodes(node, previousNode);
                if category as c_int != REFERENCE {
                    createArc(previousNode, node, graph);
                }
                unLockTwoNodes(node, previousNode);
            }
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if readTracking as c_int != 0 && (category as c_int / 2) < CATEGORIES {
        unMemorizeNodes(&raw mut nodePile);
    }
}

/// Threads add markers to nodes in any order, and later steps depend on it.
/// Restores the order a single thread leaves behind: last read first.
#[cfg(feature = "openmp")]
unsafe fn orderPassageMarkers(mut graph: *mut Graph) {
    use crate::src::graph::{getMarker, setMarker};
    use crate::src::passageMarker::{
        getAbsolutePassMarkerSeqID, getNextInNode, getPassageMarkerSequenceID,
        getPassageMarkerStart, getTwinMarker, setNextInNode, setTopOfTheNode,
    };
    crate::omp::for_each(1 as IDnum, i64::from(nodeCount(graph)), 1, 0, |nodeID| {
        let node = getNodeInGraph(graph, nodeID);
        if node.is_null() || getNextInNode(getMarker(node)) == NULL_IDX as PassageMarkerI {
            return;
        }
        let mut markers = Vec::new();
        let mut marker = getMarker(node);
        while marker != NULL_IDX as PassageMarkerI {
            let forward = if getPassageMarkerSequenceID(marker) > 0 as IDnum {
                marker
            } else {
                getTwinMarker(marker)
            };
            markers.push((
                std::cmp::Reverse((
                    getAbsolutePassMarkerSeqID(marker),
                    getPassageMarkerStart(forward),
                )),
                marker,
            ));
            marker = getNextInNode(marker);
        }
        if markers.is_sorted() {
            return;
        }
        markers.sort_unstable();
        setMarker(node, markers[0].1);
        setTopOfTheNode(markers[0].1);
        setTopOfTheNode(getTwinMarker(markers[0].1));
        for pair in markers.windows(2) {
            setNextInNode(pair[0].1, pair[1].1);
        }
        setNextInNode(markers[markers.len() - 1].1, NULL_IDX as PassageMarkerI);
    });
}

#[cfg(not(feature = "openmp"))]
unsafe fn fillUpGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut roadmapFilename: *mut c_char,
    mut roadmap: *mut RoadMapArray,
) {
    let mut readIndex: IDnum = 0;
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut start: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut end: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut diff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if !referenceMappings.is_null() {
        if roadmap.is_null() {
            roadmap = importRoadMapArray(roadmapFilename);
        }
        if (*roadmap).length != (*reads).readCount {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"%s does not hold one roadmap for each read".as_ptr(),
                roadmapFilename,
            );
        }
        annotationOffset = callocOrExit3(
            (*reads).readCount as size_t,
            size_of::<Coordinate>() as size_t,
            c"Coordinate".as_ptr(),
        ) as *mut Coordinate;
        readIndex = 1 as IDnum;
        while readIndex < (*reads).readCount {
            *annotationOffset.offset(readIndex as isize) = *annotationOffset
                .offset((readIndex - 1 as IDnum) as isize)
                + getAnnotationCount(getRoadMapInArray(roadmap, readIndex - 1 as IDnum))
                    as Coordinate;
            readIndex += 1;
        }
    }
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    readIndex = refCount;
    while readIndex < (*reads).readCount {
        let mut annotations: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
        let mut annotationCount: IDnum = 0 as IDnum;
        let mut category: Category = 0;
        let mut second_in_pair: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Ghost Threading through reads %ld / %ld\n".as_ptr(),
                readIndex as c_long,
                (*reads).readCount as c_long,
            );
        }
        category = *(*reads).categories.offset(readIndex as isize);
        second_in_pair = (*(*reads).categories.offset(readIndex as isize) as c_int & 1 != 0
            && isSecondInPair(reads, readIndex) as c_int != 0) as c_int
            as boolean;
        if !referenceMappings.is_null() {
            annotationCount = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
            annotations = getAnnotationInArray(
                (*roadmap).annotations,
                *annotationOffset.offset(readIndex as isize),
            );
        }
        ghostThreadSequenceThroughGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category,
            readTracking,
            double_strand,
            referenceMappings,
            referenceMappingCount,
            refCount,
            annotations,
            annotationCount,
            second_in_pair,
        );
        readIndex += 1;
    }
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Ghost-Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    readIndex = 0 as IDnum;
    while readIndex < (*reads).readCount {
        let mut annotations_0: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
        let mut annotationCount_0: IDnum = 0 as IDnum;
        let mut category_0: Category = 0;
        let mut second_in_pair_0: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Threading through reads %li / %li\n".as_ptr(),
                readIndex as c_long,
                (*reads).readCount as c_long,
            );
        }
        category_0 = *(*reads).categories.offset(readIndex as isize);
        second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize) as c_int % 2 != 0
            && isSecondInPair(reads, readIndex) as c_int != 0) as c_int
            as boolean;
        if !referenceMappings.is_null() {
            annotationCount_0 = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
            annotations_0 = getAnnotationInArray(
                (*roadmap).annotations,
                *annotationOffset.offset(readIndex as isize),
            );
        }
        threadSequenceThroughGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category_0,
            readTracking,
            double_strand,
            referenceMappings,
            referenceMappingCount,
            refCount,
            annotations_0,
            annotationCount_0,
            second_in_pair_0,
        );
        readIndex += 1;
    }
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    if !referenceMappings.is_null() {
        destroyRoadMapArray(roadmap);
        free(annotationOffset as *mut c_void);
    }
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

#[cfg(feature = "openmp")]
unsafe fn fillUpGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut referenceMappings: *mut ReferenceMapping,
    mut referenceMappingCount: Coordinate,
    mut refCount: IDnum,
    mut roadmapFilename: *mut c_char,
    mut roadmap: *mut RoadMapArray,
) {
    let mut readIndex: IDnum = 0;
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut start: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut end: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut diff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if !referenceMappings.is_null() {
        if roadmap.is_null() {
            roadmap = importRoadMapArray(roadmapFilename);
        }
        if (*roadmap).length != (*reads).readCount {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"%s does not hold one roadmap for each read".as_ptr(),
                roadmapFilename,
            );
        }
        annotationOffset = callocOrExit3(
            (*reads).readCount as size_t,
            size_of::<Coordinate>() as size_t,
            c"Coordinate".as_ptr(),
        ) as *mut Coordinate;
        readIndex = 1 as IDnum;
        while readIndex < (*reads).readCount {
            *annotationOffset.offset(readIndex as isize) = *annotationOffset
                .offset((readIndex - 1 as IDnum) as isize)
                + getAnnotationCount(getRoadMapInArray(roadmap, readIndex - 1 as IDnum))
                    as Coordinate;
            readIndex += 1;
        }
    }
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    initSmallNodeListMemory();
    createNodeLocks(graph);
    crate::omp::for_each(
        refCount,
        (i64::from((*reads).readCount) - i64::from(refCount)).max(0),
        1,
        0 as u32,
        |readIndex| {
            let mut annotations: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
            let mut annotationCount: IDnum = 0 as IDnum;
            let mut category: Category = 0;
            let mut second_in_pair: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog!(
                    c"Ghost Threading through reads %ld / %ld\n".as_ptr(),
                    readIndex as c_long,
                    (*reads).readCount as c_long,
                );
            }
            category = *(*reads).categories.offset(readIndex as isize);
            second_in_pair = (*(*reads).categories.offset(readIndex as isize) as c_int & 1 != 0
                && isSecondInPair(reads, readIndex) as c_int != 0)
                as c_int as boolean;
            if !referenceMappings.is_null() {
                annotationCount = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
                annotations = getAnnotationInArray(
                    (*roadmap).annotations,
                    *annotationOffset.offset(readIndex as isize),
                );
            }
            ghostThreadSequenceThroughGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category,
                readTracking,
                double_strand,
                referenceMappings,
                referenceMappingCount,
                refCount,
                annotations,
                annotationCount,
                second_in_pair,
            );
        },
    );
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Ghost-Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    let mut threads: c_int = omp_get_max_threads();
    if threads > 32 {
        threads = 32;
    }
    crate::omp::for_each(
        0 as IDnum,
        (i64::from((*reads).readCount) - i64::from(0 as IDnum)).max(0),
        1,
        threads as u32,
        |readIndex| {
            let mut annotations_0: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
            let mut annotationCount_0: IDnum = 0 as IDnum;
            let mut category_0: Category = 0;
            let mut second_in_pair_0: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog!(
                    c"Threading through reads %li / %li\n".as_ptr(),
                    readIndex as c_long,
                    (*reads).readCount as c_long,
                );
            }
            category_0 = *(*reads).categories.offset(readIndex as isize);
            second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize) as c_int % 2 != 0
                && isSecondInPair(reads, readIndex) as c_int != 0)
                as c_int as boolean;
            if !referenceMappings.is_null() {
                annotationCount_0 = getAnnotationCount(getRoadMapInArray(roadmap, readIndex));
                annotations_0 = getAnnotationInArray(
                    (*roadmap).annotations,
                    *annotationOffset.offset(readIndex as isize),
                );
            }
            threadSequenceThroughGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category_0,
                readTracking,
                double_strand,
                referenceMappings,
                referenceMappingCount,
                refCount,
                annotations_0,
                annotationCount_0,
                second_in_pair_0,
            );
        },
    );
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    free(nodeLocks as *mut c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    orderPassageMarkers(graph);
    if !referenceMappings.is_null() {
        destroyRoadMapArray(roadmap);
        free(annotationOffset as *mut c_void);
    }
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

/// Takes over `roadmap`, which stands for the file if it is not null.
pub unsafe fn importPreGraph(
    mut preGraphFilename: *mut c_char,
    mut reads: *mut ReadSet,
    mut roadmapFilename: *mut c_char,
    mut roadmap: *mut RoadMapArray,
    mut readTracking: boolean,
    mut accelerationBits: c_short,
) -> *mut Graph {
    let mut double_strand: boolean = false_0 as boolean;
    let mut graph: *mut Graph = readPreGraphFile(preGraphFilename, &raw mut double_strand);
    let mut referenceMappingCount: Coordinate = 0 as Coordinate;
    let mut referenceCount: IDnum = 0 as IDnum;
    checkReadCount(graph, reads);
    if nodeCount(graph) == 0 as IDnum {
        if !roadmap.is_null() {
            destroyRoadMapArray(roadmap);
        }
        return graph;
    }
    let mut referenceMappings: *mut ReferenceMapping = computeReferenceMappings(
        preGraphFilename,
        reads,
        &raw mut referenceMappingCount,
        &raw mut referenceCount,
        graph,
    );
    if referenceMappings.is_null() && !roadmap.is_null() {
        destroyRoadMapArray(roadmap);
        roadmap = ::core::ptr::null_mut();
    }
    let mut nodeMasks: *mut NodeMask =
        computeNodeMasks(referenceMappings, referenceMappingCount, graph);
    let mut kmerTable: *mut KmerOccurenceTable = referenceGraphKmers(
        preGraphFilename,
        accelerationBits,
        graph,
        double_strand,
        nodeMasks,
        referenceMappingCount,
    );
    free(nodeMasks as *mut c_void);
    fillUpGraph(
        reads,
        kmerTable,
        graph,
        readTracking,
        double_strand,
        referenceMappings,
        referenceMappingCount,
        referenceCount,
        roadmapFilename,
        roadmap,
    );
    free(referenceMappings as *mut c_void);
    return graph;
}

#[cfg(not(feature = "openmp"))]
unsafe fn addReadsToGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: c_int = getWordLength(graph);
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut index: Coordinate = 0 as Coordinate;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if category as c_int / 2 >= CATEGORIES {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh8 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh8, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        reversed = false_0 as boolean;
        if double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
        } else if second_in_pair == 0 {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
        } else {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
            reversed = true_0 as boolean;
        }
        if !kmerOccurence.is_null() {
            if reversed == 0 {
                node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                coord = getKmerOccurencePosition(kmerOccurence);
            } else {
                node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                coord =
                    getNodeLength(node) - getKmerOccurencePosition(kmerOccurence) - 1 as Coordinate;
            }
        } else {
            node = ::core::ptr::null_mut::<Node>();
            if !previousNode.is_null() {
                break;
            }
        }
        if !node.is_null() {
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode != node || previousCoord != coord - 1 as Coordinate {
                if isNodeMemorized(node, nodePile) == 0 {
                    addReadStart(node, seqID, coord, graph, kmerIndex);
                    memorizeNode(node, &raw mut nodePile);
                } else {
                    blurLastShortReadMarker(node, seqID, graph);
                }
            }
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if (category as c_int / 2) < CATEGORIES {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(feature = "openmp")]
unsafe fn addReadsToGraph(
    mut tString: *mut TightString,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut seqID: IDnum,
    mut category: Category,
    mut readTracking: boolean,
    mut double_strand: boolean,
    mut second_in_pair: boolean,
) {
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut readNucleotideIndex: Coordinate = 0;
    let mut kmerIndex: Coordinate = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut wordLength: c_int = getWordLength(graph);
    let mut node: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut previousNode: *mut Node = ::core::ptr::null_mut::<Node>();
    let mut coord: Coordinate = 0 as Coordinate;
    let mut previousCoord: Coordinate = 0 as Coordinate;
    let mut nucleotide: Nucleotide = 0;
    let mut reversed: boolean = 0;
    let mut index: Coordinate = 0 as Coordinate;
    let mut nodePile: *mut SmallNodeList = ::core::ptr::null_mut::<SmallNodeList>();
    if category as c_int / 2 >= CATEGORIES {
        return;
    }
    if getLength(tString) < wordLength as IDnum {
        return;
    }
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < (wordLength - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        let fresh8 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh8, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if double_strand as c_int != 0 || second_in_pair as c_int != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        reversed = false_0 as boolean;
        if double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
            } else {
                kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
                reversed = true_0 as boolean;
            }
        } else if second_in_pair == 0 {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut word, kmerTable);
        } else {
            kmerOccurence = findKmerInKmerOccurenceTable(&raw mut antiWord, kmerTable);
            reversed = true_0 as boolean;
        }
        if !kmerOccurence.is_null() {
            if reversed == 0 {
                node = getNodeInGraph(graph, getKmerOccurenceNodeID(kmerOccurence));
                coord = getKmerOccurencePosition(kmerOccurence);
            } else {
                node = getNodeInGraph(graph, -getKmerOccurenceNodeID(kmerOccurence));
                coord =
                    getNodeLength(node) - getKmerOccurencePosition(kmerOccurence) - 1 as Coordinate;
            }
        } else {
            node = ::core::ptr::null_mut::<Node>();
            if !previousNode.is_null() {
                break;
            }
        }
        if !node.is_null() {
            lockNode(node);
            kmerIndex = readNucleotideIndex - wordLength as Coordinate;
            if previousNode != node || previousCoord != coord - 1 as Coordinate {
                if isNodeMemorized(node, nodePile) == 0 {
                    addReadStart(node, seqID, coord, graph, kmerIndex);
                    memorizeNode(node, &raw mut nodePile);
                } else {
                    blurLastShortReadMarker(node, seqID, graph);
                }
            }
            unLockNode(node);
            previousNode = node;
            previousCoord = coord;
        }
        index += 1;
    }
    if (category as c_int / 2) < CATEGORIES {
        unMemorizeNodes(&raw mut nodePile);
    }
}

#[cfg(not(feature = "openmp"))]
unsafe fn fillUpConnectedGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
) {
    let mut refCount: IDnum = 0 as IDnum;
    let mut readIndex: IDnum = 0;
    let mut start: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut end: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut diff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    readIndex = refCount;
    while readIndex < (*reads).readCount {
        let mut category: Category = 0;
        let mut second_in_pair: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Ghost Threading through reads %ld / %ld\n".as_ptr(),
                readIndex as c_long,
                (*reads).readCount as c_long,
            );
        }
        category = *(*reads).categories.offset(readIndex as isize);
        second_in_pair = (*(*reads).categories.offset(readIndex as isize) as c_int & 1 != 0
            && isSecondInPair(reads, readIndex) as c_int != 0) as c_int
            as boolean;
        ghostThreadSequenceThroughGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category,
            readTracking,
            double_strand,
            ::core::ptr::null_mut::<ReferenceMapping>(),
            0 as Coordinate,
            0 as IDnum,
            ::core::ptr::null_mut::<Annotation>(),
            0 as IDnum,
            second_in_pair,
        );
        readIndex += 1;
    }
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Ghost-Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    readIndex = 0 as IDnum;
    while readIndex < (*reads).readCount {
        let mut category_0: Category = 0;
        let mut second_in_pair_0: boolean = 0;
        if readIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Adding reads %li / %li\n".as_ptr(),
                readIndex as c_long,
                (*reads).readCount as c_long,
            );
        }
        category_0 = *(*reads).categories.offset(readIndex as isize);
        second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize) as c_int % 2 != 0
            && isSecondInPair(reads, readIndex) as c_int != 0) as c_int
            as boolean;
        addReadsToGraph(
            getTightStringInArray((*reads).tSequences, readIndex),
            kmerTable,
            graph,
            readIndex + 1 as IDnum,
            category_0,
            readTracking,
            double_strand,
            second_in_pair_0,
        );
        readIndex += 1;
    }
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

#[cfg(feature = "openmp")]
unsafe fn fillUpConnectedGraph(
    mut reads: *mut ReadSet,
    mut kmerTable: *mut KmerOccurenceTable,
    mut graph: *mut Graph,
    mut readTracking: boolean,
    mut double_strand: boolean,
) {
    let mut refCount: IDnum = 0 as IDnum;
    let mut readIndex: IDnum = 0;
    let mut start: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut end: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut diff: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    resetNodeStatus(graph);
    if readStartsAreActivated(graph) == 0 {
        activateReadStarts(graph);
    }
    gettimeofday(&raw mut start, NULL_0);
    initSmallNodeListMemory();
    createNodeLocks(graph);
    crate::omp::for_each(
        refCount,
        (i64::from((*reads).readCount) - i64::from(refCount)).max(0),
        1,
        0 as u32,
        |readIndex| {
            let mut category: Category = 0;
            let mut second_in_pair: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog!(
                    c"Ghost Threading through reads %ld / %ld\n".as_ptr(),
                    readIndex as c_long,
                    (*reads).readCount as c_long,
                );
            }
            category = *(*reads).categories.offset(readIndex as isize);
            second_in_pair = (*(*reads).categories.offset(readIndex as isize) as c_int & 1 != 0
                && isSecondInPair(reads, readIndex) as c_int != 0)
                as c_int as boolean;
            ghostThreadSequenceThroughGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category,
                readTracking,
                double_strand,
                ::core::ptr::null_mut::<ReferenceMapping>(),
                0 as Coordinate,
                0 as IDnum,
                ::core::ptr::null_mut::<Annotation>(),
                0 as IDnum,
                second_in_pair,
            );
        },
    );
    createNodeReadStartArrays(graph);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Ghost-Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    gettimeofday(&raw mut start, NULL_0);
    let mut threads: c_int = omp_get_max_threads();
    if threads > 32 {
        threads = 32;
    }
    crate::omp::for_each(
        0 as IDnum,
        (i64::from((*reads).readCount) - i64::from(0 as IDnum)).max(0),
        1,
        threads as u32,
        |readIndex| {
            let mut category_0: Category = 0;
            let mut second_in_pair_0: boolean = 0;
            if readIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog!(
                    c"Adding reads %li / %li\n".as_ptr(),
                    readIndex as c_long,
                    (*reads).readCount as c_long,
                );
            }
            category_0 = *(*reads).categories.offset(readIndex as isize);
            second_in_pair_0 = (*(*reads).categories.offset(readIndex as isize) as c_int % 2 != 0
                && isSecondInPair(reads, readIndex) as c_int != 0)
                as c_int as boolean;
            addReadsToGraph(
                getTightStringInArray((*reads).tSequences, readIndex),
                kmerTable,
                graph,
                readIndex + 1 as IDnum,
                category_0,
                readTracking,
                double_strand,
                second_in_pair_0,
            );
        },
    );
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Threaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    free(nodeLocks as *mut c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    orderNodeReadStartArrays(graph);
    destroySmallNodeListMemmory();
    destroyKmerOccurenceTable(kmerTable);
}

pub unsafe fn importConnectedGraph(
    mut connectedGraphFilename: *mut c_char,
    mut reads: *mut ReadSet,
    mut roadmapFilename: *mut c_char,
    mut readTracking: boolean,
    mut accelerationBits: c_short,
) -> *mut Graph {
    let mut double_strand: boolean = false_0 as boolean;
    let mut graph: *mut Graph =
        readConnectedGraphFile(connectedGraphFilename, &raw mut double_strand);
    checkReadCount(graph, reads);
    if nodeCount(graph) == 0 as IDnum {
        return graph;
    }
    if readTracking != 0 {
        let mut referenceMappingCount: Coordinate = 0 as Coordinate;
        let mut nodeMasks: *mut NodeMask = ::core::ptr::null_mut::<NodeMask>();
        let mut kmerTable: *mut KmerOccurenceTable = referenceGraphKmers(
            connectedGraphFilename,
            accelerationBits,
            graph,
            doubleStrandedGraph(graph),
            nodeMasks,
            referenceMappingCount,
        );
        fillUpConnectedGraph(reads, kmerTable, graph, readTracking, double_strand);
    }
    return graph;
}

pub use crate::src::globals::CATEGORIES;

pub const __SHRT_MAX__: c_int = 32767;

pub use crate::src::graph::arc_st;
pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::kmerOccurenceTable::kmerOccurenceTable_st;
pub use crate::src::kmerOccurenceTable::kmerOccurence_st;
pub use crate::src::recycleBin::recycleBin_st;
pub use crate::src::roadMap::annotation_st;
pub use crate::src::roadMap::roadmap_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    #[cfg(feature = "openmp")]
    {
        nodeLocks = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;
    }
    smallNodeListMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
}
