// Rust translation of Velvet src/tightString.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::utility::{callocOrExit3, mallocOrExit3, reallocOrExit4};

pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Nucleotide;

pub type Codon = c_uchar;
pub type TightString = tString_st;
static Adenine: Nucleotide = 0 as Nucleotide;
static Cytosine: Nucleotide = 1 as Nucleotide;
static Guanine: Nucleotide = 2 as Nucleotide;
static Thymine: Nucleotide = 3 as Nucleotide;
static FILTER0: Codon = !(3 as Codon as c_int) as Codon;
static FILTER1: Codon = !((3 as c_int as Codon as c_int) << 2 as c_int) as Codon;
static FILTER2: Codon = !((3 as c_int as Codon as c_int) << 4 as c_int) as Codon;
static FILTER3: Codon = !((3 as c_int as Codon as c_int) << 6 as c_int) as Codon;
pub unsafe fn writeNucleotideNumber(
    mut nucleotide: Nucleotide,
    mut codonPtr: *mut Codon,
    mut position: Coordinate,
) {
    if position == 3 as Coordinate {
        *codonPtr = (*codonPtr as c_int & FILTER3 as c_int) as Codon;
        *codonPtr = (*codonPtr as c_int + ((nucleotide as c_int) << 6 as c_int)) as Codon;
    } else if position == 2 as Coordinate {
        *codonPtr = (*codonPtr as c_int & FILTER2 as c_int) as Codon;
        *codonPtr = (*codonPtr as c_int + ((nucleotide as c_int) << 4 as c_int)) as Codon;
    } else if position == 1 as Coordinate {
        *codonPtr = (*codonPtr as c_int & FILTER1 as c_int) as Codon;
        *codonPtr = (*codonPtr as c_int + ((nucleotide as c_int) << 2 as c_int)) as Codon;
    } else if position == 0 as Coordinate {
        *codonPtr = (*codonPtr as c_int & FILTER0 as c_int) as Codon;
        *codonPtr = (*codonPtr as c_int + nucleotide as c_int) as Codon;
    }
}
pub unsafe fn getTightStringInArray(
    mut tString: *mut TightString,
    mut position: IDnum,
) -> *mut TightString {
    return tString.offset(position as isize);
}
pub unsafe fn writeNucleotide(
    mut nucleotide: Nucleotide,
    mut codonPtr: *mut Codon,
    mut position: c_int,
) {
    let mut nucleotideNum: c_int = 0;
    let mut current_block_10: u64;
    match nucleotide as c_int {
        65 => {
            nucleotideNum = Adenine as c_int;
            current_block_10 = 1054647088692577877;
        }
        67 => {
            nucleotideNum = Cytosine as c_int;
            current_block_10 = 1054647088692577877;
        }
        71 => {
            nucleotideNum = Guanine as c_int;
            current_block_10 = 1054647088692577877;
        }
        84 => {
            nucleotideNum = Thymine as c_int;
            current_block_10 = 1054647088692577877;
        }
        78 => {
            nucleotideNum = Adenine as c_int;
            current_block_10 = 1054647088692577877;
        }
        97 => {
            nucleotideNum = Adenine as c_int;
            current_block_10 = 1054647088692577877;
        }
        99 => {
            nucleotideNum = Cytosine as c_int;
            current_block_10 = 1054647088692577877;
        }
        103 => {
            nucleotideNum = Guanine as c_int;
            current_block_10 = 1054647088692577877;
        }
        116 => {
            nucleotideNum = Thymine as c_int;
            current_block_10 = 1054647088692577877;
        }
        110 => {
            nucleotideNum = Adenine as c_int;
            current_block_10 = 3423167110703549460;
        }
        _ => {
            current_block_10 = 3423167110703549460;
        }
    }
    match current_block_10 {
        3423167110703549460 => {
            nucleotideNum = Adenine as c_int;
        }
        _ => {}
    }
    writeNucleotideNumber(
        nucleotideNum as Nucleotide,
        codonPtr,
        position as Coordinate,
    );
}
unsafe fn fillTightStringWithString(
    mut tString: *mut TightString,
    mut sequence: *mut c_char,
    mut newSequence: *mut Codon,
) {
    let mut index: c_int = 0;
    (*tString).sequence = newSequence;
    index = 0;
    while (index as IDnum) < (*tString).length {
        writeNucleotide(
            *sequence.offset(index as isize) as Nucleotide,
            newSequence.offset((index / 4) as isize) as *mut Codon,
            index % 4,
        );
        index += 1;
    }
    free(sequence as *mut c_void);
}
pub unsafe fn newTightStringArrayFromStringArray(
    mut sequences: *mut *mut c_char,
    mut sequenceCount: IDnum,
    mut tSeqMem: *mut *mut c_char,
) -> *mut TightString {
    let mut sequenceIndex: IDnum = 0;
    let mut tmp: *mut Codon = ::core::ptr::null_mut::<Codon>();
    let mut tStringArray: *mut TightString = mallocOrExit3(
        sequenceCount as size_t,
        size_of::<TightString>() as size_t,
        c"TightString".as_ptr(),
    ) as *mut TightString;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut arrayLength: c_int = 0;
    sequenceIndex = 0 as IDnum;
    while sequenceIndex < sequenceCount {
        (*tStringArray.offset(sequenceIndex as isize)).length =
            strlen(*sequences.offset(sequenceIndex as isize)) as IDnum;
        arrayLength = (((*tStringArray.offset(sequenceIndex as isize)).length + 3 as IDnum)
            / 4 as IDnum) as c_int;
        totalLength = (totalLength as c_long + arrayLength as c_long) as Coordinate;
        sequenceIndex += 1;
    }
    *tSeqMem = callocOrExit3(
        totalLength as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    tmp = *tSeqMem as *mut Codon;
    sequenceIndex = 0 as IDnum;
    while sequenceIndex < sequenceCount {
        fillTightStringWithString(
            tStringArray.offset(sequenceIndex as isize) as *mut TightString,
            *sequences.offset(sequenceIndex as isize),
            tmp,
        );
        arrayLength = (((*tStringArray.offset(sequenceIndex as isize)).length + 3 as IDnum)
            / 4 as IDnum) as c_int;
        tmp = tmp.offset(arrayLength as isize);
        sequenceIndex += 1;
    }
    free(sequences as *mut c_void);
    return tStringArray;
}
pub unsafe fn readNucleotide(mut nucleotide: Nucleotide) -> c_char {
    match nucleotide as c_int {
        0 => return 'A' as i32 as c_char,
        1 => return 'C' as i32 as c_char,
        2 => return 'G' as i32 as c_char,
        3 => return 'T' as i32 as c_char,
        _ => {}
    }
    return '?' as i32 as c_char;
}
pub unsafe fn readTightString(mut tString: *mut TightString) -> *mut c_char {
    let mut index: Coordinate = 0;
    let mut index4: Coordinate = 0;
    let mut string: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut codon: Codon = 0;
    if tString.is_null() || (*tString).length == 0 as IDnum {
        string = callocOrExit3(5 as size_t, size_of::<c_char>() as size_t, c"char".as_ptr())
            as *mut c_char;
        strcpy(string, c"VOID".as_ptr());
        return string;
    }
    string = callocOrExit3(
        ((*tString).length + 1 as IDnum) as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    index = 0 as Coordinate;
    while index < ((*tString).length / 4 as IDnum) as Coordinate {
        index4 = index << 2 as c_int;
        codon = *(*tString).sequence.offset(index as isize);
        *string.offset(index4 as isize) = readNucleotide((codon as c_int & 3) as Nucleotide);
        *string.offset((index4 + 1 as Coordinate) as isize) =
            readNucleotide(((codon as c_int & 12) >> 2) as Nucleotide);
        *string.offset((index4 + 2 as Coordinate) as isize) =
            readNucleotide(((codon as c_int & 48) >> 4) as Nucleotide);
        *string.offset((index4 + 3 as Coordinate) as isize) =
            readNucleotide(((codon as c_int & 192) >> 6) as Nucleotide);
        index += 1;
    }
    index4 = index << 2 as c_int;
    if (*tString).length % 4 as IDnum != 0 {
        codon = *(*tString).sequence.offset(index as isize);
    }
    let mut current_block_20: u64;
    match (*tString).length % 4 as IDnum {
        3 => {
            *string.offset((index4 + 3 as Coordinate) as isize) =
                readNucleotide(((codon as c_int & 192) >> 6) as Nucleotide);
            current_block_20 = 724627697714116933;
        }
        2 => {
            current_block_20 = 724627697714116933;
        }
        1 => {
            current_block_20 = 7920402844447753212;
        }
        0 => {
            current_block_20 = 786140913378580351;
        }
        _ => {
            current_block_20 = 8457315219000651999;
        }
    }
    match current_block_20 {
        724627697714116933 => {
            *string.offset((index4 + 2 as Coordinate) as isize) =
                readNucleotide(((codon as c_int & 48) >> 4) as Nucleotide);
            current_block_20 = 7920402844447753212;
        }
        _ => {}
    }
    match current_block_20 {
        7920402844447753212 => {
            *string.offset((index4 + 1 as Coordinate) as isize) =
                readNucleotide(((codon as c_int & 12) >> 2) as Nucleotide);
            current_block_20 = 786140913378580351;
        }
        _ => {}
    }
    match current_block_20 {
        786140913378580351 => {
            *string.offset(index4 as isize) = readNucleotide((codon as c_int & 3) as Nucleotide);
        }
        _ => {}
    }
    *string.offset((*tString).length as isize) = '\0' as i32 as c_char;
    return string;
}
pub unsafe fn getNucleotide(
    mut nucleotideIndex: Coordinate,
    mut tString: *mut TightString,
) -> Nucleotide {
    let mut codon: Codon = *(*tString)
        .sequence
        .offset((nucleotideIndex / 4 as Coordinate) as isize);
    match nucleotideIndex % 4 as Coordinate {
        3 => {
            return ((codon as c_int & 192) >> 6) as Nucleotide;
        }
        2 => {
            return ((codon as c_int & 48) >> 4) as Nucleotide;
        }
        1 => {
            return ((codon as c_int & 12) >> 2) as Nucleotide;
        }
        0 => return (codon as c_int & 3) as Nucleotide,
        _ => {}
    }
    return '?' as i32 as Nucleotide;
}
pub unsafe fn readTightStringFragment(
    mut tString: *mut TightString,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut string: *mut c_char,
) {
    let mut index: Coordinate = 0;
    let mut inFinish: Coordinate = finish;
    if start >= (*tString).length as Coordinate {
        *string.offset(0 as isize) = '\0' as i32 as c_char;
        return;
    }
    if inFinish > (*tString).length as Coordinate {
        inFinish = (*tString).length as Coordinate;
    }
    index = start;
    while index < inFinish {
        *string.offset((index - start) as isize) = readNucleotide(getNucleotide(index, tString));
        index += 1;
    }
    *string.offset((inFinish - start) as isize) = '\0' as i32 as c_char;
}
pub unsafe fn getNucleotideChar(
    mut nucleotideIndex: Coordinate,
    mut tString: *mut TightString,
) -> c_char {
    let mut codon: Codon = 0;
    codon = *(*tString)
        .sequence
        .offset((nucleotideIndex / 4 as Coordinate) as isize);
    match nucleotideIndex % 4 as Coordinate {
        3 => {
            return readNucleotide(((codon as c_int & 192) >> 6) as Nucleotide);
        }
        2 => {
            return readNucleotide(((codon as c_int & 48) >> 4) as Nucleotide);
        }
        1 => {
            return readNucleotide(((codon as c_int & 12) >> 2) as Nucleotide);
        }
        0 => {
            return readNucleotide((codon as c_int & 3) as Nucleotide);
        }
        _ => {}
    }
    return '?' as i32 as c_char;
}
pub unsafe fn newTightString(mut length: Coordinate) -> *mut TightString {
    let mut arrayLength: Coordinate = length / 4 as Coordinate;
    let mut index: Coordinate = 0;
    let mut newTString: *mut TightString = mallocOrExit3(
        1 as size_t,
        size_of::<TightString>() as size_t,
        c"TightString".as_ptr(),
    ) as *mut TightString;
    if length % 4 as Coordinate > 0 as Coordinate {
        arrayLength += 1;
    }
    (*newTString).length = length as IDnum;
    (*newTString).sequence = callocOrExit3(
        arrayLength as size_t,
        size_of::<Codon>() as size_t,
        c"Codon".as_ptr(),
    ) as *mut Codon;
    index = 0 as Coordinate;
    while index < arrayLength {
        *(*newTString).sequence.offset(index as isize) = 0 as Codon;
        index += 1;
    }
    return newTString;
}
pub unsafe fn writeNucleotideAtPosition(
    mut nucleotide: Nucleotide,
    mut position: Coordinate,
    mut tString: *mut TightString,
) {
    if position >= (*tString).length as Coordinate {
        return;
    }
    writeNucleotideNumber(
        nucleotide,
        (*tString)
            .sequence
            .offset((position / 4 as Coordinate) as isize) as *mut Codon,
        position % 4 as Coordinate,
    );
}
pub unsafe fn getLength(mut tString: *mut TightString) -> IDnum {
    return (*tString).length;
}
pub unsafe fn destroyTightString(mut tString: *mut TightString) {
    free((*tString).sequence as *mut c_void);
    free(tString as *mut c_void);
}
pub unsafe fn setTightStringLength(mut tString: *mut TightString, mut length: Coordinate) {
    let mut arrayLength: Coordinate = ((*tString).length / 4 as IDnum) as Coordinate;
    let mut newArrayLength: Coordinate = length / 4 as Coordinate;
    if (*tString).length % 4 as IDnum > 0 as IDnum {
        arrayLength += 1;
    }
    if length % 4 as Coordinate > 0 as Coordinate {
        newArrayLength += 1;
    }
    if newArrayLength > arrayLength {
        (*tString).sequence = reallocOrExit4(
            (*tString).sequence as *mut c_void,
            newArrayLength as size_t,
            size_of::<Codon>() as size_t,
            c"Codon".as_ptr(),
        ) as *mut Codon;
        arrayLength = newArrayLength;
    }
    (*tString).length = length as IDnum;
}
pub unsafe fn exportTightString(
    mut outfile: *mut FILE,
    mut sequence: *mut TightString,
    mut index: IDnum,
) {
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut str: [c_char; 100] = [0; 100];
    if sequence.is_null() {
        return;
    }
    velvetFprintf!(
        outfile,
        c">SEQUENCE_%ld_length_%lld\n".as_ptr(),
        index as c_long,
        getLength(sequence) as c_longlong,
    );
    start = 0 as Coordinate;
    while start <= getLength(sequence) as Coordinate {
        finish = start + 60 as Coordinate;
        readTightStringFragment(sequence, start, finish, &raw mut str as *mut c_char);
        velvetFprintf!(outfile, c"%s\n".as_ptr(), &raw mut str as *mut c_char,);
        start = finish;
    }
}

pub use crate::src::graphStats::tString_st;
