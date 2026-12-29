// Rust translation of Velvet src/splayTable.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::binarySequences::{
    advanceCnySeqCurrentRead, getCnySeqNucl, openCnySeqForRead, readCnySeqUint32,
    resetCnySeqCurrentRead,
};
#[allow(unused_imports)]
use crate::src::kmer::{clearKmer, compareKmers, pushNucleotide, reversePushNucleotide};
#[allow(unused_imports)]
use crate::src::kmerOccurenceTable::{
    allocateKmerOccurences, destroyKmerOccurenceTable, findKmerInKmerOccurenceTable,
    getKmerOccurenceNodeID, getKmerOccurencePosition, getNextKmerOccurence, newKmerOccurenceTable,
    recordKmerOccurence, sortKmerOccurenceTable,
};
#[allow(unused_imports)]
use crate::src::readSet::{convertSequences, isCreateBinary, isSecondInPair};
#[allow(unused_imports)]
use crate::src::recycleBin::{allocatePointer, destroyRecycleBin, newRecycleBin};
#[cfg(feature = "openmp")]
#[allow(unused_imports)]
use crate::src::splay::initSplayTreeMemory;
#[allow(unused_imports)]
use crate::src::splay::{destroyAllSplayTrees, findOrInsertOccurenceInSplayTree};
#[allow(unused_imports)]
use crate::src::tightString::{getLength, getNucleotide, getTightStringInArray};
#[allow(unused_imports)]
use crate::src::utility::{
    appendStringBuffer, callocOrExit3, destroyStringBuffer, mallocOrExit3, newStringBuffer,
    reallocOrExit4, resetStringBuffer,
};

pub use crate::src::globals::boolean;

pub use crate::src::globals::Nucleotide;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub use crate::src::kmer_h::{kmer_st, Kmer};

pub use crate::src::globals::KmerKey;

pub type Codon = c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;

pub type SequencesReader = sequencesReader_st;

pub type KmerOccurence = kmerOccurence_st;

pub type KmerOccurenceTable = kmerOccurenceTable_st;

#[cfg(not(feature = "openmp"))]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct splayTable_st {
    pub table: *mut *mut SplayTree,
    pub kmerOccurenceTable: *mut KmerOccurenceTable,
    pub WORDLENGTH: c_int,
    pub double_strand: boolean,
}

#[cfg(feature = "openmp")]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct splayTable_st {
    pub table: *mut *mut SplayTree,
    pub tableLocks: *mut omp_lock_t,
    pub kmerOccurenceTable: *mut KmerOccurenceTable,
    pub WORDLENGTH: c_int,
    pub double_strand: boolean,
}

use crate::src::roadMap::{RoadMapArray, RoadMapCollector};

pub type SplayTree = splayNode_st;

pub type SplayTable = splayTable_st;

pub type Mask = mask_st;

pub use crate::src::utility::StringBuffer;

pub type RecycleBin = recycleBin_st;

pub type RefInfo = refInfo_st;

pub const EOF: c_int = -(1);

pub const MAXLINE: c_int = 5000;

pub const REFERENCE: c_int = 2 * CATEGORIES + 2;

static mut maskMemory: *mut RecycleBin = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;

unsafe fn allocateMask() -> *mut Mask {
    if maskMemory.is_null() {
        maskMemory = newRecycleBin(size_of::<Mask>() as size_t, 10000);
    }
    return allocatePointer(maskMemory) as *mut Mask;
}

unsafe fn newMask(mut position: Coordinate) -> *mut Mask {
    let mut mask: *mut Mask = allocateMask();
    (*mask).start = position;
    (*mask).finish = position;
    (*mask).next = ::core::ptr::null_mut::<Mask>();
    return mask;
}

pub static debug: boolean = false_0 as boolean;

pub const HASH_BUCKETS_NB: c_int = 16777216;

#[cfg(feature = "openmp")]
pub const NB_PUSH: c_int = 32;

#[cfg(not(feature = "openmp"))]
pub const BUFFER_SIZE: c_int = 1024;

#[cfg(feature = "openmp")]
pub const BUFFER_SIZE: c_int = 4096;

#[cfg(not(feature = "openmp"))]
pub static mut annotationBuffer: *mut StringBuffer =
    ::core::ptr::null::<StringBuffer>() as *mut StringBuffer;

#[cfg(feature = "openmp")]
static mut annotationBuffer: *mut *mut StringBuffer =
    ::core::ptr::null::<*mut StringBuffer>() as *mut *mut StringBuffer;

#[cfg(feature = "openmp")]
static mut annotationBufferW: *mut *mut StringBuffer =
    ::core::ptr::null::<*mut StringBuffer>() as *mut *mut StringBuffer;

#[cfg(feature = "openmp")]
static mut nbPush: *mut c_int = ::core::ptr::null::<c_int>() as *mut c_int;

#[cfg(feature = "openmp")]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "openmp")]
static PRODUCING: AtomicBool = AtomicBool::new(true);

#[cfg(feature = "openmp")]
static mut annotationReady: *mut AtomicBool = std::ptr::null_mut();

#[cfg(feature = "openmp")]
unsafe fn initAnnotationBuffers() {
    let mut n: c_int = 0;
    let mut i: c_int = 0;
    n = omp_get_max_threads();
    annotationReady = callocOrExit3(
        n as size_t,
        std::mem::size_of::<AtomicBool>(),
        c"annotation readiness".as_ptr(),
    )
    .cast();
    annotationBuffer = callocOrExit3(
        n as size_t,
        size_of::<*mut StringBuffer>() as size_t,
        c"StringBuffer*".as_ptr(),
    ) as *mut *mut StringBuffer;
    annotationBufferW = callocOrExit3(
        n as size_t,
        size_of::<*mut StringBuffer>() as size_t,
        c"StringBuffer*".as_ptr(),
    ) as *mut *mut StringBuffer;
    nbPush =
        callocOrExit3(n as size_t, size_of::<c_int>() as size_t, c"int".as_ptr()) as *mut c_int;
    i = 0;
    while i < n {
        let ref mut fresh6 = *annotationBuffer.offset(i as isize);
        *fresh6 = newStringBuffer(BUFFER_SIZE as size_t);
        let ref mut fresh7 = *annotationBufferW.offset(i as isize);
        *fresh7 = newStringBuffer(BUFFER_SIZE as size_t);
        i += 1;
    }
}

#[cfg(feature = "openmp")]
unsafe fn destroyAnnotationBuffers() {
    let mut n: c_int = 0;
    let mut i: c_int = 0;
    n = omp_get_max_threads();
    i = 0;
    while i < n {
        destroyStringBuffer(*annotationBuffer.offset(i as isize), 1 as boolean);
        destroyStringBuffer(*annotationBufferW.offset(i as isize), 1 as boolean);
        i += 1;
    }
    free(annotationBuffer as *mut c_void);
    free(annotationBufferW as *mut c_void);
    free(nbPush as *mut c_void);
    free(annotationReady.cast());
    annotationReady = std::ptr::null_mut();
    annotationBuffer = ::core::ptr::null_mut::<*mut StringBuffer>();
    annotationBufferW = ::core::ptr::null_mut::<*mut StringBuffer>();
    nbPush = ::core::ptr::null_mut::<c_int>();
}

#[cfg(feature = "openmp")]
unsafe fn pushBufferCommit(mut thread: c_int) {
    let slot = thread as usize;
    let ready = &*annotationReady.add(slot);
    let mut spins = 0;
    while ready.load(Ordering::Acquire) {
        crate::omp::pause(&mut spins);
    }
    std::ptr::swap(annotationBuffer.add(slot), annotationBufferW.add(slot));
    ready.store(true, Ordering::Release);
}

#[cfg(feature = "openmp")]
unsafe fn pushBuffer(mut thread: c_int) {
    let ref mut fresh10 = *nbPush.offset(thread as isize);
    *fresh10 += 1;
    if *fresh10 == NB_PUSH {
        *nbPush.offset(thread as isize) = 0;
        pushBufferCommit(thread);
    }
}

#[cfg(feature = "openmp")]
unsafe fn writeBuffers(mut outFile: *mut FILE, mut nbThreads: c_int) {
    for slot in 0..nbThreads as usize {
        let ready = &*annotationReady.add(slot);
        if ready.load(Ordering::Acquire) {
            let buffer = *annotationBufferW.add(slot);
            if *(*buffer).str_0 != 0 {
                velvetFprintf!(outFile, c"%s".as_ptr(), (*buffer).str_0);
                resetStringBuffer(buffer);
            }
            ready.store(false, Ordering::Release);
        }
    }
}

#[cfg(feature = "openmp")]
unsafe fn bufferWritter(mut outFile: *mut FILE) {
    let mut n: c_int = 0;
    n = omp_get_max_threads();
    let mut spins = 0;
    while PRODUCING.load(Ordering::Acquire) {
        writeBuffers(outFile, n);
        crate::omp::pause(&mut spins);
    }
    writeBuffers(outFile, n);
}

/// Starts the roadmap of a sequence, as text or for the library.
unsafe fn archiveHeader(seqID: IDnum, thread: c_int) {
    if !collector.is_null() {
        return;
    }
    let mut lineBuffer: [c_char; 100] = [0; 100];
    sprintf!(
        &raw mut lineBuffer as *mut c_char,
        c"ROADMAP %li\n".as_ptr(),
        seqID as c_long,
    );
    appendLine(&raw mut lineBuffer as *mut c_char, thread);
}

/// Adds an annotation to the roadmap of `seqID`, the last one started by `thread`.
unsafe fn archiveAnnotation(
    seqID: IDnum,
    referenceSequenceID: IDnum,
    position: Coordinate,
    start: Coordinate,
    finish: Coordinate,
    thread: c_int,
) {
    if !collector.is_null() {
        RoadMapCollector::add(
            collector,
            thread,
            seqID,
            referenceSequenceID,
            position,
            start,
            finish,
        );
        return;
    }
    let mut lineBuffer: [c_char; 100] = [0; 100];
    sprintf!(
        &raw mut lineBuffer as *mut c_char,
        c"%ld\t%lld\t%lld\t%lld\n".as_ptr(),
        referenceSequenceID as c_long,
        position as c_longlong,
        start as c_longlong,
        finish as c_longlong,
    );
    appendLine(&raw mut lineBuffer as *mut c_char, thread);
}

/// Hands the finished roadmap to the file, or to the thread that writes it.
unsafe fn flushAnnotations(file: *mut FILE, thread: c_int) {
    if !collector.is_null() {
        return;
    }
    #[cfg(not(feature = "openmp"))]
    {
        velvetFprintf!(file, c"%s".as_ptr(), (*annotationBuffer).str_0,);
        resetStringBuffer(annotationBuffer);
    }
    #[cfg(feature = "openmp")]
    pushBuffer(thread);
}

/// Receives the roadmaps instead of a file, if not null.
static mut collector: *mut RoadMapCollector = ::core::ptr::null_mut();

/// Hashes the reads like `inputSequenceArrayIntoSplayTableAndArchive`, but returns
/// the roadmaps instead of writing them. `masks` lists the unknown letters of the
/// references as (sequence, first, last), in order.
pub(crate) unsafe fn collectRoadMaps(
    reads: *mut ReadSet,
    table: *mut SplayTable,
    masks: &[(usize, Coordinate, Coordinate)],
) -> *mut RoadMapArray {
    let array = (*reads).tSequences;
    let sequenceCount = (*reads).readCount;
    let mut referenceCount: IDnum = 0;
    while referenceCount < sequenceCount
        && *(*reads).categories.offset(referenceCount as isize) as c_int == REFERENCE
    {
        referenceCount += 1;
    }
    #[cfg(feature = "openmp")]
    let threads = omp_get_max_threads();
    #[cfg(not(feature = "openmp"))]
    let threads = 1;
    let mut roadmaps = RoadMapCollector::new(threads, sequenceCount);
    collector = &raw mut roadmaps;

    let kmerCount = countReferenceKmers(reads, (*table).WORDLENGTH);
    if kmerCount >= IDnum::MAX as Coordinate {
        fail("the references are too long for this build: enable the feature big-assembly".into());
    }
    if kmerCount > 0 {
        (*table).kmerOccurenceTable = newKmerOccurenceTable(24, (*table).WORDLENGTH);
        allocateKmerOccurences(kmerCount as IDnum, (*table).kmerOccurenceTable);
        let referenceMasks = callocOrExit3(
            referenceCount as size_t,
            size_of::<*mut Mask>(),
            c"Mask*".as_ptr(),
        ) as *mut *mut Mask;
        for &(sequence, first, last) in masks.iter().rev() {
            let mask = newMask(first);
            (*mask).finish = last;
            (*mask).next = *referenceMasks.add(sequence);
            *referenceMasks.add(sequence) = mask;
        }
        for_each_sequence(0, referenceCount, |index| {
            inputReferenceIntoSplayTable(
                getTightStringInArray(array, index),
                table,
                ::core::ptr::null_mut(),
                index + 1,
                *referenceMasks.offset(index as isize),
            );
        });
        free(referenceMasks as *mut c_void);
        if !maskMemory.is_null() {
            destroyRecycleBin(maskMemory);
            maskMemory = ::core::ptr::null_mut();
        }
        sortKmerOccurenceTable((*table).kmerOccurenceTable);
    }
    for_each_sequence(referenceCount, sequenceCount, |index| {
        let second_in_pair = *(*reads).categories.offset(index as isize) as c_int % 2 != 0
            && isSecondInPair(reads, index) != 0;
        inputSequenceIntoSplayTable(
            array,
            table,
            ::core::ptr::null_mut(),
            second_in_pair as boolean,
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            0,
            index + 1,
        );
    });
    collector = ::core::ptr::null_mut();
    roadmaps.finish(referenceCount, (*table).WORDLENGTH, (*table).double_strand)
}

unsafe fn for_each_sequence(first: IDnum, end: IDnum, work: impl Fn(IDnum)) {
    #[cfg(feature = "openmp")]
    crate::omp::for_each(first, i64::from(end) - i64::from(first), 1, 0, work);
    #[cfg(not(feature = "openmp"))]
    (first..end).for_each(work);
}

#[cfg(not(feature = "openmp"))]
unsafe fn appendLine(mut line: *mut c_char, mut thread: c_int) {
    appendStringBuffer(annotationBuffer, line);
}

#[cfg(feature = "openmp")]
unsafe fn appendLine(mut line: *mut c_char, mut thread: c_int) {
    appendStringBuffer(*annotationBuffer.offset(thread as isize), line);
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn newSplayTable(mut WORDLENGTH: c_int, mut double_strand: boolean) -> *mut SplayTable {
    let mut splayTable: *mut SplayTable = mallocOrExit3(
        1 as size_t,
        size_of::<SplayTable>() as size_t,
        c"SplayTable".as_ptr(),
    ) as *mut SplayTable;
    (*splayTable).WORDLENGTH = WORDLENGTH;
    (*splayTable).table = callocOrExit3(
        16777216 as size_t,
        size_of::<*mut SplayTree>() as size_t,
        c"SplayTree *".as_ptr(),
    ) as *mut *mut SplayTree;
    (*splayTable).kmerOccurenceTable = ::core::ptr::null_mut::<KmerOccurenceTable>();
    (*splayTable).double_strand = double_strand;
    return splayTable;
}

#[cfg(feature = "openmp")]
pub unsafe fn newSplayTable(mut WORDLENGTH: c_int, mut double_strand: boolean) -> *mut SplayTable {
    let mut splayTable: *mut SplayTable = mallocOrExit3(
        1 as size_t,
        size_of::<SplayTable>() as size_t,
        c"SplayTable".as_ptr(),
    ) as *mut SplayTable;
    (*splayTable).WORDLENGTH = WORDLENGTH;
    (*splayTable).table = callocOrExit3(
        16777216 as size_t,
        size_of::<*mut SplayTree>() as size_t,
        c"SplayTree *".as_ptr(),
    ) as *mut *mut SplayTree;
    (*splayTable).kmerOccurenceTable = ::core::ptr::null_mut::<KmerOccurenceTable>();
    (*splayTable).double_strand = double_strand;
    (*splayTable).tableLocks = mallocOrExit3(
        16777216 as size_t,
        size_of::<omp_lock_t>() as size_t,
        c"omp_lock_t".as_ptr(),
    ) as *mut omp_lock_t;
    let mut i: c_int = 0;
    crate::omp::for_each(
        0,
        (i64::from(HASH_BUCKETS_NB) - i64::from(0)).max(0),
        1,
        0 as u32,
        |i| {
            omp_init_lock((*splayTable).tableLocks.offset(i as isize));
        },
    );
    initSplayTreeMemory();
    return splayTable;
}

pub unsafe fn destroySplayTable(mut splayTable: *mut SplayTable) {
    velvetLog!(c"Destroying splay table\n".as_ptr());
    destroyAllSplayTrees();
    free((*splayTable).table as *mut c_void);
    #[cfg(feature = "openmp")]
    free((*splayTable).tableLocks as *mut c_void);
    destroyKmerOccurenceTable((*splayTable).kmerOccurenceTable);
    free(splayTable as *mut c_void);
    velvetLog!(c"Splay table destroyed\n".as_ptr());
}

unsafe extern "C" fn hash_kmer(kmer: *mut Kmer) -> KmerKey {
    use crate::src::kmer_h::{KMER_INTS, KMER_LONGLONGS, KMER_LONGS};
    if KMER_LONGLONGS != 0 {
        let mut key = (*kmer).longlongs[0];
        if KMER_LONGLONGS > 1 {
            key ^= (*kmer).longlongs[1];
        }
        if KMER_LONGLONGS > 2 {
            key ^= (*kmer).longlongs[2];
        }
        key = (!key).wrapping_add(key << 21);
        key ^= key >> 24;
        key = key.wrapping_add(key << 3).wrapping_add(key << 8);
        key ^= key >> 14;
        key = key.wrapping_add(key << 2).wrapping_add(key << 4);
        key ^= key >> 28;
        key = key.wrapping_add(key << 31);
        return key % HASH_BUCKETS_NB as u64;
    }
    if KMER_LONGS != 0 {
        let mut key = u64::from((*kmer).longs[0]);
        key = key.wrapping_add(!(key << 15));
        key ^= key >> 10;
        key = key.wrapping_add(key << 3);
        key ^= key >> 6;
        key = key.wrapping_add(!(key << 11));
        key ^= key >> 16;
        return key % HASH_BUCKETS_NB as u64;
    }
    let key = if KMER_INTS != 0 {
        u64::from((*kmer).ints[0])
    } else {
        u64::from((*kmer).chars[0])
    };
    key % HASH_BUCKETS_NB as u64
}

unsafe fn getNearestHSPIndex(
    mut position: Coordinate,
    mut sequenceIDs: *mut IDnum,
    mut sequenceLength: Coordinate,
) -> Coordinate {
    let mut back_offset: Coordinate = -(1) as Coordinate;
    let mut front_offset: Coordinate = -(1) as Coordinate;
    back_offset = 1 as Coordinate;
    while position - back_offset > 0 as Coordinate {
        if *sequenceIDs.offset((position - back_offset) as isize) != 0 {
            break;
        }
        back_offset += 1;
    }
    front_offset = 1 as Coordinate;
    while position + front_offset < sequenceLength {
        if *sequenceIDs.offset((position + front_offset) as isize) != 0 {
            break;
        }
        front_offset += 1;
    }
    if back_offset == position && position + front_offset == sequenceLength {
        return -(1) as Coordinate;
    } else if back_offset == position {
        return position + front_offset;
    } else if front_offset + position == sequenceLength {
        return position - back_offset;
    } else {
        return if back_offset < front_offset {
            position - back_offset
        } else {
            position + front_offset
        };
    };
}

unsafe fn getMostAppropriateHit(
    mut readCoord: Coordinate,
    mut readLength: Coordinate,
    mut direct: boolean,
    mut kmerOccurence: *mut KmerOccurence,
    mut mapCount: IDnum,
    mut mapSequenceID: *mut IDnum,
    mut mapCoord: *mut Coordinate,
    mut wordLength: c_int,
) -> *mut KmerOccurence {
    let mut current: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut best: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut expectedPosition: Coordinate = 0;
    let mut positionError: Coordinate = 0;
    let mut mapIndex: IDnum = 0;
    if getNextKmerOccurence(kmerOccurence).is_null() {
        return kmerOccurence;
    }
    if mapCount == 0 as IDnum {
        return ::core::ptr::null_mut::<KmerOccurence>();
    }
    current = kmerOccurence;
    while !current.is_null() {
        mapIndex = 0 as IDnum;
        while mapIndex < mapCount {
            if !(direct as c_int != 0
                && getKmerOccurenceNodeID(current) != *mapSequenceID.offset(mapIndex as isize)
                || direct == 0
                    && getKmerOccurenceNodeID(current) != -*mapSequenceID.offset(mapIndex as isize))
            {
                if *mapSequenceID.offset(mapIndex as isize) < 0 as IDnum {
                    expectedPosition = *mapCoord.offset(mapIndex as isize) + readLength
                        - readCoord
                        - 1 as Coordinate;
                } else {
                    expectedPosition = *mapCoord.offset(mapIndex as isize) + readCoord
                        - wordLength as Coordinate
                        + 1 as Coordinate;
                }
                positionError = getKmerOccurencePosition(current) - expectedPosition;
                if positionError < 1 as Coordinate && positionError > -(1) as Coordinate {
                    // Several parts of an alignment may lie on one diagonal.
                    if !best.is_null() && best != current {
                        return ::core::ptr::null_mut::<KmerOccurence>();
                    } else {
                        best = current;
                    }
                }
            }
            mapIndex += 1;
        }
        current = getNextKmerOccurence(current);
    }
    return best;
}

#[cfg(not(feature = "openmp"))]
#[inline]
unsafe fn doFindOrInsertOccurenceInSplayTree(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut table: *mut SplayTable,
) -> boolean {
    return findOrInsertOccurenceInSplayTree(
        kmer,
        seqID,
        position,
        (*table)
            .table
            .offset((hash_kmer as unsafe extern "C" fn(*mut Kmer) -> KmerKey)(kmer) as isize)
            as *mut *mut SplayTree,
    );
}

#[cfg(feature = "openmp")]
#[inline]
unsafe fn doFindOrInsertOccurenceInSplayTree(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut table: *mut SplayTable,
) -> boolean {
    let kmerHash: KmerKey = hash_kmer(kmer) as KmerKey;
    let mut ret: boolean = 0;
    omp_set_lock((*table).tableLocks.offset(kmerHash as isize));
    ret = findOrInsertOccurenceInSplayTree(
        kmer,
        seqID,
        position,
        (*table).table.offset(kmerHash as isize),
    );
    omp_unset_lock((*table).tableLocks.offset(kmerHash as isize));
    return ret;
}

unsafe fn findOrInsertOccurenceInSplayTable(
    mut kmer: *mut Kmer,
    mut seqID: *mut IDnum,
    mut position: *mut Coordinate,
    mut table: *mut SplayTable,
    mut sequenceIDs: *mut IDnum,
    mut coords: *mut Coordinate,
    mut readIndex: Coordinate,
    mut readLength: Coordinate,
    mut direct: boolean,
) -> boolean {
    let mut hit: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut HSPIndex: Coordinate = 0;
    if !sequenceIDs.is_null() && *sequenceIDs.offset(readIndex as isize) != 0 {
        if direct != 0 {
            *seqID = *sequenceIDs.offset(readIndex as isize);
        } else {
            *seqID = -*sequenceIDs.offset(readIndex as isize);
        }
        if *sequenceIDs.offset(readIndex as isize) > 0 as IDnum {
            *position = *coords.offset(readIndex as isize) + readIndex;
        } else {
            *position =
                *coords.offset(readIndex as isize) - readIndex + readLength - 1 as Coordinate;
        }
        return true_0 as boolean;
    } else if !coords.is_null() && *coords.offset(readIndex as isize) != 0 {
        return doFindOrInsertOccurenceInSplayTree(kmer, seqID, position, table);
    }
    if debug != 0 {
        abort();
    }
    if !(*table).kmerOccurenceTable.is_null() && {
        hit = findKmerInKmerOccurenceTable(kmer, (*table).kmerOccurenceTable);
        !hit.is_null()
    } {
        if getNextKmerOccurence(hit).is_null() {
            *seqID = getKmerOccurenceNodeID(hit);
            *position = getKmerOccurencePosition(hit);
            return true_0 as boolean;
        } else {
            HSPIndex = getNearestHSPIndex(readIndex, sequenceIDs, readLength);
            if HSPIndex > 0 as Coordinate {
                // Upstream passes the start of the k-mer for that of the read.
                let mut mapCoord: Coordinate = *coords.offset(HSPIndex as isize);
                if *sequenceIDs.offset(HSPIndex as isize) > 0 as IDnum {
                    mapCoord += ((*table).WORDLENGTH - 1) as Coordinate;
                }
                hit = getMostAppropriateHit(
                    readIndex,
                    readLength,
                    direct,
                    hit,
                    1 as IDnum,
                    sequenceIDs.offset(HSPIndex as isize) as *mut IDnum,
                    &raw mut mapCoord,
                    (*table).WORDLENGTH,
                );
                if !hit.is_null() {
                    *seqID = getKmerOccurenceNodeID(hit);
                    *position = getKmerOccurencePosition(hit);
                    return true_0 as boolean;
                }
            }
        }
    }
    return doFindOrInsertOccurenceInSplayTree(kmer, seqID, position, table);
}

#[cfg(not(feature = "openmp"))]
unsafe fn printAnnotations(
    mut sequenceIDs: *mut IDnum,
    mut coords: *mut Coordinate,
    mut array: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut second_in_pair: boolean,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut writeNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut annotationClosed: boolean = true_0 as boolean;
    let mut sequenceID: IDnum = 0;
    let mut coord: Coordinate = 0;
    let mut found: boolean = 0;
    let mut position: Coordinate = 0 as Coordinate;
    let mut start: Coordinate = 0 as Coordinate;
    let mut finish: Coordinate = 0 as Coordinate;
    let mut referenceSequenceID: IDnum = 0 as IDnum;
    let mut nucleotide: Nucleotide = 0;
    let mut tString: *mut TightString = getTightStringInArray(array, seqID - 1 as IDnum);
    let mut thread: c_int = 0;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    if debug != 0 {
        abort();
    }
    archiveHeader(seqID, thread);
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        flushAnnotations(file, thread);
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        sequenceID = seqID;
        coord = writeNucleotideIndex;
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut word,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                );
            } else {
                sequenceID = -sequenceID;
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut antiWord,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                );
                sequenceID = -sequenceID;
            }
        } else if second_in_pair == 0 {
            found = findOrInsertOccurenceInSplayTable(
                &raw mut word,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                true_0 as boolean,
            );
        } else {
            sequenceID = -sequenceID;
            found = findOrInsertOccurenceInSplayTable(
                &raw mut antiWord,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                false_0 as boolean,
            );
            sequenceID = -sequenceID;
        }
        if found == 0 {
            writeNucleotideIndex += 1;
            if annotationClosed == 0 {
                archiveAnnotation(seqID, referenceSequenceID, position, start, finish, thread);
            }
            annotationClosed = true_0 as boolean;
        } else {
            if sequenceID == 0 as IDnum {
                break;
            }
            if annotationClosed != 0 {
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
                annotationClosed = false_0 as boolean;
            } else if sequenceID == referenceSequenceID && coord == finish {
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            } else {
                archiveAnnotation(seqID, referenceSequenceID, position, start, finish, thread);
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            }
        }
        readNucleotideIndex += 1;
    }
    if annotationClosed == 0 {
        archiveAnnotation(seqID, referenceSequenceID, position, start, finish, thread);
    }
    flushAnnotations(file, thread);
}

#[cfg(feature = "openmp")]
unsafe fn printAnnotations(
    mut sequenceIDs: *mut IDnum,
    mut coords: *mut Coordinate,
    mut array: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut second_in_pair: boolean,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut writeNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut annotationClosed: boolean = true_0 as boolean;
    let mut sequenceID: IDnum = 0;
    let mut coord: Coordinate = 0;
    let mut found: boolean = 0;
    let mut position: Coordinate = 0 as Coordinate;
    let mut start: Coordinate = 0 as Coordinate;
    let mut finish: Coordinate = 0 as Coordinate;
    let mut referenceSequenceID: IDnum = 0 as IDnum;
    let mut nucleotide: Nucleotide = 0;
    let mut tString: *mut TightString = getTightStringInArray(array, seqID - 1 as IDnum);
    let mut thread: c_int = 0;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    thread = omp_get_thread_num();
    if debug != 0 {
        abort();
    }
    archiveHeader(seqID, thread);
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        flushAnnotations(file, thread);
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        sequenceID = seqID;
        coord = writeNucleotideIndex;
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut word,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                );
            } else {
                sequenceID = -sequenceID;
                found = findOrInsertOccurenceInSplayTable(
                    &raw mut antiWord,
                    &raw mut sequenceID,
                    &raw mut coord,
                    table,
                    sequenceIDs,
                    coords,
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                );
                sequenceID = -sequenceID;
            }
        } else if second_in_pair == 0 {
            found = findOrInsertOccurenceInSplayTable(
                &raw mut word,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                true_0 as boolean,
            );
        } else {
            sequenceID = -sequenceID;
            found = findOrInsertOccurenceInSplayTable(
                &raw mut antiWord,
                &raw mut sequenceID,
                &raw mut coord,
                table,
                sequenceIDs,
                coords,
                readNucleotideIndex,
                getLength(tString) as Coordinate,
                false_0 as boolean,
            );
            sequenceID = -sequenceID;
        }
        if found == 0 {
            writeNucleotideIndex += 1;
            if annotationClosed == 0 {
                archiveAnnotation(seqID, referenceSequenceID, position, start, finish, thread);
            }
            annotationClosed = true_0 as boolean;
        } else {
            if sequenceID == 0 as IDnum {
                break;
            }
            if annotationClosed != 0 {
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
                annotationClosed = false_0 as boolean;
            } else if sequenceID == referenceSequenceID && coord == finish {
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            } else {
                archiveAnnotation(seqID, referenceSequenceID, position, start, finish, thread);
                referenceSequenceID = sequenceID;
                position = writeNucleotideIndex;
                finish = coord;
                start = finish;
                if referenceSequenceID > 0 as IDnum {
                    finish += 1;
                } else {
                    finish -= 1;
                }
            }
        }
        readNucleotideIndex += 1;
    }
    if annotationClosed == 0 {
        archiveAnnotation(seqID, referenceSequenceID, position, start, finish, thread);
    }
    flushAnnotations(file, thread);
}

#[cfg(not(feature = "openmp"))]
unsafe fn computeClearHSPs(
    mut array: *mut TightString,
    mut second_in_pair: boolean,
    mut table: *mut SplayTable,
    mut sequenceIDs: *mut *mut IDnum,
    mut coords: *mut *mut Coordinate,
    mut mapReferenceIDs: *mut IDnum,
    mut mapCoords: *mut Coordinate,
    mut mapCount: Coordinate,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut polyA: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut hit: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut penalty: c_int = 0;
    let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut length: Coordinate = 0;
    clearKmer(&raw mut polyA);
    tString = getTightStringInArray(array, seqID - 1 as IDnum);
    length = getLength(tString) as Coordinate;
    if length < (*table).WORDLENGTH as Coordinate {
        free(mapReferenceIDs as *mut c_void);
        free(mapCoords as *mut c_void);
        return;
    }
    *sequenceIDs = callocOrExit3(
        length as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    *coords = callocOrExit3(
        length as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate
        && (compareKmers(&raw mut antiWord, &raw mut polyA) == 0
            || compareKmers(&raw mut word, &raw mut polyA) == 0)
    {
        let fresh6 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh6, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        true_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        getKmerOccurenceNodeID(hit);
                }
            } else {
                hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        false_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        -getKmerOccurenceNodeID(hit);
                }
            }
        } else if second_in_pair == 0 {
            hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = getKmerOccurenceNodeID(hit);
            }
        } else {
            hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = -getKmerOccurenceNodeID(hit);
            }
        }
        if *(*sequenceIDs).offset(readNucleotideIndex as isize) != 0 {
            if *(*sequenceIDs).offset(readNucleotideIndex as isize) > 0 as IDnum {
                *(*coords).offset(readNucleotideIndex as isize) =
                    getKmerOccurencePosition(hit) - readNucleotideIndex;
            } else {
                *(*coords).offset(readNucleotideIndex as isize) = getKmerOccurencePosition(hit)
                    + readNucleotideIndex
                    - getLength(tString) as Coordinate
                    + 1 as Coordinate;
            }
        }
        if readNucleotideIndex > 0 as Coordinate
            && *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize)
                != 0 as IDnum
            && (*(*sequenceIDs).offset(readNucleotideIndex as isize)
                != *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize)
                || *(*coords).offset(readNucleotideIndex as isize)
                    != *(*coords).offset((readNucleotideIndex - 1 as Coordinate) as isize))
        {
            *(*sequenceIDs).offset(readNucleotideIndex as isize) = 0 as IDnum;
            *(*coords).offset(readNucleotideIndex as isize) = -(1) as Coordinate;
            readNucleotideIndex += 1;
            penalty = 0;
            while penalty < (*table).WORDLENGTH - 1
                && readNucleotideIndex < getLength(tString) as Coordinate
            {
                nucleotide = getNucleotide(readNucleotideIndex, tString);
                pushNucleotide(&raw mut word, nucleotide);
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = 0 as IDnum;
                *(*coords).offset(readNucleotideIndex as isize) = -(1) as Coordinate;
                readNucleotideIndex += 1;
                penalty += 1;
            }
        } else {
            readNucleotideIndex += 1;
        }
    }
    free(mapReferenceIDs as *mut c_void);
    free(mapCoords as *mut c_void);
}

#[cfg(feature = "openmp")]
unsafe fn computeClearHSPs(
    mut array: *mut TightString,
    mut second_in_pair: boolean,
    mut table: *mut SplayTable,
    mut sequenceIDs: *mut *mut IDnum,
    mut coords: *mut *mut Coordinate,
    mut mapReferenceIDs: *mut IDnum,
    mut mapCoords: *mut Coordinate,
    mut mapCount: Coordinate,
    mut seqID: IDnum,
) {
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut polyA: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut hit: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut penalty: c_int = 0;
    let mut tString: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut length: Coordinate = 0;
    clearKmer(&raw mut polyA);
    tString = getTightStringInArray(array, seqID - 1 as IDnum);
    length = getLength(tString) as Coordinate;
    if length < (*table).WORDLENGTH as Coordinate {
        free(mapReferenceIDs as *mut c_void);
        free(mapCoords as *mut c_void);
        return;
    }
    *sequenceIDs = callocOrExit3(
        length as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    *coords = callocOrExit3(
        length as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate
        && (compareKmers(&raw mut antiWord, &raw mut polyA) == 0
            || compareKmers(&raw mut word, &raw mut polyA) == 0)
    {
        let fresh11 = readNucleotideIndex;
        readNucleotideIndex = readNucleotideIndex + 1;
        nucleotide = getNucleotide(fresh11, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        reversePushNucleotide(
            &raw mut antiWord,
            crate::src::globals::reverse_symbol(nucleotide),
        );
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        true_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        getKmerOccurenceNodeID(hit);
                }
            } else {
                hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
                if !hit.is_null() && {
                    hit = getMostAppropriateHit(
                        readNucleotideIndex,
                        getLength(tString) as Coordinate,
                        false_0 as boolean,
                        hit,
                        mapCount as IDnum,
                        mapReferenceIDs,
                        mapCoords,
                        (*table).WORDLENGTH,
                    );
                    !hit.is_null()
                } {
                    *(*sequenceIDs).offset(readNucleotideIndex as isize) =
                        -getKmerOccurenceNodeID(hit);
                }
            }
        } else if second_in_pair == 0 {
            hit = findKmerInKmerOccurenceTable(&raw mut word, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    true_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = getKmerOccurenceNodeID(hit);
            }
        } else {
            hit = findKmerInKmerOccurenceTable(&raw mut antiWord, (*table).kmerOccurenceTable);
            if !hit.is_null() && {
                hit = getMostAppropriateHit(
                    readNucleotideIndex,
                    getLength(tString) as Coordinate,
                    false_0 as boolean,
                    hit,
                    mapCount as IDnum,
                    mapReferenceIDs,
                    mapCoords,
                    (*table).WORDLENGTH,
                );
                !hit.is_null()
            } {
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = -getKmerOccurenceNodeID(hit);
            }
        }
        if *(*sequenceIDs).offset(readNucleotideIndex as isize) != 0 {
            if *(*sequenceIDs).offset(readNucleotideIndex as isize) > 0 as IDnum {
                *(*coords).offset(readNucleotideIndex as isize) =
                    getKmerOccurencePosition(hit) - readNucleotideIndex;
            } else {
                *(*coords).offset(readNucleotideIndex as isize) = getKmerOccurencePosition(hit)
                    + readNucleotideIndex
                    - getLength(tString) as Coordinate
                    + 1 as Coordinate;
            }
        }
        if readNucleotideIndex > 0 as Coordinate
            && *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize)
                != 0 as IDnum
            && (*(*sequenceIDs).offset(readNucleotideIndex as isize)
                != *(*sequenceIDs).offset((readNucleotideIndex - 1 as Coordinate) as isize)
                || *(*coords).offset(readNucleotideIndex as isize)
                    != *(*coords).offset((readNucleotideIndex - 1 as Coordinate) as isize))
        {
            *(*sequenceIDs).offset(readNucleotideIndex as isize) = 0 as IDnum;
            *(*coords).offset(readNucleotideIndex as isize) = -(1) as Coordinate;
            readNucleotideIndex += 1;
            penalty = 0;
            while penalty < (*table).WORDLENGTH - 1
                && readNucleotideIndex < getLength(tString) as Coordinate
            {
                nucleotide = getNucleotide(readNucleotideIndex, tString);
                pushNucleotide(&raw mut word, nucleotide);
                reversePushNucleotide(
                    &raw mut antiWord,
                    crate::src::globals::reverse_symbol(nucleotide),
                );
                *(*sequenceIDs).offset(readNucleotideIndex as isize) = 0 as IDnum;
                *(*coords).offset(readNucleotideIndex as isize) = -(1) as Coordinate;
                readNucleotideIndex += 1;
                penalty += 1;
            }
        } else {
            readNucleotideIndex += 1;
        }
    }
    free(mapReferenceIDs as *mut c_void);
    free(mapCoords as *mut c_void);
}

pub unsafe fn inputSequenceIntoSplayTable(
    mut array: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut second_in_pair: boolean,
    mut mapReferenceIDs: *mut IDnum,
    mut mapCoords: *mut Coordinate,
    mut mapCount: Coordinate,
    mut seqID: IDnum,
) {
    let mut sequenceIDs: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut coords: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    if !(*table).kmerOccurenceTable.is_null() {
        computeClearHSPs(
            array,
            second_in_pair,
            table,
            &raw mut sequenceIDs,
            &raw mut coords,
            mapReferenceIDs,
            mapCoords,
            mapCount,
            seqID,
        );
    }
    printAnnotations(
        sequenceIDs,
        coords,
        array,
        table,
        file,
        second_in_pair,
        seqID,
    );
    if !sequenceIDs.is_null() {
        free(sequenceIDs as *mut c_void);
        free(coords as *mut c_void);
    }
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn inputReferenceIntoSplayTable(
    mut tString: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut seqID: IDnum,
    mut mask: *mut Mask,
) {
    let mut currentIndex: IDnum = 0;
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut kmerIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut currentMask: *mut Mask = mask;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    currentIndex = seqID;
    archiveHeader(currentIndex, 0);
    flushAnnotations(file, 0);
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if !currentMask.is_null()
            && (*currentMask).start - (*table).WORDLENGTH as Coordinate + 1 as Coordinate
                <= readNucleotideIndex
        {
            while !currentMask.is_null()
                && ((*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate)
                    < readNucleotideIndex
            {
                currentMask = (*currentMask).next;
            }
            if !currentMask.is_null()
                && (*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate
                    >= readNucleotideIndex
            {
                readNucleotideIndex += 1;
                kmerIndex += 1;
                continue;
            }
        }
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                recordKmerOccurence(
                    &raw mut word,
                    currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            } else {
                recordKmerOccurence(
                    &raw mut antiWord,
                    -currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            }
        } else {
            recordKmerOccurence(
                &raw mut word,
                currentIndex,
                kmerIndex,
                (*table).kmerOccurenceTable,
            );
        }
        readNucleotideIndex += 1;
        kmerIndex += 1;
    }
}

#[cfg(feature = "openmp")]
pub unsafe fn inputReferenceIntoSplayTable(
    mut tString: *mut TightString,
    mut table: *mut SplayTable,
    mut file: *mut FILE,
    mut seqID: IDnum,
    mut mask: *mut Mask,
) {
    let mut currentIndex: IDnum = 0;
    let mut readNucleotideIndex: Coordinate = 0 as Coordinate;
    let mut kmerIndex: Coordinate = 0 as Coordinate;
    let mut word: Kmer = Kmer::ZERO;
    let mut antiWord: Kmer = Kmer::ZERO;
    let mut nucleotide: Nucleotide = 0;
    let mut currentMask: *mut Mask = mask;
    clearKmer(&raw mut word);
    clearKmer(&raw mut antiWord);
    currentIndex = seqID;
    archiveHeader(currentIndex, omp_get_thread_num());
    if getLength(tString) < (*table).WORDLENGTH as IDnum {
        return;
    }
    readNucleotideIndex = 0 as Coordinate;
    while readNucleotideIndex < ((*table).WORDLENGTH - 1) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        readNucleotideIndex += 1;
    }
    while readNucleotideIndex < getLength(tString) as Coordinate {
        nucleotide = getNucleotide(readNucleotideIndex, tString);
        pushNucleotide(&raw mut word, nucleotide);
        if (*table).double_strand != 0 {
            reversePushNucleotide(
                &raw mut antiWord,
                crate::src::globals::reverse_symbol(nucleotide),
            );
        }
        if !currentMask.is_null()
            && (*currentMask).start - (*table).WORDLENGTH as Coordinate + 1 as Coordinate
                <= readNucleotideIndex
        {
            while !currentMask.is_null()
                && ((*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate)
                    < readNucleotideIndex
            {
                currentMask = (*currentMask).next;
            }
            if !currentMask.is_null()
                && (*currentMask).finish + (*table).WORDLENGTH as Coordinate - 1 as Coordinate
                    >= readNucleotideIndex
            {
                readNucleotideIndex += 1;
                kmerIndex += 1;
                continue;
            }
        }
        if (*table).double_strand != 0 {
            if compareKmers(&raw mut word, &raw mut antiWord) <= 0 {
                recordKmerOccurence(
                    &raw mut word,
                    currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            } else {
                recordKmerOccurence(
                    &raw mut antiWord,
                    -currentIndex,
                    kmerIndex,
                    (*table).kmerOccurenceTable,
                );
            }
        } else {
            recordKmerOccurence(
                &raw mut word,
                currentIndex,
                kmerIndex,
                (*table).kmerOccurenceTable,
            );
        }
        readNucleotideIndex += 1;
        kmerIndex += 1;
    }
}

/// Larger values than any real position, yet far from overflowing.
const MAX_COORDINATE: c_long = 1 << 48;

/// Reads the rest of a `>name<tab>number<tab>category` line and returns both
/// numbers. Names may be empty or hold tabs.
unsafe fn readSequenceHeader(mut file: *mut FILE, mut line: *mut c_char) -> (c_long, c_long) {
    if fgets(line, MAXLINE, file).is_null() {
        *line = 0;
    }
    let text = std::ffi::CStr::from_ptr(line).to_bytes();
    let mut fields = text.trim_ascii_end().rsplitn(3, |&c| c == b'\t');
    let mut number = || std::str::from_utf8(fields.next()?).ok()?.parse().ok();
    match (number(), number()) {
        (Some(category), Some(id)) if text.len() < MAXLINE as usize - 1 => (id, category),
        _ => exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Invalid or overlong sequence header: >%s".as_ptr(),
            line,
        ),
    }
}

unsafe fn checkMapping(
    mut referenceID: c_long,
    mut position: c_longlong,
    mut referenceSequenceCount: IDnum,
    mut seqID: IDnum,
    mut seqFilename: *mut c_char,
) {
    if referenceID == 0
        || referenceID.unsigned_abs() > referenceSequenceCount as c_ulong
        || position.unsigned_abs() > MAX_COORDINATE as c_ulong
    {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Invalid mapping of sequence %ld in %s: reference %ld, position %lld".as_ptr(),
            seqID as c_long,
            seqFilename,
            referenceID,
            position,
        );
    }
}

unsafe fn countReferenceKmers(mut reads: *mut ReadSet, mut wordLength: c_int) -> Coordinate {
    let mut readIndex: IDnum = 0;
    let mut length: Coordinate = 0 as Coordinate;
    readIndex = 0 as IDnum;
    while readIndex < (*reads).readCount
        && *(*reads).categories.offset(readIndex as isize) as c_int == REFERENCE
    {
        let mut tmpLength: Coordinate =
            getLength(getTightStringInArray((*reads).tSequences, readIndex)) as Coordinate;
        if tmpLength >= wordLength as Coordinate {
            length = (length as c_long
                + (tmpLength - wordLength as Coordinate + 1 as Coordinate) as c_long)
                as Coordinate;
        }
        readIndex += 1;
    }
    return length;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn scanReferenceSequences(
    mut file: *mut FILE,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        size_of::<*mut Mask>() as size_t,
        c"Mask*".as_ptr(),
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    index = 0 as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut position: Coordinate = 0 as Coordinate;
        let mut openMask: boolean = false_0 as boolean;
        // The rest of an overlong header is not sequence.
        while !fgets(&raw mut line as *mut c_char, MAXLINE, file).is_null()
            && strchr(&raw mut line as *mut c_char, '\n' as i32).is_null()
        {}
        loop {
            c = getc(file);
            if !(c != 0) {
                break;
            }
            if c == EOF || c == '>' as i32 {
                break;
            }
            if c == '\r' as i32 || c == '\n' as i32 {
                continue;
            }
            if c == 'n' as i32 || c == 'N' as i32 {
                if openMask != 0 {
                    (*current).finish += 1;
                } else if (*referenceMasks.offset(index as isize)).is_null() {
                    let ref mut fresh7 = *referenceMasks.offset(index as isize);
                    *fresh7 = newMask(position);
                    current = *referenceMasks.offset(index as isize);
                } else {
                    (*current).next = newMask(position);
                    current = (*current).next;
                }
                openMask = true_0 as boolean;
                position += 1;
            } else {
                openMask = false_0 as boolean;
                position += 1;
            }
        }
        index += 1;
    }
    if c != '\0' as i32 {
        ungetc(c, file);
    }
    return referenceMasks;
}

#[cfg(feature = "openmp")]
pub unsafe fn scanReferenceSequences(
    mut file: *mut FILE,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        size_of::<*mut Mask>() as size_t,
        c"Mask*".as_ptr(),
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    index = 0 as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut position: Coordinate = 0 as Coordinate;
        let mut openMask: boolean = false_0 as boolean;
        // The rest of an overlong header is not sequence.
        while !fgets(&raw mut line as *mut c_char, MAXLINE, file).is_null()
            && strchr(&raw mut line as *mut c_char, '\n' as i32).is_null()
        {}
        loop {
            c = getc(file);
            if !(c != 0) {
                break;
            }
            if c == EOF || c == '>' as i32 {
                break;
            }
            if c == '\r' as i32 || c == '\n' as i32 {
                continue;
            }
            if c == 'n' as i32 || c == 'N' as i32 {
                if openMask != 0 {
                    (*current).finish += 1;
                } else if (*referenceMasks.offset(index as isize)).is_null() {
                    let ref mut fresh12 = *referenceMasks.offset(index as isize);
                    *fresh12 = newMask(position);
                    current = *referenceMasks.offset(index as isize);
                } else {
                    (*current).next = newMask(position);
                    current = (*current).next;
                }
                openMask = true_0 as boolean;
                position += 1;
            } else {
                openMask = false_0 as boolean;
                position += 1;
            }
        }
        index += 1;
    }
    if c != '\0' as i32 {
        ungetc(c, file);
    }
    return referenceMasks;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn scanBinaryReferenceSequences(
    mut seqReadInfo: *mut SequencesReader,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        size_of::<*mut Mask>() as size_t,
        c"Mask*".as_ptr(),
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    let mut file: *mut FILE = fopen((*seqReadInfo).m_namesFilename, c"r".as_ptr());
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Couldn't read file %s".as_ptr(),
            (*seqReadInfo).m_namesFilename,
        );
    } else {
        velvetLog!(
            c"Reading mapping info from %s\n".as_ptr(),
            (*seqReadInfo).m_namesFilename,
        );
    }
    index = 0 as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut start: c_long = 0 as c_long;
        let mut finish: c_long = 0 as c_long;
        let mut number: c_long = 0;
        let mut cat: c_long = 0;
        c = getc(file);
        if c != '>' as i32 {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"names line did not start with >".as_ptr(),
            );
        }
        (number, cat) = readSequenceHeader(file, &raw mut line as *mut c_char);
        if number as IDnum != index + 1 as IDnum {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"sequence %ld != expected %ld".as_ptr(),
                number,
                index as c_long + 1,
            );
        }
        if cat as Category as c_int != REFERENCE {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"unexpected category %ld".as_ptr(),
                cat,
            );
        }
        loop {
            c = getc(file);
            if !(c != 0) {
                break;
            }
            if c == EOF || c == '>' as i32 {
                break;
            }
            ungetc(c, file);
            fgets(&raw mut line as *mut c_char, MAXLINE, file);
            if sscanf!(
                &raw mut line as *mut c_char,
                c"%li\t%li\n".as_ptr(),
                &raw mut start,
                &raw mut finish,
            ) != 2
                || start < 0
                || finish < start
                || finish > MAX_COORDINATE
            {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"Invalid gap in reference sequence %ld: %s".as_ptr(),
                    number,
                    &raw mut line as *mut c_char,
                );
            }
            if (*referenceMasks.offset(index as isize)).is_null() {
                let ref mut fresh8 = *referenceMasks.offset(index as isize);
                *fresh8 = newMask(start as Coordinate);
                (**referenceMasks.offset(index as isize)).finish = finish as Coordinate;
                current = *referenceMasks.offset(index as isize);
            } else {
                (*current).next = newMask(start as Coordinate);
                (*(*current).next).finish = finish as Coordinate;
                current = (*current).next;
            }
        }
        ungetc(c, file);
        index += 1;
    }
    fclose(file);
    return referenceMasks;
}

#[cfg(feature = "openmp")]
pub unsafe fn scanBinaryReferenceSequences(
    mut seqReadInfo: *mut SequencesReader,
    mut referenceSequenceCount: IDnum,
) -> *mut *mut Mask {
    let mut referenceMasks: *mut *mut Mask = callocOrExit3(
        referenceSequenceCount as size_t,
        size_of::<*mut Mask>() as size_t,
        c"Mask*".as_ptr(),
    ) as *mut *mut Mask;
    let mut index: IDnum = 0;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    let mut file: *mut FILE = fopen((*seqReadInfo).m_namesFilename, c"r".as_ptr());
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Couldn't read file %s".as_ptr(),
            (*seqReadInfo).m_namesFilename,
        );
    } else {
        velvetLog!(
            c"Reading mapping info from %s\n".as_ptr(),
            (*seqReadInfo).m_namesFilename,
        );
    }
    index = 0 as IDnum;
    while index < referenceSequenceCount {
        let mut current: *mut Mask = ::core::ptr::null_mut::<Mask>();
        let mut start: c_long = 0 as c_long;
        let mut finish: c_long = 0 as c_long;
        let mut number: c_long = 0;
        let mut cat: c_long = 0;
        c = getc(file);
        if c != '>' as i32 {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"names line did not start with >".as_ptr(),
            );
        }
        (number, cat) = readSequenceHeader(file, &raw mut line as *mut c_char);
        if number as IDnum != index + 1 as IDnum {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"sequence %ld != expected %ld".as_ptr(),
                number,
                index as c_long + 1,
            );
        }
        if cat as Category as c_int != REFERENCE {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"unexpected category %ld".as_ptr(),
                cat,
            );
        }
        loop {
            c = getc(file);
            if !(c != 0) {
                break;
            }
            if c == EOF || c == '>' as i32 {
                break;
            }
            ungetc(c, file);
            fgets(&raw mut line as *mut c_char, MAXLINE, file);
            if sscanf!(
                &raw mut line as *mut c_char,
                c"%li\t%li\n".as_ptr(),
                &raw mut start,
                &raw mut finish,
            ) != 2
                || start < 0
                || finish < start
                || finish > MAX_COORDINATE
            {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"Invalid gap in reference sequence %ld: %s".as_ptr(),
                    number,
                    &raw mut line as *mut c_char,
                );
            }
            if (*referenceMasks.offset(index as isize)).is_null() {
                let ref mut fresh13 = *referenceMasks.offset(index as isize);
                *fresh13 = newMask(start as Coordinate);
                (**referenceMasks.offset(index as isize)).finish = finish as Coordinate;
                current = *referenceMasks.offset(index as isize);
            } else {
                (*current).next = newMask(start as Coordinate);
                (*(*current).next).finish = finish as Coordinate;
                current = (*current).next;
            }
        }
        ungetc(c, file);
        index += 1;
    }
    fclose(file);
    return referenceMasks;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn inputSequenceArrayIntoSplayTableAndArchive(
    mut reads: *mut ReadSet,
    mut table: *mut SplayTable,
    mut filename: *mut c_char,
    mut seqFilename: *mut c_char,
) {
    let mut index: IDnum = 0;
    let mut sequenceCount: IDnum = (*reads).readCount;
    let mut array: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut outfile: *mut FILE = fopen(filename, c"w".as_ptr());
    let mut seqFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut kmerCount: IDnum = 0;
    let mut referenceSequenceCount: IDnum = 0 as IDnum;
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
    let mut seqReadInfo: SequencesReader = SequencesReader {
        m_seqFilename: ::core::ptr::null_mut::<c_char>(),
        m_pFile: ::core::ptr::null_mut::<FILE>(),
        m_sequences: ::core::ptr::null_mut::<ReadSet>(),
        m_bIsBinary: 0,
        m_namesFilename: ::core::ptr::null_mut::<c_char>(),
        m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader {
            m_numCategories: 0,
            m_magic: 0,
            m_bDoubleStrand: 0,
            m_bColor: 0,
            m_sequenceCnt: 0,
            m_timeStamp: 0,
            m_seqNuclStoreSize: 0,
            m_minSeqLen: 0,
            m_maxSeqLen: 0,
            m_totalSeqLen: 0,
            m_bFileWriteCompleted: 0,
        },
        m_numCategories: 0,
        m_currCategory: 0,
        m_minSeqLen: 0,
        m_maxSeqLen: 0,
        m_pReadBuffer: ::core::ptr::null_mut::<uint8_t>(),
        m_pReadBufEnd: ::core::ptr::null_mut::<uint8_t>(),
        m_readBufPos: 0,
        m_pCurrentReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_pNextReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_currentNuclReadIdx: 0,
        m_currentReadLength: 0,
        m_refCnt: 0,
        m_bIsRef: 0,
        m_ppCurrString: ::core::ptr::null_mut::<*mut c_char>(),
    };
    memset(
        &raw mut seqReadInfo as *mut c_void,
        0,
        size_of::<SequencesReader>() as size_t,
    );
    if isCreateBinary() != 0 {
        seqReadInfo.m_bIsBinary = true_0 as boolean;
        seqReadInfo.m_pFile =
            openCnySeqForRead(seqFilename, &raw mut seqReadInfo.m_unifiedSeqFileHeader);
        if seqReadInfo.m_pFile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not open %s".as_ptr(),
                seqFilename,
            );
        }
        seqReadInfo.m_namesFilename = mallocOrExit3(
            strlen(seqFilename).wrapping_add(size_of::<[c_char; 7]>() as size_t),
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        sprintf!(
            seqReadInfo.m_namesFilename,
            c"%s.names".as_ptr(),
            seqFilename,
        );
        seqReadInfo.m_numCategories = seqReadInfo.m_unifiedSeqFileHeader.m_numCategories;
        seqReadInfo.m_minSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_minSeqLen;
        seqReadInfo.m_maxSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_maxSeqLen;
        seqReadInfo.m_bIsRef = false_0 as boolean;
        seqReadInfo.m_pReadBuffer = mallocOrExit3(
            (64 * 1024) as size_t,
            size_of::<uint8_t>() as size_t,
            c"uint8_t".as_ptr(),
        ) as *mut uint8_t;
        seqReadInfo.m_pReadBufEnd = ::core::ptr::null_mut::<uint8_t>();
        seqReadInfo.m_pCurrentReadPtr = seqReadInfo.m_pReadBufEnd;
        resetCnySeqCurrentRead(&raw mut seqReadInfo);
    } else {
        seqReadInfo.m_bIsBinary = false_0 as boolean;
    }
    let mut mapReferenceIDs: *mut *mut IDnum = ::core::ptr::null_mut::<*mut IDnum>();
    let mut mapCoords: *mut *mut Coordinate = ::core::ptr::null_mut::<*mut Coordinate>();
    let mut mapCount: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    let mut seqID: IDnum = 0 as IDnum;
    let mut long_var: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    let mut maxCount: Coordinate = 20 as Coordinate;
    let mut counter: Coordinate = 0 as Coordinate;
    let mut referenceMasks: *mut *mut Mask = ::core::ptr::null_mut::<*mut Mask>();
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Couldn't write to file %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing into roadmap file %s...\n".as_ptr(), filename,);
    }
    index = 0 as IDnum;
    while index < (*reads).readCount
        && *(*reads).categories.offset(index as isize) as c_int == REFERENCE
    {
        referenceSequenceCount += 1;
        index += 1;
    }
    velvetFprintf!(
        outfile,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        sequenceCount as c_long,
        referenceSequenceCount as c_long,
        (*table).WORDLENGTH,
        (*table).double_strand as c_short as c_int,
    );
    if (*reads).tSequences.is_null() {
        convertSequences(reads);
    }
    gettimeofday(&raw mut start, NULL_0);
    array = (*reads).tSequences;
    annotationBuffer = newStringBuffer(BUFFER_SIZE as size_t);
    if referenceSequenceCount != 0
        && {
            let count = countReferenceKmers(reads, (*table).WORDLENGTH);
            if count >= IDnum::MAX as Coordinate {
                exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"The reference sequences are too long. You should recompile with the BIGASSEMBLY option (cf. manual)".as_ptr(),
            );
            }
            kmerCount = count as IDnum;
            kmerCount > 0 as IDnum
        }
    {
        (*table).kmerOccurenceTable = newKmerOccurenceTable(24 as c_short, (*table).WORDLENGTH);
        allocateKmerOccurences(kmerCount, (*table).kmerOccurenceTable);
        if seqReadInfo.m_bIsBinary != 0 {
            referenceMasks =
                scanBinaryReferenceSequences(&raw mut seqReadInfo, referenceSequenceCount);
            index = 0 as IDnum;
            while index < referenceSequenceCount {
                let mut cmpString: TightString = TightString {
                    sequence: ::core::ptr::null_mut::<Codon>(),
                    length: 0,
                };
                cmpString.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    size_of::<uint8_t>() as size_t,
                    c"uint8_t".as_ptr(),
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (size_of::<RefInfo>() as usize).wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    let mut refElem: RefInfo = RefInfo {
                        m_referenceID: 0,
                        m_pos: 0,
                    };
                    let mut refIdx: uint32_t = 0;
                    refIdx = 0 as uint32_t;
                    while refIdx < seqReadInfo.m_refCnt {
                        refElem.m_referenceID = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refElem.m_pos = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx = refIdx.wrapping_add(1);
                    }
                }
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                free(cmpString.sequence as *mut c_void);
                index += 1;
            }
        } else {
            seqFile = fopen(seqFilename, c"r".as_ptr());
            if seqFile.is_null() {
                exitErrorf!(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    c"Couldn't write to file %s".as_ptr(),
                    seqFilename,
                );
            } else {
                velvetLog!(c"Reading mapping info from file %s\n".as_ptr(), seqFilename,);
            }
            seqReadInfo.m_pFile = seqFile;
            referenceMasks = scanReferenceSequences(seqFile, referenceSequenceCount);
        }
        index = 0 as IDnum;
        while index < referenceSequenceCount {
            inputReferenceIntoSplayTable(
                getTightStringInArray(array, index),
                table,
                outfile,
                index + 1 as IDnum,
                *referenceMasks.offset(index as isize),
            );
            index += 1;
        }
        if !maskMemory.is_null() {
            destroyRecycleBin(maskMemory);
        }
        maskMemory = ::core::ptr::null_mut::<RecycleBin>();
        sortKmerOccurenceTable((*table).kmerOccurenceTable);
    }
    velvetLog!(c"Inputting sequences...\n".as_ptr());
    if !(*table).kmerOccurenceTable.is_null() {
        mapReferenceIDs = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            size_of::<*mut IDnum>() as size_t,
            c"IDnum*".as_ptr(),
        ) as *mut *mut IDnum;
        mapCoords = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            size_of::<*mut Coordinate>() as size_t,
            c"Coordinate *".as_ptr(),
        ) as *mut *mut Coordinate;
        mapCount = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            size_of::<Coordinate>() as size_t,
            c"Coordinate".as_ptr(),
        ) as *mut Coordinate;
        let mut refArray: *mut RefInfo = ::core::ptr::null_mut::<RefInfo>();
        if seqReadInfo.m_bIsBinary != 0 {
            let mut cmpString_0: TightString = TightString {
                sequence: ::core::ptr::null_mut::<Codon>(),
                length: 0,
            };
            seqID = referenceSequenceCount + 1 as IDnum;
            while seqID < sequenceCount + 1 as IDnum {
                cmpString_0.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString_0.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    size_of::<uint8_t>() as size_t,
                    c"uint8_t".as_ptr(),
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString_0.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (size_of::<RefInfo>() as usize).wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    if seqReadInfo.m_refCnt > c_int::MAX as uint32_t {
                        exitErrorf!(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            c"Invalid mapping count for sequence %ld in %s".as_ptr(),
                            seqID as c_long,
                            seqFilename,
                        );
                    }
                    refArray = callocOrExit3(
                        seqReadInfo.m_refCnt as size_t,
                        size_of::<RefInfo>() as size_t,
                        c"RefInfo".as_ptr(),
                    ) as *mut RefInfo;
                    let mut refIdx_0: uint32_t = 0;
                    refIdx_0 = 0 as uint32_t;
                    while refIdx_0 < seqReadInfo.m_refCnt {
                        (*refArray.offset(refIdx_0 as isize)).m_referenceID =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        (*refArray.offset(refIdx_0 as isize)).m_pos =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx_0 = refIdx_0.wrapping_add(1);
                    }
                }
                free(cmpString_0.sequence as *mut c_void);
                counter = 0 as Coordinate;
                maxCount = 20 as Coordinate;
                let ref mut fresh9 = *mapReferenceIDs.offset(seqID as isize);
                *fresh9 = callocOrExit3(
                    maxCount as size_t,
                    size_of::<IDnum>() as size_t,
                    c"IDnum".as_ptr(),
                ) as *mut IDnum;
                let ref mut fresh10 = *mapCoords.offset(seqID as isize);
                *fresh10 = callocOrExit3(
                    maxCount as size_t,
                    size_of::<Coordinate>() as size_t,
                    c"Coordinate".as_ptr(),
                ) as *mut Coordinate;
                if seqReadInfo.m_bIsRef != 0 {
                    while counter < seqReadInfo.m_refCnt as Coordinate {
                        checkMapping(
                            (*refArray.offset(counter as isize)).m_referenceID as c_long,
                            (*refArray.offset(counter as isize)).m_pos as c_longlong,
                            referenceSequenceCount,
                            seqID,
                            seqFilename,
                        );
                        *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_referenceID as IDnum;
                        *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_pos as Coordinate;
                        counter += 1;
                        if counter == maxCount {
                            maxCount = (maxCount as c_long * 2 as c_long) as Coordinate;
                            let ref mut fresh11 = *mapReferenceIDs.offset(seqID as isize);
                            *fresh11 = reallocOrExit4(
                                *mapReferenceIDs.offset(seqID as isize) as *mut c_void,
                                maxCount as size_t,
                                size_of::<IDnum>() as size_t,
                                c"IDnum".as_ptr(),
                            ) as *mut IDnum;
                            let ref mut fresh12 = *mapCoords.offset(seqID as isize);
                            *fresh12 = reallocOrExit4(
                                *mapCoords.offset(seqID as isize) as *mut c_void,
                                maxCount as size_t,
                                size_of::<Coordinate>() as size_t,
                                c"Coordinate".as_ptr(),
                            ) as *mut Coordinate;
                        }
                    }
                    free(refArray as *mut c_void);
                }
                *mapCount.offset(seqID as isize) = counter;
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                seqID += 1;
            }
        } else {
            while !seqFile.is_null() && {
                c = getc(seqFile);
                c != EOF
            } {
                if c == '>' as i32 {
                    *mapCount.offset(seqID as isize) = counter;
                    counter = 0 as Coordinate;
                    maxCount = 20 as Coordinate;
                    (long_var, _) = readSequenceHeader(seqFile, &raw mut line as *mut c_char);
                    if long_var < 1 || long_var > sequenceCount as c_long {
                        exitErrorf!(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            c"Invalid sequence number %ld in %s".as_ptr(),
                            long_var,
                            seqFilename,
                        );
                    }
                    seqID = long_var as IDnum;
                    let ref mut fresh13 = *mapReferenceIDs.offset(seqID as isize);
                    *fresh13 = callocOrExit3(
                        maxCount as size_t,
                        size_of::<IDnum>() as size_t,
                        c"IDnum".as_ptr(),
                    ) as *mut IDnum;
                    let ref mut fresh14 = *mapCoords.offset(seqID as isize);
                    *fresh14 = callocOrExit3(
                        maxCount as size_t,
                        size_of::<Coordinate>() as size_t,
                        c"Coordinate".as_ptr(),
                    ) as *mut Coordinate;
                } else if c == 'M' as i32 {
                    fgets(&raw mut line as *mut c_char, MAXLINE, seqFile);
                    // Otherwise this is a letter of the sequence.
                    if sscanf!(
                        &raw mut line as *mut c_char,
                        c"\t%li\t%lli\n".as_ptr(),
                        &raw mut long_var,
                        &raw mut longlong_var,
                    ) != 2
                        || (*mapReferenceIDs.offset(seqID as isize)).is_null()
                    {
                        continue;
                    }
                    checkMapping(
                        long_var,
                        longlong_var,
                        referenceSequenceCount,
                        seqID,
                        seqFilename,
                    );
                    *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                        long_var as IDnum;
                    *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                        longlong_var as Coordinate;
                    counter += 1;
                    if counter == maxCount {
                        maxCount = (maxCount as c_long * 2 as c_long) as Coordinate;
                        let ref mut fresh15 = *mapReferenceIDs.offset(seqID as isize);
                        *fresh15 = reallocOrExit4(
                            *mapReferenceIDs.offset(seqID as isize) as *mut c_void,
                            maxCount as size_t,
                            size_of::<IDnum>() as size_t,
                            c"IDnum".as_ptr(),
                        ) as *mut IDnum;
                        let ref mut fresh16 = *mapCoords.offset(seqID as isize);
                        *fresh16 = reallocOrExit4(
                            *mapCoords.offset(seqID as isize) as *mut c_void,
                            maxCount as size_t,
                            size_of::<Coordinate>() as size_t,
                            c"Coordinate".as_ptr(),
                        ) as *mut Coordinate;
                    }
                }
            }
        }
    }
    if !seqFile.is_null() {
        *mapCount.offset(seqID as isize) = counter;
        fclose(seqFile);
    }
    if seqReadInfo.m_bIsBinary != 0 {
        if !seqReadInfo.m_pReadBuffer.is_null() {
            free(seqReadInfo.m_pReadBuffer as *mut c_void);
        }
        fclose(seqReadInfo.m_pFile);
    }
    index = referenceSequenceCount;
    while index < sequenceCount {
        let mut second_in_pair: boolean = 0;
        if index % 1000000 as IDnum == 0 as IDnum {
            velvetLog!(
                c"Inputting sequence %li / %li\n".as_ptr(),
                index as c_long,
                sequenceCount as c_long,
            );
        }
        if *(*reads).categories.offset(index as isize) as c_int == REFERENCE {
            velvetLog!(c"Reference sequence placed after a non-reference read!\n".as_ptr(),);
            velvetLog!(
                c">> Please re-order the filenames in your command line so as to have the reference sequence files before all the others\n".as_ptr(),
            );
            crate::src::globals::exit_debug(EXIT_FAILURE);
        }
        second_in_pair = (*(*reads).categories.offset(index as isize) as c_int % 2 != 0
            && isSecondInPair(reads, index) as c_int != 0) as c_int
            as boolean;
        if !(*table).kmerOccurenceTable.is_null() {
            inputSequenceIntoSplayTable(
                array,
                table,
                outfile,
                second_in_pair,
                *mapReferenceIDs.offset((index + 1 as IDnum) as isize),
                *mapCoords.offset((index + 1 as IDnum) as isize),
                *mapCount.offset((index + 1 as IDnum) as isize),
                index + 1 as IDnum,
            );
        } else {
            inputSequenceIntoSplayTable(
                array,
                table,
                outfile,
                second_in_pair,
                ::core::ptr::null_mut::<IDnum>(),
                ::core::ptr::null_mut::<Coordinate>(),
                0 as Coordinate,
                index + 1 as IDnum,
            );
        }
        index += 1;
    }
    destroyStringBuffer(annotationBuffer, 1 as boolean);
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Sequences loaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    fclose(outfile);
    if !mapReferenceIDs.is_null() {
        free(mapReferenceIDs as *mut c_void);
        free(mapCoords as *mut c_void);
        free(mapCount as *mut c_void);
    }
    if !referenceMasks.is_null() {
        free(referenceMasks as *mut c_void);
    }
    if !seqReadInfo.m_namesFilename.is_null() {
        free(seqReadInfo.m_namesFilename as *mut c_void);
    }
    velvetLog!(c"Done inputting sequences\n".as_ptr());
}

#[cfg(feature = "openmp")]
pub unsafe fn inputSequenceArrayIntoSplayTableAndArchive(
    mut reads: *mut ReadSet,
    mut table: *mut SplayTable,
    mut filename: *mut c_char,
    mut seqFilename: *mut c_char,
) {
    let mut index: IDnum = 0;
    let mut sequenceCount: IDnum = (*reads).readCount;
    let mut array: *mut TightString = ::core::ptr::null_mut::<TightString>();
    let mut outfile: *mut FILE = fopen(filename, c"w".as_ptr());
    let mut seqFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut kmerCount: IDnum = 0;
    let mut referenceSequenceCount: IDnum = 0 as IDnum;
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
    let mut seqReadInfo: SequencesReader = SequencesReader {
        m_seqFilename: ::core::ptr::null_mut::<c_char>(),
        m_pFile: ::core::ptr::null_mut::<FILE>(),
        m_sequences: ::core::ptr::null_mut::<ReadSet>(),
        m_bIsBinary: 0,
        m_namesFilename: ::core::ptr::null_mut::<c_char>(),
        m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader {
            m_numCategories: 0,
            m_magic: 0,
            m_bDoubleStrand: 0,
            m_bColor: 0,
            m_sequenceCnt: 0,
            m_timeStamp: 0,
            m_seqNuclStoreSize: 0,
            m_minSeqLen: 0,
            m_maxSeqLen: 0,
            m_totalSeqLen: 0,
            m_bFileWriteCompleted: 0,
        },
        m_numCategories: 0,
        m_currCategory: 0,
        m_minSeqLen: 0,
        m_maxSeqLen: 0,
        m_pReadBuffer: ::core::ptr::null_mut::<uint8_t>(),
        m_pReadBufEnd: ::core::ptr::null_mut::<uint8_t>(),
        m_readBufPos: 0,
        m_pCurrentReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_pNextReadPtr: ::core::ptr::null_mut::<uint8_t>(),
        m_currentNuclReadIdx: 0,
        m_currentReadLength: 0,
        m_refCnt: 0,
        m_bIsRef: 0,
        m_ppCurrString: ::core::ptr::null_mut::<*mut c_char>(),
    };
    memset(
        &raw mut seqReadInfo as *mut c_void,
        0,
        size_of::<SequencesReader>() as size_t,
    );
    if isCreateBinary() != 0 {
        seqReadInfo.m_bIsBinary = true_0 as boolean;
        seqReadInfo.m_pFile =
            openCnySeqForRead(seqFilename, &raw mut seqReadInfo.m_unifiedSeqFileHeader);
        if seqReadInfo.m_pFile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not open %s".as_ptr(),
                seqFilename,
            );
        }
        seqReadInfo.m_namesFilename = mallocOrExit3(
            strlen(seqFilename).wrapping_add(size_of::<[c_char; 7]>() as size_t),
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        sprintf!(
            seqReadInfo.m_namesFilename,
            c"%s.names".as_ptr(),
            seqFilename,
        );
        seqReadInfo.m_numCategories = seqReadInfo.m_unifiedSeqFileHeader.m_numCategories;
        seqReadInfo.m_minSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_minSeqLen;
        seqReadInfo.m_maxSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_maxSeqLen;
        seqReadInfo.m_bIsRef = false_0 as boolean;
        seqReadInfo.m_pReadBuffer = mallocOrExit3(
            (64 * 1024) as size_t,
            size_of::<uint8_t>() as size_t,
            c"uint8_t".as_ptr(),
        ) as *mut uint8_t;
        seqReadInfo.m_pReadBufEnd = ::core::ptr::null_mut::<uint8_t>();
        seqReadInfo.m_pCurrentReadPtr = seqReadInfo.m_pReadBufEnd;
        resetCnySeqCurrentRead(&raw mut seqReadInfo);
    } else {
        seqReadInfo.m_bIsBinary = false_0 as boolean;
    }
    let mut mapReferenceIDs: *mut *mut IDnum = ::core::ptr::null_mut::<*mut IDnum>();
    let mut mapCoords: *mut *mut Coordinate = ::core::ptr::null_mut::<*mut Coordinate>();
    let mut mapCount: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut line: [c_char; 5000] = [0; 5000];
    let mut c: c_int = 0;
    let mut seqID: IDnum = 0 as IDnum;
    let mut long_var: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    let mut maxCount: Coordinate = 20 as Coordinate;
    let mut counter: Coordinate = 0 as Coordinate;
    let mut referenceMasks: *mut *mut Mask = ::core::ptr::null_mut::<*mut Mask>();
    if outfile.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Couldn't write to file %s".as_ptr(),
            filename,
        );
    } else {
        velvetLog!(c"Writing into roadmap file %s...\n".as_ptr(), filename,);
    }
    index = 0 as IDnum;
    while index < (*reads).readCount
        && *(*reads).categories.offset(index as isize) as c_int == REFERENCE
    {
        referenceSequenceCount += 1;
        index += 1;
    }
    velvetFprintf!(
        outfile,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        sequenceCount as c_long,
        referenceSequenceCount as c_long,
        (*table).WORDLENGTH,
        (*table).double_strand as c_short as c_int,
    );
    if (*reads).tSequences.is_null() {
        convertSequences(reads);
    }
    gettimeofday(&raw mut start, NULL_0);
    array = (*reads).tSequences;
    if omp_get_max_threads() == 1 {
        omp_set_num_threads(2);
        omp_set_nested(0);
    } else {
        omp_set_nested(1);
    }
    initAnnotationBuffers();
    if referenceSequenceCount != 0
        && {
            let count = countReferenceKmers(reads, (*table).WORDLENGTH);
            if count >= IDnum::MAX as Coordinate {
                exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"The reference sequences are too long. You should recompile with the BIGASSEMBLY option (cf. manual)".as_ptr(),
            );
            }
            kmerCount = count as IDnum;
            kmerCount > 0 as IDnum
        }
    {
        (*table).kmerOccurenceTable = newKmerOccurenceTable(24 as c_short, (*table).WORDLENGTH);
        allocateKmerOccurences(kmerCount, (*table).kmerOccurenceTable);
        if seqReadInfo.m_bIsBinary != 0 {
            referenceMasks =
                scanBinaryReferenceSequences(&raw mut seqReadInfo, referenceSequenceCount);
            index = 0 as IDnum;
            while index < referenceSequenceCount {
                let mut cmpString: TightString = TightString {
                    sequence: ::core::ptr::null_mut::<Codon>(),
                    length: 0,
                };
                cmpString.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    size_of::<uint8_t>() as size_t,
                    c"uint8_t".as_ptr(),
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (size_of::<RefInfo>() as usize).wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    let mut refElem: RefInfo = RefInfo {
                        m_referenceID: 0,
                        m_pos: 0,
                    };
                    let mut refIdx: uint32_t = 0;
                    refIdx = 0 as uint32_t;
                    while refIdx < seqReadInfo.m_refCnt {
                        refElem.m_referenceID = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refElem.m_pos = readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx = refIdx.wrapping_add(1);
                    }
                }
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                free(cmpString.sequence as *mut c_void);
                index += 1;
            }
        } else {
            seqFile = fopen(seqFilename, c"r".as_ptr());
            if seqFile.is_null() {
                exitErrorf!(
                    EXIT_FAILURE,
                    true_0 as boolean,
                    c"Couldn't write to file %s".as_ptr(),
                    seqFilename,
                );
            } else {
                velvetLog!(c"Reading mapping info from file %s\n".as_ptr(), seqFilename,);
            }
            seqReadInfo.m_pFile = seqFile;
            referenceMasks = scanReferenceSequences(seqFile, referenceSequenceCount);
        }
        PRODUCING.store(true, Ordering::Release);
        crate::omp::sections(|section| {
            if section == 1 {
                bufferWritter(outfile);
            } else {
                crate::omp::for_each(
                    0 as IDnum,
                    (i64::from(referenceSequenceCount) - i64::from(0 as IDnum)).max(0),
                    1,
                    0 as u32,
                    |index| {
                        inputReferenceIntoSplayTable(
                            getTightStringInArray(array, index),
                            table,
                            outfile,
                            index + 1 as IDnum,
                            *referenceMasks.offset(index as isize),
                        );
                    },
                );
                for worker in (0..omp_get_max_threads()).rev() {
                    pushBufferCommit(worker);
                }
                PRODUCING.store(false, Ordering::Release);
            }
        });
        if !maskMemory.is_null() {
            destroyRecycleBin(maskMemory);
        }
        maskMemory = ::core::ptr::null_mut::<RecycleBin>();
        sortKmerOccurenceTable((*table).kmerOccurenceTable);
    }
    velvetLog!(c"Inputting sequences...\n".as_ptr());
    if !(*table).kmerOccurenceTable.is_null() {
        mapReferenceIDs = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            size_of::<*mut IDnum>() as size_t,
            c"IDnum*".as_ptr(),
        ) as *mut *mut IDnum;
        mapCoords = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            size_of::<*mut Coordinate>() as size_t,
            c"Coordinate *".as_ptr(),
        ) as *mut *mut Coordinate;
        mapCount = callocOrExit3(
            (sequenceCount + 1 as IDnum) as size_t,
            size_of::<Coordinate>() as size_t,
            c"Coordinate".as_ptr(),
        ) as *mut Coordinate;
        let mut refArray: *mut RefInfo = ::core::ptr::null_mut::<RefInfo>();
        if seqReadInfo.m_bIsBinary != 0 {
            let mut cmpString_0: TightString = TightString {
                sequence: ::core::ptr::null_mut::<Codon>(),
                length: 0,
            };
            seqID = referenceSequenceCount + 1 as IDnum;
            while seqID < sequenceCount + 1 as IDnum {
                cmpString_0.length = seqReadInfo.m_currentReadLength as IDnum;
                cmpString_0.sequence = mallocOrExit3(
                    (seqReadInfo.m_currentReadLength as size_t)
                        .wrapping_add(3 as size_t)
                        .wrapping_div(4 as size_t),
                    size_of::<uint8_t>() as size_t,
                    c"uint8_t".as_ptr(),
                ) as *mut uint8_t as *mut Codon;
                getCnySeqNucl(&raw mut seqReadInfo, cmpString_0.sequence as *mut uint8_t);
                if seqReadInfo.m_bIsRef != 0 {
                    seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
                    seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                        (size_of::<RefInfo>() as usize).wrapping_mul(seqReadInfo.m_refCnt as usize)
                            as isize,
                    );
                    if seqReadInfo.m_refCnt > c_int::MAX as uint32_t {
                        exitErrorf!(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            c"Invalid mapping count for sequence %ld in %s".as_ptr(),
                            seqID as c_long,
                            seqFilename,
                        );
                    }
                    refArray = callocOrExit3(
                        seqReadInfo.m_refCnt as size_t,
                        size_of::<RefInfo>() as size_t,
                        c"RefInfo".as_ptr(),
                    ) as *mut RefInfo;
                    let mut refIdx_0: uint32_t = 0;
                    refIdx_0 = 0 as uint32_t;
                    while refIdx_0 < seqReadInfo.m_refCnt {
                        (*refArray.offset(refIdx_0 as isize)).m_referenceID =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        (*refArray.offset(refIdx_0 as isize)).m_pos =
                            readCnySeqUint32(&raw mut seqReadInfo) as int32_t;
                        refIdx_0 = refIdx_0.wrapping_add(1);
                    }
                }
                free(cmpString_0.sequence as *mut c_void);
                counter = 0 as Coordinate;
                maxCount = 20 as Coordinate;
                let ref mut fresh14 = *mapReferenceIDs.offset(seqID as isize);
                *fresh14 = callocOrExit3(
                    maxCount as size_t,
                    size_of::<IDnum>() as size_t,
                    c"IDnum".as_ptr(),
                ) as *mut IDnum;
                let ref mut fresh15 = *mapCoords.offset(seqID as isize);
                *fresh15 = callocOrExit3(
                    maxCount as size_t,
                    size_of::<Coordinate>() as size_t,
                    c"Coordinate".as_ptr(),
                ) as *mut Coordinate;
                if seqReadInfo.m_bIsRef != 0 {
                    while counter < seqReadInfo.m_refCnt as Coordinate {
                        checkMapping(
                            (*refArray.offset(counter as isize)).m_referenceID as c_long,
                            (*refArray.offset(counter as isize)).m_pos as c_longlong,
                            referenceSequenceCount,
                            seqID,
                            seqFilename,
                        );
                        *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_referenceID as IDnum;
                        *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                            (*refArray.offset(counter as isize)).m_pos as Coordinate;
                        counter += 1;
                        if counter == maxCount {
                            maxCount = (maxCount as c_long * 2 as c_long) as Coordinate;
                            let ref mut fresh16 = *mapReferenceIDs.offset(seqID as isize);
                            *fresh16 = reallocOrExit4(
                                *mapReferenceIDs.offset(seqID as isize) as *mut c_void,
                                maxCount as size_t,
                                size_of::<IDnum>() as size_t,
                                c"IDnum".as_ptr(),
                            ) as *mut IDnum;
                            let ref mut fresh17 = *mapCoords.offset(seqID as isize);
                            *fresh17 = reallocOrExit4(
                                *mapCoords.offset(seqID as isize) as *mut c_void,
                                maxCount as size_t,
                                size_of::<Coordinate>() as size_t,
                                c"Coordinate".as_ptr(),
                            ) as *mut Coordinate;
                        }
                    }
                    free(refArray as *mut c_void);
                }
                *mapCount.offset(seqID as isize) = counter;
                advanceCnySeqCurrentRead(&raw mut seqReadInfo);
                seqID += 1;
            }
        } else {
            while !seqFile.is_null() && {
                c = getc(seqFile);
                c != EOF
            } {
                if c == '>' as i32 {
                    *mapCount.offset(seqID as isize) = counter;
                    counter = 0 as Coordinate;
                    maxCount = 20 as Coordinate;
                    (long_var, _) = readSequenceHeader(seqFile, &raw mut line as *mut c_char);
                    if long_var < 1 || long_var > sequenceCount as c_long {
                        exitErrorf!(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            c"Invalid sequence number %ld in %s".as_ptr(),
                            long_var,
                            seqFilename,
                        );
                    }
                    seqID = long_var as IDnum;
                    let ref mut fresh18 = *mapReferenceIDs.offset(seqID as isize);
                    *fresh18 = callocOrExit3(
                        maxCount as size_t,
                        size_of::<IDnum>() as size_t,
                        c"IDnum".as_ptr(),
                    ) as *mut IDnum;
                    let ref mut fresh19 = *mapCoords.offset(seqID as isize);
                    *fresh19 = callocOrExit3(
                        maxCount as size_t,
                        size_of::<Coordinate>() as size_t,
                        c"Coordinate".as_ptr(),
                    ) as *mut Coordinate;
                } else if c == 'M' as i32 {
                    fgets(&raw mut line as *mut c_char, MAXLINE, seqFile);
                    // Otherwise this is a letter of the sequence.
                    if sscanf!(
                        &raw mut line as *mut c_char,
                        c"\t%li\t%lli\n".as_ptr(),
                        &raw mut long_var,
                        &raw mut longlong_var,
                    ) != 2
                        || (*mapReferenceIDs.offset(seqID as isize)).is_null()
                    {
                        continue;
                    }
                    checkMapping(
                        long_var,
                        longlong_var,
                        referenceSequenceCount,
                        seqID,
                        seqFilename,
                    );
                    *(*mapReferenceIDs.offset(seqID as isize)).offset(counter as isize) =
                        long_var as IDnum;
                    *(*mapCoords.offset(seqID as isize)).offset(counter as isize) =
                        longlong_var as Coordinate;
                    counter += 1;
                    if counter == maxCount {
                        maxCount = (maxCount as c_long * 2 as c_long) as Coordinate;
                        let ref mut fresh20 = *mapReferenceIDs.offset(seqID as isize);
                        *fresh20 = reallocOrExit4(
                            *mapReferenceIDs.offset(seqID as isize) as *mut c_void,
                            maxCount as size_t,
                            size_of::<IDnum>() as size_t,
                            c"IDnum".as_ptr(),
                        ) as *mut IDnum;
                        let ref mut fresh21 = *mapCoords.offset(seqID as isize);
                        *fresh21 = reallocOrExit4(
                            *mapCoords.offset(seqID as isize) as *mut c_void,
                            maxCount as size_t,
                            size_of::<Coordinate>() as size_t,
                            c"Coordinate".as_ptr(),
                        ) as *mut Coordinate;
                    }
                }
            }
        }
    }
    if !seqFile.is_null() {
        *mapCount.offset(seqID as isize) = counter;
        fclose(seqFile);
    }
    if seqReadInfo.m_bIsBinary != 0 {
        if !seqReadInfo.m_pReadBuffer.is_null() {
            free(seqReadInfo.m_pReadBuffer as *mut c_void);
        }
        fclose(seqReadInfo.m_pFile);
    }
    PRODUCING.store(true, Ordering::Release);
    crate::omp::sections(|section| {
        if section == 1 {
            bufferWritter(outfile);
        } else {
            crate::omp::for_each(
                referenceSequenceCount,
                (i64::from(sequenceCount) - i64::from(referenceSequenceCount)).max(0),
                1,
                0 as u32,
                |index| {
                    let mut second_in_pair: boolean = 0;
                    if index % 1000000 as IDnum == 0 as IDnum {
                        velvetLog!(
                            c"Inputting sequence %li / %li\n".as_ptr(),
                            index as c_long,
                            sequenceCount as c_long,
                        );
                    }
                    if *(*reads).categories.offset(index as isize) as c_int == REFERENCE {
                        velvetLog!(
                            c"Reference sequence placed after a non-reference read!\n".as_ptr(),
                        );
                        velvetLog!(
                        c">> Please re-order the filenames in your command line so as to have the reference sequence files before all the others\n".as_ptr(),
                    );
                        crate::src::globals::exit_debug(EXIT_FAILURE);
                    }
                    second_in_pair = (*(*reads).categories.offset(index as isize) as c_int % 2 != 0
                        && isSecondInPair(reads, index) as c_int != 0)
                        as c_int as boolean;
                    if !(*table).kmerOccurenceTable.is_null() {
                        inputSequenceIntoSplayTable(
                            array,
                            table,
                            outfile,
                            second_in_pair,
                            *mapReferenceIDs.offset((index + 1 as IDnum) as isize),
                            *mapCoords.offset((index + 1 as IDnum) as isize),
                            *mapCount.offset((index + 1 as IDnum) as isize),
                            index + 1 as IDnum,
                        );
                    } else {
                        inputSequenceIntoSplayTable(
                            array,
                            table,
                            outfile,
                            second_in_pair,
                            ::core::ptr::null_mut::<IDnum>(),
                            ::core::ptr::null_mut::<Coordinate>(),
                            0 as Coordinate,
                            index + 1 as IDnum,
                        );
                    }
                },
            );
            for worker in (0..omp_get_max_threads()).rev() {
                pushBufferCommit(worker);
            }
            PRODUCING.store(false, Ordering::Release);
        }
    });
    destroyAnnotationBuffers();
    gettimeofday(&raw mut end, NULL_0);
    diff.tv_sec = end.tv_sec - start.tv_sec;
    diff.tv_usec = end.tv_usec - start.tv_usec;
    if diff.tv_usec < 0 as c_long {
        diff.tv_sec -= 1;
        diff.tv_usec += 1000000 as c_long;
    }
    velvetLog!(
        c" === Sequences loaded in %ld.%06ld s\n".as_ptr(),
        diff.tv_sec,
        diff.tv_usec,
    );
    fclose(outfile);
    if !mapReferenceIDs.is_null() {
        free(mapReferenceIDs as *mut c_void);
        free(mapCoords as *mut c_void);
        free(mapCount as *mut c_void);
    }
    if !referenceMasks.is_null() {
        free(referenceMasks as *mut c_void);
    }
    if !seqReadInfo.m_namesFilename.is_null() {
        free(seqReadInfo.m_namesFilename as *mut c_void);
    }
    velvetLog!(c"Done inputting sequences\n".as_ptr());
}

pub use crate::src::globals::CATEGORIES;

pub use crate::src::graphStats::mask_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::kmerOccurenceTable::kmerOccurenceTable_st;
pub use crate::src::kmerOccurenceTable::kmerOccurence_st;
pub use crate::src::readSet::refInfo_st;
pub use crate::src::recycleBin::recycleBin_st;
pub use crate::src::splay::splayNode_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    collector = ::core::ptr::null_mut();
    maskMemory = ::core::ptr::null::<RecycleBin>() as *mut RecycleBin;
    #[cfg(not(feature = "openmp"))]
    {
        annotationBuffer = ::core::ptr::null::<StringBuffer>() as *mut StringBuffer;
    }
    #[cfg(feature = "openmp")]
    {
        annotationBuffer = ::core::ptr::null::<*mut StringBuffer>() as *mut *mut StringBuffer;
    }
    #[cfg(feature = "openmp")]
    {
        annotationBufferW = ::core::ptr::null::<*mut StringBuffer>() as *mut *mut StringBuffer;
    }
    #[cfg(feature = "openmp")]
    {
        nbPush = ::core::ptr::null::<c_int>() as *mut c_int;
    }
    #[cfg(feature = "openmp")]
    {
        annotationReady = std::ptr::null_mut();
    }
}
