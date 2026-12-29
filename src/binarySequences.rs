// Rust translation of Velvet src/binarySequences.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2011 Convey Computer Corporation (info@conveycomputer.com)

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
use crate::src::readSet::{computeSecondInPair, newReadSet};
#[allow(unused_imports)]
use crate::src::recycleBin::destroyRecycleBin;
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::boolean;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Probability;
pub use crate::src::globals::Quality;
pub use crate::src::globals::ShortLength;

pub type Codon = c_uchar;
pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;
pub type SequencesReader = sequencesReader_st;

pub type Mask = mask_st;
pub type RecycleBin = recycleBin_st;

pub type RefInfo = refInfo_st;

pub type RefInfoList = refInfoList_st;

pub type SequencesWriter = sequencesWriter_st;
pub const EOF: c_int = -(1);
pub const SEEK_SET: c_int = 0;
pub const REFERENCE: c_int = 2 * CATEGORIES + 2;
pub const USF_READ_BUF_SIZE: c_int = 64 * 1024;
pub const WRITE_BUF_SHFT: c_int = 16;
pub const WRITE_BUF_SIZE: c_int = (1 as c_int) << WRITE_BUF_SHFT;
pub const WRITE_BUF_MASK: c_int = WRITE_BUF_SIZE - 1;
pub const SHORT_NUCL_LENGTH: c_int = 128;
pub unsafe fn openCnySeqForRead(
    mut fileName: *const c_char,
    mut seqFileHeader: *mut CnyUnifiedSeqFileHeader,
) -> *mut FILE {
    let mut pFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    pFile = fopen(fileName, c"rb".as_ptr());
    if pFile.is_null() {
        velvetLog!(c"Unable to open %s for reading\n".as_ptr(), fileName,);
        return ::core::ptr::null_mut::<FILE>();
    }
    if fread(
        seqFileHeader as *mut c_void,
        size_of::<CnyUnifiedSeqFileHeader>() as size_t,
        1 as size_t,
        pFile,
    ) != 1
    {
        velvetLog!(c"Unable to read file %s\n".as_ptr(), fileName,);
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if strncmp(
        &raw mut (*seqFileHeader).m_magic as *mut c_char,
        c"CSQ0".as_ptr(),
        4 as size_t,
    ) != 0
    {
        velvetLog!(c"Unknown format for file %s\n".as_ptr(), fileName,);
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if (*seqFileHeader).m_bFileWriteCompleted as c_int == false_0 {
        velvetLog!(c"Corrupted file, %s\n".as_ptr(), fileName,);
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if (*seqFileHeader).m_numCategories as c_int > CATEGORIES {
        velvetLog!(
            c"File %s has %d categories, please rebuild velvet to match\n".as_ptr(),
            fileName,
            (*seqFileHeader).m_numCategories as c_int,
        );
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if ((*seqFileHeader).m_bColor != 0) != cfg!(feature = "color") {
        velvetLog!(
            if cfg!(feature = "color") {
                c"File %s does not specify color, please rebuild velvet to match\n".as_ptr()
            } else {
                c"File %s specifies color, please rebuild velvet to match\n".as_ptr()
            },
            fileName,
        );
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    return pFile;
}
unsafe fn refillCnySeqReadBuffer(mut seqReadInfo: *mut SequencesReader) -> boolean {
    let mut readLen: uint64_t = if (USF_READ_BUF_SIZE as uint64_t)
        < (*seqReadInfo)
            .m_unifiedSeqFileHeader
            .m_seqNuclStoreSize
            .wrapping_sub((*seqReadInfo).m_readBufPos)
    {
        USF_READ_BUF_SIZE as uint64_t
    } else {
        (*seqReadInfo)
            .m_unifiedSeqFileHeader
            .m_seqNuclStoreSize
            .wrapping_sub((*seqReadInfo).m_readBufPos)
    };
    if readLen == 0 as uint64_t {
        return false_0 as boolean;
    }
    if fread(
        (*seqReadInfo).m_pReadBuffer as *mut c_void,
        readLen as uint32_t as size_t,
        1 as size_t,
        (*seqReadInfo).m_pFile,
    ) != 1
    {
        velvetLog!(c"Unable to read file\n".as_ptr());
        crate::platform::exit(1);
    }
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_pReadBufEnd = (*seqReadInfo).m_pReadBuffer.offset(readLen as isize);
    (*seqReadInfo).m_readBufPos = ((*seqReadInfo).m_readBufPos as c_ulong)
        .wrapping_add(readLen as c_ulong) as uint64_t as uint64_t;
    if (*seqReadInfo).m_pNextReadPtr >= (*seqReadInfo).m_pReadBufEnd {
        (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo)
            .m_pNextReadPtr
            .wrapping_offset(-(USF_READ_BUF_SIZE as isize));
    }
    return true_0 as boolean;
}
unsafe fn exitCorrupt() -> ! {
    exitErrorf!(
        EXIT_FAILURE,
        false_0 as boolean,
        c"The CnyUnifiedSeq file is truncated or corrupt; please run velveth again".as_ptr(),
    )
}
/// Like `readCnySeqUint8`, where the data cannot end.
#[inline]
unsafe fn readCnySeqByte(mut seqReadInfo: *mut SequencesReader) -> uint8_t {
    let byte = readCnySeqUint8(seqReadInfo);
    if byte < 0 {
        exitCorrupt();
    }
    byte as uint8_t
}
#[inline]
unsafe fn readCnySeqUint8(mut seqReadInfo: *mut SequencesReader) -> int32_t {
    if (*seqReadInfo).m_pCurrentReadPtr == (*seqReadInfo).m_pReadBufEnd
        && refillCnySeqReadBuffer(seqReadInfo) == 0
    {
        return -(1 as int32_t);
    }
    let fresh7 = (*seqReadInfo).m_pCurrentReadPtr;
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pCurrentReadPtr.offset(1);
    return *fresh7 as int32_t;
}
pub unsafe fn readCnySeqUint32(mut seqReadInfo: *mut SequencesReader) -> uint32_t {
    let mut data: uint32_t = 0;
    data = 0 as uint32_t;
    let mut i: c_int = 0;
    i = 0;
    while i < 4 {
        data = (data as c_uint | (readCnySeqByte(seqReadInfo) as c_uint) << i * 8 as c_int)
            as uint32_t;
        i += 1;
    }
    return data;
}
pub unsafe fn advanceCnySeqCurrentRead(mut seqReadInfo: *mut SequencesReader) -> boolean {
    let mut finalNuclOffset: uint32_t = 1 as uint32_t;
    if (*seqReadInfo).m_bIsRef != 0 {
        finalNuclOffset = (finalNuclOffset as c_ulong)
            .wrapping_add(size_of::<uint32_t>() as usize as c_ulong)
            as uint32_t as uint32_t;
        finalNuclOffset = (finalNuclOffset as c_ulong).wrapping_add(
            (size_of::<RefInfo>() as usize).wrapping_mul((*seqReadInfo).m_refCnt as usize)
                as c_ulong,
        ) as uint32_t as uint32_t;
    }
    if (*seqReadInfo).m_currentReadLength & 3 as uint64_t != 0 as uint64_t
        && (*seqReadInfo)
            .m_pNextReadPtr
            .wrapping_offset(-(finalNuclOffset as isize))
            >= (*seqReadInfo).m_pReadBuffer
    {
        let mut mask: uint8_t = ((0xff)
            << ((*seqReadInfo).m_currentReadLength & 3 as uint64_t).wrapping_mul(2 as uint64_t))
            as uint8_t;
        if *(*seqReadInfo)
            .m_pNextReadPtr
            .offset(-(finalNuclOffset as isize)) as c_int
            & mask as c_int
            != 0xaa & mask as c_int
        {
            velvetLog!(c"Cny seq consistency check failed in advance\n".as_ptr(),);
            crate::src::globals::exit_debug(1);
        }
    }
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pNextReadPtr;
    (*seqReadInfo).m_currentNuclReadIdx = 0 as uint64_t;
    (*seqReadInfo).m_bIsRef = false_0 as boolean;
    (*seqReadInfo).m_refCnt = 0 as uint32_t;
    loop {
        let mut code: int32_t = readCnySeqUint8(seqReadInfo);
        match code & 0xc0 as int32_t {
            0 | 64 => {
                (*seqReadInfo).m_currentReadLength = (code & 0x7f as int32_t) as uint64_t;
                (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo).m_pCurrentReadPtr.wrapping_offset(
                    ((*seqReadInfo)
                        .m_currentReadLength
                        .wrapping_add(3 as uint64_t)
                        >> 2) as isize,
                );
            }
            128 => {
                (*seqReadInfo).m_currentReadLength = readCnySeqUint32(seqReadInfo) as uint64_t;
                (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo).m_pCurrentReadPtr.wrapping_offset(
                    ((*seqReadInfo)
                        .m_currentReadLength
                        .wrapping_add(3 as uint64_t)
                        >> 2) as isize,
                );
                if code & 0x20 as int32_t != 0 {
                    (*seqReadInfo).m_bIsRef = true_0 as boolean;
                    (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo)
                        .m_pNextReadPtr
                        .wrapping_offset(size_of::<uint32_t>() as usize as isize);
                }
            }
            192 => {
                if code == EOF as int32_t {
                    return false_0 as boolean;
                }
                let category = readCnySeqUint32(seqReadInfo);
                if category > REFERENCE as uint32_t {
                    velvetLog!(c"Illegal category %d\n".as_ptr(), category);
                    crate::platform::exit(1);
                }
                (*seqReadInfo).m_currCategory = category as Category;
                continue;
            }
            _ => {}
        }
        if (*seqReadInfo).m_currentReadLength > (*seqReadInfo).m_maxSeqLen
            || (*seqReadInfo).m_currentReadLength < (*seqReadInfo).m_minSeqLen
        {
            velvetLog!(c"Cny seq consistency check failed, len mismatch\n".as_ptr(),);
            crate::src::globals::exit_debug(1);
        }
        return true_0 as boolean;
    }
}
pub unsafe fn resetCnySeqCurrentRead(mut seqReadInfo: *mut SequencesReader) {
    (*seqReadInfo).m_pReadBufEnd = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_currentReadLength = 0 as uint64_t;
    (*seqReadInfo).m_readBufPos = 0 as uint64_t;
    if fseek(
        (*seqReadInfo).m_pFile,
        size_of::<CnyUnifiedSeqFileHeader>() as c_long,
        SEEK_SET,
    ) < 0
    {
        velvetLog!(c"Unable to seek\n".as_ptr());
        crate::platform::exit(1);
    }
    advanceCnySeqCurrentRead(seqReadInfo);
}
pub unsafe fn getCnySeqNucl(mut seqReadInfo: *mut SequencesReader, mut sequence: *mut uint8_t) {
    let mut nuclIdx: uint32_t = 0;
    nuclIdx = 0 as uint32_t;
    while (nuclIdx as uint64_t) < (*seqReadInfo).m_currentReadLength {
        *sequence.offset(nuclIdx.wrapping_div(4 as uint32_t) as isize) =
            readCnySeqByte(seqReadInfo);
        nuclIdx = (nuclIdx as c_uint).wrapping_add(4 as c_uint) as uint32_t as uint32_t;
    }
}
pub unsafe fn importCnyReadSet(mut filename: *mut c_char) -> *mut ReadSet {
    let mut sequenceCount: IDnum = 0;
    let mut sequenceIndex: IDnum = 0;
    let mut reads: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut tmp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut arrayLength: c_int = 0;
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
    seqReadInfo.m_pFile = openCnySeqForRead(filename, &raw mut seqReadInfo.m_unifiedSeqFileHeader);
    seqReadInfo.m_numCategories = seqReadInfo.m_unifiedSeqFileHeader.m_numCategories;
    seqReadInfo.m_minSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_minSeqLen;
    seqReadInfo.m_maxSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_maxSeqLen;
    seqReadInfo.m_bIsRef = false_0 as boolean;
    if !seqReadInfo.m_pFile.is_null() {
        velvetLog!(c"Reading CNY read set file %s\n".as_ptr(), filename,);
    } else {
        // The reason has been logged.
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    seqReadInfo.m_pReadBuffer = mallocOrExit3(
        (64 * 1024) as size_t,
        size_of::<uint8_t>() as size_t,
        c"uint8_t".as_ptr(),
    ) as *mut uint8_t;
    seqReadInfo.m_pReadBufEnd = ::core::ptr::null_mut::<uint8_t>();
    seqReadInfo.m_pCurrentReadPtr = seqReadInfo.m_pReadBufEnd;
    reads = newReadSet();
    resetCnySeqCurrentRead(&raw mut seqReadInfo);
    // Every sequence takes up at least one byte.
    if seqReadInfo.m_unifiedSeqFileHeader.m_sequenceCnt
        > seqReadInfo.m_unifiedSeqFileHeader.m_seqNuclStoreSize
        || seqReadInfo.m_unifiedSeqFileHeader.m_sequenceCnt >= IDnum::MAX as uint64_t
    {
        exitCorrupt();
    }
    sequenceCount = seqReadInfo.m_unifiedSeqFileHeader.m_sequenceCnt as IDnum;
    velvetLog!(c"%li sequences found\n".as_ptr(), sequenceCount as c_long,);
    (*reads).readCount = sequenceCount;
    if (*reads).readCount == 0 as IDnum {
        (*reads).sequences = ::core::ptr::null_mut::<*mut c_char>();
        (*reads).categories = ::core::ptr::null_mut::<Category>();
        fclose(seqReadInfo.m_pFile);
        free(seqReadInfo.m_pReadBuffer as *mut c_void);
        return reads;
    }
    (*reads).sequences = ::core::ptr::null_mut::<*mut c_char>();
    (*reads).categories = callocOrExit3(
        sequenceCount as size_t,
        size_of::<Category>() as size_t,
        c"Category".as_ptr(),
    ) as *mut Category;
    (*reads).tSequences = mallocOrExit3(
        sequenceCount as size_t,
        size_of::<TightString>() as size_t,
        c"TightString".as_ptr(),
    ) as *mut TightString;
    (*reads).tSeqMem = callocOrExit3(
        seqReadInfo.m_unifiedSeqFileHeader.m_seqNuclStoreSize as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    tmp = (*reads).tSeqMem as *mut uint8_t;
    let mut arrayEnd: *mut uint8_t =
        tmp.offset(seqReadInfo.m_unifiedSeqFileHeader.m_seqNuclStoreSize as isize);
    sequenceIndex = 0 as IDnum;
    while sequenceIndex < sequenceCount {
        *(*reads).categories.offset(sequenceIndex as isize) = seqReadInfo.m_currCategory;
        if size_of::<ShortLength>() as usize == size_of::<int16_t>() as usize
            && seqReadInfo.m_currentReadLength > SHRT_MAX as uint64_t
        {
            velvetLog!(
                c"Read %li of length %lli, longer than limit %i\n".as_ptr(),
                sequenceIndex as c_long + 1 as c_long,
                seqReadInfo.m_currentReadLength as c_longlong,
                SHRT_MAX,
            );
            velvetLog!(c"You should recompile Velvet with the LONGSEQUENCES option.\n".as_ptr(),);
            crate::platform::exit(1);
        }
        // Also keeps the length within the 32 bits of IDnum.
        if seqReadInfo.m_currentReadLength.wrapping_add(3) / 4
            > arrayEnd.offset_from(tmp) as uint64_t
            || seqReadInfo.m_currentReadLength > (i32::MAX - 3) as uint64_t
        {
            exitCorrupt();
        }
        (*(*reads).tSequences.offset(sequenceIndex as isize)).length =
            seqReadInfo.m_currentReadLength as IDnum;
        arrayLength = (((*(*reads).tSequences.offset(sequenceIndex as isize)).length + 3 as IDnum)
            / 4 as IDnum) as c_int;
        totalLength = (totalLength as c_long + arrayLength as c_long) as Coordinate;
        (*(*reads).tSequences.offset(sequenceIndex as isize)).sequence = tmp as *mut Codon;
        getCnySeqNucl(&raw mut seqReadInfo, tmp);
        if seqReadInfo.m_bIsRef != 0 {
            seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
            seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.wrapping_offset(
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
        tmp = tmp.offset(arrayLength as isize);
        // The data must end with the last sequence, and not before.
        if (advanceCnySeqCurrentRead(&raw mut seqReadInfo) != 0)
            != (sequenceIndex < sequenceCount - 1 as IDnum)
        {
            exitCorrupt();
        }
        sequenceIndex = (sequenceIndex as IDnum + 1 as IDnum) as IDnum;
    }
    fclose(seqReadInfo.m_pFile);
    computeSecondInPair(reads);
    free(seqReadInfo.m_pReadBuffer as *mut c_void);
    velvetLog!(c"Done\n".as_ptr());
    return reads;
}
pub const ADENINE: c_int = 0;
pub const CYTOSINE: c_int = 1;
pub const GUANINE: c_int = 2;
pub const THYMINE: c_int = 3;
unsafe fn cnySeqHostBufferFull(mut seqWriteInfo: *mut SequencesWriter) {
    match (*seqWriteInfo).m_hostBuffersInUse {
        1 => {
            (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pWriteBuffer[1 as usize];
            (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo)
                .m_pHostBufPtr
                .offset(WRITE_BUF_SIZE as isize);
            (*seqWriteInfo).m_hostBufferFilePos[1 as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[0 as usize] + WRITE_BUF_SIZE as int64_t;
            (*seqWriteInfo).m_hostBuffersInUse = 2 as uint32_t;
        }
        2 => {
            (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pWriteBuffer[2 as usize];
            (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo)
                .m_pHostBufPtr
                .offset(WRITE_BUF_SIZE as isize);
            (*seqWriteInfo).m_hostBufferFilePos[2 as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[1 as usize] + WRITE_BUF_SIZE as int64_t;
            (*seqWriteInfo).m_hostBuffersInUse = 3 as uint32_t;
        }
        3 => {
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[2 as usize],
                SEEK_SET,
            ) < 0
            {
                velvetLog!(c"Unable to seek in CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[2 as usize] as *const c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1
            {
                velvetLog!(c"Unable to write CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pWriteBuffer[2 as usize];
            (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo)
                .m_pHostBufPtr
                .offset(WRITE_BUF_SIZE as isize);
            (*seqWriteInfo).m_hostBufferFilePos[2 as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[2 as usize] + WRITE_BUF_SIZE as int64_t;
        }
        _ => {
            velvetLog!(
                c"Unknown CnySeq host buffer state %d\n".as_ptr(),
                (*seqWriteInfo).m_hostBuffersInUse,
            );
            crate::platform::exit(1);
        }
    };
}
unsafe fn moveCnySeqNucleotides(mut seqWriteInfo: *mut SequencesWriter) {
    let mut bufIdx: uint64_t = (if (*seqWriteInfo).m_hostBuffersInUse == 2 as uint32_t {
        // May point one byte before the buffer; see cnySeqInsertEnd.
        (*seqWriteInfo).m_pHostBufPtr as c_long
            - (*seqWriteInfo).m_pWriteBuffer[1 as usize] as c_long
            + WRITE_BUF_SIZE as c_long
    } else {
        (*seqWriteInfo)
            .m_pHostBufPtr
            .offset_from((*seqWriteInfo).m_pWriteBuffer[0 as usize]) as c_long
    }) as uint64_t;
    if bufIdx.wrapping_add(4 as uint64_t) > (2 * WRITE_BUF_SIZE) as uint64_t {
        velvetLog!(c"CnySeq bufIdx %ld too large\n".as_ptr(), bufIdx,);
        crate::platform::exit(1);
    }
    if bufIdx.wrapping_add(4 as uint64_t) >= WRITE_BUF_SIZE as uint64_t {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pWriteBuffer[1 as usize].offset(
            bufIdx
                .wrapping_add(4 as uint64_t)
                .wrapping_sub(WRITE_BUF_SIZE as uint64_t) as isize,
        );
        (*seqWriteInfo).m_pHostBufPtrMax =
            (*seqWriteInfo).m_pWriteBuffer[1 as usize].offset(WRITE_BUF_SIZE as isize);
        (*seqWriteInfo).m_hostBufferFilePos[1 as usize] =
            (*seqWriteInfo).m_hostBufferFilePos[0 as usize] + WRITE_BUF_SIZE as int64_t;
        (*seqWriteInfo).m_hostBuffersInUse = 2 as uint32_t;
    } else {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(4 as isize);
    }
    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex as c_ulong)
        .wrapping_add(16 as c_ulong) as uint64_t
        as uint64_t;
    let mut cnt: uint64_t = 0;
    cnt = (*seqWriteInfo).m_insertLength.wrapping_add(3 as uint64_t) >> 2;
    while cnt > 0 as uint64_t {
        *(*seqWriteInfo).m_pWriteBuffer
            [(bufIdx.wrapping_add(4 as uint64_t) >> WRITE_BUF_SHFT) as usize]
            .offset((bufIdx.wrapping_add(4 as uint64_t) & WRITE_BUF_MASK as uint64_t) as isize) =
            *(*seqWriteInfo).m_pWriteBuffer[(bufIdx >> WRITE_BUF_SHFT) as usize]
                .offset((bufIdx & WRITE_BUF_MASK as uint64_t) as isize);
        bufIdx = (bufIdx as c_ulong).wrapping_sub(1 as c_ulong) as uint64_t as uint64_t;
        cnt = (cnt as c_ulong).wrapping_sub(1 as c_ulong) as uint64_t as uint64_t;
    }
}
unsafe fn writeCnySeqNucleotide(mut nucleotide: uint8_t, mut seqWriteInfo: *mut SequencesWriter) {
    if (*seqWriteInfo).m_insertLength == (SHORT_NUCL_LENGTH - 1) as uint64_t {
        moveCnySeqNucleotides(seqWriteInfo);
    }
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t == 0 as uint64_t {
        *(*seqWriteInfo).m_pHostBufPtr = 0 as uint8_t;
    }
    *(*seqWriteInfo).m_pHostBufPtr = (*(*seqWriteInfo).m_pHostBufPtr as c_int
        | (nucleotide as c_int)
            << ((*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t).wrapping_mul(2 as uint64_t))
        as uint8_t;
    (*seqWriteInfo).m_insertLength = ((*seqWriteInfo).m_insertLength as c_ulong)
        .wrapping_add(1 as c_ulong) as uint64_t as uint64_t;
    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex as c_ulong)
        .wrapping_add(1 as c_ulong) as uint64_t
        as uint64_t;
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t == 0 as uint64_t {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1 as isize);
        if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
            cnySeqHostBufferFull(seqWriteInfo);
        }
    }
}
pub unsafe fn cnySeqInsertNucleotideString(
    mut pReadBuf: *const c_char,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut nucleotide: uint8_t = 0;
    static mut bInit: boolean = false_0 as boolean;
    static mut charMap: [uint8_t; 256] = [0; 256];
    if bInit == 0 {
        bInit = true_0 as boolean;
        memset(
            &raw mut charMap as *mut uint8_t as *mut c_void,
            ADENINE,
            256 as size_t,
        );
        charMap['c' as i32 as usize] = CYTOSINE as uint8_t;
        charMap['C' as i32 as usize] = charMap['c' as i32 as usize];
        charMap['g' as i32 as usize] = GUANINE as uint8_t;
        charMap['G' as i32 as usize] = charMap['g' as i32 as usize];
        charMap['t' as i32 as usize] = THYMINE as uint8_t;
        charMap['T' as i32 as usize] = charMap['t' as i32 as usize];
        charMap['\0' as i32 as usize] = 4 as uint8_t;
    }
    loop {
        nucleotide = charMap[*pReadBuf as u8 as usize];
        if (nucleotide as c_int) < 4 {
            writeCnySeqNucleotide(nucleotide, seqWriteInfo);
            pReadBuf = pReadBuf.offset(1 as isize);
        } else if nucleotide as c_int == 4 {
            return;
        } else {
            velvetLog!(
                c"CnySeq unexpected char %c (%d)\n".as_ptr(),
                *pReadBuf as c_int,
                *pReadBuf as c_int,
            );
            crate::platform::exit(1);
        }
    }
}
pub unsafe fn openCnySeqForWrite(mut unifiedSeqFileName: *const c_char) -> *mut SequencesWriter {
    let mut seqWriteInfo: *mut SequencesWriter = callocOrExit3(
        1 as size_t,
        size_of::<SequencesWriter>() as size_t,
        c"SequencesWriter".as_ptr(),
    ) as *mut SequencesWriter;
    (*seqWriteInfo).m_pWriteBuffer[0 as usize] = ::core::ptr::null_mut::<uint8_t>();
    (*seqWriteInfo).m_pWriteBuffer[1 as usize] = ::core::ptr::null_mut::<uint8_t>();
    (*seqWriteInfo).m_pWriteBuffer[2 as usize] = ::core::ptr::null_mut::<uint8_t>();
    let mut seqNamesFileName: *mut c_char = mallocOrExit3(
        strlen(unifiedSeqFileName).wrapping_add(size_of::<[c_char; 7]>() as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    strcpy(seqNamesFileName, unifiedSeqFileName);
    strcat(seqNamesFileName, c".names".as_ptr());
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_bColor = cfg!(feature = "color") as boolean;
    (*seqWriteInfo).m_pFile = fopen(unifiedSeqFileName, c"wb".as_ptr());
    if (*seqWriteInfo).m_pFile.is_null() {
        velvetLog!(
            c"Unable to open %s for writing\n".as_ptr(),
            unifiedSeqFileName,
        );
        crate::platform::exit(1);
    }
    (*seqWriteInfo).m_nameFile = fopen(seqNamesFileName, c"w".as_ptr());
    if (*seqWriteInfo).m_nameFile.is_null() {
        velvetLog!(
            c"Unable to open %s for writing\n".as_ptr(),
            seqNamesFileName,
        );
        crate::platform::exit(1);
    }
    free(seqNamesFileName as *mut c_void);
    memcpy(
        &raw mut (*seqWriteInfo).m_unifiedSeqFileHeader.m_magic as *mut c_void,
        c"CSQ0".as_ptr() as *const c_void,
        4 as size_t,
    );
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_timeStamp = time() as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_bFileWriteCompleted = false_0 as boolean;
    if fwrite(
        &raw mut (*seqWriteInfo).m_unifiedSeqFileHeader as *const c_void,
        size_of::<CnyUnifiedSeqFileHeader>() as size_t,
        1 as size_t,
        (*seqWriteInfo).m_pFile,
    ) != 1
    {
        velvetLog!(c"Unable to write file %s\n".as_ptr(), unifiedSeqFileName,);
        crate::platform::exit(1);
    }
    (*seqWriteInfo).m_insertCurrentIndex = 0 as uint64_t;
    (*seqWriteInfo).m_pWriteBuffer[0 as usize] = mallocOrExit3(
        ((1 as c_int) << 16 as c_int) as size_t,
        size_of::<uint8_t>() as size_t,
        c"uint8_t".as_ptr(),
    ) as *mut uint8_t;
    (*seqWriteInfo).m_pWriteBuffer[1 as usize] = mallocOrExit3(
        ((1 as c_int) << 16 as c_int) as size_t,
        size_of::<uint8_t>() as size_t,
        c"uint8_t".as_ptr(),
    ) as *mut uint8_t;
    (*seqWriteInfo).m_pWriteBuffer[2 as usize] = mallocOrExit3(
        ((1 as c_int) << 16 as c_int) as size_t,
        size_of::<uint8_t>() as size_t,
        c"uint8_t".as_ptr(),
    ) as *mut uint8_t;
    (*seqWriteInfo).m_hostBufferFilePos[0 as usize] =
        size_of::<CnyUnifiedSeqFileHeader>() as int64_t;
    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pWriteBuffer[0 as usize];
    (*seqWriteInfo).m_pHostBufPtrMax =
        (*seqWriteInfo).m_pWriteBuffer[0 as usize].offset(WRITE_BUF_SIZE as isize);
    (*seqWriteInfo).m_hostBuffersInUse = 1 as uint32_t;
    (*seqWriteInfo).m_fileSegmentWriteIdx = 0 as uint32_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_sequenceCnt = 0 as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_minSeqLen = !(0 as c_longlong) as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_maxSeqLen = 0 as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_totalSeqLen = 0 as uint64_t;
    return seqWriteInfo;
}
unsafe fn alignCnySeqToNextByteBoundary(mut seqWriteInfo: *mut SequencesWriter) {
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t != 0 as uint64_t {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1 as isize);
    }
    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo)
        .m_insertCurrentIndex
        .wrapping_add(3 as uint64_t) as c_ulonglong
        & !(0x3 as c_longlong) as c_ulonglong)
        as uint64_t;
    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
        cnySeqHostBufferFull(seqWriteInfo);
    }
}
unsafe fn writeCnySeqUint8(mut uint8: uint8_t, mut seqWriteInfo: *mut SequencesWriter) {
    let fresh8 = (*seqWriteInfo).m_pHostBufPtr;
    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
    *fresh8 = uint8;
    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex as c_ulong)
        .wrapping_add(4 as c_ulong) as uint64_t
        as uint64_t;
    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
        cnySeqHostBufferFull(seqWriteInfo);
    }
}
unsafe fn writeCnySeqUint32(mut uint32: uint32_t, mut seqWriteInfo: *mut SequencesWriter) {
    let mut i: c_int = 0;
    i = 0;
    while i < 4 {
        writeCnySeqUint8((uint32 >> i * 8) as uint8_t, seqWriteInfo);
        i += 1;
    }
}
pub unsafe fn inputCnySeqFileStart(mut category: Category, mut seqWriteInfo: *mut SequencesWriter) {
    if category as c_int > REFERENCE {
        velvetLog!(
            c"Found category %d beyond max of %d\n".as_ptr(),
            category as c_int,
            REFERENCE,
        );
        crate::platform::exit(1);
    }
    alignCnySeqToNextByteBoundary(seqWriteInfo);
    writeCnySeqUint8(0xc0 as uint8_t, seqWriteInfo);
    writeCnySeqUint32(category as uint32_t, seqWriteInfo);
}
pub unsafe fn cnySeqInsertStart(mut seqWriteInfo: *mut SequencesWriter) {
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_sequenceCnt = ((*seqWriteInfo)
        .m_unifiedSeqFileHeader
        .m_sequenceCnt as c_ulong)
        .wrapping_add(1 as c_ulong)
        as uint64_t as uint64_t;
    alignCnySeqToNextByteBoundary(seqWriteInfo);
    (*seqWriteInfo).m_insertLength = 0 as uint64_t;
    (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostBufPtr;
    (*seqWriteInfo).m_pHostLengthBufPtrMax = (*seqWriteInfo).m_pHostBufPtrMax;
    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1 as isize);
    (*seqWriteInfo).m_insertLengthIndex = (*seqWriteInfo).m_insertCurrentIndex >> 2;
    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex as c_ulong)
        .wrapping_add(4 as c_ulong) as uint64_t
        as uint64_t;
    (*seqWriteInfo).m_insertStartIndex = (*seqWriteInfo).m_insertCurrentIndex;
    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
        cnySeqHostBufferFull(seqWriteInfo);
    }
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
}
pub unsafe fn cnySeqInsertSequenceName(
    mut name: *const c_char,
    mut readID: IDnum,
    mut seqWriteInfo: *mut SequencesWriter,
    mut cat: Category,
) {
    velvetFprintf!(
        (*seqWriteInfo).m_nameFile,
        c"%s\t%li\t%li\n".as_ptr(),
        name,
        readID as c_long,
        cat as c_long,
    );
}
pub unsafe fn cnySeqInsertReferenceMask(
    mut seqWriteInfo: *mut SequencesWriter,
    mut referenceMask: *mut Mask,
) {
    let mut tmp: *mut Mask = ::core::ptr::null_mut::<Mask>();
    tmp = referenceMask;
    while !tmp.is_null() {
        velvetFprintf!(
            (*seqWriteInfo).m_nameFile,
            c"%li\t%li\n".as_ptr(),
            (*tmp).start as c_long,
            (*tmp).finish as c_long,
        );
        tmp = (*tmp).next;
    }
}
/// Writes out the full buffers, leaving one in use.
unsafe fn flushCnySeqHostBuffers(mut seqWriteInfo: *mut SequencesWriter) {
    match (*seqWriteInfo).m_hostBuffersInUse {
        2 => {
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[0 as usize],
                SEEK_SET,
            ) < 0
            {
                velvetLog!(c"Unable to seek in CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[0 as usize] as *const c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1
            {
                velvetLog!(c"Unable to write CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            let tmp = (*seqWriteInfo).m_pWriteBuffer[0 as usize];
            (*seqWriteInfo).m_pWriteBuffer[0 as usize] = (*seqWriteInfo).m_pWriteBuffer[1 as usize];
            (*seqWriteInfo).m_pWriteBuffer[1 as usize] = tmp;
            (*seqWriteInfo).m_hostBufferFilePos[0 as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[1 as usize];
            (*seqWriteInfo).m_hostBuffersInUse = 1 as uint32_t;
        }
        3 => {
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[0 as usize],
                SEEK_SET,
            ) < 0
            {
                velvetLog!(c"Unable to seek in CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[0 as usize] as *const c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1
            {
                velvetLog!(c"Unable to write CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[1 as usize],
                SEEK_SET,
            ) < 0
            {
                velvetLog!(c"Unable to seek in CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[1 as usize] as *const c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1
            {
                velvetLog!(c"Unable to write CnyUnifiedSeq\n".as_ptr(),);
                crate::platform::exit(1);
            }
            let tmp = (*seqWriteInfo).m_pWriteBuffer[0 as usize];
            (*seqWriteInfo).m_pWriteBuffer[0 as usize] = (*seqWriteInfo).m_pWriteBuffer[2 as usize];
            (*seqWriteInfo).m_pWriteBuffer[2 as usize] = tmp;
            (*seqWriteInfo).m_hostBufferFilePos[0 as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[2 as usize];
            (*seqWriteInfo).m_hostBuffersInUse = 1 as uint32_t;
        }
        1 | _ => {}
    }
}
pub unsafe fn cnySeqInsertEnd(mut seqWriteInfo: *mut SequencesWriter) {
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t != 0 as uint64_t {
        *(*seqWriteInfo).m_pHostBufPtr = (*(*seqWriteInfo).m_pHostBufPtr as c_int
            | (0xaa)
                << ((*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t)
                    .wrapping_mul(2 as uint64_t))
            as uint8_t;
    }
    if (*seqWriteInfo).m_unifiedSeqFileHeader.m_minSeqLen > (*seqWriteInfo).m_insertLength {
        (*seqWriteInfo).m_unifiedSeqFileHeader.m_minSeqLen = (*seqWriteInfo).m_insertLength;
    }
    if (*seqWriteInfo).m_unifiedSeqFileHeader.m_maxSeqLen < (*seqWriteInfo).m_insertLength {
        (*seqWriteInfo).m_unifiedSeqFileHeader.m_maxSeqLen = (*seqWriteInfo).m_insertLength;
    }
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_totalSeqLen =
        ((*seqWriteInfo).m_unifiedSeqFileHeader.m_totalSeqLen as c_ulong)
            .wrapping_add((*seqWriteInfo).m_insertLength as c_ulong) as uint64_t
            as uint64_t;
    if (*seqWriteInfo).m_insertLength >= SHORT_NUCL_LENGTH as uint64_t
        || (*seqWriteInfo).m_bIsRef as c_int != 0
    {
        if (*seqWriteInfo).m_bIsRef != 0 {
            alignCnySeqToNextByteBoundary(seqWriteInfo);
            if (*seqWriteInfo).m_insertLength < SHORT_NUCL_LENGTH as uint64_t {
                (*seqWriteInfo).m_pHostBufPtr =
                    (*seqWriteInfo).m_pHostBufPtr.wrapping_offset(-(1 as isize));
                moveCnySeqNucleotides(seqWriteInfo);
                (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1 as isize);
            }
            let mut idx: c_int = 0;
            idx = 0;
            while idx < 4 {
                if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
                    cnySeqHostBufferFull(seqWriteInfo);
                }
                let fresh9 = (*seqWriteInfo).m_pHostBufPtr;
                (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
                *fresh9 = ((*seqWriteInfo).m_refCnt >> idx * 8 & 0xff as uint32_t) as uint8_t;
                (*seqWriteInfo).m_insertCurrentIndex =
                    ((*seqWriteInfo).m_insertCurrentIndex as c_ulong).wrapping_add(4 as c_ulong)
                        as uint64_t as uint64_t;
                idx += 1;
            }
            let mut refIdx: c_int = 0;
            let mut refElem: *mut RefInfoList = (*seqWriteInfo).m_refInfoHead;
            let mut prev: *mut RefInfoList = ::core::ptr::null_mut::<RefInfoList>();
            refIdx = 0;
            while (refIdx as uint32_t) < (*seqWriteInfo).m_refCnt {
                if refElem.is_null() {
                    velvetLog!(c"reference but element %d NULL\n".as_ptr(), refIdx,);
                    crate::platform::exit(1);
                }
                alignCnySeqToNextByteBoundary(seqWriteInfo);
                idx = 0;
                while idx < 4 {
                    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
                        cnySeqHostBufferFull(seqWriteInfo);
                    }
                    let fresh10 = (*seqWriteInfo).m_pHostBufPtr;
                    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
                    *fresh10 =
                        ((*refElem).m_elem.m_referenceID >> idx * 8 & 0xff as int32_t) as uint8_t;
                    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex
                        as c_ulong)
                        .wrapping_add(4 as c_ulong)
                        as uint64_t
                        as uint64_t;
                    idx += 1;
                }
                idx = 0;
                while idx < 4 {
                    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
                        cnySeqHostBufferFull(seqWriteInfo);
                    }
                    let fresh11 = (*seqWriteInfo).m_pHostBufPtr;
                    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
                    *fresh11 = ((*refElem).m_elem.m_pos >> idx * 8 & 0xff as int32_t) as uint8_t;
                    (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex
                        as c_ulong)
                        .wrapping_add(4 as c_ulong)
                        as uint64_t
                        as uint64_t;
                    idx += 1;
                }
                prev = refElem;
                refElem = (*refElem).next as *mut RefInfoList;
                free(prev as *mut c_void);
                refIdx += 1;
            }
            if !refElem.is_null() {
                velvetLog!(
                    c"more than %d elements in ref\n".as_ptr(),
                    (*seqWriteInfo).m_refCnt,
                );
                crate::platform::exit(1);
            }
            (*seqWriteInfo).m_bIsRef = false_0 as boolean;
            (*seqWriteInfo).m_refInfoHead = ::core::ptr::null_mut::<RefInfoList>();
            (*seqWriteInfo).m_refCnt = 0 as uint32_t;
            let fresh12 = (*seqWriteInfo).m_pHostLengthBufPtr;
            (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostLengthBufPtr.offset(1);
            *fresh12 = (0xa0 as uint64_t | (*seqWriteInfo).m_insertLength >> 32 & 0x1f as uint64_t)
                as uint8_t;
        } else {
            let fresh13 = (*seqWriteInfo).m_pHostLengthBufPtr;
            (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostLengthBufPtr.offset(1);
            *fresh13 = (0x80 as uint64_t | (*seqWriteInfo).m_insertLength >> 32 & 0x1f as uint64_t)
                as uint8_t;
        }
        let mut idx_0: c_int = 0;
        idx_0 = 0;
        while idx_0 < 4 {
            if (*seqWriteInfo).m_pHostLengthBufPtr == (*seqWriteInfo).m_pHostLengthBufPtrMax {
                if (*seqWriteInfo).m_hostBuffersInUse < 2 as uint32_t {
                    velvetLog!(
                        c"CnySeq m_hostBuffersInUse %d\n".as_ptr(),
                        (*seqWriteInfo).m_hostBuffersInUse,
                    );
                    crate::platform::exit(1);
                }
                (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pWriteBuffer[1 as usize];
            }
            let fresh14 = (*seqWriteInfo).m_pHostLengthBufPtr;
            (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostLengthBufPtr.offset(1);
            *fresh14 = ((*seqWriteInfo).m_insertLength >> idx_0 * 8 & 0xff as uint64_t) as uint8_t;
            idx_0 += 1;
        }
    } else {
        *(*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_insertLength as uint8_t;
    }
    alignCnySeqToNextByteBoundary(seqWriteInfo);
    flushCnySeqHostBuffers(seqWriteInfo);
    if !(*seqWriteInfo).m_referenceMask.is_null() && !(*(*seqWriteInfo).m_referenceMask).is_null() {
        cnySeqInsertReferenceMask(seqWriteInfo, *(*seqWriteInfo).m_referenceMask);
        if !(*seqWriteInfo).m_maskMemory.is_null() {
            destroyRecycleBin((*seqWriteInfo).m_maskMemory);
            (*seqWriteInfo).m_maskMemory = ::core::ptr::null_mut::<RecycleBin>();
        }
        *(*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<Mask>();
    }
}
pub unsafe fn closeCnySeqForWrite(mut seqWriteInfo: *mut SequencesWriter) {
    // The category of a last, empty file may have filled a buffer.
    flushCnySeqHostBuffers(seqWriteInfo);
    if (*seqWriteInfo).m_hostBuffersInUse != 1 as uint32_t {
        velvetLog!(
            c"CnySeq host buffers in use %d\n".as_ptr(),
            (*seqWriteInfo).m_hostBuffersInUse,
        );
        crate::platform::exit(1);
    }
    if fseek(
        (*seqWriteInfo).m_pFile,
        (*seqWriteInfo).m_hostBufferFilePos[0 as usize],
        SEEK_SET,
    ) < 0
    {
        velvetLog!(c"Unable to seek CnySeq\n".as_ptr());
        crate::platform::exit(1);
    }
    if fwrite(
        (*seqWriteInfo).m_pWriteBuffer[0 as usize] as *const c_void,
        (*seqWriteInfo)
            .m_pHostBufPtr
            .offset_from((*seqWriteInfo).m_pWriteBuffer[0 as usize]) as c_long as uint32_t
            as size_t,
        1 as size_t,
        (*seqWriteInfo).m_pFile,
    ) != 1
    {
        velvetLog!(c"Unable to write CnySeq\n".as_ptr());
        crate::platform::exit(1);
    }
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_bFileWriteCompleted = true_0 as boolean;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_seqNuclStoreSize =
        (*seqWriteInfo).m_insertCurrentIndex >> 2;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_numCategories = CATEGORIES as Category;
    if fseek((*seqWriteInfo).m_pFile, 0 as c_long, SEEK_SET) < 0 {
        velvetLog!(c"Unable to seek CnySeq\n".as_ptr());
        crate::platform::exit(1);
    }
    if fwrite(
        &raw mut (*seqWriteInfo).m_unifiedSeqFileHeader as *const c_void,
        size_of::<CnyUnifiedSeqFileHeader>() as size_t,
        1 as size_t,
        (*seqWriteInfo).m_pFile,
    ) != 1
    {
        velvetLog!(c"Unable to write CnySeq\n".as_ptr());
        crate::platform::exit(1);
    }
    if fclose((*seqWriteInfo).m_pFile) < 0 {
        velvetLog!(c"Unable to close CnySeq\n".as_ptr());
        crate::platform::exit(1);
    }
    if fclose((*seqWriteInfo).m_nameFile) < 0 {
        velvetLog!(c"Unable to close names file\n".as_ptr());
        crate::platform::exit(1);
    }
    if !(*seqWriteInfo).m_pWriteBuffer[0 as usize].is_null() {
        free((*seqWriteInfo).m_pWriteBuffer[0 as usize] as *mut c_void);
    }
    if !(*seqWriteInfo).m_pWriteBuffer[1 as usize].is_null() {
        free((*seqWriteInfo).m_pWriteBuffer[1 as usize] as *mut c_void);
    }
    if !(*seqWriteInfo).m_pWriteBuffer[2 as usize].is_null() {
        free((*seqWriteInfo).m_pWriteBuffer[2 as usize] as *mut c_void);
    }
}
pub use crate::src::globals::CATEGORIES;
pub const __SHRT_MAX__: c_int = 32767;
pub const SHRT_MAX: c_int = __SHRT_MAX__;

pub use crate::src::graphStats::mask_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::readSet::refInfoList_st;
pub use crate::src::readSet::refInfo_st;
pub use crate::src::readSet::sequencesWriter_st;
pub use crate::src::recycleBin::recycleBin_st;
