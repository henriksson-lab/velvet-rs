// Rust translation of Velvet src/allocArray.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2009 Sylvain Foret (sylvain.foret@anu.edu.au)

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

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3, reallocOrExit4};

pub type C2RustUnnamed = c_uint;

pub use crate::src::globals::ArrayIdx;

pub type AllocArrayFreeElement = AllocArrayFreeElement_st;

#[derive(Copy, Clone)]
// Overlays elements of any size, so it may be misaligned.
#[repr(C, packed)]
pub struct AllocArrayFreeElement_st {
    pub next: *mut AllocArrayFreeElement,
    pub idx: ArrayIdx,
}

pub type AllocArray = AllocArray_st;

pub const NULL_IDX: c_int = 0;

pub const UINT32_MAX: c_uint = 4294967295 as c_uint;

/// Upstream asks `sysconf`. The value only sets how much is allocated at once,
/// so a constant is portable and makes allocation the same everywhere.
const PAGE_SIZE: size_t = 4096;

pub const NB_PAGES_ALLOC: c_int = if cfg!(feature = "debug-assembly") {
    1
} else {
    128
};

pub const BLOCKS_ALLOC_SIZE: c_int = if cfg!(feature = "debug-assembly") {
    1
} else {
    128
};

pub const INDEX_LENGTH: c_int = ArrayIdx::BITS as i32;

/// Limit on the block tables that cannot grow. With 64-bit indices a table for
/// every possible block could not be allocated; this one still covers terabytes.
#[cfg(feature = "openmp")]
const MAX_BLOCKS: size_t = 1 << 22;

#[cfg(not(feature = "openmp"))]
unsafe fn initAllocArray(
    mut array: *mut AllocArray,
    mut elementSize: size_t,
    mut name: *mut c_char,
) {
    (*array).freeElements = ::core::ptr::null_mut::<AllocArrayFreeElement>();
    (*array).elementSize = elementSize;
    (*array).blockSize = PAGE_SIZE * NB_PAGES_ALLOC as size_t;
    (*array).maxElements = (*array).blockSize.wrapping_div((*array).elementSize);
    (*array).maxBlocks = BLOCKS_ALLOC_SIZE as size_t;
    (*array).blocks = mallocOrExit3(
        (*array).maxBlocks,
        size_of::<*mut c_void>() as size_t,
        c"void*".as_ptr(),
    ) as *mut *mut c_void;
    let ref mut fresh6 = *(*array).blocks.offset(0 as isize);
    *fresh6 = mallocOrExit3(
        (*array).blockSize,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char as *mut c_void;
    (*array).currentBlocks = 1 as size_t;
    (*array).currentElements = 0 as size_t;
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsRecycled = 0;
        (*array).elementsAllocated = 0;
        (*array).name = name;
    }
}

#[cfg(feature = "openmp")]
unsafe fn initAllocArray(
    mut array: *mut AllocArray,
    mut elementSize: size_t,
    mut name: *mut c_char,
) {
    (*array).freeElements = ::core::ptr::null_mut::<AllocArrayFreeElement>();
    (*array).elementSize = elementSize;
    (*array).blockSize = PAGE_SIZE * NB_PAGES_ALLOC as size_t;
    (*array).maxElements = (*array).blockSize.wrapping_div((*array).elementSize);
    // Threads read this table while others allocate, so it must never move:
    // reserve room for every index. Only the pages in use take up memory.
    (*array).maxBlocks = (1 as size_t)
        .checked_shl(INDEX_LENGTH as u32)
        .map_or(MAX_BLOCKS, |count| {
            count.div_ceil((*array).maxElements).min(MAX_BLOCKS)
        });
    (*array).blocks = mallocOrExit3(
        (*array).maxBlocks,
        size_of::<*mut c_void>() as size_t,
        c"void*".as_ptr(),
    ) as *mut *mut c_void;
    let ref mut fresh6 = *(*array).blocks.offset(0 as isize);
    *fresh6 = mallocOrExit3(
        (*array).blockSize,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char as *mut c_void;
    (*array).currentBlocks = 1 as size_t;
    (*array).currentElements = 0 as size_t;
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsRecycled = 0;
        (*array).elementsAllocated = 0;
        (*array).name = name;
    }
    (*array).nbThreads = 0;
}

pub unsafe fn newAllocArray(mut elementSize: size_t, mut name: *mut c_char) -> *mut AllocArray {
    let mut array: *mut AllocArray = ::core::ptr::null_mut::<AllocArray>();
    if elementSize < size_of::<AllocArrayFreeElement>() as usize {
        velvetLog!(c"Elements too small to create an AllocArray!\n".as_ptr(),);
        exit(-(1));
    }
    array = mallocOrExit3(
        1 as size_t,
        size_of::<AllocArray>() as size_t,
        c"AllocArray".as_ptr(),
    ) as *mut AllocArray;
    initAllocArray(array, elementSize, name);
    return array;
}

pub unsafe fn destroyAllocArrayChunks(mut array: *mut AllocArray) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*array).currentBlocks {
        free(*(*array).blocks.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free((*array).blocks as *mut c_void);
}

pub unsafe fn destroyAllocArray(mut array: *mut AllocArray) {
    if !array.is_null() {
        destroyAllocArrayChunks(array);
        #[cfg(feature = "debug-assembly")]
        {
            velvetLog!(c">>> Allocation summary for %s\n".as_ptr(), (*array).name);
            velvetLog!(
                c">>> Alloc'ed %ld bytes\n".as_ptr(),
                (*array).blockSize.wrapping_mul((*array).currentBlocks),
            );
            velvetLog!(
                c">>> Alloc'ed %ld elements\n".as_ptr(),
                (*array).elementsAllocated,
            );
            velvetLog!(
                c">>> Recycled %ld elements\n".as_ptr(),
                (*array).elementsRecycled,
            );
        }
        free(array as *mut c_void);
    }
}

pub unsafe fn allocArrayAllocate(mut array: *mut AllocArray) -> ArrayIdx {
    if !(*array).freeElements.is_null() {
        let mut element: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        element = (*array).freeElements;
        (*array).freeElements = (*element).next;
        #[cfg(feature = "debug-assembly")]
        {
            (*array).elementsRecycled += 1;
        }
        return (*element).idx;
    }
    if (*array).currentElements >= (*array).maxElements {
        if (*array).currentBlocks == (*array).maxBlocks {
            (*array).maxBlocks = ((*array).maxBlocks as c_ulong)
                .wrapping_add(BLOCKS_ALLOC_SIZE as c_ulong)
                as size_t as size_t;
            (*array).blocks = reallocOrExit4(
                (*array).blocks as *mut c_void,
                (*array).maxBlocks,
                size_of::<*mut c_void>() as size_t,
                c"void*".as_ptr(),
            ) as *mut *mut c_void;
        }
        let ref mut fresh7 = *(*array).blocks.offset((*array).currentBlocks as isize);
        *fresh7 = mallocOrExit3(
            (*array).blockSize,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char as *mut c_void;
        (*array).currentBlocks = (*array).currentBlocks.wrapping_add(1);
        (*array).currentElements = 0 as size_t;
    }
    (*array).currentElements = (*array).currentElements.wrapping_add(1);
    #[cfg(not(feature = "very-big-assembly"))]
    if (*array)
        .maxElements
        .wrapping_mul((*array).currentBlocks.wrapping_sub(1 as size_t))
        .wrapping_add((*array).currentElements)
        == UINT32_MAX as size_t
    {
        #[cfg(not(feature = "debug-assembly"))]
        velvetLog!(
            c">>> Reached maximum elements addressable with %i bits\n".as_ptr(),
            INDEX_LENGTH,
        );
        #[cfg(feature = "debug-assembly")]
        velvetLog!(
            c">>> Reached maximum `%s' addressable with %i bits\n".as_ptr(),
            (*array).name,
            INDEX_LENGTH,
        );
        abort();
    }
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsAllocated += 1;
    }
    return (*array)
        .maxElements
        .wrapping_mul((*array).currentBlocks.wrapping_sub(1 as size_t))
        .wrapping_add((*array).currentElements) as ArrayIdx;
}

unsafe fn allocArrayGetElement(mut array: *mut AllocArray, mut idx: ArrayIdx) -> *mut c_void {
    if idx != NULL_IDX as ArrayIdx {
        let i: ArrayIdx = idx.wrapping_sub(1 as ArrayIdx);
        let blockIdx: ArrayIdx = (i as size_t).wrapping_div((*array).maxElements) as ArrayIdx;
        let elementIdx: ArrayIdx = (i as size_t).wrapping_rem((*array).maxElements) as ArrayIdx;
        return (*(*array).blocks.offset(blockIdx as isize) as *mut c_char)
            .offset((elementIdx as size_t).wrapping_mul((*array).elementSize) as isize)
            as *mut c_void;
    }
    return NULL_0;
}

pub unsafe fn allocArrayFree(mut array: *mut AllocArray, mut idx: ArrayIdx) {
    if idx != NULL_IDX as ArrayIdx {
        let mut freeElem: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        freeElem = allocArrayGetElement(array, idx) as *mut AllocArrayFreeElement;
        (*freeElem).idx = idx;
        (*freeElem).next = (*array).freeElements;
        (*array).freeElements = freeElem;
    }
}

#[cfg(feature = "openmp")]
pub const BLOCKS_ALLOC_SHIFT: c_int = 16;

#[cfg(feature = "openmp")]
unsafe fn initAllocArrayArray(
    mut array: *mut AllocArray,
    mut blocks: *mut c_void,
    mut nbBlocks: size_t,
    mut elementSize: size_t,
    mut name: *mut c_char,
    mut nbThreads: c_int,
    mut thisThread: c_int,
) {
    (*array).freeElements = ::core::ptr::null_mut::<AllocArrayFreeElement>();
    (*array).elementSize = elementSize;
    (*array).blockSize = ((1 as c_int as size_t) << BLOCKS_ALLOC_SHIFT).wrapping_mul(elementSize);
    (*array).maxElements = (1 as c_int as size_t) << BLOCKS_ALLOC_SHIFT;
    (*array).maxBlocks = nbBlocks;
    (*array).blocks = blocks as *mut *mut c_void;
    let ref mut fresh8 = *(*array).blocks.offset(thisThread as isize);
    *fresh8 = callocOrExit3(
        (*array).blockSize,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char as *mut c_void;
    (*array).currentBlocks = thisThread as size_t;
    (*array).currentElements = 0 as size_t;
    (*array).nbThreads = nbThreads;
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsRecycled = 0;
        (*array).elementsAllocated = 0;
        (*array).name = name;
    }
}

#[cfg(feature = "openmp")]
pub unsafe fn newAllocArrayArray(
    mut n: c_uint,
    mut elementSize: size_t,
    mut name: *mut c_char,
) -> *mut AllocArray {
    let mut allocArray: *mut AllocArray = ::core::ptr::null_mut::<AllocArray>();
    let mut blocks: *mut *mut c_void = ::core::ptr::null_mut::<*mut c_void>();
    let mut nbBlocks: size_t = 0;
    let mut i: c_int = 0;
    allocArray = callocOrExit3(
        n.wrapping_add(1 as c_uint) as size_t,
        size_of::<AllocArray>() as size_t,
        c"AllocArray".as_ptr(),
    ) as *mut AllocArray;
    // One block less than fits: the very last index would wrap to NULL_IDX.
    nbBlocks = (1 as size_t)
        .checked_shl((INDEX_LENGTH - BLOCKS_ALLOC_SHIFT) as u32)
        .map_or(MAX_BLOCKS, |count| count.min(MAX_BLOCKS))
        - 1;
    blocks = callocOrExit3(
        nbBlocks,
        size_of::<*mut c_void>() as size_t,
        c"void*".as_ptr(),
    ) as *mut *mut c_void;
    i = 0;
    while (i as c_uint) < n {
        initAllocArrayArray(
            allocArray.offset(i as isize),
            blocks as *mut c_void,
            nbBlocks,
            elementSize,
            name,
            n as c_int,
            i,
        );
        i += 1;
    }
    (*allocArray.offset(n as isize)).currentBlocks = n as size_t;
    return allocArray;
}

#[cfg(feature = "openmp")]
pub unsafe fn destroyAllocArrayArray(mut allocArray: *mut AllocArray) {
    let mut i: c_int = 0;
    i = 0;
    while (i as size_t) < (*allocArray.offset(0 as isize)).maxBlocks {
        if !(*(*allocArray.offset(0 as isize)).blocks.offset(i as isize)).is_null() {
            free(*(*allocArray.offset(0 as isize)).blocks.offset(i as isize));
        }
        i += 1;
    }
    free((*allocArray.offset(0 as isize)).blocks as *mut c_void);
    free(allocArray as *mut c_void);
}

#[cfg(feature = "openmp")]
pub unsafe fn allocArrayArrayAllocate(mut array: *mut AllocArray) -> ArrayIdx {
    let mut thread: c_int = omp_get_thread_num();
    let mut lastArray: *mut AllocArray = array.offset((*array).nbThreads as isize);
    array = array.offset(thread as isize);
    if !(*array).freeElements.is_null() {
        let mut element: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        element = (*array).freeElements;
        (*array).freeElements = (*element).next;
        #[cfg(feature = "debug-assembly")]
        {
            (*array).elementsRecycled += 1;
        }
        return (*element).idx;
    }
    if (*array).currentElements >= (*array).maxElements {
        (*array).currentBlocks = crate::omp::critical(|| {
            let block = (*lastArray).currentBlocks;
            (*lastArray).currentBlocks = block.wrapping_add(1);
            block
        });
        if (*array).currentBlocks >= (*array).maxBlocks {
            #[cfg(not(feature = "debug-assembly"))]
            velvetLog!(
                c">>> Reached maximum elements addressable with %i bits\n".as_ptr(),
                INDEX_LENGTH,
            );
            #[cfg(feature = "debug-assembly")]
            velvetLog!(
                c">>> Reached maximum `%s' addressable with %i bits\n".as_ptr(),
                (*array).name,
                INDEX_LENGTH,
            );
            abort();
        }
        let ref mut fresh10 = *(*array).blocks.offset((*array).currentBlocks as isize);
        *fresh10 = callocOrExit3(
            (*array).blockSize,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char as *mut c_void;
        (*array).currentElements = 0 as size_t;
    }
    (*array).currentElements = (*array).currentElements.wrapping_add(1);
    #[cfg(feature = "debug-assembly")]
    {
        (*array).elementsAllocated += 1;
    }
    return (*array)
        .maxElements
        .wrapping_mul((*array).currentBlocks)
        .wrapping_add((*array).currentElements) as ArrayIdx;
}

#[cfg(feature = "openmp")]
pub unsafe fn allocArrayArrayFree(mut array: *mut AllocArray, mut idx: ArrayIdx) {
    if idx != NULL_IDX as ArrayIdx {
        let mut freeElem: *mut AllocArrayFreeElement =
            ::core::ptr::null_mut::<AllocArrayFreeElement>();
        freeElem = allocArrayGetElement(array, idx) as *mut AllocArrayFreeElement;
        (*freeElem).idx = idx;
        (*freeElem).next = (*array).freeElements;
        (*array).freeElements = freeElem;
    }
}

pub use crate::src::allocArray_h::AllocArray_st;
