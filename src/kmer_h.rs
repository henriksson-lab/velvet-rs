// Rust representation from Velvet src/kmer.h. See LICENSE.txt and CREDITS.txt.

pub use super::globals::MAXKMERLENGTH;

pub const KMER_BYTE_SIZE: usize = (MAXKMERLENGTH as usize).div_ceil(4);
pub const KMER_LONGLONGS: usize = KMER_BYTE_SIZE / 8;
pub const KMER_LONGS: usize = (KMER_BYTE_SIZE % 8) / 4;
pub const KMER_INTS: usize = (KMER_BYTE_SIZE % 4) / 2;
pub const KMER_CHARS: usize = KMER_BYTE_SIZE % 2;

#[derive(Clone, Copy)]
#[repr(C, packed)]
pub struct kmer_st {
    pub longlongs: [u64; KMER_LONGLONGS],
    pub longs: [u32; KMER_LONGS],
    pub ints: [u16; KMER_INTS],
    pub chars: [u8; KMER_CHARS],
}

pub type Kmer = kmer_st;
pub use crate::src::globals::KmerKey;

impl kmer_st {
    pub const ZERO: Self = Self {
        longlongs: [0; KMER_LONGLONGS],
        longs: [0; KMER_LONGS],
        ints: [0; KMER_INTS],
        chars: [0; KMER_CHARS],
    };
}

const _: () = assert!(size_of::<Kmer>() == KMER_BYTE_SIZE);
