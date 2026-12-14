use std::ffi::{c_char, c_int, CString};
use std::os::unix::ffi::OsStrExt;

pub(crate) fn run(entry: unsafe fn(c_int, *mut *mut c_char) -> c_int) -> ! {
    let mut arguments: Vec<Vec<u8>> = std::env::args_os()
        .map(|arg| {
            CString::new(arg.as_os_str().as_bytes())
                .expect("argv strings contain no NUL")
                .into_bytes_with_nul()
        })
        .collect();
    let mut pointers: Vec<*mut c_char> = arguments
        .iter_mut()
        .map(|arg| arg.as_mut_ptr().cast())
        .chain(std::iter::once(std::ptr::null_mut()))
        .collect();
    let status = unsafe { entry(arguments.len() as c_int, pointers.as_mut_ptr()) };
    std::process::exit(status)
}
