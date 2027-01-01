//! C strings and the `printf`/`scanf` conversions upstream uses.
use super::*;
use core::ffi::CStr;

/// A value passed to a format string. Carrying the type makes a mismatch
/// between format and argument harmless, where C would read garbage.
#[derive(Copy, Clone)]
pub(crate) enum Arg {
    Signed(i64),
    Unsigned(u64),
    Float(f64),
    Text(*const c_char),
}
macro_rules! arg_from {
    ($($variant:ident($as:ty): $($from:ty),*;)*) => {$($(
        impl From<$from> for Arg {
            #[inline]
            fn from(value: $from) -> Self { Arg::$variant(value as $as) }
        }
    )*)*};
}
arg_from! {
    Signed(i64): i8, i16, i32, i64, isize;
    Unsigned(u64): u8, u16, u32, u64, usize;
    Float(f64): f32, f64;
    Text(*const c_char): *const c_char, *mut c_char;
}

fn digits(mut value: u64, base: u64, buffer: &mut [u8; 20]) -> &[u8] {
    let mut at = buffer.len();
    loop {
        at -= 1;
        buffer[at] = b"0123456789abcdef"[(value % base) as usize];
        value /= base;
        if value == 0 {
            return &buffer[at..];
        }
    }
}

/// Appends `format` to `out`, with C's meaning of flags, width and precision.
pub(crate) unsafe fn format_into(out: &mut Vec<u8>, format: *const c_char, args: &[Arg]) {
    let mut rest = CStr::from_ptr(format).to_bytes();
    let mut args = args.iter();
    while let Some(at) = rest.iter().position(|&c| c == b'%') {
        out.extend_from_slice(&rest[..at]);
        rest = &rest[at + 1..];
        let (mut left, mut zero) = (false, false);
        while let Some(&flag) = rest.first() {
            match flag {
                b'-' => left = true,
                b'0' => zero = true,
                _ => break,
            }
            rest = &rest[1..];
        }
        let width = number(&mut rest).unwrap_or(0);
        let mut precision = None;
        if rest.first() == Some(&b'.') {
            rest = &rest[1..];
            precision = Some(number(&mut rest).unwrap_or(0));
        }
        while let Some(b'l' | b'h' | b'z') = rest.first() {
            rest = &rest[1..];
        }
        let Some((&conversion, tail)) = rest.split_first() else {
            return;
        };
        rest = tail;
        if conversion == b'%' {
            out.push(b'%');
            continue;
        }
        let Some(&arg) = args.next() else { continue };
        let mut buffer = [0; 20];
        let mut float = String::new();
        let (mut sign, mut body): (&[u8], &[u8]) = (b"", b"");
        match (conversion, arg) {
            (b'c', Arg::Signed(value)) => buffer[0] = value as u8,
            (b'c', Arg::Unsigned(value)) => buffer[0] = value as u8,
            (b'x', Arg::Signed(value)) => body = digits(value as u64, 16, &mut buffer),
            (b'x', Arg::Unsigned(value)) => body = digits(value, 16, &mut buffer),
            (_, Arg::Signed(value)) => {
                if value < 0 {
                    sign = b"-";
                }
                body = digits(value.unsigned_abs(), 10, &mut buffer);
            }
            (_, Arg::Unsigned(value)) => body = digits(value, 10, &mut buffer),
            (_, Arg::Float(value)) => {
                if value.is_sign_negative() {
                    sign = b"-";
                }
                float = if value.is_nan() {
                    zero = false;
                    "nan".into()
                } else if value.is_infinite() {
                    zero = false;
                    "inf".into()
                } else {
                    format!("{:.*}", precision.unwrap_or(6), value.abs())
                };
                body = float.as_bytes();
            }
            (_, Arg::Text(text)) => {
                body = if text.is_null() {
                    b"(null)"
                } else {
                    CStr::from_ptr(text).to_bytes()
                };
                body = &body[..precision.unwrap_or(body.len()).min(body.len())];
            }
        }
        if conversion == b'c' {
            body = &buffer[..1];
        }
        let leading = match arg {
            Arg::Signed(_) | Arg::Unsigned(_) if conversion != b'c' => {
                precision.unwrap_or(0).saturating_sub(body.len())
            }
            _ => 0,
        };
        let pad = width.saturating_sub(sign.len() + leading + body.len());
        let zero = zero && !left;
        if !left && !zero {
            out.resize(out.len() + pad, b' ');
        }
        out.extend_from_slice(sign);
        out.resize(out.len() + leading + if zero { pad } else { 0 }, b'0');
        out.extend_from_slice(body);
        if left {
            out.resize(out.len() + pad, b' ');
        }
    }
    out.extend_from_slice(rest);
}

fn number(text: &mut &[u8]) -> Option<usize> {
    let mut value = None;
    while let Some(digit) = text.first().filter(|c| c.is_ascii_digit()) {
        value = Some(value.unwrap_or(0usize).saturating_mul(10) + usize::from(digit - b'0'));
        *text = &text[1..];
    }
    value
}

/// `snprintf`; a null-terminated result of at most `size` bytes.
pub(crate) unsafe fn format_to(
    to: *mut c_char,
    size: usize,
    format: *const c_char,
    args: &[Arg],
) -> c_int {
    // Growing it would make threads wait for each other in the allocator.
    let mut out = Vec::with_capacity(128);
    format_into(&mut out, format, args);
    if size > 0 {
        let length = out.len().min(size - 1);
        core::ptr::copy_nonoverlapping(out.as_ptr(), to.cast(), length);
        *to.add(length) = 0;
    }
    out.len() as c_int
}

macro_rules! sprintf {
    ($to:expr, $format:expr $(, $arg:expr)* $(,)?) => {
        $crate::platform::format_to($to, usize::MAX, $format, &[$($crate::platform::Arg::from($arg)),*])
    };
}
macro_rules! snprintf {
    ($to:expr, $size:expr, $format:expr $(, $arg:expr)* $(,)?) => {
        $crate::platform::format_to($to, $size, $format, &[$($crate::platform::Arg::from($arg)),*])
    };
}

/// Where a `scanf` conversion is stored. Values out of range, which C truncates
/// or leaves undefined, become the nearest one that fits.
pub(crate) trait Target {
    unsafe fn store(self, value: Value);
}
/// The result of one conversion; only the field that belongs to it is set.
#[derive(Copy, Clone)]
pub(crate) struct Value {
    integer: i64,
    float: f64,
    text: Option<(*const c_char, usize)>,
}
macro_rules! target {
    ($($character:ty)*; $($integer:ty)*; $($float:ty)*) => {
        // As in C, the caller provides room for the text and a final null.
        $(impl Target for *mut $character {
            unsafe fn store(self, value: Value) {
                if let Some((text, length)) = value.text {
                    core::ptr::copy(text.cast(), self, length);
                    *self.add(length) = 0;
                }
            }
        })*
        $(impl Target for *mut $integer {
            unsafe fn store(self, value: Value) {
                *self = <$integer>::try_from(value.integer).unwrap_or(if value.integer < 0 {
                    <$integer>::MIN
                } else {
                    <$integer>::MAX
                })
            }
        })*
        $(impl Target for *mut $float {
            unsafe fn store(self, value: Value) { *self = value.float as $float }
        })*
    };
}
target!(i8 u8; i16 i32 i64 u32 u64; f32 f64);

/// Up to five converted values, the most upstream asks for, and C's return value.
pub(crate) struct Scanned {
    pub values: [Value; 5],
    pub count: c_int,
}

/// The conversions `%d`, `%i`, `%f`, `%s` and `%[^...]`.
pub(crate) unsafe fn scan(text: *const c_char, format: *const c_char) -> Scanned {
    let mut text = CStr::from_ptr(text).to_bytes();
    let mut format = CStr::from_ptr(format).to_bytes();
    const NONE: Value = Value {
        integer: 0,
        float: 0.0,
        text: None,
    };
    let mut result = Scanned {
        values: [NONE; 5],
        count: 0,
    };
    let mut stored = 0;
    let space = |text: &mut &[u8]| {
        while text.first().is_some_and(|&c| isspace(c.into())) {
            *text = &text[1..];
        }
    };
    while let Some((&c, tail)) = format.split_first() {
        format = tail;
        if isspace(c.into()) {
            space(&mut text);
            continue;
        }
        if c != b'%' {
            if text.first() != Some(&c) {
                if text.is_empty() && stored == 0 {
                    result.count = -1;
                }
                return result;
            }
            text = &text[1..];
            continue;
        }
        let skip = format.first() == Some(&b'*');
        format = &format[usize::from(skip)..];
        while let Some(b'l' | b'h') = format.first() {
            format = &format[1..];
        }
        let Some((&conversion, tail)) = format.split_first() else {
            return result;
        };
        format = tail;
        if conversion != b'[' {
            space(&mut text);
        }
        if text.is_empty() {
            if stored == 0 {
                result.count = -1;
            }
            return result;
        }
        let (mut value, mut used) = (NONE, 0);
        match conversion {
            b'd' | b'i' => {
                let base = if conversion == b'd' { 10 } else { 0 };
                (value.integer, used) = integer(text, base);
            }
            b'f' => (value.float, used) = float(text),
            b's' => {
                used = text
                    .iter()
                    .position(|&c| isspace(c.into()))
                    .unwrap_or(text.len());
            }
            b'[' => {
                // Only negated sets occur.
                let end = format
                    .iter()
                    .position(|&c| c == b']')
                    .unwrap_or(format.len());
                let set = format[..end].strip_prefix(b"^").unwrap_or(&format[..end]);
                used = text
                    .iter()
                    .position(|c| set.contains(c))
                    .unwrap_or(text.len());
                format = &format[(end + 1).min(format.len())..];
            }
            _ => {}
        }
        if used == 0 {
            return result;
        }
        if matches!(conversion, b's' | b'[') {
            value.text = Some((text.as_ptr().cast(), used));
        }
        text = &text[used..];
        if !skip && stored < result.values.len() {
            result.values[stored] = value;
            stored += 1;
            result.count += 1;
        }
    }
    result
}

macro_rules! sscanf {
    ($text:expr, $format:expr $(, $target:expr)* $(,)?) => {{
        let scanned = $crate::platform::scan($text, $format);
        let mut index = 0;
        $(
            if index < scanned.count {
                $crate::platform::Target::store($target, scanned.values[index as usize]);
            }
            index += 1;
        )*
        let _ = index;
        scanned.count
    }};
}

/// Parses like `strtoll`, saturating; also returns the bytes used, zero if
/// there is no number.
fn integer(text: &[u8], base: u32) -> (i64, usize) {
    let mut at = text.iter().take_while(|&&c| isspace(c.into())).count();
    let negative = text.get(at) == Some(&b'-');
    if let Some(b'-' | b'+') = text.get(at) {
        at += 1;
    }
    let digit = |at: usize, base| text.get(at).and_then(|&c| char::from(c).to_digit(base));
    let hexadecimal = text.get(at) == Some(&b'0')
        && matches!(text.get(at + 1), Some(b'x' | b'X'))
        && digit(at + 2, 16).is_some();
    let base = match (base, text.get(at)) {
        (0 | 16, _) if hexadecimal => {
            at += 2;
            16
        }
        (0, Some(b'0')) => 8,
        (0, _) => 10,
        (base, _) => base,
    };
    let start = at;
    let mut value = 0i64;
    while let Some(d) = digit(at, base) {
        let d = if negative { -i64::from(d) } else { d.into() };
        value = value.saturating_mul(base.into()).saturating_add(d);
        at += 1;
    }
    (value, if at == start { 0 } else { at })
}

/// Parses like `strtod`, without hexadecimal floats.
fn float(text: &[u8]) -> (f64, usize) {
    let start = text.iter().take_while(|&&c| isspace(c.into())).count();
    let mut at = start;
    let run = |mut at: usize| {
        while text.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        at
    };
    if let Some(b'-' | b'+') = text.get(at) {
        at += 1;
    }
    let word = |word: &[u8]| {
        text.get(at..at + word.len())
            .is_some_and(|text| text.eq_ignore_ascii_case(word))
    };
    if let Some(word) = [&b"infinity"[..], b"inf", b"nan"]
        .into_iter()
        .find(|w| word(w))
    {
        at += word.len();
    } else {
        let whole = run(at);
        let mut mantissa = whole - at;
        at = whole;
        if text.get(at) == Some(&b'.') {
            let end = run(at + 1);
            mantissa += end - at - 1;
            at = end;
        }
        if mantissa == 0 {
            return (0.0, 0);
        }
        if let Some(b'e' | b'E') = text.get(at) {
            let sign = usize::from(matches!(text.get(at + 1), Some(b'-' | b'+')));
            let end = run(at + 1 + sign);
            if end > at + 1 + sign {
                at = end;
            }
        }
    }
    let value = core::str::from_utf8(&text[start..at])
        .ok()
        .and_then(|text| text.parse().ok());
    (value.unwrap_or(0.0), at)
}

/// Limits values out of range, which C leaves undefined.
pub(crate) unsafe fn atoi(text: *const c_char) -> c_int {
    let value = integer(CStr::from_ptr(text).to_bytes(), 10).0;
    value.clamp(c_int::MIN.into(), c_int::MAX.into()) as c_int
}
pub(crate) unsafe fn strtol(text: *const c_char, end: *mut *mut c_char, base: c_int) -> i64 {
    let (value, used) = integer(CStr::from_ptr(text).to_bytes(), base as u32);
    if !end.is_null() {
        *end = text.add(used).cast_mut();
    }
    value
}

pub(crate) unsafe fn strlen(text: *const c_char) -> usize {
    CStr::from_ptr(text).count_bytes()
}
pub(crate) unsafe fn strcmp(a: *const c_char, b: *const c_char) -> c_int {
    CStr::from_ptr(a)
        .to_bytes()
        .cmp(CStr::from_ptr(b).to_bytes()) as c_int
}
pub(crate) unsafe fn strncmp(a: *const c_char, b: *const c_char, size: usize) -> c_int {
    for at in 0..size {
        let (a, b) = (*a.add(at) as u8, *b.add(at) as u8);
        if a != b || a == 0 {
            return c_int::from(a) - c_int::from(b);
        }
    }
    0
}
pub(crate) unsafe fn strcpy(to: *mut c_char, from: *const c_char) -> *mut c_char {
    core::ptr::copy(from, to, strlen(from) + 1);
    to
}
/// As in C, `to` is only terminated if `from` is shorter than `size`; upstream
/// uses this to copy parts of lines.
pub(crate) unsafe fn strncpy(to: *mut c_char, from: *const c_char, size: usize) -> *mut c_char {
    let mut length = 0;
    while length < size && *from.add(length) != 0 {
        length += 1;
    }
    core::ptr::copy(from, to, length);
    core::ptr::write_bytes(to.add(length), 0, size - length);
    to
}
pub(crate) unsafe fn strcat(to: *mut c_char, from: *const c_char) -> *mut c_char {
    strcpy(to.add(strlen(to)), from);
    to
}
pub(crate) unsafe fn strchr(text: *const c_char, c: c_int) -> *mut c_char {
    let bytes = CStr::from_ptr(text).to_bytes_with_nul();
    match bytes.iter().position(|&byte| byte == c as u8) {
        Some(at) => text.add(at).cast_mut(),
        None => core::ptr::null_mut(),
    }
}
/// The position between calls is kept per thread.
pub(crate) unsafe fn strtok(text: *mut c_char, separators: *const c_char) -> *mut c_char {
    thread_local!(static NEXT: core::cell::Cell<*mut c_char> = const { core::cell::Cell::new(core::ptr::null_mut()) });
    let separators = CStr::from_ptr(separators).to_bytes();
    let mut start = if text.is_null() { NEXT.get() } else { text };
    if start.is_null() {
        return start;
    }
    while *start != 0 && separators.contains(&(*start as u8)) {
        start = start.add(1);
    }
    if *start == 0 {
        NEXT.set(core::ptr::null_mut());
        return core::ptr::null_mut();
    }
    let mut end = start;
    while *end != 0 && !separators.contains(&(*end as u8)) {
        end = end.add(1);
    }
    if *end == 0 {
        NEXT.set(core::ptr::null_mut());
    } else {
        *end = 0;
        NEXT.set(end.add(1));
    }
    start
}

/// The UTC time in `ctime`'s layout. The standard library has no local time.
pub(crate) fn utc_timestamp(seconds: i64) -> String {
    let (days, second) = (seconds.div_euclid(86400), seconds.rem_euclid(86400));
    // Civil date from days, with years starting in March.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day = shifted.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let date = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 2 } else { month - 10 };
    let year = year + era * 400 + i64::from(month < 2);
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    format!(
        "{} {} {date:2} {:02}:{:02}:{:02} {year}\n",
        DAYS[days.rem_euclid(7) as usize],
        MONTHS[month as usize],
        second / 3600,
        second / 60 % 60,
        second % 60,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn formatted(format: &CStr, args: &[Arg]) -> String {
        let mut out = Vec::new();
        unsafe { format_into(&mut out, format.as_ptr(), args) };
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn formats_like_printf() {
        let cases: &[(&CStr, &[Arg], &str)] = &[
            (c"%i.%2.2i", &[1.into(), 3.into()], "1.03"),
            (
                c"%06ld|%5d|%-5d|",
                &[(-42i64).into(), 7.into(), 7.into()],
                "-00042|    7|7    |",
            ),
            (
                c"%f %lf",
                &[0.1.into(), (-2.5).into()],
                "0.100000 -2.500000",
            ),
            (
                c"%f %f",
                &[f64::INFINITY.into(), f64::NAN.abs().into()],
                "inf nan",
            ),
            (c"%c%%%x", &[65.into(), 255u32.into()], "A%ff"),
            (
                c"%.3s|%s",
                &[c"abcdef".as_ptr().into(), c"xy".as_ptr().into()],
                "abc|xy",
            ),
            (c"%lld", &[i64::MIN.into()], "-9223372036854775808"),
        ];
        for (format, args, expected) in cases {
            assert_eq!(formatted(format, args), *expected);
        }
    }

    #[test]
    fn scans_like_scanf() {
        unsafe {
            let (mut a, mut b, mut c) = (0i64, 0i32, 0i16);
            let n = sscanf!(
                c"ARC\t12\t-3\t9".as_ptr(),
                c"ARC\t%ld\t%i\t%hd\n".as_ptr(),
                &raw mut a,
                &raw mut b,
                &raw mut c
            );
            assert_eq!((n, a, b, c), (3, 12, -3, 9));
            let n = sscanf!(
                c"read one\t44\t2\n".as_ptr(),
                c"%*[^\t]\t%li\t%hd".as_ptr(),
                &raw mut a,
                &raw mut c
            );
            assert_eq!((n, a, c), (2, 44, 2));
            assert_eq!(sscanf!(c"".as_ptr(), c"%i".as_ptr(), &raw mut b), -1);
            assert_eq!(sscanf!(c"x".as_ptr(), c"%i".as_ptr(), &raw mut b), 0);
            assert_eq!(
                sscanf!(
                    c"-ins_length2_sd".as_ptr(),
                    c"-ins_length%hi_sd".as_ptr(),
                    &raw mut c
                ),
                1
            );
            assert_eq!(c, 2);
            let mut d = 0.0f64;
            assert_eq!(
                sscanf!(c" -1.5e2x".as_ptr(), c"%lf".as_ptr(), &raw mut d),
                1
            );
            assert_eq!(d, -150.0);
            assert_eq!(
                sscanf!(
                    c"0x1f 017".as_ptr(),
                    c"%i %i".as_ptr(),
                    &raw mut a,
                    &raw mut b
                ),
                2
            );
            assert_eq!((a, b), (31, 15));
            let mut name = [1 as c_char; 6];
            let n = sscanf!(
                c">chr1 2".as_ptr(),
                c">%s %hd".as_ptr(),
                name.as_mut_ptr(),
                &raw mut c
            );
            assert_eq!((n, CStr::from_ptr(name.as_ptr()), c), (2, c"chr1", 2));
            assert_eq!(sscanf!(c"-70000".as_ptr(), c"%hd".as_ptr(), &raw mut c), 1);
            assert_eq!(c, i16::MIN);
        }
    }

    #[test]
    fn splits_tokens() {
        let mut text = *b"\ta\tb\n\0";
        let mut unended = *b"c\td\0";
        let separators = c"\t\n".as_ptr();
        unsafe {
            let first = strtok(text.as_mut_ptr().cast(), separators);
            assert_eq!(CStr::from_ptr(first), c"a");
            assert_eq!(
                CStr::from_ptr(strtok(core::ptr::null_mut(), separators)),
                c"b"
            );
            assert!(strtok(core::ptr::null_mut(), separators).is_null());
            assert!(strtok(core::ptr::null_mut(), separators).is_null());
            strtok(unended.as_mut_ptr().cast(), separators);
            let last = strtok(core::ptr::null_mut(), separators);
            assert_eq!(CStr::from_ptr(last), c"d");
            assert!(strtok(core::ptr::null_mut(), separators).is_null());
        }
    }

    #[test]
    fn writes_dates() {
        assert_eq!(utc_timestamp(0), "Thu Jan  1 00:00:00 1970\n");
        assert_eq!(utc_timestamp(1_709_210_096), "Thu Feb 29 12:34:56 2024\n");
        assert_eq!(utc_timestamp(1_798_545_600), "Tue Dec 29 12:00:00 2026\n");
    }
}
