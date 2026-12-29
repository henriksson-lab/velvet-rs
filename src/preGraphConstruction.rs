// Rust translation of Velvet src/preGraphConstruction.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::kmer::{clearKmer, pushNucleotide};
#[allow(unused_imports)]
use crate::src::preGraph::{
    addPreMarker_pg, addPreNodeToPreGraph_pg, allocatePreMarkerCountSpace_pg,
    allocatePreMarkerSpace_pg, allocatePreNodeSpace_pg, createPreArc_pg, emptyPreGraph_pg,
    flipPreNode_pg, getPreNodeLength_pg, incrementNodeReferenceMarkerCount_pg,
    orientedPreNodeID_pg, preNodeCount_pg, readNextLetter_pg, sequenceCount_pg,
};
#[allow(unused_imports)]
use crate::src::roadMap::{
    destroyRoadMapArray, getAnnotSequenceID, getAnnotationCount, getAnnotationInArray,
    getAnnotationLength, getFinish, getFinishID, getNextAnnotation, getPosition, getRoadMapInArray,
    getStart, getStartID, incrementAnnotationCoordinates, setFinishID, setStartID,
};
#[allow(unused_imports)]
use crate::src::tightString::{getTightStringInArray, readTightString};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub type C2RustUnnamed = c_uint;

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

pub use crate::src::globals::IDnum;

use crate::src::globals::ShortLength;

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

pub type Annotation = annotation_st;

pub type RoadMap = roadmap_st;

pub type RoadMapArray = roadMapArray_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct insertionMarker_st {
    pub annot: *mut Annotation,
    pub isStart: boolean,
}

pub type InsertionMarker = insertionMarker_st;

pub type PreMarker = preMarker_st;

pub type PreArcI = ArrayIdx;

pub type PreGraph = preGraph_st;

pub const EOF: c_int = -(1);

pub const ADENINE: c_int = 0;

pub const CYTOSINE: c_int = 1;

pub const GUANINE: c_int = 2;

pub const THYMINE: c_int = 3;

#[cfg(feature = "openmp")]
pub static mut annotationOffset: *mut Coordinate =
    ::core::ptr::null::<Coordinate>() as *mut Coordinate;

#[cfg(feature = "openmp")]
static mut nodeLocks: *mut omp_lock_t = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;

#[cfg(feature = "openmp")]
unsafe fn createNodeLocks(mut preGraph: *mut PreGraph) {
    let mut nbNodes: IDnum = 0;
    let mut nodeIndex: IDnum = 0;
    nbNodes = preNodeCount_pg(preGraph) + 1 as IDnum;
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
unsafe fn lockNode(mut preNodeID: IDnum) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    omp_set_lock(nodeLocks.offset(preNodeID as isize));
}

#[cfg(feature = "openmp")]
unsafe fn unLockNode(mut preNodeID: IDnum) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    omp_unset_lock(nodeLocks.offset(preNodeID as isize));
}

#[cfg(feature = "openmp")]
unsafe fn lockTwoNodes(mut preNodeID: IDnum, mut preNode2ID: IDnum) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    if preNode2ID < 0 as IDnum {
        preNode2ID = -preNode2ID;
    }
    if preNodeID == preNode2ID {
        omp_set_lock(nodeLocks.offset(preNodeID as isize));
    } else if preNodeID < preNode2ID {
        omp_set_lock(nodeLocks.offset(preNodeID as isize));
        omp_set_lock(nodeLocks.offset(preNode2ID as isize));
    } else {
        omp_set_lock(nodeLocks.offset(preNode2ID as isize));
        omp_set_lock(nodeLocks.offset(preNodeID as isize));
    };
}

#[cfg(feature = "openmp")]
unsafe fn unLockTwoNodes(mut preNodeID: IDnum, mut preNode2ID: IDnum) {
    if preNodeID < 0 as IDnum {
        preNodeID = -preNodeID;
    }
    if preNode2ID < 0 as IDnum {
        preNode2ID = -preNode2ID;
    }
    omp_unset_lock(nodeLocks.offset(preNodeID as isize));
    if preNodeID != preNode2ID {
        omp_unset_lock(nodeLocks.offset(preNode2ID as isize));
    }
}

#[cold]
unsafe fn corruptRoadMap(mut sequenceIndex: IDnum) -> ! {
    exitErrorf!(
        EXIT_FAILURE,
        0,
        c"Roadmaps file is corrupt or does not match the sequences (ROADMAP %li).".as_ptr(),
        sequenceIndex as c_long,
    );
}

/// Everything below indexes arrays with what the Roadmaps file says.
unsafe fn checkRoadMapHeader(mut rdmaps: *mut RoadMapArray, mut seqReadInfo: *mut SequencesReader) {
    if (*rdmaps).WORDLENGTH < 1
        || (*rdmaps).WORDLENGTH > crate::src::globals::MAXKMERLENGTH
        || (*rdmaps).length < 0 as IDnum
        || (*rdmaps).referenceCount < 0 as IDnum
        || (*rdmaps).referenceCount > (*rdmaps).length
    {
        exitErrorf!(
            EXIT_FAILURE,
            0,
            c"Roadmaps file has a corrupt header.".as_ptr()
        );
    }
    if (*seqReadInfo).m_bIsBinary != 0 && (*(*seqReadInfo).m_sequences).readCount < (*rdmaps).length
    {
        exitErrorf!(
            EXIT_FAILURE,
            0,
            c"Roadmaps file describes more sequences than there are.".as_ptr(),
        );
    }
}

/// A reverse match runs down to coordinate -1 and is about to be shifted by one.
unsafe fn annotationIsValid(mut annot: *mut Annotation, mut sequenceCounter: IDnum) -> bool {
    let sequenceID: IDnum = getAnnotSequenceID(annot);
    let start: Coordinate = getStart(annot);
    let finish: Coordinate = getFinish(annot);
    let length: Coordinate = getAnnotationLength(annot);
    if length <= 0 as Coordinate {
        return false;
    }
    if sequenceID > 0 as IDnum {
        sequenceID <= sequenceCounter && start >= 0 as Coordinate && finish - start == length
    } else {
        sequenceID != 0 as IDnum
            && sequenceID >= -sequenceCounter
            && finish >= -1 as Coordinate
            && start - finish == length
            && start < ShortLength::MAX as Coordinate
    }
}

pub unsafe fn getInsertionMarkerPosition(mut marker: *mut InsertionMarker) -> Coordinate {
    if (*marker).isStart != 0 {
        return getStart((*marker).annot);
    } else {
        return getFinish((*marker).annot);
    };
}

pub unsafe extern "C" fn compareInsertionMarkers(
    mut A: *const c_void,
    mut B: *const c_void,
) -> c_int {
    let mut Apos: Coordinate = getInsertionMarkerPosition(A as *mut InsertionMarker);
    let mut Bpos: Coordinate = getInsertionMarkerPosition(B as *mut InsertionMarker);
    if Apos < Bpos {
        return -(1);
    } else if Apos == Bpos {
        return 0;
    } else {
        return 1;
    };
}

#[cfg(not(feature = "openmp"))]
unsafe fn orderInsertionMarkers(
    mut insMarkers: *mut *mut InsertionMarker,
    mut markerCounters: *mut IDnum,
    mut rdmaps: *mut RoadMapArray,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut sequenceCounter: IDnum = (*rdmaps).length;
    velvetLog!(c"Ordering insertion markers\n".as_ptr());
    sequenceIndex = 1 as IDnum;
    while sequenceIndex <= sequenceCounter {
        qsort(
            *insMarkers.offset(sequenceIndex as isize) as *mut InsertionMarker,
            *markerCounters.offset(sequenceIndex as isize) as size_t,
            compareInsertionMarkers,
        );
        sequenceIndex += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe fn orderInsertionMarkers(
    mut insMarkers: *mut *mut InsertionMarker,
    mut markerCounters: *mut IDnum,
    mut rdmaps: *mut RoadMapArray,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut sequenceCounter: IDnum = (*rdmaps).length;
    velvetLog!(c"Ordering insertion markers\n".as_ptr());
    crate::omp::for_each(
        1 as IDnum,
        (i64::from(sequenceCounter) - i64::from(1 as IDnum) + 1).max(0),
        1,
        0 as u32,
        |sequenceIndex| {
            qsort(
                *insMarkers.offset(sequenceIndex as isize) as *mut InsertionMarker,
                *markerCounters.offset(sequenceIndex as isize) as size_t,
                compareInsertionMarkers,
            );
        },
    );
}

unsafe fn setInsertionMarkers(
    mut rdmaps: *mut RoadMapArray,
    mut markerCounters: *mut IDnum,
    mut veryLastMarker: *mut *mut InsertionMarker,
    mut insertionMarkers: *mut *mut InsertionMarker,
) {
    let mut sequenceCounter: IDnum = (*rdmaps).length;
    let mut sequenceIndex: IDnum = 0;
    let mut sequenceIndex2: IDnum = 0;
    let mut totalCount: Coordinate = 0 as Coordinate;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    let mut nextMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut newMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut annotIndex: IDnum = 0;
    let mut lastAnnotIndex: IDnum = 0;
    let mut insMarkers: *mut *mut InsertionMarker = callocOrExit3(
        ((*rdmaps).length + 1 as IDnum) as size_t,
        size_of::<*mut InsertionMarker>() as size_t,
        c"InsertionMarker *".as_ptr(),
    ) as *mut *mut InsertionMarker;
    sequenceIndex = 1 as IDnum;
    while sequenceIndex < sequenceCounter + 1 as IDnum {
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        lastAnnotIndex = getAnnotationCount(rdmap);
        if lastAnnotIndex < 0 as IDnum {
            corruptRoadMap(sequenceIndex);
        }
        annotIndex = 0 as IDnum;
        while annotIndex < lastAnnotIndex {
            if !annotationIsValid(annot, sequenceCounter) {
                corruptRoadMap(sequenceIndex);
            }
            if getAnnotSequenceID(annot) > 0 as IDnum {
                let ref mut fresh6 = *markerCounters.offset(getAnnotSequenceID(annot) as isize);
                *fresh6 = (*fresh6 as IDnum + 2 as IDnum) as IDnum;
            } else {
                let ref mut fresh7 = *markerCounters.offset(-getAnnotSequenceID(annot) as isize);
                *fresh7 = (*fresh7 as IDnum + 2 as IDnum) as IDnum;
            }
            totalCount = (totalCount as c_long + 2 as c_long) as Coordinate;
            annot = getNextAnnotation(annot);
            annotIndex += 1;
        }
        sequenceIndex += 1;
    }
    *insertionMarkers = callocOrExit3(
        totalCount as size_t,
        size_of::<InsertionMarker>() as size_t,
        c"InsertionMarker".as_ptr(),
    ) as *mut InsertionMarker;
    *veryLastMarker = (*insertionMarkers).offset(totalCount as isize);
    nextMarker = *insertionMarkers;
    sequenceIndex = 1 as IDnum;
    while sequenceIndex < sequenceCounter + 1 as IDnum {
        let ref mut fresh8 = *insMarkers.offset(sequenceIndex as isize);
        *fresh8 = nextMarker;
        nextMarker = nextMarker.offset(*markerCounters.offset(sequenceIndex as isize) as isize);
        *markerCounters.offset(sequenceIndex as isize) = 0 as IDnum;
        sequenceIndex += 1;
    }
    annot = (*rdmaps).annotations;
    sequenceIndex = 1 as IDnum;
    while sequenceIndex < sequenceCounter + 1 as IDnum {
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        lastAnnotIndex = getAnnotationCount(rdmap);
        annotIndex = 0 as IDnum;
        while annotIndex < lastAnnotIndex {
            sequenceIndex2 = getAnnotSequenceID(annot);
            if sequenceIndex2 > 0 as IDnum {
                let ref mut fresh9 = *markerCounters.offset(sequenceIndex2 as isize);
                let fresh10 = *fresh9;
                *fresh9 = *fresh9 + 1;
                newMarker = (*insMarkers.offset(sequenceIndex2 as isize)).offset(fresh10 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = true_0 as boolean;
                let ref mut fresh11 = *markerCounters.offset(sequenceIndex2 as isize);
                let fresh12 = *fresh11;
                *fresh11 = *fresh11 + 1;
                newMarker = (*insMarkers.offset(sequenceIndex2 as isize)).offset(fresh12 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = false_0 as boolean;
            } else {
                incrementAnnotationCoordinates(annot);
                let ref mut fresh13 = *markerCounters.offset(-sequenceIndex2 as isize);
                let fresh14 = *fresh13;
                *fresh13 = *fresh13 + 1;
                newMarker = (*insMarkers.offset(-sequenceIndex2 as isize)).offset(fresh14 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = true_0 as boolean;
                let ref mut fresh15 = *markerCounters.offset(-sequenceIndex2 as isize);
                let fresh16 = *fresh15;
                *fresh15 = *fresh15 + 1;
                newMarker = (*insMarkers.offset(-sequenceIndex2 as isize)).offset(fresh16 as isize);
                (*newMarker).annot = annot;
                (*newMarker).isStart = false_0 as boolean;
            }
            annot = getNextAnnotation(annot);
            annotIndex += 1;
        }
        sequenceIndex += 1;
    }
    orderInsertionMarkers(insMarkers, markerCounters, rdmaps);
    free(insMarkers as *mut c_void);
}

unsafe fn countPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut markerCounters: *mut IDnum,
    mut insertionMarkers: *mut InsertionMarker,
    mut veryLastMarker: *mut InsertionMarker,
) {
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    let mut currentMarker: *mut InsertionMarker = insertionMarkers;
    let mut markerIndex: IDnum = 0;
    let mut lastMarkerIndex: IDnum = 0;
    let mut sequenceIndex: IDnum = 0;
    let mut currentPosition: Coordinate = 0;
    let mut nextStop: Coordinate = 0;
    let mut preNodeCounter: Coordinate = 0 as Coordinate;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut annotIndex: IDnum = 0;
    let mut lastAnnotIndex: IDnum = 0;
    sequenceIndex = 1 as IDnum;
    while sequenceIndex <= sequenceCount_pg(preGraph) {
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        markerIndex = 0 as IDnum;
        lastMarkerIndex = *markerCounters.offset(sequenceIndex as isize);
        currentPosition = 0 as Coordinate;
        while annotIndex < lastAnnotIndex {
            if markerIndex == lastMarkerIndex
                || getPosition(annot) <= getInsertionMarkerPosition(currentMarker)
            {
                nextStop = getPosition(annot);
            } else {
                nextStop = getInsertionMarkerPosition(currentMarker);
            }
            if currentPosition != nextStop {
                if nextStop < currentPosition {
                    corruptRoadMap(sequenceIndex);
                }
                preNodeCounter += 1;
                currentPosition = nextStop;
            }
            while markerIndex < lastMarkerIndex
                && getInsertionMarkerPosition(currentMarker) == currentPosition
            {
                currentMarker = currentMarker.offset(1);
                markerIndex += 1;
            }
            while annotIndex < lastAnnotIndex && getPosition(annot) == currentPosition {
                annot = getNextAnnotation(annot);
                annotIndex += 1;
            }
        }
        while markerIndex < lastMarkerIndex {
            if currentPosition == getInsertionMarkerPosition(currentMarker) {
                currentMarker = currentMarker.offset(1);
                markerIndex += 1;
            } else {
                preNodeCounter += 1;
                currentPosition = getInsertionMarkerPosition(currentMarker);
            }
        }
        sequenceIndex += 1;
    }
    if preNodeCounter >= IDnum::MAX as Coordinate {
        exitErrorf!(
            EXIT_FAILURE,
            0,
            c"Too many preNodes (%lli): recompile Velvet with the big-assembly feature.".as_ptr(),
            preNodeCounter as c_longlong,
        );
    }
    allocatePreNodeSpace_pg(preGraph, preNodeCounter as IDnum);
}

unsafe fn convertInsertionMarkers(
    mut insertionMarkers: *mut InsertionMarker,
    mut veryLastMarker: *mut InsertionMarker,
    mut chains: *mut IDnum,
) {
    let mut marker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut annot: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
    marker = insertionMarkers;
    while marker != veryLastMarker {
        annot = (*marker).annot;
        if getAnnotSequenceID(annot) > 0 as IDnum {
            if (*marker).isStart != 0 {
                if getStartID(annot) == 0 as IDnum {
                    setStartID(annot, *chains.offset(getAnnotSequenceID(annot) as isize));
                } else {
                    setStartID(annot, getStartID(annot) + 1 as IDnum);
                }
            }
        } else if (*marker).isStart != 0 {
            setStartID(annot, -getStartID(annot));
        } else if getFinishID(annot) == 0 as IDnum {
            setFinishID(annot, -*chains.offset(-getAnnotSequenceID(annot) as isize));
        } else {
            setFinishID(annot, -getFinishID(annot) - 1 as IDnum);
        }
        marker = marker.offset(1);
    }
    free(insertionMarkers as *mut c_void);
}

unsafe fn convertMarker(mut marker: *mut InsertionMarker, mut nodeID: IDnum) {
    if (*marker).isStart != 0 {
        setStartID((*marker).annot, nodeID);
    } else {
        setFinishID((*marker).annot, nodeID);
    };
}

unsafe fn createPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut markerCounters: *mut IDnum,
    mut insertionMarkers: *mut InsertionMarker,
    mut veryLastMarker: *mut InsertionMarker,
    mut chains: *mut IDnum,
    mut seqReadInfo: *mut SequencesReader,
    mut WORDLENGTH: c_int,
) {
    let mut sequenceFilename: *mut c_char = (*seqReadInfo).m_seqFilename;
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    let mut latestPreNodeID: IDnum = 0;
    let mut currentMarker: *mut InsertionMarker = insertionMarkers;
    let mut sequenceIndex: IDnum = 0;
    let mut currentPosition: Coordinate = 0;
    let mut nextStop: Coordinate = 0;
    let mut preNodeCounter: IDnum = 1 as IDnum;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: [c_char; 50000] = [0; 50000];
    let mut lineLength: c_int = 50000;
    let mut readIndex: Coordinate = 0;
    let mut tooShort: boolean = 0;
    let mut initialKmer: Kmer = Kmer::ZERO;
    let mut c: c_int = 0;
    // Letters left in a binary sequence.
    let mut remaining: Coordinate = 0;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut annotIndex: IDnum = 0;
    let mut lastAnnotIndex: IDnum = 0;
    let mut markerIndex: IDnum = 0;
    let mut lastMarkerIndex: IDnum = 0;
    let mut category: c_short = 0;
    let mut previousCategory: c_short = 0;
    let mut secondInPair: boolean = false_0 as boolean;
    if (*seqReadInfo).m_bIsBinary == 0 {
        file = fopen(sequenceFilename, c"r".as_ptr());
        if file.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not read %s".as_ptr(),
                sequenceFilename,
            );
        }
        if sequenceCount_pg(preGraph) > 0 as IDnum
            && fgets(&raw mut line as *mut c_char, lineLength, file).is_null()
        {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"%s incomplete.".as_ptr(),
                sequenceFilename,
            );
        }
        (*seqReadInfo).m_pFile = file;
    }
    sequenceIndex = 1 as IDnum;
    while sequenceIndex <= sequenceCount_pg(preGraph) {
        if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Sequence %li / %li\n".as_ptr(),
                sequenceIndex as c_long,
                sequenceCount_pg(preGraph) as c_long,
            );
        }
        if (*seqReadInfo).m_bIsBinary == 0 {
            while line[0 as usize] as c_int != '>' as i32 {
                if fgets(&raw mut line as *mut c_char, lineLength, file).is_null() {
                    exitErrorf!(
                        EXIT_FAILURE,
                        false_0 as boolean,
                        c"%s incomplete.".as_ptr(),
                        sequenceFilename,
                    );
                }
            }
        }
        if (*rdmaps).double_strand == 0 {
            // The same rule as in computeSecondInPair
            previousCategory = category;
            category = 0;
            if (*seqReadInfo).m_bIsBinary != 0 {
                category = *(*(*seqReadInfo).m_sequences)
                    .categories
                    .offset((sequenceIndex - 1 as IDnum) as isize)
                    as c_short;
            } else {
                sscanf!(
                    &raw mut line as *mut c_char,
                    c"%*[^\t]\t%*[^\t]\t%hd".as_ptr(),
                    &raw mut category,
                );
            }
            secondInPair =
                (category & 1 != 0 && category == previousCategory && secondInPair == 0) as boolean;
        }
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        markerIndex = 0 as IDnum;
        lastMarkerIndex = *markerCounters.offset(sequenceIndex as isize);
        currentPosition = 0 as Coordinate;
        tooShort = false_0 as boolean;
        clearKmer(&raw mut initialKmer);
        let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
        let mut strString: *mut c_char = ::core::ptr::null_mut::<c_char>();
        if (*seqReadInfo).m_bIsBinary != 0 {
            tString = getTightStringInArray(
                (*(*seqReadInfo).m_sequences).tSequences,
                sequenceIndex - 1 as IDnum,
            );
            strString = readTightString(tString);
        }
        readIndex = 0 as Coordinate;
        while readIndex < (WORDLENGTH - 1) as Coordinate {
            if (*seqReadInfo).m_bIsBinary != 0 {
                if readIndex >= (*tString).length as Coordinate {
                    tooShort = true_0 as boolean;
                    break;
                } else {
                    c = *strString.offset(readIndex as isize) as c_int;
                }
            } else {
                c = getc(file);
                while c == '\n' as i32 || c == '\r' as i32 {
                    c = getc(file);
                }
                if c == '>' as i32 || c == 'M' as i32 || c == EOF {
                    ungetc(c, file);
                    tooShort = true_0 as boolean;
                    break;
                }
            }
            match c {
                65 | 78 => {
                    pushNucleotide(&raw mut initialKmer, ADENINE as Nucleotide);
                }
                67 => {
                    pushNucleotide(&raw mut initialKmer, CYTOSINE as Nucleotide);
                }
                71 => {
                    pushNucleotide(&raw mut initialKmer, GUANINE as Nucleotide);
                }
                84 => {
                    pushNucleotide(&raw mut initialKmer, THYMINE as Nucleotide);
                }
                _ => {
                    velvetLog!(
                        c"Irregular sequence file: are you sure your Sequence and Roadmap file come from the same source?\n".as_ptr(),
                    );
                    abort();
                }
            }
            readIndex += 1;
        }
        if tooShort != 0 {
            if lastAnnotIndex != 0 as IDnum || lastMarkerIndex != 0 as IDnum {
                corruptRoadMap(sequenceIndex);
            }
            *chains.offset(sequenceIndex as isize) = preNodeCounter;
            if (*seqReadInfo).m_bIsBinary != 0 {
                free(strString as *mut c_void);
            } else if fgets(&raw mut line as *mut c_char, lineLength, file).is_null()
                && sequenceIndex < sequenceCount_pg(preGraph)
            {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"%s incomplete.".as_ptr(),
                    sequenceFilename,
                );
            }
        } else {
            let mut currString: *mut c_char = ::core::ptr::null_mut::<c_char>();
            if (*seqReadInfo).m_bIsBinary != 0 {
                currString = strString.offset(readIndex as isize) as *mut c_char;
                remaining = (*tString).length as Coordinate - readIndex;
                (*seqReadInfo).m_ppCurrString = &raw mut currString;
            }
            latestPreNodeID = 0 as IDnum;
            while annotIndex < lastAnnotIndex {
                if markerIndex == lastMarkerIndex
                    || getPosition(annot) <= getInsertionMarkerPosition(currentMarker)
                {
                    nextStop = getPosition(annot);
                } else {
                    nextStop = getInsertionMarkerPosition(currentMarker);
                }
                if currentPosition != nextStop {
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        remaining -= nextStop - currentPosition;
                        if remaining < 0 as Coordinate {
                            corruptRoadMap(sequenceIndex);
                        }
                    }
                    addPreNodeToPreGraph_pg(
                        preGraph,
                        currentPosition,
                        nextStop,
                        seqReadInfo,
                        &raw mut initialKmer,
                        preNodeCounter,
                    );
                    if latestPreNodeID == 0 as IDnum {
                        *chains.offset(sequenceIndex as isize) = preNodeCounter;
                    }
                    let fresh17 = preNodeCounter;
                    preNodeCounter = preNodeCounter + 1;
                    latestPreNodeID = fresh17;
                    currentPosition = nextStop;
                }
                while markerIndex < lastMarkerIndex
                    && getInsertionMarkerPosition(currentMarker) == nextStop
                {
                    convertMarker(currentMarker, latestPreNodeID);
                    currentMarker = currentMarker.offset(1);
                    markerIndex += 1;
                }
                while annotIndex < lastAnnotIndex && getPosition(annot) == nextStop {
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        remaining -= getAnnotationLength(annot);
                        if remaining < 0 as Coordinate {
                            corruptRoadMap(sequenceIndex);
                        }
                    }
                    readIndex = 0 as Coordinate;
                    while readIndex < getAnnotationLength(annot) {
                        if (*seqReadInfo).m_bIsBinary != 0 {
                            c = *currString as c_int;
                            currString = currString.offset(1 as isize);
                        } else {
                            c = readNextLetter_pg(file);
                        }
                        match c {
                            65 | 78 => {
                                pushNucleotide(&raw mut initialKmer, ADENINE as Nucleotide);
                            }
                            67 => {
                                pushNucleotide(&raw mut initialKmer, CYTOSINE as Nucleotide);
                            }
                            71 => {
                                pushNucleotide(&raw mut initialKmer, GUANINE as Nucleotide);
                            }
                            84 => {
                                pushNucleotide(&raw mut initialKmer, THYMINE as Nucleotide);
                            }
                            _ => {
                                velvetLog!(
                                    c"Irregular sequence file: are you sure your Sequence and Roadmap file come from the same source?\n".as_ptr(),
                                );
                                crate::src::globals::exit_debug(1);
                            }
                        }
                        readIndex += 1;
                    }
                    annot = getNextAnnotation(annot);
                    annotIndex += 1;
                }
            }
            while markerIndex < lastMarkerIndex {
                if currentPosition == getInsertionMarkerPosition(currentMarker) {
                    convertMarker(currentMarker, latestPreNodeID);
                    currentMarker = currentMarker.offset(1);
                    markerIndex += 1;
                } else {
                    nextStop = getInsertionMarkerPosition(currentMarker);
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        remaining -= nextStop - currentPosition;
                        if remaining < 0 as Coordinate {
                            corruptRoadMap(sequenceIndex);
                        }
                    }
                    addPreNodeToPreGraph_pg(
                        preGraph,
                        currentPosition,
                        nextStop,
                        seqReadInfo,
                        &raw mut initialKmer,
                        preNodeCounter,
                    );
                    if latestPreNodeID == 0 as IDnum {
                        *chains.offset(sequenceIndex as isize) = preNodeCounter;
                    }
                    let fresh18 = preNodeCounter;
                    preNodeCounter = preNodeCounter + 1;
                    latestPreNodeID = fresh18;
                    currentPosition = getInsertionMarkerPosition(currentMarker);
                }
            }
            if (*seqReadInfo).m_bIsBinary != 0 {
                free(strString as *mut c_void);
            } else if fgets(&raw mut line as *mut c_char, lineLength, file).is_null()
                && sequenceIndex < sequenceCount_pg(preGraph)
            {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"%s incomplete.".as_ptr(),
                    sequenceFilename,
                );
            }
            if latestPreNodeID == 0 as IDnum {
                *chains.offset(sequenceIndex as isize) = preNodeCounter;
            }
            if secondInPair != 0 {
                latestPreNodeID = *chains.offset(sequenceIndex as isize);
                while latestPreNodeID < preNodeCounter {
                    flipPreNode_pg(latestPreNodeID, preGraph);
                    latestPreNodeID += 1;
                }
            }
        }
        sequenceIndex += 1;
    }
    free(markerCounters as *mut c_void);
    if (*seqReadInfo).m_bIsBinary == 0 {
        fclose(file);
    }
}

#[cfg(not(feature = "openmp"))]
unsafe fn connectPreNodeToTheNext(
    mut currentPreNodeID: *mut IDnum,
    mut nextPreNodeID: IDnum,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut isReference: boolean,
    mut preGraph: *mut PreGraph,
) {
    if nextPreNodeID == 0 as IDnum {
        return;
    }
    if isReference != 0 {
        incrementNodeReferenceMarkerCount_pg(preGraph, nextPreNodeID);
    }
    if isReference == 0 && *currentPreNodeID != 0 as IDnum {
        createPreArc_pg(
            orientedPreNodeID_pg(*currentPreNodeID, preGraph),
            orientedPreNodeID_pg(nextPreNodeID, preGraph),
            preGraph,
        );
    }
    *currentPreNodeID = nextPreNodeID;
    *currentPosition = (*currentPosition as c_long
        + getPreNodeLength_pg(*currentPreNodeID, preGraph) as c_long)
        as Coordinate;
}

#[cfg(feature = "openmp")]
unsafe fn connectPreNodeToTheNext(
    mut currentPreNodeID: *mut IDnum,
    mut nextPreNodeID: IDnum,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut isReference: boolean,
    mut preGraph: *mut PreGraph,
) {
    if nextPreNodeID == 0 as IDnum {
        return;
    }
    lockTwoNodes(*currentPreNodeID, nextPreNodeID);
    if isReference != 0 {
        incrementNodeReferenceMarkerCount_pg(preGraph, nextPreNodeID);
    }
    if isReference == 0 && *currentPreNodeID != 0 as IDnum {
        createPreArc_pg(
            orientedPreNodeID_pg(*currentPreNodeID, preGraph),
            orientedPreNodeID_pg(nextPreNodeID, preGraph),
            preGraph,
        );
    }
    unLockTwoNodes(*currentPreNodeID, nextPreNodeID);
    *currentPreNodeID = nextPreNodeID;
    *currentPosition = (*currentPosition as c_long
        + getPreNodeLength_pg(*currentPreNodeID, preGraph) as c_long)
        as Coordinate;
}

unsafe fn chooseNextInternalPreNode(
    mut currentPreNodeID: IDnum,
    mut sequenceIndex: IDnum,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) -> IDnum {
    if currentPreNodeID >= preNodeCount_pg(preGraph) {
        return 0 as IDnum;
    }
    if sequenceIndex >= sequenceCount_pg(preGraph) {
        return currentPreNodeID + 1 as IDnum;
    }
    if (currentPreNodeID + 1 as IDnum) < *chains.offset((sequenceIndex + 1 as IDnum) as isize) {
        return currentPreNodeID + 1 as IDnum;
    }
    return 0 as IDnum;
}

unsafe fn connectAnnotation(
    mut currentPreNodeID: *mut IDnum,
    mut annot: *mut Annotation,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut isReference: boolean,
    mut preGraph: *mut PreGraph,
) {
    let mut nextPreNodeID: IDnum = getStartID(annot);
    connectPreNodeToTheNext(
        currentPreNodeID,
        nextPreNodeID,
        currentPosition,
        sequenceIndex,
        isReference,
        preGraph,
    );
    while *currentPreNodeID != getFinishID(annot) {
        nextPreNodeID = *currentPreNodeID + 1 as IDnum;
        connectPreNodeToTheNext(
            currentPreNodeID,
            nextPreNodeID,
            currentPosition,
            sequenceIndex,
            isReference,
            preGraph,
        );
    }
}

#[cfg(not(feature = "openmp"))]
unsafe fn reConnectAnnotation(
    mut currentPreNodeID: *mut IDnum,
    mut annot: *mut Annotation,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut preGraph: *mut PreGraph,
    mut previous: *mut *mut PreMarker,
) {
    let mut nextPreNodeID: IDnum = getStartID(annot);
    *previous = addPreMarker_pg(
        preGraph,
        nextPreNodeID,
        sequenceIndex,
        currentPosition,
        *previous,
    );
    *currentPreNodeID = nextPreNodeID;
    while *currentPreNodeID != getFinishID(annot) {
        nextPreNodeID = *currentPreNodeID + 1 as IDnum;
        *previous = addPreMarker_pg(
            preGraph,
            nextPreNodeID,
            sequenceIndex,
            currentPosition,
            *previous,
        );
        *currentPreNodeID = nextPreNodeID;
    }
}

#[cfg(feature = "openmp")]
unsafe fn reConnectAnnotation(
    mut currentPreNodeID: *mut IDnum,
    mut annot: *mut Annotation,
    mut currentPosition: *mut Coordinate,
    mut sequenceIndex: IDnum,
    mut preGraph: *mut PreGraph,
    mut previous: *mut *mut PreMarker,
) {
    let mut nextPreNodeID: IDnum = getStartID(annot);
    lockNode(nextPreNodeID);
    *previous = addPreMarker_pg(
        preGraph,
        nextPreNodeID,
        sequenceIndex,
        currentPosition,
        *previous,
    );
    unLockNode(nextPreNodeID);
    *currentPreNodeID = nextPreNodeID;
    while *currentPreNodeID != getFinishID(annot) {
        nextPreNodeID = *currentPreNodeID + 1 as IDnum;
        lockNode(nextPreNodeID);
        *previous = addPreMarker_pg(
            preGraph,
            nextPreNodeID,
            sequenceIndex,
            currentPosition,
            *previous,
        );
        unLockNode(nextPreNodeID);
        *currentPreNodeID = nextPreNodeID;
    }
}

#[cfg(not(feature = "openmp"))]
unsafe fn createPreMarkers(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    sequenceIndex = 1 as IDnum;
    while sequenceIndex <= referenceCount {
        let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
        let mut currentPosition: Coordinate = 0;
        let mut currentInternalPosition: Coordinate = 0;
        let mut currentPreNodeID: IDnum = 0;
        let mut nextInternalPreNodeID: IDnum = 0;
        let mut annotIndex: IDnum = 0;
        let mut lastAnnotIndex: IDnum = 0;
        let mut previous: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
        if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Connecting %li / %li\n".as_ptr(),
                sequenceIndex as c_long,
                sequenceCount_pg(preGraph) as c_long,
            );
        }
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        nextInternalPreNodeID = chooseNextInternalPreNode(
            *chains.offset(sequenceIndex as isize) - 1 as IDnum,
            sequenceIndex,
            preGraph,
            chains,
        );
        previous = ::core::ptr::null_mut::<PreMarker>();
        currentPosition = 0 as Coordinate;
        currentInternalPosition = 0 as Coordinate;
        currentPreNodeID = 0 as IDnum;
        while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
            if annotIndex == lastAnnotIndex
                || nextInternalPreNodeID != 0 as IDnum
                    && currentInternalPosition < getPosition(annot)
            {
                previous = addPreMarker_pg(
                    preGraph,
                    nextInternalPreNodeID,
                    sequenceIndex,
                    &raw mut currentPosition,
                    previous,
                );
                currentPreNodeID = nextInternalPreNodeID;
                nextInternalPreNodeID =
                    chooseNextInternalPreNode(currentPreNodeID, sequenceIndex, preGraph, chains);
                currentInternalPosition = (currentInternalPosition as c_long
                    + getPreNodeLength_pg(currentPreNodeID, preGraph) as c_long)
                    as Coordinate;
            } else {
                reConnectAnnotation(
                    &raw mut currentPreNodeID,
                    annot,
                    &raw mut currentPosition,
                    sequenceIndex,
                    preGraph,
                    &raw mut previous,
                );
                annot = getNextAnnotation(annot);
                annotIndex += 1;
            }
        }
        sequenceIndex += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe fn createPreMarkers(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    let mut threads: c_int = omp_get_max_threads();
    if threads > 8 {
        threads = 8;
    }
    crate::omp::for_each(
        1 as IDnum,
        (i64::from(referenceCount) - i64::from(1 as IDnum) + 1).max(0),
        1,
        threads as u32,
        |sequenceIndex| {
            let mut annot: *mut Annotation = getAnnotationInArray(
                (*rdmaps).annotations,
                *annotationOffset.offset((sequenceIndex - 1 as IDnum) as isize),
            );
            let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
            let mut currentPosition: Coordinate = 0;
            let mut currentInternalPosition: Coordinate = 0;
            let mut currentPreNodeID: IDnum = 0;
            let mut nextInternalPreNodeID: IDnum = 0;
            let mut annotIndex: IDnum = 0;
            let mut lastAnnotIndex: IDnum = 0;
            let mut previous: *mut PreMarker = ::core::ptr::null_mut::<PreMarker>();
            if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog!(
                    c"Connecting %li / %li\n".as_ptr(),
                    sequenceIndex as c_long,
                    sequenceCount_pg(preGraph) as c_long,
                );
            }
            rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
            annotIndex = 0 as IDnum;
            lastAnnotIndex = getAnnotationCount(rdmap);
            nextInternalPreNodeID = chooseNextInternalPreNode(
                *chains.offset(sequenceIndex as isize) - 1 as IDnum,
                sequenceIndex,
                preGraph,
                chains,
            );
            previous = ::core::ptr::null_mut::<PreMarker>();
            currentPosition = 0 as Coordinate;
            currentInternalPosition = 0 as Coordinate;
            currentPreNodeID = 0 as IDnum;
            while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
                if annotIndex == lastAnnotIndex
                    || nextInternalPreNodeID != 0 as IDnum
                        && currentInternalPosition < getPosition(annot)
                {
                    lockNode(nextInternalPreNodeID);
                    previous = addPreMarker_pg(
                        preGraph,
                        nextInternalPreNodeID,
                        sequenceIndex,
                        &raw mut currentPosition,
                        previous,
                    );
                    unLockNode(nextInternalPreNodeID);
                    currentPreNodeID = nextInternalPreNodeID;
                    nextInternalPreNodeID = chooseNextInternalPreNode(
                        currentPreNodeID,
                        sequenceIndex,
                        preGraph,
                        chains,
                    );
                    currentInternalPosition = (currentInternalPosition as c_long
                        + getPreNodeLength_pg(currentPreNodeID, preGraph) as c_long)
                        as Coordinate;
                } else {
                    reConnectAnnotation(
                        &raw mut currentPreNodeID,
                        annot,
                        &raw mut currentPosition,
                        sequenceIndex,
                        preGraph,
                        &raw mut previous,
                    );
                    annot = getNextAnnotation(annot);
                    annotIndex += 1;
                }
            }
        },
    );
}

#[cfg(not(feature = "openmp"))]
unsafe fn connectPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    let mut annot: *mut Annotation = (*rdmaps).annotations;
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerCountSpace_pg(preGraph);
    }
    sequenceIndex = 1 as IDnum;
    while sequenceIndex <= sequenceCount_pg(preGraph) {
        let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
        let mut currentPosition: Coordinate = 0;
        let mut currentInternalPosition: Coordinate = 0;
        let mut currentPreNodeID: IDnum = 0;
        let mut nextInternalPreNodeID: IDnum = 0;
        let mut annotIndex: IDnum = 0;
        let mut lastAnnotIndex: IDnum = 0;
        let mut isReference: boolean = 0;
        if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Connecting %li / %li\n".as_ptr(),
                sequenceIndex as c_long,
                sequenceCount_pg(preGraph) as c_long,
            );
        }
        rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
        annotIndex = 0 as IDnum;
        lastAnnotIndex = getAnnotationCount(rdmap);
        nextInternalPreNodeID = chooseNextInternalPreNode(
            *chains.offset(sequenceIndex as isize) - 1 as IDnum,
            sequenceIndex,
            preGraph,
            chains,
        );
        isReference = (sequenceIndex <= referenceCount) as c_int as boolean;
        currentPosition = 0 as Coordinate;
        currentInternalPosition = 0 as Coordinate;
        currentPreNodeID = 0 as IDnum;
        while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
            if annotIndex == lastAnnotIndex
                || nextInternalPreNodeID != 0 as IDnum
                    && currentInternalPosition < getPosition(annot)
            {
                connectPreNodeToTheNext(
                    &raw mut currentPreNodeID,
                    nextInternalPreNodeID,
                    &raw mut currentPosition,
                    sequenceIndex,
                    isReference,
                    preGraph,
                );
                nextInternalPreNodeID =
                    chooseNextInternalPreNode(currentPreNodeID, sequenceIndex, preGraph, chains);
                currentInternalPosition = (currentInternalPosition as c_long
                    + getPreNodeLength_pg(currentPreNodeID, preGraph) as c_long)
                    as Coordinate;
            } else {
                connectAnnotation(
                    &raw mut currentPreNodeID,
                    annot,
                    &raw mut currentPosition,
                    sequenceIndex,
                    isReference,
                    preGraph,
                );
                annot = getNextAnnotation(annot);
                annotIndex += 1;
            }
        }
        sequenceIndex += 1;
    }
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerSpace_pg(preGraph);
        createPreMarkers(rdmaps, preGraph, chains);
    }
}

#[cfg(feature = "openmp")]
unsafe fn connectPreNodes(
    mut rdmaps: *mut RoadMapArray,
    mut preGraph: *mut PreGraph,
    mut chains: *mut IDnum,
) {
    let mut sequenceIndex: IDnum = 0;
    let mut referenceCount: IDnum = (*rdmaps).referenceCount;
    annotationOffset = mallocOrExit3(
        ((*rdmaps).length + 1 as IDnum) as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    *annotationOffset.offset(0 as isize) = 0 as Coordinate;
    sequenceIndex = 1 as IDnum;
    while sequenceIndex <= (*rdmaps).length {
        *annotationOffset.offset(sequenceIndex as isize) = *annotationOffset
            .offset((sequenceIndex - 1 as IDnum) as isize)
            + getAnnotationCount(getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum))
                as Coordinate;
        sequenceIndex += 1;
    }
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerCountSpace_pg(preGraph);
    }
    let mut threads: c_int = omp_get_max_threads();
    if threads > 8 {
        threads = 8;
    }
    crate::omp::for_each(
        1 as IDnum,
        (i64::from(sequenceCount_pg(preGraph)) - i64::from(1 as IDnum) + 1).max(0),
        1,
        threads as u32,
        |sequenceIndex| {
            let mut annot: *mut Annotation = getAnnotationInArray(
                (*rdmaps).annotations,
                *annotationOffset.offset((sequenceIndex - 1 as IDnum) as isize),
            );
            let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
            let mut currentPosition: Coordinate = 0;
            let mut currentInternalPosition: Coordinate = 0;
            let mut currentPreNodeID: IDnum = 0;
            let mut nextInternalPreNodeID: IDnum = 0;
            let mut annotIndex: IDnum = 0;
            let mut lastAnnotIndex: IDnum = 0;
            let mut isReference: boolean = 0;
            if sequenceIndex % 1000000 as IDnum == 0 as IDnum {
                velvetLog!(
                    c"Connecting %li / %li\n".as_ptr(),
                    sequenceIndex as c_long,
                    sequenceCount_pg(preGraph) as c_long,
                );
            }
            rdmap = getRoadMapInArray(rdmaps, sequenceIndex - 1 as IDnum);
            annotIndex = 0 as IDnum;
            lastAnnotIndex = getAnnotationCount(rdmap);
            nextInternalPreNodeID = chooseNextInternalPreNode(
                *chains.offset(sequenceIndex as isize) - 1 as IDnum,
                sequenceIndex,
                preGraph,
                chains,
            );
            isReference = (sequenceIndex <= referenceCount) as c_int as boolean;
            currentPosition = 0 as Coordinate;
            currentInternalPosition = 0 as Coordinate;
            currentPreNodeID = 0 as IDnum;
            while annotIndex < lastAnnotIndex || nextInternalPreNodeID != 0 as IDnum {
                if annotIndex == lastAnnotIndex
                    || nextInternalPreNodeID != 0 as IDnum
                        && currentInternalPosition < getPosition(annot)
                {
                    connectPreNodeToTheNext(
                        &raw mut currentPreNodeID,
                        nextInternalPreNodeID,
                        &raw mut currentPosition,
                        sequenceIndex,
                        isReference,
                        preGraph,
                    );
                    nextInternalPreNodeID = chooseNextInternalPreNode(
                        currentPreNodeID,
                        sequenceIndex,
                        preGraph,
                        chains,
                    );
                    currentInternalPosition = (currentInternalPosition as c_long
                        + getPreNodeLength_pg(currentPreNodeID, preGraph) as c_long)
                        as Coordinate;
                } else {
                    connectAnnotation(
                        &raw mut currentPreNodeID,
                        annot,
                        &raw mut currentPosition,
                        sequenceIndex,
                        isReference,
                        preGraph,
                    );
                    annot = getNextAnnotation(annot);
                    annotIndex += 1;
                }
            }
        },
    );
    if (*rdmaps).referenceCount > 0 as IDnum {
        allocatePreMarkerSpace_pg(preGraph);
        createPreMarkers(rdmaps, preGraph, chains);
    }
    free(annotationOffset as *mut c_void);
    annotationOffset = ::core::ptr::null_mut::<Coordinate>();
}

unsafe fn cleanUpMemory(
    mut preGraph: *mut PreGraph,
    mut rdmaps: *mut RoadMapArray,
    mut chains: *mut IDnum,
) {
    destroyRoadMapArray(rdmaps);
    free(chains as *mut c_void);
    free((*preGraph).flippedPreNodes as *mut c_void);
    (*preGraph).flippedPreNodes = ::core::ptr::null_mut::<c_uchar>();
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn newPreGraph_pg(
    mut rdmapArray: *mut RoadMapArray,
    mut seqReadInfo: *mut SequencesReader,
) -> *mut PreGraph {
    checkRoadMapHeader(rdmapArray, seqReadInfo);
    let mut WORDLENGTH: c_int = (*rdmapArray).WORDLENGTH;
    let mut sequenceCount: IDnum = (*rdmapArray).length;
    let mut markerCounters: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    let mut chains: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    let mut insertionMarkers: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut veryLastMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut preGraph: *mut PreGraph = emptyPreGraph_pg(
        sequenceCount,
        (*rdmapArray).referenceCount,
        (*rdmapArray).WORDLENGTH,
        (*rdmapArray).double_strand,
    );
    velvetLog!(c"Creating insertion markers\n".as_ptr());
    setInsertionMarkers(
        rdmapArray,
        markerCounters,
        &raw mut veryLastMarker,
        &raw mut insertionMarkers,
    );
    velvetLog!(c"Counting preNodes\n".as_ptr());
    countPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
    );
    velvetLog!(
        c"%li preNodes counted, creating them now\n".as_ptr(),
        preNodeCount_pg(preGraph) as c_long,
    );
    createPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
        chains,
        seqReadInfo,
        WORDLENGTH,
    );
    velvetLog!(c"Adjusting marker info...\n".as_ptr());
    convertInsertionMarkers(insertionMarkers, veryLastMarker, chains);
    velvetLog!(c"Connecting preNodes\n".as_ptr());
    connectPreNodes(rdmapArray, preGraph, chains);
    velvetLog!(c"Cleaning up memory\n".as_ptr());
    cleanUpMemory(preGraph, rdmapArray, chains);
    velvetLog!(c"Done creating preGraph\n".as_ptr());
    return preGraph;
}

#[cfg(feature = "openmp")]
pub unsafe fn newPreGraph_pg(
    mut rdmapArray: *mut RoadMapArray,
    mut seqReadInfo: *mut SequencesReader,
) -> *mut PreGraph {
    checkRoadMapHeader(rdmapArray, seqReadInfo);
    let mut WORDLENGTH: c_int = (*rdmapArray).WORDLENGTH;
    let mut sequenceCount: IDnum = (*rdmapArray).length;
    let mut markerCounters: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    let mut chains: *mut IDnum = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    let mut insertionMarkers: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut veryLastMarker: *mut InsertionMarker = ::core::ptr::null_mut::<InsertionMarker>();
    let mut preGraph: *mut PreGraph = emptyPreGraph_pg(
        sequenceCount,
        (*rdmapArray).referenceCount,
        (*rdmapArray).WORDLENGTH,
        (*rdmapArray).double_strand,
    );
    velvetLog!(c"Creating insertion markers\n".as_ptr());
    setInsertionMarkers(
        rdmapArray,
        markerCounters,
        &raw mut veryLastMarker,
        &raw mut insertionMarkers,
    );
    velvetLog!(c"Counting preNodes\n".as_ptr());
    countPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
    );
    velvetLog!(
        c"%li preNodes counted, creating them now\n".as_ptr(),
        preNodeCount_pg(preGraph) as c_long,
    );
    createPreNodes(
        rdmapArray,
        preGraph,
        markerCounters,
        insertionMarkers,
        veryLastMarker,
        chains,
        seqReadInfo,
        WORDLENGTH,
    );
    velvetLog!(c"Adjusting marker info...\n".as_ptr());
    convertInsertionMarkers(insertionMarkers, veryLastMarker, chains);
    createNodeLocks(preGraph);
    velvetLog!(c"Connecting preNodes\n".as_ptr());
    connectPreNodes(rdmapArray, preGraph, chains);
    velvetLog!(c"Cleaning up memory\n".as_ptr());
    cleanUpMemory(preGraph, rdmapArray, chains);
    free(nodeLocks as *mut c_void);
    nodeLocks = ::core::ptr::null_mut::<omp_lock_t>();
    velvetLog!(c"Done creating preGraph\n".as_ptr());
    return preGraph;
}

pub use crate::src::graphReConstruction::roadMapArray_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::preGraph::preGraph_st;
pub use crate::src::preGraph::preMarker_st;
pub use crate::src::roadMap::annotation_st;
pub use crate::src::roadMap::roadmap_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    #[cfg(feature = "openmp")]
    {
        annotationOffset = ::core::ptr::null::<Coordinate>() as *mut Coordinate;
    }
    #[cfg(feature = "openmp")]
    {
        nodeLocks = ::core::ptr::null::<omp_lock_t>() as *mut omp_lock_t;
    }
}
