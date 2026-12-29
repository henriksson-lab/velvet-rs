// Rust translation of Velvet src/autoOpen.c. See LICENSE.txt and CREDITS.txt.

#[allow(unused_imports)]
use crate::platform::*;

pub use crate::src::globals::boolean;

pub struct AutoFile {
    pub file: *mut FILE,
    pub decompressor: *const c_char,
    pub first_char: c_int,
}

/// Opens a FastA or FastQ file, decompressing it if needed. Null if neither
/// the file nor any decompressor's output starts like one of those formats.
///
/// Gzip is decoded in process, which upstream leaves to `pigz` or `gunzip`.
pub unsafe fn openFileAuto(filename: *mut c_char) -> *mut AutoFile {
    if strcmp(filename, c"-".as_ptr()) == 0 {
        exitErrorf!(
            EXIT_FAILURE,
            false_0,
            c"Cannot read from stdin in auto mode".as_ptr(),
        );
    }
    let raw = || (fopen(filename, c"r".as_ptr()), c"Raw read".as_ptr());
    let gzip = || (gzopen(filename, c"rb".as_ptr()), c"gzip".as_ptr());
    if let Some(file) = accept(raw()).or_else(|| accept(gzip())) {
        return file;
    }
    for program in [c"pigz", c"gunzip", c"pbunzip2", c"bunzip2"] {
        let program = program.as_ptr();
        if let Some(file) = accept((decompressor(program, filename), program)) {
            return file;
        }
    }
    core::ptr::null_mut()
}

unsafe fn accept((file, decompressor): (*mut FILE, *const c_char)) -> Option<*mut AutoFile> {
    if file.is_null() {
        return None;
    }
    let first_char = fgetc(file);
    if first_char != '>' as i32 && first_char != '@' as i32 {
        abandon(file);
        return None;
    }
    ungetc(first_char, file);
    Some(Box::into_raw(Box::new(AutoFile {
        file,
        decompressor,
        first_char,
    })))
}

pub unsafe fn closeFileAuto(seqFile: *mut AutoFile) {
    if !seqFile.is_null() {
        fclose(Box::from_raw(seqFile).file);
    }
}
