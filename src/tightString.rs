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

extern "C" {
    fn strtod(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn mallocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn callocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn reallocOrExit4(
        ptr: *mut ::core::ffi::c_void,
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int8_t = __int8_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;

pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Nucleotide;

pub type Codon = ::core::ffi::c_uchar;
pub type TightString = tString_st;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn atol(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_long {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn atoll(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong & 0xff00000000000000 as ::core::ffi::c_ulonglong)
        >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000000000 as ::core::ffi::c_ulonglong)
            >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000000000 as ::core::ffi::c_ulonglong)
            >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
#[inline]
unsafe extern "C" fn __uint16_identity(mut __x: __uint16_t) -> __uint16_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint32_identity(mut __x: __uint32_t) -> __uint32_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint64_identity(mut __x: __uint64_t) -> __uint64_t {
    return __x;
}
#[inline]
unsafe extern "C" fn bsearch(
    mut __key: *const ::core::ffi::c_void,
    mut __base: *const ::core::ffi::c_void,
    mut __nmemb: size_t,
    mut __size: size_t,
    mut __compar: __compar_fn_t,
) -> *mut ::core::ffi::c_void {
    let mut __l: size_t = 0;
    let mut __u: size_t = 0;
    let mut __idx: size_t = 0;
    let mut __p: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();
    let mut __comparison: ::core::ffi::c_int = 0;
    __l = 0 as size_t;
    __u = __nmemb;
    while __l < __u {
        __idx = __l.wrapping_add(__u).wrapping_div(2 as size_t);
        __p = (__base as *const ::core::ffi::c_char).offset(__idx.wrapping_mul(__size) as isize)
            as *const ::core::ffi::c_void;
        __comparison = Some(__compar.expect("non-null function pointer"))
            .expect("non-null function pointer")(__key, __p);
        if __comparison < 0 as ::core::ffi::c_int {
            __u = __idx;
        } else if __comparison > 0 as ::core::ffi::c_int {
            __l = __idx.wrapping_add(1 as size_t);
        } else {
            return __p as *mut ::core::ffi::c_void;
        }
    }
    return NULL;
}
#[inline]
unsafe extern "C" fn atof(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double {
    return strtod(__nptr, NULL as *mut *mut ::core::ffi::c_char);
}
pub const _IO_EOF_SEEN: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const _IO_ERR_SEEN: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vprintf(
    mut __fmt: *const ::core::ffi::c_char,
    mut __arg: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    return vfprintf(stdout, __fmt, __arg);
}
#[inline]
unsafe extern "C" fn getchar() -> ::core::ffi::c_int {
    return getc(stdin);
}
#[inline]
unsafe extern "C" fn fgetc_unlocked(mut __fp: *mut FILE) -> ::core::ffi::c_int {
    return if ((*__fp)._IO_read_ptr >= (*__fp)._IO_read_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __uflow(__fp)
    } else {
        let fresh2 = (*__fp)._IO_read_ptr;
        (*__fp)._IO_read_ptr = (*__fp)._IO_read_ptr.offset(1);
        *(fresh2 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn getc_unlocked(mut __fp: *mut FILE) -> ::core::ffi::c_int {
    return if ((*__fp)._IO_read_ptr >= (*__fp)._IO_read_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __uflow(__fp)
    } else {
        let fresh0 = (*__fp)._IO_read_ptr;
        (*__fp)._IO_read_ptr = (*__fp)._IO_read_ptr.offset(1);
        *(fresh0 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn getchar_unlocked() -> ::core::ffi::c_int {
    return if ((*stdin)._IO_read_ptr >= (*stdin)._IO_read_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __uflow(stdin)
    } else {
        let fresh1 = (*stdin)._IO_read_ptr;
        (*stdin)._IO_read_ptr = (*stdin)._IO_read_ptr.offset(1);
        *(fresh1 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn putchar(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return putc(__c, stdout);
}
#[inline]
unsafe extern "C" fn fputc_unlocked(
    mut __c: ::core::ffi::c_int,
    mut __stream: *mut FILE,
) -> ::core::ffi::c_int {
    return if ((*__stream)._IO_write_ptr >= (*__stream)._IO_write_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __overflow(__stream, __c as ::core::ffi::c_uchar as ::core::ffi::c_int)
    } else {
        let fresh3 = (*__stream)._IO_write_ptr;
        (*__stream)._IO_write_ptr = (*__stream)._IO_write_ptr.offset(1);
        *fresh3 = __c as ::core::ffi::c_char;
        *fresh3 as ::core::ffi::c_uchar as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn putc_unlocked(
    mut __c: ::core::ffi::c_int,
    mut __stream: *mut FILE,
) -> ::core::ffi::c_int {
    return if ((*__stream)._IO_write_ptr >= (*__stream)._IO_write_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __overflow(__stream, __c as ::core::ffi::c_uchar as ::core::ffi::c_int)
    } else {
        let fresh4 = (*__stream)._IO_write_ptr;
        (*__stream)._IO_write_ptr = (*__stream)._IO_write_ptr.offset(1);
        *fresh4 = __c as ::core::ffi::c_char;
        *fresh4 as ::core::ffi::c_uchar as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn putchar_unlocked(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if ((*stdout)._IO_write_ptr >= (*stdout)._IO_write_end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        __overflow(stdout, __c as ::core::ffi::c_uchar as ::core::ffi::c_int)
    } else {
        let fresh5 = (*stdout)._IO_write_ptr;
        (*stdout)._IO_write_ptr = (*stdout)._IO_write_ptr.offset(1);
        *fresh5 = __c as ::core::ffi::c_char;
        *fresh5 as ::core::ffi::c_uchar as ::core::ffi::c_int
    };
}
#[inline]
unsafe extern "C" fn feof_unlocked(mut __stream: *mut FILE) -> ::core::ffi::c_int {
    return ((*__stream)._flags & _IO_EOF_SEEN != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn ferror_unlocked(mut __stream: *mut FILE) -> ::core::ffi::c_int {
    return ((*__stream)._flags & _IO_ERR_SEEN != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
static mut Adenine: Nucleotide = 0 as Nucleotide;
static mut Cytosine: Nucleotide = 1 as Nucleotide;
static mut Guanine: Nucleotide = 2 as Nucleotide;
static mut Thymine: Nucleotide = 3 as Nucleotide;
static mut FILTER0: Codon = !(3 as ::core::ffi::c_int as Codon as ::core::ffi::c_int) as Codon;
static mut FILTER1: Codon =
    !((3 as ::core::ffi::c_int as Codon as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as Codon;
static mut FILTER2: Codon =
    !((3 as ::core::ffi::c_int as Codon as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as Codon;
static mut FILTER3: Codon =
    !((3 as ::core::ffi::c_int as Codon as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as Codon;
#[no_mangle]
pub unsafe extern "C" fn writeNucleotideNumber(
    mut nucleotide: Nucleotide,
    mut codonPtr: *mut Codon,
    mut position: Coordinate,
) {
    if position == 3 as Coordinate {
        *codonPtr = (*codonPtr as ::core::ffi::c_int & FILTER3 as ::core::ffi::c_int) as Codon;
        *codonPtr = (*codonPtr as ::core::ffi::c_int
            + ((nucleotide as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
            as Codon;
    } else if position == 2 as Coordinate {
        *codonPtr = (*codonPtr as ::core::ffi::c_int & FILTER2 as ::core::ffi::c_int) as Codon;
        *codonPtr = (*codonPtr as ::core::ffi::c_int
            + ((nucleotide as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
            as Codon;
    } else if position == 1 as Coordinate {
        *codonPtr = (*codonPtr as ::core::ffi::c_int & FILTER1 as ::core::ffi::c_int) as Codon;
        *codonPtr = (*codonPtr as ::core::ffi::c_int
            + ((nucleotide as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
            as Codon;
    } else if position == 0 as Coordinate {
        *codonPtr = (*codonPtr as ::core::ffi::c_int & FILTER0 as ::core::ffi::c_int) as Codon;
        *codonPtr = (*codonPtr as ::core::ffi::c_int + nucleotide as ::core::ffi::c_int) as Codon;
    }
}
#[no_mangle]
pub unsafe extern "C" fn getTightStringInArray(
    mut tString: *mut TightString,
    mut position: IDnum,
) -> *mut TightString {
    return tString.offset(position as isize);
}
#[no_mangle]
pub unsafe extern "C" fn writeNucleotide(
    mut nucleotide: Nucleotide,
    mut codonPtr: *mut Codon,
    mut position: ::core::ffi::c_int,
) {
    let mut nucleotideNum: ::core::ffi::c_int = 0;
    let mut current_block_10: u64;
    match nucleotide as ::core::ffi::c_int {
        65 => {
            nucleotideNum = Adenine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        67 => {
            nucleotideNum = Cytosine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        71 => {
            nucleotideNum = Guanine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        84 => {
            nucleotideNum = Thymine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        78 => {
            nucleotideNum = Adenine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        97 => {
            nucleotideNum = Adenine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        99 => {
            nucleotideNum = Cytosine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        103 => {
            nucleotideNum = Guanine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        116 => {
            nucleotideNum = Thymine as ::core::ffi::c_int;
            current_block_10 = 1054647088692577877;
        }
        110 => {
            nucleotideNum = Adenine as ::core::ffi::c_int;
            current_block_10 = 3423167110703549460;
        }
        _ => {
            current_block_10 = 3423167110703549460;
        }
    }
    match current_block_10 {
        3423167110703549460 => {
            nucleotideNum = Adenine as ::core::ffi::c_int;
        }
        _ => {}
    }
    writeNucleotideNumber(
        nucleotideNum as Nucleotide,
        codonPtr,
        position as Coordinate,
    );
}
unsafe extern "C" fn fillTightStringWithString(
    mut tString: *mut TightString,
    mut sequence: *mut ::core::ffi::c_char,
    mut newSequence: *mut Codon,
) {
    let mut index: ::core::ffi::c_int = 0;
    (*tString).sequence = newSequence;
    index = 0 as ::core::ffi::c_int;
    while (index as IDnum) < (*tString).length {
        writeNucleotide(
            *sequence.offset(index as isize) as Nucleotide,
            newSequence.offset((index / 4 as ::core::ffi::c_int) as isize) as *mut Codon,
            index % 4 as ::core::ffi::c_int,
        );
        index += 1;
    }
    free(sequence as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn newTightStringArrayFromStringArray(
    mut sequences: *mut *mut ::core::ffi::c_char,
    mut sequenceCount: IDnum,
    mut tSeqMem: *mut *mut ::core::ffi::c_char,
) -> *mut TightString {
    let mut sequenceIndex: IDnum = 0;
    let mut tmp: *mut Codon = ::core::ptr::null_mut::<Codon>();
    let mut tStringArray: *mut TightString = mallocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<TightString>() as size_t,
        b"TightString\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut TightString;
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut arrayLength: ::core::ffi::c_int = 0;
    sequenceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sequenceIndex < sequenceCount {
        (*tStringArray.offset(sequenceIndex as isize)).length =
            strlen(*sequences.offset(sequenceIndex as isize)) as IDnum;
        arrayLength = (((*tStringArray.offset(sequenceIndex as isize)).length + 3 as IDnum)
            / 4 as IDnum) as ::core::ffi::c_int;
        totalLength =
            (totalLength as ::core::ffi::c_long + arrayLength as ::core::ffi::c_long) as Coordinate;
        sequenceIndex += 1;
    }
    *tSeqMem = callocOrExit3(
        totalLength as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    tmp = *tSeqMem as *mut Codon;
    sequenceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sequenceIndex < sequenceCount {
        fillTightStringWithString(
            tStringArray.offset(sequenceIndex as isize) as *mut TightString,
            *sequences.offset(sequenceIndex as isize),
            tmp,
        );
        arrayLength = (((*tStringArray.offset(sequenceIndex as isize)).length + 3 as IDnum)
            / 4 as IDnum) as ::core::ffi::c_int;
        tmp = tmp.offset(arrayLength as isize);
        sequenceIndex += 1;
    }
    free(sequences as *mut ::core::ffi::c_void);
    return tStringArray;
}
#[no_mangle]
pub unsafe extern "C" fn readNucleotide(mut nucleotide: Nucleotide) -> ::core::ffi::c_char {
    match nucleotide as ::core::ffi::c_int {
        0 => return 'A' as i32 as ::core::ffi::c_char,
        1 => return 'C' as i32 as ::core::ffi::c_char,
        2 => return 'G' as i32 as ::core::ffi::c_char,
        3 => return 'T' as i32 as ::core::ffi::c_char,
        _ => {}
    }
    return '?' as i32 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn readTightString(
    mut tString: *mut TightString,
) -> *mut ::core::ffi::c_char {
    let mut index: Coordinate = 0;
    let mut index4: Coordinate = 0;
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut codon: Codon = 0;
    if tString.is_null() || (*tString).length == 0 as IDnum {
        string = callocOrExit3(
            5 as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        strcpy(string, b"VOID\0" as *const u8 as *const ::core::ffi::c_char);
        return string;
    }
    string = callocOrExit3(
        ((*tString).length + 1 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    index = 0 as Coordinate;
    while index < ((*tString).length / 4 as IDnum) as Coordinate {
        index4 = index << 2 as ::core::ffi::c_int;
        codon = *(*tString).sequence.offset(index as isize);
        *string.offset(index4 as isize) =
            readNucleotide((codon as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as Nucleotide);
        *string.offset((index4 + 1 as Coordinate) as isize) = readNucleotide(
            ((codon as ::core::ffi::c_int & 12 as ::core::ffi::c_int) >> 2 as ::core::ffi::c_int)
                as Nucleotide,
        );
        *string.offset((index4 + 2 as Coordinate) as isize) = readNucleotide(
            ((codon as ::core::ffi::c_int & 48 as ::core::ffi::c_int) >> 4 as ::core::ffi::c_int)
                as Nucleotide,
        );
        *string.offset((index4 + 3 as Coordinate) as isize) = readNucleotide(
            ((codon as ::core::ffi::c_int & 192 as ::core::ffi::c_int) >> 6 as ::core::ffi::c_int)
                as Nucleotide,
        );
        index += 1;
    }
    index4 = index << 2 as ::core::ffi::c_int;
    codon = *(*tString).sequence.offset(index as isize);
    let mut current_block_20: u64;
    match (*tString).length % 4 as IDnum {
        3 => {
            *string.offset((index4 + 3 as Coordinate) as isize) = readNucleotide(
                ((codon as ::core::ffi::c_int & 192 as ::core::ffi::c_int)
                    >> 6 as ::core::ffi::c_int) as Nucleotide,
            );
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
            *string.offset((index4 + 2 as Coordinate) as isize) = readNucleotide(
                ((codon as ::core::ffi::c_int & 48 as ::core::ffi::c_int)
                    >> 4 as ::core::ffi::c_int) as Nucleotide,
            );
            current_block_20 = 7920402844447753212;
        }
        _ => {}
    }
    match current_block_20 {
        7920402844447753212 => {
            *string.offset((index4 + 1 as Coordinate) as isize) = readNucleotide(
                ((codon as ::core::ffi::c_int & 12 as ::core::ffi::c_int)
                    >> 2 as ::core::ffi::c_int) as Nucleotide,
            );
            current_block_20 = 786140913378580351;
        }
        _ => {}
    }
    match current_block_20 {
        786140913378580351 => {
            *string.offset(index4 as isize) = readNucleotide(
                (codon as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as Nucleotide,
            );
        }
        _ => {}
    }
    *string.offset((*tString).length as isize) = '\0' as i32 as ::core::ffi::c_char;
    return string;
}
#[no_mangle]
pub unsafe extern "C" fn getNucleotide(
    mut nucleotideIndex: Coordinate,
    mut tString: *mut TightString,
) -> Nucleotide {
    let mut codon: Codon = *(*tString)
        .sequence
        .offset((nucleotideIndex / 4 as Coordinate) as isize);
    match nucleotideIndex % 4 as Coordinate {
        3 => {
            return ((codon as ::core::ffi::c_int & 192 as ::core::ffi::c_int)
                >> 6 as ::core::ffi::c_int) as Nucleotide;
        }
        2 => {
            return ((codon as ::core::ffi::c_int & 48 as ::core::ffi::c_int)
                >> 4 as ::core::ffi::c_int) as Nucleotide;
        }
        1 => {
            return ((codon as ::core::ffi::c_int & 12 as ::core::ffi::c_int)
                >> 2 as ::core::ffi::c_int) as Nucleotide;
        }
        0 => return (codon as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as Nucleotide,
        _ => {}
    }
    return '?' as i32 as Nucleotide;
}
#[no_mangle]
pub unsafe extern "C" fn readTightStringFragment(
    mut tString: *mut TightString,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut string: *mut ::core::ffi::c_char,
) {
    let mut index: Coordinate = 0;
    let mut inFinish: Coordinate = finish;
    if start >= (*tString).length as Coordinate {
        *string.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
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
    *string.offset((inFinish - start) as isize) = '\0' as i32 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn getNucleotideChar(
    mut nucleotideIndex: Coordinate,
    mut tString: *mut TightString,
) -> ::core::ffi::c_char {
    let mut codon: Codon = 0;
    codon = *(*tString)
        .sequence
        .offset((nucleotideIndex / 4 as Coordinate) as isize);
    match nucleotideIndex % 4 as Coordinate {
        3 => {
            return readNucleotide(
                ((codon as ::core::ffi::c_int & 192 as ::core::ffi::c_int)
                    >> 6 as ::core::ffi::c_int) as Nucleotide,
            );
        }
        2 => {
            return readNucleotide(
                ((codon as ::core::ffi::c_int & 48 as ::core::ffi::c_int)
                    >> 4 as ::core::ffi::c_int) as Nucleotide,
            );
        }
        1 => {
            return readNucleotide(
                ((codon as ::core::ffi::c_int & 12 as ::core::ffi::c_int)
                    >> 2 as ::core::ffi::c_int) as Nucleotide,
            );
        }
        0 => {
            return readNucleotide(
                (codon as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as Nucleotide,
            );
        }
        _ => {}
    }
    return '?' as i32 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn newTightString(mut length: Coordinate) -> *mut TightString {
    let mut arrayLength: Coordinate = length / 4 as Coordinate;
    let mut index: Coordinate = 0;
    let mut newTString: *mut TightString = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<TightString>() as size_t,
        b"TightString\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut TightString;
    if length % 4 as Coordinate > 0 as Coordinate {
        arrayLength += 1;
    }
    (*newTString).length = length as IDnum;
    (*newTString).sequence = callocOrExit3(
        arrayLength as size_t,
        ::core::mem::size_of::<Codon>() as size_t,
        b"Codon\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Codon;
    index = 0 as Coordinate;
    while index < arrayLength {
        *(*newTString).sequence.offset(index as isize) = 0 as Codon;
        index += 1;
    }
    return newTString;
}
#[no_mangle]
pub unsafe extern "C" fn writeNucleotideAtPosition(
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
#[no_mangle]
pub unsafe extern "C" fn getLength(mut tString: *mut TightString) -> IDnum {
    return (*tString).length;
}
#[no_mangle]
pub unsafe extern "C" fn destroyTightString(mut tString: *mut TightString) {
    free((*tString).sequence as *mut ::core::ffi::c_void);
    free(tString as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn setTightStringLength(
    mut tString: *mut TightString,
    mut length: Coordinate,
) {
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
            (*tString).sequence as *mut ::core::ffi::c_void,
            newArrayLength as size_t,
            ::core::mem::size_of::<Codon>() as size_t,
            b"Codon\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut Codon;
        arrayLength = newArrayLength;
    }
    (*tString).length = length as IDnum;
}
#[no_mangle]
pub unsafe extern "C" fn exportTightString(
    mut outfile: *mut FILE,
    mut sequence: *mut TightString,
    mut index: IDnum,
) {
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut str: [::core::ffi::c_char; 100] = [0; 100];
    if sequence.is_null() {
        return;
    }
    velvetFprintf(
        outfile,
        b">SEQUENCE_%ld_length_%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        index as ::core::ffi::c_long,
        getLength(sequence) as ::core::ffi::c_longlong,
    );
    start = 0 as Coordinate;
    while start <= getLength(sequence) as Coordinate {
        finish = start + 60 as Coordinate;
        readTightStringFragment(
            sequence,
            start,
            finish,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        velvetFprintf(
            outfile,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut str as *mut ::core::ffi::c_char,
        );
        start = finish;
    }
    fflush(outfile);
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphStats::tString_st;
