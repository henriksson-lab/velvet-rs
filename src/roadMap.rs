// Rust translation of Velvet src/roadMap.c. See LICENSE.txt and CREDITS.txt.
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
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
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
    fn exitErrorf(
        exitStatus: ::core::ffi::c_int,
        showErrno: boolean,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn velvetLog(format: *const ::core::ffi::c_char, ...);
    fn resetWordFilter(wordLength: ::core::ffi::c_int);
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
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub use crate::src::globals::boolean;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::ShortLength;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct annotation_st {
    pub position: ShortLength,
    pub start: positionPtr,
    pub finish: positionPtr,
    pub length: ShortLength,
    pub sequenceID: IDnum,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub union positionPtr {
    pub coord: ShortLength,
    pub nodeID: IDnum,
}
pub type Annotation = annotation_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct roadmap_st {
    pub annotationCount: ShortLength,
}
pub type RoadMap = roadmap_st;

pub type RoadMapArray = roadMapArray_st;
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
#[no_mangle]
pub unsafe extern "C" fn getAnnotationCount(mut rdmap: *mut RoadMap) -> IDnum {
    return (*rdmap).annotationCount as IDnum;
}
#[no_mangle]
pub unsafe extern "C" fn getFinish(mut annot: *mut Annotation) -> Coordinate {
    return (*annot).finish.coord as Coordinate;
}
#[no_mangle]
pub unsafe extern "C" fn getAnnotSequenceID(mut annot: *mut Annotation) -> IDnum {
    return (*annot).sequenceID;
}
#[no_mangle]
pub unsafe extern "C" fn getStart(mut annot: *mut Annotation) -> Coordinate {
    return (*annot).start.coord as Coordinate;
}
#[no_mangle]
pub unsafe extern "C" fn getPosition(mut annot: *mut Annotation) -> Coordinate {
    return (*annot).position as Coordinate;
}
#[no_mangle]
pub unsafe extern "C" fn getAnnotationLength(mut annot: *mut Annotation) -> Coordinate {
    if annot.is_null() {
        return 0 as Coordinate;
    }
    return (*annot).length as Coordinate;
}
#[no_mangle]
pub unsafe extern "C" fn importRoadMapArray(
    mut filename: *mut ::core::ffi::c_char,
) -> *mut RoadMapArray {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
    let mut line: *mut ::core::ffi::c_char = mallocOrExit3(
        maxline as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut seqID: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut nextAnnotation: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
    let mut result: *mut RoadMapArray = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<RoadMapArray>() as size_t,
        b"RoadMapArray\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut RoadMapArray;
    let mut sequenceCount: IDnum = 0;
    let mut annotationCount: IDnum = 0 as IDnum;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut longlong_var2: ::core::ffi::c_longlong = 0;
    let mut longlong_var3: ::core::ffi::c_longlong = 0;
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut thisSeqID: IDnum = 0 as IDnum;
    velvetLog(
        b"Reading roadmap file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    if fgets(line, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    sscanf(
        line,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut (*result).WORDLENGTH,
        &raw mut short_var,
    );
    sequenceCount = long_var as IDnum;
    resetWordFilter((*result).WORDLENGTH);
    (*result).length = sequenceCount;
    (*result).referenceCount = long_var2 as IDnum;
    (*result).array = callocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<RoadMap>() as size_t,
        b"RoadMap\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut RoadMap;
    (*result).double_strand = short_var as boolean;
    annotationOffset = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 'R' as i32 {
            annotationCount += 1;
            let ref mut fresh6 = *annotationOffset.offset(thisSeqID as isize);
            *fresh6 += 1;
        } else {
            sscanf(
                line,
                b"%*s %ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
            );
            thisSeqID = long_var as IDnum;
        }
    }
    (*result).annotations = callocOrExit3(
        annotationCount as size_t,
        ::core::mem::size_of::<Annotation>() as size_t,
        b"Annotation\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Annotation;
    nextAnnotation = (*result).annotations;
    fclose(file);
    file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    seqID = 1 as ::core::ffi::c_int as IDnum;
    while seqID <= sequenceCount {
        let ref mut fresh7 = *annotationOffset.offset(seqID as isize);
        *fresh7 = (*fresh7 as ::core::ffi::c_long
            + *annotationOffset.offset((seqID - 1 as IDnum) as isize) as ::core::ffi::c_long)
            as Coordinate;
        seqID += 1;
    }
    rdmap = (*result).array.offset(-(1 as ::core::ffi::c_int as isize));
    if fgets(line, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'R' as i32 {
            sscanf(
                line,
                b"%*s %ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
            );
            thisSeqID = long_var as IDnum;
            nextAnnotation = (*result)
                .annotations
                .offset(*annotationOffset.offset((thisSeqID - 1 as IDnum) as isize) as isize);
            rdmap = (*result)
                .array
                .offset(thisSeqID as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
        } else {
            sscanf(
                line,
                b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
            );
            seqID = long_var as IDnum;
            position = longlong_var as Coordinate;
            start = longlong_var2 as Coordinate;
            finish = longlong_var3 as Coordinate;
            (*nextAnnotation).sequenceID = seqID;
            (*nextAnnotation).position = position as ShortLength;
            (*nextAnnotation).start.coord = start as ShortLength;
            (*nextAnnotation).finish.coord = finish as ShortLength;
            if seqID > 0 as IDnum {
                (*nextAnnotation).length = (finish - start) as ShortLength;
            } else {
                (*nextAnnotation).length = (start - finish) as ShortLength;
            }
            (*rdmap).annotationCount += 1;
            nextAnnotation = nextAnnotation.offset(1);
        }
    }
    velvetLog(
        b"%li roadmaps read\n\0" as *const u8 as *const ::core::ffi::c_char,
        sequenceCount as ::core::ffi::c_long,
    );
    free(annotationOffset as *mut ::core::ffi::c_void);
    fclose(file);
    free(line as *mut ::core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn importReferenceRoadMapArray(
    mut filename: *mut ::core::ffi::c_char,
) -> *mut RoadMapArray {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
    let mut line: *mut ::core::ffi::c_char = mallocOrExit3(
        maxline as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut rdmapIndex: IDnum = 0 as IDnum;
    let mut seqID: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut nextAnnotation: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
    let mut result: *mut RoadMapArray = mallocOrExit3(
        1 as size_t,
        ::core::mem::size_of::<RoadMapArray>() as size_t,
        b"RoadMapArray\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut RoadMapArray;
    let mut sequenceCount: IDnum = 0;
    let mut annotationCount: IDnum = 0 as IDnum;
    let mut short_var: ::core::ffi::c_short = 0;
    let mut long_var: ::core::ffi::c_long = 0;
    let mut long_var2: ::core::ffi::c_long = 0;
    let mut longlong_var: ::core::ffi::c_longlong = 0;
    let mut longlong_var2: ::core::ffi::c_longlong = 0;
    let mut longlong_var3: ::core::ffi::c_longlong = 0;
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut thisSeqID: IDnum = 0 as IDnum;
    velvetLog(
        b"Reading roadmap file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    if fgets(line, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    sscanf(
        line,
        b"%ld\t%ld\t%i\t%hi\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut (*result).WORDLENGTH,
        &raw mut short_var,
    );
    sequenceCount = long_var as IDnum;
    resetWordFilter((*result).WORDLENGTH);
    (*result).length = sequenceCount;
    (*result).referenceCount = long_var2 as IDnum;
    (*result).array = callocOrExit3(
        sequenceCount as size_t,
        ::core::mem::size_of::<RoadMap>() as size_t,
        b"RoadMap\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut RoadMap;
    (*result).double_strand = short_var as boolean;
    annotationOffset = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        ::core::mem::size_of::<Coordinate>() as size_t,
        b"Coordinate\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Coordinate;
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 'R' as i32 {
            sscanf(
                line,
                b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
            );
            seqID = long_var as IDnum;
            if seqID <= (*result).referenceCount && seqID >= -(*result).referenceCount {
                annotationCount += 1;
                let ref mut fresh8 = *annotationOffset.offset(thisSeqID as isize);
                *fresh8 += 1;
            }
        } else {
            sscanf(
                line,
                b"%*s %ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
            );
            thisSeqID = long_var as IDnum;
        }
    }
    (*result).annotations = callocOrExit3(
        annotationCount as size_t,
        ::core::mem::size_of::<Annotation>() as size_t,
        b"Annotation\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut Annotation;
    nextAnnotation = (*result).annotations;
    fclose(file);
    file = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    seqID = 1 as ::core::ffi::c_int as IDnum;
    while seqID <= sequenceCount {
        let ref mut fresh9 = *annotationOffset.offset(seqID as isize);
        *fresh9 = (*fresh9 as ::core::ffi::c_long
            + *annotationOffset.offset((seqID - 1 as IDnum) as isize) as ::core::ffi::c_long)
            as Coordinate;
        seqID += 1;
    }
    rdmap = (*result).array.offset(-(1 as ::core::ffi::c_int as isize));
    if fgets(line, maxline, file).is_null() {
        exitErrorf(
            EXIT_FAILURE,
            true_0 as boolean,
            b"%s incomplete.\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
    }
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'R' as i32 {
            sscanf(
                line,
                b"%*s %ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
            );
            thisSeqID = long_var as IDnum;
            nextAnnotation = (*result)
                .annotations
                .offset(*annotationOffset.offset((thisSeqID - 1 as IDnum) as isize) as isize);
            rdmap = (*result)
                .array
                .offset(thisSeqID as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            rdmapIndex += 1;
        } else {
            sscanf(
                line,
                b"%ld\t%lld\t%lld\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
            );
            seqID = long_var as IDnum;
            if seqID <= (*result).referenceCount && seqID >= -(*result).referenceCount {
                position = longlong_var as Coordinate;
                start = longlong_var2 as Coordinate;
                finish = longlong_var3 as Coordinate;
                (*nextAnnotation).sequenceID = seqID;
                (*nextAnnotation).position = position as ShortLength;
                (*nextAnnotation).start.coord = start as ShortLength;
                (*nextAnnotation).finish.coord = finish as ShortLength;
                if seqID > 0 as IDnum {
                    (*nextAnnotation).length = (finish - start) as ShortLength;
                } else {
                    (*nextAnnotation).length = (start - finish) as ShortLength;
                }
                (*rdmap).annotationCount += 1;
                nextAnnotation = nextAnnotation.offset(1);
            }
        }
    }
    velvetLog(
        b"%li roadmaps references\n\0" as *const u8 as *const ::core::ffi::c_char,
        rdmapIndex as ::core::ffi::c_long,
    );
    free(annotationOffset as *mut ::core::ffi::c_void);
    fclose(file);
    free(line as *mut ::core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn getRoadMapInArray(
    mut array: *mut RoadMapArray,
    mut index: IDnum,
) -> *mut RoadMap {
    return (*array).array.offset(index as isize);
}
#[no_mangle]
pub unsafe extern "C" fn setStartID(mut annot: *mut Annotation, mut nodeID: IDnum) {
    (*annot).start.nodeID = nodeID;
}
#[no_mangle]
pub unsafe extern "C" fn setFinishID(mut annot: *mut Annotation, mut nodeID: IDnum) {
    (*annot).finish.nodeID = nodeID;
}
#[no_mangle]
pub unsafe extern "C" fn getStartID(mut annot: *mut Annotation) -> IDnum {
    return (*annot).start.nodeID;
}
#[no_mangle]
pub unsafe extern "C" fn getFinishID(mut annot: *mut Annotation) -> IDnum {
    return (*annot).finish.nodeID;
}
#[no_mangle]
pub unsafe extern "C" fn incrementAnnotationCoordinates(mut annot: *mut Annotation) {
    (*annot).start.coord += 1;
    (*annot).finish.coord += 1;
}
#[no_mangle]
pub unsafe extern "C" fn getNextAnnotation(mut annot: *mut Annotation) -> *mut Annotation {
    return annot.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn getAnnotationInArray(
    mut annot: *mut Annotation,
    mut index: Coordinate,
) -> *mut Annotation {
    return annot.offset(index as isize);
}
#[no_mangle]
pub unsafe extern "C" fn destroyRoadMapArray(mut rdmaps: *mut RoadMapArray) {
    free((*rdmaps).array as *mut ::core::ffi::c_void);
    free((*rdmaps).annotations as *mut ::core::ffi::c_void);
    free(rdmaps as *mut ::core::ffi::c_void);
}

pub use crate::c_abi::_IO_FILE;

pub use crate::src::graphReConstruction::roadMapArray_st;
