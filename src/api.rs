//! The safe interface around the translated programs.
use crate::platform::{close_all, free_abandoned, reset_abandoned, Exit};
use std::ffi::{c_char, CString, OsStr};
use std::sync::Mutex;

/// Why a run did not finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The status the command line program exits with; never zero.
    pub status: i32,
    message: Option<String>,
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

/// Hashes the reads in the given files, like `velveth DIRECTORY K ...`.
///
/// `args` are the arguments after the program name. Progress is printed to
/// standard output. The translation keeps its state in global variables, so
/// concurrent calls wait for each other. A run that fails gives back its large
/// blocks of memory, but not every small one.
///
/// Errors are returned by unwinding. Where a panic aborts, as with
/// `panic = "abort"` and on WebAssembly, an error ends the process instead.
pub fn velveth<A: AsRef<OsStr>>(args: impl IntoIterator<Item = A>) -> Result<(), Error> {
    run("velveth", crate::src::run::main_0, args)
}

/// Builds and corrects the graph, like `velvetg DIRECTORY ...`.
///
/// See [`velveth`] for the conventions.
pub fn velvetg<A: AsRef<OsStr>>(args: impl IntoIterator<Item = A>) -> Result<(), Error> {
    run("velvetg", crate::src::run2::main_0, args)
}

type Entry = unsafe fn(i32, *mut *mut c_char) -> i32;

fn run<A: AsRef<OsStr>>(
    program: &str,
    entry: Entry,
    args: impl IntoIterator<Item = A>,
) -> Result<(), Error> {
    let failed = |message: String| Error {
        status: 1,
        message: Some(message),
    };
    let mut arguments = vec![CString::new(program).unwrap_or_default()];
    for arg in args {
        arguments.push(argument(arg.as_ref()).map_err(failed)?);
    }
    // On a worker of the caller's own rayon pool the thread number would be that
    // of the other pool, and waiting there could start a second run inside this.
    #[cfg(feature = "openmp")]
    if rayon::current_thread_index().is_some() {
        return std::thread::scope(|scope| {
            std::thread::Builder::new()
                .spawn_scoped(scope, || run_here(entry, arguments))
                .map_err(|error| failed(format!("Could not start a thread: {error}")))?
                .join()
                .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
        });
    }
    run_here(entry, arguments)
}

fn run_here(entry: Entry, arguments: Vec<CString>) -> Result<(), Error> {
    static RUNNING: Mutex<()> = Mutex::new(());
    let failed = |message: String| Error {
        status: 1,
        message: Some(message),
    };
    let count = i32::try_from(arguments.len()).map_err(|_| failed("too many arguments".into()))?;
    // C code may write to its arguments, so they are not passed as `*const`.
    let mut pointers: Vec<*mut c_char> = arguments.into_iter().map(CString::into_raw).collect();
    pointers.push(std::ptr::null_mut());

    let guard = RUNNING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    reset_abandoned();
    // SAFETY: the lock makes this the only use of the global state.
    unsafe {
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
    }
    let argv = pointers.as_mut_ptr();
    // SAFETY: `argv` holds `count` valid strings and a final null, and the lock
    // makes this the only use of the translation's global state.
    let result = std::panic::catch_unwind(|| unsafe { entry(count, argv) });
    let closed = close_all();
    if !matches!(result, Ok(0)) {
        // SAFETY: the run and its threads have ended, and the next one resets
        // the global state before using it.
        unsafe { free_abandoned() };
    }
    drop(guard);
    pointers.pop();
    for pointer in pointers {
        // SAFETY: made by `into_raw` above. Upstream only changes characters
        // within its arguments, never their length.
        drop(unsafe { CString::from_raw(pointer) });
    }
    let exit = match result {
        Ok(status) => Exit {
            status,
            message: None,
        },
        Err(payload) => match payload.downcast::<Exit>() {
            Ok(exit) => *exit,
            Err(payload) => std::panic::resume_unwind(payload),
        },
    };
    if exit.status != 0 {
        return Err(Error {
            status: exit.status,
            message: exit.message,
        });
    }
    closed.map_err(failed)
}

fn argument(arg: &OsStr) -> Result<CString, String> {
    #[cfg(unix)]
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(arg);
    #[cfg(not(unix))]
    let bytes = arg
        .to_str()
        .ok_or_else(|| format!("argument {arg:?} is not valid Unicode"))?;
    CString::new(bytes).map_err(|_| format!("argument {arg:?} contains a NUL character"))
}

/// Shared `main` of the command line programs.
#[cfg(feature = "cli")]
pub fn command(
    program: &str,
    entry: fn(std::iter::Skip<std::env::ArgsOs>) -> Result<(), Error>,
) -> std::process::ExitCode {
    use std::io::Write as _;
    match entry(std::env::args_os().skip(1)) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            if error.message.is_some() {
                // Unlike `eprintln`, does not mind a closed output.
                let _ = writeln!(std::io::stderr(), "{program}: {error}");
            }
            std::process::ExitCode::from(u8::try_from(error.status).unwrap_or(1).max(1))
        }
    }
}
