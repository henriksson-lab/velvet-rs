// Rust declarations for Velvet src/binarySequences.h. See LICENSE.txt and CREDITS.txt.

pub use super::binarySequences::advanceCnySeqCurrentRead;
pub use super::binarySequences::closeCnySeqForWrite;
pub use super::binarySequences::cnySeqInsertEnd;
pub use super::binarySequences::cnySeqInsertNucleotideString;
pub use super::binarySequences::cnySeqInsertReferenceMask;
pub use super::binarySequences::cnySeqInsertSequenceName;
pub use super::binarySequences::cnySeqInsertStart;
pub use super::binarySequences::getCnySeqNucl;
pub use super::binarySequences::importCnyReadSet;
pub use super::binarySequences::inputCnySeqFileStart;
pub use super::binarySequences::openCnySeqForRead;
pub use super::binarySequences::openCnySeqForWrite;
pub use super::binarySequences::readCnySeqUint32;
pub use super::binarySequences::refInfoList_st;
pub use super::binarySequences::refInfo_st;
pub use super::binarySequences::resetCnySeqCurrentRead;
pub use super::binarySequences::sequencesReader_st;
pub use super::binarySequences::sequencesWriter_st;
pub use super::binarySequences::RefInfo;
pub use super::binarySequences::RefInfoList;
pub use super::binarySequences::SequencesWriter;

use super::globals::{boolean, Category};
type uint32_t = u32;
type uint64_t = u64;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct CnyUnifiedSeqFileHeader {
    pub m_numCategories: Category,
    pub m_magic: uint32_t,
    pub m_bDoubleStrand: boolean,
    pub m_bColor: boolean,
    pub m_sequenceCnt: uint64_t,
    pub m_timeStamp: uint64_t,
    pub m_seqNuclStoreSize: uint64_t,
    pub m_minSeqLen: uint64_t,
    pub m_maxSeqLen: uint64_t,
    pub m_totalSeqLen: uint64_t,
    pub m_bFileWriteCompleted: boolean,
}
