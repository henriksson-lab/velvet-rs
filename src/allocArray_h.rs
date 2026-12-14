// Rust declarations for Velvet src/allocArray.h. See LICENSE.txt and CREDITS.txt.

pub use super::allocArray::allocArrayAllocate;
pub use super::allocArray::allocArrayFree;
pub use super::allocArray::destroyAllocArray;
pub use super::allocArray::newAllocArray;
pub use super::allocArray::AllocArray;
pub use super::allocArray::AllocArrayFreeElement;
pub use super::allocArray::AllocArrayFreeElement_st;

use core::ffi::{c_char, c_int, c_void};

#[derive(Copy, Clone)]
#[repr(C)]
pub struct AllocArray_st {
    pub blocks: *mut *mut c_void,
    pub freeElements: *mut AllocArrayFreeElement,
    pub elementSize: usize,
    pub blockSize: usize,
    pub maxBlocks: usize,
    pub currentBlocks: usize,
    pub maxElements: usize,
    pub currentElements: usize,
    #[cfg(feature = "debug-assembly")]
    pub name: *mut c_char,
    #[cfg(feature = "debug-assembly")]
    pub elementsRecycled: usize,
    #[cfg(feature = "debug-assembly")]
    pub elementsAllocated: usize,
    #[cfg(feature = "openmp")]
    pub nbThreads: c_int,
}
