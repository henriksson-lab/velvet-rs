// Rust translation of Velvet src/recycleBin.c. See LICENSE.txt and CREDITS.txt.
/*
Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)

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
/****************************************************************\
*                                                                *
*  Efficient Memory Allocation Routines                          *
*                                                                *
*  Guy St.C. Slater..   mailto:guy@ebi.ac.uk                     *
*  Copyright (C) 2000-2005.  All Rights Reserved.                *
*                                                                *
*  This source code is distributed under the terms of the        *
*  GNU Lesser General Public License. See the file COPYING       *
*  or http://www.fsf.org/copyleft/lesser.html for details        *
*                                                                *
*  If you use this code, please keep this notice intact.         *
*                                                                *
\****************************************************************/

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::utility::mallocOrExit3;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct recycleBin_st {
    pub chunk_list: *mut Chunk,
    pub recycle: *mut RecycleBin_Node,
    pub node_size: size_t,
    pub chunk_pos: c_int,
    pub nodes_per_chunk: c_int,
}

#[derive(Copy, Clone)]
// Overlays elements of any size, so it may be misaligned.
#[repr(C, packed)]
pub struct RecycleBin_Node {
    pub next: *mut RecycleBin_Node,
}

pub type Chunk = chunk_st;

#[derive(Copy, Clone)]
// The elements follow, which may need more than a 32-bit pointer.
#[repr(C, align(8))]
pub struct chunk_st {
    pub next: *mut chunk_st,
}

pub type RecycleBin = recycleBin_st;

unsafe fn initRecycleBin(
    mut recycleBin: *mut RecycleBin,
    mut node_size: size_t,
    mut nodes_per_chunk: c_int,
) {
    let mut chunckSize: size_t = 0;
    let mut allocSize: size_t = 0;
    chunckSize = (size_of::<Chunk>() as usize)
        .wrapping_add((nodes_per_chunk as usize).wrapping_mul(node_size as usize))
        as size_t;
    allocSize = 1 as size_t;
    while allocSize < chunckSize {
        allocSize <<= 1 as c_int;
    }
    nodes_per_chunk = allocSize
        .wrapping_sub(size_of::<Chunk>() as size_t)
        .wrapping_div(node_size) as c_int;
    (*recycleBin).chunk_list = ::core::ptr::null_mut::<Chunk>();
    (*recycleBin).chunk_pos = nodes_per_chunk;
    (*recycleBin).nodes_per_chunk = nodes_per_chunk;
    (*recycleBin).node_size = node_size;
    (*recycleBin).recycle = ::core::ptr::null_mut::<RecycleBin_Node>();
}

pub unsafe fn newRecycleBin(mut node_size: size_t, mut nodes_per_chunk: c_int) -> *mut RecycleBin {
    let mut recycleBin: *mut RecycleBin = ::core::ptr::null_mut::<RecycleBin>();
    if node_size < size_of::<RecycleBin_Node>() as usize {
        velvetLog!(c"Too small elements to create a recycle bin!\n".as_ptr(),);
        crate::src::globals::exit_debug(-(1));
    }
    recycleBin = mallocOrExit3(
        1 as size_t,
        size_of::<RecycleBin>() as size_t,
        c"RecycleBin".as_ptr(),
    ) as *mut RecycleBin;
    initRecycleBin(recycleBin, node_size, nodes_per_chunk);
    return recycleBin;
}

unsafe fn destroyRecycleBinChunks(mut recycleBin: *mut RecycleBin) {
    while !(*recycleBin).chunk_list.is_null() {
        let mut chunk: *mut Chunk = ::core::ptr::null_mut::<Chunk>();
        chunk = (*recycleBin).chunk_list;
        (*recycleBin).chunk_list = (*(*recycleBin).chunk_list).next as *mut Chunk;
        free(chunk as *mut c_void);
    }
}

pub unsafe fn destroyRecycleBin(mut recycleBin: *mut RecycleBin) {
    if recycleBin.is_null() {
        return;
    }
    destroyRecycleBinChunks(recycleBin);
    free(recycleBin as *mut c_void);
}

pub unsafe fn allocatePointer(mut recycle_bin: *mut RecycleBin) -> *mut c_void {
    let mut node: *mut RecycleBin_Node = ::core::ptr::null_mut::<RecycleBin_Node>();
    let mut chunk: *mut Chunk = ::core::ptr::null_mut::<Chunk>();
    if recycle_bin.is_null() {
        velvetLog!(c"Null recycle bin!\n".as_ptr());
        crate::src::globals::exit_debug(-(1));
    }
    if !(*recycle_bin).recycle.is_null() {
        node = (*recycle_bin).recycle;
        (*recycle_bin).recycle = (*node).next as *mut RecycleBin_Node;
        return node as *mut c_void;
    }
    if (*recycle_bin).chunk_pos == (*recycle_bin).nodes_per_chunk {
        chunk = malloc((size_of::<Chunk>() as size_t).wrapping_add(
            ((*recycle_bin).nodes_per_chunk as size_t).wrapping_mul((*recycle_bin).node_size),
        )) as *mut Chunk;
        if chunk.is_null() {
            velvetLog!(c"No more memory for memory chunk!\n".as_ptr(),);
            crate::src::globals::exit_debug(-(1));
        }
        (*chunk).next = (*recycle_bin).chunk_list as *mut chunk_st;
        (*recycle_bin).chunk_list = chunk;
        (*recycle_bin).chunk_pos = 1;
        return (chunk as *mut c_void as size_t).wrapping_add(size_of::<Chunk>() as size_t)
            as *mut RecycleBin_Node as *mut c_void;
    }
    chunk = (*recycle_bin).chunk_list;
    let fresh6 = (*recycle_bin).chunk_pos;
    (*recycle_bin).chunk_pos = (*recycle_bin).chunk_pos + 1;
    return (chunk as *mut c_void as size_t)
        .wrapping_add(size_of::<Chunk>() as size_t)
        .wrapping_add((*recycle_bin).node_size.wrapping_mul(fresh6 as size_t))
        as *mut RecycleBin_Node as *mut c_void;
}

pub unsafe fn deallocatePointer(mut recycle_bin: *mut RecycleBin, mut data: *mut c_void) {
    let mut node: *mut RecycleBin_Node = data as *mut RecycleBin_Node;
    (*node).next = (*recycle_bin).recycle as *mut RecycleBin_Node;
    (*recycle_bin).recycle = node;
}

#[cfg(feature = "openmp")]
pub unsafe fn newRecycleBinArray(
    mut n: c_uint,
    mut node_size: size_t,
    mut nodes_per_chunk: c_int,
) -> *mut RecycleBin {
    let mut recycleBin: *mut RecycleBin = ::core::ptr::null_mut::<RecycleBin>();
    let mut i: c_int = 0;
    recycleBin = mallocOrExit3(
        n.wrapping_add(1 as c_uint) as size_t,
        size_of::<RecycleBin>() as size_t,
        c"RecycleBin".as_ptr(),
    ) as *mut RecycleBin;
    i = 0;
    while (i as c_uint) < n {
        initRecycleBin(recycleBin.offset(i as isize), node_size, nodes_per_chunk);
        i += 1;
    }
    (*recycleBin.offset(n as isize)).node_size = 0 as size_t;
    return recycleBin;
}

#[cfg(feature = "openmp")]
pub unsafe fn destroyRecycleBinArray(mut recycleBin: *mut RecycleBin) {
    let mut i: c_int = 0;
    i = 0;
    while (*recycleBin.offset(i as isize)).node_size != 0 as size_t {
        destroyRecycleBinChunks(recycleBin.offset(i as isize));
        i += 1;
    }
    free(recycleBin as *mut c_void);
}

#[cfg(feature = "openmp")]
pub unsafe fn getRecycleBinInArray(
    mut recycleBin: *mut RecycleBin,
    mut position: c_int,
) -> *mut RecycleBin {
    return recycleBin.offset(position as isize);
}
