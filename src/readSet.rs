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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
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
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgetc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn time(__timer: *mut time_t) -> time_t;
    fn ctime(__timer: *const time_t) -> *mut ::core::ffi::c_char;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn getLength(tString: *mut TightString) -> IDnum;
    fn getTightStringInArray(tString: *mut TightString, position: IDnum) -> *mut TightString;
    fn newTightStringArrayFromStringArray(
        sequences: *mut *mut ::core::ffi::c_char,
        sequenceCount: IDnum,
        tSeqMem: *mut *mut ::core::ffi::c_char,
    ) -> *mut TightString;
    fn openCnySeqForWrite(unifiedSeqFileName: *const ::core::ffi::c_char) -> *mut SequencesWriter;
    fn cnySeqInsertSequenceName(
        name: *const ::core::ffi::c_char,
        readID: IDnum,
        seqWriteInfo: *mut SequencesWriter,
        cat: Category,
    );
    fn cnySeqInsertNucleotideString(
        pReadBuf: *const ::core::ffi::c_char,
        seqWriteInfo: *mut SequencesWriter,
    );
    fn inputCnySeqFileStart(category: Category, seqWriteInfo: *mut SequencesWriter);
    fn cnySeqInsertStart(seqWriteInfo: *mut SequencesWriter);
    fn cnySeqInsertEnd(seqWriteInfo: *mut SequencesWriter);
    fn closeCnySeqForWrite(seqWriteInfo: *mut SequencesWriter);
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
    fn exitErrorf(
        exitStatus: ::core::ffi::c_int,
        showErrno: boolean,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn velvetFprintf(file: *mut FILE, format: *const ::core::ffi::c_char, ...);
    fn newRecycleBin(node_size: size_t, nodes_per_chunk: ::core::ffi::c_int) -> *mut RecycleBin;
    fn allocatePointer(recycle_bin: *mut RecycleBin) -> *mut ::core::ffi::c_void;
    fn openFileAuto(filename: *mut ::core::ffi::c_char) -> *mut AutoFile;
    fn closeFileAuto(autoFile: *mut AutoFile);
    fn gzdopen(fd: ::core::ffi::c_int, mode: *const ::core::ffi::c_char) -> gzFile;
    fn gzread(file: gzFile, buf: voidp, len: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    fn gzgets(
        file: gzFile,
        buf: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn gzgetc(file: gzFile) -> ::core::ffi::c_int;
    fn gzungetc(c: ::core::ffi::c_int, file: gzFile) -> ::core::ffi::c_int;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
    fn gzopen(_: *const ::core::ffi::c_char, _: *const ::core::ffi::c_char) -> gzFile;
    fn gzseek(_: gzFile, _: off_t, _: ::core::ffi::c_int) -> off_t;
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

pub type __int16_t = i16;

pub type __uint16_t = u16;

pub type __int32_t = i32;

pub type __uint32_t = u32;

pub type __int64_t = i64;

pub type __uint64_t = u64;

pub type __off_t = ::core::ffi::c_long;

pub type __off64_t = ::core::ffi::c_long;

pub type __time_t = ::core::ffi::c_long;

pub type off_t = __off_t;

pub type time_t = __time_t;

pub type int8_t = __int8_t;

pub type int16_t = __int16_t;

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

pub type C2RustUnnamed = ::core::ffi::c_uint;

pub const _ISalnum: C2RustUnnamed = 8;

pub const _ISpunct: C2RustUnnamed = 4;

pub const _IScntrl: C2RustUnnamed = 2;

pub const _ISblank: C2RustUnnamed = 1;

pub const _ISgraph: C2RustUnnamed = 32768;

pub const _ISprint: C2RustUnnamed = 16384;

pub const _ISspace: C2RustUnnamed = 8192;

pub const _ISxdigit: C2RustUnnamed = 4096;

pub const _ISdigit: C2RustUnnamed = 2048;

pub const _ISalpha: C2RustUnnamed = 1024;

pub const _ISlower: C2RustUnnamed = 512;

pub const _ISupper: C2RustUnnamed = 256;

pub type uint8_t = __uint8_t;

pub type uint32_t = __uint32_t;

pub type uint64_t = __uint64_t;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub type Codon = ::core::ffi::c_uchar;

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
    pub name: *mut ::core::ffi::c_char,
    pub start: Coordinate,
    pub finish: Coordinate,
    pub referenceID: IDnum,
    pub counter: IDnum,
    pub positive_strand: boolean,
}

pub type gzFile = *mut gzFile_s;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off_t,
}

pub type voidp = *mut ::core::ffi::c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct FileGZOrAuto {
    pub gzFile: gzFile,
    pub autoFile: *mut AutoFile,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct AutoFile {
    pub pid: ::core::ffi::c_int,
    pub file: *mut FILE,
    pub decompressor: *const ::core::ffi::c_char,
    pub first_char: ::core::ffi::c_int,
}

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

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

pub const EOF: ::core::ffi::c_int = -1;

pub const SEEK_CUR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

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

#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}

#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}

pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const VERSION_NUMBER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const RELEASE_NUMBER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const UPDATE_NUMBER: ::core::ffi::c_int = 10 as ::core::ffi::c_int;

pub const LONG: ::core::ffi::c_int = 2 as ::core::ffi::c_int * CATEGORIES;

pub const LONG_PAIRED: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 1 as ::core::ffi::c_int;

pub const REFERENCE: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int;

unsafe extern "C" fn allocateMask(mut seqWriteInfo: *mut SequencesWriter) -> *mut Mask {
    if (*seqWriteInfo).m_maskMemory.is_null() {
        (*seqWriteInfo).m_maskMemory = newRecycleBin(
            ::core::mem::size_of::<Mask>() as size_t,
            10000 as ::core::ffi::c_int,
        );
    }
    return allocatePointer((*seqWriteInfo).m_maskMemory) as *mut Mask;
}

unsafe extern "C" fn newMask(
    mut seqWriteInfo: *mut SequencesWriter,
    mut position: Coordinate,
) -> *mut Mask {
    let mut mask: *mut Mask = allocateMask(seqWriteInfo);
    (*mask).start = position;
    (*mask).finish = position;
    (*mask).next = ::core::ptr::null_mut::<Mask>();
    return mask;
}

#[no_mangle]
pub static mut createBinary: boolean = false_0 as boolean;

#[no_mangle]
pub unsafe extern "C" fn isCreateBinary() -> boolean {
    return createBinary;
}

#[no_mangle]
pub unsafe extern "C" fn setCreateBinary(mut val: boolean) {
    createBinary = val;
}

#[no_mangle]
pub unsafe extern "C" fn newReadSet() -> *mut ReadSet {
    let mut rs: *mut ReadSet = callocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<ReadSet>() as size_t,
        b"ReadSet\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ReadSet;
    return rs;
}

static mut reference_coordinate_double_strand: Coordinate = true_0 as Coordinate;

unsafe extern "C" fn compareRefCoords(
    mut ptrA: *const ::core::ffi::c_void,
    mut ptrB: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut ReferenceCoordinate = ptrA as *mut ReferenceCoordinate;
    let mut B: *mut ReferenceCoordinate = ptrB as *mut ReferenceCoordinate;
    let mut comp: ::core::ffi::c_int = strcmp((*A).name, (*B).name);
    if comp != 0 as ::core::ffi::c_int {
        return comp;
    } else if reference_coordinate_double_strand == 0
        && (*A).positive_strand as ::core::ffi::c_int != (*B).positive_strand as ::core::ffi::c_int
    {
        return ((*A).positive_strand as ::core::ffi::c_int
            > (*B).positive_strand as ::core::ffi::c_int) as ::core::ffi::c_int;
    } else if (*A).finish > -(1 as ::core::ffi::c_int) as Coordinate && (*A).finish < (*B).start {
        return -(1 as ::core::ffi::c_int);
    } else if (*B).finish > -(1 as ::core::ffi::c_int) as Coordinate && (*A).start > (*B).finish {
        return 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int;
    };
}

unsafe extern "C" fn newReferenceCoordinateTable() -> *mut ReferenceCoordinateTable {
    let mut table: *mut ReferenceCoordinateTable = callocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<ReferenceCoordinateTable>() as size_t,
        b"ReferenceCoordinateTable\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ReferenceCoordinateTable;
    (*table).array = ::core::ptr::null_mut::<ReferenceCoordinate>();
    (*table).arrayLength = 0 as ::core::ffi::c_int as IDnum;
    return table;
}

unsafe extern "C" fn printReferenceCoordinateTableStats(mut table: *mut ReferenceCoordinateTable) {
    let mut index: IDnum = 0;
    let mut counter: IDnum = 0 as IDnum;
    velvetLog(b"Reference mapping counters\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetLog(b"Name\tRead mappings\n\0" as *const u8 as *const ::core::ffi::c_char);
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*table).arrayLength {
        velvetLog(
            b"%s\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*table).array.offset(index as isize)).name,
            (*(*table).array.offset(index as isize)).counter as ::core::ffi::c_long,
        );
        counter =
            (counter as IDnum + (*(*table).array.offset(index as isize)).counter as IDnum) as IDnum;
        index += 1;
    }
    if counter == 0 as IDnum {
        velvetLog(
            b"WARNING: None of your read mappings recognized the reference sequence!\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"Double check that the names are identical between reference fasta headers and SAM/BAM sequences.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn destroyReferenceCoordinateTable(mut table: *mut ReferenceCoordinateTable) {
    let mut index: IDnum = 0;
    if !(*table).array.is_null() {
        printReferenceCoordinateTableStats(table);
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < (*table).arrayLength {
            free((*(*table).array.offset(index as isize)).name as *mut ::core::ffi::c_void);
            index += 1;
        }
        free((*table).array as *mut ::core::ffi::c_void);
    }
    free(table as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn resizeReferenceCoordinateTable(
    mut table: *mut ReferenceCoordinateTable,
    mut extraLength: IDnum,
) {
    if (*table).array.is_null() {
        (*table).array = callocOrExit3(
            extraLength as size_t,
            ::core::mem::size_of::<ReferenceCoordinate>() as size_t,
            b"ReferenceCoordinate\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ReferenceCoordinate;
    } else {
        (*table).array = reallocOrExit4(
            (*table).array as *mut ::core::ffi::c_void,
            ((*table).arrayLength + extraLength) as size_t,
            ::core::mem::size_of::<ReferenceCoordinate>() as size_t,
            b"ReferenceCoordinate\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ReferenceCoordinate;
    };
}

unsafe extern "C" fn findReferenceCoordinate(
    mut table: *mut ReferenceCoordinateTable,
    mut name: *mut ::core::ffi::c_char,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut positive_strand: boolean,
) -> *mut ReferenceCoordinate {
    let mut array: *mut ReferenceCoordinate = (*table).array;
    let mut refCoord: ReferenceCoordinate = ReferenceCoordinate {
        name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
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
    refCoord.referenceID = 0 as ::core::ffi::c_int as IDnum;
    refCoord.positive_strand = positive_strand;
    loop {
        middleIndex = (rightIndex + leftIndex) / 2 as Coordinate;
        if leftIndex > rightIndex {
            return ::core::ptr::null_mut::<ReferenceCoordinate>();
        } else if compareRefCoords(
            array.offset(middleIndex as isize) as *mut ReferenceCoordinate
                as *const ::core::ffi::c_void,
            &raw mut refCoord as *const ::core::ffi::c_void,
        ) == 0 as ::core::ffi::c_int
        {
            return array.offset(middleIndex as isize) as *mut ReferenceCoordinate;
        } else if leftIndex == middleIndex {
            return ::core::ptr::null_mut::<ReferenceCoordinate>();
        } else if compareRefCoords(
            array.offset(middleIndex as isize) as *mut ReferenceCoordinate
                as *const ::core::ffi::c_void,
            &raw mut refCoord as *const ::core::ffi::c_void,
        ) > 0 as ::core::ffi::c_int
        {
            rightIndex = middleIndex;
        } else {
            leftIndex = middleIndex;
        }
    }
}

unsafe extern "C" fn addReferenceCoordinate(
    mut table: *mut ReferenceCoordinateTable,
    mut name: *mut ::core::ffi::c_char,
    mut start: Coordinate,
    mut finish: Coordinate,
    mut positive_strand: boolean,
) {
    let mut refCoord: *mut ReferenceCoordinate = ::core::ptr::null_mut::<ReferenceCoordinate>();
    refCoord = findReferenceCoordinate(table, name, start, finish, positive_strand);
    if !refCoord.is_null() {
        velvetLog(
            b"Overlapping reference coordinates:\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        velvetLog(
            b"%s:%lli-%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
            name,
            start as ::core::ffi::c_longlong,
            finish as ::core::ffi::c_longlong,
        );
        velvetLog(
            b"%s:%lli-%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*refCoord).name,
            (*refCoord).start as ::core::ffi::c_longlong,
            (*refCoord).finish as ::core::ffi::c_longlong,
        );
        velvetLog(b"Exiting...\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    let fresh16 = (*table).arrayLength;
    (*table).arrayLength = (*table).arrayLength + 1;
    refCoord = (*table).array.offset(fresh16 as isize) as *mut ReferenceCoordinate;
    (*refCoord).name = name;
    (*refCoord).start = start;
    (*refCoord).finish = finish;
    (*refCoord).referenceID = (*table).arrayLength;
    (*refCoord).positive_strand = positive_strand;
    (*refCoord).counter = 0 as ::core::ffi::c_int as IDnum;
}

unsafe extern "C" fn sortReferenceCoordinateTable(mut table: *mut ReferenceCoordinateTable) {
    qsort(
        (*table).array as *mut ::core::ffi::c_void,
        (*table).arrayLength as size_t,
        ::core::mem::size_of::<ReferenceCoordinate>() as size_t,
        Some(
            compareRefCoords
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
}

unsafe extern "C" fn velvetifySequence(
    mut str: *mut ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut length: size_t = strlen(str);
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < length {
        c = *str.offset(i as isize);
        match c as ::core::ffi::c_int {
            10 | 13 | EOF => {
                *str.offset(i as isize) = '\0' as i32 as ::core::ffi::c_char;
            }
            65 | 97 => {
                *str.offset(i as isize) = 'A' as i32 as ::core::ffi::c_char;
            }
            67 | 99 => {
                *str.offset(i as isize) = 'C' as i32 as ::core::ffi::c_char;
            }
            71 | 103 => {
                *str.offset(i as isize) = 'G' as i32 as ::core::ffi::c_char;
            }
            84 | 116 => {
                *str.offset(i as isize) = 'T' as i32 as ::core::ffi::c_char;
            }
            _ => {
                *str.offset(i as isize) = 'N' as i32 as ::core::ffi::c_char;
            }
        }
        if !(*seqWriteInfo).m_referenceMask.is_null() {
            if *str.offset(i as isize) as ::core::ffi::c_int == 'N' as i32 {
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
                (*seqWriteInfo).m_position = ((*seqWriteInfo).m_position as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long)
                    as Coordinate;
            } else if *str.offset(i as isize) as ::core::ffi::c_int != '\0' as i32 {
                (*seqWriteInfo).m_openMask = false_0 as boolean;
                (*seqWriteInfo).m_position = ((*seqWriteInfo).m_position as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long)
                    as Coordinate;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn reverseComplementSequence(mut str: *mut ::core::ffi::c_char) {
    let mut length: size_t = strlen(str);
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < length.wrapping_sub(1 as size_t).wrapping_sub(i) {
        let mut c: ::core::ffi::c_char = *str.offset(i as isize);
        *str.offset(i as isize) =
            *str.offset(length.wrapping_sub(1 as size_t).wrapping_sub(i) as isize);
        *str.offset(length.wrapping_sub(1 as size_t).wrapping_sub(i) as isize) = c;
        i = i.wrapping_add(1);
    }
    #[cfg(not(feature = "color"))]
    {
        i = 0 as size_t;
        while i < length {
            match *str.offset(i as isize) as ::core::ffi::c_int {
                65 | 97 => {
                    *str.offset(i as isize) = 'T' as i32 as ::core::ffi::c_char;
                }
                67 | 99 => {
                    *str.offset(i as isize) = 'G' as i32 as ::core::ffi::c_char;
                }
                71 | 103 => {
                    *str.offset(i as isize) = 'C' as i32 as ::core::ffi::c_char;
                }
                _ => {
                    *str.offset(i as isize) = 'A' as i32 as ::core::ffi::c_char;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

unsafe extern "C" fn writeFastaSequence(
    mut outfile: *mut FILE,
    mut str: *const ::core::ffi::c_char,
) {
    let mut length: size_t = strlen(str);
    let mut start: size_t = 0;
    start = 0 as size_t;
    while start < length {
        velvetFprintf(
            outfile,
            b"%.60s\n\0" as *const u8 as *const ::core::ffi::c_char,
            str.offset(start as isize) as *const ::core::ffi::c_char,
        );
        start = (start as ::core::ffi::c_ulong).wrapping_add(60 as ::core::ffi::c_ulong) as size_t
            as size_t;
    }
}

#[no_mangle]
pub unsafe extern "C" fn convertSequences(mut rs: *mut ReadSet) {
    (*rs).tSequences = newTightStringArrayFromStringArray(
        (*rs).sequences,
        (*rs).readCount,
        &raw mut (*rs).tSeqMem,
    );
    (*rs).sequences = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
}

unsafe extern "C" fn int32(mut ptr: *const ::core::ffi::c_uchar) -> ::core::ffi::c_int {
    let mut x: ::core::ffi::c_int =
        *ptr.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    x = x << 8 as ::core::ffi::c_int
        | *ptr.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    x = x << 8 as ::core::ffi::c_int
        | *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    x = x << 8 as ::core::ffi::c_int
        | *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    return x;
}

#[no_mangle]
pub unsafe extern "C" fn goToEndOfLine(mut line: *mut ::core::ffi::c_char, mut file: *mut FILE) {
    let mut length: size_t = strlen(line);
    let mut c: ::core::ffi::c_char = *line.offset(length.wrapping_sub(1 as size_t) as isize);
    while c as ::core::ffi::c_int != '\n' as i32 {
        c = fgetc(file) as ::core::ffi::c_char;
    }
}

unsafe extern "C" fn writeSeqName(
    mut seq_name: *mut ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut name: [::core::ffi::c_char; 5001] = [0; 5001];
    if isCreateBinary() != 0 {
        cnySeqInsertStart(seqWriteInfo);
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b">%s\0" as *const u8 as *const ::core::ffi::c_char,
            seq_name,
        );
        let fresh14 = *sequenceIndex;
        *sequenceIndex = *sequenceIndex + 1;
        cnySeqInsertSequenceName(
            &raw mut name as *mut ::core::ffi::c_char,
            fresh14 as ::core::ffi::c_long as IDnum,
            seqWriteInfo,
            cat,
        );
    } else {
        let fresh15 = *sequenceIndex;
        *sequenceIndex = *sequenceIndex + 1;
        velvetFprintf(
            (*seqWriteInfo).m_pFile,
            b">%s\t%ld\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            seq_name,
            fresh15 as ::core::ffi::c_long,
            cat as ::core::ffi::c_int,
        );
    };
}

unsafe extern "C" fn writeSequence(
    mut seq: *mut ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut str: [::core::ffi::c_char; 100] = [0; 100];
    velvetifySequence(seq, seqWriteInfo);
    if isCreateBinary() != 0 {
        cnySeqInsertNucleotideString(seq, seqWriteInfo);
        cnySeqInsertEnd(seqWriteInfo);
    } else {
        let mut start: Coordinate = 0 as Coordinate;
        while start as size_t <= strlen(seq) {
            strncpy(
                &raw mut str as *mut ::core::ffi::c_char,
                seq.offset(start as isize),
                60 as size_t,
            );
            str[60 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            velvetFprintf(
                (*seqWriteInfo).m_pFile,
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut str as *mut ::core::ffi::c_char,
            );
            start = (start as ::core::ffi::c_long + 60 as ::core::ffi::c_long) as Coordinate;
        }
    };
}

unsafe extern "C" fn initFastX(mut seqWriteInfo: *mut SequencesWriter, mut cat: Category) {
    (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
    if isCreateBinary() as ::core::ffi::c_int != 0 && cat as ::core::ffi::c_int == REFERENCE {
        (*seqWriteInfo).m_referenceMask = callocOrExit3(
            1 as size_t,
            ::core::mem::size_of::<*mut Mask>() as size_t,
            b"Mask*\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut *mut Mask;
    }
    if isCreateBinary() != 0 {
        inputCnySeqFileStart(cat, seqWriteInfo);
    }
}

unsafe extern "C" fn cleanupFastX(mut seqWriteInfo: *mut SequencesWriter, mut cat: Category) {
    if !(*seqWriteInfo).m_referenceMask.is_null() {
        free((*seqWriteInfo).m_referenceMask as *mut ::core::ffi::c_void);
        (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    }
}

unsafe extern "C" fn readRawFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut ::core::ffi::c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut counter: IDnum = 0 as IDnum;
    initFastX(seqWriteInfo, cat);
    if strcmp(filename, b"-\0" as *const u8 as *const ::core::ffi::c_char) != 0 {
        file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        file = stdin;
    }
    if !file.is_null() {
        velvetLog(
            b"Reading raw file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if strlen(&raw mut line as *mut ::core::ffi::c_char)
            >= (maxline - 1 as ::core::ffi::c_int) as size_t
        {
            velvetLog(
                b"Raw sequence files cannot contain reads longer than %i bp\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                maxline - 1 as ::core::ffi::c_int,
            );
            crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
        }
        writeSeqName(
            b"RAW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            seqWriteInfo,
            cat,
            sequenceIndex,
        );
        writeSequence(&raw mut line as *mut ::core::ffi::c_char, seqWriteInfo);
        counter += 1;
    }
    fclose(file);
    cleanupFastX(seqWriteInfo, cat);
    velvetLog(
        b"%li reads found.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn readRawGZFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut ::core::ffi::c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut file: gzFile = ::core::ptr::null_mut::<gzFile_s>();
    let maxline: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut counter: IDnum = 0 as IDnum;
    initFastX(seqWriteInfo, cat);
    if strcmp(filename, b"-\0" as *const u8 as *const ::core::ffi::c_char) != 0 {
        file = gzopen(filename, b"rb\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        file = gzdopen(
            fileno(stdin),
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if !file.is_null() {
        velvetLog(
            b"Reading zipped raw sequence file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    while !gzgets(file, &raw mut line as *mut ::core::ffi::c_char, maxline).is_null() {
        if strlen(&raw mut line as *mut ::core::ffi::c_char)
            >= (maxline - 1 as ::core::ffi::c_int) as size_t
        {
            velvetLog(
                b"Raw sequence files cannot contain reads longer than %i bp\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                maxline - 1 as ::core::ffi::c_int,
            );
            crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
        }
        writeSeqName(
            b"RAW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            seqWriteInfo,
            cat,
            sequenceIndex,
        );
        writeSequence(&raw mut line as *mut ::core::ffi::c_char, seqWriteInfo);
        counter += 1;
    }
    gzclose(file);
    cleanupFastX(seqWriteInfo, cat);
    velvetLog(
        b"%li reads found.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn fillReferenceCoordinateTable(
    mut filename: *mut ::core::ffi::c_char,
    mut refCoords: *mut ReferenceCoordinateTable,
    mut counter: IDnum,
) {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut start: ::core::ffi::c_longlong = 0;
    let mut finish: ::core::ffi::c_longlong = 0;
    let mut i: Coordinate = 0;
    let mut index: IDnum = 0 as IDnum;
    if strcmp(filename, b"-\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        exitErrorf(
            EXIT_FAILURE,
            false_0 as boolean,
            b"Cannot read reference sequence from stdin\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if counter == 0 as IDnum {
        return;
    }
    resizeReferenceCoordinateTable(refCoords, counter);
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null()
        && index < counter
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            name = callocOrExit3(
                strlen(&raw mut line as *mut ::core::ffi::c_char),
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                b"char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_char;
            if !strchr(&raw mut line as *mut ::core::ffi::c_char, ':' as i32).is_null() {
                sscanf(
                    strtok(
                        &raw mut line as *mut ::core::ffi::c_char,
                        b":-\r\n\t \0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    b">%s\0" as *const u8 as *const ::core::ffi::c_char,
                    name,
                );
                sscanf(
                    strtok(
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        b":-\r\n\t \0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut start,
                );
                sscanf(
                    strtok(
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        b":-\r\n\t \0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut finish,
                );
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
            } else {
                i = strlen(&raw mut line as *mut ::core::ffi::c_char).wrapping_sub(1 as size_t)
                    as Coordinate;
                while i >= 0 as Coordinate {
                    if line[i as usize] as ::core::ffi::c_int == '\n' as i32
                        || line[i as usize] as ::core::ffi::c_int == '\r' as i32
                        || line[i as usize] as ::core::ffi::c_int == ' ' as i32
                        || line[i as usize] as ::core::ffi::c_int == '\t' as i32
                    {
                        line[i as usize] = '\0' as i32 as ::core::ffi::c_char;
                    }
                    i -= 1;
                }
                strcpy(
                    name,
                    (&raw mut line as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                );
                addReferenceCoordinate(
                    refCoords,
                    name,
                    1 as Coordinate,
                    -(1 as ::core::ffi::c_int) as Coordinate,
                    true_0 as boolean,
                );
            }
            index += 1;
        }
    }
    sortReferenceCoordinateTable(refCoords);
}

pub const FASTQ: ::core::ffi::c_int = 1;

pub const FASTA: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

pub const FASTA_GZ: ::core::ffi::c_int = 5;

pub const FASTQ_GZ: ::core::ffi::c_int = 6;

pub const SAM: ::core::ffi::c_int = 8;

pub const BAM: ::core::ffi::c_int = 9;

pub const RAW: ::core::ffi::c_int = 10;

pub const RAW_GZ: ::core::ffi::c_int = 11;

pub const AUTO: ::core::ffi::c_int = 12 as ::core::ffi::c_int;

unsafe extern "C" fn openFastXFile(
    mut fileType: ::core::ffi::c_int,
    mut filename: *mut ::core::ffi::c_char,
) -> gzFile {
    let mut file: gzFile = ::core::ptr::null_mut::<gzFile_s>();
    let mut c: ::core::ffi::c_char = 0;
    if strcmp(filename, b"-\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        file = gzdopen(
            fileno(stdin),
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        file = gzopen(filename, b"rb\0" as *const u8 as *const ::core::ffi::c_char);
    }
    c = (if (*file).have != 0 {
        (*file).have = (*file).have.wrapping_sub(1);
        (*file).pos += 1;
        let fresh20 = (*file).next;
        (*file).next = (*file).next.offset(1);
        *fresh20 as ::core::ffi::c_int
    } else {
        gzgetc(file)
    }) as ::core::ffi::c_char;
    match fileType {
        FASTA | FASTA_GZ => {
            if c as ::core::ffi::c_int != EOF && c as ::core::ffi::c_int != '>' as i32 {
                exitErrorf(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    b"%s does not seem to be in FastA format\0" as *const u8
                        as *const ::core::ffi::c_char,
                    filename,
                );
            }
        }
        FASTQ | FASTQ_GZ => {
            if c as ::core::ffi::c_int != EOF && c as ::core::ffi::c_int != '@' as i32 {
                exitErrorf(
                    EXIT_FAILURE,
                    false_0 as boolean,
                    b"%s does not seem to be in FastQ format\0" as *const u8
                        as *const ::core::ffi::c_char,
                    filename,
                );
            }
        }
        _ => {}
    }
    gzungetc(c as ::core::ffi::c_int, file);
    if !file.is_null() {
        let mut type_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        match fileType {
            FASTA | FASTA_GZ => {
                type_0 = b"FastA\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            FASTQ | FASTQ_GZ => {
                type_0 = b"FastQ\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            _ => {
                type_0 =
                    b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            }
        }
        velvetLog(
            b"Reading %s file %s;\n\0" as *const u8 as *const ::core::ffi::c_char,
            type_0,
            filename,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    return file;
}

#[no_mangle]
pub unsafe extern "C" fn fileGZOrAuto_read(
    mut kseq_file: FileGZOrAuto,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> size_t {
    if !kseq_file.gzFile.is_null() {
        return gzread(kseq_file.gzFile, ptr as voidp, size as ::core::ffi::c_uint) as size_t;
    } else {
        return fread(ptr, 1 as size_t, size, (*kseq_file.autoFile).file) as size_t;
    };
}

#[no_mangle]
pub unsafe extern "C" fn fileGZOrAuto_close(mut kseq_file: FileGZOrAuto) {
    if !kseq_file.gzFile.is_null() {
        gzclose(kseq_file.gzFile);
    } else {
        closeFileAuto(kseq_file.autoFile);
    };
}

#[no_mangle]
pub unsafe extern "C" fn charToType(mut c: ::core::ffi::c_char) -> *const ::core::ffi::c_char {
    match c as ::core::ffi::c_int {
        62 => return b"FastA\0" as *const u8 as *const ::core::ffi::c_char,
        64 => return b"FastQ\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
    };
}

unsafe extern "C" fn readFastXFile(
    mut fileType: ::core::ffi::c_int,
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut ::core::ffi::c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut seq: *mut kseq_t = ::core::ptr::null_mut::<kseq_t>();
    let mut file: FileGZOrAuto = FileGZOrAuto {
        gzFile: ::core::ptr::null_mut::<gzFile_s>(),
        autoFile: ::core::ptr::null_mut::<AutoFile>(),
    };
    let mut counter: IDnum = 0 as IDnum;
    file.gzFile = ::core::ptr::null_mut::<gzFile_s>();
    file.autoFile = ::core::ptr::null_mut::<AutoFile>();
    if fileType == AUTO {
        file.autoFile = openFileAuto(filename);
        if file.autoFile.is_null() {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"Unable to open file '%s' in auto mode\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
            );
        }
        velvetLog(
            b"Reading file '%s' using '%s' as %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
            (*file.autoFile).decompressor,
            charToType((*file.autoFile).first_char as ::core::ffi::c_char),
        );
    } else {
        file.gzFile = openFastXFile(fileType, filename);
    }
    initFastX(seqWriteInfo, cat);
    seq = kseq_init(file);
    while kseq_read(seq) >= 0 as ::core::ffi::c_int {
        counter += 1;
        writeSeqName((*seq).name.s, seqWriteInfo, cat, sequenceIndex);
        writeSequence((*seq).seq.s, seqWriteInfo);
    }
    kseq_destroy(seq);
    fileGZOrAuto_close(file);
    if cat as ::core::ffi::c_int == REFERENCE {
        fillReferenceCoordinateTable(filename, refCoords, counter);
    }
    cleanupFastX(seqWriteInfo, cat);
    velvetLog(
        b"%li sequences found\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn readFastXPair(
    mut fileType: ::core::ffi::c_int,
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename1: *mut ::core::ffi::c_char,
    mut filename2: *mut ::core::ffi::c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
) {
    let mut seq1: *mut kseq_t = ::core::ptr::null_mut::<kseq_t>();
    let mut seq2: *mut kseq_t = ::core::ptr::null_mut::<kseq_t>();
    let mut file1: FileGZOrAuto = FileGZOrAuto {
        gzFile: ::core::ptr::null_mut::<gzFile_s>(),
        autoFile: ::core::ptr::null_mut::<AutoFile>(),
    };
    let mut file2: FileGZOrAuto = FileGZOrAuto {
        gzFile: ::core::ptr::null_mut::<gzFile_s>(),
        autoFile: ::core::ptr::null_mut::<AutoFile>(),
    };
    let mut counter: IDnum = 0 as IDnum;
    if cat as ::core::ffi::c_int == REFERENCE {
        exitErrorf(
            EXIT_FAILURE,
            false_0 as boolean,
            b"Cannot read reference sequence in 'separate' read mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    file1.autoFile = ::core::ptr::null_mut::<AutoFile>();
    file1.gzFile = ::core::ptr::null_mut::<gzFile_s>();
    file2.gzFile = ::core::ptr::null_mut::<gzFile_s>();
    file2.autoFile = ::core::ptr::null_mut::<AutoFile>();
    if fileType == AUTO {
        file1.autoFile = openFileAuto(filename1);
        if file1.autoFile.is_null() {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"Unable to open file '%s' in auto mode\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename1,
            );
        }
        velvetLog(
            b"Reading file '%s' using '%s' as %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename1,
            (*file1.autoFile).decompressor,
            charToType((*file1.autoFile).first_char as ::core::ffi::c_char),
        );
        file2.autoFile = openFileAuto(filename2);
        if file2.autoFile.is_null() {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"Unable to open file '%s' in auto mode\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename2,
            );
        }
        velvetLog(
            b"Reading file '%s' using '%s' as %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename2,
            (*file2.autoFile).decompressor,
            charToType((*file2.autoFile).first_char as ::core::ffi::c_char),
        );
    } else {
        file1.gzFile = openFastXFile(fileType, filename1);
        file2.gzFile = openFastXFile(fileType, filename2);
    }
    initFastX(seqWriteInfo, cat);
    seq1 = kseq_init(file1);
    seq2 = kseq_init(file2);
    while kseq_read(seq1) >= 0 as ::core::ffi::c_int {
        counter += 1;
        writeSeqName((*seq1).name.s, seqWriteInfo, cat, sequenceIndex);
        writeSequence((*seq1).seq.s, seqWriteInfo);
        if kseq_read(seq2) < 0 as ::core::ffi::c_int {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"Right sequence file '%s' has too few sequences\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename2,
            );
        }
        counter += 1;
        writeSeqName((*seq2).name.s, seqWriteInfo, cat, sequenceIndex);
        writeSequence((*seq2).seq.s, seqWriteInfo);
    }
    if kseq_read(seq2) >= 0 as ::core::ffi::c_int {
        exitErrorf(
            EXIT_FAILURE,
            false_0 as boolean,
            b"Right sequence file '%s' has too many sequences\0" as *const u8
                as *const ::core::ffi::c_char,
            filename2,
        );
    }
    kseq_destroy(seq1);
    kseq_destroy(seq2);
    fileGZOrAuto_close(file1);
    fileGZOrAuto_close(file2);
    cleanupFastX(seqWriteInfo, cat);
    velvetLog(
        b"%li sequences found in total in the paired sequence files\n\0" as *const u8
            as *const ::core::ffi::c_char,
        counter as ::core::ffi::c_long,
    );
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn addMapping(
    mut orientation: boolean,
    mut pos: Coordinate,
    mut seq: *mut ::core::ffi::c_char,
    mut refCoord: *mut ReferenceCoordinate,
    mut buffer: *mut ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
    mut refTail: *mut *mut RefInfoList,
    mut buffer_size: *mut size_t,
) {
    if isCreateBinary() != 0 {
        (*seqWriteInfo).m_bIsRef = true_0 as boolean;
        let mut refElem: *mut RefInfoList = callocOrExit3(
            1 as size_t,
            ::core::mem::size_of::<RefInfoList>() as size_t,
            b"RefInfoList\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut RefInfoList;
        if (*refCoord).positive_strand != 0 {
            (*refElem).m_elem.m_referenceID = (orientation as ::core::ffi::c_long
                * (*refCoord).referenceID as ::core::ffi::c_long)
                as int32_t;
            (*refElem).m_elem.m_pos =
                (pos - (*refCoord).start) as ::core::ffi::c_longlong as int32_t;
        } else {
            (*refElem).m_elem.m_referenceID =
                (-(orientation as ::core::ffi::c_int) as ::core::ffi::c_long
                    * (*refCoord).referenceID as ::core::ffi::c_long) as int32_t;
            (*refElem).m_elem.m_pos = (((*refCoord).finish - pos) as size_t)
                .wrapping_sub(strlen(seq))
                as ::core::ffi::c_longlong as int32_t;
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
        if (*refCoord).positive_strand != 0 {
            snprintf(
                buffer,
                *buffer_size,
                b"%sM\t%li\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                buffer,
                orientation as ::core::ffi::c_long * (*refCoord).referenceID as ::core::ffi::c_long,
                (pos - (*refCoord).start) as ::core::ffi::c_longlong,
            );
        } else {
            snprintf(
                buffer,
                *buffer_size,
                b"%sM\t%li\t%lli\n\0" as *const u8 as *const ::core::ffi::c_char,
                buffer,
                -(orientation as ::core::ffi::c_int) as ::core::ffi::c_long
                    * (*refCoord).referenceID as ::core::ffi::c_long,
                (((*refCoord).finish - pos) as size_t).wrapping_sub(strlen(seq))
                    as ::core::ffi::c_longlong,
            );
        }
        if (*buffer_size).wrapping_sub(strlen(buffer)) < 100 as size_t {
            *buffer_size = (*buffer_size as ::core::ffi::c_ulong)
                .wrapping_add(1000 as ::core::ffi::c_ulong) as size_t
                as size_t;
            buffer = reallocOrExit4(
                buffer as *mut ::core::ffi::c_void,
                *buffer_size,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                b"char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_char;
        }
    }
    (*refCoord).counter += 1;
}

unsafe extern "C" fn writeMappedSequence(
    mut sequenceIndex: *mut IDnum,
    mut cat: Category,
    mut prev_cat: Category,
    mut previous_seq: *mut ::core::ffi::c_char,
    mut previous_qname: *mut ::core::ffi::c_char,
    mut previous_qname_pairing: *mut ::core::ffi::c_char,
    mut buffer: *mut ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut print_qname: [::core::ffi::c_char; 5000] = [0; 5000];
    if isCreateBinary() != 0 {
        if prev_cat as ::core::ffi::c_int != cat as ::core::ffi::c_int {
            inputCnySeqFileStart(cat, seqWriteInfo);
            prev_cat = cat;
        }
        cnySeqInsertStart(seqWriteInfo);
        cnySeqInsertNucleotideString(previous_seq, seqWriteInfo);
        sprintf(
            &raw mut print_qname as *mut ::core::ffi::c_char,
            b">%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            previous_qname,
            previous_qname_pairing,
        );
        let fresh12 = *sequenceIndex;
        *sequenceIndex = *sequenceIndex + 1;
        cnySeqInsertSequenceName(
            &raw mut print_qname as *mut ::core::ffi::c_char,
            fresh12 as ::core::ffi::c_long as IDnum,
            seqWriteInfo,
            cat,
        );
        cnySeqInsertEnd(seqWriteInfo);
    } else {
        let fresh13 = *sequenceIndex;
        *sequenceIndex = *sequenceIndex + 1;
        velvetFprintf(
            (*seqWriteInfo).m_pFile,
            b">%s%s\t%ld\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            previous_qname,
            previous_qname_pairing,
            fresh13 as ::core::ffi::c_long,
            cat as ::core::ffi::c_int,
        );
        writeFastaSequence((*seqWriteInfo).m_pFile, previous_seq);
        velvetFprintf(
            (*seqWriteInfo).m_pFile,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            buffer,
        );
        strcpy(buffer, b"\0" as *const u8 as *const ::core::ffi::c_char);
    };
}

unsafe extern "C" fn readCigar(
    mut cigar: *mut ::core::ffi::c_char,
    mut orientation: boolean,
    mut pos: Coordinate,
    mut seq: *mut ::core::ffi::c_char,
    mut refCoord: *mut ReferenceCoordinate,
    mut buffer: *mut ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
    mut refTail: *mut *mut RefInfoList,
    mut buffer_size: *mut size_t,
) {
    let mut cigar_num: ::core::ffi::c_longlong = 0;
    let mut cigar_index: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    if !(strlen(cigar) == 1 as size_t
        && *cigar.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '*' as i32)
    {
        cigar_num = 0 as ::core::ffi::c_longlong;
        cigar_index = 0 as ::core::ffi::c_int;
        while (cigar_index as size_t) < strlen(cigar) {
            c = *cigar.offset(cigar_index as isize);
            if c as ::core::ffi::c_int == 'M' as i32
                || c as ::core::ffi::c_int == '=' as i32
                || c as ::core::ffi::c_int == 'X' as i32
            {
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
                cigar_num = 0 as ::core::ffi::c_longlong;
            } else if c as ::core::ffi::c_int == 'S' as i32 || c as ::core::ffi::c_int == 'I' as i32
            {
                pos = (pos as ::core::ffi::c_longlong - cigar_num) as Coordinate;
                cigar_num = 0 as ::core::ffi::c_longlong;
            } else if c as ::core::ffi::c_int == 'D' as i32 || c as ::core::ffi::c_int == 'N' as i32
            {
                pos = (pos as ::core::ffi::c_longlong + cigar_num) as Coordinate;
                cigar_num = 0 as ::core::ffi::c_longlong;
            } else if c as ::core::ffi::c_int == 'H' as i32 || c as ::core::ffi::c_int == 'P' as i32
            {
                cigar_num = 0 as ::core::ffi::c_longlong;
            } else if *(*__ctype_b_loc()).offset(c as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
            {
                cigar_num = 10 as ::core::ffi::c_longlong * cigar_num
                    + (c as ::core::ffi::c_int - 48 as ::core::ffi::c_int)
                        as ::core::ffi::c_longlong;
            } else {
                abort();
            }
            cigar_index += 1;
        }
    }
}

unsafe extern "C" fn readSAMFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut ::core::ffi::c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut lineno: ::core::ffi::c_ulong = 0;
    let mut readCount: IDnum = 0 as IDnum;
    let mut previous_qname_pairing: [::core::ffi::c_char; 10] = [0; 10];
    let mut previous_qname: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut previous_seq: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut previous_paired: boolean = false_0 as boolean;
    let mut prev_cat: Category = cat;
    let mut apparentCat: Category = 0;
    let mut refCoord: *mut ReferenceCoordinate = ::core::ptr::null_mut::<ReferenceCoordinate>();
    let mut refTail: *mut RefInfoList = ::core::ptr::null_mut::<RefInfoList>();
    (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
    let mut buffer_size: size_t = 5000 as size_t;
    let mut buffer: *mut ::core::ffi::c_char = callocOrExit3(
        buffer_size,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    if cat as ::core::ffi::c_int == REFERENCE {
        velvetLog(
            b"SAM file %s cannot contain reference sequences.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        velvetLog(b"Please check the command line.\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    let mut file: *mut FILE = if strcmp(filename, b"-\0" as *const u8 as *const ::core::ffi::c_char)
        != 0 as ::core::ffi::c_int
    {
        fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char)
    } else {
        stdin
    };
    if !file.is_null() {
        velvetLog(
            b"Reading SAM file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    if isCreateBinary() != 0 {
        inputCnySeqFileStart(cat, seqWriteInfo);
    }
    strcpy(
        &raw mut previous_qname as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    lineno = 1 as ::core::ffi::c_ulong;
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 5000]>() as ::core::ffi::c_int,
        file,
    )
    .is_null()
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int != '@' as i32 {
            let mut qname: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut flag: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut rname: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut cigar: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut pos: ::core::ffi::c_longlong = 0;
            let mut orientation: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            qname = strtok(
                &raw mut line as *mut ::core::ffi::c_char,
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            flag = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            rname = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            sscanf(
                strtok(
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    b"\t\0" as *const u8 as *const ::core::ffi::c_char,
                ),
                b"%lli\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut pos,
            );
            orientation = 1 as ::core::ffi::c_int;
            strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            cigar = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            i = 7 as ::core::ffi::c_int;
            while i < 10 as ::core::ffi::c_int {
                strtok(
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    b"\t\0" as *const u8 as *const ::core::ffi::c_char,
                );
                i += 1;
            }
            seq = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if seq.is_null() {
                velvetFprintf(
                    stderr,
                    b"Line #%lu: ignoring SAM record with too few fields\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    lineno,
                );
            } else if strcmp(seq, b"*\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                velvetFprintf(
                    stderr,
                    b"Line #%lu: ignoring SAM record with omitted SEQ field\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    lineno,
                );
            } else {
                let mut flagbits: ::core::ffi::c_int = strtol(
                    flag,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    0 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int;
                if flagbits & 0x4 as ::core::ffi::c_int != 0 {
                    strcpy(rname, b"\0" as *const u8 as *const ::core::ffi::c_char);
                }
                let mut qname_pairing: *const ::core::ffi::c_char =
                    b"\0" as *const u8 as *const ::core::ffi::c_char;
                if flagbits & 0x40 as ::core::ffi::c_int != 0 {
                    qname_pairing = b"/1\0" as *const u8 as *const ::core::ffi::c_char;
                } else if flagbits & 0x80 as ::core::ffi::c_int != 0 {
                    qname_pairing = b"/2\0" as *const u8 as *const ::core::ffi::c_char;
                }
                if flagbits & 0x10 as ::core::ffi::c_int != 0 {
                    orientation = -(1 as ::core::ffi::c_int);
                    reverseComplementSequence(seq);
                }
                let mut same_name: boolean =
                    (strcmp(qname, &raw mut previous_qname as *mut ::core::ffi::c_char)
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as boolean;
                if readCount != 0
                    && (same_name == 0
                        || strcmp(
                            qname_pairing,
                            &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
                        ) != 0 as ::core::ffi::c_int)
                {
                    if cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int != 0
                        && same_name == 0
                        && previous_paired == 0
                    {
                        apparentCat =
                            (cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as Category;
                    } else {
                        apparentCat = cat;
                    }
                    previous_paired = (cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int != 0
                        && same_name as ::core::ffi::c_int != 0)
                        as ::core::ffi::c_int as boolean;
                    writeMappedSequence(
                        sequenceIndex,
                        apparentCat,
                        prev_cat,
                        &raw mut previous_seq as *mut ::core::ffi::c_char,
                        &raw mut previous_qname as *mut ::core::ffi::c_char,
                        &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
                        buffer,
                        seqWriteInfo,
                    );
                    prev_cat = apparentCat;
                }
                if flagbits & 0x4 as ::core::ffi::c_int == 0 && {
                    refCoord = findReferenceCoordinate(
                        refCoords,
                        rname,
                        pos as Coordinate,
                        (pos as Coordinate as size_t)
                            .wrapping_add(strlen(seq))
                            .wrapping_sub(1 as size_t) as Coordinate,
                        orientation as boolean,
                    );
                    !refCoord.is_null()
                } {
                    readCigar(
                        cigar,
                        orientation as boolean,
                        pos as Coordinate,
                        seq,
                        refCoord,
                        buffer,
                        seqWriteInfo,
                        &raw mut refTail,
                        &raw mut buffer_size,
                    );
                }
                strcpy(&raw mut previous_qname as *mut ::core::ffi::c_char, qname);
                strcpy(
                    &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
                    qname_pairing,
                );
                strcpy(&raw mut previous_seq as *mut ::core::ffi::c_char, seq);
                velvetifySequence(
                    &raw mut previous_seq as *mut ::core::ffi::c_char,
                    seqWriteInfo,
                );
                readCount += 1;
            }
        }
        lineno = lineno.wrapping_add(1);
    }
    if readCount != 0 {
        if cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int != 0 && previous_paired == 0 {
            apparentCat = (cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as Category;
        } else {
            apparentCat = cat;
        }
        writeMappedSequence(
            sequenceIndex,
            apparentCat,
            prev_cat,
            &raw mut previous_seq as *mut ::core::ffi::c_char,
            &raw mut previous_qname as *mut ::core::ffi::c_char,
            &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
            buffer,
            seqWriteInfo,
        );
    }
    free(buffer as *mut ::core::ffi::c_void);
    fclose(file);
    velvetLog(
        b"%lu reads found.\n\0" as *const u8 as *const ::core::ffi::c_char,
        readCount as ::core::ffi::c_long,
    );
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn readBAMint32(mut file: gzFile) -> ::core::ffi::c_int {
    let mut buffer: [::core::ffi::c_uchar; 4] = [0; 4];
    if gzread(
        file,
        &raw mut buffer as *mut ::core::ffi::c_uchar as voidp,
        4 as ::core::ffi::c_uint,
    ) != 4 as ::core::ffi::c_int
    {
        exitErrorf(
            EXIT_FAILURE,
            false_0 as boolean,
            b"BAM file header truncated\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return int32(&raw mut buffer as *mut ::core::ffi::c_uchar);
}

unsafe extern "C" fn readBAMFile(
    mut seqWriteInfo: *mut SequencesWriter,
    mut filename: *mut ::core::ffi::c_char,
    mut cat: Category,
    mut sequenceIndex: *mut IDnum,
    mut refCoords: *mut ReferenceCoordinateTable,
) {
    let mut seqCapacity: size_t = 0 as size_t;
    let mut seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cigar: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut cigar_buffer: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut bufferCapacity: size_t = 4 as size_t;
    let mut buffer: *mut ::core::ffi::c_uchar = mallocOrExit3(
        bufferCapacity,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    let mut recno: ::core::ffi::c_ulong = 0;
    let mut readCount: ::core::ffi::c_ulong = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut refCount: ::core::ffi::c_int = 0;
    let mut file: gzFile = ::core::ptr::null_mut::<gzFile_s>();
    let mut previous_qname_pairing: [::core::ffi::c_char; 10] = [0; 10];
    let mut previous_qname: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut previous_seq: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut previous_paired: boolean = false_0 as boolean;
    let mut prev_cat: Category = cat;
    let mut apparentCat: Category = 0;
    let mut refNames: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut refCoord: *mut ReferenceCoordinate = ::core::ptr::null_mut::<ReferenceCoordinate>();
    (*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<*mut Mask>();
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
    let mut refTail: *mut RefInfoList = ::core::ptr::null_mut::<RefInfoList>();
    let mut mapBuffer_size: size_t = 1000 as size_t;
    let mut mapBuffer: *mut ::core::ffi::c_char = callocOrExit3(
        mapBuffer_size,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    if cat as ::core::ffi::c_int == REFERENCE {
        velvetLog(
            b"BAM file %s cannot contain reference sequences.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        velvetLog(b"Please check the command line.\n\0" as *const u8 as *const ::core::ffi::c_char);
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    if strcmp(filename, b"-\0" as *const u8 as *const ::core::ffi::c_char)
        != 0 as ::core::ffi::c_int
    {
        file = gzopen(filename, b"rb\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        file = gzdopen(
            fileno(stdin),
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if !file.is_null() {
        velvetLog(
            b"Reading BAM file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    if !(gzread(file, buffer as voidp, 4 as ::core::ffi::c_uint) == 4 as ::core::ffi::c_int
        && memcmp(
            buffer as *const ::core::ffi::c_void,
            b"BAM\x01\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0 as ::core::ffi::c_int)
    {
        exitErrorf(
            EXIT_FAILURE,
            false_0 as boolean,
            b"%s is not in BAM format\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    if gzseek(file, readBAMint32(file) as off_t, SEEK_CUR)
        == -(1 as ::core::ffi::c_int) as ::core::ffi::c_long
    {
        exitErrorf(
            EXIT_FAILURE,
            false_0 as boolean,
            b"gzseek failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    refCount = readBAMint32(file);
    refNames = callocOrExit3(
        refCount as size_t,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        b"char *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < refCount {
        let mut strLength: ::core::ffi::c_int = 0;
        if gzread(file, buffer as voidp, 4 as ::core::ffi::c_uint) != 4 as ::core::ffi::c_int {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"BAM alignment record truncated\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        strLength = int32(buffer);
        let ref mut fresh9 = *refNames.offset(i as isize);
        *fresh9 = callocOrExit3(
            strLength as size_t,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            b"char\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ::core::ffi::c_char;
        if bufferCapacity < (4 as ::core::ffi::c_int + strLength) as size_t {
            bufferCapacity =
                (4 as ::core::ffi::c_int + strLength + 4096 as ::core::ffi::c_int) as size_t;
            buffer = reallocOrExit4(
                buffer as *mut ::core::ffi::c_void,
                bufferCapacity,
                ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
                b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_uchar;
        }
        if gzread(
            file,
            buffer as voidp,
            (4 as ::core::ffi::c_int + strLength) as ::core::ffi::c_uint,
        ) != 4 as ::core::ffi::c_int + strLength
        {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"BAM alignment record truncated\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        strcpy(
            *refNames.offset(i as isize),
            buffer as *mut ::core::ffi::c_char,
        );
        i += 1;
    }
    if isCreateBinary() != 0 {
        inputCnySeqFileStart(cat, seqWriteInfo);
    }
    strcpy(
        &raw mut previous_qname as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    readCount = 0 as ::core::ffi::c_ulong;
    recno = 1 as ::core::ffi::c_ulong;
    while gzread(file, buffer as voidp, 4 as ::core::ffi::c_uint) == 4 as ::core::ffi::c_int {
        let mut blockSize: ::core::ffi::c_int = int32(buffer);
        let mut readLength: ::core::ffi::c_int = 0;
        if bufferCapacity < (4 as ::core::ffi::c_int + blockSize) as size_t {
            bufferCapacity =
                (4 as ::core::ffi::c_int + blockSize + 4096 as ::core::ffi::c_int) as size_t;
            buffer = reallocOrExit4(
                buffer as *mut ::core::ffi::c_void,
                bufferCapacity,
                ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
                b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_uchar;
        }
        if gzread(
            file,
            buffer.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar as voidp,
            blockSize as ::core::ffi::c_uint,
        ) != blockSize
        {
            exitErrorf(
                EXIT_FAILURE,
                false_0 as boolean,
                b"BAM alignment record truncated\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        readLength =
            int32(buffer.offset(20 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar);
        if readLength == 0 as ::core::ffi::c_int {
            velvetFprintf(
                stderr,
                b"Record #%lu: ignoring BAM record with omitted SEQ field\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                recno,
            );
        } else {
            let mut readNameLength: ::core::ffi::c_int =
                *buffer.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
            let mut flag_nc: ::core::ffi::c_int = int32(
                buffer.offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar,
            );
            let mut flagbits: ::core::ffi::c_int = flag_nc >> 16 as ::core::ffi::c_int;
            let mut cigarLength: ::core::ffi::c_int = flag_nc & 0xffff as ::core::ffi::c_int;
            let mut qname: *mut ::core::ffi::c_char =
                buffer.offset(36 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
                    as *mut ::core::ffi::c_char;
            let mut rawcigar: *mut uint32_t =
                buffer.offset((36 as ::core::ffi::c_int + readNameLength) as isize)
                    as *mut ::core::ffi::c_uchar as *mut uint32_t;
            let mut rawseq: *mut ::core::ffi::c_uchar = buffer.offset(
                (36 as ::core::ffi::c_int + readNameLength + 4 as ::core::ffi::c_int * cigarLength)
                    as isize,
            ) as *mut ::core::ffi::c_uchar;
            let mut rID: ::core::ffi::c_int =
                int32(buffer.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar);
            let mut pos: ::core::ffi::c_longlong = (int32(
                buffer.offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar,
            ) + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_longlong;
            let mut orientation: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            let mut qname_pairing: *const ::core::ffi::c_char =
                b"\0" as *const u8 as *const ::core::ffi::c_char;
            if flagbits & 0x40 as ::core::ffi::c_int != 0 {
                qname_pairing = b"/1\0" as *const u8 as *const ::core::ffi::c_char;
            } else if flagbits & 0x80 as ::core::ffi::c_int != 0 {
                qname_pairing = b"/2\0" as *const u8 as *const ::core::ffi::c_char;
            }
            strcpy(
                &raw mut cigar as *mut ::core::ffi::c_char,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
            );
            i = 0 as ::core::ffi::c_int;
            while i < cigarLength {
                static mut decode_ops: [::core::ffi::c_char; 10] = unsafe {
                    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"MIDNSHP=X\0")
                };
                let fresh10 = rawcigar;
                rawcigar = rawcigar.offset(1);
                let mut packed: uint32_t = *fresh10;
                sprintf(
                    &raw mut cigar_buffer as *mut ::core::ffi::c_char,
                    b"%i%c\0" as *const u8 as *const ::core::ffi::c_char,
                    packed >> 4 as ::core::ffi::c_int,
                    decode_ops[(packed & 0xf as uint32_t) as usize] as ::core::ffi::c_int,
                );
                strcat(
                    &raw mut cigar as *mut ::core::ffi::c_char,
                    &raw mut cigar_buffer as *mut ::core::ffi::c_char,
                );
                i += 1;
            }
            if seqCapacity < (readLength + 1 as ::core::ffi::c_int) as size_t {
                seqCapacity =
                    (readLength * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t;
                seq = reallocOrExit4(
                    seq as *mut ::core::ffi::c_void,
                    seqCapacity,
                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    b"char\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_char;
            }
            i = 0 as ::core::ffi::c_int;
            while i < readLength {
                static mut decode_bases: [::core::ffi::c_char; 17] = unsafe {
                    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(
                        *b"=ACMGRSVTWYHKDBN\0",
                    )
                };
                let fresh11 = rawseq;
                rawseq = rawseq.offset(1);
                let mut packed_0: ::core::ffi::c_uint = *fresh11 as ::core::ffi::c_uint;
                *seq.offset(i as isize) =
                    decode_bases[(packed_0 >> 4 as ::core::ffi::c_int) as usize];
                *seq.offset((i + 1 as ::core::ffi::c_int) as isize) =
                    decode_bases[(packed_0 & 0xf as ::core::ffi::c_uint) as usize];
                i += 2 as ::core::ffi::c_int;
            }
            *seq.offset(readLength as isize) = '\0' as i32 as ::core::ffi::c_char;
            if flagbits & 0x10 as ::core::ffi::c_int != 0 {
                orientation = -(1 as ::core::ffi::c_int);
                reverseComplementSequence(seq);
            }
            let mut same_name: boolean =
                (strcmp(qname, &raw mut previous_qname as *mut ::core::ffi::c_char)
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
            if readCount > 0 as ::core::ffi::c_ulong
                && (same_name == 0
                    || strcmp(
                        qname_pairing,
                        &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
                    ) != 0 as ::core::ffi::c_int)
            {
                if cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int != 0
                    && same_name == 0
                    && previous_paired == 0
                {
                    apparentCat = (cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as Category;
                } else {
                    apparentCat = cat;
                }
                previous_paired = (cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int != 0
                    && same_name as ::core::ffi::c_int != 0)
                    as ::core::ffi::c_int as boolean;
                writeMappedSequence(
                    sequenceIndex,
                    apparentCat,
                    prev_cat,
                    &raw mut previous_seq as *mut ::core::ffi::c_char,
                    &raw mut previous_qname as *mut ::core::ffi::c_char,
                    &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
                    mapBuffer,
                    seqWriteInfo,
                );
                prev_cat = apparentCat;
            }
            if flagbits & 0x4 as ::core::ffi::c_int == 0 && {
                refCoord = findReferenceCoordinate(
                    refCoords,
                    *refNames.offset(rID as isize),
                    pos as Coordinate,
                    (pos as Coordinate as size_t)
                        .wrapping_add(strlen(seq))
                        .wrapping_sub(1 as size_t) as Coordinate,
                    orientation as boolean,
                );
                !refCoord.is_null()
            } {
                readCigar(
                    &raw mut cigar as *mut ::core::ffi::c_char,
                    orientation as boolean,
                    pos as Coordinate,
                    seq,
                    refCoord,
                    mapBuffer,
                    seqWriteInfo,
                    &raw mut refTail,
                    &raw mut mapBuffer_size,
                );
            }
            strcpy(&raw mut previous_qname as *mut ::core::ffi::c_char, qname);
            strcpy(
                &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
                qname_pairing,
            );
            strcpy(&raw mut previous_seq as *mut ::core::ffi::c_char, seq);
            velvetifySequence(
                &raw mut previous_seq as *mut ::core::ffi::c_char,
                seqWriteInfo,
            );
            readCount = readCount.wrapping_add(1);
        }
        recno = recno.wrapping_add(1);
    }
    if readCount != 0 {
        if cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int != 0 && previous_paired == 0 {
            apparentCat = (cat as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as Category;
        } else {
            apparentCat = cat;
        }
        writeMappedSequence(
            sequenceIndex,
            apparentCat,
            prev_cat,
            &raw mut previous_seq as *mut ::core::ffi::c_char,
            &raw mut previous_qname as *mut ::core::ffi::c_char,
            &raw mut previous_qname_pairing as *mut ::core::ffi::c_char,
            mapBuffer,
            seqWriteInfo,
        );
    }
    free(seq as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
    free(mapBuffer as *mut ::core::ffi::c_void);
    gzclose(file);
    velvetLog(
        b"%lu reads found.\n\0" as *const u8 as *const ::core::ffi::c_char,
        readCount,
    );
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn printUsage() {
    puts(b"Usage:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"./velveth directory hash_length {[-file_format][-read_type][-separate|-interleaved] filename} [options]\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\tdirectory\t\t: directory name for output files\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"\thash_length\t\t: odd integer (if even, it will be decremented) <= %i (if above, will be reduced)\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        MAXKMERLENGTH,
    );
    puts(
        b"\tfilename\t\t: path to sequence file or - for standard input\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"File format options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-fasta\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-fastq\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-raw\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-fasta.gz\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-fastq.gz\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-raw.gz\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-sam\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-bam\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-fmtAuto\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Read type options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-short\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-shortPaired\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-short2\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-shortPaired2\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-long\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-longPaired\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\t-reference\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
    puts(b"Options:\0" as *const u8 as *const ::core::ffi::c_char);
    puts(
        b"\t-strand_specific\t: for strand specific transcriptome sequencing data (default: off)\0"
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

#[no_mangle]
pub unsafe extern "C" fn parseDataAndReadFiles(
    mut filename: *mut ::core::ffi::c_char,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut double_strand: *mut boolean,
    mut noHash: *mut boolean,
) {
    let mut argIndex: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut filetype: ::core::ffi::c_int = FASTA;
    let mut cat: Category = 0 as Category;
    let mut sequenceIndex: IDnum = 1 as IDnum;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut refCoords: *mut ReferenceCoordinateTable = newReferenceCoordinateTable();
    let mut reuseSequences: boolean = false_0 as boolean;
    let mut separate_pair_files: boolean = false_0 as boolean;
    if argc < 2 as ::core::ffi::c_int {
        printUsage();
        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
    }
    argIndex = 1 as ::core::ffi::c_int;
    while argIndex < argc {
        if strcmp(
            *argv.offset(argIndex as isize),
            b"-strand_specific\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            *double_strand = false_0 as boolean;
            reference_coordinate_double_strand = false_0 as Coordinate;
        } else if strcmp(
            *argv.offset(argIndex as isize),
            b"-reuse_Sequences\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            reuseSequences = true_0 as boolean;
        } else if strcmp(
            *argv.offset(argIndex as isize),
            b"-reuse_binary\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            reuseSequences = true_0 as boolean;
        } else if strcmp(
            *argv.offset(argIndex as isize),
            b"-noHash\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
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
            ::core::mem::size_of::<SequencesWriter>() as size_t,
            b"SequencesWriter\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut SequencesWriter;
        (*seqWriteInfo).m_pFile =
            fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    }
    argIndex = 1 as ::core::ffi::c_int;
    while argIndex < argc {
        if *(*argv.offset(argIndex as isize)).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            == '-' as i32
            && strlen(*argv.offset(argIndex as isize)) > 1 as size_t
        {
            if strcmp(
                *argv.offset(argIndex as isize),
                b"-fastq\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = FASTQ;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-fasta\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = FASTA;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-fastq.gz\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = FASTQ_GZ;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-fasta.gz\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = FASTA_GZ;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-sam\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = SAM;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-bam\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = BAM;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-raw\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = RAW;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-raw.gz\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = RAW_GZ;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-fmtAuto\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                filetype = AUTO;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-short\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                cat = 0 as Category;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-shortPaired\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                cat = 1 as Category;
            } else if strncmp(
                *argv.offset(argIndex as isize),
                b"-shortPaired\0" as *const u8 as *const ::core::ffi::c_char,
                12 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                sscanf(
                    *argv.offset(argIndex as isize),
                    b"-shortPaired%hd\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut short_var,
                );
                cat = short_var as Category;
                if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                    || cat as ::core::ffi::c_int > CATEGORIES
                {
                    velvetLog(
                        b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *argv.offset(argIndex as isize),
                    );
                    crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
                }
                cat -= 1;
                cat = (cat as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as Category;
                cat += 1;
            } else if strncmp(
                *argv.offset(argIndex as isize),
                b"-short\0" as *const u8 as *const ::core::ffi::c_char,
                6 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                sscanf(
                    *argv.offset(argIndex as isize),
                    b"-short%hd\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut short_var,
                );
                cat = short_var as Category;
                if (cat as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
                    || cat as ::core::ffi::c_int > CATEGORIES
                {
                    velvetLog(
                        b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *argv.offset(argIndex as isize),
                    );
                    crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
                }
                cat -= 1;
                cat = (cat as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as Category;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-long\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                cat = LONG as Category;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-longPaired\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                cat = LONG_PAIRED as Category;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-reference\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                cat = REFERENCE as Category;
            } else if strcmp(
                *argv.offset(argIndex as isize),
                b"-strand_specific\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                *double_strand = false_0 as boolean;
                reference_coordinate_double_strand = false_0 as Coordinate;
            } else if !(strcmp(
                *argv.offset(argIndex as isize),
                b"-noHash\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int)
            {
                if !(strcmp(
                    *argv.offset(argIndex as isize),
                    b"-create_binary\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int)
                {
                    if strcmp(
                        *argv.offset(argIndex as isize),
                        b"-interleaved\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        separate_pair_files = false_0 as boolean;
                    } else if strcmp(
                        *argv.offset(argIndex as isize),
                        b"-separate\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        separate_pair_files = true_0 as boolean;
                    } else {
                        velvetLog(
                            b"Unknown option: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *argv.offset(argIndex as isize),
                        );
                        crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
                    }
                }
            }
        } else if !(cat as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)) {
            match filetype {
                FASTA | FASTQ | FASTA_GZ | FASTQ_GZ | AUTO => {
                    if separate_pair_files as ::core::ffi::c_int != 0
                        && cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int
                    {
                        argIndex += 1;
                        if argIndex >= argc {
                            exitErrorf(
                                EXIT_FAILURE,
                                false_0 as boolean,
                                b"Require left & right filename for -separate mode\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                        readFastXPair(
                            filetype,
                            seqWriteInfo,
                            *argv.offset((argIndex - 1 as ::core::ffi::c_int) as isize),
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
                    if separate_pair_files as ::core::ffi::c_int != 0
                        && cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int
                    {
                        exitErrorf(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            b"Currently do not support -separate mode for RAW\0" as *const u8
                                as *const ::core::ffi::c_char,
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
                    if separate_pair_files as ::core::ffi::c_int != 0
                        && cat as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int
                    {
                        exitErrorf(
                            EXIT_FAILURE,
                            false_0 as boolean,
                            b"Currently do not support -separate mode for RAW\0" as *const u8
                                as *const ::core::ffi::c_char,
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
                    velvetLog(
                        b"Screw up in parser... exiting\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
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
        free(seqWriteInfo as *mut ::core::ffi::c_void);
    }
}

#[no_mangle]
pub unsafe extern "C" fn createReadPairingArray(mut reads: *mut ReadSet) {
    let mut index: IDnum = 0;
    let mut mateReads: *mut IDnum = mallocOrExit3(
        (*reads).readCount as size_t,
        ::core::mem::size_of::<IDnum>() as size_t,
        b"IDnum\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut IDnum;
    let mut cat: Category = 0 as Category;
    let mut phase: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount {
        *mateReads.offset(index as isize) = -(1 as ::core::ffi::c_int) as IDnum;
        index += 1;
    }
    (*reads).mateReads = mateReads;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount {
        if cat as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0 {
            if *(*reads).categories.offset(index as isize) as ::core::ffi::c_int
                != cat as ::core::ffi::c_int
            {
                if phase == 1 as ::core::ffi::c_int {
                    *(*reads).mateReads.offset((index - 1 as IDnum) as isize) =
                        -(1 as ::core::ffi::c_int) as IDnum;
                    let ref mut fresh21 =
                        *(*reads).categories.offset((index - 1 as IDnum) as isize);
                    *fresh21 -= 1;
                    phase = 0 as ::core::ffi::c_int;
                }
                cat = *(*reads).categories.offset(index as isize);
                if cat as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0 {
                    *(*reads).mateReads.offset(index as isize) = index + 1 as IDnum;
                    phase = 1 as ::core::ffi::c_int;
                }
            } else if phase == 0 as ::core::ffi::c_int {
                *(*reads).mateReads.offset(index as isize) = index + 1 as IDnum;
                phase = 1 as ::core::ffi::c_int;
            } else {
                *(*reads).mateReads.offset(index as isize) = index - 1 as IDnum;
                phase = 0 as ::core::ffi::c_int;
            }
        } else if *(*reads).categories.offset(index as isize) as ::core::ffi::c_int
            != cat as ::core::ffi::c_int
        {
            cat = *(*reads).categories.offset(index as isize);
            if cat as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0 {
                *(*reads).mateReads.offset(index as isize) = index + 1 as IDnum;
                phase = 1 as ::core::ffi::c_int;
            }
        }
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn pairedCategories(mut reads: *mut ReadSet) -> ::core::ffi::c_int {
    let mut pairedCat: [boolean; CATEGORIES as usize + 1] = [0; CATEGORIES as usize + 1];
    let mut pairedCatCount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut index: IDnum = 0;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index <= CATEGORIES as IDnum {
        pairedCat[index as usize] = 0 as boolean;
        index += 1;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount {
        if *(*reads).categories.offset(index as isize) as ::core::ffi::c_int
            & 1 as ::core::ffi::c_int
            != 0
            && pairedCat[(*(*reads).categories.offset(index as isize) as ::core::ffi::c_int
                / 2 as ::core::ffi::c_int) as usize]
                == 0
        {
            pairedCat[(*(*reads).categories.offset(index as isize) as ::core::ffi::c_int
                / 2 as ::core::ffi::c_int) as usize] = true_0 as boolean;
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

#[no_mangle]
pub unsafe extern "C" fn isSecondInPair(mut reads: *mut ReadSet, mut index: IDnum) -> boolean {
    return (*(*reads).secondInPair.offset((index / 8 as IDnum) as isize) as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (index & 7 as IDnum)) as boolean;
}

#[no_mangle]
pub unsafe extern "C" fn computeSecondInPair(mut reads: *mut ReadSet) {
    let mut index: IDnum = 0;
    let mut currentCat: Category = 0 as Category;
    let mut previousCat: Category = 0 as Category;
    let mut phase: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !(*reads).secondInPair.is_null() {
        free((*reads).secondInPair as *mut ::core::ffi::c_void);
    }
    (*reads).secondInPair = callocOrExit3(
        (((*reads).readCount + 7 as IDnum) / 8 as IDnum) as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
        b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_uchar;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount {
        currentCat = *(*reads).categories.offset(index as isize);
        if currentCat as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0 {
            if previousCat as ::core::ffi::c_int == currentCat as ::core::ffi::c_int {
                if phase == 0 as ::core::ffi::c_int {
                    phase = 1 as ::core::ffi::c_int;
                } else {
                    let ref mut fresh8 =
                        *(*reads).secondInPair.offset((index / 8 as IDnum) as isize);
                    *fresh8 = (*fresh8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << (index & 7 as IDnum))
                        as ::core::ffi::c_uchar;
                    phase = 0 as ::core::ffi::c_int;
                }
            } else {
                phase = 1 as ::core::ffi::c_int;
                if index > 0 as IDnum
                    && previousCat as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
                    && isSecondInPair(reads, index - 1 as IDnum) == 0
                {
                    *(*reads).categories.offset((index - 1 as IDnum) as isize) =
                        (*(*reads).categories.offset((index - 1 as IDnum) as isize)
                            as ::core::ffi::c_int
                            / 2 as ::core::ffi::c_int
                            * 2 as ::core::ffi::c_int) as Category;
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
            as ::core::ffi::c_int
            / 2 as ::core::ffi::c_int
            * 2 as ::core::ffi::c_int)
            as Category;
    }
}

#[no_mangle]
pub unsafe extern "C" fn detachDubiousReads(
    mut reads: *mut ReadSet,
    mut dubiousReads: *mut boolean,
) {
    let mut index: IDnum = 0;
    let mut pairID: IDnum = 0;
    let mut sequenceCount: IDnum = (*reads).readCount;
    let mut mateReads: *mut IDnum = (*reads).mateReads;
    if dubiousReads.is_null() || mateReads.is_null() {
        return;
    }
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < sequenceCount {
        if !(*dubiousReads.offset(index as isize) == 0
            || *(*reads).categories.offset(index as isize) as ::core::ffi::c_int
                % 2 as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int)
        {
            if isSecondInPair(reads, index) != 0 {
                pairID = index - 1 as IDnum;
            } else {
                pairID = index + 1 as IDnum;
            }
            *(*reads).categories.offset(index as isize) =
                (*(*reads).categories.offset(index as isize) as ::core::ffi::c_int
                    / 2 as ::core::ffi::c_int
                    * 2 as ::core::ffi::c_int) as Category;
            *(*reads).categories.offset(pairID as isize) =
                (*(*reads).categories.offset(pairID as isize) as ::core::ffi::c_int
                    / 2 as ::core::ffi::c_int
                    * 2 as ::core::ffi::c_int) as Category;
        }
        index += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn importReadSet(mut filename: *mut ::core::ffi::c_char) -> *mut ReadSet {
    let mut file: *mut FILE = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    let mut sequence: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut bpCount: Coordinate = 0 as Coordinate;
    let maxline: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
    let mut line: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut sequenceCount: IDnum = 0;
    let mut sequenceIndex: IDnum = 0;
    let mut reads: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut temp_short: ::core::ffi::c_short = 0;
    let mut lineLength: ::core::ffi::c_int = 0;
    if !file.is_null() {
        velvetLog(
            b"Reading read set file %s;\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    } else {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not open %s\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    reads = newReadSet();
    sequenceCount = 0 as ::core::ffi::c_int as IDnum;
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            sequenceCount += 1;
        }
    }
    fclose(file);
    velvetLog(
        b"%li sequences found\n\0" as *const u8 as *const ::core::ffi::c_char,
        sequenceCount as ::core::ffi::c_long,
    );
    (*reads).readCount = sequenceCount;
    if (*reads).readCount == 0 as IDnum {
        (*reads).sequences = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
        (*reads).categories = ::core::ptr::null_mut::<Category>();
        return reads;
    }
    (*reads).sequences = callocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        b"char *\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut *mut ::core::ffi::c_char;
    (*reads).categories = callocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<Category>() as size_t,
        b"Category\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Category;
    file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    sequenceIndex = -(1 as ::core::ffi::c_int) as IDnum;
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%*[^\t]\t%*[^\t]\t%hd\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut temp_short,
            );
            *(*reads)
                .categories
                .offset((sequenceIndex + 1 as IDnum) as isize) = temp_short as Category;
            if sequenceIndex != -(1 as IDnum) {
                let ref mut fresh6 = *(*reads).sequences.offset(sequenceIndex as isize);
                *fresh6 = mallocOrExit3(
                    (bpCount + 1 as Coordinate) as size_t,
                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    b"char\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut ::core::ffi::c_char;
            }
            sequenceIndex += 1;
            bpCount = 0 as Coordinate;
        }
        if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'M' as i32) {
            bpCount = (bpCount as ::core::ffi::c_long
                + (strlen(&raw mut line as *mut ::core::ffi::c_char) as Coordinate
                    - 1 as Coordinate) as ::core::ffi::c_long) as Coordinate;
            if ::core::mem::size_of::<ShortLength>() as usize
                == ::core::mem::size_of::<int16_t>() as usize
                && (bpCount > SHRT_MAX as Coordinate || bpCount < 0 as Coordinate)
            {
                velvetLog(
                    b"Read %li of length %lli, longer than limit %i\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    sequenceIndex as ::core::ffi::c_long + 1 as ::core::ffi::c_long,
                    bpCount as ::core::ffi::c_longlong,
                    SHRT_MAX,
                );
                velvetLog(
                    b"You should modify recompile with the LONGSEQUENCES option (cf. manual)\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
        }
    }
    let ref mut fresh7 = *(*reads).sequences.offset(sequenceIndex as isize);
    *fresh7 = mallocOrExit3(
        (bpCount + 1 as Coordinate) as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    fclose(file);
    file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    sequenceIndex = -(1 as ::core::ffi::c_int) as IDnum;
    while !fgets(&raw mut line as *mut ::core::ffi::c_char, maxline, file).is_null() {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            if sequenceIndex != -(1 as IDnum) {
                *sequence.offset(bpCount as isize) = '\0' as i32 as ::core::ffi::c_char;
            }
            sequenceIndex += 1;
            bpCount = 0 as Coordinate;
            sequence = *(*reads).sequences.offset(sequenceIndex as isize);
        } else if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'M' as i32) {
            lineLength = strlen(&raw mut line as *mut ::core::ffi::c_char).wrapping_sub(1 as size_t)
                as ::core::ffi::c_int;
            strncpy(
                sequence.offset(bpCount as isize),
                &raw mut line as *mut ::core::ffi::c_char,
                lineLength as size_t,
            );
            bpCount = (bpCount as ::core::ffi::c_long
                + lineLength as Coordinate as ::core::ffi::c_long)
                as Coordinate;
        }
    }
    *sequence.offset(bpCount as isize) = '\0' as i32 as ::core::ffi::c_char;
    fclose(file);
    computeSecondInPair(reads);
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
    return reads;
}

#[cfg(not(feature = "openmp"))]
#[no_mangle]
pub unsafe extern "C" fn logInstructions(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut directory: *mut ::core::ffi::c_char,
) {
    let mut index: ::core::ffi::c_int = 0;
    let mut logFilename: *mut ::core::ffi::c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut logFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut date: time_t = 0;
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    time(&raw mut date);
    string = ctime(&raw mut date);
    strcpy(logFilename, directory);
    strcat(
        logFilename,
        b"/Log\0" as *const u8 as *const ::core::ffi::c_char,
    );
    logFile = fopen(
        logFilename,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if logFile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not write to %s\0" as *const u8 as *const ::core::ffi::c_char,
            logFilename,
        );
    }
    velvetFprintf(
        logFile,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        string,
    );
    index = 0 as ::core::ffi::c_int;
    while index < argc {
        velvetFprintf(
            logFile,
            b" %s\0" as *const u8 as *const ::core::ffi::c_char,
            *argv.offset(index as isize),
        );
        index += 1;
    }
    velvetFprintf(logFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(
        logFile,
        b"Version %i.%i.%2.2i\n\0" as *const u8 as *const ::core::ffi::c_char,
        VERSION_NUMBER,
        RELEASE_NUMBER,
        UPDATE_NUMBER,
    );
    velvetFprintf(
        logFile,
        b"Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"This is free software; see the source for copying conditions.  There is NO\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"Compilation settings:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"CATEGORIES = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        CATEGORIES,
    );
    velvetFprintf(
        logFile,
        b"MAXKMERLENGTH = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        MAXKMERLENGTH,
    );
    #[cfg(feature = "openmp")]
    velvetFprintf(logFile, c"OPENMP\n".as_ptr());
    #[cfg(feature = "long-sequences")]
    velvetFprintf(logFile, c"LONGSEQUENCES\n".as_ptr());
    #[cfg(feature = "big-assembly")]
    velvetFprintf(logFile, c"BIGASSEMBLY\n".as_ptr());
    #[cfg(feature = "color")]
    velvetFprintf(logFile, c"COLOR\n".as_ptr());
    #[cfg(feature = "debug-assembly")]
    velvetFprintf(logFile, c"DEBUG\n".as_ptr());
    velvetFprintf(logFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(logFile);
    free(logFilename as *mut ::core::ffi::c_void);
}

#[cfg(feature = "openmp")]
#[no_mangle]
pub unsafe extern "C" fn logInstructions(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut directory: *mut ::core::ffi::c_char,
) {
    let mut index: ::core::ffi::c_int = 0;
    let mut logFilename: *mut ::core::ffi::c_char = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut logFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut date: time_t = 0;
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    time(&raw mut date);
    string = ctime(&raw mut date);
    strcpy(logFilename, directory);
    strcat(
        logFilename,
        b"/Log\0" as *const u8 as *const ::core::ffi::c_char,
    );
    logFile = fopen(
        logFilename,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if logFile.is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"Could not write to %s\0" as *const u8 as *const ::core::ffi::c_char,
            logFilename,
        );
    }
    velvetFprintf(
        logFile,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        string,
    );
    index = 0 as ::core::ffi::c_int;
    while index < argc {
        velvetFprintf(
            logFile,
            b" %s\0" as *const u8 as *const ::core::ffi::c_char,
            *argv.offset(index as isize),
        );
        index += 1;
    }
    velvetFprintf(logFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    velvetFprintf(
        logFile,
        b"Version %i.%i.%2.2i\n\0" as *const u8 as *const ::core::ffi::c_char,
        VERSION_NUMBER,
        RELEASE_NUMBER,
        UPDATE_NUMBER,
    );
    velvetFprintf(
        logFile,
        b"Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"This is free software; see the source for copying conditions.  There is NO\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"Compilation settings:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    velvetFprintf(
        logFile,
        b"CATEGORIES = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        CATEGORIES,
    );
    velvetFprintf(
        logFile,
        b"MAXKMERLENGTH = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        MAXKMERLENGTH,
    );
    #[cfg(feature = "openmp")]
    velvetFprintf(logFile, c"OPENMP\n".as_ptr());
    #[cfg(feature = "long-sequences")]
    velvetFprintf(logFile, c"LONGSEQUENCES\n".as_ptr());
    #[cfg(feature = "big-assembly")]
    velvetFprintf(logFile, c"BIGASSEMBLY\n".as_ptr());
    #[cfg(feature = "color")]
    velvetFprintf(logFile, c"COLOR\n".as_ptr());
    #[cfg(feature = "debug-assembly")]
    velvetFprintf(logFile, c"DEBUG\n".as_ptr());
    velvetFprintf(logFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(logFile);
    free(logFilename as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn destroyReadSet(mut reads: *mut ReadSet) {
    let mut index: IDnum = 0;
    if reads.is_null() {
        return;
    }
    if !(*reads).sequences.is_null() {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).sequences.offset(index as isize) as *mut ::core::ffi::c_void);
            index += 1;
        }
        free((*reads).sequences as *mut ::core::ffi::c_void);
    }
    if !(*reads).tSequences.is_null() {
        free((*reads).tSequences as *mut ::core::ffi::c_void);
    }
    if !(*reads).tSeqMem.is_null() {
        free((*reads).tSeqMem as *mut ::core::ffi::c_void);
    }
    if !(*reads).labels.is_null() {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).labels.offset(index as isize) as *mut ::core::ffi::c_void);
            index += 1;
        }
    }
    if !(*reads).confidenceScores.is_null() {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).confidenceScores.offset(index as isize) as *mut ::core::ffi::c_void);
            index += 1;
        }
    }
    if !(*reads).kmerProbabilities.is_null() {
        index = 0 as ::core::ffi::c_int as IDnum;
        while index < (*reads).readCount {
            free(*(*reads).kmerProbabilities.offset(index as isize) as *mut ::core::ffi::c_void);
            index += 1;
        }
    }
    free((*reads).labels as *mut ::core::ffi::c_void);
    free((*reads).confidenceScores as *mut ::core::ffi::c_void);
    free((*reads).kmerProbabilities as *mut ::core::ffi::c_void);
    free((*reads).mateReads as *mut ::core::ffi::c_void);
    free((*reads).categories as *mut ::core::ffi::c_void);
    free((*reads).secondInPair as *mut ::core::ffi::c_void);
    free(reads as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn getSequenceLengths(
    mut reads: *mut ReadSet,
    mut wordLength: ::core::ffi::c_int,
) -> *mut ShortLength {
    let mut lengths: *mut ShortLength = callocOrExit3(
        (*reads).readCount as size_t,
        ::core::mem::size_of::<ShortLength>() as size_t,
        b"ShortLength\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ShortLength;
    let mut index: IDnum = 0;
    let mut lengthOffset: ::core::ffi::c_int = wordLength - 1 as ::core::ffi::c_int;
    index = 0 as ::core::ffi::c_int as IDnum;
    while index < (*reads).readCount {
        *lengths.offset(index as isize) =
            (getLength(getTightStringInArray((*reads).tSequences, index)) - lengthOffset as IDnum)
                as ShortLength;
        index += 1;
    }
    return lengths;
}

pub const SHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__;

pub use crate::src::kmer_h::MAXKMERLENGTH;

pub use crate::src::globals::CATEGORIES;

pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;

#[path = "kseq.rs"]
mod kseq;
use kseq::*;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphStats::mask_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::recycleBin::recycleBin_st;
