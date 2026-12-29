//! Buffered files with the interface of C stdio and zlib's `gzFile`.
//!
//! Unlike C, a failed read, write or decompression ends the run with an error
//! instead of looking like the end of the file or being ignored.
use super::*;
use core::ffi::CStr;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

const BUFFER: usize = 1 << 16;
pub(crate) const EOF: c_int = -1;
pub(crate) const SEEK_SET: c_int = 0;
pub(crate) const SEEK_CUR: c_int = 1;

enum Source {
    Reader(Box<dyn Read + Send>),
    File(File),
    /// Text passed from one step to the next, and how much of it has been read.
    Memory(Arc<Vec<u8>>, usize),
}

/// The file in memory: the address of its name, and the contents.
static MEMORY: Mutex<Option<(usize, Arc<Vec<u8>>)>> = Mutex::new(None);

fn memory() -> std::sync::MutexGuard<'static, Option<(usize, Arc<Vec<u8>>)>> {
    MEMORY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Lets `name` refer to a new file in memory. Its address identifies it, so it
/// cannot clash with the name of a real file.
pub(crate) fn create_in_memory(name: *const c_char) {
    *memory() = Some((name as usize, Arc::default()));
}
pub(crate) fn delete_from_memory() {
    *memory() = None;
}

fn open_in_memory(name: *const c_char, mode: u8) -> Option<*mut FILE> {
    let mut memory = memory();
    let (_, contents) = memory.as_mut().filter(|file| file.0 == name as usize)?;
    let source = match mode {
        b'r' => Source::Memory(contents.clone(), 0),
        // `write_out` adds to the list itself: a second reference makes a copy.
        _ => Source::Memory(Arc::default(), 0),
    };
    Some(register("the graph".into(), source, mode != b'r', None))
}

pub(crate) struct FILE {
    name: String,
    source: Source,
    writing: bool,
    /// Bytes read ahead (`at..`) or not yet written.
    buffer: Vec<u8>,
    at: usize,
    eof: bool,
    child: Option<Child>,
}
pub(crate) type gzFile = *mut FILE;

/// Every open file, so that whatever ends a run can still flush and close them.
static OPEN: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn open_files() -> std::sync::MutexGuard<'static, Vec<usize>> {
    OPEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn register(name: String, source: Source, writing: bool, child: Option<Child>) -> *mut FILE {
    let file = Box::into_raw(Box::new(FILE {
        name,
        source,
        writing,
        buffer: Vec::with_capacity(BUFFER),
        at: 0,
        eof: false,
        child,
    }));
    open_files().push(file as usize);
    file
}

pub(crate) unsafe fn path(name: *const c_char) -> PathBuf {
    let bytes = CStr::from_ptr(name).to_bytes();
    #[cfg(unix)]
    let path: &std::ffi::OsStr = std::os::unix::ffi::OsStrExt::from_bytes(bytes);
    #[cfg(not(unix))]
    let path = &*String::from_utf8_lossy(bytes);
    PathBuf::from(path)
}

impl FILE {
    fn fail(&self, action: &str, error: &io::Error) -> ! {
        fail(format!("Could not {action} {}: {error}", self.name))
    }

    /// Reads more input once the buffer is used up; false at the end.
    fn fill(&mut self) -> bool {
        if self.eof {
            return false;
        }
        self.buffer.resize(BUFFER, 0);
        self.at = 0;
        let result = loop {
            let result = match &mut self.source {
                Source::Reader(reader) => reader.read(&mut self.buffer),
                Source::File(file) => file.read(&mut self.buffer),
                Source::Memory(contents, at) => {
                    let count = (contents.len() - *at).min(BUFFER);
                    self.buffer[..count].copy_from_slice(&contents[*at..*at + count]);
                    *at += count;
                    Ok(count)
                }
            };
            match result {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                result => break result,
            }
        };
        match result {
            Ok(count) => {
                self.buffer.truncate(count);
                self.eof = count == 0;
                count > 0
            }
            Err(error) => {
                self.buffer.clear();
                self.fail("read", &error)
            }
        }
    }

    fn pending(&mut self) -> &[u8] {
        if self.at == self.buffer.len() && !self.fill() {
            return &[];
        }
        &self.buffer[self.at..]
    }

    fn read(&mut self, mut out: &mut [u8]) -> usize {
        let mut total = 0;
        while !out.is_empty() {
            let pending = self.pending();
            let count = pending.len().min(out.len());
            if count == 0 {
                break;
            }
            out[..count].copy_from_slice(&pending[..count]);
            self.at += count;
            total += count;
            out = &mut out[count..];
        }
        total
    }

    fn write_out(&mut self) -> io::Result<()> {
        let buffer = core::mem::take(&mut self.buffer);
        let result = match &mut self.source {
            Source::File(file) if self.writing => file.write_all(&buffer),
            Source::Memory(..) if self.writing => {
                if let Some((_, contents)) = &mut *memory() {
                    Arc::make_mut(contents).extend_from_slice(&buffer);
                }
                Ok(())
            }
            _ => Ok(()),
        };
        self.buffer = buffer;
        self.buffer.clear();
        result
    }

    fn write(&mut self, bytes: &[u8]) {
        if self.buffer.len() + bytes.len() > BUFFER {
            self.flush();
        }
        self.buffer.extend_from_slice(bytes);
    }

    fn flush(&mut self) {
        if self.writing {
            if let Err(error) = self.write_out() {
                self.fail("write", &error);
            }
        }
    }

    fn close(mut self) -> Result<(), String> {
        let mut result = match self.writing {
            true => self
                .write_out()
                .map_err(|error| format!("Could not write {}: {error}", self.name)),
            false => Ok(()),
        };
        if let Some(mut child) = self.child.take() {
            let complete = self.eof;
            let name = core::mem::take(&mut self.name);
            // Closes the pipe, so a decompressor still running stops.
            drop(self);
            let error = match child.wait() {
                Ok(status) if status.success() => None,
                Ok(status) => Some(status.to_string()),
                Err(error) => Some(error.to_string()),
            };
            if let Some(error) = error.filter(|_| complete) {
                result = Err(format!("Could not read {name}: {error}"));
            }
        }
        result
    }
}

/// Flushes and closes whatever a finished or failed run left open.
pub(crate) fn close_all() -> Result<(), String> {
    let files = core::mem::take(&mut *open_files());
    let mut result = Ok(());
    for file in files {
        // Registered pointers come from `Box::into_raw` and leave the list
        // when closed.
        let closed = unsafe { Box::from_raw(file as *mut FILE) }.close();
        result = result.and(closed);
    }
    result
}

pub(crate) unsafe fn fopen(name: *const c_char, mode: *const c_char) -> *mut FILE {
    let mode = *mode as u8;
    if let Some(file) = open_in_memory(name, mode) {
        return file;
    }
    let path = path(name);
    let file = match mode {
        b'w' => File::create(&path),
        b'a' => OpenOptions::new().append(true).create(true).open(&path),
        _ => File::open(&path),
    };
    match file {
        Ok(file) => register(
            path.display().to_string(),
            Source::File(file),
            mode != b'r',
            None,
        ),
        Err(_) => core::ptr::null_mut(),
    }
}

pub(crate) unsafe fn fclose(file: *mut FILE) -> c_int {
    if file.is_null() {
        return EOF;
    }
    open_files().retain(|&open| open != file as usize);
    if let Err(message) = Box::from_raw(file).close() {
        fail(message);
    }
    0
}

/// Closes an input file that turned out not to be usable, without complaining.
pub(crate) unsafe fn abandon(file: *mut FILE) {
    open_files().retain(|&open| open != file as usize);
    let _ = Box::from_raw(file).close();
}

pub(crate) unsafe fn stdin() -> *mut FILE {
    register(
        "standard input".into(),
        Source::Reader(Box::new(io::stdin())),
        false,
        None,
    )
}

/// Upstream does not check every `fopen`.
unsafe fn open<'a>(file: *mut FILE) -> &'a mut FILE {
    match file.as_mut() {
        Some(file) => file,
        None => fail("A file needed for this run could not be opened".into()),
    }
}

pub(crate) unsafe fn fgetc(file: *mut FILE) -> c_int {
    let file = open(file);
    match file.pending().first() {
        Some(&byte) => {
            file.at += 1;
            byte.into()
        }
        None => EOF,
    }
}
pub(crate) unsafe fn getc(file: *mut FILE) -> c_int {
    fgetc(file)
}

/// Only ever puts back the byte just read, as upstream does.
pub(crate) unsafe fn ungetc(c: c_int, file: *mut FILE) -> c_int {
    let file = open(file);
    if c == EOF {
        return EOF;
    }
    if file.at > 0 {
        file.at -= 1;
        file.buffer[file.at] = c as u8;
    } else {
        file.buffer.insert(0, c as u8);
    }
    c
}

pub(crate) unsafe fn fgets(line: *mut c_char, size: c_int, file: *mut FILE) -> *mut c_char {
    if size < 1 {
        return core::ptr::null_mut();
    }
    let room = size as usize - 1;
    let file = open(file);
    let mut length = 0;
    while length < room {
        let pending = file.pending();
        if pending.is_empty() {
            break;
        }
        let pending = &pending[..pending.len().min(room - length)];
        let end = memchr::memchr(b'\n', pending);
        let count = end.map_or(pending.len(), |at| at + 1);
        core::ptr::copy_nonoverlapping(pending.as_ptr(), line.add(length).cast(), count);
        file.at += count;
        length += count;
        if end.is_some() {
            break;
        }
    }
    if length == 0 && room > 0 {
        return core::ptr::null_mut();
    }
    *line.add(length) = 0;
    line
}

pub(crate) unsafe fn fread(to: *mut c_void, size: usize, count: usize, file: *mut FILE) -> usize {
    let bytes = size.saturating_mul(count);
    if bytes == 0 {
        return 0;
    }
    core::ptr::write_bytes(to.cast::<u8>(), 0, bytes);
    open(file).read(core::slice::from_raw_parts_mut(to.cast(), bytes)) / size
}

pub(crate) unsafe fn fwrite(
    from: *const c_void,
    size: usize,
    count: usize,
    file: *mut FILE,
) -> usize {
    if size * count > 0 {
        open(file).write(core::slice::from_raw_parts(from.cast(), size * count));
    }
    count
}

pub(crate) unsafe fn fseek(file: *mut FILE, offset: c_long, whence: c_int) -> c_int {
    let file = open(file);
    file.flush();
    let unread = if file.writing {
        0
    } else {
        file.buffer.len() - file.at
    };
    let to = match whence {
        SEEK_SET => u64::try_from(offset).ok().map(SeekFrom::Start),
        SEEK_CUR => Some(SeekFrom::Current(offset - unread as c_long)),
        _ => None,
    };
    let (Source::File(source), Some(to)) = (&mut file.source, to) else {
        return -1;
    };
    if source.seek(to).is_err() {
        return -1;
    }
    file.buffer.clear();
    file.at = 0;
    file.eof = false;
    0
}

pub(crate) unsafe fn file_print(file: *mut FILE, format: *const c_char, args: &[Arg]) {
    let file = open(file);
    if file.buffer.len() > BUFFER - 1024 {
        file.flush();
    }
    format_into(&mut file.buffer, format, args);
}

/// While the library assembles, the last message instead of standard output.
static LAST_MESSAGE: Mutex<Option<String>> = Mutex::new(None);

fn last_message() -> std::sync::MutexGuard<'static, Option<String>> {
    LAST_MESSAGE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Stops messages from being printed.
pub(crate) fn start_quiet() {
    *last_message() = Some(String::new());
}
/// Prints messages again. Returns the last one that was not, which tells why
/// the run ended if the error itself does not.
pub(crate) fn end_quiet() -> Option<String> {
    last_message().take()
}

/// Prints to standard output. As in C, a closed output is not an error.
pub(crate) unsafe fn print(prefix: &str, format: *const c_char, args: &[Arg]) {
    if let Some(message) = &mut *last_message() {
        let mut line = Vec::new();
        format_into(&mut line, format, args);
        *message = String::from_utf8_lossy(&line).trim().to_owned();
        return;
    }
    let mut line = prefix.as_bytes().to_vec();
    format_into(&mut line, format, args);
    let _ = io::stdout().lock().write_all(&line);
}

pub(crate) unsafe fn print_error(format: *const c_char, args: &[Arg]) {
    if last_message().is_some() {
        return;
    }
    let mut line = Vec::new();
    format_into(&mut line, format, args);
    let _ = io::stderr().write_all(&line);
}

macro_rules! printf {
    ($format:expr $(, $arg:expr)* $(,)?) => {
        $crate::platform::print("", $format, &[$($crate::platform::Arg::from($arg)),*])
    };
}
macro_rules! puts {
    ($text:expr $(,)?) => {
        printf!(c"%s\n".as_ptr(), $text)
    };
}

/// `BufReader` that can look two bytes ahead, however the input arrives.
struct Input<R: Read> {
    inner: R,
    buffer: Vec<u8>,
    at: usize,
    end: usize,
}
impl<R: Read> Input<R> {
    fn new(inner: R) -> Self {
        Input {
            inner,
            buffer: vec![0; BUFFER],
            at: 0,
            end: 0,
        }
    }
    /// The next two bytes, or fewer at the end of the input.
    fn peek(&mut self) -> io::Result<&[u8]> {
        self.buffer.copy_within(self.at..self.end, 0);
        self.end -= self.at;
        self.at = 0;
        while self.end < 2 {
            match self.inner.read(&mut self.buffer[self.end..]) {
                Ok(0) => break,
                Ok(count) => self.end += count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        Ok(&self.buffer[..self.end.min(2)])
    }
}
impl<R: Read> BufRead for Input<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.at == self.end {
            // Set first: a failed read leaves nothing to consume.
            (self.at, self.end) = (0, 0);
            // An interruption must not get out: `Gunzip` drops its state on
            // errors, and would then look finished to a caller that retries.
            self.end = loop {
                match self.inner.read(&mut self.buffer) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    result => break result?,
                }
            };
        }
        Ok(&self.buffer[self.at..self.end])
    }
    fn consume(&mut self, count: usize) {
        self.at = (self.at + count).min(self.end);
    }
}
impl<R: Read> Read for Input<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let count = self.fill_buf()?.read(out)?;
        self.consume(count);
        Ok(count)
    }
}

/// Decodes gzip input made of any number of members. Like zlib, treats input
/// without a gzip header as plain, and ignores what follows the last member.
struct Gunzip<R: Read> {
    state: Member<R>,
}
enum Member<R: Read> {
    Start(Input<R>, bool),
    Inside(flate2::bufread::GzDecoder<Input<R>>),
    Plain(Input<R>),
    Done,
}

impl<R: Read> Read for Gunzip<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        loop {
            match core::mem::replace(&mut self.state, Member::Done) {
                Member::Start(mut inner, first) => {
                    if inner.peek()? == [0x1f, 0x8b] {
                        self.state = Member::Inside(flate2::bufread::GzDecoder::new(inner));
                    } else if first {
                        self.state = Member::Plain(inner);
                    } else {
                        return Ok(0);
                    }
                }
                Member::Inside(mut member) => match member.read(out)? {
                    0 if !out.is_empty() => {
                        self.state = Member::Start(member.into_inner(), false);
                    }
                    count => {
                        self.state = Member::Inside(member);
                        return Ok(count);
                    }
                },
                Member::Plain(mut inner) => {
                    let count = inner.read(out)?;
                    self.state = Member::Plain(inner);
                    return Ok(count);
                }
                Member::Done => return Ok(0),
            }
        }
    }
}

fn gunzip(name: String, input: impl Read + Send + 'static) -> gzFile {
    let state = Member::Start(Input::new(input), true);
    register(
        name,
        Source::Reader(Box::new(Gunzip { state })),
        false,
        None,
    )
}

pub(crate) unsafe fn gzopen(name: *const c_char, _mode: *const c_char) -> gzFile {
    let path = path(name);
    match File::open(&path) {
        Ok(file) => gunzip(path.display().to_string(), file),
        Err(_) => core::ptr::null_mut(),
    }
}
pub(crate) unsafe fn gzstdin() -> gzFile {
    gunzip("standard input".into(), io::stdin())
}
pub(crate) unsafe fn gzread(file: gzFile, to: *mut c_void, size: c_uint) -> c_int {
    fread(to, 1, size as usize, file) as c_int
}
pub(crate) unsafe fn gzgets(file: gzFile, line: *mut c_char, size: c_int) -> *mut c_char {
    fgets(line, size, file)
}
pub(crate) unsafe fn gzgetc(file: gzFile) -> c_int {
    fgetc(file)
}
pub(crate) unsafe fn gzungetc(c: c_int, file: gzFile) -> c_int {
    ungetc(c, file)
}
/// Moves forward by `count` bytes, the only use upstream has for `gzseek`.
pub(crate) unsafe fn gzskip(file: gzFile, count: c_long) -> bool {
    let file = open(file);
    let Ok(mut left) = usize::try_from(count) else {
        return false;
    };
    while left > 0 {
        let step = file.pending().len().min(left);
        if step == 0 {
            return false;
        }
        file.at += step;
        left -= step;
    }
    true
}
pub(crate) unsafe fn gzclose(file: gzFile) -> c_int {
    fclose(file)
}

/// Runs `program -c -d file` and returns its output, or null if it cannot start.
pub(crate) unsafe fn decompressor(program: *const c_char, name: *const c_char) -> *mut FILE {
    let program = CStr::from_ptr(program).to_string_lossy().into_owned();
    let path = path(name);
    let child = Command::new(&program)
        .args(["-c", "-d", "--"])
        .arg(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return core::ptr::null_mut();
    };
    match child.stdout.take() {
        Some(output) => register(
            format!("{} through {program}", path.display()),
            Source::Reader(Box::new(output)),
            false,
            Some(child),
        ),
        None => core::ptr::null_mut(),
    }
}

/// Deletes a file; as upstream, does not mind if there is none.
pub(crate) unsafe fn remove(name: *const c_char) {
    let _ = std::fs::remove_file(path(name));
}
pub(crate) unsafe fn is_readable(name: *const c_char) -> bool {
    File::open(path(name)).is_ok()
}
pub(crate) unsafe fn is_directory(name: *const c_char) -> bool {
    path(name).is_dir()
}
/// A failure shows when the first file is created inside.
pub(crate) unsafe fn mkdir(name: *const c_char) {
    let _ = std::fs::create_dir(path(name));
}

/// Makes `link` refer to `target`, replacing any previous file; copies where
/// links are not available.
pub(crate) unsafe fn link(target: *const c_char, link: *const c_char) {
    let (target, link) = (path(target), path(link));
    let _ = std::fs::remove_file(&link);
    let result = std::path::absolute(&target).and_then(|target| {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(&target, &link);
        #[cfg(not(unix))]
        std::fs::hard_link(&target, &link).or_else(|_| std::fs::copy(&target, &link).map(|_| ()))
    });
    if let Err(error) = result {
        fail(format!(
            "Could not link {} to {}: {error}",
            link.display(),
            target.display()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn gz(data: &[u8]) -> Vec<u8> {
        let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        out.write_all(data).unwrap();
        out.finish().unwrap()
    }
    fn decoded(data: Vec<u8>) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        // One byte at a time, as a slow pipe may deliver it.
        // Every other read is interrupted by a signal.
        struct Drip(io::Cursor<Vec<u8>>, bool);
        impl Read for Drip {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                self.1 = !self.1;
                if self.1 {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let count = out.len().min(1);
                self.0.read(&mut out[..count])
            }
        }
        let state = Member::Start(Input::new(Drip(io::Cursor::new(data), false)), true);
        Gunzip { state }.read_to_end(&mut out).map(|_| out)
    }

    #[test]
    fn decodes_what_zlib_decodes() {
        assert_eq!(decoded(b">plain".to_vec()).unwrap(), b">plain");
        assert_eq!(decoded(Vec::new()).unwrap(), b"");
        let two = [gz(b"one"), gz(b"two")].concat();
        assert_eq!(decoded(two.clone()).unwrap(), b"onetwo");
        assert_eq!(
            decoded([two.clone(), b"\0\0junk".to_vec()].concat()).unwrap(),
            b"onetwo"
        );
        assert_eq!(
            decoded([two.clone(), vec![0x1f]].concat()).unwrap(),
            b"onetwo"
        );
        assert!(decoded(two[..two.len() - 9].to_vec()).is_err());
    }

    #[test]
    fn reads_lines_seeks_and_puts_back() {
        let path = std::env::temp_dir().join(format!("velvet-stdio-{}", std::process::id()));
        let name = CString::new(path.to_str().unwrap()).unwrap();
        unsafe {
            let file = fopen(name.as_ptr(), c"w".as_ptr());
            file_print(file, c"abc%d\nlonger line\nend".as_ptr(), &[7.into()]);
            fseek(file, 0, SEEK_SET);
            fwrite(c"X".as_ptr().cast(), 1, 1, file);
            fclose(file);
            let file = fopen(name.as_ptr(), c"r".as_ptr());
            let mut line = [0 as c_char; 8];
            let mut next = || {
                let line = fgets(line.as_mut_ptr(), 8, file);
                (!line.is_null()).then(|| CStr::from_ptr(line).to_str().unwrap().to_owned())
            };
            assert_eq!(next().as_deref(), Some("Xbc7\n"));
            assert_eq!(next().as_deref(), Some("longer "));
            assert_eq!(next().as_deref(), Some("line\n"));
            assert_eq!(ungetc(getc(file), file), c_int::from(b'e'));
            assert_eq!(next().as_deref(), Some("end"));
            assert_eq!(next(), None);
            assert_eq!(getc(file), EOF);
            assert_eq!(fseek(file, 1, SEEK_SET), 0);
            assert_eq!(getc(file), c_int::from(b'b'));
            assert_eq!(fseek(file, 1, SEEK_CUR), 0);
            assert_eq!(getc(file), c_int::from(b'7'));
            fclose(file);
            remove(name.as_ptr());
            assert!(fopen(name.as_ptr(), c"r".as_ptr()).is_null());
        }
    }
}
