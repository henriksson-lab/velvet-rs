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
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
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
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn perror(__s: *const ::core::ffi::c_char);
    fn __uflow(_: *mut FILE) -> ::core::ffi::c_int;
    fn __overflow(_: *mut FILE, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    fn newReadSet() -> *mut ReadSet;
    fn destroyRecycleBin(recycle_bin: *mut RecycleBin);
    fn computeSecondInPair(reads: *mut ReadSet);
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
    fn exitErrorf(
        exitStatus: ::core::ffi::c_int,
        showErrno: boolean,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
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
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub use crate::src::globals::boolean;
pub use crate::src::globals::Category;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::Probability;
pub use crate::src::globals::Quality;
pub use crate::src::globals::ShortLength;

pub type Codon = ::core::ffi::c_uchar;
pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;
pub type SequencesReader = sequencesReader_st;

pub type Mask = mask_st;
pub type RecycleBin = recycleBin_st;

pub type RefInfo = refInfo_st;

pub type RefInfoList = refInfoList_st;

pub type SequencesWriter = sequencesWriter_st;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REFERENCE: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * CATEGORIES + 2 as ::core::ffi::c_int;
pub const USF_READ_BUF_SIZE: ::core::ffi::c_int =
    64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const WRITE_BUF_SHFT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const WRITE_BUF_SIZE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << WRITE_BUF_SHFT;
pub const WRITE_BUF_MASK: ::core::ffi::c_int = WRITE_BUF_SIZE - 1 as ::core::ffi::c_int;
pub const SHORT_NUCL_LENGTH: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn openCnySeqForRead(
    mut fileName: *const ::core::ffi::c_char,
    mut seqFileHeader: *mut CnyUnifiedSeqFileHeader,
) -> *mut FILE {
    let mut pFile: *mut FILE = ::core::ptr::null_mut::<FILE>();
    pFile = fopen(fileName, b"rb\0" as *const u8 as *const ::core::ffi::c_char);
    if pFile.is_null() {
        velvetLog(
            b"Unable to open %s for reading\n\0" as *const u8 as *const ::core::ffi::c_char,
            fileName,
        );
        return ::core::ptr::null_mut::<FILE>();
    }
    if fread(
        seqFileHeader as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<CnyUnifiedSeqFileHeader>() as size_t,
        1 as size_t,
        pFile,
    ) != 1 as ::core::ffi::c_ulong
    {
        velvetLog(
            b"Unable to read file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            fileName,
        );
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if strncmp(
        &raw mut (*seqFileHeader).m_magic as *mut ::core::ffi::c_char,
        b"CSQ0\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
    ) != 0 as ::core::ffi::c_int
    {
        velvetLog(
            b"Unknown format for file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            fileName,
        );
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if (*seqFileHeader).m_bFileWriteCompleted as ::core::ffi::c_int == false_0 {
        velvetLog(
            b"Corrupted file, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            fileName,
        );
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if (*seqFileHeader).m_numCategories as ::core::ffi::c_int > CATEGORIES {
        velvetLog(
            b"File %s has %d categories, please rebuild velvet to match\n\0" as *const u8
                as *const ::core::ffi::c_char,
            fileName,
            (*seqFileHeader).m_numCategories as ::core::ffi::c_int,
        );
        fclose(pFile);
        return ::core::ptr::null_mut::<FILE>();
    }
    if ((*seqFileHeader).m_bColor != 0) != cfg!(feature = "color") {
        velvetLog(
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
unsafe extern "C" fn refillCnySeqReadBuffer(mut seqReadInfo: *mut SequencesReader) -> boolean {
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
        (*seqReadInfo).m_pReadBuffer as *mut ::core::ffi::c_void,
        readLen as uint32_t as size_t,
        1 as size_t,
        (*seqReadInfo).m_pFile,
    ) != 1 as ::core::ffi::c_ulong
    {
        velvetLog(b"Unable to read file\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_pReadBufEnd = (*seqReadInfo).m_pReadBuffer.offset(readLen as isize);
    (*seqReadInfo).m_readBufPos = ((*seqReadInfo).m_readBufPos as ::core::ffi::c_ulong)
        .wrapping_add(readLen as ::core::ffi::c_ulong) as uint64_t
        as uint64_t;
    if (*seqReadInfo).m_pNextReadPtr >= (*seqReadInfo).m_pReadBufEnd {
        (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo)
            .m_pNextReadPtr
            .offset(-(USF_READ_BUF_SIZE as isize));
    }
    return true_0 as boolean;
}
unsafe extern "C" fn readCnySeqUint8(mut seqReadInfo: *mut SequencesReader) -> int32_t {
    if (*seqReadInfo).m_pCurrentReadPtr == (*seqReadInfo).m_pReadBufEnd
        && refillCnySeqReadBuffer(seqReadInfo) == 0
    {
        return -(1 as int32_t);
    }
    let fresh7 = (*seqReadInfo).m_pCurrentReadPtr;
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pCurrentReadPtr.offset(1);
    return *fresh7 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn readCnySeqUint32(mut seqReadInfo: *mut SequencesReader) -> uint32_t {
    let mut data: uint32_t = 0;
    data = 0 as uint32_t;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        data = (data as ::core::ffi::c_uint
            | (readCnySeqUint8(seqReadInfo) << i * 8 as ::core::ffi::c_int) as ::core::ffi::c_uint)
            as uint32_t;
        i += 1 as ::core::ffi::c_int;
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn advanceCnySeqCurrentRead(
    mut seqReadInfo: *mut SequencesReader,
) -> boolean {
    let mut finalNuclOffset: uint32_t = 1 as uint32_t;
    if (*seqReadInfo).m_bIsRef != 0 {
        finalNuclOffset = (finalNuclOffset as ::core::ffi::c_ulong)
            .wrapping_add(::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong)
            as uint32_t as uint32_t;
        finalNuclOffset = (finalNuclOffset as ::core::ffi::c_ulong).wrapping_add(
            (::core::mem::size_of::<RefInfo>() as usize)
                .wrapping_mul((*seqReadInfo).m_refCnt as usize) as ::core::ffi::c_ulong,
        ) as uint32_t as uint32_t;
    }
    if (*seqReadInfo).m_currentReadLength & 3 as uint64_t != 0 as uint64_t
        && (*seqReadInfo)
            .m_pNextReadPtr
            .offset(-(finalNuclOffset as isize))
            >= (*seqReadInfo).m_pReadBuffer
    {
        let mut mask: uint8_t = ((0xff as ::core::ffi::c_int)
            << ((*seqReadInfo).m_currentReadLength & 3 as uint64_t).wrapping_mul(2 as uint64_t))
            as uint8_t;
        if *(*seqReadInfo)
            .m_pNextReadPtr
            .offset(-(finalNuclOffset as isize)) as ::core::ffi::c_int
            & mask as ::core::ffi::c_int
            != 0xaa as ::core::ffi::c_int & mask as ::core::ffi::c_int
        {
            velvetLog(
                b"Cny seq consistency check failed in advance\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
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
                (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo).m_pCurrentReadPtr.offset(
                    ((*seqReadInfo)
                        .m_currentReadLength
                        .wrapping_add(3 as uint64_t)
                        >> 2 as ::core::ffi::c_int) as isize,
                );
            }
            128 => {
                (*seqReadInfo).m_currentReadLength = readCnySeqUint32(seqReadInfo) as uint64_t;
                (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo).m_pCurrentReadPtr.offset(
                    ((*seqReadInfo)
                        .m_currentReadLength
                        .wrapping_add(3 as uint64_t)
                        >> 2 as ::core::ffi::c_int) as isize,
                );
                if code & 0x20 as int32_t != 0 {
                    (*seqReadInfo).m_bIsRef = true_0 as boolean;
                    (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo)
                        .m_pNextReadPtr
                        .offset(::core::mem::size_of::<uint32_t>() as usize as isize);
                }
            }
            192 => {
                if code == EOF as int32_t {
                    return false_0 as boolean;
                }
                (*seqReadInfo).m_currCategory = readCnySeqUint32(seqReadInfo) as Category;
                if ((*seqReadInfo).m_currCategory as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
                    || (*seqReadInfo).m_currCategory as ::core::ffi::c_int > REFERENCE
                {
                    velvetLog(
                        b"Illegal category %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*seqReadInfo).m_currCategory as int32_t,
                    );
                    exit(1 as ::core::ffi::c_int);
                }
                continue;
            }
            _ => {}
        }
        if (*seqReadInfo).m_currentReadLength > (*seqReadInfo).m_maxSeqLen
            || (*seqReadInfo).m_currentReadLength < (*seqReadInfo).m_minSeqLen
        {
            velvetLog(
                b"Cny seq consistency check failed, len mismatch\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            crate::src::globals::exit_debug(1 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    }
}
#[no_mangle]
pub unsafe extern "C" fn resetCnySeqCurrentRead(mut seqReadInfo: *mut SequencesReader) {
    (*seqReadInfo).m_pReadBufEnd = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_pNextReadPtr = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_pCurrentReadPtr = (*seqReadInfo).m_pReadBuffer;
    (*seqReadInfo).m_currentReadLength = 0 as uint64_t;
    (*seqReadInfo).m_readBufPos = 0 as uint64_t;
    if fseek(
        (*seqReadInfo).m_pFile,
        ::core::mem::size_of::<CnyUnifiedSeqFileHeader>() as ::core::ffi::c_long,
        SEEK_SET,
    ) < 0 as ::core::ffi::c_int
    {
        perror(b"Unable to seek\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    advanceCnySeqCurrentRead(seqReadInfo);
}
#[no_mangle]
pub unsafe extern "C" fn getCnySeqNucl(
    mut seqReadInfo: *mut SequencesReader,
    mut sequence: *mut uint8_t,
) {
    let mut nuclIdx: uint32_t = 0;
    nuclIdx = 0 as uint32_t;
    while (nuclIdx as uint64_t) < (*seqReadInfo).m_currentReadLength {
        *sequence.offset(nuclIdx.wrapping_div(4 as uint32_t) as isize) =
            readCnySeqUint8(seqReadInfo) as uint8_t;
        nuclIdx = (nuclIdx as ::core::ffi::c_uint).wrapping_add(4 as ::core::ffi::c_uint)
            as uint32_t as uint32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn importCnyReadSet(mut filename: *mut ::core::ffi::c_char) -> *mut ReadSet {
    let mut sequenceCount: IDnum = 0;
    let mut sequenceIndex: IDnum = 0;
    let mut reads: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut tmp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut totalLength: Coordinate = 0 as Coordinate;
    let mut arrayLength: ::core::ffi::c_int = 0;
    let mut seqReadInfo: SequencesReader = SequencesReader {
        m_seqFilename: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        m_pFile: ::core::ptr::null_mut::<FILE>(),
        m_sequences: ::core::ptr::null_mut::<ReadSet>(),
        m_bIsBinary: 0,
        m_namesFilename: ::core::ptr::null_mut::<::core::ffi::c_char>(),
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
        m_ppCurrString: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    };
    memset(
        &raw mut seqReadInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<SequencesReader>() as size_t,
    );
    seqReadInfo.m_pFile = openCnySeqForRead(filename, &raw mut seqReadInfo.m_unifiedSeqFileHeader);
    seqReadInfo.m_numCategories = seqReadInfo.m_unifiedSeqFileHeader.m_numCategories;
    seqReadInfo.m_minSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_minSeqLen;
    seqReadInfo.m_maxSeqLen = seqReadInfo.m_unifiedSeqFileHeader.m_maxSeqLen;
    seqReadInfo.m_bIsRef = false_0 as boolean;
    if !seqReadInfo.m_pFile.is_null() {
        velvetLog(
            b"Reading CNY read set file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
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
    seqReadInfo.m_pReadBuffer = mallocOrExit3(
        (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<uint8_t>() as size_t,
        b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut uint8_t;
    seqReadInfo.m_pReadBufEnd = ::core::ptr::null_mut::<uint8_t>();
    seqReadInfo.m_pCurrentReadPtr = seqReadInfo.m_pReadBufEnd;
    reads = newReadSet();
    resetCnySeqCurrentRead(&raw mut seqReadInfo);
    sequenceCount = seqReadInfo.m_unifiedSeqFileHeader.m_sequenceCnt as IDnum;
    velvetLog(
        b"%li sequences found\n\0" as *const u8 as *const ::core::ffi::c_char,
        sequenceCount as ::core::ffi::c_long,
    );
    (*reads).readCount = sequenceCount;
    if (*reads).readCount == 0 as IDnum {
        (*reads).sequences = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
        (*reads).categories = ::core::ptr::null_mut::<Category>();
        free(seqReadInfo.m_pReadBuffer as *mut ::core::ffi::c_void);
        return reads;
    }
    (*reads).sequences = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    (*reads).categories = callocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<Category>() as size_t,
        b"Category\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Category;
    (*reads).tSequences = mallocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<TightString>() as size_t,
        b"TightString\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut TightString;
    (*reads).tSeqMem = callocOrExit3(
        seqReadInfo.m_unifiedSeqFileHeader.m_seqNuclStoreSize as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    tmp = (*reads).tSeqMem as *mut uint8_t;
    let mut arrayEnd: *mut uint8_t =
        tmp.offset(seqReadInfo.m_unifiedSeqFileHeader.m_seqNuclStoreSize as isize);
    sequenceIndex = 0 as ::core::ffi::c_int as IDnum;
    while sequenceIndex < sequenceCount {
        *(*reads).categories.offset(sequenceIndex as isize) = seqReadInfo.m_currCategory;
        if ::core::mem::size_of::<ShortLength>() as usize
            == ::core::mem::size_of::<int16_t>() as usize
            && seqReadInfo.m_currentReadLength > SHRT_MAX as uint64_t
        {
            velvetLog(
                b"Read %li of length %lli, longer than limit %i\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                sequenceIndex as ::core::ffi::c_long + 1 as ::core::ffi::c_long,
                seqReadInfo.m_currentReadLength as ::core::ffi::c_longlong,
                SHRT_MAX,
            );
            velvetLog(
                b"You should recompile Velvet with the LONGSEQUENCES option.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(1 as ::core::ffi::c_int);
        }
        (*(*reads).tSequences.offset(sequenceIndex as isize)).length =
            seqReadInfo.m_currentReadLength as IDnum;
        arrayLength = (((*(*reads).tSequences.offset(sequenceIndex as isize)).length + 3 as IDnum)
            / 4 as IDnum) as ::core::ffi::c_int;
        if tmp.offset(arrayLength as isize) > arrayEnd {
            velvetLog(
                b"array location 0x%lx for seq %ld beyond end 0x%lx\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                tmp as uint64_t,
                sequenceIndex as uint64_t,
                arrayEnd as uint64_t,
            );
            exit(1 as ::core::ffi::c_int);
        }
        totalLength =
            (totalLength as ::core::ffi::c_long + arrayLength as ::core::ffi::c_long) as Coordinate;
        (*(*reads).tSequences.offset(sequenceIndex as isize)).sequence = tmp as *mut Codon;
        getCnySeqNucl(&raw mut seqReadInfo, tmp);
        if seqReadInfo.m_bIsRef != 0 {
            seqReadInfo.m_refCnt = readCnySeqUint32(&raw mut seqReadInfo);
            seqReadInfo.m_pNextReadPtr = seqReadInfo.m_pNextReadPtr.offset(
                (::core::mem::size_of::<RefInfo>() as usize)
                    .wrapping_mul(seqReadInfo.m_refCnt as usize) as isize,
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
        if sequenceIndex < sequenceCount {
            advanceCnySeqCurrentRead(&raw mut seqReadInfo);
        }
        sequenceIndex = (sequenceIndex as IDnum + 1 as IDnum) as IDnum;
    }
    fclose(seqReadInfo.m_pFile);
    computeSecondInPair(reads);
    free(seqReadInfo.m_pReadBuffer as *mut ::core::ffi::c_void);
    velvetLog(b"Done\n\0" as *const u8 as *const ::core::ffi::c_char);
    return reads;
}
pub const ADENINE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CYTOSINE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GUANINE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const THYMINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
unsafe extern "C" fn cnySeqHostBufferFull(mut seqWriteInfo: *mut SequencesWriter) {
    match (*seqWriteInfo).m_hostBuffersInUse {
        1 => {
            (*seqWriteInfo).m_pHostBufPtr =
                (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo)
                .m_pHostBufPtr
                .offset(WRITE_BUF_SIZE as isize);
            (*seqWriteInfo).m_hostBufferFilePos[1 as ::core::ffi::c_int as usize] = (*seqWriteInfo)
                .m_hostBufferFilePos[0 as ::core::ffi::c_int as usize]
                + WRITE_BUF_SIZE as int64_t;
            (*seqWriteInfo).m_hostBuffersInUse = 2 as uint32_t;
        }
        2 => {
            (*seqWriteInfo).m_pHostBufPtr =
                (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo)
                .m_pHostBufPtr
                .offset(WRITE_BUF_SIZE as isize);
            (*seqWriteInfo).m_hostBufferFilePos[2 as ::core::ffi::c_int as usize] = (*seqWriteInfo)
                .m_hostBufferFilePos[1 as ::core::ffi::c_int as usize]
                + WRITE_BUF_SIZE as int64_t;
            (*seqWriteInfo).m_hostBuffersInUse = 3 as uint32_t;
        }
        3 => {
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[2 as ::core::ffi::c_int as usize],
                SEEK_SET,
            ) < 0 as ::core::ffi::c_int
            {
                velvetLog(
                    b"Unable to seek in CnyUnifiedSeq\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize]
                    as *const ::core::ffi::c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1 as ::core::ffi::c_ulong
            {
                velvetLog(
                    b"Unable to write CnyUnifiedSeq\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            (*seqWriteInfo).m_pHostBufPtr =
                (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo)
                .m_pHostBufPtr
                .offset(WRITE_BUF_SIZE as isize);
            (*seqWriteInfo).m_hostBufferFilePos[2 as ::core::ffi::c_int as usize] = (*seqWriteInfo)
                .m_hostBufferFilePos[2 as ::core::ffi::c_int as usize]
                + WRITE_BUF_SIZE as int64_t;
        }
        _ => {
            velvetLog(
                b"Unknown CnySeq host buffer state %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*seqWriteInfo).m_hostBuffersInUse,
            );
            exit(1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn moveCnySeqNucleotides(mut seqWriteInfo: *mut SequencesWriter) {
    let mut bufIdx: uint64_t = (if (*seqWriteInfo).m_hostBuffersInUse == 2 as uint32_t {
        (*seqWriteInfo)
            .m_pHostBufPtr
            .offset_from((*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize])
            as ::core::ffi::c_long
            + WRITE_BUF_SIZE as ::core::ffi::c_long
    } else {
        (*seqWriteInfo)
            .m_pHostBufPtr
            .offset_from((*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize])
            as ::core::ffi::c_long
    }) as uint64_t;
    if bufIdx.wrapping_add(4 as uint64_t) > (2 as ::core::ffi::c_int * WRITE_BUF_SIZE) as uint64_t {
        velvetLog(
            b"CnySeq bufIdx %ld too large\n\0" as *const u8 as *const ::core::ffi::c_char,
            bufIdx,
        );
        exit(1 as ::core::ffi::c_int);
    }
    if bufIdx.wrapping_add(4 as uint64_t) >= WRITE_BUF_SIZE as uint64_t {
        (*seqWriteInfo).m_pHostBufPtr =
            (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize].offset(
                bufIdx
                    .wrapping_add(4 as uint64_t)
                    .wrapping_sub(WRITE_BUF_SIZE as uint64_t) as isize,
            );
        (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo).m_pWriteBuffer
            [1 as ::core::ffi::c_int as usize]
            .offset(WRITE_BUF_SIZE as isize);
        (*seqWriteInfo).m_hostBufferFilePos[1 as ::core::ffi::c_int as usize] = (*seqWriteInfo)
            .m_hostBufferFilePos[0 as ::core::ffi::c_int as usize]
            + WRITE_BUF_SIZE as int64_t;
        (*seqWriteInfo).m_hostBuffersInUse = 2 as uint32_t;
    } else {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo)
            .m_pHostBufPtr
            .offset(4 as ::core::ffi::c_int as isize);
    }
    (*seqWriteInfo).m_insertCurrentIndex =
        ((*seqWriteInfo).m_insertCurrentIndex as ::core::ffi::c_ulong)
            .wrapping_add(16 as ::core::ffi::c_ulong) as uint64_t as uint64_t;
    let mut cnt: uint64_t = 0;
    cnt = (*seqWriteInfo).m_insertLength.wrapping_add(3 as uint64_t) >> 2 as ::core::ffi::c_int;
    while cnt > 0 as uint64_t {
        *(*seqWriteInfo).m_pWriteBuffer
            [(bufIdx.wrapping_add(4 as uint64_t) >> WRITE_BUF_SHFT) as usize]
            .offset((bufIdx.wrapping_add(4 as uint64_t) & WRITE_BUF_MASK as uint64_t) as isize) =
            *(*seqWriteInfo).m_pWriteBuffer[(bufIdx >> WRITE_BUF_SHFT) as usize]
                .offset((bufIdx & WRITE_BUF_MASK as uint64_t) as isize);
        bufIdx = (bufIdx as ::core::ffi::c_ulong).wrapping_sub(1 as ::core::ffi::c_ulong)
            as uint64_t as uint64_t;
        cnt = (cnt as ::core::ffi::c_ulong).wrapping_sub(1 as ::core::ffi::c_ulong) as uint64_t
            as uint64_t;
    }
}
unsafe extern "C" fn writeCnySeqNucleotide(
    mut nucleotide: uint8_t,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    if (*seqWriteInfo).m_insertLength == (SHORT_NUCL_LENGTH - 1 as ::core::ffi::c_int) as uint64_t {
        moveCnySeqNucleotides(seqWriteInfo);
    }
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t == 0 as uint64_t {
        *(*seqWriteInfo).m_pHostBufPtr = 0 as uint8_t;
    }
    *(*seqWriteInfo).m_pHostBufPtr = (*(*seqWriteInfo).m_pHostBufPtr as ::core::ffi::c_int
        | (nucleotide as ::core::ffi::c_int)
            << ((*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t).wrapping_mul(2 as uint64_t))
        as uint8_t;
    (*seqWriteInfo).m_insertLength = ((*seqWriteInfo).m_insertLength as ::core::ffi::c_ulong)
        .wrapping_add(1 as ::core::ffi::c_ulong) as uint64_t
        as uint64_t;
    (*seqWriteInfo).m_insertCurrentIndex =
        ((*seqWriteInfo).m_insertCurrentIndex as ::core::ffi::c_ulong)
            .wrapping_add(1 as ::core::ffi::c_ulong) as uint64_t as uint64_t;
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t == 0 as uint64_t {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo)
            .m_pHostBufPtr
            .offset(1 as ::core::ffi::c_int as isize);
        if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
            cnySeqHostBufferFull(seqWriteInfo);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnySeqInsertNucleotideString(
    mut pReadBuf: *const ::core::ffi::c_char,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut nucleotide: uint8_t = 0;
    static mut bInit: boolean = false_0 as boolean;
    static mut charMap: [uint8_t; 256] = [0; 256];
    if bInit == 0 {
        bInit = true_0 as boolean;
        memset(
            &raw mut charMap as *mut uint8_t as *mut ::core::ffi::c_void,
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
        nucleotide = charMap[*pReadBuf as ::core::ffi::c_int as usize];
        if (nucleotide as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
            writeCnySeqNucleotide(nucleotide, seqWriteInfo);
            pReadBuf = pReadBuf.offset(1 as ::core::ffi::c_int as isize);
        } else if nucleotide as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
            return;
        } else {
            velvetLog(
                b"CnySeq unexpected char %c (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                *pReadBuf as ::core::ffi::c_int,
                *pReadBuf as ::core::ffi::c_int,
            );
            exit(1 as ::core::ffi::c_int);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn openCnySeqForWrite(
    mut unifiedSeqFileName: *const ::core::ffi::c_char,
) -> *mut SequencesWriter {
    let mut seqWriteInfo: *mut SequencesWriter = callocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<SequencesWriter>() as size_t,
        b"SequencesWriter\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut SequencesWriter;
    (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize] =
        ::core::ptr::null_mut::<uint8_t>();
    (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize] =
        ::core::ptr::null_mut::<uint8_t>();
    (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize] =
        ::core::ptr::null_mut::<uint8_t>();
    let mut seqNamesFileName: [::core::ffi::c_char; 5000] = [0; 5000];
    strcpy(
        &raw mut seqNamesFileName as *mut ::core::ffi::c_char,
        unifiedSeqFileName,
    );
    strcat(
        &raw mut seqNamesFileName as *mut ::core::ffi::c_char,
        b".names\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_bColor = cfg!(feature = "color") as boolean;
    (*seqWriteInfo).m_pFile = fopen(
        unifiedSeqFileName,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (*seqWriteInfo).m_pFile.is_null() {
        velvetLog(
            b"Unable to open %s for writing\n\0" as *const u8 as *const ::core::ffi::c_char,
            unifiedSeqFileName,
        );
        exit(1 as ::core::ffi::c_int);
    }
    (*seqWriteInfo).m_nameFile = fopen(
        &raw mut seqNamesFileName as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (*seqWriteInfo).m_nameFile.is_null() {
        velvetLog(
            b"Unable to open %s for writing\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut seqNamesFileName as *mut ::core::ffi::c_char,
        );
        exit(1 as ::core::ffi::c_int);
    }
    memcpy(
        &raw mut (*seqWriteInfo).m_unifiedSeqFileHeader.m_magic as *mut ::core::ffi::c_void,
        b"CSQ0\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    );
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_timeStamp =
        time(::core::ptr::null_mut::<time_t>()) as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_bFileWriteCompleted = false_0 as boolean;
    if fwrite(
        &raw mut (*seqWriteInfo).m_unifiedSeqFileHeader as *const ::core::ffi::c_void,
        ::core::mem::size_of::<CnyUnifiedSeqFileHeader>() as size_t,
        1 as size_t,
        (*seqWriteInfo).m_pFile,
    ) != 1 as ::core::ffi::c_ulong
    {
        velvetLog(
            b"Unable to write file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            unifiedSeqFileName,
        );
        exit(1 as ::core::ffi::c_int);
    }
    (*seqWriteInfo).m_insertCurrentIndex = 0 as uint64_t;
    (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize] = mallocOrExit3(
        ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<uint8_t>() as size_t,
        b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut uint8_t;
    (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize] = mallocOrExit3(
        ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<uint8_t>() as size_t,
        b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut uint8_t;
    (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize] = mallocOrExit3(
        ((1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as size_t,
        ::core::mem::size_of::<uint8_t>() as size_t,
        b"uint8_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut uint8_t;
    (*seqWriteInfo).m_hostBufferFilePos[0 as ::core::ffi::c_int as usize] =
        ::core::mem::size_of::<CnyUnifiedSeqFileHeader>() as int64_t;
    (*seqWriteInfo).m_pHostBufPtr =
        (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize];
    (*seqWriteInfo).m_pHostBufPtrMax = (*seqWriteInfo).m_pWriteBuffer
        [0 as ::core::ffi::c_int as usize]
        .offset(WRITE_BUF_SIZE as isize);
    (*seqWriteInfo).m_hostBuffersInUse = 1 as uint32_t;
    (*seqWriteInfo).m_fileSegmentWriteIdx = 0 as uint32_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_sequenceCnt = 0 as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_minSeqLen =
        !(0 as ::core::ffi::c_longlong) as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_maxSeqLen = 0 as uint64_t;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_totalSeqLen = 0 as uint64_t;
    return seqWriteInfo;
}
unsafe extern "C" fn alignCnySeqToNextByteBoundary(mut seqWriteInfo: *mut SequencesWriter) {
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t != 0 as uint64_t {
        (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo)
            .m_pHostBufPtr
            .offset(1 as ::core::ffi::c_int as isize);
    }
    (*seqWriteInfo).m_insertCurrentIndex =
        ((*seqWriteInfo)
            .m_insertCurrentIndex
            .wrapping_add(3 as uint64_t) as ::core::ffi::c_ulonglong
            & !(0x3 as ::core::ffi::c_longlong) as ::core::ffi::c_ulonglong) as uint64_t;
    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
        cnySeqHostBufferFull(seqWriteInfo);
    }
}
unsafe extern "C" fn writeCnySeqUint8(mut uint8: uint8_t, mut seqWriteInfo: *mut SequencesWriter) {
    let fresh8 = (*seqWriteInfo).m_pHostBufPtr;
    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
    *fresh8 = uint8;
    (*seqWriteInfo).m_insertCurrentIndex =
        ((*seqWriteInfo).m_insertCurrentIndex as ::core::ffi::c_ulong)
            .wrapping_add(4 as ::core::ffi::c_ulong) as uint64_t as uint64_t;
    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
        cnySeqHostBufferFull(seqWriteInfo);
    }
}
unsafe extern "C" fn writeCnySeqUint32(
    mut uint32: uint32_t,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        writeCnySeqUint8(
            (uint32 >> i * 8 as ::core::ffi::c_int) as uint8_t,
            seqWriteInfo,
        );
        i += 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn inputCnySeqFileStart(
    mut category: Category,
    mut seqWriteInfo: *mut SequencesWriter,
) {
    if category as ::core::ffi::c_int > REFERENCE {
        velvetLog(
            b"Found category %d beyond max of %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            category as ::core::ffi::c_int,
            REFERENCE,
        );
        exit(1 as ::core::ffi::c_int);
    }
    alignCnySeqToNextByteBoundary(seqWriteInfo);
    writeCnySeqUint8(0xc0 as uint8_t, seqWriteInfo);
    writeCnySeqUint32(category as uint32_t, seqWriteInfo);
}
#[no_mangle]
pub unsafe extern "C" fn cnySeqInsertStart(mut seqWriteInfo: *mut SequencesWriter) {
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_sequenceCnt =
        ((*seqWriteInfo).m_unifiedSeqFileHeader.m_sequenceCnt as ::core::ffi::c_ulong)
            .wrapping_add(1 as ::core::ffi::c_ulong) as uint64_t as uint64_t;
    alignCnySeqToNextByteBoundary(seqWriteInfo);
    (*seqWriteInfo).m_insertLength = 0 as uint64_t;
    (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostBufPtr;
    (*seqWriteInfo).m_pHostLengthBufPtrMax = (*seqWriteInfo).m_pHostBufPtrMax;
    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo)
        .m_pHostBufPtr
        .offset(1 as ::core::ffi::c_int as isize);
    (*seqWriteInfo).m_insertLengthIndex =
        (*seqWriteInfo).m_insertCurrentIndex >> 2 as ::core::ffi::c_int;
    (*seqWriteInfo).m_insertCurrentIndex =
        ((*seqWriteInfo).m_insertCurrentIndex as ::core::ffi::c_ulong)
            .wrapping_add(4 as ::core::ffi::c_ulong) as uint64_t as uint64_t;
    (*seqWriteInfo).m_insertStartIndex = (*seqWriteInfo).m_insertCurrentIndex;
    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
        cnySeqHostBufferFull(seqWriteInfo);
    }
    (*seqWriteInfo).m_position = 0 as Coordinate;
    (*seqWriteInfo).m_openMask = false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn cnySeqInsertSequenceName(
    mut name: *const ::core::ffi::c_char,
    mut readID: IDnum,
    mut seqWriteInfo: *mut SequencesWriter,
    mut cat: Category,
) {
    if fprintf(
        (*seqWriteInfo).m_nameFile,
        b"%s\t%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        readID as ::core::ffi::c_long,
        cat as ::core::ffi::c_long,
    ) < 0 as ::core::ffi::c_int
    {
        velvetLog(b"Unable to write in name file\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnySeqInsertReferenceMask(
    mut seqWriteInfo: *mut SequencesWriter,
    mut referenceMask: *mut Mask,
) {
    let mut tmp: *mut Mask = ::core::ptr::null_mut::<Mask>();
    tmp = referenceMask;
    while !tmp.is_null() {
        if fprintf(
            (*seqWriteInfo).m_nameFile,
            b"%li\t%li\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*tmp).start as ::core::ffi::c_long,
            (*tmp).finish as ::core::ffi::c_long,
        ) < 0 as ::core::ffi::c_int
        {
            velvetLog(
                b"Unable to write ref in name file\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(1 as ::core::ffi::c_int);
        }
        tmp = (*tmp).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnySeqInsertEnd(mut seqWriteInfo: *mut SequencesWriter) {
    let mut tmp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    if (*seqWriteInfo).m_insertCurrentIndex & 0x3 as uint64_t != 0 as uint64_t {
        *(*seqWriteInfo).m_pHostBufPtr = (*(*seqWriteInfo).m_pHostBufPtr as ::core::ffi::c_int
            | (0xaa as ::core::ffi::c_int)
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
        ((*seqWriteInfo).m_unifiedSeqFileHeader.m_totalSeqLen as ::core::ffi::c_ulong)
            .wrapping_add((*seqWriteInfo).m_insertLength as ::core::ffi::c_ulong)
            as uint64_t as uint64_t;
    if (*seqWriteInfo).m_insertLength >= SHORT_NUCL_LENGTH as uint64_t
        || (*seqWriteInfo).m_bIsRef as ::core::ffi::c_int != 0
    {
        if (*seqWriteInfo).m_bIsRef != 0 {
            alignCnySeqToNextByteBoundary(seqWriteInfo);
            if (*seqWriteInfo).m_insertLength < SHORT_NUCL_LENGTH as uint64_t {
                (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo)
                    .m_pHostBufPtr
                    .offset(-(1 as ::core::ffi::c_int as isize));
                moveCnySeqNucleotides(seqWriteInfo);
                (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo)
                    .m_pHostBufPtr
                    .offset(1 as ::core::ffi::c_int as isize);
            }
            let mut idx: ::core::ffi::c_int = 0;
            idx = 0 as ::core::ffi::c_int;
            while idx < 4 as ::core::ffi::c_int {
                if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
                    cnySeqHostBufferFull(seqWriteInfo);
                }
                let fresh9 = (*seqWriteInfo).m_pHostBufPtr;
                (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
                *fresh9 = ((*seqWriteInfo).m_refCnt >> idx * 8 as ::core::ffi::c_int
                    & 0xff as uint32_t) as uint8_t;
                (*seqWriteInfo).m_insertCurrentIndex = ((*seqWriteInfo).m_insertCurrentIndex
                    as ::core::ffi::c_ulong)
                    .wrapping_add(4 as ::core::ffi::c_ulong)
                    as uint64_t as uint64_t;
                idx += 1 as ::core::ffi::c_int;
            }
            let mut refIdx: ::core::ffi::c_int = 0;
            let mut refElem: *mut RefInfoList = (*seqWriteInfo).m_refInfoHead;
            let mut prev: *mut RefInfoList = ::core::ptr::null_mut::<RefInfoList>();
            refIdx = 0 as ::core::ffi::c_int;
            while (refIdx as uint32_t) < (*seqWriteInfo).m_refCnt {
                if refElem.is_null() {
                    velvetLog(
                        b"reference but element %d NULL\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        refIdx,
                    );
                    exit(1 as ::core::ffi::c_int);
                }
                alignCnySeqToNextByteBoundary(seqWriteInfo);
                idx = 0 as ::core::ffi::c_int;
                while idx < 4 as ::core::ffi::c_int {
                    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
                        cnySeqHostBufferFull(seqWriteInfo);
                    }
                    let fresh10 = (*seqWriteInfo).m_pHostBufPtr;
                    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
                    *fresh10 = ((*refElem).m_elem.m_referenceID >> idx * 8 as ::core::ffi::c_int
                        & 0xff as int32_t) as uint8_t;
                    (*seqWriteInfo).m_insertCurrentIndex =
                        ((*seqWriteInfo).m_insertCurrentIndex as ::core::ffi::c_ulong)
                            .wrapping_add(4 as ::core::ffi::c_ulong)
                            as uint64_t as uint64_t;
                    idx += 1 as ::core::ffi::c_int;
                }
                idx = 0 as ::core::ffi::c_int;
                while idx < 4 as ::core::ffi::c_int {
                    if (*seqWriteInfo).m_pHostBufPtr == (*seqWriteInfo).m_pHostBufPtrMax {
                        cnySeqHostBufferFull(seqWriteInfo);
                    }
                    let fresh11 = (*seqWriteInfo).m_pHostBufPtr;
                    (*seqWriteInfo).m_pHostBufPtr = (*seqWriteInfo).m_pHostBufPtr.offset(1);
                    *fresh11 = ((*refElem).m_elem.m_pos >> idx * 8 as ::core::ffi::c_int
                        & 0xff as int32_t) as uint8_t;
                    (*seqWriteInfo).m_insertCurrentIndex =
                        ((*seqWriteInfo).m_insertCurrentIndex as ::core::ffi::c_ulong)
                            .wrapping_add(4 as ::core::ffi::c_ulong)
                            as uint64_t as uint64_t;
                    idx += 1 as ::core::ffi::c_int;
                }
                prev = refElem;
                refElem = (*refElem).next as *mut RefInfoList;
                free(prev as *mut ::core::ffi::c_void);
                refIdx += 1;
            }
            if !refElem.is_null() {
                velvetLog(
                    b"more than %d elements in ref\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*seqWriteInfo).m_refCnt,
                );
                exit(1 as ::core::ffi::c_int);
            }
            (*seqWriteInfo).m_bIsRef = false_0 as boolean;
            (*seqWriteInfo).m_refInfoHead = ::core::ptr::null_mut::<RefInfoList>();
            (*seqWriteInfo).m_refCnt = 0 as uint32_t;
            let fresh12 = (*seqWriteInfo).m_pHostLengthBufPtr;
            (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostLengthBufPtr.offset(1);
            *fresh12 = (0xa0 as uint64_t
                | (*seqWriteInfo).m_insertLength >> 32 as ::core::ffi::c_int & 0x1f as uint64_t)
                as uint8_t;
        } else {
            let fresh13 = (*seqWriteInfo).m_pHostLengthBufPtr;
            (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostLengthBufPtr.offset(1);
            *fresh13 = (0x80 as uint64_t
                | (*seqWriteInfo).m_insertLength >> 32 as ::core::ffi::c_int & 0x1f as uint64_t)
                as uint8_t;
        }
        let mut idx_0: ::core::ffi::c_int = 0;
        idx_0 = 0 as ::core::ffi::c_int;
        while idx_0 < 4 as ::core::ffi::c_int {
            if (*seqWriteInfo).m_pHostLengthBufPtr == (*seqWriteInfo).m_pHostLengthBufPtrMax {
                if (*seqWriteInfo).m_hostBuffersInUse < 2 as uint32_t {
                    velvetLog(
                        b"CnySeq m_hostBuffersInUse %d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*seqWriteInfo).m_hostBuffersInUse,
                    );
                    exit(1 as ::core::ffi::c_int);
                }
                (*seqWriteInfo).m_pHostLengthBufPtr =
                    (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize];
            }
            let fresh14 = (*seqWriteInfo).m_pHostLengthBufPtr;
            (*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_pHostLengthBufPtr.offset(1);
            *fresh14 = ((*seqWriteInfo).m_insertLength >> idx_0 * 8 as ::core::ffi::c_int
                & 0xff as uint64_t) as uint8_t;
            idx_0 += 1 as ::core::ffi::c_int;
        }
    } else {
        *(*seqWriteInfo).m_pHostLengthBufPtr = (*seqWriteInfo).m_insertLength as uint8_t;
    }
    alignCnySeqToNextByteBoundary(seqWriteInfo);
    match (*seqWriteInfo).m_hostBuffersInUse {
        2 => {
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[0 as ::core::ffi::c_int as usize],
                SEEK_SET,
            ) < 0 as ::core::ffi::c_int
            {
                velvetLog(
                    b"Unable to seek in CnyUnifiedSeq\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize]
                    as *const ::core::ffi::c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1 as ::core::ffi::c_ulong
            {
                velvetLog(
                    b"Unable to write CnyUnifiedSeq\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            tmp = (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize] =
                (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize] = tmp;
            (*seqWriteInfo).m_hostBufferFilePos[0 as ::core::ffi::c_int as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[1 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_hostBuffersInUse = 1 as uint32_t;
        }
        3 => {
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[0 as ::core::ffi::c_int as usize],
                SEEK_SET,
            ) < 0 as ::core::ffi::c_int
            {
                velvetLog(
                    b"Unable to seek in CnyUnifiedSeq\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize]
                    as *const ::core::ffi::c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1 as ::core::ffi::c_ulong
            {
                velvetLog(
                    b"Unable to write CnyUnifiedSeq\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            if fseek(
                (*seqWriteInfo).m_pFile,
                (*seqWriteInfo).m_hostBufferFilePos[1 as ::core::ffi::c_int as usize],
                SEEK_SET,
            ) < 0 as ::core::ffi::c_int
            {
                velvetLog(
                    b"Unable to seek in CnyUnifiedSeq\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            if fwrite(
                (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize]
                    as *const ::core::ffi::c_void,
                WRITE_BUF_SIZE as size_t,
                1 as size_t,
                (*seqWriteInfo).m_pFile,
            ) != 1 as ::core::ffi::c_ulong
            {
                velvetLog(
                    b"Unable to write CnyUnifiedSeq\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                exit(1 as ::core::ffi::c_int);
            }
            tmp = (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize] =
                (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize] = tmp;
            (*seqWriteInfo).m_hostBufferFilePos[0 as ::core::ffi::c_int as usize] =
                (*seqWriteInfo).m_hostBufferFilePos[2 as ::core::ffi::c_int as usize];
            (*seqWriteInfo).m_hostBuffersInUse = 1 as uint32_t;
        }
        1 | _ => {}
    }
    if !(*seqWriteInfo).m_referenceMask.is_null() && !(*(*seqWriteInfo).m_referenceMask).is_null() {
        cnySeqInsertReferenceMask(seqWriteInfo, *(*seqWriteInfo).m_referenceMask);
        if !(*seqWriteInfo).m_maskMemory.is_null() {
            destroyRecycleBin((*seqWriteInfo).m_maskMemory);
            (*seqWriteInfo).m_maskMemory = ::core::ptr::null_mut::<RecycleBin>();
        }
        *(*seqWriteInfo).m_referenceMask = ::core::ptr::null_mut::<Mask>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn closeCnySeqForWrite(mut seqWriteInfo: *mut SequencesWriter) {
    if (*seqWriteInfo).m_hostBuffersInUse != 1 as uint32_t {
        velvetLog(
            b"CnySeq host buffers in use %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*seqWriteInfo).m_hostBuffersInUse,
        );
        exit(1 as ::core::ffi::c_int);
    }
    if fseek(
        (*seqWriteInfo).m_pFile,
        (*seqWriteInfo).m_hostBufferFilePos[0 as ::core::ffi::c_int as usize],
        SEEK_SET,
    ) < 0 as ::core::ffi::c_int
    {
        velvetLog(b"Unable to seek CnySeq\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    if fwrite(
        (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize]
            as *const ::core::ffi::c_void,
        (*seqWriteInfo)
            .m_pHostBufPtr
            .offset_from((*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize])
            as ::core::ffi::c_long as uint32_t as size_t,
        1 as size_t,
        (*seqWriteInfo).m_pFile,
    ) != 1 as ::core::ffi::c_ulong
    {
        velvetLog(b"Unable to write CnySeq\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_bFileWriteCompleted = true_0 as boolean;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_seqNuclStoreSize =
        (*seqWriteInfo).m_insertCurrentIndex >> 2 as ::core::ffi::c_int;
    (*seqWriteInfo).m_unifiedSeqFileHeader.m_numCategories = CATEGORIES as Category;
    if fseek((*seqWriteInfo).m_pFile, 0 as ::core::ffi::c_long, SEEK_SET) < 0 as ::core::ffi::c_int
    {
        velvetLog(b"Unable to seek CnySeq\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    if fwrite(
        &raw mut (*seqWriteInfo).m_unifiedSeqFileHeader as *const ::core::ffi::c_void,
        ::core::mem::size_of::<CnyUnifiedSeqFileHeader>() as size_t,
        1 as size_t,
        (*seqWriteInfo).m_pFile,
    ) != 1 as ::core::ffi::c_ulong
    {
        velvetLog(b"Unable to write CnySeq\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    if fclose((*seqWriteInfo).m_pFile) < 0 as ::core::ffi::c_int {
        velvetLog(b"Unable to close CnySeq\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    if fclose((*seqWriteInfo).m_nameFile) < 0 as ::core::ffi::c_int {
        velvetLog(b"Unable to close names file\n\0" as *const u8 as *const ::core::ffi::c_char);
        exit(1 as ::core::ffi::c_int);
    }
    if !(*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize].is_null() {
        free(
            (*seqWriteInfo).m_pWriteBuffer[0 as ::core::ffi::c_int as usize]
                as *mut ::core::ffi::c_void,
        );
    }
    if !(*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize].is_null() {
        free(
            (*seqWriteInfo).m_pWriteBuffer[1 as ::core::ffi::c_int as usize]
                as *mut ::core::ffi::c_void,
        );
    }
    if !(*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize].is_null() {
        free(
            (*seqWriteInfo).m_pWriteBuffer[2 as ::core::ffi::c_int as usize]
                as *mut ::core::ffi::c_void,
        );
    }
}
pub use crate::src::globals::CATEGORIES;
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
pub const SHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__;

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphStats::mask_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::readSet::refInfoList_st;
pub use crate::src::readSet::refInfo_st;
pub use crate::src::readSet::sequencesWriter_st;
pub use crate::src::recycleBin::recycleBin_st;
