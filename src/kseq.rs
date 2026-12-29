// Velvet src/kseq.h specialized for FileGZOrAuto. See KSEQ-LICENSE.txt.

use super::*;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct kseq_t {
    pub name: kstring_t,
    pub comment: kstring_t,
    pub seq: kstring_t,
    pub qual: kstring_t,
    pub last_char: c_int,
    pub f: *mut kstream_t,
}

pub type kstream_t = __kstream_t;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct __kstream_t {
    pub buf: *mut c_char,
    pub begin: c_int,
    pub end: c_int,
    pub is_eof: c_int,
    pub f: FileGZOrAuto,
}

pub type kstring_t = __kstring_t;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct __kstring_t {
    pub l: size_t,
    pub m: size_t,
    pub s: *mut c_char,
}

#[inline]
pub(super) unsafe fn kseq_destroy(mut ks: *mut kseq_t) {
    if ks.is_null() {
        return;
    }
    free((*ks).name.s as *mut c_void);
    free((*ks).comment.s as *mut c_void);
    free((*ks).seq.s as *mut c_void);
    free((*ks).qual.s as *mut c_void);
    ks_destroy((*ks).f);
    free(ks as *mut c_void);
}

pub(super) unsafe fn ks_getuntil(
    mut ks: *mut kstream_t,
    mut delimiter: c_int,
    mut str: *mut kstring_t,
    mut dret: *mut c_int,
) -> c_int {
    if !dret.is_null() {
        *dret = 0;
    }
    (*str).l = 0 as size_t;
    if (*ks).begin >= (*ks).end && (*ks).is_eof != 0 {
        return -(1);
    }
    loop {
        let mut i: c_int = 0;
        if (*ks).begin >= (*ks).end {
            if !((*ks).is_eof == 0) {
                break;
            }
            (*ks).begin = 0;
            (*ks).end =
                fileGZOrAuto_read((*ks).f, (*ks).buf as *mut c_void, 4096 as size_t) as c_int;
            if (*ks).end < 4096 {
                (*ks).is_eof = 1;
            }
            if (*ks).end == 0 {
                break;
            }
        }
        if delimiter > KS_SEP_MAX {
            i = (*ks).begin;
            while i < (*ks).end {
                if *(*ks).buf.offset(i as isize) as c_int == delimiter {
                    break;
                }
                i += 1;
            }
        } else if delimiter == KS_SEP_SPACE {
            i = (*ks).begin;
            while i < (*ks).end {
                if isspace(*(*ks).buf.offset(i as isize) as c_int) {
                    break;
                }
                i += 1;
            }
        } else if delimiter == KS_SEP_TAB {
            i = (*ks).begin;
            while i < (*ks).end {
                if isspace(*(*ks).buf.offset(i as isize) as c_int)
                    && *(*ks).buf.offset(i as isize) as c_int != ' ' as i32
                {
                    break;
                }
                i += 1;
            }
        } else {
            i = 0;
        }
        if (*str).m.wrapping_sub((*str).l) < (i - (*ks).begin + 1) as size_t {
            (*str).m = (*str)
                .l
                .wrapping_add((i - (*ks).begin) as size_t)
                .wrapping_add(1 as size_t);
            (*str).m = (*str).m.wrapping_sub(1);
            (*str).m = ((*str).m as c_ulong | ((*str).m >> 1) as c_ulong) as size_t;
            (*str).m = ((*str).m as c_ulong | ((*str).m >> 2) as c_ulong) as size_t;
            (*str).m = ((*str).m as c_ulong | ((*str).m >> 4) as c_ulong) as size_t;
            (*str).m = ((*str).m as c_ulong | ((*str).m >> 8) as c_ulong) as size_t;
            (*str).m = ((*str).m as c_ulong | ((*str).m >> 16) as c_ulong) as size_t;
            (*str).m = (*str).m.wrapping_add(1);
            (*str).s = reallocOrExit4(
                (*str).s as *mut c_void,
                (*str).m,
                1 as size_t,
                c"char".as_ptr(),
            ) as *mut c_char;
        }
        memcpy(
            (*str).s.offset((*str).l as isize) as *mut c_void,
            (*ks).buf.offset((*ks).begin as isize) as *const c_void,
            (i - (*ks).begin) as size_t,
        );
        (*str).l = (*str).l.wrapping_add((i - (*ks).begin) as size_t);
        (*ks).begin = i + 1;
        if !(i < (*ks).end) {
            continue;
        }
        if !dret.is_null() {
            *dret = *(*ks).buf.offset(i as isize) as c_int;
        }
        break;
    }
    if (*str).l == 0 as size_t {
        if (*str).s.is_null() {
            (*str).m = 1 as size_t;
            (*str).s = callocOrExit3(1 as size_t, 1 as size_t, c"char".as_ptr()) as *mut c_char;
        }
    }
    *(*str).s.offset((*str).l as isize) = '\0' as i32 as c_char;
    return (*str).l as c_int;
}

#[inline]
pub(super) unsafe fn ks_getc(mut ks: *mut kstream_t) -> c_int {
    if (*ks).is_eof != 0 && (*ks).begin >= (*ks).end {
        return -(1);
    }
    if (*ks).begin >= (*ks).end {
        (*ks).begin = 0;
        (*ks).end = fileGZOrAuto_read((*ks).f, (*ks).buf as *mut c_void, 4096 as size_t) as c_int;
        if (*ks).end < 4096 {
            (*ks).is_eof = 1;
        }
        if (*ks).end == 0 {
            return -(1);
        }
    }
    let fresh19 = (*ks).begin;
    (*ks).begin = (*ks).begin + 1;
    // Unsigned, or the byte 0xff looks like the end of the file.
    return *(*ks).buf.offset(fresh19 as isize) as c_uchar as c_int;
}

#[inline]
pub(super) unsafe fn kseq_init(mut fd: FileGZOrAuto) -> *mut kseq_t {
    let mut s: *mut kseq_t = calloc(1 as size_t, size_of::<kseq_t>() as size_t) as *mut kseq_t;
    (*s).f = ks_init(fd);
    return s;
}

#[inline]
pub(super) unsafe fn ks_init(mut f: FileGZOrAuto) -> *mut kstream_t {
    let mut ks: *mut kstream_t =
        calloc(1 as size_t, size_of::<kstream_t>() as size_t) as *mut kstream_t;
    (*ks).f = f;
    (*ks).buf = malloc(4096 as size_t) as *mut c_char;
    return ks;
}

#[inline]
pub(super) unsafe fn ks_destroy(mut ks: *mut kstream_t) {
    if !ks.is_null() {
        free((*ks).buf as *mut c_void);
        free(ks as *mut c_void);
    }
}

pub(super) unsafe fn kseq_read(mut seq: *mut kseq_t) -> c_int {
    let mut c: c_int = 0;
    let mut ks: *mut kstream_t = (*seq).f;
    if (*seq).last_char == 0 {
        loop {
            c = ks_getc(ks);
            if !(c != -(1) && c != '>' as i32 && c != '@' as i32) {
                break;
            }
        }
        if c == -(1) {
            return -(1);
        }
        (*seq).last_char = c;
    }
    (*seq).qual.l = 0 as size_t;
    (*seq).seq.l = (*seq).qual.l;
    (*seq).comment.l = (*seq).seq.l;
    if ks_getuntil(ks, 0, &raw mut (*seq).name, &raw mut c) < 0 {
        return -(1);
    }
    if c != '\n' as i32 {
        ks_getuntil(
            ks,
            '\n' as i32,
            &raw mut (*seq).comment,
            ::core::ptr::null_mut::<c_int>(),
        );
    }
    loop {
        c = ks_getc(ks);
        if !(c != -(1) && c != '>' as i32 && c != '+' as i32 && c != '@' as i32) {
            break;
        }
        if isgraph(c) {
            if (*seq).seq.l.wrapping_add(1 as size_t) >= (*seq).seq.m {
                (*seq).seq.m = (*seq).seq.l.wrapping_add(2 as size_t);
                (*seq).seq.m = (*seq).seq.m.wrapping_sub(1);
                (*seq).seq.m = ((*seq).seq.m as c_ulong | ((*seq).seq.m >> 1) as c_ulong) as size_t;
                (*seq).seq.m = ((*seq).seq.m as c_ulong | ((*seq).seq.m >> 2) as c_ulong) as size_t;
                (*seq).seq.m = ((*seq).seq.m as c_ulong | ((*seq).seq.m >> 4) as c_ulong) as size_t;
                (*seq).seq.m = ((*seq).seq.m as c_ulong | ((*seq).seq.m >> 8) as c_ulong) as size_t;
                (*seq).seq.m =
                    ((*seq).seq.m as c_ulong | ((*seq).seq.m >> 16) as c_ulong) as size_t;
                (*seq).seq.m = (*seq).seq.m.wrapping_add(1);
                (*seq).seq.s = reallocOrExit4(
                    (*seq).seq.s as *mut c_void,
                    (*seq).seq.m,
                    1 as size_t,
                    c"char".as_ptr(),
                ) as *mut c_char;
            }
            let fresh17 = (*seq).seq.l;
            (*seq).seq.l = (*seq).seq.l.wrapping_add(1);
            *(*seq).seq.s.offset(fresh17 as isize) = c as c_char;
        }
    }
    if c == '>' as i32 || c == '@' as i32 {
        (*seq).last_char = c;
    }
    if (*seq).seq.s.is_null() {
        // The first record has no sequence.
        (*seq).seq.m = 1 as size_t;
        (*seq).seq.s = callocOrExit3(1 as size_t, 1 as size_t, c"char".as_ptr()) as *mut c_char;
    }
    *(*seq).seq.s.offset((*seq).seq.l as isize) = 0 as c_char;
    if c != '+' as i32 {
        return (*seq).seq.l as c_int;
    }
    if (*seq).qual.m < (*seq).seq.m {
        (*seq).qual.m = (*seq).seq.m;
        (*seq).qual.s = reallocOrExit4(
            (*seq).qual.s as *mut c_void,
            (*seq).qual.m,
            1 as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
    }
    loop {
        c = ks_getc(ks);
        if !(c != -(1) && c != '\n' as i32) {
            break;
        }
    }
    if c == -(1) {
        return -(2);
    }
    loop {
        c = ks_getc(ks);
        if !(c != -(1) && (*seq).qual.l < (*seq).seq.l) {
            break;
        }
        if c >= 33 && c <= 127 {
            let fresh18 = (*seq).qual.l;
            (*seq).qual.l = (*seq).qual.l.wrapping_add(1);
            *(*seq).qual.s.offset(fresh18 as isize) = c as c_uchar as c_char;
        }
    }
    *(*seq).qual.s.offset((*seq).qual.l as isize) = 0 as c_char;
    (*seq).last_char = 0;
    // Surplus quality scores may contain characters that start a record.
    while c != -(1) && c != '\n' as i32 {
        c = ks_getc(ks);
    }
    if (*seq).seq.l != (*seq).qual.l {
        return -(2);
    }
    return (*seq).seq.l as c_int;
}

#[inline]
pub(super) unsafe fn kseq_rewind(mut ks: *mut kseq_t) {
    (*ks).last_char = 0;
    (*(*ks).f).end = 0;
    (*(*ks).f).begin = (*(*ks).f).end;
    (*(*ks).f).is_eof = (*(*ks).f).begin;
}

pub const KS_SEP_SPACE: c_int = 0;

pub const KS_SEP_TAB: c_int = 1;

pub const KS_SEP_MAX: c_int = 1;
