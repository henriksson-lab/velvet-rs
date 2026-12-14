// Rust translation of Velvet src/run.c. See LICENSE.txt and CREDITS.txt.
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
    pub type __dirstream;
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
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn system(__command: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn opendir(__name: *const ::core::ffi::c_char) -> *mut DIR;
    fn closedir(__dirp: *mut DIR) -> ::core::ffi::c_int;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn mallocOrExit3(
        count: size_t,
        size: size_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn setProgramName(name: *const ::core::ffi::c_char);
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn resetWordFilter(wordLength: ::core::ffi::c_int);
    fn importReadSet(filename: *mut ::core::ffi::c_char) -> *mut ReadSet;
    fn parseDataAndReadFiles(
        filename: *mut ::core::ffi::c_char,
        argc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
        double_strand: *mut boolean,
        noHash: *mut boolean,
    );
    fn logInstructions(
        argc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
        directory: *mut ::core::ffi::c_char,
    );
    fn destroyReadSet(reads: *mut ReadSet);
    fn isCreateBinary() -> boolean;
    fn setCreateBinary(val: boolean);
    fn newSplayTable(WORDLENGTH: ::core::ffi::c_int, double_strand: boolean) -> *mut SplayTable;
    fn destroySplayTable(table: *mut SplayTable);
    fn inputSequenceArrayIntoSplayTableAndArchive(
        reads: *mut ReadSet,
        table: *mut SplayTable,
        filename: *mut ::core::ffi::c_char,
        seqFilename: *mut ::core::ffi::c_char,
    );
    fn importCnyReadSet(filename: *mut ::core::ffi::c_char) -> *mut ReadSet;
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

pub type __uint8_t = u8;

pub type __uint16_t = u16;

pub type __int32_t = i32;

pub type __uint32_t = u32;

pub type __uint64_t = u64;

pub type __mode_t = ::core::ffi::c_uint;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

pub type int8_t = __int8_t;

pub type int32_t = __int32_t;

pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;

pub type DIR = __dirstream;

pub type uint8_t = __uint8_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub type Codon = ::core::ffi::c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub type FILE = _IO_FILE;

pub type _IO_lock_t = ();

pub type SplayTable = splayTable_st;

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

pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const VERSION_NUMBER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const RELEASE_NUMBER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const UPDATE_NUMBER: ::core::ffi::c_int = 10 as ::core::ffi::c_int;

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

unsafe extern "C" fn printUsage() {
    puts(b"Usage:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"./velveth directory hash_length {[-file_format][-read_type][-separate|-interleaved] filename1 [filename2 ...]} {...} [options]\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\tdirectory\t: directory name for output files\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"\thash_length\t: EITHER an odd integer (if even, it will be decremented) <= %i (if above, will be reduced)\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        MAXKMERLENGTH,
    );
    printf(
        b"\t\t\t: OR: m,M,s where m and M are odd integers (if not, they will be decremented) with m < M <= %i (if above, will be reduced)\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        MAXKMERLENGTH,
    );
    puts(
        b"\t\t\t\tand s is a step (even number). Velvet will then hash from k=m to k=M with a step of s\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\tfilename\t: path to sequence file or - for standard input\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"File format options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t-fasta\t-fastq\t-raw\t-fasta.gz\t-fastq.gz\t-raw.gz\t-sam\t-bam\t-fmtAuto\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t(Note: -fmtAuto will detect fasta or fastq, and will try the following programs for decompression : gunzip, pbunzip2, bunzip2\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"File layout options for paired reads (only for fasta and fastq formats):\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-interleaved\t: File contains paired reads interleaved in the one file (default)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-separate\t: Read 2 separate files for paired reads\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Read type options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-short\t-shortPaired\0" as *const u8 as *const ::core::ffi::c_char);
    let mut cat: Category = 0;
    cat = 2 as Category;
    while cat as ::core::ffi::c_int <= CATEGORIES {
        printf(
            b"\t-short%i\t-shortPaired%i\n\0" as *const u8 as *const ::core::ffi::c_char,
            cat as ::core::ffi::c_int,
            cat as ::core::ffi::c_int,
        );
        cat += 1;
    }
    puts(b"\t-long\t-longPaired\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-reference\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t-strand_specific\t: for strand specific transcriptome sequencing data (default: off)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-reuse_Sequences\t: reuse Sequences file (or link) already in directory (no need to provide original filenames in this case (default: off)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-reuse_binary\t: reuse binary sequences file (or link) already in directory (no need to provide original filenames in this case (default: off)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-noHash\t\t\t: simply prepare Sequences file, do not hash reads or prepare Roadmaps file (default: off)\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(
        b"\t-create_binary  \t: create binary CnyUnifiedSeq file (default: off)\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Synopsis:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"- Short single end reads:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\tvelveth Assem 29 -short -fastq s_1_sequence.txt\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"- Paired-end short reads (remember to interleave paired reads):\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(
        b"\tvelveth Assem 31 -shortPaired -fasta interleaved.fna\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"- Paired-end short reads (using separate files for the paired reads)\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(
        b"\tvelveth Assem 31 -shortPaired -fasta -separate left.fa right.fa\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"- Two channels and some long reads:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\tvelveth Assem 43 -short -fastq unmapped.fna -longPaired -fasta SangerReads.fasta\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"- Three channels:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\tvelveth Assem 35 -shortPaired -fasta pe_lib1.fasta -shortPaired2 pe_lib2.fasta -short3 se_lib1.fa\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Output:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\tdirectory/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\tdirectory/Sequences\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t\t[Both files are picked up by graph, so please leave them there]\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}

#[cfg(not(feature = "openmp"))]
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut allSequences: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut splayTable: *mut SplayTable = ::core::ptr::null_mut::<SplayTable>();
    let mut hashLength: ::core::ffi::c_int = 0;
    let mut hashLengthStep: ::core::ffi::c_int = 0;
    let mut hashLengthMax: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut seqFilename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut baseSeqName: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut double_strand: boolean = true_0 as boolean;
    let mut noHash: boolean = false_0 as boolean;
    let mut multiple_kmers: boolean = false_0 as boolean;
    let mut buffer: [::core::ffi::c_char; 100] = [0; 100];
    let mut dir: *mut DIR = ::core::ptr::null_mut::<DIR>();
    setProgramName(b"velveth\0" as *const u8 as *const ::core::ffi::c_char);
    if argc < 4 as ::core::ffi::c_int {
        printf(b"velveth - simple hashing program\n\0" as *const u8 as *const ::core::ffi::c_char);
        printf(
            b"Version %i.%i.%2.2i\n\0" as *const u8 as *const ::core::ffi::c_char,
            VERSION_NUMBER,
            RELEASE_NUMBER,
            UPDATE_NUMBER,
        );
        printf(
            b"\nCopyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        printf(
            b"This is free software; see the source for copying conditions.  There is NO\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"Compilation settings:\n\0" as *const u8 as *const ::core::ffi::c_char);
        printf(
            b"CATEGORIES = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            CATEGORIES,
        );
        printf(
            b"MAXKMERLENGTH = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            MAXKMERLENGTH,
        );
        #[cfg(feature = "openmp")]
        puts(c"OPENMP".as_ptr());
        #[cfg(feature = "long-sequences")]
        puts(c"LONGSEQUENCES".as_ptr());
        #[cfg(feature = "big-assembly")]
        puts(c"BIGASSEMBLY".as_ptr());
        #[cfg(feature = "color")]
        puts(c"COLOR".as_ptr());
        #[cfg(feature = "debug-assembly")]
        puts(c"DEBUG".as_ptr());
        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        printUsage();
        return 0 as ::core::ffi::c_int;
    }
    strcpy(
        &raw mut buffer as *mut ::core::ffi::c_char,
        *argv.offset(2 as ::core::ffi::c_int as isize),
    );
    token = strtok(
        &raw mut buffer as *mut ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    hashLength = atoi(token);
    token = strtok(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if token.is_null() {
        multiple_kmers = false_0 as boolean;
        hashLengthMax = hashLength + 1 as ::core::ffi::c_int;
    } else {
        multiple_kmers = true_0 as boolean;
        hashLengthMax = atoi(token);
    }
    token = strtok(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if token.is_null() {
        hashLengthStep = 2 as ::core::ffi::c_int;
    } else {
        hashLengthStep = atoi(token);
    }
    if hashLength > MAXKMERLENGTH {
        velvetLog(
            b"Velvet can't handle k-mers as long as %i! We'll stick to %i if you don't mind.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            hashLength,
            MAXKMERLENGTH,
        );
        hashLength = MAXKMERLENGTH;
    }
    if hashLength <= 0 as ::core::ffi::c_int {
        velvetLog(
            b"Invalid hash length: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            *argv.offset(2 as ::core::ffi::c_int as isize),
        );
        printUsage();
        return 0 as ::core::ffi::c_int;
    }
    if hashLength % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        velvetLog(
            b"Velvet can't work with even length k-mers, such as %i. We'll use %i instead, if you don't mind.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            hashLength,
            hashLength - 1 as ::core::ffi::c_int,
        );
        hashLength -= 1;
    }
    if multiple_kmers != 0 {
        if hashLengthMax > MAXKMERLENGTH + 1 as ::core::ffi::c_int {
            velvetLog(
                b"Velvet can't handle k-mers as long as %i! We'll stick to %i if you don't mind.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                hashLengthMax,
                MAXKMERLENGTH + 1 as ::core::ffi::c_int,
            );
            hashLengthMax = MAXKMERLENGTH + 1 as ::core::ffi::c_int;
        }
        if hashLengthMax <= hashLength {
            velvetLog(
                b"hashLengthMin < hashLengthMax is required %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                *argv.offset(2 as ::core::ffi::c_int as isize),
            );
            printUsage();
            return 0 as ::core::ffi::c_int;
        }
        if hashLengthStep <= 0 as ::core::ffi::c_int {
            velvetLog(
                b"Non-positive hash length! Setting it to 2\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            hashLengthStep = 2 as ::core::ffi::c_int;
        }
        if hashLengthStep % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            velvetLog(
                b"Velvet can't work with an odd length k-mer step, such as %i. We'll use %i instead, if you don't mind.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                hashLengthStep,
                hashLengthStep + 1 as ::core::ffi::c_int,
            );
            hashLengthStep += 1;
        }
    }
    let mut argIndex: ::core::ffi::c_int = 0;
    argIndex = 3 as ::core::ffi::c_int;
    while argIndex < argc {
        if strcmp(
            *argv.offset(argIndex as isize),
            b"-create_binary\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
            || strcmp(
                *argv.offset(argIndex as isize),
                b"-reuse_binary\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            setCreateBinary(true_0 as boolean);
        }
        argIndex += 1;
    }
    h = hashLength;
    while h < hashLengthMax {
        resetWordFilter(h);
        buf = mallocOrExit3(
            (2 as size_t)
                .wrapping_mul(strlen(*argv.offset(1 as ::core::ffi::c_int as isize)))
                .wrapping_add(500 as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        if multiple_kmers != 0 {
            sprintf(
                buf,
                b"%s_%d\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
                h,
            );
            directory = mallocOrExit3(
                strlen(buf).wrapping_add(100 as size_t),
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                b"char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_char;
            strcpy(directory, buf);
        } else {
            directory = *argv.offset(1 as ::core::ffi::c_int as isize);
        }
        filename = mallocOrExit3(
            strlen(directory).wrapping_add(100 as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        seqFilename = mallocOrExit3(
            strlen(directory).wrapping_add(100 as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        baseSeqName = mallocOrExit3(
            100 as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        dir = opendir(directory);
        if dir.is_null() {
            mkdir(directory, 0o777 as __mode_t);
        } else {
            sprintf(
                buf,
                b"%s/PreGraph\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph2\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph3\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph4\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
        }
        logInstructions(argc, argv, directory);
        strcpy(seqFilename, directory);
        if isCreateBinary() != 0 {
            strcpy(
                baseSeqName,
                b"/CnyUnifiedSeq\0" as *const u8 as *const ::core::ffi::c_char,
            );
            sprintf(
                buf,
                b"%s/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
        } else {
            strcpy(
                baseSeqName,
                b"/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
            );
            sprintf(
                buf,
                b"%s/CnyUnifiedSeq\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/CnyUnifiedSeq.names\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
        }
        strcat(seqFilename, baseSeqName);
        if h == hashLength {
            parseDataAndReadFiles(
                seqFilename,
                argc - 2 as ::core::ffi::c_int,
                argv.offset(2 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
                &raw mut double_strand,
                &raw mut noHash,
            );
        } else {
            sprintf(
                buf,
                b"rm -f %s\0" as *const u8 as *const ::core::ffi::c_char,
                seqFilename,
            );
            if system(buf) != 0 {
                velvetLog(b"Command failed!\n\0" as *const u8 as *const ::core::ffi::c_char);
                velvetLog(b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, buf);
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            if *(*argv.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
            {
                sprintf(
                    buf,
                    b"ln -s %s_%d%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    hashLength,
                    baseSeqName,
                    seqFilename,
                );
            } else {
                sprintf(
                    buf,
                    b"ln -s `pwd`/%s_%d%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    hashLength,
                    baseSeqName,
                    seqFilename,
                );
            }
            if system(buf) != 0 {
                velvetLog(b"Command failed!\n\0" as *const u8 as *const ::core::ffi::c_char);
                velvetLog(b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, buf);
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        }
        if !(noHash != 0) {
            splayTable = newSplayTable(h, double_strand);
            if isCreateBinary() != 0 {
                allSequences = importCnyReadSet(seqFilename);
            } else {
                allSequences = importReadSet(seqFilename);
            }
            velvetLog(
                b"%li sequences in total.\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*allSequences).readCount as ::core::ffi::c_long,
            );
            strcpy(filename, directory);
            strcat(
                filename,
                b"/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char,
            );
            inputSequenceArrayIntoSplayTableAndArchive(
                allSequences,
                splayTable,
                filename,
                seqFilename,
            );
            destroySplayTable(splayTable);
            if !dir.is_null() {
                closedir(dir);
            }
            if directory != *argv.offset(1 as ::core::ffi::c_int as isize) {
                free(directory as *mut ::core::ffi::c_void);
            }
            free(filename as *mut ::core::ffi::c_void);
            free(seqFilename as *mut ::core::ffi::c_void);
            free(baseSeqName as *mut ::core::ffi::c_void);
            free(buf as *mut ::core::ffi::c_void);
            if !allSequences.is_null() {
                destroyReadSet(allSequences);
            }
        }
        h += hashLengthStep;
    }
    return 0 as ::core::ffi::c_int;
}

#[cfg(feature = "openmp")]
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut allSequences: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut splayTable: *mut SplayTable = ::core::ptr::null_mut::<SplayTable>();
    let mut hashLength: ::core::ffi::c_int = 0;
    let mut hashLengthStep: ::core::ffi::c_int = 0;
    let mut hashLengthMax: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut seqFilename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut baseSeqName: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut double_strand: boolean = true_0 as boolean;
    let mut noHash: boolean = false_0 as boolean;
    let mut multiple_kmers: boolean = false_0 as boolean;
    let mut buffer: [::core::ffi::c_char; 100] = [0; 100];
    let mut dir: *mut DIR = ::core::ptr::null_mut::<DIR>();
    setProgramName(b"velveth\0" as *const u8 as *const ::core::ffi::c_char);
    if argc < 4 as ::core::ffi::c_int {
        printf(b"velveth - simple hashing program\n\0" as *const u8 as *const ::core::ffi::c_char);
        printf(
            b"Version %i.%i.%2.2i\n\0" as *const u8 as *const ::core::ffi::c_char,
            VERSION_NUMBER,
            RELEASE_NUMBER,
            UPDATE_NUMBER,
        );
        printf(
            b"\nCopyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        printf(
            b"This is free software; see the source for copying conditions.  There is NO\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"Compilation settings:\n\0" as *const u8 as *const ::core::ffi::c_char);
        printf(
            b"CATEGORIES = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            CATEGORIES,
        );
        printf(
            b"MAXKMERLENGTH = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
            MAXKMERLENGTH,
        );
        #[cfg(feature = "openmp")]
        puts(c"OPENMP".as_ptr());
        #[cfg(feature = "long-sequences")]
        puts(c"LONGSEQUENCES".as_ptr());
        #[cfg(feature = "big-assembly")]
        puts(c"BIGASSEMBLY".as_ptr());
        #[cfg(feature = "color")]
        puts(c"COLOR".as_ptr());
        #[cfg(feature = "debug-assembly")]
        puts(c"DEBUG".as_ptr());
        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        printUsage();
        return 0 as ::core::ffi::c_int;
    }
    strcpy(
        &raw mut buffer as *mut ::core::ffi::c_char,
        *argv.offset(2 as ::core::ffi::c_int as isize),
    );
    token = strtok(
        &raw mut buffer as *mut ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    hashLength = atoi(token);
    token = strtok(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if token.is_null() {
        multiple_kmers = false_0 as boolean;
        hashLengthMax = hashLength + 1 as ::core::ffi::c_int;
    } else {
        multiple_kmers = true_0 as boolean;
        hashLengthMax = atoi(token);
    }
    token = strtok(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if token.is_null() {
        hashLengthStep = 2 as ::core::ffi::c_int;
    } else {
        hashLengthStep = atoi(token);
    }
    if hashLength > MAXKMERLENGTH {
        velvetLog(
            b"Velvet can't handle k-mers as long as %i! We'll stick to %i if you don't mind.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            hashLength,
            MAXKMERLENGTH,
        );
        hashLength = MAXKMERLENGTH;
    }
    if hashLength <= 0 as ::core::ffi::c_int {
        velvetLog(
            b"Invalid hash length: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            *argv.offset(2 as ::core::ffi::c_int as isize),
        );
        printUsage();
        return 0 as ::core::ffi::c_int;
    }
    if hashLength % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        velvetLog(
            b"Velvet can't work with even length k-mers, such as %i. We'll use %i instead, if you don't mind.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            hashLength,
            hashLength - 1 as ::core::ffi::c_int,
        );
        hashLength -= 1;
    }
    if multiple_kmers != 0 {
        if hashLengthMax > MAXKMERLENGTH + 1 as ::core::ffi::c_int {
            velvetLog(
                b"Velvet can't handle k-mers as long as %i! We'll stick to %i if you don't mind.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                hashLengthMax,
                MAXKMERLENGTH + 1 as ::core::ffi::c_int,
            );
            hashLengthMax = MAXKMERLENGTH + 1 as ::core::ffi::c_int;
        }
        if hashLengthMax <= hashLength {
            velvetLog(
                b"hashLengthMin < hashLengthMax is required %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                *argv.offset(2 as ::core::ffi::c_int as isize),
            );
            printUsage();
            return 0 as ::core::ffi::c_int;
        }
        if hashLengthStep <= 0 as ::core::ffi::c_int {
            velvetLog(
                b"Non-positive hash length! Setting it to 2\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            hashLengthStep = 2 as ::core::ffi::c_int;
        }
        if hashLengthStep % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            velvetLog(
                b"Velvet can't work with an odd length k-mer step, such as %i. We'll use %i instead, if you don't mind.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                hashLengthStep,
                hashLengthStep + 1 as ::core::ffi::c_int,
            );
            hashLengthStep += 1;
        }
    }
    let mut argIndex: ::core::ffi::c_int = 0;
    argIndex = 3 as ::core::ffi::c_int;
    while argIndex < argc {
        if strcmp(
            *argv.offset(argIndex as isize),
            b"-create_binary\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
            || strcmp(
                *argv.offset(argIndex as isize),
                b"-reuse_binary\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            setCreateBinary(true_0 as boolean);
        }
        argIndex += 1;
    }
    h = hashLength;
    while h < hashLengthMax {
        resetWordFilter(h);
        buf = mallocOrExit3(
            (2 as size_t)
                .wrapping_mul(strlen(*argv.offset(1 as ::core::ffi::c_int as isize)))
                .wrapping_add(500 as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        if multiple_kmers != 0 {
            sprintf(
                buf,
                b"%s_%d\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
                h,
            );
            directory = mallocOrExit3(
                strlen(buf).wrapping_add(100 as size_t),
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                b"char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_char;
            strcpy(directory, buf);
        } else {
            directory = *argv.offset(1 as ::core::ffi::c_int as isize);
        }
        filename = mallocOrExit3(
            strlen(directory).wrapping_add(100 as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        seqFilename = mallocOrExit3(
            strlen(directory).wrapping_add(100 as size_t),
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        baseSeqName = mallocOrExit3(
            100 as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        dir = opendir(directory);
        if dir.is_null() {
            mkdir(directory, 0o777 as __mode_t);
        } else {
            sprintf(
                buf,
                b"%s/PreGraph\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph2\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph3\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/Graph4\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
        }
        logInstructions(argc, argv, directory);
        strcpy(seqFilename, directory);
        if isCreateBinary() != 0 {
            strcpy(
                baseSeqName,
                b"/CnyUnifiedSeq\0" as *const u8 as *const ::core::ffi::c_char,
            );
            sprintf(
                buf,
                b"%s/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
        } else {
            strcpy(
                baseSeqName,
                b"/Sequences\0" as *const u8 as *const ::core::ffi::c_char,
            );
            sprintf(
                buf,
                b"%s/CnyUnifiedSeq\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
            sprintf(
                buf,
                b"%s/CnyUnifiedSeq.names\0" as *const u8 as *const ::core::ffi::c_char,
                directory,
            );
            remove(buf);
        }
        strcat(seqFilename, baseSeqName);
        if h == hashLength {
            parseDataAndReadFiles(
                seqFilename,
                argc - 2 as ::core::ffi::c_int,
                argv.offset(2 as ::core::ffi::c_int as isize) as *mut *mut ::core::ffi::c_char,
                &raw mut double_strand,
                &raw mut noHash,
            );
        } else {
            sprintf(
                buf,
                b"rm -f %s\0" as *const u8 as *const ::core::ffi::c_char,
                seqFilename,
            );
            if system(buf) != 0 {
                velvetLog(b"Command failed!\n\0" as *const u8 as *const ::core::ffi::c_char);
                velvetLog(b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, buf);
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
            if *(*argv.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
            {
                sprintf(
                    buf,
                    b"ln -s %s_%d%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    hashLength,
                    baseSeqName,
                    seqFilename,
                );
            } else {
                sprintf(
                    buf,
                    b"ln -s `pwd`/%s_%d%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    hashLength,
                    baseSeqName,
                    seqFilename,
                );
            }
            if system(buf) != 0 {
                velvetLog(b"Command failed!\n\0" as *const u8 as *const ::core::ffi::c_char);
                velvetLog(b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, buf);
                crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
            }
        }
        if !(noHash != 0) {
            splayTable = newSplayTable(h, double_strand);
            if isCreateBinary() != 0 {
                allSequences = importCnyReadSet(seqFilename);
            } else {
                allSequences = importReadSet(seqFilename);
            }
            velvetLog(
                b"%li sequences in total.\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*allSequences).readCount as ::core::ffi::c_long,
            );
            strcpy(filename, directory);
            strcat(
                filename,
                b"/Roadmaps\0" as *const u8 as *const ::core::ffi::c_char,
            );
            inputSequenceArrayIntoSplayTableAndArchive(
                allSequences,
                splayTable,
                filename,
                seqFilename,
            );
            destroySplayTable(splayTable);
            if !dir.is_null() {
                closedir(dir);
            }
            if directory != *argv.offset(1 as ::core::ffi::c_int as isize) {
                free(directory as *mut ::core::ffi::c_void);
            }
            free(filename as *mut ::core::ffi::c_void);
            free(seqFilename as *mut ::core::ffi::c_void);
            free(baseSeqName as *mut ::core::ffi::c_void);
            free(buf as *mut ::core::ffi::c_void);
            if !allSequences.is_null() {
                destroyReadSet(allSequences);
            }
        }
        h += hashLengthStep;
    }
    return 0 as ::core::ffi::c_int;
}

pub use crate::src::kmer_h::MAXKMERLENGTH;

pub use crate::src::globals::CATEGORIES;

pub fn main() {
    crate::argv::run(main_0);
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::splayTable::splayTable_st;
