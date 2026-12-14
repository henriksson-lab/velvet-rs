// Velvet src/kseq.h specialized for FileGZOrAuto. See KSEQ-LICENSE.txt.

use super::*;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct kseq_t {
    pub name: kstring_t,
    pub comment: kstring_t,
    pub seq: kstring_t,
    pub qual: kstring_t,
    pub last_char: ::core::ffi::c_int,
    pub f: *mut kstream_t,
}

pub type kstream_t = __kstream_t;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct __kstream_t {
    pub buf: *mut ::core::ffi::c_char,
    pub begin: ::core::ffi::c_int,
    pub end: ::core::ffi::c_int,
    pub is_eof: ::core::ffi::c_int,
    pub f: FileGZOrAuto,
}

pub type kstring_t = __kstring_t;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct __kstring_t {
    pub l: size_t,
    pub m: size_t,
    pub s: *mut ::core::ffi::c_char,
}

#[inline]
pub(super) unsafe extern "C" fn kseq_destroy(mut ks: *mut kseq_t) {
    if ks.is_null() {
        return;
    }
    free((*ks).name.s as *mut ::core::ffi::c_void);
    free((*ks).comment.s as *mut ::core::ffi::c_void);
    free((*ks).seq.s as *mut ::core::ffi::c_void);
    free((*ks).qual.s as *mut ::core::ffi::c_void);
    ks_destroy((*ks).f);
    free(ks as *mut ::core::ffi::c_void);
}

pub(super) unsafe extern "C" fn ks_getuntil(
    mut ks: *mut kstream_t,
    mut delimiter: ::core::ffi::c_int,
    mut str: *mut kstring_t,
    mut dret: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !dret.is_null() {
        *dret = 0 as ::core::ffi::c_int;
    }
    (*str).l = 0 as size_t;
    if (*ks).begin >= (*ks).end && (*ks).is_eof != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    loop {
        let mut i: ::core::ffi::c_int = 0;
        if (*ks).begin >= (*ks).end {
            if !((*ks).is_eof == 0) {
                break;
            }
            (*ks).begin = 0 as ::core::ffi::c_int;
            (*ks).end = fileGZOrAuto_read(
                (*ks).f,
                (*ks).buf as *mut ::core::ffi::c_void,
                4096 as size_t,
            ) as ::core::ffi::c_int;
            if (*ks).end < 4096 as ::core::ffi::c_int {
                (*ks).is_eof = 1 as ::core::ffi::c_int;
            }
            if (*ks).end == 0 as ::core::ffi::c_int {
                break;
            }
        }
        if delimiter > KS_SEP_MAX {
            i = (*ks).begin;
            while i < (*ks).end {
                if *(*ks).buf.offset(i as isize) as ::core::ffi::c_int == delimiter {
                    break;
                }
                i += 1;
            }
        } else if delimiter == KS_SEP_SPACE {
            i = (*ks).begin;
            while i < (*ks).end {
                if *(*__ctype_b_loc())
                    .offset(*(*ks).buf.offset(i as isize) as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
                {
                    break;
                }
                i += 1;
            }
        } else if delimiter == KS_SEP_TAB {
            i = (*ks).begin;
            while i < (*ks).end {
                if *(*__ctype_b_loc())
                    .offset(*(*ks).buf.offset(i as isize) as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
                    && *(*ks).buf.offset(i as isize) as ::core::ffi::c_int != ' ' as i32
                {
                    break;
                }
                i += 1;
            }
        } else {
            i = 0 as ::core::ffi::c_int;
        }
        if (*str).m.wrapping_sub((*str).l) < (i - (*ks).begin + 1 as ::core::ffi::c_int) as size_t {
            (*str).m = (*str)
                .l
                .wrapping_add((i - (*ks).begin) as size_t)
                .wrapping_add(1 as size_t);
            (*str).m = (*str).m.wrapping_sub(1);
            (*str).m = ((*str).m as ::core::ffi::c_ulong
                | ((*str).m >> 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                as size_t;
            (*str).m = ((*str).m as ::core::ffi::c_ulong
                | ((*str).m >> 2 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                as size_t;
            (*str).m = ((*str).m as ::core::ffi::c_ulong
                | ((*str).m >> 4 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                as size_t;
            (*str).m = ((*str).m as ::core::ffi::c_ulong
                | ((*str).m >> 8 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                as size_t;
            (*str).m = ((*str).m as ::core::ffi::c_ulong
                | ((*str).m >> 16 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                as size_t;
            (*str).m = (*str).m.wrapping_add(1);
            (*str).s =
                realloc((*str).s as *mut ::core::ffi::c_void, (*str).m) as *mut ::core::ffi::c_char;
        }
        memcpy(
            (*str).s.offset((*str).l as isize) as *mut ::core::ffi::c_void,
            (*ks).buf.offset((*ks).begin as isize) as *const ::core::ffi::c_void,
            (i - (*ks).begin) as size_t,
        );
        (*str).l = (*str).l.wrapping_add((i - (*ks).begin) as size_t);
        (*ks).begin = i + 1 as ::core::ffi::c_int;
        if !(i < (*ks).end) {
            continue;
        }
        if !dret.is_null() {
            *dret = *(*ks).buf.offset(i as isize) as ::core::ffi::c_int;
        }
        break;
    }
    if (*str).l == 0 as size_t {
        (*str).m = 1 as size_t;
        (*str).s = calloc(1 as size_t, 1 as size_t) as *mut ::core::ffi::c_char;
    }
    *(*str).s.offset((*str).l as isize) = '\0' as i32 as ::core::ffi::c_char;
    return (*str).l as ::core::ffi::c_int;
}

#[inline]
pub(super) unsafe extern "C" fn ks_getc(mut ks: *mut kstream_t) -> ::core::ffi::c_int {
    if (*ks).is_eof != 0 && (*ks).begin >= (*ks).end {
        return -(1 as ::core::ffi::c_int);
    }
    if (*ks).begin >= (*ks).end {
        (*ks).begin = 0 as ::core::ffi::c_int;
        (*ks).end = fileGZOrAuto_read(
            (*ks).f,
            (*ks).buf as *mut ::core::ffi::c_void,
            4096 as size_t,
        ) as ::core::ffi::c_int;
        if (*ks).end < 4096 as ::core::ffi::c_int {
            (*ks).is_eof = 1 as ::core::ffi::c_int;
        }
        if (*ks).end == 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    }
    let fresh19 = (*ks).begin;
    (*ks).begin = (*ks).begin + 1;
    return *(*ks).buf.offset(fresh19 as isize) as ::core::ffi::c_int;
}

#[inline]
pub(super) unsafe extern "C" fn kseq_init(mut fd: FileGZOrAuto) -> *mut kseq_t {
    let mut s: *mut kseq_t =
        calloc(1 as size_t, ::core::mem::size_of::<kseq_t>() as size_t) as *mut kseq_t;
    (*s).f = ks_init(fd);
    return s;
}

#[inline]
pub(super) unsafe extern "C" fn ks_init(mut f: FileGZOrAuto) -> *mut kstream_t {
    let mut ks: *mut kstream_t =
        calloc(1 as size_t, ::core::mem::size_of::<kstream_t>() as size_t) as *mut kstream_t;
    (*ks).f = f;
    (*ks).buf = malloc(4096 as size_t) as *mut ::core::ffi::c_char;
    return ks;
}

#[inline]
pub(super) unsafe extern "C" fn ks_destroy(mut ks: *mut kstream_t) {
    if !ks.is_null() {
        free((*ks).buf as *mut ::core::ffi::c_void);
        free(ks as *mut ::core::ffi::c_void);
    }
}

pub(super) unsafe extern "C" fn kseq_read(mut seq: *mut kseq_t) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_int = 0;
    let mut ks: *mut kstream_t = (*seq).f;
    if (*seq).last_char == 0 as ::core::ffi::c_int {
        loop {
            c = ks_getc(ks);
            if !(c != -(1 as ::core::ffi::c_int) && c != '>' as i32 && c != '@' as i32) {
                break;
            }
        }
        if c == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        (*seq).last_char = c;
    }
    (*seq).qual.l = 0 as size_t;
    (*seq).seq.l = (*seq).qual.l;
    (*seq).comment.l = (*seq).seq.l;
    if ks_getuntil(
        ks,
        0 as ::core::ffi::c_int,
        &raw mut (*seq).name,
        &raw mut c,
    ) < 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    if c != '\n' as i32 {
        ks_getuntil(
            ks,
            '\n' as i32,
            &raw mut (*seq).comment,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
    }
    loop {
        c = ks_getc(ks);
        if !(c != -(1 as ::core::ffi::c_int)
            && c != '>' as i32
            && c != '+' as i32
            && c != '@' as i32)
        {
            break;
        }
        if *(*__ctype_b_loc()).offset(c as isize) as ::core::ffi::c_int
            & _ISgraph as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            if (*seq).seq.l.wrapping_add(1 as size_t) >= (*seq).seq.m {
                (*seq).seq.m = (*seq).seq.l.wrapping_add(2 as size_t);
                (*seq).seq.m = (*seq).seq.m.wrapping_sub(1);
                (*seq).seq.m = ((*seq).seq.m as ::core::ffi::c_ulong
                    | ((*seq).seq.m >> 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                    as size_t;
                (*seq).seq.m = ((*seq).seq.m as ::core::ffi::c_ulong
                    | ((*seq).seq.m >> 2 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                    as size_t;
                (*seq).seq.m = ((*seq).seq.m as ::core::ffi::c_ulong
                    | ((*seq).seq.m >> 4 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                    as size_t;
                (*seq).seq.m = ((*seq).seq.m as ::core::ffi::c_ulong
                    | ((*seq).seq.m >> 8 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                    as size_t;
                (*seq).seq.m = ((*seq).seq.m as ::core::ffi::c_ulong
                    | ((*seq).seq.m >> 16 as ::core::ffi::c_int) as ::core::ffi::c_ulong)
                    as size_t;
                (*seq).seq.m = (*seq).seq.m.wrapping_add(1);
                (*seq).seq.s = realloc((*seq).seq.s as *mut ::core::ffi::c_void, (*seq).seq.m)
                    as *mut ::core::ffi::c_char;
            }
            let fresh17 = (*seq).seq.l;
            (*seq).seq.l = (*seq).seq.l.wrapping_add(1);
            *(*seq).seq.s.offset(fresh17 as isize) = c as ::core::ffi::c_char;
        }
    }
    if c == '>' as i32 || c == '@' as i32 {
        (*seq).last_char = c;
    }
    *(*seq).seq.s.offset((*seq).seq.l as isize) = 0 as ::core::ffi::c_char;
    if c != '+' as i32 {
        return (*seq).seq.l as ::core::ffi::c_int;
    }
    if (*seq).qual.m < (*seq).seq.m {
        (*seq).qual.m = (*seq).seq.m;
        (*seq).qual.s = realloc((*seq).qual.s as *mut ::core::ffi::c_void, (*seq).qual.m)
            as *mut ::core::ffi::c_char;
    }
    loop {
        c = ks_getc(ks);
        if !(c != -(1 as ::core::ffi::c_int) && c != '\n' as i32) {
            break;
        }
    }
    if c == -(1 as ::core::ffi::c_int) {
        return -(2 as ::core::ffi::c_int);
    }
    loop {
        c = ks_getc(ks);
        if !(c != -(1 as ::core::ffi::c_int) && (*seq).qual.l < (*seq).seq.l) {
            break;
        }
        if c >= 33 as ::core::ffi::c_int && c <= 127 as ::core::ffi::c_int {
            let fresh18 = (*seq).qual.l;
            (*seq).qual.l = (*seq).qual.l.wrapping_add(1);
            *(*seq).qual.s.offset(fresh18 as isize) =
                c as ::core::ffi::c_uchar as ::core::ffi::c_char;
        }
    }
    *(*seq).qual.s.offset((*seq).qual.l as isize) = 0 as ::core::ffi::c_char;
    (*seq).last_char = 0 as ::core::ffi::c_int;
    if (*seq).seq.l != (*seq).qual.l {
        return -(2 as ::core::ffi::c_int);
    }
    return (*seq).seq.l as ::core::ffi::c_int;
}

#[inline]
pub(super) unsafe extern "C" fn kseq_rewind(mut ks: *mut kseq_t) {
    (*ks).last_char = 0 as ::core::ffi::c_int;
    (*(*ks).f).end = 0 as ::core::ffi::c_int;
    (*(*ks).f).begin = (*(*ks).f).end;
    (*(*ks).f).is_eof = (*(*ks).f).begin;
}

pub const KS_SEP_SPACE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const KS_SEP_TAB: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

pub const KS_SEP_MAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
