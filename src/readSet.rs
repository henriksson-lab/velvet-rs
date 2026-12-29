// Rust translation of Velvet src/readSet.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::autoOpen::{closeFileAuto, openFileAuto};
#[allow(unused_imports)]
use crate::src::binarySequences::{
    closeCnySeqForWrite, cnySeqInsertEnd, cnySeqInsertNucleotideString, cnySeqInsertSequenceName,
    cnySeqInsertStart, inputCnySeqFileStart, openCnySeqForWrite,
};
#[allow(unused_imports)]
use crate::src::recycleBin::{allocatePointer, newRecycleBin};
#[allow(unused_imports)]
use crate::src::tightString::{
    getLength, getTightStringInArray, newTightStringArrayFromStringArray,
};
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3, reallocOrExit4};

pub type C2RustUnnamed = c_uint;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub type Codon = c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;

pub type Mask = mask_st;

pub type SequencesWriter = sequencesWriter_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct sequencesWriter_st {
    pub m_pFile: *mut FILE,
    pub m_nameFile: *mut FILE,
    pub m_unifiedSeqFileHeader: CnyUnifiedSeqFileHeader,
    pub m_insertStartIndex: uint64_t,
    pub m_insertLength: uint64_t,
    pub m_insertLengthIndex: uint64_t,
    pub m_insertCurrentIndex: uint64_t,
    pub m_hostBuffersInUse: uint32_t,
    pub m_fileSegmentWriteIdx: uint32_t,
    pub m_pWriteBuffer: [*mut uint8_t; 3],
    pub m_pHostBufPtr: *mut uint8_t,
    pub m_pHostLengthBufPtr: *mut uint8_t,
    pub m_pHostLengthBufPtrMax: *mut uint8_t,
    pub m_pHostBufPtrMax: *mut uint8_t,
    pub m_hostBufferFilePos: [int64_t; 3],
    pub m_refInfoHead: *mut RefInfoList,
    pub m_refCnt: uint32_t,
    pub m_bIsRef: boolean,
    pub m_referenceMask: *mut *mut Mask,
    pub m_current: *mut Mask,
    pub m_position: Coordinate,
    pub m_openMask: boolean,
    pub m_maskMemory: *mut RecycleBin,
}

pub type RecycleBin = recycleBin_st;

pub type RefInfoList = refInfoList_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct refInfoList_st {
    pub m_elem: RefInfo,
    pub next: *mut refInfoList_st,
}

pub type RefInfo = refInfo_st;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct refInfo_st {
    pub m_referenceID: int32_t,
    pub m_pos: int32_t,
}

pub type ReferenceCoordinateTable = referenceCoordinateTable_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct referenceCoordinateTable_st {
    pub array: *mut ReferenceCoordinate,
    pub arrayLength: IDnum,
}

pub type ReferenceCoordinate = referenceCoordinate_st;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct referenceCoordinate_st {
    pub name: *mut c_char,
    pub start: Coordinate,
    pub finish: Coordinate,
    pub referenceID: IDnum,
    pub counter: IDnum,
    pub positive_strand: boolean,
}

pub type voidp = *mut c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct FileGZOrAuto {
    pub gzFile: gzFile,
    pub autoFile: *mut AutoFile,
}

pub use crate::src::autoOpen::AutoFile;

pub const EOF: c_int = -1;

pub const SEEK_CUR: c_int = 1;

/// SAM flags of secondary and supplementary alignments. They repeat a read, or
/// part of it, that has a record of its own.
const REPEATED_READ: c_int = 0x100 | 0x800;

pub const VERSION_NUMBER: c_int = 1;

pub const RELEASE_NUMBER: c_int = 2;

pub const UPDATE_NUMBER: c_int = 10;

pub const LONG: c_int = 2 * CATEGORIES;

pub const LONG_PAIRED: c_int = 2 * CATEGORIES + 1;

pub const REFERENCE: c_int = 2 * CATEGORIES + 2;

unsafe fn allocateMask(mut seqWriteInfo: *mut SequencesWriter) -> *mut Mask {
    if (*seqWriteInfo).m_maskMemory.is_null() {
        (*seqWriteInfo).m_maskMemory = newRecycleBin(size_of::<Mask>() as size_t, 10000);
    }
    return allocatePointer((*seqWriteInfo).m_maskMemory) as *mut Mask;
}

unsafe fn newMask(mut seqWriteInfo: *mut SequencesWriter, mut position: Coordinate) -> *mut Mask {
    let mut mask: *mut Mask = allocateMask(seqWriteInfo);
    (*mask).start = position;
    (*mask).finish = position;
    (*mask).next = ::core::ptr::null_mut::<Mask>();
    return mask;
}

pub static mut createBinary: boolean = false_0 as boolean;

pub unsafe fn isCreateBinary() -> boolean {
    return createBinary;
}

pub unsafe fn setCreateBinary(mut val: boolean) {
    createBinary = val;
}

pub unsafe fn newReadSet() -> *mut ReadSet {
    let mut rs: *mut ReadSet = callocOrExit3(
        1 as size_t,
        size_of::<ReadSet>() as size_t,
        c"ReadSet".as_ptr(),
    ) as *mut ReadSet;
    return rs;
}

static mut reference_coordinate_double_strand: Coordinate = true_0 as Coordinate;

unsafe extern "C" fn compareRefCoords(mut ptrA: *const c_void, mut ptrB: *const c_void) -> c_int {
    let mut A: *mut ReferenceCoordinate = ptrA as *mut ReferenceCoordinate;
    let mut B: *mut ReferenceCoordinate = ptrB as *mut ReferenceCoordinate;
    let mut comp: c_int = strcmp((*A).name, (*B).name);
    if comp != 0 {
        return comp;
    } else if reference_coordinate_double_strand == 0
        && (*A).positive_strand as c_int != (*B).positive_strand as c_int
    {
        return if (*A).positive_strand as c_int > (*B).positive_strand as c_int {
            1
        } else {
            -(1)
        };
    } else if (*A).finish > -(1) as Coordinate && (*A).finish < (*B).start {
        return -(1);
    } else if (*B).finish > -(1) as Coordinate && (*A).start > (*B).finish {
        return 1;
    } else {
        return 0;
    };
}

unsafe fn newReferenceCoordinateTable() -> *mut ReferenceCoordinateTable {
    let mut table: *mut ReferenceCoordinateTable = callocOrExit3(
        1 as size_t,
        size_of::<ReferenceCoordinateTable>() as size_t,
        c"ReferenceCoordinateTable".as_ptr(),
    ) as *mut ReferenceCoordinateTable;
    (*table).array = ::core::ptr::null_mut::<ReferenceCoordinate>();
    (*table).arrayLength = 0 as IDnum;
    return table;
}

unsafe fn printReferenceCoordinateTableStats(mut table: *mut ReferenceCoordinateTable) {
    let mut index: IDnum = 0;
    let mut counter: IDnum = 0 as IDnum;
    velvetLog!(c"Reference mapping counters\n".as_ptr());
    velvetLog!(c"Name\tRead mappings\n".as_ptr());
    index = 0 as IDnum;
    while index < (*table).arrayLength {
        velvetLog!(
            c"%s\t%li\n".as_ptr(),
            (*(*table).array.offset(index as isize)).name,
            (*(*table).array.offset(index as isize)).counter as c_long,
        );
        counter =
            (counter as IDnum + (*(*table).array.offset(index as isize)).counter as IDnum) as IDnum;
        index += 1;
    }
    if counter == 0 as IDnum {
        velvetLog!(
            c"WARNING: None of your read mappings recognized the reference sequence!\n".as_ptr(),
        );
        velvetLog!(
            c"Double check that the names are identical between reference fasta headers and SAM/BAM sequences.\n".as_ptr(),
        );
    }
}

unsafe fn destroyReferenceCoordinateTable(mut table: *mut ReferenceCoordinateTable) {
    let mut index: IDnum = 0;
    if !(*table).array.is_null() {
        printReferenceCoordinateTableStats(table);
        index = 0 as IDnum;
        while index < (*table).arrayLength {
            free((*(*table).array.offset(index as isize)).name as *mut c_void);
            index += 1;
        }
        free((*table).array as *mut c_void);
    }
    free(table as *mut c_void);
}

/// Makes room for one more entry, doubling the array whenever it is full.
unsafe fn resizeReferenceCoordinateTable(mut table: *mut ReferenceCoordinateTable) {
    let length = (*table).arrayLength;
    if length & (length - 1) == 0 as IDnum || length == 0 as IDnum {
        (*table).array = reallocOrExit4(
            (*table).array as *mut c_void,
            if length == 0 { 1 } else { 2 * length as size_t },
            size_of::<ReferenceCoordinate>() as size_t,
            c"ReferenceCoordinate".as_ptr(),
        ) as *mut ReferenceCoordinate;
    }
}

unsafe fn findReferenceCoordinate(
    mut table: *mut ReferenceCoordinateTable,
    mut name: *mut c_char,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut positive_strand: boolean,
) -> *mut ReferenceCoordinate {
    let mut array: *mut ReferenceCoordinate = (*table).array;
    let mut refCoord: ReferenceCoordinate = ReferenceCoordinate {
        name: ::core::ptr::null_mut::<c_char>(),
        start: 0,
        finish: 0,
        referenceID: 0,
        counter: 0,
        positive_strand: 0,
    };
    let mut leftIndex: Coordinate = 0 as Coordinate;
    let mut rightIndex: Coordinate = ((*table).arrayLength - 1 as IDnum) as Coordinate;
    let mut middleIndex: Coordinate = 0;
    refCoord.name = name;
    refCoord.start = start;
    refCoord.finish = finish;
    refCoord.referenceID = 0 as IDnum;
    refCoord.positive_strand = positive_strand;
    loop {
        middleIndex = (rightIndex + leftIndex) / 2 as Coordinate;
        if leftIndex > rightIndex {
            return ::core::ptr::null_mut::<ReferenceCoordinate>();
        } else if compareRefCoords(
            array.offset(middleIndex as isize) as *mut ReferenceCoordinate as *const c_void,
            &raw mut refCoord as *const c_void,
        ) == 0
        {
            return array.offset(middleIndex as isize) as *mut ReferenceCoordinate;
        } else if leftIndex == middleIndex {
            // Upstream never looks at the last entry of the table.
            if compareRefCoords(
                array.offset(rightIndex as isize) as *const c_void,
                &raw mut refCoord as *const c_void,
            ) == 0
            {
                return array.offset(rightIndex as isize);
            }
            return ::core::ptr::null_mut::<ReferenceCoordinate>();
        } else if compareRefCoords(
            array.offset(middleIndex as isize) as *mut ReferenceCoordinate as *const c_void,
            &raw mut refCoord as *const c_void,
        ) > 0
        {
            rightIndex = middleIndex;
        } else {
            leftIndex = middleIndex;
        }
    }
}

unsafe fn addReferenceCoordinate(
    mut table: *mut ReferenceCoordinateTable,
    mut name: *mut c_char,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut positive_strand: boolean,
) {
    let mut refCoord: *mut ReferenceCoordinate = ::core::ptr::null_mut::<ReferenceCoordinate>();
    resizeReferenceCoordinateTable(table);
    let fresh16 = (*table).arrayLength;
    (*table).arrayLength = (*table).arrayLength + 1;
    refCoord = (*table).array.offset(fresh16 as isize) as *mut ReferenceCoordinate;
    (*refCoord).name = name;
    (*refCoord).start = start;
    (*refCoord).finish = finish;
    (*refCoord).referenceID = (*table).arrayLength;
    (*refCoord).positive_strand = positive_strand;
    (*refCoord).counter = 0 as IDnum;
}

/// Sorts the table for the binary search, which needs disjoint entries.
unsafe fn sortReferenceCoordinateTable(mut table: *mut ReferenceCoordinateTable) {
    qsort(
        (*table).array as *mut ReferenceCoordinate,
        (*table).arrayLength as size_t,
        compareRefCoords,
    );
    let mut index: IDnum = 1 as IDnum;
    while index < (*table).arrayLength {
        let B = (*table).array.offset(index as isize);
        let A = B.offset(-1);
        if compareRefCoords(A as *const c_void, B as *const c_void) >= 0 {
            velvetLog!(c"Overlapping reference coordinates:\n".as_ptr());
            for refCoord in [A, B] {
                velvetLog!(
                    c"%s:%lli-%lli\n".as_ptr(),
                    (*refCoord).name,
                    (*refCoord).start as c_longlong,
                    (*refCoord).finish as c_longlong,
                );
            }
            velvetLog!(c"Exiting...\n".as_ptr());
            crate::src::globals::exit_debug(1);
        }
        index += 1;
    }
}

unsafe fn velvetifySequence(mut str: *mut c_char, mut seqWriteInfo: *mut SequencesWriter) {
    let mut i: size_t = 0;
    let mut c: c_char = 0;
    let mut length: size_t = strlen(str);
    i = 0;
    while i < length {
        c = *str.offset(i as isize);
        match c as c_int {
            10 | 13 => {
                *str.offset(i as isize) = '\0' as i32 as c_char;
            }
            65 | 97 => {
                *str.offset(i as isize) = 'A' as i32 as c_char;
            }
            67 | 99 => {
                *str.offset(i as isize) = 'C' as i32 as c_char;
            }
            71 | 103 => {
                *str.offset(i as isize) = 'G' as i32 as c_char;
            }
            84 | 116 => {
                *str.offset(i as isize) = 'T' as i32 as c_char;
            }
            _ => {
                *str.offset(i as isize) = 'N' as i32 as c_char;
            }
        }
        if !(*seqWriteInfo).m_referenceMask.is_null() {
            if *str.offset(i as isize) as c_int == 'N' as i32 {
                if (*seqWriteInfo).m_openMask != 0 {
                    (*(*seqWriteInfo).m_current).finish += 1;
                } else if (*(*seqWriteInfo).m_referenceMask).is_null() {
                    *(*seqWriteInfo).m_referenceMask =
                        newMask(seqWriteInfo, (*seqWriteInfo).m_position);
                    (*seqWriteInfo).m_current = *(*seqWriteInfo).m_referenceMask;
                } else {
                    (*(*seqWriteInfo).m_current).next =
                        newMask(seqWriteInfo, (*seqWriteInfo).m_position);
                    (*seqWriteInfo).m_current = (*(*seqWriteInfo).m_current).next;
                }
                (*seqWriteInfo).m_openMask = true_0 as boolean;
                (*seqWriteInfo).m_position =
                    ((*seqWriteInfo).m_position as c_long + 1 as c_long) as Coordinate;
            } else if *str.offset(i as isize) as c_int != '\0' as i32 {
                (*seqWriteInfo).m_openMask = false_0 as boolean;
                (*seqWriteInfo).m_position =
                    ((*seqWriteInfo).m_position as c_long + 1 as c_long) as Coordinate;
            }
        }
        i += 1;
    }
}

unsafe fn reverseComplementSequence(mut str: *mut c_char) {
    let mut length: size_t = strlen(str);
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < length.wrapping_sub(1 as size_t).wrapping_sub(i) {
        let mut c: c_char = *str.offset(i as isize);
        *str.offset(i as isize) =
            *str.offset(length.wrapping_sub(1 as size_t).wrapping_sub(i) as isize);
        *str.offset(length.wrapping_sub(1 as size_t).wrapping_sub(i) as isize) = c;
        i = i.wrapping_add(1);
    }
    #[cfg(not(feature = "color"))]
    {
        i = 0 as size_t;
        while i < length {
            match *str.offset(i as isize) as c_int {
                65 | 97 => {
                    *str.offset(i as isize) = 'T' as i32 as c_char;
                }
                67 | 99 => {
                    *str.offset(i as isize) = 'G' as i32 as c_char;
                }
                71 | 103 => {
                    *str.offset(i as isize) = 'C' as i32 as c_char;
                }
                _ => {
                    *str.offset(i as isize) = 'A' as i32 as c_char;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

unsafe fn writeFastaSequence(mut outfile: *mut FILE, mut str: *const c_char) {
    let mut length: size_t = strlen(str);
    let mut start: size_t = 0;
    start = 0 as size_t;
    while start < length {
        velvetFprintf!(
            outfile,
            c"%.60s\n".as_ptr(),
            str.offset(start as isize) as *const c_char,
        );
        start = (start as c_ulong).wrapping_add(60 as c_ulong) as size_t as size_t;
    }
}

pub unsafe fn convertSequences(mut rs: *mut ReadSet) {
    (*rs).tSequences = newTightStringArrayFromStringArray(
        (*rs).sequences,
        (*rs).readCount,
        &raw mut (*rs).tSeqMem,
    );
    (*rs).sequences = ::core::ptr::null_mut::<*mut c_char>();
}

unsafe fn int32(mut ptr: *const c_uchar) -> c_int {
    let mut x: c_int = *ptr.offset(3 as isize) as c_int;
    x = x << 8 as c_int | *ptr.offset(2 as isize) as c_int;
    x = x << 8 as c_int | *ptr.offset(1 as isize) as c_int;
    x = x << 8 as c_int | *ptr.offset(0 as isize) as c_int;
    return x;
}

pub unsafe fn goToEndOfLine(mut line: *mut c_char, mut file: *mut FILE) {
    let mut length: size_t = strlen(line);
    let mut c: c_int = if length > 0 as size_t {
        *line.offset(length.wrapping_sub(1 as size_t) as isize) as c_int
    } else {
        0
    };
    while c != '\n' as i32 && c != EOF {
        c = fgetc(file);
    }
}

/// Makes `*buffer` at least `needed` bytes long.
unsafe fn reserveChars(
    mut buffer: *mut *mut c_char,
    mut capacity: *mut size_t,
    mut needed: size_t,
) {
    if *capacity < needed {
        *capacity = needed.saturating_mul(2);
        *buffer = reallocOrExit4(
            *buffer as *mut c_void,
            *capacity,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
    }
}

/// Reads a line of any length, without its end. False at the end of the file.
unsafe fn readLine(
    mut file: *mut FILE,
    mut line: *mut *mut c_char,
    mut capacity: *mut size_t,
) -> bool {
    let mut length: size_t = 0;
    loop {
        reserveChars(line, capacity, length + 5000);
        let room = (*capacity - length).min(c_int::MAX as size_t);
        if fgets((*line).add(length), room as c_int, file).is_null() {
            if length == 0 {
                return false;
            }
            break;
        }
        let added = strlen((*line).add(length));
        length += added;
        if added + 1 < room || *(*line).add(length - 1) as c_int == '\n' as i32 {
            break;
        }
    }
    while length > 0
        && (*(*line).add(length - 1) as c_int == '\n' as i32
            || *(*line).add(length - 1) as c_int == '\r' as i32)
    {
        length -= 1;
    }
    *(*line).add(length) = 0;
    return true;
}

unsafe fn nextSequenceIndex(mut sequenceIndex: *mut IDnum) -> IDnum {
    let index = *sequenceIndex;
    if index == IDnum::MAX {
        exitErrorf!(
            EXIT_FAILURE,
            false_0,
            c"Too many sequences: Velvet needs recompiling with the BIGASSEMBLY option (cf. manual)"
                .as_ptr(),
        );
    }
    *sequenceIndex = index + 1;
    return index;
}

// Names are cut to 4000 characters: whatever reads them back has lines of 5000.
unsafe fn writeSeqName(
    mut seq_name: *mut c_char,
    mut seqWriteInfo: *mut SequencesWriter,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut name: [c_char; 5001] = [0; 5001];
    if isCreateBinary() != 0 {
        cnySeqInsertStart(seqWriteInfo);
        sprintf!(&raw mut name as *mut c_char, c">%.4000s".as_ptr(), seq_name,);
        let fresh14 = nextSequenceIndex(sequenceIndex);
        cnySeqInsertSequenceName(
            &raw mut name as *mut c_char,
            fresh14 as c_long as IDnum,
            seqWriteInfo,
            cat,
        );
    } else {
        let fresh15 = nextSequenceIndex(sequenceIndex);
        velvetFprintf!(
            (*seqWriteInfo).m_pFile,
            c">%.4000s\t%ld\t%d\n".as_ptr(),
            seq_name,
            fresh15 as c_long,
            cat as c_int,
        );
    };
}

unsafe fn writeSequence(mut seq: *mut c_char, mut seqWriteInfo: *mut SequencesWriter) {
    let mut str: [c_char; 100] = [0; 100];
    velvetifySequence(seq, seqWriteInfo);
    if isCreateBinary() != 0 {
        cnySeqInsertNucleotideString(seq, seqWriteInfo);
        cnySeqInsertEnd(seqWriteInfo);
    } else {
        let mut start: Coordinate = 0 as Coordinate;
        let length: size_t = strlen(seq);
        while start as size_t <= length {
            strncpy(
                &raw mut str as *mut c_char,
                seq.offset(start as isize),
                60 as size_t,
            );
            str[60 as usize] = '\0' as i32 as c_char;
            velvetFprintf!(
                (*seqWriteInfo).m_pFile,
                c"%s\n".as_ptr(),
                &raw mut str as *mut c_char,
            );
            start = (start as c_long + 60 as c_long) as Coordinate;
        }
    };
}

unsafe fn initFastX(mut seqWriteInfo: *mut SequencesWriter, mut cat: Category) {
    (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
    if isCreateBinary() as c_int != 0 && cat as c_int == REFERENCE {
        (*seqWriteInfo).m_referenceMask = callocOrExit3(
            1 as size_t,
            size_of::<*mut Mask>() as size_t,
            c"Mask*".as_ptr(),
        ) as *mut *mut Mask;
    }
    if isCreateBinary() != 0 {
        inputCnySeqFileStart(cat, seqWriteInfo);
    }
}

unsafe fn cleanupFastX(mut seqWriteInfo: *mut SequencesWriter, mut cat: Category) {
    if !(*seqWriteInfo).m_referenceMask.is_null() {
        free((*seqWriteInfo).m_referenceMask as *mut c_void);
        (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    }
}

unsafe fn readRawFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: c_int = 5000;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut counter: IDnum = 0 as IDnum;
    initFastX(seqWriteInfo, cat);
    if strcmp(filename, c"-".as_ptr()) != 0 {
        file = fopen(filename, c"r".as_ptr());
    } else {
        file = stdin();
    }
    if !file.is_null() {
        velvetLog!(c"Reading raw file %s\n".as_ptr(), filename,);
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if strlen(&raw mut line as *mut c_char) >= (maxline - 1) as size_t {
            velvetLog!(
                c"Raw sequence files cannot contain reads longer than %i bp\n".as_ptr(),
                maxline - 1,
            );
            crate::src::globals::exit_debug(1);
        }
        writeSeqName(
            c"RAW".as_ptr() as *mut c_char,
            seqWriteInfo,
            cat,
            sequenceIndex,
        );
        writeSequence(&raw mut line as *mut c_char, seqWriteInfo);
        counter += 1;
    }
    fclose(file);
    cleanupFastX(seqWriteInfo, cat);
    velvetLog!(c"%li reads found.\n".as_ptr(), counter as c_long,);
    velvetLog!(c"Done\n".as_ptr());
}

unsafe fn readRawGZFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut file: gzFile = ::core::ptr::null_mut::<FILE>();
    let maxline: c_int = 5000;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut counter: IDnum = 0 as IDnum;
    initFastX(seqWriteInfo, cat);
    if strcmp(filename, c"-".as_ptr()) != 0 {
        file = gzopen(filename, c"rb".as_ptr());
    } else {
        file = gzstdin();
    }
    if !file.is_null() {
        velvetLog!(c"Reading zipped raw sequence file %s\n".as_ptr(), filename,);
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    while !gzgets(file, &raw mut line as *mut c_char, maxline).is_null() {
        if strlen(&raw mut line as *mut c_char) >= (maxline - 1) as size_t {
            velvetLog!(
                c"Raw sequence files cannot contain reads longer than %i bp\n".as_ptr(),
                maxline - 1,
            );
            crate::src::globals::exit_debug(1);
        }
        writeSeqName(
            c"RAW".as_ptr() as *mut c_char,
            seqWriteInfo,
            cat,
            sequenceIndex,
        );
        writeSequence(&raw mut line as *mut c_char, seqWriteInfo);
        counter += 1;
    }
    gzclose(file);
    cleanupFastX(seqWriteInfo, cat);
    velvetLog!(c"%li reads found.\n".as_ptr(), counter as c_long,);
    velvetLog!(c"Done\n".as_ptr());
}

/// Records the reference sequence that `seq` holds. Its header is either
/// `>name:start-finish` or `>name`, both possibly followed by a comment.
unsafe fn fillReferenceCoordinateTable(
    mut seq: *mut kseq_t,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut start: c_longlong = -(1) as c_longlong;
    let mut finish: c_longlong = -(1) as c_longlong;
    let mut commentLength: size_t = (*seq).comment.l;
    let mut name: *mut c_char = callocOrExit3(
        (*seq)
            .name
            .l
            .wrapping_add(commentLength)
            .wrapping_add(2 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    strcpy(name, (*seq).name.s);
    // The name itself may contain colons and dashes.
    let mut colon: *mut c_char = name.add(strlen(name));
    while colon > name && *colon as c_int != ':' as i32 {
        colon = colon.offset(-1);
    }
    if *colon as c_int == ':' as i32
        && sscanf!(
            colon,
            c":%lld-%lld".as_ptr(),
            &raw mut start,
            &raw mut finish,
        ) == 2
        && start >= 0
        && finish >= 0
    {
        *colon = '\0' as i32 as c_char;
    } else {
        // Other punctuation that upstream accepts, such as `>name:start:finish`.
        let separators = c":-\r\n\t ".as_ptr();
        if commentLength > 0 as size_t {
            strcat(name, c" ".as_ptr());
            strcat(name, (*seq).comment.s);
        }
        let mut found: bool = false;
        if !strchr(name, ':' as i32).is_null() && !strtok(name, separators).is_null() {
            let first = strtok(::core::ptr::null_mut::<c_char>(), separators);
            let second = strtok(::core::ptr::null_mut::<c_char>(), separators);
            found = !second.is_null()
                && sscanf!(first, c"%lld".as_ptr(), &raw mut start) == 1
                && sscanf!(second, c"%lld".as_ptr(), &raw mut finish) == 1;
        }
        if !found {
            strcpy(name, (*seq).name.s);
            addReferenceCoordinate(
                refCoords,
                name,
                1 as Coordinate,
                -(1) as Coordinate,
                true_0 as boolean,
            );
            return;
        }
    }
    if start <= finish {
        addReferenceCoordinate(
            refCoords,
            name,
            start as Coordinate,
            finish as Coordinate,
            true_0 as boolean,
        );
    } else {
        addReferenceCoordinate(
            refCoords,
            name,
            finish as Coordinate,
            start as Coordinate,
            false_0 as boolean,
        );
    }
}

pub const FASTQ: c_int = 1;

pub const FASTA: c_int = 2;

pub const FASTA_GZ: c_int = 5;

pub const FASTQ_GZ: c_int = 6;

pub const SAM: c_int = 8;

pub const BAM: c_int = 9;

pub const RAW: c_int = 10;

pub const RAW_GZ: c_int = 11;

pub const AUTO: c_int = 12;

unsafe fn openFastXFile(mut fileType: c_int, mut filename: *mut c_char) -> gzFile {
    let mut file: gzFile = ::core::ptr::null_mut::<FILE>();
    let mut c: c_int = 0;
    if strcmp(filename, c"-".as_ptr()) == 0 {
        file = gzstdin();
    } else {
        file = gzopen(filename, c"rb".as_ptr());
    }
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    c = gzgetc(file);
    match fileType {
        FASTA | FASTA_GZ => {
            if c != EOF && c != '>' as i32 {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"%s does not seem to be in FastA format".as_ptr(),
                    filename,
                );
            }
        }
        FASTQ | FASTQ_GZ => {
            if c != EOF && c != '@' as i32 {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    c"%s does not seem to be in FastQ format".as_ptr(),
                    filename,
                );
            }
        }
        _ => {}
    }
    gzungetc(c, file);
    if !file.is_null() {
        let mut type_0: *mut c_char = ::core::ptr::null_mut::<c_char>();
        match fileType {
            FASTA | FASTA_GZ => {
                type_0 = c"FastA".as_ptr() as *mut c_char;
            }
            FASTQ | FASTQ_GZ => {
                type_0 = c"FastQ".as_ptr() as *mut c_char;
            }
            _ => {
                type_0 = c"".as_ptr() as *mut c_char;
            }
        }
        velvetLog!(c"Reading %s file %s;\n".as_ptr(), type_0, filename,);
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    return file;
}

pub unsafe fn fileGZOrAuto_read(
    mut kseq_file: FileGZOrAuto,
    mut ptr: *mut c_void,
    mut size: size_t,
) -> size_t {
    if !kseq_file.gzFile.is_null() {
        return gzread(kseq_file.gzFile, ptr as voidp, size as c_uint) as size_t;
    } else {
        return fread(ptr, 1 as size_t, size, (*kseq_file.autoFile).file) as size_t;
    };
}

pub unsafe fn fileGZOrAuto_close(mut kseq_file: FileGZOrAuto) {
    if !kseq_file.gzFile.is_null() {
        gzclose(kseq_file.gzFile);
    } else {
        closeFileAuto(kseq_file.autoFile);
    };
}

pub unsafe fn charToType(mut c: c_char) -> *const c_char {
    match c as c_int {
        62 => return c"FastA".as_ptr(),
        64 => return c"FastQ".as_ptr(),
        _ => return c"Unknown".as_ptr(),
    };
}

/// Reads the next record; false at the end of the file.
unsafe fn nextSequence(mut seq: *mut kseq_t, mut filename: *mut c_char) -> bool {
    let result = kseq_read(seq);
    if (*seq).seq.l > c_int::MAX as size_t {
        exitErrorf!(
            EXIT_FAILURE,
            false_0,
            c"Sequence '%.100s' of %s is too long".as_ptr(),
            (*seq).name.s,
            filename,
        );
    }
    if result < -(1) {
        exitErrorf!(
            EXIT_FAILURE,
            false_0,
            c"%s is truncated: sequence '%.100s' has fewer quality scores than nucleotides"
                .as_ptr(),
            filename,
            (*seq).name.s,
        );
    }
    return result >= 0;
}

unsafe fn readFastXFile(
    mut fileType: c_int,
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut seq: *mut kseq_t = ::core::ptr::null_mut::<kseq_t>();
    let mut file: FileGZOrAuto = FileGZOrAuto {
        gzFile: ::core::ptr::null_mut::<FILE>(),
        autoFile: ::core::ptr::null_mut::<AutoFile>(),
    };
    let mut counter: IDnum = 0 as IDnum;
    file.gzFile = ::core::ptr::null_mut::<FILE>();
    file.autoFile = ::core::ptr::null_mut::<AutoFile>();
    if fileType == AUTO {
        file.autoFile = openFileAuto(filename);
        if file.autoFile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Unable to open file '%s' in auto mode".as_ptr(),
                filename,
            );
        }
        velvetLog!(
            c"Reading file '%s' using '%s' as %s\n".as_ptr(),
            filename,
            (*file.autoFile).decompressor,
            charToType((*file.autoFile).first_char as c_char),
        );
    } else {
        file.gzFile = openFastXFile(fileType, filename);
    }
    initFastX(seqWriteInfo, cat);
    seq = kseq_init(file);
    while nextSequence(seq, filename) {
        counter += 1;
        if cat as c_int == REFERENCE {
            fillReferenceCoordinateTable(seq, refCoords);
        }
        writeSeqName((*seq).name.s, seqWriteInfo, cat, sequenceIndex);
        writeSequence((*seq).seq.s, seqWriteInfo);
    }
    kseq_destroy(seq);
    fileGZOrAuto_close(file);
    if cat as c_int == REFERENCE {
        sortReferenceCoordinateTable(refCoords);
    }
    cleanupFastX(seqWriteInfo, cat);
    velvetLog!(c"%li sequences found\n".as_ptr(), counter as c_long,);
    velvetLog!(c"Done\n".as_ptr());
}

unsafe fn readFastXPair(
    mut fileType: c_int,
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename1: *mut c_char,
    mut filename2: *mut c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut seq1: *mut kseq_t = ::core::ptr::null_mut::<kseq_t>();
    let mut seq2: *mut kseq_t = ::core::ptr::null_mut::<kseq_t>();
    let mut file1: FileGZOrAuto = FileGZOrAuto {
        gzFile: ::core::ptr::null_mut::<FILE>(),
        autoFile: ::core::ptr::null_mut::<AutoFile>(),
    };
    let mut file2: FileGZOrAuto = FileGZOrAuto {
        gzFile: ::core::ptr::null_mut::<FILE>(),
        autoFile: ::core::ptr::null_mut::<AutoFile>(),
    };
    let mut counter: IDnum = 0 as IDnum;
    if cat as c_int == REFERENCE {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Cannot read reference sequence in 'separate' read mode".as_ptr(),
        );
    }
    file1.autoFile = ::core::ptr::null_mut::<AutoFile>();
    file1.gzFile = ::core::ptr::null_mut::<FILE>();
    file2.gzFile = ::core::ptr::null_mut::<FILE>();
    file2.autoFile = ::core::ptr::null_mut::<AutoFile>();
    if fileType == AUTO {
        file1.autoFile = openFileAuto(filename1);
        if file1.autoFile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Unable to open file '%s' in auto mode".as_ptr(),
                filename1,
            );
        }
        velvetLog!(
            c"Reading file '%s' using '%s' as %s\n".as_ptr(),
            filename1,
            (*file1.autoFile).decompressor,
            charToType((*file1.autoFile).first_char as c_char),
        );
        file2.autoFile = openFileAuto(filename2);
        if file2.autoFile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Unable to open file '%s' in auto mode".as_ptr(),
                filename2,
            );
        }
        velvetLog!(
            c"Reading file '%s' using '%s' as %s\n".as_ptr(),
            filename2,
            (*file2.autoFile).decompressor,
            charToType((*file2.autoFile).first_char as c_char),
        );
    } else {
        file1.gzFile = openFastXFile(fileType, filename1);
        file2.gzFile = openFastXFile(fileType, filename2);
    }
    initFastX(seqWriteInfo, cat);
    seq1 = kseq_init(file1);
    seq2 = kseq_init(file2);
    while nextSequence(seq1, filename1) {
        counter += 1;
        writeSeqName((*seq1).name.s, seqWriteInfo, cat, sequenceIndex);
        writeSequence((*seq1).seq.s, seqWriteInfo);
        if !nextSequence(seq2, filename2) {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Right sequence file '%s' has too few sequences".as_ptr(),
                filename2,
            );
        }
        counter += 1;
        writeSeqName((*seq2).name.s, seqWriteInfo, cat, sequenceIndex);
        writeSequence((*seq2).seq.s, seqWriteInfo);
    }
    if nextSequence(seq2, filename2) {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Right sequence file '%s' has too many sequences".as_ptr(),
            filename2,
        );
    }
    kseq_destroy(seq1);
    kseq_destroy(seq2);
    fileGZOrAuto_close(file1);
    fileGZOrAuto_close(file2);
    cleanupFastX(seqWriteInfo, cat);
    velvetLog!(
        c"%li sequences found in total in the paired sequence files\n".as_ptr(),
        counter as c_long,
    );
    velvetLog!(c"Done\n".as_ptr());
}

/// Distance between the last base of a read and the end of a reference given in
/// reverse. Upstream is off by one, which loses mappings within repeats.
unsafe fn reversedPosition(
    mut refCoord: *mut ReferenceCoordinate,
    mut pos: Coordinate,
    mut seq: *mut c_char,
) -> Coordinate {
    return (*refCoord).finish + 1 as Coordinate - pos - strlen(seq) as Coordinate;
}

unsafe fn addMapping(
    mut orientation: boolean,
    mut pos: Coordinate,
    mut seq: *mut c_char,
    mut refCoord: *mut ReferenceCoordinate,
    mut buffer: *mut *mut c_char,
    mut seqWriteInfo: *mut SequencesWriter,
    mut refTail: *mut *mut RefInfoList,
    mut buffer_size: *mut size_t,
) {
    if isCreateBinary() != 0 {
        (*seqWriteInfo).m_bIsRef = true_0 as boolean;
        let mut refElem: *mut RefInfoList = callocOrExit3(
            1 as size_t,
            size_of::<RefInfoList>() as size_t,
            c"RefInfoList".as_ptr(),
        ) as *mut RefInfoList;
        if (*refCoord).positive_strand != 0 {
            (*refElem).m_elem.m_referenceID =
                (orientation as c_long * (*refCoord).referenceID as c_long) as int32_t;
            (*refElem).m_elem.m_pos = (pos - (*refCoord).start) as c_longlong as int32_t;
        } else {
            (*refElem).m_elem.m_referenceID =
                (-(orientation as c_int) as c_long * (*refCoord).referenceID as c_long) as int32_t;
            (*refElem).m_elem.m_pos = reversedPosition(refCoord, pos, seq) as int32_t;
        }
        (*refElem).next = ::core::ptr::null_mut::<refInfoList_st>();
        if (*seqWriteInfo).m_refInfoHead.is_null() {
            (*seqWriteInfo).m_refInfoHead = refElem;
        } else {
            (**refTail).next = refElem as *mut refInfoList_st;
        }
        *refTail = refElem;
        (*seqWriteInfo).m_refCnt = (*seqWriteInfo).m_refCnt.wrapping_add(1);
    } else {
        let length: size_t = strlen(*buffer);
        // Two 64-bit numbers and four other characters fit in 100.
        reserveChars(buffer, buffer_size, length + 100);
        if (*refCoord).positive_strand != 0 {
            sprintf!(
                (*buffer).add(length),
                c"M\t%li\t%lli\n".as_ptr(),
                orientation as c_long * (*refCoord).referenceID as c_long,
                (pos - (*refCoord).start) as c_longlong,
            );
        } else {
            sprintf!(
                (*buffer).add(length),
                c"M\t%li\t%lli\n".as_ptr(),
                -(orientation as c_int) as c_long * (*refCoord).referenceID as c_long,
                reversedPosition(refCoord, pos, seq) as c_longlong,
            );
        }
    }
    (*refCoord).counter += 1;
}

unsafe fn writeMappedSequence(
    mut sequenceIndex: *mut IDnum,
    mut cat: Category,
    mut prev_cat: Category,
    mut previous_seq: *mut c_char,
    mut previous_qname: *mut c_char,
    mut previous_qname_pairing: *mut c_char,
    mut buffer: *mut c_char,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut print_qname: [c_char; 5000] = [0; 5000];
    if isCreateBinary() != 0 {
        if prev_cat as c_int != cat as c_int {
            inputCnySeqFileStart(cat, seqWriteInfo);
            prev_cat = cat;
        }
        cnySeqInsertStart(seqWriteInfo);
        cnySeqInsertNucleotideString(previous_seq, seqWriteInfo);
        sprintf!(
            &raw mut print_qname as *mut c_char,
            c">%.4000s%s".as_ptr(),
            previous_qname,
            previous_qname_pairing,
        );
        let fresh12 = nextSequenceIndex(sequenceIndex);
        cnySeqInsertSequenceName(
            &raw mut print_qname as *mut c_char,
            fresh12 as c_long as IDnum,
            seqWriteInfo,
            cat,
        );
        cnySeqInsertEnd(seqWriteInfo);
    } else {
        let fresh13 = nextSequenceIndex(sequenceIndex);
        velvetFprintf!(
            (*seqWriteInfo).m_pFile,
            c">%.4000s%s\t%ld\t%d\n".as_ptr(),
            previous_qname,
            previous_qname_pairing,
            fresh13 as c_long,
            cat as c_int,
        );
        writeFastaSequence((*seqWriteInfo).m_pFile, previous_seq);
        velvetFprintf!((*seqWriteInfo).m_pFile, c"%s".as_ptr(), buffer,);
        strcpy(buffer, c"".as_ptr());
    };
}

unsafe fn readCigar(
    mut cigar: *mut c_char,
    mut orientation: boolean,
    mut pos: Coordinate,
    mut seq: *mut c_char,
    mut refCoord: *mut ReferenceCoordinate,
    mut buffer: *mut *mut c_char,
    mut seqWriteInfo: *mut SequencesWriter,
    mut refTail: *mut *mut RefInfoList,
    mut buffer_size: *mut size_t,
) {
    let mut cigar_num: c_longlong = 0;
    let mut cigar_index: size_t = 0;
    let mut cigar_length: size_t = strlen(cigar);
    let mut c: c_char = 0;
    if !(cigar_length == 1 as size_t && *cigar.offset(0 as isize) as c_int == '*' as i32) {
        cigar_num = 0 as c_longlong;
        cigar_index = 0;
        while cigar_index < cigar_length {
            c = *cigar.offset(cigar_index as isize);
            if c as c_int == 'M' as i32 || c as c_int == '=' as i32 || c as c_int == 'X' as i32 {
                if (*refCoord).finish < 0 as Coordinate || pos < (*refCoord).finish {
                    addMapping(
                        orientation,
                        pos,
                        seq,
                        refCoord,
                        buffer,
                        seqWriteInfo,
                        refTail,
                        buffer_size,
                    );
                }
                cigar_num = 0 as c_longlong;
            } else if c as c_int == 'S' as i32 || c as c_int == 'I' as i32 {
                pos = (pos as c_longlong - cigar_num) as Coordinate;
                cigar_num = 0 as c_longlong;
            } else if c as c_int == 'D' as i32 || c as c_int == 'N' as i32 {
                pos = (pos as c_longlong + cigar_num) as Coordinate;
                cigar_num = 0 as c_longlong;
            } else if c as c_int == 'H' as i32 || c as c_int == 'P' as i32 {
                cigar_num = 0 as c_longlong;
            } else if isdigit(c as c_int) && cigar_num < (1 << 28) as c_longlong {
                cigar_num = 10 as c_longlong * cigar_num + (c as c_int - 48) as c_longlong;
            } else {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0,
                    c"Invalid CIGAR string %.100s".as_ptr(),
                    cigar,
                );
            }
            cigar_index += 1;
        }
    }
}

unsafe fn logSkippedAlignments(mut count: c_ulong) {
    if count > 0 as c_ulong {
        velvetLog!(
            c"%lu secondary or supplementary alignments skipped.\n".as_ptr(),
            count,
        );
    }
}

unsafe fn readSAMFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut line: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut line_size: size_t = 0 as size_t;
    let mut lineno: c_ulong = 0;
    let mut skipped: c_ulong = 0;
    let mut readCount: IDnum = 0 as IDnum;
    let mut previous_qname_pairing: [c_char; 10] = [0; 10];
    let mut previous_qname_size: size_t = 5000 as size_t;
    let mut previous_qname: *mut c_char = callocOrExit3(
        previous_qname_size,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut previous_seq_size: size_t = 5000 as size_t;
    let mut previous_seq: *mut c_char = callocOrExit3(
        previous_seq_size,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut previous_paired: boolean = false_0 as boolean;
    let mut prev_cat: Category = cat;
    let mut apparentCat: Category = 0;
    let mut refCoord: *mut ReferenceCoordinate = ::core::ptr::null_mut::<ReferenceCoordinate>();
    let mut refTail: *mut RefInfoList = ::core::ptr::null_mut::<RefInfoList>();
    (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
    let mut buffer_size: size_t = 5000 as size_t;
    let mut buffer: *mut c_char =
        callocOrExit3(buffer_size, size_of::<c_char>() as size_t, c"char".as_ptr()) as *mut c_char;
    if cat as c_int == REFERENCE {
        velvetLog!(
            c"SAM file %s cannot contain reference sequences.\n".as_ptr(),
            filename,
        );
        velvetLog!(c"Please check the command line.\n".as_ptr());
        crate::src::globals::exit_debug(1);
    }
    let mut file: *mut FILE = if strcmp(filename, c"-".as_ptr()) != 0 {
        fopen(filename, c"r".as_ptr())
    } else {
        stdin()
    };
    if !file.is_null() {
        velvetLog!(c"Reading SAM file %s\n".as_ptr(), filename,);
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    if isCreateBinary() != 0 {
        inputCnySeqFileStart(cat, seqWriteInfo);
    }
    strcpy(previous_qname, c"".as_ptr());
    lineno = 1 as c_ulong;
    while readLine(file, &raw mut line, &raw mut line_size) {
        if *line as c_int != '@' as i32 {
            let mut qname: *mut c_char = ::core::ptr::null_mut::<c_char>();
            let mut flag: *mut c_char = ::core::ptr::null_mut::<c_char>();
            let mut seq: *mut c_char = ::core::ptr::null_mut::<c_char>();
            let mut rname: *mut c_char = ::core::ptr::null_mut::<c_char>();
            let mut cigar: *mut c_char = ::core::ptr::null_mut::<c_char>();
            let mut pos_field: *mut c_char = ::core::ptr::null_mut::<c_char>();
            let mut pos: c_longlong = 0;
            let mut orientation: c_int = 0;
            let mut i: c_int = 0;
            qname = strtok(line, c"\t".as_ptr());
            flag = strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
            rname = strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
            pos_field = strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
            orientation = 1;
            strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
            cigar = strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
            i = 7;
            while i < 10 {
                strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
                i += 1;
            }
            seq = strtok(::core::ptr::null_mut::<c_char>(), c"\t".as_ptr());
            if seq.is_null() {
                warning!(
                    c"Line #%lu: ignoring SAM record with too few fields\n".as_ptr(),
                    lineno,
                );
            } else if strtol(flag, ::core::ptr::null_mut::<*mut c_char>(), 0) as c_int
                & REPEATED_READ
                != 0
            {
                skipped = skipped.wrapping_add(1);
            } else if strcmp(seq, c"*".as_ptr()) == 0 {
                warning!(
                    c"Line #%lu: ignoring SAM record with omitted SEQ field\n".as_ptr(),
                    lineno,
                );
            } else {
                let mut flagbits: c_int =
                    strtol(flag, ::core::ptr::null_mut::<*mut c_char>(), 0) as c_int;
                if flagbits & 0x4 == 0
                    && (sscanf!(pos_field, c"%lld".as_ptr(), &raw mut pos) != 1
                        || pos < 0
                        || pos > c_int::MAX as c_longlong)
                {
                    exitErrorf!(
                        EXIT_FAILURE,
                        false_0,
                        c"Line #%lu of %s: invalid position %.100s".as_ptr(),
                        lineno,
                        filename,
                        pos_field,
                    );
                }
                let mut qname_pairing: *const c_char = c"".as_ptr();
                if flagbits & 0x40 != 0 {
                    qname_pairing = c"/1".as_ptr();
                } else if flagbits & 0x80 != 0 {
                    qname_pairing = c"/2".as_ptr();
                }
                if flagbits & 0x10 != 0 {
                    orientation = -(1);
                    reverseComplementSequence(seq);
                }
                let mut same_name: boolean =
                    (strcmp(qname, previous_qname) == 0) as c_int as boolean;
                if readCount != 0
                    && (same_name == 0
                        || strcmp(
                            qname_pairing,
                            &raw mut previous_qname_pairing as *mut c_char,
                        ) != 0)
                {
                    if cat as c_int % 2 != 0 && same_name == 0 && previous_paired == 0 {
                        apparentCat = (cat as c_int - 1) as Category;
                    } else {
                        apparentCat = cat;
                    }
                    // A third record of one name has no mate. As a paired read it
                    // would shift all pairs after it.
                    previous_paired =
                        (cat as c_int % 2 != 0 && same_name as c_int != 0 && previous_paired == 0)
                            as c_int as boolean;
                    writeMappedSequence(
                        sequenceIndex,
                        apparentCat,
                        prev_cat,
                        previous_seq,
                        previous_qname,
                        &raw mut previous_qname_pairing as *mut c_char,
                        buffer,
                        seqWriteInfo,
                    );
                    prev_cat = apparentCat;
                }
                if flagbits & 0x4 == 0 && {
                    refCoord = findReferenceCoordinate(
                        refCoords,
                        rname,
                        pos as Coordinate,
                        (pos as Coordinate as size_t)
                            .wrapping_add(strlen(seq))
                            .wrapping_sub(1 as size_t) as Coordinate,
                        // A second read lies on the other strand of its transcript.
                        ((orientation > 0) != (same_name != 0 && previous_paired != 0)) as c_int
                            as boolean,
                    );
                    !refCoord.is_null()
                } {
                    readCigar(
                        cigar,
                        orientation as boolean,
                        pos as Coordinate,
                        seq,
                        refCoord,
                        &raw mut buffer,
                        seqWriteInfo,
                        &raw mut refTail,
                        &raw mut buffer_size,
                    );
                }
                reserveChars(
                    &raw mut previous_qname,
                    &raw mut previous_qname_size,
                    strlen(qname) + 1,
                );
                strcpy(previous_qname, qname);
                strcpy(
                    &raw mut previous_qname_pairing as *mut c_char,
                    qname_pairing,
                );
                reserveChars(
                    &raw mut previous_seq,
                    &raw mut previous_seq_size,
                    strlen(seq) + 1,
                );
                strcpy(previous_seq, seq);
                velvetifySequence(previous_seq, seqWriteInfo);
                readCount += 1;
            }
        }
        lineno = lineno.wrapping_add(1);
    }
    if readCount != 0 {
        if cat as c_int % 2 != 0 && previous_paired == 0 {
            apparentCat = (cat as c_int - 1) as Category;
        } else {
            apparentCat = cat;
        }
        writeMappedSequence(
            sequenceIndex,
            apparentCat,
            prev_cat,
            previous_seq,
            previous_qname,
            &raw mut previous_qname_pairing as *mut c_char,
            buffer,
            seqWriteInfo,
        );
    }
    free(line as *mut c_void);
    free(previous_qname as *mut c_void);
    free(previous_seq as *mut c_void);
    free(buffer as *mut c_void);
    fclose(file);
    logSkippedAlignments(skipped);
    velvetLog!(c"%lu reads found.\n".as_ptr(), readCount as c_long,);
    velvetLog!(c"Done\n".as_ptr());
}

unsafe fn readBAMint32(mut file: gzFile) -> c_int {
    let mut buffer: [c_uchar; 4] = [0; 4];
    if gzread(file, &raw mut buffer as *mut c_uchar as voidp, 4 as c_uint) != 4 {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"BAM file header truncated".as_ptr(),
        );
    }
    return int32(&raw mut buffer as *mut c_uchar);
}

unsafe fn readBAMFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut seqCapacity: size_t = 0 as size_t;
    let mut seq: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut cigar: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut cigar_size: size_t = 0 as size_t;
    let mut bufferCapacity: size_t = 4 as size_t;
    let mut buffer: *mut c_uchar = mallocOrExit3(
        bufferCapacity,
        size_of::<c_uchar>() as size_t,
        c"unsigned char".as_ptr(),
    ) as *mut c_uchar;
    let mut recno: c_ulong = 0;
    let mut skipped: c_ulong = 0;
    let mut readCount: c_ulong = 0;
    let mut i: c_int = 0;
    let mut refCount: c_int = 0;
    let mut file: gzFile = ::core::ptr::null_mut::<FILE>();
    let mut previous_qname_pairing: [c_char; 10] = [0; 10];
    let mut previous_qname_size: size_t = 5000 as size_t;
    let mut previous_qname: *mut c_char = callocOrExit3(
        previous_qname_size,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut previous_seq_size: size_t = 5000 as size_t;
    let mut previous_seq: *mut c_char = callocOrExit3(
        previous_seq_size,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut previous_paired: boolean = false_0 as boolean;
    let mut prev_cat: Category = cat;
    let mut apparentCat: Category = 0;
    let mut refNames: *mut *mut c_char = ::core::ptr::null_mut::<*mut c_char>();
    let mut refCoord: *mut ReferenceCoordinate = ::core::ptr::null_mut::<ReferenceCoordinate>();
    (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
    let mut refTail: *mut RefInfoList = ::core::ptr::null_mut::<RefInfoList>();
    let mut mapBuffer_size: size_t = 1000 as size_t;
    let mut mapBuffer: *mut c_char = callocOrExit3(
        mapBuffer_size,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    if cat as c_int == REFERENCE {
        velvetLog!(
            c"BAM file %s cannot contain reference sequences.\n".as_ptr(),
            filename,
        );
        velvetLog!(c"Please check the command line.\n".as_ptr());
        crate::src::globals::exit_debug(1);
    }
    if strcmp(filename, c"-".as_ptr()) != 0 {
        file = gzopen(filename, c"rb".as_ptr());
    } else {
        file = gzstdin();
    }
    if !file.is_null() {
        velvetLog!(c"Reading BAM file %s\n".as_ptr(), filename,);
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    if !(gzread(file, buffer as voidp, 4 as c_uint) == 4
        && memcmp(
            buffer as *const c_void,
            c"BAM\x01".as_ptr() as *const c_void,
            4 as size_t,
        ) == 0)
    {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s is not in BAM format".as_ptr(),
            filename,
        );
    }
    if !gzskip(file, readBAMint32(file) as c_long) {
        exitErrorf!(EXIT_FAILURE, false_0 as boolean, c"gzseek failed".as_ptr(),);
    }
    refCount = readBAMint32(file);
    if refCount < 0 {
        exitErrorf!(
            EXIT_FAILURE,
            false_0,
            c"%s has a corrupt BAM header".as_ptr(),
            filename,
        );
    }
    refNames = callocOrExit3(
        refCount as size_t,
        size_of::<*mut c_char>() as size_t,
        c"char *".as_ptr(),
    ) as *mut *mut c_char;
    i = 0;
    while i < refCount {
        let mut strLength: c_int = 0;
        if gzread(file, buffer as voidp, 4 as c_uint) != 4 {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"BAM alignment record truncated".as_ptr(),
            );
        }
        strLength = int32(buffer);
        if strLength < 1 || strLength > c_int::MAX - 8192 {
            exitErrorf!(
                EXIT_FAILURE,
                false_0,
                c"%s has a corrupt BAM header".as_ptr(),
                filename,
            );
        }
        let ref mut fresh9 = *refNames.offset(i as isize);
        *fresh9 = callocOrExit3(
            strLength as size_t,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        if bufferCapacity < (4 + strLength) as size_t {
            bufferCapacity = (4 + strLength + 4096) as size_t;
            buffer = reallocOrExit4(
                buffer as *mut c_void,
                bufferCapacity,
                size_of::<c_uchar>() as size_t,
                c"unsigned char".as_ptr(),
            ) as *mut c_uchar;
        }
        if gzread(file, buffer as voidp, (4 + strLength) as c_uint) != 4 + strLength {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"BAM alignment record truncated".as_ptr(),
            );
        }
        *buffer.offset((strLength - 1) as isize) = 0 as c_uchar;
        strcpy(*refNames.offset(i as isize), buffer as *mut c_char);
        i += 1;
    }
    if isCreateBinary() != 0 {
        inputCnySeqFileStart(cat, seqWriteInfo);
    }
    strcpy(previous_qname, c"".as_ptr());
    readCount = 0 as c_ulong;
    recno = 1 as c_ulong;
    loop {
        let sizeLength = gzread(file, buffer as voidp, 4 as c_uint);
        if sizeLength == 0 {
            break;
        }
        let mut blockSize: c_int = int32(buffer);
        let mut readLength: c_int = 0;
        if sizeLength != 4 || blockSize < 32 || blockSize > c_int::MAX - 8192 {
            exitErrorf!(
                EXIT_FAILURE,
                false_0,
                c"BAM alignment record #%lu truncated or corrupt".as_ptr(),
                recno,
            );
        }
        if bufferCapacity < (4 + blockSize) as size_t {
            bufferCapacity = (4 + blockSize + 4096) as size_t;
            buffer = reallocOrExit4(
                buffer as *mut c_void,
                bufferCapacity,
                size_of::<c_uchar>() as size_t,
                c"unsigned char".as_ptr(),
            ) as *mut c_uchar;
        }
        if gzread(
            file,
            buffer.offset(4 as isize) as *mut c_uchar as voidp,
            blockSize as c_uint,
        ) != blockSize
        {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"BAM alignment record truncated".as_ptr(),
            );
        }
        readLength = int32(buffer.offset(20 as isize) as *mut c_uchar);
        if int32(buffer.offset(16 as isize)) >> 16 & REPEATED_READ != 0 {
            skipped = skipped.wrapping_add(1);
        } else if readLength == 0 {
            warning!(
                c"Record #%lu: ignoring BAM record with omitted SEQ field\n".as_ptr(),
                recno,
            );
        } else {
            let mut readNameLength: c_int = *buffer.offset(12 as isize) as c_int;
            let mut flag_nc: c_int = int32(buffer.offset(16 as isize) as *mut c_uchar);
            let mut flagbits: c_int = flag_nc >> 16;
            let mut cigarLength: c_int = flag_nc & 0xffff;
            let mut qname: *mut c_char = buffer.offset(36 as isize) as *mut c_uchar as *mut c_char;
            // Not aligned, as the name before it has any length.
            let mut rawcigar: *mut c_uchar =
                buffer.offset((36 + readNameLength) as isize) as *mut c_uchar;
            let mut rawseq: *mut c_uchar =
                buffer.offset((36 + readNameLength + 4 * cigarLength) as isize) as *mut c_uchar;
            let mut rID: c_int = int32(buffer.offset(4 as isize) as *mut c_uchar);
            let mut pos: c_longlong =
                int32(buffer.offset(8 as isize) as *mut c_uchar) as c_longlong + 1 as c_longlong;
            let mut orientation: c_int = 1;
            let mut usedLength: c_longlong = 32
                + readNameLength as c_longlong
                + 4 * cigarLength as c_longlong
                + (readLength as c_longlong + 1) / 2
                + readLength as c_longlong;
            let mut valid: bool = readLength > 0
                && usedLength <= blockSize as c_longlong
                && readNameLength > 0
                && *qname.offset((readNameLength - 1) as isize) == 0
                && rID >= -(1)
                && rID < refCount;
            i = 0;
            // Tabs and line ends would corrupt the Sequences file.
            while valid && i < readNameLength - 1 {
                valid = *qname.offset(i as isize) as c_uchar >= ' ' as i32 as c_uchar;
                i += 1;
            }
            if !valid {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0,
                    c"BAM alignment record #%lu corrupt".as_ptr(),
                    recno,
                );
            }
            let mut qname_pairing: *const c_char = c"".as_ptr();
            if flagbits & 0x40 != 0 {
                qname_pairing = c"/1".as_ptr();
            } else if flagbits & 0x80 != 0 {
                qname_pairing = c"/2".as_ptr();
            }
            // Each operation takes at most nine digits and a letter.
            reserveChars(
                &raw mut cigar,
                &raw mut cigar_size,
                cigarLength as size_t * 10 + 1,
            );
            *cigar = '\0' as i32 as c_char;
            let mut cigar_end: *mut c_char = cigar;
            i = 0;
            while i < cigarLength {
                static decode_ops: [u8; 9] = *b"MIDNSHP=X";
                let mut packed: uint32_t = int32(rawcigar) as uint32_t;
                rawcigar = rawcigar.offset(4);
                let Some(&op) = decode_ops.get((packed & 0xf as uint32_t) as usize) else {
                    exitErrorf!(
                        EXIT_FAILURE,
                        false_0,
                        c"BAM alignment record #%lu has an invalid CIGAR".as_ptr(),
                        recno,
                    );
                };
                cigar_end =
                    cigar_end.offset(
                        sprintf!(cigar_end, c"%i%c".as_ptr(), packed >> 4, op as c_int,) as isize,
                    );
                i += 1;
            }
            // One more for the second half of the last byte.
            reserveChars(&raw mut seq, &raw mut seqCapacity, readLength as size_t + 2);
            i = 0;
            while i < readLength {
                static mut decode_bases: [c_char; 17] = unsafe {
                    ::core::mem::transmute::<[u8; 17], [c_char; 17]>(*b"=ACMGRSVTWYHKDBN\0")
                };
                let fresh11 = rawseq;
                rawseq = rawseq.offset(1);
                let mut packed_0: c_uint = *fresh11 as c_uint;
                *seq.offset(i as isize) = decode_bases[(packed_0 >> 4) as usize];
                *seq.offset((i + 1) as isize) = decode_bases[(packed_0 & 0xf as c_uint) as usize];
                i += 2;
            }
            *seq.offset(readLength as isize) = '\0' as i32 as c_char;
            if flagbits & 0x10 != 0 {
                orientation = -(1);
                reverseComplementSequence(seq);
            }
            let mut same_name: boolean = (strcmp(qname, previous_qname) == 0) as c_int as boolean;
            if readCount > 0 as c_ulong
                && (same_name == 0
                    || strcmp(
                        qname_pairing,
                        &raw mut previous_qname_pairing as *mut c_char,
                    ) != 0)
            {
                if cat as c_int % 2 != 0 && same_name == 0 && previous_paired == 0 {
                    apparentCat = (cat as c_int - 1) as Category;
                } else {
                    apparentCat = cat;
                }
                // A third record of one name has no mate. As a paired read it
                // would shift all pairs after it.
                previous_paired = (cat as c_int % 2 != 0
                    && same_name as c_int != 0
                    && previous_paired == 0) as c_int as boolean;
                writeMappedSequence(
                    sequenceIndex,
                    apparentCat,
                    prev_cat,
                    previous_seq,
                    previous_qname,
                    &raw mut previous_qname_pairing as *mut c_char,
                    mapBuffer,
                    seqWriteInfo,
                );
                prev_cat = apparentCat;
            }
            if flagbits & 0x4 == 0 && rID >= 0 && {
                refCoord = findReferenceCoordinate(
                    refCoords,
                    *refNames.offset(rID as isize),
                    pos as Coordinate,
                    (pos as Coordinate as size_t)
                        .wrapping_add(strlen(seq))
                        .wrapping_sub(1 as size_t) as Coordinate,
                    // A second read lies on the other strand of its transcript.
                    ((orientation > 0) != (same_name != 0 && previous_paired != 0)) as c_int
                        as boolean,
                );
                !refCoord.is_null()
            } {
                readCigar(
                    cigar,
                    orientation as boolean,
                    pos as Coordinate,
                    seq,
                    refCoord,
                    &raw mut mapBuffer,
                    seqWriteInfo,
                    &raw mut refTail,
                    &raw mut mapBuffer_size,
                );
            }
            reserveChars(
                &raw mut previous_qname,
                &raw mut previous_qname_size,
                strlen(qname) + 1,
            );
            strcpy(previous_qname, qname);
            strcpy(
                &raw mut previous_qname_pairing as *mut c_char,
                qname_pairing,
            );
            reserveChars(
                &raw mut previous_seq,
                &raw mut previous_seq_size,
                strlen(seq) + 1,
            );
            strcpy(previous_seq, seq);
            velvetifySequence(previous_seq, seqWriteInfo);
            readCount = readCount.wrapping_add(1);
        }
        recno = recno.wrapping_add(1);
    }
    if readCount != 0 {
        if cat as c_int % 2 != 0 && previous_paired == 0 {
            apparentCat = (cat as c_int - 1) as Category;
        } else {
            apparentCat = cat;
        }
        writeMappedSequence(
            sequenceIndex,
            apparentCat,
            prev_cat,
            previous_seq,
            previous_qname,
            &raw mut previous_qname_pairing as *mut c_char,
            mapBuffer,
            seqWriteInfo,
        );
    }
    free(seq as *mut c_void);
    free(buffer as *mut c_void);
    free(mapBuffer as *mut c_void);
    free(cigar as *mut c_void);
    free(previous_qname as *mut c_void);
    free(previous_seq as *mut c_void);
    i = 0;
    while i < refCount {
        free(*refNames.offset(i as isize) as *mut c_void);
        i += 1;
    }
    free(refNames as *mut c_void);
    gzclose(file);
    logSkippedAlignments(skipped);
    velvetLog!(c"%lu reads found.\n".as_ptr(), readCount,);
    velvetLog!(c"Done\n".as_ptr());
}

unsafe fn printUsage() {
    puts!(c"Usage:".as_ptr());
    puts!(
        c"velvet velveth directory hash_length {[-file_format][-read_type][-separate|-interleaved] filename} [options]".as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"\tdirectory\t\t: directory name for output files".as_ptr(),);
    printf!(
        c"\thash_length\t\t: odd integer (if even, it will be decremented) <= %i (if above, will be reduced)\n".as_ptr(),
        MAXKMERLENGTH,
    );
    puts!(c"\tfilename\t\t: path to sequence file or - for standard input".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"File format options:".as_ptr());
    puts!(c"\t-fasta".as_ptr());
    puts!(c"\t-fastq".as_ptr());
    puts!(c"\t-raw".as_ptr());
    puts!(c"\t-fasta.gz".as_ptr());
    puts!(c"\t-fastq.gz".as_ptr());
    puts!(c"\t-raw.gz".as_ptr());
    puts!(c"\t-sam".as_ptr());
    puts!(c"\t-bam".as_ptr());
    puts!(c"\t-fmtAuto".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"Read type options:".as_ptr());
    puts!(c"\t-short".as_ptr());
    puts!(c"\t-shortPaired".as_ptr());
    puts!(c"\t-short2".as_ptr());
    puts!(c"\t-shortPaired2".as_ptr());
    puts!(c"\t-long".as_ptr());
    puts!(c"\t-longPaired".as_ptr());
    puts!(c"\t-reference".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"Options:".as_ptr());
    puts!(
        c"\t-strand_specific\t: for strand specific transcriptome sequencing data (default: off)"
            .as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"Output:".as_ptr());
    puts!(c"\tdirectory/Roadmaps".as_ptr());
    puts!(c"\tdirectory/Sequences".as_ptr());
    puts!(c"\t\t[Both files are picked up by graph, so please leave them there]".as_ptr(),);
}

/// The number that ends an option such as `-shortPaired2`.
unsafe fn categoryNumber(mut option: *mut c_char, mut prefixLength: size_t) -> Category {
    let mut end: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let number = option.add(prefixLength);
    let value = strtol(number, &raw mut end, 10);
    if !isdigit(*number as c_int) || *end != 0 || value < 1 || value > CATEGORIES as i64 {
        velvetLog!(c"Unknown option: %s\n".as_ptr(), option);
        crate::src::globals::exit_debug(1);
    }
    return value as Category;
}

pub unsafe fn parseDataAndReadFiles(
    mut filename: *mut c_char,
    mut argc: c_int,
    mut argv: *mut *mut c_char,
    mut double_strand: *mut boolean,
    mut noHash: *mut boolean,
) {
    let mut argIndex: c_int = 1;
    let mut filetype: c_int = FASTA;
    let mut cat: Category = 0 as Category;
    let mut sequenceIndex: IDnum = 1 as IDnum;
    let mut refCoords: *mut ReferenceCoordinateTable = newReferenceCoordinateTable();
    let mut reuseSequences: boolean = false_0 as boolean;
    let mut separate_pair_files: boolean = false_0 as boolean;
    if argc < 2 {
        printUsage();
        crate::src::globals::exit_debug(1);
    }
    argIndex = 1;
    while argIndex < argc {
        if strcmp(
            *argv.offset(argIndex as isize),
            c"-strand_specific".as_ptr(),
        ) == 0
        {
            *double_strand = false_0 as boolean;
            reference_coordinate_double_strand = false_0 as Coordinate;
        } else if strcmp(
            *argv.offset(argIndex as isize),
            c"-reuse_Sequences".as_ptr(),
        ) == 0
        {
            reuseSequences = true_0 as boolean;
        } else if strcmp(*argv.offset(argIndex as isize), c"-reuse_binary".as_ptr()) == 0 {
            reuseSequences = true_0 as boolean;
        } else if strcmp(*argv.offset(argIndex as isize), c"-noHash".as_ptr()) == 0 {
            *noHash = true_0 as boolean;
        }
        argIndex += 1;
    }
    if reuseSequences != 0 {
        return;
    }
    let mut seqWriteInfo: *mut SequencesWriter = ::core::ptr::null_mut::<SequencesWriter>();
    if isCreateBinary() != 0 {
        seqWriteInfo = openCnySeqForWrite(filename);
        (*seqWriteInfo).m_unifiedSeqFileHeader.m_bDoubleStrand = *double_strand;
    } else {
        seqWriteInfo = callocOrExit3(
            1 as size_t,
            size_of::<SequencesWriter>() as size_t,
            c"SequencesWriter".as_ptr(),
        ) as *mut SequencesWriter;
        (*seqWriteInfo).m_pFile = fopen(filename, c"w".as_ptr());
        if (*seqWriteInfo).m_pFile.is_null() {
            exitErrorf!(
                EXIT_FAILURE,
                true_0,
                c"Could not write to %s".as_ptr(),
                filename,
            );
        }
    }
    argIndex = 1;
    while argIndex < argc {
        if *(*argv.offset(argIndex as isize)).offset(0 as isize) as c_int == '-' as i32
            && strlen(*argv.offset(argIndex as isize)) > 1 as size_t
        {
            if strcmp(*argv.offset(argIndex as isize), c"-fastq".as_ptr()) == 0 {
                filetype = FASTQ;
            } else if strcmp(*argv.offset(argIndex as isize), c"-fasta".as_ptr()) == 0 {
                filetype = FASTA;
            } else if strcmp(*argv.offset(argIndex as isize), c"-fastq.gz".as_ptr()) == 0 {
                filetype = FASTQ_GZ;
            } else if strcmp(*argv.offset(argIndex as isize), c"-fasta.gz".as_ptr()) == 0 {
                filetype = FASTA_GZ;
            } else if strcmp(*argv.offset(argIndex as isize), c"-sam".as_ptr()) == 0 {
                filetype = SAM;
            } else if strcmp(*argv.offset(argIndex as isize), c"-bam".as_ptr()) == 0 {
                filetype = BAM;
            } else if strcmp(*argv.offset(argIndex as isize), c"-raw".as_ptr()) == 0 {
                filetype = RAW;
            } else if strcmp(*argv.offset(argIndex as isize), c"-raw.gz".as_ptr()) == 0 {
                filetype = RAW_GZ;
            } else if strcmp(*argv.offset(argIndex as isize), c"-fmtAuto".as_ptr()) == 0 {
                filetype = AUTO;
            } else if strcmp(*argv.offset(argIndex as isize), c"-short".as_ptr()) == 0 {
                cat = 0 as Category;
            } else if strcmp(*argv.offset(argIndex as isize), c"-shortPaired".as_ptr()) == 0 {
                cat = 1 as Category;
            } else if strncmp(
                *argv.offset(argIndex as isize),
                c"-shortPaired".as_ptr(),
                12 as size_t,
            ) == 0
            {
                cat = categoryNumber(*argv.offset(argIndex as isize), 12 as size_t);
                cat -= 1;
                cat = (cat as c_int * 2) as Category;
                cat += 1;
            } else if strncmp(
                *argv.offset(argIndex as isize),
                c"-short".as_ptr(),
                6 as size_t,
            ) == 0
            {
                cat = categoryNumber(*argv.offset(argIndex as isize), 6 as size_t);
                cat -= 1;
                cat = (cat as c_int * 2) as Category;
            } else if strcmp(*argv.offset(argIndex as isize), c"-long".as_ptr()) == 0 {
                cat = LONG as Category;
            } else if strcmp(*argv.offset(argIndex as isize), c"-longPaired".as_ptr()) == 0 {
                cat = LONG_PAIRED as Category;
            } else if strcmp(*argv.offset(argIndex as isize), c"-reference".as_ptr()) == 0 {
                cat = REFERENCE as Category;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                c"-strand_specific".as_ptr(),
            ) == 0
            {
                *double_strand = false_0 as boolean;
                reference_coordinate_double_strand = false_0 as Coordinate;
            } else if !(strcmp(*argv.offset(argIndex as isize), c"-noHash".as_ptr()) == 0) {
                if !(strcmp(*argv.offset(argIndex as isize), c"-create_binary".as_ptr()) == 0) {
                    if strcmp(*argv.offset(argIndex as isize), c"-interleaved".as_ptr()) == 0 {
                        separate_pair_files = false_0 as boolean;
                    } else if strcmp(*argv.offset(argIndex as isize), c"-separate".as_ptr()) == 0 {
                        separate_pair_files = true_0 as boolean;
                    } else {
                        velvetLog!(
                            c"Unknown option: %s\n".as_ptr(),
                            *argv.offset(argIndex as isize),
                        );
                        crate::src::globals::exit_debug(1);
                    }
                }
            }
        } else if !(cat as c_int == -(1)) {
            match filetype {
                FASTA | FASTQ | FASTA_GZ | FASTQ_GZ | AUTO => {
                    if separate_pair_files as c_int != 0 && cat as c_int % 2 == 1 {
                        argIndex += 1;
                        if argIndex >= argc {
                            exitErrorf!(
                                EXIT_FAILURE,
                                false_0 as boolean,
                                c"Require left & right filename for -separate mode".as_ptr(),
                            );
                        }
                        readFastXPair(
                            filetype,
                            seqWriteInfo,
                            *argv.offset((argIndex - 1) as isize),
                            *argv.offset(argIndex as isize),
                            cat,
                            &raw mut sequenceIndex,
                        );
                    } else {
                        readFastXFile(
                            filetype,
                            seqWriteInfo,
                            *argv.offset(argIndex as isize),
                            cat,
                            &raw mut sequenceIndex,
                            refCoords,
                        );
                    }
                }
                RAW => {
                    if separate_pair_files as c_int != 0 && cat as c_int % 2 == 1 {
                        exitErrorf!(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            c"Currently do not support -separate mode for RAW".as_ptr(),
                        );
                    }
                    readRawFile(
                        seqWriteInfo,
                        *argv.offset(argIndex as isize),
                        cat,
                        &raw mut sequenceIndex,
                    );
                }
                RAW_GZ => {
                    if separate_pair_files as c_int != 0 && cat as c_int % 2 == 1 {
                        exitErrorf!(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            c"Currently do not support -separate mode for RAW".as_ptr(),
                        );
                    }
                    readRawGZFile(
                        seqWriteInfo,
                        *argv.offset(argIndex as isize),
                        cat,
                        &raw mut sequenceIndex,
                    );
                }
                SAM => {
                    readSAMFile(
                        seqWriteInfo,
                        *argv.offset(argIndex as isize),
                        cat,
                        &raw mut sequenceIndex,
                        refCoords,
                    );
                }
                BAM => {
                    readBAMFile(
                        seqWriteInfo,
                        *argv.offset(argIndex as isize),
                        cat,
                        &raw mut sequenceIndex,
                        refCoords,
                    );
                }
                _ => {
                    velvetLog!(c"Screw up in parser... exiting\n".as_ptr(),);
                    crate::src::globals::exit_debug(1);
                }
            }
        }
        argIndex += 1;
    }
    destroyReferenceCoordinateTable(refCoords);
    if isCreateBinary() != 0 {
        closeCnySeqForWrite(seqWriteInfo);
    } else {
        fclose((*seqWriteInfo).m_pFile);
    }
    if !seqWriteInfo.is_null() {
        free(seqWriteInfo as *mut c_void);
    }
}

pub unsafe fn createReadPairingArray(mut reads: *mut ReadSet) {
    let mut index: IDnum = 0;
    let mut mateReads: *mut IDnum = mallocOrExit3(
        (*reads).readCount as size_t,
        size_of::<IDnum>() as size_t,
        c"IDnum".as_ptr(),
    ) as *mut IDnum;
    let mut cat: Category = 0 as Category;
    let mut phase: c_int = 0;
    index = 0 as IDnum;
    while index < (*reads).readCount {
        *mateReads.offset(index as isize) = -(1) as IDnum;
        index += 1;
    }
    (*reads).mateReads = mateReads;
    index = 0 as IDnum;
    while index < (*reads).readCount {
        if cat as c_int & 1 != 0 {
            if *(*reads).categories.offset(index as isize) as c_int != cat as c_int {
                if phase == 1 {
                    *(*reads).mateReads.offset((index - 1 as IDnum) as isize) = -(1) as IDnum;
                    let ref mut fresh21 =
                        *(*reads).categories.offset((index - 1 as IDnum) as isize);
                    *fresh21 -= 1;
                    phase = 0;
                }
                cat = *(*reads).categories.offset(index as isize);
                if cat as c_int & 1 != 0 {
                    *(*reads).mateReads.offset(index as isize) = index + 1 as IDnum;
                    phase = 1;
                }
            } else if phase == 0 {
                *(*reads).mateReads.offset(index as isize) = index + 1 as IDnum;
                phase = 1;
            } else {
                *(*reads).mateReads.offset(index as isize) = index - 1 as IDnum;
                phase = 0;
            }
        } else if *(*reads).categories.offset(index as isize) as c_int != cat as c_int {
            cat = *(*reads).categories.offset(index as isize);
            if cat as c_int & 1 != 0 {
                *(*reads).mateReads.offset(index as isize) = index + 1 as IDnum;
                phase = 1;
            }
        }
        index += 1;
    }
}

pub unsafe fn pairedCategories(mut reads: *mut ReadSet) -> c_int {
    let mut pairedCat: [boolean; CATEGORIES as usize + 1] = [0; CATEGORIES as usize + 1];
    let mut pairedCatCount: c_int = 0;
    let mut index: IDnum = 0;
    index = 0 as IDnum;
    while index <= CATEGORIES as IDnum {
        pairedCat[index as usize] = 0 as boolean;
        index += 1;
    }
    index = 0 as IDnum;
    while index < (*reads).readCount {
        if *(*reads).categories.offset(index as isize) as c_int & 1 != 0
            && pairedCat[(*(*reads).categories.offset(index as isize) as c_int / 2) as usize] == 0
        {
            pairedCat[(*(*reads).categories.offset(index as isize) as c_int / 2) as usize] =
                true_0 as boolean;
            let fresh22 = pairedCatCount;
            pairedCatCount = pairedCatCount + 1;
            if fresh22 == CATEGORIES {
                break;
            }
        }
        index += 1;
    }
    return pairedCatCount;
}

pub unsafe fn isSecondInPair(mut reads: *mut ReadSet, mut index: IDnum) -> boolean {
    return (*(*reads).secondInPair.offset((index / 8 as IDnum) as isize) as c_int
        & (1 as c_int) << (index & 7 as IDnum)) as boolean;
}

pub unsafe fn computeSecondInPair(mut reads: *mut ReadSet) {
    let mut index: IDnum = 0;
    let mut currentCat: Category = 0 as Category;
    let mut previousCat: Category = 0 as Category;
    let mut phase: c_int = 0;
    if !(*reads).secondInPair.is_null() {
        free((*reads).secondInPair as *mut c_void);
    }
    (*reads).secondInPair = callocOrExit3(
        (((*reads).readCount + 7 as IDnum) / 8 as IDnum) as size_t,
        size_of::<c_uchar>() as size_t,
        c"unsigned char".as_ptr(),
    ) as *mut c_uchar;
    index = 0 as IDnum;
    while index < (*reads).readCount {
        currentCat = *(*reads).categories.offset(index as isize);
        if currentCat as c_int & 1 != 0 {
            if previousCat as c_int == currentCat as c_int {
                if phase == 0 {
                    phase = 1;
                } else {
                    let ref mut fresh8 =
                        *(*reads).secondInPair.offset((index / 8 as IDnum) as isize);
                    *fresh8 = (*fresh8 as c_int | (1 as c_int) << (index & 7 as IDnum)) as c_uchar;
                    phase = 0;
                }
            } else {
                phase = 1;
                if index > 0 as IDnum
                    && previousCat as c_int & 1 != 0
                    && isSecondInPair(reads, index - 1 as IDnum) == 0
                {
                    *(*reads).categories.offset((index - 1 as IDnum) as isize) =
                        (*(*reads).categories.offset((index - 1 as IDnum) as isize) as c_int / 2
                            * 2) as Category;
                }
            }
        }
        previousCat = currentCat;
        index += 1;
    }
    if isSecondInPair(reads, (*reads).readCount - 1 as IDnum) == 0 {
        *(*reads)
            .categories
            .offset(((*reads).readCount - 1 as IDnum) as isize) = (*(*reads)
            .categories
            .offset(((*reads).readCount - 1 as IDnum) as isize)
            as c_int
            / 2
            * 2) as Category;
    }
}

pub unsafe fn detachDubiousReads(mut reads: *mut ReadSet, mut dubiousReads: *mut boolean) {
    let mut index: IDnum = 0;
    let mut pairID: IDnum = 0;
    let mut sequenceCount: IDnum = (*reads).readCount;
    let mut mateReads: *mut IDnum = (*reads).mateReads;
    if dubiousReads.is_null() || mateReads.is_null() {
        return;
    }
    index = 0 as IDnum;
    while index < sequenceCount {
        if !(*dubiousReads.offset(index as isize) == 0
            || *(*reads).categories.offset(index as isize) as c_int % 2 == 0)
        {
            if isSecondInPair(reads, index) != 0 {
                pairID = index - 1 as IDnum;
            } else {
                pairID = index + 1 as IDnum;
            }
            *(*reads).categories.offset(index as isize) =
                (*(*reads).categories.offset(index as isize) as c_int / 2 * 2) as Category;
            *(*reads).categories.offset(pairID as isize) =
                (*(*reads).categories.offset(pairID as isize) as c_int / 2 * 2) as Category;
        }
        index += 1;
    }
}

/// Length of a line without its end, which the last line may lack.
unsafe fn lineLengthWithoutEnd(mut line: *const c_char) -> size_t {
    let mut length: size_t = strlen(line);
    while length > 0
        && (*line.add(length - 1) as c_int == '\n' as i32
            || *line.add(length - 1) as c_int == '\r' as i32)
    {
        length -= 1;
    }
    return length;
}

/// Whether `fgets` got to the end of a line. To be called once per line read.
unsafe fn lineIsComplete(line: *mut [c_char; 5000]) -> bool {
    let last = (*line)[4998];
    (*line)[4998] = 0;
    return last == 0 || last as c_int == '\n' as i32;
}

pub unsafe fn importReadSet(mut filename: *mut c_char) -> *mut ReadSet {
    let mut file: *mut FILE = fopen(filename, c"r".as_ptr());
    let mut sequence: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut bpCount: Coordinate = 0 as Coordinate;
    let maxline: c_int = 5000;
    let mut line: [c_char; 5000] = [0; 5000];
    let mut sequenceCount: IDnum = 0;
    let mut sequenceIndex: IDnum = 0;
    let mut reads: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut temp_short: c_short = 0;
    let mut lineLength: size_t = 0;
    let mut lineStart: bool = true;
    if !file.is_null() {
        velvetLog!(c"Reading read set file %s;\n".as_ptr(), filename,);
    } else {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    reads = newReadSet();
    sequenceCount = 0 as IDnum;
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if lineStart && line[0 as usize] as c_int == '>' as i32 {
            sequenceCount += 1;
        }
        lineStart = lineIsComplete(&raw mut line);
    }
    fclose(file);
    velvetLog!(c"%li sequences found\n".as_ptr(), sequenceCount as c_long,);
    (*reads).readCount = sequenceCount;
    if (*reads).readCount == 0 as IDnum {
        (*reads).sequences = ::core::ptr::null_mut::<*mut c_char>();
        (*reads).categories = ::core::ptr::null_mut::<Category>();
        return reads;
    }
    (*reads).sequences = callocOrExit3(
        sequenceCount as size_t,
        size_of::<*mut c_char>() as size_t,
        c"char *".as_ptr(),
    ) as *mut *mut c_char;
    (*reads).categories = callocOrExit3(
        sequenceCount as size_t,
        size_of::<Category>() as size_t,
        c"Category".as_ptr(),
    ) as *mut Category;
    file = fopen(filename, c"r".as_ptr());
    sequenceIndex = -(1) as IDnum;
    lineStart = true;
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if lineStart && line[0 as usize] as c_int == '>' as i32 {
            if (line[4998] != 0 && line[4998] as c_int != '\n' as i32)
                || sscanf!(
                    &raw mut line as *mut c_char,
                    c"%*[^\t]\t%*[^\t]\t%hd".as_ptr(),
                    &raw mut temp_short,
                ) != 1
                || temp_short < 0
                || temp_short as c_int > REFERENCE
            {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0,
                    c"%s was not written by velveth: invalid header %.100s".as_ptr(),
                    filename,
                    &raw mut line as *mut c_char,
                );
            }
            *(*reads)
                .categories
                .offset((sequenceIndex + 1 as IDnum) as isize) = temp_short as Category;
            if sequenceIndex != -(1 as IDnum) {
                let ref mut fresh6 = *(*reads).sequences.offset(sequenceIndex as isize);
                *fresh6 = mallocOrExit3(
                    (bpCount + 1 as Coordinate) as size_t,
                    size_of::<c_char>() as size_t,
                    c"char".as_ptr(),
                ) as *mut c_char;
            }
            sequenceIndex += 1;
            bpCount = 0 as Coordinate;
        } else if !(lineStart && line[0 as usize] as c_int == 'M' as i32) {
            if sequenceIndex == -(1 as IDnum) {
                exitErrorf!(
                    EXIT_FAILURE,
                    false_0,
                    c"%s does not start with a sequence header".as_ptr(),
                    filename,
                );
            }
            bpCount += lineLengthWithoutEnd(&raw const line as *const c_char) as Coordinate;
            if size_of::<ShortLength>() as usize == size_of::<int16_t>() as usize
                && (bpCount > SHRT_MAX as Coordinate || bpCount < 0 as Coordinate)
            {
                velvetLog!(
                    c"Read %li of length %lli, longer than limit %i\n".as_ptr(),
                    sequenceIndex as c_long + 1 as c_long,
                    bpCount as c_longlong,
                    SHRT_MAX,
                );
                velvetLog!(
                    c"You should modify recompile with the LONGSEQUENCES option (cf. manual)\n"
                        .as_ptr(),
                );
                crate::platform::exit(1);
            }
        }
        lineStart = lineIsComplete(&raw mut line);
    }
    let ref mut fresh7 = *(*reads).sequences.offset(sequenceIndex as isize);
    *fresh7 = mallocOrExit3(
        (bpCount + 1 as Coordinate) as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    fclose(file);
    file = fopen(filename, c"r".as_ptr());
    sequenceIndex = -(1) as IDnum;
    lineStart = true;
    while !fgets(&raw mut line as *mut c_char, maxline, file).is_null() {
        if lineStart && line[0 as usize] as c_int == '>' as i32 {
            if sequenceIndex != -(1 as IDnum) {
                *sequence.offset(bpCount as isize) = '\0' as i32 as c_char;
            }
            sequenceIndex += 1;
            bpCount = 0 as Coordinate;
            sequence = *(*reads).sequences.offset(sequenceIndex as isize);
        } else if !(lineStart && line[0 as usize] as c_int == 'M' as i32) {
            lineLength = lineLengthWithoutEnd(&raw const line as *const c_char);
            memcpy(
                sequence.offset(bpCount as isize) as *mut c_void,
                &raw const line as *const c_void,
                lineLength,
            );
            bpCount += lineLength as Coordinate;
        }
        lineStart = lineIsComplete(&raw mut line);
    }
    *sequence.offset(bpCount as isize) = '\0' as i32 as c_char;
    fclose(file);
    computeSecondInPair(reads);
    velvetLog!(c"Done\n".as_ptr());
    return reads;
}

pub unsafe fn logInstructions(
    mut argc: c_int,
    mut argv: *mut *mut c_char,
    mut directory: *mut c_char,
) {
    let mut index: c_int = 0;
    let mut logFilename: *mut c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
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
    let date = std::ffi::CString::new(utc_timestamp(time())).unwrap_or_default();
    velvetFprintf!(logFile, c"%s".as_ptr(), date.as_ptr());
    index = 0;
    while index < argc {
        velvetFprintf!(logFile, c" %s".as_ptr(), *argv.offset(index as isize),);
        index += 1;
    }
    velvetFprintf!(logFile, c"\n".as_ptr());
    velvetFprintf!(
        logFile,
        c"Version %i.%i.%2.2i\n".as_ptr(),
        VERSION_NUMBER,
        RELEASE_NUMBER,
        UPDATE_NUMBER,
    );
    velvetFprintf!(
        logFile,
        c"Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\n".as_ptr(),
    );
    velvetFprintf!(
        logFile,
        c"This is free software; see the source for copying conditions.  There is NO\n".as_ptr(),
    );
    velvetFprintf!(
        logFile,
        c"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n".as_ptr(),
    );
    velvetFprintf!(logFile, c"Compilation settings:\n".as_ptr(),);
    velvetFprintf!(logFile, c"CATEGORIES = %i\n".as_ptr(), CATEGORIES,);
    velvetFprintf!(logFile, c"MAXKMERLENGTH = %i\n".as_ptr(), MAXKMERLENGTH,);
    #[cfg(feature = "openmp")]
    velvetFprintf!(logFile, c"OPENMP\n".as_ptr());
    #[cfg(feature = "long-sequences")]
    velvetFprintf!(logFile, c"LONGSEQUENCES\n".as_ptr());
    #[cfg(feature = "big-assembly")]
    velvetFprintf!(logFile, c"BIGASSEMBLY\n".as_ptr());
    #[cfg(feature = "color")]
    velvetFprintf!(logFile, c"COLOR\n".as_ptr());
    #[cfg(feature = "debug-assembly")]
    velvetFprintf!(logFile, c"DEBUG\n".as_ptr());
    velvetFprintf!(logFile, c"\n".as_ptr());
    fclose(logFile);
    free(logFilename as *mut c_void);
}

pub unsafe fn destroyReadSet(mut reads: *mut ReadSet) {
    let mut index: IDnum = 0;
    if reads.is_null() {
        return;
    }
    if !(*reads).sequences.is_null() {
        index = 0 as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).sequences.offset(index as isize) as *mut c_void);
            index += 1;
        }
        free((*reads).sequences as *mut c_void);
    }
    if !(*reads).tSequences.is_null() {
        free((*reads).tSequences as *mut c_void);
    }
    if !(*reads).tSeqMem.is_null() {
        free((*reads).tSeqMem as *mut c_void);
    }
    if !(*reads).labels.is_null() {
        index = 0 as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).labels.offset(index as isize) as *mut c_void);
            index += 1;
        }
    }
    if !(*reads).confidenceScores.is_null() {
        index = 0 as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).confidenceScores.offset(index as isize) as *mut c_void);
            index += 1;
        }
    }
    if !(*reads).kmerProbabilities.is_null() {
        index = 0 as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).kmerProbabilities.offset(index as isize) as *mut c_void);
            index += 1;
        }
    }
    free((*reads).labels as *mut c_void);
    free((*reads).confidenceScores as *mut c_void);
    free((*reads).kmerProbabilities as *mut c_void);
    free((*reads).mateReads as *mut c_void);
    free((*reads).categories as *mut c_void);
    free((*reads).secondInPair as *mut c_void);
    free(reads as *mut c_void);
}

pub unsafe fn getSequenceLengths(
    mut reads: *mut ReadSet,
    mut wordLength: c_int,
) -> *mut ShortLength {
    let mut lengths: *mut ShortLength = callocOrExit3(
        (*reads).readCount as size_t,
        size_of::<ShortLength>() as size_t,
        c"ShortLength".as_ptr(),
    ) as *mut ShortLength;
    let mut index: IDnum = 0;
    let mut lengthOffset: c_int = wordLength - 1;
    index = 0 as IDnum;
    while index < (*reads).readCount {
        *lengths.offset(index as isize) =
            (getLength(getTightStringInArray((*reads).tSequences, index)) - lengthOffset as IDnum)
                as ShortLength;
        index += 1;
    }
    return lengths;
}

pub const SHRT_MAX: c_int = __SHRT_MAX__;

pub use crate::src::kmer_h::MAXKMERLENGTH;

pub use crate::src::globals::CATEGORIES;

pub const __SHRT_MAX__: c_int = 32767;

#[path = "kseq.rs"]
mod kseq;
use kseq::*;

pub use crate::src::graphStats::mask_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    createBinary = false_0 as boolean;
    reference_coordinate_double_strand = true_0 as Coordinate;
}
