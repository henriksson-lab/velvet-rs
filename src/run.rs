// Rust translation of Velvet src/run.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::binarySequences::importCnyReadSet;
#[allow(unused_imports)]
use crate::src::kmer::resetWordFilter;
#[allow(unused_imports)]
use crate::src::readSet::{
    destroyReadSet, importReadSet, isCreateBinary, logInstructions, parseDataAndReadFiles,
    setCreateBinary,
};
#[allow(unused_imports)]
use crate::src::splayTable::{
    destroySplayTable, inputSequenceArrayIntoSplayTableAndArchive, newSplayTable,
};
#[allow(unused_imports)]
use crate::src::utility::mallocOrExit3;

pub type __mode_t = c_uint;

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub type Codon = c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub type SplayTable = splayTable_st;

pub const VERSION_NUMBER: c_int = 1;

pub const RELEASE_NUMBER: c_int = 2;

pub const UPDATE_NUMBER: c_int = 10;

unsafe fn printUsage() {
    puts!(c"Usage:".as_ptr());
    puts!(
        c"velvet velveth directory hash_length {[-file_format][-read_type][-separate|-interleaved] filename1 [filename2 ...]} {...} [options]".as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"\tdirectory\t: directory name for output files".as_ptr(),);
    printf!(
        c"\thash_length\t: EITHER an odd integer (if even, it will be decremented) <= %i (if above, will be reduced)\n".as_ptr(),
        MAXKMERLENGTH,
    );
    printf!(
        c"\t\t\t: OR: m,M,s where m and M are odd integers (if not, they will be decremented) with m < M <= %i (if above, will be reduced)\n".as_ptr(),
        MAXKMERLENGTH,
    );
    puts!(
        c"\t\t\t\tand s is a step (even number). Velvet will then hash from k=m up to, but not including, k=M with a step of s".as_ptr(),
    );
    puts!(c"\tfilename\t: path to sequence file or - for standard input".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"File format options:".as_ptr());
    puts!(c"\t-fasta\t-fastq\t-raw\t-fasta.gz\t-fastq.gz\t-raw.gz\t-sam\t-bam\t-fmtAuto".as_ptr(),);
    puts!(
        c"\t(Note: -fmtAuto will detect fasta or fastq, and will try the following programs for decompression : gunzip, pbunzip2, bunzip2".as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"File layout options for paired reads (only for fasta and fastq formats):".as_ptr(),);
    puts!(
        c"\t-interleaved\t: File contains paired reads interleaved in the one file (default)"
            .as_ptr(),
    );
    puts!(c"\t-separate\t: Read 2 separate files for paired reads".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"Read type options:".as_ptr());
    puts!(c"\t-short\t-shortPaired".as_ptr());
    let mut cat: Category = 0;
    cat = 2 as Category;
    while cat as c_int <= CATEGORIES {
        printf!(
            c"\t-short%i\t-shortPaired%i\n".as_ptr(),
            cat as c_int,
            cat as c_int,
        );
        cat += 1;
    }
    puts!(c"\t-long\t-longPaired".as_ptr());
    puts!(c"\t-reference".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"Options:".as_ptr());
    puts!(
        c"\t-strand_specific\t: for strand specific transcriptome sequencing data (default: off)"
            .as_ptr(),
    );
    puts!(
        c"\t-reuse_Sequences\t: reuse Sequences file (or link) already in directory (no need to provide original filenames in this case (default: off)".as_ptr(),
    );
    puts!(
        c"\t-reuse_binary\t: reuse binary sequences file (or link) already in directory (no need to provide original filenames in this case (default: off)".as_ptr(),
    );
    puts!(
        c"\t-noHash\t\t\t: simply prepare Sequences file, do not hash reads or prepare Roadmaps file (default: off)".as_ptr(),
    );
    puts!(c"\t-create_binary  \t: create binary CnyUnifiedSeq file (default: off)".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"Synopsis:".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"- Short single end reads:".as_ptr());
    puts!(c"\tvelvet velveth Assem 29 -short -fastq s_1_sequence.txt".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"- Paired-end short reads (remember to interleave paired reads):".as_ptr(),);
    puts!(c"\tvelvet velveth Assem 31 -shortPaired -fasta interleaved.fna".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"- Paired-end short reads (using separate files for the paired reads)".as_ptr(),);
    puts!(c"\tvelvet velveth Assem 31 -shortPaired -fasta -separate left.fa right.fa".as_ptr(),);
    puts!(c"".as_ptr());
    puts!(c"- Two channels and some long reads:".as_ptr());
    puts!(
        c"\tvelvet velveth Assem 43 -short -fastq unmapped.fna -longPaired -fasta SangerReads.fasta"
            .as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"- Three channels:".as_ptr());
    puts!(
        c"\tvelvet velveth Assem 35 -shortPaired -fasta pe_lib1.fasta -shortPaired2 pe_lib2.fasta -short3 se_lib1.fa".as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"Output:".as_ptr());
    puts!(c"\tdirectory/Roadmaps".as_ptr());
    puts!(c"\tdirectory/Sequences".as_ptr());
    puts!(c"\t\t[Both files are picked up by graph, so please leave them there]".as_ptr(),);
}

/// Links `name` to `target`, unless `target` is itself a link to `name`, which
/// would then be lost.
unsafe fn linkSequences(mut target: *mut c_char, mut name: *mut c_char) {
    let file = std::fs::canonicalize(path(target));
    if file.is_ok() && file.ok() == std::fs::canonicalize(path(name)).ok() {
        return;
    }
    link(target, name);
}

/// Refuses to read the `Sequences` file that this run is about to replace.
unsafe fn checkInputs(mut directory: *mut c_char, mut argc: c_int, mut argv: *mut *mut c_char) {
    let Ok(directory) = std::fs::canonicalize(path(directory)) else {
        return;
    };
    let output = directory.join("Sequences");
    // Of a link only the link itself is replaced.
    let isFile = std::fs::symlink_metadata(&output).is_ok_and(|output| output.is_file());
    for index in 3..argc {
        let input = path(*argv.offset(index as isize));
        let sameName = input.file_name() == output.file_name()
            && input
                .parent()
                .and_then(|parent| std::fs::canonicalize(parent.join(".")).ok())
                .is_some_and(|parent| parent == directory);
        if sameName || isFile && std::fs::canonicalize(&input).is_ok_and(|input| input == output) {
            exitErrorf!(
                EXIT_FAILURE,
                false_0,
                c"%s would be overwritten; use -reuse_Sequences to hash its reads again".as_ptr(),
                *argv.offset(index as isize),
            );
        }
    }
}

pub(crate) unsafe fn main_0(mut argc: c_int, mut argv: *mut *mut c_char) -> c_int {
    let mut allSequences: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut splayTable: *mut SplayTable = ::core::ptr::null_mut::<SplayTable>();
    let mut hashLength: c_int = 0;
    let mut hashLengthStep: c_int = 0;
    let mut hashLengthMax: c_int = 0;
    let mut h: c_int = 0;
    let mut directory: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut filename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut seqFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut baseSeqName: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut buf: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut token: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut double_strand: boolean = true_0 as boolean;
    let mut noHash: boolean = false_0 as boolean;
    let mut multiple_kmers: boolean = false_0 as boolean;
    let mut buffer: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut reuse: boolean = false_0 as boolean;
    if argc < 4 {
        printf!(c"velveth - simple hashing program\n".as_ptr());
        printf!(
            c"Version %i.%i.%2.2i\n".as_ptr(),
            VERSION_NUMBER,
            RELEASE_NUMBER,
            UPDATE_NUMBER,
        );
        printf!(c"\nCopyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)\n".as_ptr(),);
        printf!(
            c"This is free software; see the source for copying conditions.  There is NO\n"
                .as_ptr(),
        );
        printf!(
            c"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n\n"
                .as_ptr(),
        );
        printf!(c"Compilation settings:\n".as_ptr());
        printf!(c"CATEGORIES = %i\n".as_ptr(), CATEGORIES,);
        printf!(c"MAXKMERLENGTH = %i\n".as_ptr(), MAXKMERLENGTH,);
        #[cfg(feature = "openmp")]
        puts!(c"OPENMP".as_ptr());
        #[cfg(feature = "long-sequences")]
        puts!(c"LONGSEQUENCES".as_ptr());
        #[cfg(feature = "big-assembly")]
        puts!(c"BIGASSEMBLY".as_ptr());
        #[cfg(feature = "color")]
        puts!(c"COLOR".as_ptr());
        #[cfg(feature = "debug-assembly")]
        puts!(c"DEBUG".as_ptr());
        printf!(c"\n".as_ptr());
        printUsage();
        return 0;
    }
    buffer = mallocOrExit3(
        strlen(*argv.offset(2 as isize)).wrapping_add(1 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    strcpy(buffer, *argv.offset(2 as isize));
    token = strtok(buffer, c",".as_ptr());
    // Zero is reported as invalid below.
    hashLength = if token.is_null() { 0 } else { atoi(token) };
    token = strtok(::core::ptr::null_mut::<c_char>(), c",".as_ptr());
    if token.is_null() {
        multiple_kmers = false_0 as boolean;
    } else {
        multiple_kmers = true_0 as boolean;
        hashLengthMax = atoi(token);
    }
    token = strtok(::core::ptr::null_mut::<c_char>(), c",".as_ptr());
    if token.is_null() {
        hashLengthStep = 2;
    } else {
        hashLengthStep = atoi(token);
    }
    free(buffer as *mut c_void);
    if hashLength > MAXKMERLENGTH {
        velvetLog!(
            c"Velvet can't handle k-mers as long as %i! We'll stick to %i if you don't mind.\n"
                .as_ptr(),
            hashLength,
            MAXKMERLENGTH,
        );
        hashLength = MAXKMERLENGTH;
    }
    if hashLength <= 0 {
        velvetLog!(
            c"Invalid hash length: %s\n".as_ptr(),
            *argv.offset(2 as isize),
        );
        printUsage();
        return 1;
    }
    if hashLength % 2 == 0 {
        velvetLog!(
            c"Velvet can't work with even length k-mers, such as %i. We'll use %i instead, if you don't mind.\n".as_ptr(),
            hashLength,
            hashLength - 1,
        );
        hashLength -= 1;
    }
    if multiple_kmers != 0 {
        if hashLengthMax > MAXKMERLENGTH + 1 {
            velvetLog!(
                c"Velvet can't handle k-mers as long as %i! We'll stick to %i if you don't mind.\n"
                    .as_ptr(),
                hashLengthMax,
                MAXKMERLENGTH + 1,
            );
            hashLengthMax = MAXKMERLENGTH + 1;
        }
        if hashLengthMax <= hashLength {
            velvetLog!(
                c"hashLengthMin < hashLengthMax is required %s\n".as_ptr(),
                *argv.offset(2 as isize),
            );
            printUsage();
            return 1;
        }
        if hashLengthStep <= 0 {
            velvetLog!(c"Non-positive hash length! Setting it to 2\n".as_ptr(),);
            hashLengthStep = 2;
        }
        // Any step this large only leaves the first length.
        hashLengthStep = hashLengthStep.min(MAXKMERLENGTH + 1);
        if hashLengthStep % 2 == 1 {
            velvetLog!(
                c"Velvet can't work with an odd length k-mer step, such as %i. We'll use %i instead, if you don't mind.\n".as_ptr(),
                hashLengthStep,
                hashLengthStep + 1,
            );
            hashLengthStep += 1;
        }
    } else {
        // Upstream sets this before reducing the hash length, and then goes on
        // to lengths above the maximum.
        hashLengthMax = hashLength + 1;
    }
    let mut argIndex: c_int = 0;
    argIndex = 3;
    while argIndex < argc {
        if strcmp(*argv.offset(argIndex as isize), c"-create_binary".as_ptr()) == 0
            || strcmp(*argv.offset(argIndex as isize), c"-reuse_binary".as_ptr()) == 0
        {
            setCreateBinary(true_0 as boolean);
        }
        if strcmp(
            *argv.offset(argIndex as isize),
            c"-reuse_Sequences".as_ptr(),
        ) == 0
            || strcmp(*argv.offset(argIndex as isize), c"-reuse_binary".as_ptr()) == 0
        {
            reuse = true_0 as boolean;
        }
        argIndex += 1;
    }
    h = hashLength;
    while h < hashLengthMax {
        resetWordFilter(h);
        buf = mallocOrExit3(
            (2 as size_t)
                .wrapping_mul(strlen(*argv.offset(1 as isize)))
                .wrapping_add(500 as size_t),
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        if multiple_kmers != 0 {
            sprintf!(buf, c"%s_%d".as_ptr(), *argv.offset(1 as isize), h,);
            directory = mallocOrExit3(
                strlen(buf).wrapping_add(100 as size_t),
                size_of::<c_char>() as size_t,
                c"char".as_ptr(),
            ) as *mut c_char;
            strcpy(directory, buf);
        } else {
            directory = *argv.offset(1 as isize);
        }
        filename = mallocOrExit3(
            strlen(directory).wrapping_add(100 as size_t),
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        seqFilename = mallocOrExit3(
            strlen(directory).wrapping_add(100 as size_t),
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        baseSeqName = mallocOrExit3(
            100 as size_t,
            size_of::<c_char>() as size_t,
            c"char".as_ptr(),
        ) as *mut c_char;
        if h == hashLength && reuse == 0 {
            checkInputs(directory, argc, argv);
        }
        if !is_directory(directory) {
            mkdir(directory);
        } else {
            sprintf!(buf, c"%s/PreGraph".as_ptr(), directory,);
            remove(buf);
            sprintf!(buf, c"%s/Graph".as_ptr(), directory,);
            remove(buf);
            sprintf!(buf, c"%s/Graph2".as_ptr(), directory,);
            remove(buf);
            sprintf!(buf, c"%s/Graph3".as_ptr(), directory,);
            remove(buf);
            sprintf!(buf, c"%s/Graph4".as_ptr(), directory,);
            remove(buf);
        }
        logInstructions(argc, argv, directory);
        strcpy(seqFilename, directory);
        strcpy(
            baseSeqName,
            if isCreateBinary() != 0 {
                c"/CnyUnifiedSeq".as_ptr()
            } else {
                c"/Sequences".as_ptr()
            },
        );
        strcat(seqFilename, baseSeqName);
        // Before anything is removed: the other style may be all there is.
        if h == hashLength && reuse != 0 && !is_readable(seqFilename) {
            exitErrorf!(
                EXIT_FAILURE,
                true_0 as boolean,
                c"Could not open %s".as_ptr(),
                seqFilename,
            );
        }
        if isCreateBinary() != 0 {
            sprintf!(buf, c"%s/Sequences".as_ptr(), directory,);
            remove(buf);
        } else {
            sprintf!(buf, c"%s/CnyUnifiedSeq".as_ptr(), directory,);
            remove(buf);
            sprintf!(buf, c"%s/CnyUnifiedSeq.names".as_ptr(), directory,);
            remove(buf);
        }
        if reuse == 0 || h != hashLength {
            // It belongs to other reads, and -noHash writes no new one.
            sprintf!(buf, c"%s/Roadmaps".as_ptr(), directory,);
            remove(buf);
        }
        if h == hashLength {
            // A link left by an earlier run over several hash lengths would
            // overwrite the reads of another directory.
            if reuse == 0 {
                remove(seqFilename);
                if isCreateBinary() != 0 {
                    sprintf!(buf, c"%s.names".as_ptr(), seqFilename);
                    remove(buf);
                }
            }
            parseDataAndReadFiles(
                seqFilename,
                argc - 2,
                argv.offset(2 as isize) as *mut *mut c_char,
                &raw mut double_strand,
                &raw mut noHash,
            );
        } else {
            // Upstream runs `rm` and `ln` through a shell, which breaks on
            // names with spaces and executes others.
            sprintf!(
                buf,
                c"%s_%d%s".as_ptr(),
                *argv.offset(1 as isize),
                hashLength,
                baseSeqName,
            );
            linkSequences(buf, seqFilename);
            if isCreateBinary() != 0 {
                strcat(buf, c".names".as_ptr());
                if is_readable(buf) {
                    sprintf!(filename, c"%s.names".as_ptr(), seqFilename);
                    linkSequences(buf, filename);
                }
            }
        }
        if !(noHash != 0) {
            splayTable = newSplayTable(h, double_strand);
            if isCreateBinary() != 0 {
                allSequences = importCnyReadSet(seqFilename);
            } else {
                allSequences = importReadSet(seqFilename);
            }
            velvetLog!(
                c"%li sequences in total.\n".as_ptr(),
                (*allSequences).readCount as c_long,
            );
            strcpy(filename, directory);
            strcat(filename, c"/Roadmaps".as_ptr());
            inputSequenceArrayIntoSplayTableAndArchive(
                allSequences,
                splayTable,
                filename,
                seqFilename,
            );
            destroySplayTable(splayTable);
            if directory != *argv.offset(1 as isize) {
                free(directory as *mut c_void);
            }
            free(filename as *mut c_void);
            free(seqFilename as *mut c_void);
            free(baseSeqName as *mut c_void);
            free(buf as *mut c_void);
            if !allSequences.is_null() {
                destroyReadSet(allSequences);
            }
        }
        h += hashLengthStep;
    }
    return 0;
}

pub use crate::src::kmer_h::MAXKMERLENGTH;

pub use crate::src::globals::CATEGORIES;

pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::splayTable::splayTable_st;
