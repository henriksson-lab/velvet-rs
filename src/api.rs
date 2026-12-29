//! The safe interface around the translated programs.
use crate::platform::{
    close_all, delete_from_memory, end_quiet, free_abandoned, reset_abandoned, start_quiet, Exit,
};
use std::sync::Mutex;

/// Why there is no assembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub(crate) status: i32,
    pub(crate) message: Option<String>,
}

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Error {
            status: 1,
            message: Some(message.into()),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.message {
            Some(message) => f.write_str(message),
            None => f.write_str("the run failed for the reason given in its log output"),
        }
    }
}
impl std::error::Error for Error {}

/// Runs translated code, which keeps its state in global variables, on its own.
/// While it is `quiet`, nothing is printed.
///
/// # Safety
/// `work` must not hand out pointers into what it allocates.
pub(crate) unsafe fn run<T: Send>(
    quiet: bool,
    work: impl FnOnce() -> T + Send,
) -> Result<T, Error> {
    // On a worker of the caller's own rayon pool the thread number would be that
    // of the other pool, and waiting there could start a second run inside this.
    #[cfg(feature = "openmp")]
    if rayon::current_thread_index().is_some() {
        return std::thread::scope(|scope| {
            std::thread::Builder::new()
                .spawn_scoped(scope, || run_here(quiet, work))
                .map_err(|error| Error::new(format!("Could not start a thread: {error}")))?
                .join()
                .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
        });
    }
    run_here(quiet, work)
}

unsafe fn run_here<T>(quiet: bool, work: impl FnOnce() -> T) -> Result<T, Error> {
    static RUNNING: Mutex<()> = Mutex::new(());
    let guard = RUNNING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    reset_abandoned();
    if quiet {
        start_quiet();
    }
    crate::src::correctedGraph::reset_globals();
    crate::src::graph::reset_globals();
    crate::src::graphReConstruction::reset_globals();
    crate::src::graphStats::reset_globals();
    crate::src::kmer::reset_globals();
    crate::src::locallyCorrectedGraph::reset_globals();
    crate::src::passageMarker::reset_globals();
    crate::src::preGraph::reset_globals();
    crate::src::preGraphConstruction::reset_globals();
    crate::src::readCoherentGraph::reset_globals();
    crate::src::readSet::reset_globals();
    crate::src::scaffold::reset_globals();
    crate::src::shortReadPairs::reset_globals();
    crate::src::splay::reset_globals();
    crate::src::splayTable::reset_globals();
    // The next run resets the global state before using it.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
    let closed = close_all();
    delete_from_memory();
    if result.is_err() {
        free_abandoned();
    }
    let last_message = end_quiet().filter(|message| !message.is_empty());
    drop(guard);
    match result {
        Ok(value) => closed.map(|()| value).map_err(Error::new),
        Err(payload) => match payload.downcast::<Exit>() {
            Ok(exit) => Err(Error {
                status: exit.status,
                message: exit.message.or(last_message),
            }),
            Err(payload) => std::panic::resume_unwind(payload),
        },
    }
}

/// The command line program.
#[cfg(feature = "cli")]
pub fn command() -> std::process::ExitCode {
    use std::ffi::CString;
    use std::io::Write as _;
    use std::process::ExitCode;
    const USAGE: &str = "\
Usage: velvet <command> [arguments]

Commands:
  velveth  Hash the reads: velvet velveth directory hash_length {[-file_format][-read_type] filename} ...
  velvetg  Build the graph and the contigs: velvet velvetg directory [options]

Without arguments, a command lists its options.
";
    let mut arguments = std::env::args_os().skip(1);
    let command = arguments.next().unwrap_or_default();
    // Upstream names its programs for color space reads differently.
    let name = command.to_str().unwrap_or_default();
    let name = match name.strip_suffix("_de") {
        Some(name) if cfg!(feature = "color") => name,
        _ => name,
    };
    let (program, entry): (_, unsafe fn(_, _) -> _) = match name {
        "velveth" => (c"velveth", crate::src::run::main_0),
        "velvetg" => (c"velvetg", crate::src::run2::main_0),
        "help" | "-h" | "--help" => {
            let _ = std::io::stdout().write_all(USAGE.as_bytes());
            return ExitCode::SUCCESS;
        }
        "-V" | "--version" => {
            let version = concat!("velvet ", env!("CARGO_PKG_VERSION"), "\n");
            let _ = std::io::stdout().write_all(version.as_bytes());
            return ExitCode::SUCCESS;
        }
        _ => {
            let _ = std::io::stderr().write_all(USAGE.as_bytes());
            return ExitCode::FAILURE;
        }
    };
    let arguments: Result<Vec<CString>, Error> = std::iter::once(Ok(program.to_owned()))
        .chain(arguments.map(|argument| self::argument(&argument)))
        .collect();
    let result = arguments.and_then(|arguments| {
        let count = i32::try_from(arguments.len()).map_err(|_| Error::new("too many arguments"))?;
        // C code may write to its arguments, so they are not passed as `*const`.
        // The process ends soon after, so they are not freed.
        let mut pointers: Vec<_> = arguments.into_iter().map(CString::into_raw).collect();
        pointers.push(std::ptr::null_mut());
        let pointers = &mut *pointers.leak();
        let argv = pointers.as_mut_ptr() as usize;
        // SAFETY: `argv` holds `count` valid strings and a final null.
        match unsafe { run(false, move || entry(count, argv as *mut *mut _)) }? {
            0 => Ok(()),
            status => Err(Error {
                status,
                message: None,
            }),
        }
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if error.message.is_some() {
                // Unlike `eprintln`, does not mind a closed output.
                let _ = writeln!(std::io::stderr(), "{}: {error}", program.to_string_lossy());
            }
            ExitCode::from(u8::try_from(error.status).unwrap_or(1).max(1))
        }
    }
}

#[cfg(feature = "cli")]
fn argument(arg: &std::ffi::OsStr) -> Result<std::ffi::CString, Error> {
    #[cfg(unix)]
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(arg);
    #[cfg(not(unix))]
    let bytes = arg
        .to_str()
        .ok_or_else(|| Error::new(format!("argument {arg:?} is not valid Unicode")))?;
    std::ffi::CString::new(bytes)
        .map_err(|_| Error::new(format!("argument {arg:?} contains a NUL character")))
}
