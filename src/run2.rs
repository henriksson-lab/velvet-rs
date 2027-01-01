// Rust translation of Velvet src/run2.c. See LICENSE.txt and CREDITS.txt.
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
use crate::src::concatenatedGraph::concatenateGraph;
#[allow(unused_imports)]
use crate::src::concatenatedPreGraph::{clipTips_pg, concatenatePreGraph_pg};
#[allow(unused_imports)]
use crate::src::correctedGraph::{
    clipTipsHard, correctGraph, setMaxDivergence, setMaxGaps, setMaxReadLength,
};
#[allow(unused_imports)]
use crate::src::graph::{
    activateGapMarkers, activateReadStarts, destroyGraph, exportGraph, getWordLength, importGraph,
    readStartsAreActivated, sequenceCount, setInsertLengths,
};
#[allow(unused_imports)]
use crate::src::graphReConstruction::{importConnectedGraph, importPreGraph};
#[allow(unused_imports)]
use crate::src::graphStats::{
    displayGeneralStatistics, estimated_cov, exportAMOSContigs, exportLongNodeMappings,
    exportLongNodeSequences, exportUnusedReads, logFinalStats, removeHighCoverageNodes,
    removeLowArcs, removeLowCoverageNodesAndDenounceDubiousReads, removeLowCoverageReferenceNodes,
    removeLowLongCoverageNodesAndDenounceDubiousReads,
};
#[allow(unused_imports)]
use crate::src::locallyCorrectedGraph::{
    setLocalMaxDivergence, setLocalMaxGaps, setLocalMaxReadLength,
};
#[allow(unused_imports)]
use crate::src::preGraph::{destroyPreGraph_pg, exportPreGraph_pg};
#[allow(unused_imports)]
use crate::src::preGraphConstruction::newPreGraph_pg;
#[allow(unused_imports)]
use crate::src::readCoherentGraph::{isUniqueSolexa, readCoherentGraph, setMultiplicityCutoff};
#[allow(unused_imports)]
use crate::src::readSet::{
    convertSequences, createReadPairingArray, destroyReadSet, detachDubiousReads,
    getSequenceLengths, importReadSet, logInstructions, pairedCategories,
};
#[allow(unused_imports)]
use crate::src::roadMap::importRoadMapArray;
#[allow(unused_imports)]
use crate::src::scaffold::{setPairedExpFraction, setUnreliableConnectionCutoff};
#[allow(unused_imports)]
use crate::src::shortReadPairs::exploitShortReadPairs;
#[allow(unused_imports)]
use crate::src::utility::{callocOrExit3, mallocOrExit3};

pub use crate::src::globals::boolean;

pub use crate::src::globals::IDnum;

pub use crate::src::globals::Coordinate;

pub use crate::src::globals::ShortLength;

pub use crate::src::globals::Quality;

pub use crate::src::globals::Probability;

pub use crate::src::globals::Category;

pub type Codon = c_uchar;

pub type TightString = tString_st;

pub type ReadSet = readSet_st;

pub use crate::src::binarySequences_h::CnyUnifiedSeqFileHeader;

pub type SequencesReader = sequencesReader_st;

pub type Annotation = annotation_st;

pub type RoadMap = roadmap_st;

pub type RoadMapArray = roadMapArray_st;

pub type PreGraph = preGraph_st;

pub type Node = node_st;

pub type Graph = graph_st;

pub const R_OK: c_int = 4;

pub const VERSION_NUMBER: c_int = 1;

pub const RELEASE_NUMBER: c_int = 2;

pub const UPDATE_NUMBER: c_int = 10;

pub const REFERENCE: c_int = 2 * CATEGORIES + 2;

unsafe fn printUsage() {
    puts!(c"Usage:".as_ptr());
    puts!(c"velvet velvetg directory [options]".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"\tdirectory\t\t\t: working directory name".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"Standard options:".as_ptr());
    puts!(
        c"\t-cov_cutoff <floating-point|auto>\t: removal of low coverage nodes AFTER tour bus or allow the system to infer it".as_ptr(),
    );
    puts!(c"\t\t(default: no removal)".as_ptr());
    puts!(
        c"\t-ins_length <integer>\t\t: expected distance between two paired end reads (default: no read pairing)".as_ptr(),
    );
    puts!(
        c"\t-read_trkg <yes|no>\t\t: tracking of short read positions in assembly (default: no tracking)".as_ptr(),
    );
    puts!(
        c"\t-min_contig_lgth <integer>\t: minimum contig length exported to contigs.fa file (default: hash length * 2)".as_ptr(),
    );
    puts!(c"\t-amos_file <yes|no>\t\t: export assembly to AMOS file (default: no export)".as_ptr(),);
    puts!(
        c"\t-exp_cov <floating point|auto>\t: expected coverage of unique regions or allow the system to infer it".as_ptr(),
    );
    puts!(c"\t\t(default: no long or paired-end read resolution)".as_ptr(),);
    puts!(
        c"\t-long_cov_cutoff <floating-point>: removal of nodes with low long-read coverage AFTER tour bus".as_ptr(),
    );
    puts!(c"\t\t(default: no removal)".as_ptr());
    puts!(c"".as_ptr());
    puts!(c"Advanced options:".as_ptr());
    puts!(
        c"\t-ins_length* <integer>\t\t: expected distance between two paired-end reads in the respective short-read dataset (default: no read pairing)".as_ptr(),
    );
    puts!(
        c"\t-ins_length_long <integer>\t: expected distance between two long paired-end reads (default: no read pairing)".as_ptr(),
    );
    puts!(
        c"\t-ins_length*_sd <integer>\t: est. standard deviation of respective dataset (default: 10% of corresponding length)".as_ptr(),
    );
    puts!(c"\t\t[replace '*' by nothing, '2' or '_long' as necessary]".as_ptr(),);
    puts!(
        c"\t-scaffolding <yes|no>\t\t: scaffolding of contigs used paired end information (default: on)".as_ptr(),
    );
    puts!(
        c"\t-max_branch_length <integer>\t: maximum length in base pair of bubble (default: 100)"
            .as_ptr(),
    );
    puts!(
        c"\t-max_divergence <floating-point>: maximum divergence rate between two branches in a bubble (default: 0.2)".as_ptr(),
    );
    puts!(
        c"\t-max_gap_count <integer>\t: maximum number of gaps allowed in the alignment of the two branches of a bubble (default: 3)".as_ptr(),
    );
    puts!(
        c"\t-min_pair_count <integer>\t: minimum number of paired end connections to justify the scaffolding of two long contigs (default: 5)".as_ptr(),
    );
    puts!(
        c"\t-max_coverage <floating point>\t: removal of high coverage nodes AFTER tour bus (default: no removal)".as_ptr(),
    );
    puts!(
        c"\t-coverage_mask <int>\t: minimum coverage required for confident regions of contigs (default: 1)".as_ptr(),
    );
    puts!(
        c"\t-long_mult_cutoff <int>\t\t: minimum number of long reads required to merge contigs (default: 2)".as_ptr(),
    );
    puts!(
        c"\t-unused_reads <yes|no>\t\t: export unused reads in UnusedReads.fa file (default: no)"
            .as_ptr(),
    );
    puts!(
        c"\t-alignments <yes|no>\t\t: export a summary of contig alignment to the reference sequences (default: no)".as_ptr(),
    );
    puts!(
        c"\t-exportFiltered <yes|no>\t: export the long nodes which were eliminated by the coverage filters (default: no)".as_ptr(),
    );
    puts!(
        c"\t-clean <yes|no>\t\t\t: remove all the intermediary files which are useless for recalculation (default : no)".as_ptr(),
    );
    puts!(
        c"\t-very_clean <yes|no>\t\t: remove all the intermediary files (no recalculation possible) (default: no)".as_ptr(),
    );
    puts!(
        c"\t-paired_exp_fraction <double>\t: remove all the paired end connections which less than the specified fraction of the expected count (default: 0.1)".as_ptr(),
    );
    puts!(
        c"\t-shortMatePaired* <yes|no>\t: for mate-pair libraries, indicate that the library might be contaminated with paired-end reads (default no)".as_ptr(),
    );
    puts!(
        c"\t-conserveLong <yes|no>\t\t: preserve sequences with long reads in them (default no)"
            .as_ptr(),
    );
    puts!(c"".as_ptr());
    puts!(c"Output:".as_ptr());
    puts!(
        c"\tdirectory/contigs.fa\t\t: fasta file of contigs longer than twice hash length".as_ptr(),
    );
    puts!(
        c"\tdirectory/stats.txt\t\t: stats file (tab-spaced) useful for determining appropriate coverage cutoff".as_ptr(),
    );
    puts!(
        c"\tdirectory/LastGraph\t\t: special formatted file with all the information on the final graph".as_ptr(),
    );
    puts!(c"\tdirectory/velvet_asm.afg\t: (if requested) AMOS compatible assembly file".as_ptr(),);
}

/// Reads the value of an option. Upstream ignores one that is not a number, and
/// then uses whatever the variable held.
macro_rules! readOption {
    ($option:expr, $value:expr, $format:expr, $target:expr) => {
        if sscanf!($value, $format.as_ptr(), $target) != 1 {
            exitErrorf!(
                EXIT_FAILURE,
                false_0 as boolean,
                c"Invalid value for %s: %s".as_ptr(),
                $option,
                $value,
            );
        }
    };
}

/// The number, from 1 to CATEGORIES, within the name of an option.
unsafe fn optionCategory(arg: *mut c_char, format: *const c_char) -> Category {
    let mut number: c_int = 0;
    sscanf!(arg, format, &raw mut number);
    if number < 1 || number > CATEGORIES {
        velvetLog!(c"Unknown option: %s\n".as_ptr(), arg,);
        crate::src::globals::exit_debug(1);
    }
    number as Category
}

/// The limit keeps squares and sums of lengths within range.
fn isInsertLength(length: Coordinate) -> bool {
    (0..=i32::MAX as Coordinate).contains(&length)
}

/// Files of different runs would otherwise index past each other's arrays.
unsafe fn checkReadCount(sequences: *mut ReadSet, count: IDnum) {
    if (*sequences).readCount != count {
        exitErrorf!(
            EXIT_FAILURE,
            false_0 as boolean,
            c"The sequence file holds %li reads instead of %li; please run velveth again".as_ptr(),
            (*sequences).readCount as c_long,
            count as c_long,
        );
    }
}

/// Writes the graph for later runs. A file cut off at the end of a line can pass
/// for a whole one, so an interrupted run must not leave one under this name.
unsafe fn saveGraph(filename: *mut c_char, graph: *mut Graph, sequences: *mut TightString) {
    let partial = mallocOrExit3(
        strlen(filename).wrapping_add(10 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    strcpy(partial, filename);
    strcat(partial, c".part".as_ptr());
    exportGraph(partial, graph, sequences);
    if let Err(error) = std::fs::rename(path(partial), path(filename)) {
        fail(format!(
            "Could not write to {}: {error}",
            path(filename).display()
        ));
    }
    free(partial as *mut c_void);
}

/// A library of -shortMatePaired joins in at the round of its own number, which
/// can lie beyond the number of paired libraries if others are unpaired or absent.
unsafe fn shadowRounds(sequences: *mut ReadSet, shadows: &[boolean; CATEGORIES as usize]) -> c_int {
    let mut rounds: c_int = 0;
    let mut index: IDnum = 0;
    while index < (*sequences).readCount {
        let category = *(*sequences).categories.offset(index as isize) as c_int;
        if category & 1 != 0
            && category / 2 < CATEGORIES
            && category / 2 >= rounds
            && shadows[(category / 2) as usize] != 0
        {
            rounds = category / 2 + 1;
        }
        index += 1;
    }
    rounds
}

/// The options that apply after the errors in the graph are corrected. Negative
/// numbers stand for what is not given.
pub(crate) struct Settings {
    pub coverageCutoff: c_double,
    pub longCoverageCutoff: c_double,
    pub maxCoverageCutoff: c_double,
    pub expectedCoverage: c_double,
    pub estimateCoverage: boolean,
    pub estimateCutoff: boolean,
    pub minContigLength: Coordinate,
    pub insertLength: [Coordinate; CATEGORIES as usize],
    pub std_dev: [Coordinate; CATEGORIES as usize],
    pub insertLengthLong: Coordinate,
    pub std_dev_long: Coordinate,
    pub shadows: [boolean; CATEGORIES as usize],
    pub scaffolding: boolean,
    pub conserveLong: boolean,
}

/// Sets the insert lengths, and replaces what is to be estimated from the graph.
pub(crate) unsafe fn completeSettings(
    graph: *mut Graph,
    settings: &mut Settings,
    directory: *mut c_char,
) {
    let mut cat: Category = 0;
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        if settings.insertLength[cat as usize] > -(1) as Coordinate
            && settings.std_dev[cat as usize] < 0 as Coordinate
        {
            settings.std_dev[cat as usize] = settings.insertLength[cat as usize] / 10 as Coordinate;
        }
        setInsertLengths(
            graph,
            cat,
            settings.insertLength[cat as usize],
            settings.std_dev[cat as usize],
        );
        cat += 1;
    }
    if settings.insertLengthLong > -(1) as Coordinate && settings.std_dev_long < 0 as Coordinate {
        settings.std_dev_long = settings.insertLengthLong / 10 as Coordinate;
    }
    setInsertLengths(
        graph,
        CATEGORIES as Category,
        settings.insertLengthLong,
        settings.std_dev_long,
    );
    if settings.expectedCoverage < 0 as c_double && settings.estimateCoverage as c_int == true_0 {
        settings.expectedCoverage = estimated_cov(graph, directory);
        if settings.coverageCutoff < 0 as c_double {
            settings.coverageCutoff = settings.expectedCoverage / 2 as c_double;
            settings.estimateCutoff = true_0 as boolean;
        }
    } else {
        settings.estimateCoverage = false_0 as boolean;
        if settings.coverageCutoff < 0 as c_double && settings.estimateCutoff as c_int != 0 {
            settings.coverageCutoff = estimated_cov(graph, directory) / 2 as c_double;
        } else {
            settings.estimateCutoff = false_0 as boolean;
        }
    }
    if settings.coverageCutoff < 0 as c_double {
        velvetLog!(c"WARNING: NO COVERAGE CUTOFF PROVIDED\n".as_ptr(),);
        velvetLog!(c"Velvet will probably leave behind many detectable errors\n".as_ptr(),);
        velvetLog!(
            c"See manual for instructions on how to set the coverage cutoff parameter\n".as_ptr(),
        );
    }
}

/// Applies the coverage cutoffs and resolves repeats. Returns the length from
/// which nodes are contigs, in k-mers.
pub(crate) unsafe fn resolveGraph(
    graph: *mut Graph,
    sequences: *mut ReadSet,
    settings: &Settings,
    exportFilteredNodes: boolean,
    lowCovContigsFilename: *mut c_char,
    highCovContigsFilename: *mut c_char,
) -> Coordinate {
    let mut minContigKmerLength: Coordinate = 0;
    let mut dubious: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut pebbleRounds: c_int = 1;
    if settings.minContigLength < (2 * getWordLength(graph)) as Coordinate {
        minContigKmerLength = getWordLength(graph) as Coordinate;
    } else {
        minContigKmerLength =
            settings.minContigLength - getWordLength(graph) as Coordinate + 1 as Coordinate;
    }
    dubious = removeLowCoverageNodesAndDenounceDubiousReads(
        graph,
        settings.coverageCutoff,
        sequences,
        exportFilteredNodes,
        minContigKmerLength,
        lowCovContigsFilename,
    );
    removeLowLongCoverageNodesAndDenounceDubiousReads(
        graph,
        settings.longCoverageCutoff,
        sequences,
        dubious,
        exportFilteredNodes,
        minContigKmerLength,
        lowCovContigsFilename,
    );
    removeHighCoverageNodes(
        graph,
        settings.maxCoverageCutoff,
        exportFilteredNodes,
        minContigKmerLength,
        highCovContigsFilename,
    );
    clipTipsHard(graph, settings.conserveLong);
    if (*sequences).readCount > 0 as IDnum
        && *(*sequences).categories.offset(0 as isize) as c_int == REFERENCE
    {
        removeLowArcs(graph, settings.coverageCutoff);
    }
    if settings.expectedCoverage > 0 as c_double {
        readCoherentGraph(
            graph,
            Some(isUniqueSolexa as unsafe extern "C" fn(*mut Node) -> boolean),
            settings.expectedCoverage,
            sequences,
        );
        createReadPairingArray(sequences);
        pebbleRounds += pairedCategories(sequences);
        pebbleRounds = pebbleRounds.max(shadowRounds(sequences, &settings.shadows));
        detachDubiousReads(sequences, dubious);
        activateGapMarkers(graph);
        while pebbleRounds > 0 {
            exploitShortReadPairs(
                graph,
                sequences,
                dubious,
                &raw const settings.shadows as *mut boolean,
                settings.scaffolding,
            );
            pebbleRounds -= 1;
        }
    } else {
        velvetLog!(c"WARNING: NO EXPECTED COVERAGE PROVIDED\n".as_ptr(),);
        velvetLog!(c"Velvet will be unable to resolve any repeats\n".as_ptr(),);
        velvetLog!(
            c"See manual for instructions on how to set the expected coverage parameter\n".as_ptr(),
        );
    }
    if !dubious.is_null() {
        free(dubious as *mut c_void);
    }
    concatenateGraph(graph);
    removeLowCoverageReferenceNodes(
        graph,
        settings.coverageCutoff,
        settings.longCoverageCutoff,
        sequences,
    );
    minContigKmerLength
}

pub(crate) unsafe fn main_0(mut argc: c_int, mut argv: *mut *mut c_char) -> c_int {
    let mut sequences: *mut ReadSet = ::core::ptr::null_mut::<ReadSet>();
    let mut rdmaps: *mut RoadMapArray = ::core::ptr::null_mut::<RoadMapArray>();
    let mut preGraph: *mut PreGraph = ::core::ptr::null_mut::<PreGraph>();
    let mut graph: *mut Graph = ::core::ptr::null_mut::<Graph>();
    let mut directory: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut graphFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut connectedGraphFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut preGraphFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut seqFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut roadmapFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut lowCovContigsFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut highCovContigsFilename: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut coverageCutoff: c_double = -(1) as c_double;
    let mut longCoverageCutoff: c_double = -(1) as c_double;
    let mut maxCoverageCutoff: c_double = -(1) as c_double;
    let mut expectedCoverage: c_double = -(1) as c_double;
    let mut minContigLength: Coordinate = -(1) as Coordinate;
    let mut minContigKmerLength: Coordinate = 0;
    let mut insertLength: [Coordinate; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut insertLengthLong: Coordinate = -(1) as Coordinate;
    let mut std_dev: [Coordinate; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut std_dev_long: Coordinate = -(1) as Coordinate;
    let mut accelerationBits: c_short = 24 as c_short;
    let mut readTracking: boolean = false_0 as boolean;
    let mut exportAssembly: boolean = false_0 as boolean;
    let mut unusedReads: boolean = false_0 as boolean;
    let mut estimateCoverage: boolean = false_0 as boolean;
    let mut estimateCutoff: boolean = false_0 as boolean;
    let mut exportAlignments: boolean = false_0 as boolean;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut arg_index: c_int = 0;
    let mut arg_int: c_int = 0;
    let mut arg_double: c_double = 0.;
    let mut arg: *mut c_char = ::core::ptr::null_mut::<c_char>();
    let mut sequenceLengths: *mut ShortLength = ::core::ptr::null_mut::<ShortLength>();
    let mut cat: Category = 0;
    let mut scaffolding: boolean = true_0 as boolean;
    let mut longlong_var: c_longlong = 0;
    let mut exportFilteredNodes: boolean = false_0 as boolean;
    let mut clean: c_int = 0;
    let mut conserveLong: boolean = false_0 as boolean;
    let mut shadows: [boolean; CATEGORIES as usize] = [0; CATEGORIES as usize];
    let mut coverageMask: c_int = 1;
    let mut correctionOptions: boolean = false_0 as boolean;
    let mut conserveLongGiven: boolean = false_0 as boolean;
    let mut graphExists: boolean = false_0 as boolean;
    let mut temporaryPreGraph: boolean = false_0 as boolean;
    let mut roadmapCount: IDnum = 0;
    let mut seqReadInfo: *mut SequencesReader = ::core::ptr::null_mut::<SequencesReader>();
    cat = 0 as Category;
    while (cat as c_int) < CATEGORIES {
        insertLength[cat as usize] = -(1) as Coordinate;
        std_dev[cat as usize] = -(1) as Coordinate;
        shadows[cat as usize] = false_0 as boolean;
        cat += 1;
    }
    if argc == 1 {
        puts!(
            c"velvetg - de Bruijn graph construction, error removal and repeat resolution".as_ptr(),
        );
        printf!(
            c"Version %i.%i.%2.2i\n".as_ptr(),
            VERSION_NUMBER,
            RELEASE_NUMBER,
            UPDATE_NUMBER,
        );
        puts!(c"Copyright 2007, 2008 Daniel Zerbino (zerbino@ebi.ac.uk)".as_ptr(),);
        puts!(
            c"This is free software; see the source for copying conditions.  There is NO".as_ptr(),
        );
        puts!(
            c"warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.".as_ptr(),
        );
        puts!(c"Compilation settings:".as_ptr());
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
        puts!(c"".as_ptr());
        printUsage();
        return 1;
    }
    if strcmp(*argv.offset(1 as isize), c"--help".as_ptr()) == 0 {
        printUsage();
        return 0;
    }
    directory = *argv.offset(1 as isize);
    graphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    connectedGraphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    preGraphFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    roadmapFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    seqFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    lowCovContigsFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    highCovContigsFilename = mallocOrExit3(
        strlen(directory).wrapping_add(100 as size_t),
        size_of::<c_char>() as size_t,
        c"char".as_ptr(),
    ) as *mut c_char;
    arg_index = 2;
    while arg_index < argc {
        let fresh6 = arg_index;
        arg_index = arg_index + 1;
        arg = *argv.offset(fresh6 as isize);
        if arg_index >= argc {
            velvetLog!(c"Unusual number of arguments!\n".as_ptr(),);
            printUsage();
            crate::src::globals::exit_debug(1);
        }
        if strcmp(arg, c"-cov_cutoff".as_ptr()) == 0 {
            if strcmp(*argv.offset(arg_index as isize), c"auto".as_ptr()) == 0 {
                estimateCutoff = true_0 as boolean;
            } else {
                readOption!(
                    arg,
                    *argv.offset(arg_index as isize),
                    c"%lf",
                    &raw mut coverageCutoff
                );
            }
        } else if strcmp(arg, c"-long_cov_cutoff".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lf",
                &raw mut longCoverageCutoff
            );
        } else if strcmp(arg, c"-exp_cov".as_ptr()) == 0 {
            if strcmp(*argv.offset(arg_index as isize), c"auto".as_ptr()) == 0 {
                estimateCoverage = true_0 as boolean;
                readTracking = true_0 as boolean;
            } else {
                readOption!(
                    arg,
                    *argv.offset(arg_index as isize),
                    c"%lf",
                    &raw mut expectedCoverage
                );
                if expectedCoverage > 0 as c_double {
                    readTracking = true_0 as boolean;
                }
            }
        } else if strcmp(arg, c"-ins_length".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            insertLength[0 as usize] = longlong_var as Coordinate;
            if !isInsertLength(insertLength[0 as usize]) {
                velvetLog!(
                    c"Invalid insert length: %lli\n".as_ptr(),
                    insertLength[0 as usize] as c_longlong,
                );
                crate::src::globals::exit_debug(1);
            }
        } else if strcmp(arg, c"-ins_length_sd".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            std_dev[0 as usize] = longlong_var as Coordinate;
            if !isInsertLength(std_dev[0 as usize]) {
                velvetLog!(
                    c"Invalid std deviation: %lli\n".as_ptr(),
                    std_dev[0 as usize] as c_longlong,
                );
                crate::src::globals::exit_debug(1);
            }
        } else if strcmp(arg, c"-ins_length_long".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            insertLengthLong = longlong_var as Coordinate;
            if !isInsertLength(insertLengthLong) {
                velvetLog!(c"Invalid insert length: %lli\n".as_ptr(), insertLengthLong);
                crate::src::globals::exit_debug(1);
            }
        } else if strcmp(arg, c"-ins_length_long_sd".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            std_dev_long = longlong_var as Coordinate;
            if !isInsertLength(std_dev_long) {
                velvetLog!(c"Invalid std deviation: %lli\n".as_ptr(), std_dev_long);
                crate::src::globals::exit_debug(1);
            }
        } else if strncmp(arg, c"-ins_length".as_ptr(), 11 as size_t) == 0
            && strchr(arg, 'd' as i32).is_null()
        {
            cat = optionCategory(arg, c"-ins_length%hi".as_ptr());
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            insertLength[(cat as c_int - 1) as usize] = longlong_var as Coordinate;
            if !isInsertLength(insertLength[(cat as c_int - 1) as usize]) {
                velvetLog!(
                    c"Invalid insert length: %lli\n".as_ptr(),
                    insertLength[(cat as c_int - 1) as usize] as c_longlong,
                );
                crate::src::globals::exit_debug(1);
            }
        } else if strncmp(arg, c"-ins_length".as_ptr(), 11 as size_t) == 0 {
            cat = optionCategory(arg, c"-ins_length%hi_sd".as_ptr());
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            std_dev[(cat as c_int - 1) as usize] = longlong_var as Coordinate;
            if !isInsertLength(std_dev[(cat as c_int - 1) as usize]) {
                velvetLog!(
                    c"Invalid std deviation: %lli\n".as_ptr(),
                    std_dev[(cat as c_int - 1) as usize] as c_longlong,
                );
                crate::src::globals::exit_debug(1);
            }
        } else if strcmp(arg, c"-read_trkg".as_ptr()) == 0 {
            readTracking = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0) as c_int
                as boolean;
        } else if strcmp(arg, c"-scaffolding".as_ptr()) == 0 {
            scaffolding = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0) as c_int
                as boolean;
        } else if strcmp(arg, c"-exportFiltered".as_ptr()) == 0 {
            exportFilteredNodes = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0)
                as c_int as boolean;
        } else if strcmp(arg, c"-amos_file".as_ptr()) == 0 {
            exportAssembly = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0)
                as c_int as boolean;
        } else if strcmp(arg, c"-alignments".as_ptr()) == 0 {
            exportAlignments = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0)
                as c_int as boolean;
        } else if strcmp(arg, c"-min_contig_lgth".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            minContigLength = longlong_var as Coordinate;
        } else if strcmp(arg, c"-coverage_mask".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lli",
                &raw mut longlong_var
            );
            coverageMask = longlong_var as IDnum as c_int;
        } else if strcmp(arg, c"-accel_bits".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%hi",
                &raw mut accelerationBits
            );
            if (accelerationBits as c_int) <= 0 {
                velvetLog!(
                    c"Illegal acceleration parameter: %s\n".as_ptr(),
                    *argv.offset(arg_index as isize),
                );
                printUsage();
                return 1;
            }
        } else if strcmp(arg, c"-max_branch_length".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%i",
                &raw mut arg_int
            );
            setMaxReadLength(arg_int);
            setLocalMaxReadLength(arg_int);
            correctionOptions = true_0 as boolean;
        } else if strcmp(arg, c"-max_divergence".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lf",
                &raw mut arg_double
            );
            setMaxDivergence(arg_double);
            setLocalMaxDivergence(arg_double);
            correctionOptions = true_0 as boolean;
        } else if strcmp(arg, c"-max_gap_count".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%i",
                &raw mut arg_int
            );
            setMaxGaps(arg_int);
            setLocalMaxGaps(arg_int);
            correctionOptions = true_0 as boolean;
        } else if strcmp(arg, c"-min_pair_count".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%i",
                &raw mut arg_int
            );
            setUnreliableConnectionCutoff(arg_int);
        } else if strcmp(arg, c"-max_coverage".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lf",
                &raw mut maxCoverageCutoff
            );
        } else if strcmp(arg, c"-long_mult_cutoff".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%i",
                &raw mut arg_int
            );
            setMultiplicityCutoff(arg_int);
        } else if strcmp(arg, c"-paired_exp_fraction".as_ptr()) == 0 {
            readOption!(
                arg,
                *argv.offset(arg_index as isize),
                c"%lf",
                &raw mut arg_double
            );
            setPairedExpFraction(arg_double);
        } else if strcmp(arg, c"-clean".as_ptr()) == 0 {
            if strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0 {
                clean = clean.max(1);
            }
        } else if strcmp(arg, c"-very_clean".as_ptr()) == 0 {
            if strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0 {
                clean = 2;
            }
        } else if strcmp(arg, c"-conserveLong".as_ptr()) == 0 {
            if strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0 {
                conserveLong = 2 as boolean;
            }
            correctionOptions = true_0 as boolean;
            conserveLongGiven = true_0 as boolean;
        } else if strcmp(arg, c"-unused_reads".as_ptr()) == 0 {
            unusedReads = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0) as c_int
                as boolean;
            if unusedReads != 0 {
                readTracking = true_0 as boolean;
            }
        } else if strcmp(arg, c"-shortMatePaired".as_ptr()) == 0 {
            shadows[0 as usize] = (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0)
                as c_int as boolean;
        } else if strncmp(arg, c"-shortMatePaired".as_ptr(), 16 as size_t) == 0 {
            cat = optionCategory(arg, c"-shortMatePaired%hi".as_ptr());
            shadows[(cat as c_int - 1) as usize] =
                (strcmp(*argv.offset(arg_index as isize), c"yes".as_ptr()) == 0) as c_int
                    as boolean;
        } else if strcmp(arg, c"--help".as_ptr()) == 0 {
            printUsage();
            return 0;
        } else {
            velvetLog!(c"Unknown option: %s;\n".as_ptr(), arg,);
            printUsage();
            return 1;
        }
        arg_index += 1;
    }
    // Whatever the order of the options: these cannot work without
    if unusedReads != 0 || estimateCoverage != 0 || expectedCoverage > 0 as c_double {
        readTracking = true_0 as boolean;
    }
    logInstructions(argc, argv, directory);
    seqReadInfo = callocOrExit3(
        1 as size_t,
        size_of::<SequencesReader>() as size_t,
        c"SequencesReader".as_ptr(),
    ) as *mut SequencesReader;
    strcpy(seqFilename, directory);
    strcat(seqFilename, c"/CnyUnifiedSeq".as_ptr());
    if is_readable(seqFilename) {
        (*seqReadInfo).m_bIsBinary = true_0 as boolean;
    } else {
        (*seqReadInfo).m_bIsBinary = false_0 as boolean;
        strcpy(seqFilename, directory);
        strcat(seqFilename, c"/Sequences".as_ptr());
    }
    (*seqReadInfo).m_seqFilename = seqFilename;
    strcpy(roadmapFilename, directory);
    strcat(roadmapFilename, c"/Roadmaps".as_ptr());
    strcpy(preGraphFilename, directory);
    strcat(preGraphFilename, c"/PreGraph".as_ptr());
    strcpy(connectedGraphFilename, directory);
    strcat(connectedGraphFilename, c"/ConnectedGraph".as_ptr());
    if readTracking == 0 {
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/Graph".as_ptr());
    } else {
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/Graph2".as_ptr());
    }
    strcpy(lowCovContigsFilename, directory);
    strcat(lowCovContigsFilename, c"/lowCoverageContigs.fa".as_ptr());
    strcpy(highCovContigsFilename, directory);
    strcat(highCovContigsFilename, c"/highCoverageContigs.fa".as_ptr());
    file = fopen(graphFilename, c"r".as_ptr());
    graphExists = !file.is_null() as boolean;
    // The errors in that graph are already corrected, and it does not tell with what
    // settings. If some are given, start from a file from before the correction. The
    // graph stays as it is, for later runs without these options.
    if graphExists != 0 && correctionOptions != 0 {
        fclose(file);
        file = ::core::ptr::null_mut::<FILE>();
        velvetLog!(
            c"%s of an earlier run is not used, as settings for error correction are given\n"
                .as_ptr(),
            graphFilename,
        );
    }
    if !file.is_null() {
        fclose(file);
        graph = importGraph(graphFilename);
        // The file lists no read positions if all reads are long
        if readTracking != 0 && readStartsAreActivated(graph) == 0 {
            activateReadStarts(graph);
        }
    } else {
        file = fopen(connectedGraphFilename, c"r".as_ptr());
        if !file.is_null() {
            fclose(file);
            if (*seqReadInfo).m_bIsBinary != 0 {
                sequences = importCnyReadSet(seqFilename);
            } else {
                sequences = importReadSet(seqFilename);
                convertSequences(sequences);
            }
            (*seqReadInfo).m_sequences = sequences;
            graph = importConnectedGraph(
                connectedGraphFilename,
                sequences,
                roadmapFilename,
                readTracking,
                accelerationBits,
            );
            checkReadCount(sequences, sequenceCount(graph));
            sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
            correctGraph(
                graph,
                sequenceLengths,
                (*sequences).categories,
                conserveLong,
            );
            if graphExists == 0 {
                saveGraph(graphFilename, graph, (*sequences).tSequences);
            }
        } else {
            file = fopen(preGraphFilename, c"r".as_ptr());
            // Nor does that file tell whether its tips are removed
            if !file.is_null() && conserveLongGiven != 0 {
                fclose(file);
                file = ::core::ptr::null_mut::<FILE>();
                strcat(preGraphFilename, c".part".as_ptr());
                temporaryPreGraph = true_0 as boolean;
            }
            if !file.is_null() {
                fclose(file);
                if (*seqReadInfo).m_bIsBinary != 0 {
                    sequences = importCnyReadSet(seqFilename);
                } else {
                    sequences = importReadSet(seqFilename);
                    convertSequences(sequences);
                }
                (*seqReadInfo).m_sequences = sequences;
                graph = importPreGraph(
                    preGraphFilename,
                    sequences,
                    roadmapFilename,
                    ::core::ptr::null_mut(),
                    readTracking,
                    accelerationBits,
                );
                checkReadCount(sequences, sequenceCount(graph));
                sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
                correctGraph(
                    graph,
                    sequenceLengths,
                    (*sequences).categories,
                    conserveLong,
                );
                if graphExists == 0 {
                    saveGraph(graphFilename, graph, (*sequences).tSequences);
                }
            } else {
                file = fopen(roadmapFilename, c"r".as_ptr());
                if !file.is_null() {
                    fclose(file);
                    rdmaps = importRoadMapArray(roadmapFilename);
                    roadmapCount = (*rdmaps).length;
                    if (*seqReadInfo).m_bIsBinary != 0 {
                        sequences = importCnyReadSet(seqFilename);
                        checkReadCount(sequences, roadmapCount);
                        (*seqReadInfo).m_sequences = sequences;
                    }
                    preGraph = newPreGraph_pg(rdmaps, seqReadInfo);
                    concatenatePreGraph_pg(preGraph);
                    if conserveLong == 0 {
                        clipTips_pg(preGraph);
                    }
                    exportPreGraph_pg(preGraphFilename, preGraph);
                    destroyPreGraph_pg(preGraph);
                    if (*seqReadInfo).m_bIsBinary == 0 {
                        sequences = importReadSet(seqFilename);
                        checkReadCount(sequences, roadmapCount);
                        convertSequences(sequences);
                        (*seqReadInfo).m_sequences = sequences;
                    }
                    graph = importPreGraph(
                        preGraphFilename,
                        sequences,
                        roadmapFilename,
                        ::core::ptr::null_mut(),
                        readTracking,
                        accelerationBits,
                    );
                    if temporaryPreGraph != 0 {
                        remove(preGraphFilename);
                    }
                    checkReadCount(sequences, sequenceCount(graph));
                    sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
                    correctGraph(
                        graph,
                        sequenceLengths,
                        (*sequences).categories,
                        conserveLong,
                    );
                    if graphExists == 0 {
                        saveGraph(graphFilename, graph, (*sequences).tSequences);
                    }
                } else if graphExists != 0 || temporaryPreGraph != 0 {
                    velvetLog!(
                        c"-max_branch_length, -max_divergence, -max_gap_count and -conserveLong need the files from before the error correction\n".as_ptr(),
                    );
                    velvetLog!(
                        c"%s/%s is missing. Please run velveth again\n".as_ptr(),
                        directory,
                        if temporaryPreGraph != 0 {
                            c"Roadmaps".as_ptr()
                        } else {
                            c"PreGraph".as_ptr()
                        },
                    );
                    crate::src::globals::exit_debug(1);
                } else {
                    velvetLog!(
                        c"No Roadmap file to build upon! Please run velveth (see manual)\n"
                            .as_ptr(),
                    );
                    crate::src::globals::exit_debug(1);
                }
            }
        }
    }
    let mut settings = Settings {
        coverageCutoff,
        longCoverageCutoff,
        maxCoverageCutoff,
        expectedCoverage,
        estimateCoverage,
        estimateCutoff,
        minContigLength,
        insertLength,
        std_dev,
        insertLengthLong,
        std_dev_long,
        shadows,
        scaffolding,
        conserveLong,
    };
    completeSettings(graph, &mut settings, directory);
    if sequences.is_null() {
        if (*seqReadInfo).m_bIsBinary != 0 {
            sequences = importCnyReadSet(seqFilename);
        } else {
            sequences = importReadSet(seqFilename);
            convertSequences(sequences);
        }
        checkReadCount(sequences, sequenceCount(graph));
        (*seqReadInfo).m_sequences = sequences;
    }
    minContigKmerLength = resolveGraph(
        graph,
        sequences,
        &settings,
        exportFilteredNodes,
        lowCovContigsFilename,
        highCovContigsFilename,
    );
    strcpy(graphFilename, directory);
    strcat(graphFilename, c"/contigs.fa".as_ptr());
    sequenceLengths = getSequenceLengths(sequences, getWordLength(graph));
    exportLongNodeSequences(
        graphFilename,
        graph,
        minContigKmerLength,
        sequences,
        sequenceLengths,
        // Without tracking, the coverage by short reads is not known
        if readTracking != 0 {
            coverageMask as IDnum
        } else {
            0 as IDnum
        },
    );
    if exportAlignments != 0 {
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/contig-alignments.psa".as_ptr());
        exportLongNodeMappings(
            graphFilename,
            graph,
            sequences,
            minContigKmerLength,
            seqReadInfo,
        );
    }
    strcpy(graphFilename, directory);
    strcat(graphFilename, c"/stats.txt".as_ptr());
    displayGeneralStatistics(graph, graphFilename, sequences);
    if clean == 0 {
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/LastGraph".as_ptr());
        exportGraph(graphFilename, graph, (*sequences).tSequences);
    }
    if exportAssembly != 0 {
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/velvet_asm.afg".as_ptr());
        exportAMOSContigs(graphFilename, graph, minContigKmerLength, sequences);
    }
    if unusedReads != 0 {
        exportUnusedReads(graph, sequences, minContigKmerLength, directory);
    }
    if settings.estimateCoverage != 0 {
        velvetLog!(
            c"Estimated Coverage = %f\n".as_ptr(),
            settings.expectedCoverage,
        );
    }
    if settings.estimateCutoff != 0 {
        velvetLog!(
            c"Estimated Coverage cutoff = %f\n".as_ptr(),
            settings.coverageCutoff,
        );
    }
    logFinalStats(graph, minContigKmerLength, directory);
    if clean > 0 {
        // With references, a run that switches read tracking needs the roadmaps again,
        // and so does any later run with -conserveLong
        if clean > 1
            || conserveLongGiven == 0
                && ((*sequences).readCount == 0 as IDnum
                    || *(*sequences).categories.offset(0 as isize) as c_int != REFERENCE)
        {
            strcpy(graphFilename, directory);
            strcat(graphFilename, c"/Roadmaps".as_ptr());
            remove(graphFilename);
        }
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/LastGraph".as_ptr());
        remove(graphFilename);
    }
    if clean > 1 {
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/Sequences".as_ptr());
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/Graph2".as_ptr());
        remove(graphFilename);
        strcpy(graphFilename, directory);
        strcat(graphFilename, c"/Graph".as_ptr());
        remove(graphFilename);
    }
    free(sequenceLengths as *mut c_void);
    destroyGraph(graph);
    free(graphFilename as *mut c_void);
    free(connectedGraphFilename as *mut c_void);
    free(preGraphFilename as *mut c_void);
    free(seqFilename as *mut c_void);
    free(roadmapFilename as *mut c_void);
    free(lowCovContigsFilename as *mut c_void);
    free(highCovContigsFilename as *mut c_void);
    destroyReadSet(sequences);
    if !seqReadInfo.is_null() {
        free(seqReadInfo as *mut c_void);
    }
    return 0;
}

pub use crate::src::kmer_h::MAXKMERLENGTH;

pub use crate::src::globals::CATEGORIES;

pub use crate::src::graph::graph_st;
pub use crate::src::graph::node_st;
pub use crate::src::graphReConstruction::roadMapArray_st;
pub use crate::src::graphStats::readSet_st;
pub use crate::src::graphStats::sequencesReader_st;
pub use crate::src::graphStats::tString_st;
pub use crate::src::preGraph::preGraph_st;
pub use crate::src::roadMap::annotation_st;
pub use crate::src::roadMap::roadmap_st;
