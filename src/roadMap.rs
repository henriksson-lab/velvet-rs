// Rust translation of Velvet src/roadMap.c. See LICENSE.txt and CREDITS.txt.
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

#[allow(unused_imports)]
use crate::platform::*;
#[allow(unused_imports)]
use crate::src::kmer::resetWordFilter;
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3, reallocOrExit4};

pub use crate::src::globals::boolean;
pub use crate::src::globals::Coordinate;
pub use crate::src::globals::IDnum;
pub use crate::src::globals::ShortLength;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct annotation_st {
    pub position: ShortLength,
    pub start: positionPtr,
    pub finish: positionPtr,
    pub length: ShortLength,
    pub sequenceID: IDnum,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub union positionPtr {
    pub coord: ShortLength,
    pub nodeID: IDnum,
}
pub type Annotation = annotation_st;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct roadmap_st {
    pub annotationCount: ShortLength,
}
pub type RoadMap = roadmap_st;

pub type RoadMapArray = roadMapArray_st;
pub unsafe fn getAnnotationCount(mut rdmap: *mut RoadMap) -> IDnum {
    return (*rdmap).annotationCount as IDnum;
}
pub unsafe fn getFinish(mut annot: *mut Annotation) -> Coordinate {
    return (*annot).finish.coord as Coordinate;
}
pub unsafe fn getAnnotSequenceID(mut annot: *mut Annotation) -> IDnum {
    return (*annot).sequenceID;
}
pub unsafe fn getStart(mut annot: *mut Annotation) -> Coordinate {
    return (*annot).start.coord as Coordinate;
}
pub unsafe fn getPosition(mut annot: *mut Annotation) -> Coordinate {
    return (*annot).position as Coordinate;
}
pub unsafe fn getAnnotationLength(mut annot: *mut Annotation) -> Coordinate {
    if annot.is_null() {
        return 0 as Coordinate;
    }
    return (*annot).length as Coordinate;
}

unsafe fn openRoadMaps(mut filename: *mut c_char) -> *mut FILE {
    let mut file: *mut FILE = fopen(filename, c"r".as_ptr());
    if file.is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            true_0 as boolean,
            c"Could not open %s".as_ptr(),
            filename,
        );
    }
    return file;
}
unsafe fn invalidLine(mut filename: *mut c_char, mut line: *mut c_char) -> ! {
    exitErrorf!(
        EXIT_FAILURE,
        false_0 as boolean,
        c"Invalid line in %s: %s".as_ptr(),
        filename,
        line,
    )
}
unsafe fn readRoadMapID(
    mut filename: *mut c_char,
    mut line: *mut c_char,
    mut sequenceCount: IDnum,
) -> IDnum {
    let mut id: c_long = 0;
    if sscanf!(line, c"%*s %ld\n".as_ptr(), &raw mut id) != 1
        || id < 1
        || id > sequenceCount as c_long
    {
        invalidLine(filename, line);
    }
    return id as IDnum;
}
/// Parses an annotation whose values fit the graph construction's types and
/// whose length is positive.
unsafe fn readAnnotation(
    mut filename: *mut c_char,
    mut line: *mut c_char,
    mut sequenceCount: IDnum,
    mut seqID: *mut c_long,
    mut position: *mut c_longlong,
    mut start: *mut c_longlong,
    mut finish: *mut c_longlong,
) {
    let limit = ShortLength::MAX as c_longlong;
    if sscanf!(
        line,
        c"%ld\t%lld\t%lld\t%lld\n".as_ptr(),
        seqID,
        position,
        start,
        finish,
    ) != 4
        || *seqID == 0
        || (*seqID).unsigned_abs() > sequenceCount as c_ulong
        || !(0..=limit).contains(&*position)
        || !(0..=limit).contains(&*start)
        || !(-1..=limit).contains(&*finish)
        || (*seqID > 0) != (*finish > *start)
        || *finish == *start
        // Both ends of a reverse annotation are later incremented.
        || *seqID < 0 && *start == limit
    {
        invalidLine(filename, line);
    }
}
pub unsafe fn importRoadMapArray(mut filename: *mut c_char) -> *mut RoadMapArray {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: c_int = 100;
    let mut line: *mut c_char = mallocOrExit3(
        maxline as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut seqID: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut nextAnnotation: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
    let mut result: *mut RoadMapArray = mallocOrExit3(
        1 as size_t,
        size_of::<RoadMapArray>() as size_t,
        c"RoadMapArray".as_ptr(),
    ) as *mut RoadMapArray;
    let mut sequenceCount: IDnum = 0;
    let mut annotationCount: IDnum = 0 as IDnum;
    let mut short_var: c_short = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    let mut longlong_var2: c_longlong = 0;
    let mut longlong_var3: c_longlong = 0;
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut thisSeqID: IDnum = 0 as IDnum;
    let mut roadmapCount: IDnum = 0 as IDnum;
    velvetLog!(c"Reading roadmap file %s\n".as_ptr(), filename,);
    file = openRoadMaps(filename);
    if fgets(line, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s incomplete.".as_ptr(),
            filename,
        );
    }
    if sscanf!(
        line,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut (*result).WORDLENGTH,
        &raw mut short_var,
    ) != 4
        || long_var < 0
        || long_var >= IDnum::MAX as c_long
        || long_var2 < 0
        || long_var2 > long_var
    {
        invalidLine(filename, line);
    }
    sequenceCount = long_var as IDnum;
    resetWordFilter((*result).WORDLENGTH);
    (*result).length = sequenceCount;
    (*result).referenceCount = long_var2 as IDnum;
    (*result).array = callocOrExit3(
        sequenceCount as size_t,
        size_of::<RoadMap>() as size_t,
        c"RoadMap".as_ptr(),
    ) as *mut RoadMap;
    (*result).double_strand = short_var as boolean;
    annotationOffset = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as isize) as c_int != 'R' as i32 {
            annotationCount += 1;
            let ref mut fresh6 = *annotationOffset.offset(thisSeqID as isize);
            *fresh6 += 1;
        } else {
            thisSeqID = readRoadMapID(filename, line, sequenceCount);
            roadmapCount += 1;
        }
    }
    // References shorter than a word may have none.
    if roadmapCount < sequenceCount - (*result).referenceCount {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s incomplete.".as_ptr(),
            filename,
        );
    }
    (*result).annotations = callocOrExit3(
        annotationCount as size_t,
        size_of::<Annotation>() as size_t,
        c"Annotation".as_ptr(),
    ) as *mut Annotation;
    nextAnnotation = (*result).annotations;
    fclose(file);
    file = openRoadMaps(filename);
    seqID = 1 as IDnum;
    while seqID <= sequenceCount {
        let ref mut fresh7 = *annotationOffset.offset(seqID as isize);
        *fresh7 = (*fresh7 as c_long
            + *annotationOffset.offset((seqID - 1 as IDnum) as isize) as c_long)
            as Coordinate;
        seqID += 1;
    }
    rdmap = (*result).array.offset(-(1 as isize));
    if fgets(line, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s incomplete.".as_ptr(),
            filename,
        );
    }
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as isize) as c_int == 'R' as i32 {
            thisSeqID = readRoadMapID(filename, line, sequenceCount);
            nextAnnotation = (*result)
                .annotations
                .offset(*annotationOffset.offset((thisSeqID - 1 as IDnum) as isize) as isize);
            rdmap = (*result)
                .array
                .offset(thisSeqID as isize)
                .offset(-(1 as isize));
            if (*rdmap).annotationCount != 0 {
                invalidLine(filename, line);
            }
        } else {
            readAnnotation(
                filename,
                line,
                sequenceCount,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
            );
            seqID = long_var as IDnum;
            position = longlong_var as Coordinate;
            start = longlong_var2 as Coordinate;
            finish = longlong_var3 as Coordinate;
            (*nextAnnotation).sequenceID = seqID;
            (*nextAnnotation).position = position as ShortLength;
            (*nextAnnotation).start.coord = start as ShortLength;
            (*nextAnnotation).finish.coord = finish as ShortLength;
            if seqID > 0 as IDnum {
                (*nextAnnotation).length = (finish - start) as ShortLength;
            } else {
                (*nextAnnotation).length = (start - finish) as ShortLength;
            }
            if rdmap < (*result).array || (*rdmap).annotationCount == ShortLength::MAX {
                invalidLine(filename, line);
            }
            (*rdmap).annotationCount += 1;
            nextAnnotation = nextAnnotation.offset(1);
        }
    }
    velvetLog!(c"%li roadmaps read\n".as_ptr(), sequenceCount as c_long,);
    free(annotationOffset as *mut c_void);
    fclose(file);
    free(line as *mut c_void);
    return result;
}
pub unsafe fn importReferenceRoadMapArray(mut filename: *mut c_char) -> *mut RoadMapArray {
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let maxline: c_int = 100;
    let mut line: *mut c_char = mallocOrExit3(
        maxline as size_t,
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    let mut rdmap: *mut RoadMap = ::core::ptr::null_mut::<RoadMap>();
    let mut rdmapIndex: IDnum = 0 as IDnum;
    let mut seqID: IDnum = 0;
    let mut position: Coordinate = 0;
    let mut start: Coordinate = 0;
    let mut finish: Coordinate = 0;
    let mut nextAnnotation: *mut Annotation = ::core::ptr::null_mut::<Annotation>();
    let mut result: *mut RoadMapArray = mallocOrExit3(
        1 as size_t,
        size_of::<RoadMapArray>() as size_t,
        c"RoadMapArray".as_ptr(),
    ) as *mut RoadMapArray;
    let mut sequenceCount: IDnum = 0;
    let mut annotationCount: IDnum = 0 as IDnum;
    let mut short_var: c_short = 0;
    let mut long_var: c_long = 0;
    let mut long_var2: c_long = 0;
    let mut longlong_var: c_longlong = 0;
    let mut longlong_var2: c_longlong = 0;
    let mut longlong_var3: c_longlong = 0;
    let mut annotationOffset: *mut Coordinate = ::core::ptr::null_mut::<Coordinate>();
    let mut thisSeqID: IDnum = 0 as IDnum;
    let mut roadmapCount: IDnum = 0 as IDnum;
    velvetLog!(c"Reading roadmap file %s\n".as_ptr(), filename,);
    file = openRoadMaps(filename);
    if fgets(line, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s incomplete.".as_ptr(),
            filename,
        );
    }
    if sscanf!(
        line,
        c"%ld\t%ld\t%i\t%hi\n".as_ptr(),
        &raw mut long_var,
        &raw mut long_var2,
        &raw mut (*result).WORDLENGTH,
        &raw mut short_var,
    ) != 4
        || long_var < 0
        || long_var >= IDnum::MAX as c_long
        || long_var2 < 0
        || long_var2 > long_var
    {
        invalidLine(filename, line);
    }
    sequenceCount = long_var as IDnum;
    resetWordFilter((*result).WORDLENGTH);
    (*result).length = sequenceCount;
    (*result).referenceCount = long_var2 as IDnum;
    (*result).array = callocOrExit3(
        sequenceCount as size_t,
        size_of::<RoadMap>() as size_t,
        c"RoadMap".as_ptr(),
    ) as *mut RoadMap;
    (*result).double_strand = short_var as boolean;
    annotationOffset = callocOrExit3(
        (sequenceCount + 1 as IDnum) as size_t,
        size_of::<Coordinate>() as size_t,
        c"Coordinate".as_ptr(),
    ) as *mut Coordinate;
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as isize) as c_int != 'R' as i32 {
            readAnnotation(
                filename,
                line,
                sequenceCount,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
            );
            seqID = long_var as IDnum;
            if seqID <= (*result).referenceCount && seqID >= -(*result).referenceCount {
                annotationCount += 1;
                let ref mut fresh8 = *annotationOffset.offset(thisSeqID as isize);
                *fresh8 += 1;
            }
        } else {
            thisSeqID = readRoadMapID(filename, line, sequenceCount);
            roadmapCount += 1;
        }
    }
    // References shorter than a word may have none.
    if roadmapCount < sequenceCount - (*result).referenceCount {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s incomplete.".as_ptr(),
            filename,
        );
    }
    (*result).annotations = callocOrExit3(
        annotationCount as size_t,
        size_of::<Annotation>() as size_t,
        c"Annotation".as_ptr(),
    ) as *mut Annotation;
    nextAnnotation = (*result).annotations;
    fclose(file);
    file = openRoadMaps(filename);
    seqID = 1 as IDnum;
    while seqID <= sequenceCount {
        let ref mut fresh9 = *annotationOffset.offset(seqID as isize);
        *fresh9 = (*fresh9 as c_long
            + *annotationOffset.offset((seqID - 1 as IDnum) as isize) as c_long)
            as Coordinate;
        seqID += 1;
    }
    rdmap = (*result).array.offset(-(1 as isize));
    if fgets(line, maxline, file).is_null() {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"%s incomplete.".as_ptr(),
            filename,
        );
    }
    while !fgets(line, maxline, file).is_null() {
        if *line.offset(0 as isize) as c_int == 'R' as i32 {
            thisSeqID = readRoadMapID(filename, line, sequenceCount);
            nextAnnotation = (*result)
                .annotations
                .offset(*annotationOffset.offset((thisSeqID - 1 as IDnum) as isize) as isize);
            rdmap = (*result)
                .array
                .offset(thisSeqID as isize)
                .offset(-(1 as isize));
            if (*rdmap).annotationCount != 0 {
                invalidLine(filename, line);
            }
            rdmapIndex += 1;
        } else {
            readAnnotation(
                filename,
                line,
                sequenceCount,
                &raw mut long_var,
                &raw mut longlong_var,
                &raw mut longlong_var2,
                &raw mut longlong_var3,
            );
            seqID = long_var as IDnum;
            if seqID <= (*result).referenceCount && seqID >= -(*result).referenceCount {
                position = longlong_var as Coordinate;
                start = longlong_var2 as Coordinate;
                finish = longlong_var3 as Coordinate;
                (*nextAnnotation).sequenceID = seqID;
                (*nextAnnotation).position = position as ShortLength;
                (*nextAnnotation).start.coord = start as ShortLength;
                (*nextAnnotation).finish.coord = finish as ShortLength;
                if seqID > 0 as IDnum {
                    (*nextAnnotation).length = (finish - start) as ShortLength;
                } else {
                    (*nextAnnotation).length = (start - finish) as ShortLength;
                }
                if rdmap < (*result).array || (*rdmap).annotationCount == ShortLength::MAX {
                    invalidLine(filename, line);
                }
                (*rdmap).annotationCount += 1;
                nextAnnotation = nextAnnotation.offset(1);
            }
        }
    }
    velvetLog!(c"%li roadmaps references\n".as_ptr(), rdmapIndex as c_long,);
    free(annotationOffset as *mut c_void);
    fclose(file);
    free(line as *mut c_void);
    return result;
}
pub unsafe fn getRoadMapInArray(mut array: *mut RoadMapArray, mut index: IDnum) -> *mut RoadMap {
    return (*array).array.offset(index as isize);
}
pub unsafe fn setStartID(mut annot: *mut Annotation, mut nodeID: IDnum) {
    (*annot).start.nodeID = nodeID;
}
pub unsafe fn setFinishID(mut annot: *mut Annotation, mut nodeID: IDnum) {
    (*annot).finish.nodeID = nodeID;
}
pub unsafe fn getStartID(mut annot: *mut Annotation) -> IDnum {
    return (*annot).start.nodeID;
}
pub unsafe fn getFinishID(mut annot: *mut Annotation) -> IDnum {
    return (*annot).finish.nodeID;
}
pub unsafe fn incrementAnnotationCoordinates(mut annot: *mut Annotation) {
    (*annot).start.coord += 1;
    (*annot).finish.coord += 1;
}
pub unsafe fn getNextAnnotation(mut annot: *mut Annotation) -> *mut Annotation {
    return annot.offset(1 as isize);
}
pub unsafe fn getAnnotationInArray(
    mut annot: *mut Annotation,
    mut index: Coordinate,
) -> *mut Annotation {
    return annot.offset(index as isize);
}
/// Gathers roadmaps in memory. Each slot takes those of one contiguous run of sequences,
/// in order, so the lists of the slots follow each other in the result.
pub(crate) struct RoadMapCollector {
    array: *mut RoadMap,
    length: IDnum,
    slots: Vec<AnnotationList>,
}

/// Aligned so that threads do not write to the same cache line.
#[repr(align(128))]
struct AnnotationList {
    annotations: *mut Annotation,
    count: usize,
    capacity: usize,
}

impl AnnotationList {
    unsafe fn reserve(&mut self, count: usize) {
        if count > self.capacity {
            self.capacity = (self.capacity * 2).max(count).max(1024);
            self.annotations = reallocOrExit4(
                self.annotations as *mut c_void,
                self.capacity,
                size_of::<Annotation>(),
                c"Annotation".as_ptr(),
            ) as *mut Annotation;
        }
    }
}

impl RoadMapCollector {
    pub(crate) unsafe fn new(slots: usize, length: IDnum) -> Self {
        let empty = || AnnotationList {
            annotations: ::core::ptr::null_mut(),
            count: 0,
            capacity: 0,
        };
        RoadMapCollector {
            array: callocOrExit3(length as size_t, size_of::<RoadMap>(), c"RoadMap".as_ptr())
                as *mut RoadMap,
            length,
            slots: (0..slots).map(|_| empty()).collect(),
        }
    }

    /// Different threads may call this at once, for different slots.
    pub(crate) unsafe fn add(
        this: *mut Self,
        slot: usize,
        sequence: IDnum,
        match_: IDnum,
        position: Coordinate,
        start: Coordinate,
        finish: Coordinate,
    ) {
        let list = (*(&raw mut (*this).slots)).as_mut_ptr().add(slot);
        (*list).reserve((*list).count + 1);
        (*list).annotations.add((*list).count).write(annotation_st {
            position: position as ShortLength,
            start: positionPtr {
                coord: start as ShortLength,
            },
            finish: positionPtr {
                coord: finish as ShortLength,
            },
            length: (finish - start).abs() as ShortLength,
            sequenceID: match_,
        });
        (*list).count += 1;
        // A read has at most one per base, and its length fits this type.
        (*(*this).array.offset(sequence as isize - 1)).annotationCount += 1;
    }

    /// Moves the annotations of all slots behind those gathered before, which the first
    /// slot holds. The slots must have been filled in the order of the sequences.
    pub(crate) unsafe fn gather(this: *mut Self) {
        let slots = &mut *(&raw mut (*this).slots);
        let total = slots.iter().map(|list| list.count).sum();
        let (first, others) = slots.split_at_mut(1);
        first[0].reserve(total);
        for list in others.iter_mut().filter(|list| list.count > 0) {
            ::core::ptr::copy_nonoverlapping(
                list.annotations,
                first[0].annotations.add(first[0].count),
                list.count,
            );
            first[0].count += list.count;
            list.count = 0;
        }
    }

    pub(crate) unsafe fn finish(
        mut self,
        referenceCount: IDnum,
        WORDLENGTH: c_int,
        double_strand: boolean,
    ) -> *mut RoadMapArray {
        Self::gather(&raw mut self);
        for list in &self.slots[1..] {
            free(list.annotations as *mut c_void);
        }
        let annotations = reallocOrExit4(
            self.slots[0].annotations as *mut c_void,
            self.slots[0].count,
            size_of::<Annotation>(),
            c"Annotation".as_ptr(),
        ) as *mut Annotation;
        let result = mallocOrExit3(1, size_of::<RoadMapArray>(), c"RoadMapArray".as_ptr())
            as *mut RoadMapArray;
        result.write(roadMapArray_st {
            array: self.array,
            annotations,
            length: self.length,
            WORDLENGTH,
            double_strand,
            referenceCount,
        });
        result
    }
}

/// `newPreGraph_pg` uses up its roadmaps, and references need them again later.
pub(crate) unsafe fn copyRoadMapArray(rdmaps: *mut RoadMapArray) -> *mut RoadMapArray {
    unsafe fn copy<T>(from: *const T, count: usize) -> *mut T {
        let to = mallocOrExit3(count, size_of::<T>(), c"roadmap entrie".as_ptr()) as *mut T;
        ::core::ptr::copy_nonoverlapping(from, to, count);
        to
    }
    let length = (*rdmaps).length as usize;
    let count = (0..length)
        .map(|index| (*(*rdmaps).array.add(index)).annotationCount as usize)
        .sum();
    let result = copy(rdmaps, 1);
    (*result).array = copy((*rdmaps).array, length);
    (*result).annotations = copy((*rdmaps).annotations, count);
    result
}

pub unsafe fn destroyRoadMapArray(mut rdmaps: *mut RoadMapArray) {
    free((*rdmaps).array as *mut c_void);
    free((*rdmaps).annotations as *mut c_void);
    free(rdmaps as *mut c_void);
}

pub use crate::src::graphReConstruction::roadMapArray_st;
