// Rust translation of Velvet src/kmer.c.
/*
Copyright 2007, 2008, 2009 Daniel Zerbino (zerbino@ebi.ac.uk)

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

pub use super::kmer_h::*;
use std::cmp::Ordering;
use std::ffi::c_char;

type Nucleotide = i8;

const UNDEFINED: i32 = 0;
const CHARS: i32 = 1;
const INTS: i32 = 2;
const LONGS: i32 = 3;
const LONGLONGS: i32 = 4;

static mut longWordFilter: u32 = u32::MAX;
static mut intWordFilter: u16 = u16::MAX;
static mut charWordFilter: u8 = u8::MAX;
static mut kmerFilterIndex: i32 = UNDEFINED;
static mut kmerFilterOffset: i32 = 0;
static mut kmerFilterLength: i32 = 0;
static mut longLongKmerFilterIndex: usize = KMER_LONGLONGS.saturating_sub(1);
static mut longLongKmerFilter: u64 = u64::MAX;

static mut keyFilter: u64 = 0;
static mut keyFilterIndex: i32 = UNDEFINED;
static mut keyFilterOffset: i32 = 0;
static mut keyFilterLength: i32 = 0;
static mut longLongKeyFilterIndex: usize = KMER_LONGLONGS.saturating_sub(1);

pub unsafe fn resetWordFilter(wordLength: i32) {
    let mut bits = wordLength.wrapping_mul(2);
    if wordLength < 1 {
        exitErrorf!(1, 0, c"Invalid word length %i.".as_ptr(), wordLength);
    }
    if wordLength > MAXKMERLENGTH {
        exitErrorf!(
            1, 1,
            c"Word length %i greater than max allowed value (%i).\nRecompile Velvet to deal with this word length.".as_ptr(),
            wordLength, MAXKMERLENGTH,
        );
    }

    // Limbs that end up full keep these; an earlier, shorter word may have
    // narrowed them.
    longWordFilter = u32::MAX;
    intWordFilter = u16::MAX;
    charWordFilter = u8::MAX;
    longLongKmerFilterIndex = KMER_LONGLONGS.saturating_sub(1);
    longLongKmerFilter = u64::MAX;

    for i in 0..KMER_LONGLONGS {
        if bits > 64 {
            bits -= 64;
            continue;
        }
        longLongKmerFilterIndex = i;
        longLongKmerFilter = if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        kmerFilterIndex = LONGLONGS;
        kmerFilterOffset = bits - 2;
        kmerFilterLength = bits;
        longWordFilter = 0;
        intWordFilter = 0;
        charWordFilter = 0;
        return;
    }
    if KMER_LONGS != 0 {
        if bits > 32 {
            bits -= 32;
        } else {
            if bits < 32 {
                longWordFilter = (1u32 << bits) - 1;
            }
            kmerFilterIndex = LONGS;
            kmerFilterOffset = bits - 2;
            kmerFilterLength = bits;
            intWordFilter = 0;
            charWordFilter = 0;
            return;
        }
    }
    if KMER_INTS != 0 {
        if bits > 16 {
            bits -= 16;
        } else {
            if bits < 16 {
                intWordFilter = (1u16 << bits) - 1;
            }
            kmerFilterIndex = INTS;
            kmerFilterOffset = bits - 2;
            kmerFilterLength = bits;
            charWordFilter = 0;
            return;
        }
    }
    if KMER_CHARS != 0 {
        if bits < 8 {
            charWordFilter = (1u8 << bits) - 1;
        }
        kmerFilterIndex = CHARS;
        kmerFilterOffset = bits - 2;
        kmerFilterLength = bits;
    }
}

#[inline]
unsafe fn set_key_filter(index: i32, bits: i32, width: i32) {
    keyFilterIndex = index;
    keyFilterLength = bits;
    keyFilterOffset = width - bits;
    keyFilter = (1u64.wrapping_shl(bits as u32) - 1) << keyFilterOffset;
}

pub unsafe fn resetKeyFilter(keyLength: i32) {
    let mut bits = keyLength;
    // The key length is in bits, two per nucleotide.
    if keyLength > MAXKMERLENGTH.saturating_mul(2) {
        exitErrorf!(
            1, 1,
            c"Key length %i greater than max allowed value (%i).\nRecompile Velvet to deal with this word length.".as_ptr(),
            keyLength, MAXKMERLENGTH,
        );
    }
    if KMER_CHARS != 0 && kmerFilterIndex == CHARS {
        if bits > kmerFilterLength {
            bits -= kmerFilterLength;
        } else {
            set_key_filter(CHARS, bits, kmerFilterLength);
            return;
        }
    }
    if KMER_INTS != 0 {
        let width = if kmerFilterIndex == INTS {
            kmerFilterLength
        } else if intWordFilter != 0 {
            16
        } else {
            0
        };
        if width != 0 {
            if bits > width {
                bits -= width;
            } else {
                set_key_filter(INTS, bits, width);
                return;
            }
        }
    }
    if KMER_LONGS != 0 {
        let width = if kmerFilterIndex == LONGS {
            kmerFilterLength
        } else if longWordFilter != 0 {
            32
        } else {
            0
        };
        if width != 0 {
            if bits > width {
                bits -= width;
            } else {
                set_key_filter(LONGS, bits, width);
                return;
            }
        }
    }
    if KMER_LONGLONGS != 0 {
        if kmerFilterIndex == LONGLONGS {
            if bits > kmerFilterLength {
                bits -= kmerFilterLength;
                if bits > 64 {
                    abort();
                }
                longLongKeyFilterIndex = longLongKmerFilterIndex.wrapping_sub(1);
                set_key_filter(LONGLONGS, bits, 64);
            } else {
                longLongKeyFilterIndex = longLongKmerFilterIndex;
                set_key_filter(LONGLONGS, bits, kmerFilterLength);
            }
        } else {
            if bits > 64 {
                abort();
            }
            longLongKeyFilterIndex = longLongKmerFilterIndex;
            set_key_filter(LONGLONGS, bits, 64);
        }
    }
}

macro_rules! limb {
    ($kmer:ident, $field:ident) => {
        (&raw mut (*$kmer).$field).cast()
    };
}
#[inline]
unsafe fn wide_limb(kmer: *mut Kmer, index: usize) -> *mut u64 {
    (&raw mut (*kmer).longlongs).cast::<u64>().add(index)
}

unsafe fn shiftRight(kmer: *mut Kmer) {
    let mut left = 0u64;
    if KMER_CHARS != 0 {
        let ptr: *mut u8 = limb!(kmer, chars);
        let value = ptr.read_unaligned();
        ptr.write_unaligned((value >> 2) + left as u8);
        left = u64::from(value & 3);
    }
    if KMER_INTS != 0 {
        let ptr: *mut u16 = limb!(kmer, ints);
        let value = ptr.read_unaligned();
        ptr.write_unaligned((value >> 2) + ((left << 14) as u16));
        left = u64::from(value & 3);
    }
    if KMER_LONGS != 0 {
        let ptr: *mut u32 = limb!(kmer, longs);
        let value = ptr.read_unaligned();
        ptr.write_unaligned((value >> 2) + ((left << 30) as u32));
        left = u64::from(value & 3);
    }
    for i in (0..KMER_LONGLONGS).rev() {
        let ptr = wide_limb(kmer, i);
        let value = ptr.read_unaligned();
        ptr.write_unaligned((value >> 2) + (left << 62));
        left = value & 3;
    }
}

pub unsafe fn copyKmers(destination: *mut Kmer, source: *mut Kmer) {
    for i in 0..KMER_LONGLONGS {
        wide_limb(destination, i).write_unaligned(wide_limb(source, i).read_unaligned());
    }
    if KMER_LONGS != 0 {
        (*destination).longs = (*source).longs;
    }
    if KMER_INTS != 0 {
        (*destination).ints = (*source).ints;
    }
    if KMER_CHARS != 0 {
        (*destination).chars = (*source).chars;
    }
}

pub unsafe fn compareKmers(k1: *mut Kmer, k2: *mut Kmer) -> i32 {
    macro_rules! compare {
        ($lhs:expr, $rhs:expr) => {
            match $lhs.cmp(&$rhs) {
                Ordering::Less => return -1,
                Ordering::Greater => return 1,
                Ordering::Equal => {}
            }
        };
    }
    if KMER_CHARS != 0 {
        compare!((*k1).chars[0], (*k2).chars[0]);
    }
    if KMER_INTS != 0 {
        let left = (*k1).ints[0];
        let right = (*k2).ints[0];
        compare!(left, right);
    }
    if KMER_LONGS != 0 {
        let left = (*k1).longs[0];
        let right = (*k2).longs[0];
        compare!(left, right);
    }
    for i in (0..KMER_LONGLONGS).rev() {
        compare!(
            wide_limb(k1, i).read_unaligned(),
            wide_limb(k2, i).read_unaligned()
        );
    }
    0
}

pub unsafe fn clearKmer(kmer: *mut Kmer) {
    kmer.write_unaligned(Kmer::ZERO);
}

pub unsafe fn printKmer(kmer: *mut Kmer) {
    if KMER_CHARS != 0 {
        velvetLog!(c"%hx\t".as_ptr(), i32::from((*kmer).chars[0]));
    }
    if KMER_INTS != 0 {
        velvetLog!(c"%x\t".as_ptr(), i32::from((*kmer).ints[0]));
    }
    if KMER_LONGS != 0 {
        velvetLog!(c"%x\t".as_ptr(), (*kmer).longs[0]);
    }
    for i in (0..KMER_LONGLONGS).rev() {
        velvetLog!(
            c"%llx\t".as_ptr(),
            wide_limb(kmer, i).read_unaligned() as i64,
        );
    }
    velvetLog!(c"\n".as_ptr());
}

pub unsafe fn pushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide) {
    let mut carry = 0u64;
    if KMER_LONGLONGS != 0 {
        for i in 0..longLongKmerFilterIndex {
            let ptr = wide_limb(kmer, i);
            let value = ptr.read_unaligned();
            ptr.write_unaligned((value << 2) + carry);
            carry = value >> 62;
        }
        let ptr = wide_limb(kmer, longLongKmerFilterIndex);
        let value = ptr.read_unaligned();
        ptr.write_unaligned(((value << 2) + carry) & longLongKmerFilter);
        carry = value >> 62;
    }
    if KMER_LONGS != 0 {
        let value = (*kmer).longs[0];
        (*kmer).longs[0] = ((value << 2) + carry as u32) & longWordFilter;
        carry = u64::from(value >> 30);
    }
    if KMER_INTS != 0 {
        let value = (*kmer).ints[0];
        (*kmer).ints[0] = ((value << 2) + carry as u16) & intWordFilter;
        carry = u64::from(value >> 14);
    }
    if KMER_CHARS != 0 {
        (*kmer).chars[0] = (((*kmer).chars[0] << 2) + carry as u8) & charWordFilter;
    }

    macro_rules! add_nucleotide {
        ($field:ident, $width:ty) => {{
            let value = (*kmer).$field[0].wrapping_add(nucleotide as $width);
            (*kmer).$field[0] = value;
            value >= nucleotide as $width
        }};
    }
    let add_to_wide = KMER_LONGLONGS != 0;
    let add_to_long = !add_to_wide && KMER_LONGS != 0;
    let add_to_int = !add_to_wide && !add_to_long && KMER_INTS != 0;
    if add_to_wide {
        let ptr = wide_limb(kmer, 0);
        let value = ptr.read_unaligned().wrapping_add(nucleotide as u64);
        ptr.write_unaligned(value);
        if value >= nucleotide as u64 {
            return;
        }
        for i in 1..KMER_LONGLONGS {
            let ptr = wide_limb(kmer, i);
            let value = ptr.read_unaligned().wrapping_add(1);
            ptr.write_unaligned(value);
            if value != 0 {
                return;
            }
        }
    }
    if KMER_LONGS != 0 {
        if add_to_long {
            if add_nucleotide!(longs, u32) {
                return;
            }
        } else {
            (*kmer).longs[0] = (*kmer).longs[0].wrapping_add(1);
            if (*kmer).longs[0] != 0 {
                return;
            }
        }
    }
    if KMER_INTS != 0 {
        if add_to_int {
            if add_nucleotide!(ints, u16) {
                return;
            }
        } else {
            (*kmer).ints[0] = (*kmer).ints[0].wrapping_add(1);
            if (*kmer).ints[0] != 0 {
                return;
            }
        }
    }
    if KMER_CHARS != 0 {
        let increment = if add_to_wide || add_to_long || add_to_int {
            1
        } else {
            nucleotide as u8
        };
        (*kmer).chars[0] = (*kmer).chars[0].wrapping_add(increment);
    }
}

pub unsafe fn popNucleotide(kmer: *mut Kmer) -> Nucleotide {
    let low = if KMER_LONGLONGS != 0 {
        wide_limb(kmer, 0).read_unaligned() as u8
    } else if KMER_LONGS != 0 {
        (*kmer).longs[0] as u8
    } else if KMER_INTS != 0 {
        (*kmer).ints[0] as u8
    } else {
        (*kmer).chars[0]
    };
    shiftRight(kmer);
    (low & 3) as Nucleotide
}

pub unsafe fn reversePushNucleotide(kmer: *mut Kmer, nucleotide: Nucleotide) {
    shiftRight(kmer);
    let high = (nucleotide as u64) << kmerFilterOffset;
    match kmerFilterIndex {
        UNDEFINED => abort(),
        LONGLONGS if KMER_LONGLONGS != 0 => {
            let ptr = wide_limb(kmer, longLongKmerFilterIndex);
            ptr.write_unaligned(ptr.read_unaligned().wrapping_add(high));
        }
        LONGS if KMER_LONGS != 0 => (*kmer).longs[0] = (*kmer).longs[0].wrapping_add(high as u32),
        INTS if KMER_INTS != 0 => (*kmer).ints[0] = (*kmer).ints[0].wrapping_add(high as u16),
        CHARS if KMER_CHARS != 0 => (*kmer).chars[0] = (*kmer).chars[0].wrapping_add(high as u8),
        _ => exitErrorf!(1, 1, c"Anomaly in k-mer filering".as_ptr()),
    }
}

pub unsafe fn getKmerKey(kmer: *mut Kmer) -> KmerKey {
    let mut key = 0u64;
    if KMER_CHARS != 0 {
        let chars = u64::from((*kmer).chars[0]);
        if keyFilterIndex == CHARS {
            return (chars & keyFilter) >> keyFilterOffset;
        }
        key = chars;
    }
    if KMER_INTS != 0 {
        let ints = u64::from((*kmer).ints[0]);
        if keyFilterIndex == INTS {
            return (key << keyFilterLength) + ((ints & keyFilter) >> keyFilterOffset);
        }
        key = (key << 16) + ints;
    }
    if KMER_LONGS != 0 {
        let longs = u64::from((*kmer).longs[0]);
        if keyFilterIndex == LONGS {
            return (key << keyFilterLength) + ((longs & keyFilter) >> keyFilterOffset);
        }
        key = (key << 32) + longs;
    }
    if KMER_LONGLONGS != 0 && keyFilterIndex == LONGLONGS {
        if longLongKeyFilterIndex != longLongKmerFilterIndex {
            key = key
                .wrapping_shl(kmerFilterLength as u32)
                .wrapping_add(wide_limb(kmer, longLongKmerFilterIndex).read_unaligned());
        }
        return key.wrapping_shl(keyFilterLength as u32).wrapping_add(
            (wide_limb(kmer, longLongKeyFilterIndex).read_unaligned() & keyFilter)
                >> keyFilterOffset,
        );
    }
    abort();
}

/// Undoes what an earlier run in this process left behind.
pub(crate) unsafe fn reset_globals() {
    longWordFilter = u32::MAX;
    intWordFilter = u16::MAX;
    charWordFilter = u8::MAX;
    kmerFilterIndex = UNDEFINED;
    kmerFilterOffset = 0;
    kmerFilterLength = 0;
    longLongKmerFilterIndex = KMER_LONGLONGS.saturating_sub(1);
    longLongKmerFilter = u64::MAX;
    keyFilter = 0;
    keyFilterIndex = UNDEFINED;
    keyFilterOffset = 0;
    keyFilterLength = 0;
    longLongKeyFilterIndex = KMER_LONGLONGS.saturating_sub(1);
}
