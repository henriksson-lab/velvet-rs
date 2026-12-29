// Rust translation of Velvet src/kmerOccurenceTable.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2010 Daniel Zerbino (zerbino@ebi.ac.uk)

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
use crate::src::kmer::{compareKmers, copyKmers, getKmerKey, resetKeyFilter};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::kmer_h::{kmer_st, Kmer};

pub use crate::src::globals::KmerKey;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct kmerOccurence_st {
    pub position: IDnum,
    pub nodeID: IDnum,
    pub offset: IDnum,
    pub kmer: Kmer,
}

pub type KmerOccurence = kmerOccurence_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmerOccurenceTable_st {
    pub kmerTable: *mut KmerOccurence,
    pub kmerOccurencePtr: *mut KmerOccurence,
    pub accelerationTable: *mut IDnum,
    pub kmerTableSize: IDnum,
    pub kmerOccurenceIndex: IDnum,
    pub accelerationShift: c_short,
    pub accelerationBits: c_short,
}

pub type KmerOccurenceTable = kmerOccurenceTable_st;

pub unsafe extern "C" fn compareKmerOccurences(
    mut A: *const c_void,
    mut B: *const c_void,
) -> c_int {
    let mut a: *mut KmerOccurence = A as *mut KmerOccurence;
    let mut b: *mut KmerOccurence = B as *mut KmerOccurence;
    return compareKmers(&raw mut (*a).kmer, &raw mut (*b).kmer);
}

#[inline]
unsafe fn keyInAccelerationTable(
    mut kmer: *mut Kmer,
    mut table: *mut KmerOccurenceTable,
) -> KmerKey {
    return getKmerKey(kmer);
}

pub unsafe fn findKmerInKmerOccurenceTable(
    mut kmer: *mut Kmer,
    mut table: *mut KmerOccurenceTable,
) -> *mut KmerOccurence {
    let mut array: *mut KmerOccurence = (*table).kmerTable;
    let mut key: KmerKey = keyInAccelerationTable(kmer, table);
    let mut leftIndex: Coordinate = 0;
    let mut rightIndex: Coordinate = 0;
    let mut middleIndex: Coordinate = 0;
    let mut diff: c_int = 0;
    if !(*table).accelerationTable.is_null() {
        leftIndex = *(*table).accelerationTable.offset(key as isize) as Coordinate;
        rightIndex = *(*table)
            .accelerationTable
            .offset(key.wrapping_add(1 as KmerKey) as isize) as Coordinate;
    } else {
        leftIndex = 0 as Coordinate;
        rightIndex = (*table).kmerTableSize as Coordinate;
    }
    loop {
        middleIndex = (rightIndex + leftIndex) / 2 as Coordinate;
        if leftIndex >= rightIndex {
            return ::core::ptr::null_mut::<KmerOccurence>();
        }
        diff = compareKmers(&raw mut (*array.offset(middleIndex as isize)).kmer, kmer);
        if diff == 0 {
            middleIndex = (middleIndex as c_long
                - (*array.offset(middleIndex as isize)).offset as c_long)
                as Coordinate;
            return array.offset(middleIndex as isize) as *mut KmerOccurence;
        } else if leftIndex == middleIndex {
            return ::core::ptr::null_mut::<KmerOccurence>();
        } else if diff > 0 {
            rightIndex = middleIndex;
        } else {
            leftIndex = middleIndex;
        }
    }
}

pub unsafe fn newKmerOccurenceTable(
    mut accelerationBits: c_short,
    mut wordLength: c_int,
) -> *mut KmerOccurenceTable {
    let mut kmerTable: *mut KmerOccurenceTable = mallocOrExit3(
        1 as size_t,
        size_of::<KmerOccurenceTable>() as size_t,
        c"KmerOccurenceTable".as_ptr(),
    ) as *mut KmerOccurenceTable;
    if accelerationBits as c_int > 2 * wordLength {
        accelerationBits = (2 * wordLength) as c_short;
    }
    if accelerationBits as c_int > 32 {
        accelerationBits = 32 as c_short;
    }
    if accelerationBits as c_int > 0 {
        resetKeyFilter(accelerationBits as c_int);
        (*kmerTable).accelerationBits = accelerationBits;
        (*kmerTable).accelerationTable = callocOrExit3(
            ((1 as c_int as size_t) << accelerationBits as c_int).wrapping_add(1 as size_t),
            size_of::<IDnum>() as size_t,
            c"IDnum".as_ptr(),
        ) as *mut IDnum;
        (*kmerTable).accelerationShift =
            (2 as c_short as c_int * wordLength - accelerationBits as c_int) as c_short;
    } else {
        (*kmerTable).accelerationBits = 0 as c_short;
        (*kmerTable).accelerationTable = ::core::ptr::null_mut::<IDnum>();
        (*kmerTable).accelerationShift = 0 as c_short;
    }
    return kmerTable;
}

pub unsafe fn allocateKmerOccurences(mut kmerCount: IDnum, mut table: *mut KmerOccurenceTable) {
    let mut kmerOccurences: *mut KmerOccurence = callocOrExit3(
        (kmerCount + 1 as IDnum) as size_t,
        size_of::<KmerOccurence>() as size_t,
        c"KmerOccurence".as_ptr(),
    ) as *mut KmerOccurence;
    (*kmerOccurences.offset(kmerCount as isize)).position = -(1) as IDnum;
    (*kmerOccurences.offset(kmerCount as isize)).nodeID = 0 as IDnum;
    (*table).kmerTable = kmerOccurences;
    (*table).kmerTableSize = kmerCount;
    (*table).kmerOccurencePtr = kmerOccurences;
    (*table).kmerOccurenceIndex = 0 as IDnum;
}

#[cfg(not(feature = "openmp"))]
pub unsafe fn recordKmerOccurence(
    mut kmer: *mut Kmer,
    mut nodeID: IDnum,
    mut position: Coordinate,
    mut table: *mut KmerOccurenceTable,
) {
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let fresh6 = (*table).kmerOccurencePtr;
    (*table).kmerOccurencePtr = (*table).kmerOccurencePtr.offset(1);
    kmerOccurence = fresh6;
    (*table).kmerOccurenceIndex += 1;
    copyKmers(&raw mut (*kmerOccurence).kmer, kmer);
    (*kmerOccurence).nodeID = nodeID;
    (*kmerOccurence).position = position as IDnum;
}

#[cfg(feature = "openmp")]
pub unsafe fn recordKmerOccurence(
    mut kmer: *mut Kmer,
    mut nodeID: IDnum,
    mut position: Coordinate,
    mut table: *mut KmerOccurenceTable,
) {
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    crate::omp::critical(|| {
        let fresh6 = (*table).kmerOccurencePtr;
        (*table).kmerOccurencePtr = (*table).kmerOccurencePtr.offset(1);
        kmerOccurence = fresh6;
        (*table).kmerOccurenceIndex += 1;
    });
    copyKmers(&raw mut (*kmerOccurence).kmer, kmer);
    (*kmerOccurence).nodeID = nodeID;
    (*kmerOccurence).position = position as IDnum;
}

pub unsafe fn sortKmerOccurenceTable(mut table: *mut KmerOccurenceTable) {
    let mut lastHeader: KmerKey = 0 as KmerKey;
    let mut header: KmerKey = 0;
    let mut accelPtr: *mut IDnum = ::core::ptr::null_mut::<IDnum>();
    let mut kmerOccurenceIndex: IDnum = 0;
    let mut kmerOccurence: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    let mut previous: *mut KmerOccurence = ::core::ptr::null_mut::<KmerOccurence>();
    velvetLog!(c"Sorting kmer occurence table ... \n".as_ptr());
    // Masked k-mers were counted but not recorded: their blank entries would
    // pass for poly-A.
    (*table).kmerTableSize = (*table).kmerOccurenceIndex;
    // This is the largest array of a run, so it is sorted in place. Equal k-mers
    // are put in the order of their sequences, whichever thread came first.
    if (*table).kmerTableSize > 0 {
        core::slice::from_raw_parts_mut((*table).kmerTable, (*table).kmerTableSize as usize)
            .sort_unstable_by(|a, b| {
                compareKmerOccurences((&raw const *a).cast(), (&raw const *b).cast())
                    .cmp(&0)
                    .then_with(|| {
                        ({ a.nodeID })
                            .unsigned_abs()
                            .cmp(&{ b.nodeID }.unsigned_abs())
                            .then({ a.position }.cmp(&{ b.position }))
                    })
            });
    }
    velvetLog!(c"Sorting done.\n".as_ptr());
    velvetLog!(c"Computing acceleration table... \n".as_ptr());
    if !(*table).accelerationTable.is_null() {
        accelPtr = (*table).accelerationTable;
        *accelPtr = 0 as IDnum;
        kmerOccurenceIndex = 0 as IDnum;
        while kmerOccurenceIndex < (*table).kmerTableSize {
            header = keyInAccelerationTable(
                &raw mut (*(*table).kmerTable.offset(kmerOccurenceIndex as isize)).kmer,
                table,
            );
            while lastHeader < header {
                lastHeader = lastHeader.wrapping_add(1);
                accelPtr = accelPtr.offset(1);
                *accelPtr = kmerOccurenceIndex;
            }
            kmerOccurenceIndex += 1;
        }
        while lastHeader < (1 as KmerKey) << (*table).accelerationBits as c_int {
            lastHeader = lastHeader.wrapping_add(1);
            accelPtr = accelPtr.offset(1);
            *accelPtr = (*table).kmerTableSize;
        }
    }
    velvetLog!(c"Computing offsets... \n".as_ptr());
    kmerOccurence = (*table).kmerTable;
    previous = ::core::ptr::null_mut::<KmerOccurence>();
    kmerOccurenceIndex = 0 as IDnum;
    while kmerOccurenceIndex < (*table).kmerTableSize {
        if !previous.is_null()
            && compareKmerOccurences(kmerOccurence as *const c_void, previous as *const c_void) == 0
        {
            (*kmerOccurence).offset = (*previous).offset + 1 as IDnum;
        }
        previous = kmerOccurence;
        kmerOccurence = kmerOccurence.offset(1);
        kmerOccurenceIndex += 1;
    }
}

pub unsafe fn getNextKmerOccurence(mut current: *mut KmerOccurence) -> *mut KmerOccurence {
    let mut next: *mut KmerOccurence = current.offset(1 as isize);
    if (*next).nodeID == 0 as IDnum || (*next).offset == 0 as IDnum {
        return ::core::ptr::null_mut::<KmerOccurence>();
    } else {
        return next;
    };
}

pub unsafe fn destroyKmerOccurenceTable(mut kmerTable: *mut KmerOccurenceTable) {
    if kmerTable.is_null() {
        return;
    }
    free((*kmerTable).kmerTable as *mut c_void);
    free((*kmerTable).accelerationTable as *mut c_void);
    free(kmerTable as *mut c_void);
}

pub unsafe fn getKmerOccurenceNodeID(mut occurence: *mut KmerOccurence) -> IDnum {
    return (*occurence).nodeID;
}

pub unsafe fn getKmerOccurencePosition(mut occurence: *mut KmerOccurence) -> Coordinate {
    return (*occurence).position as Coordinate;
}
