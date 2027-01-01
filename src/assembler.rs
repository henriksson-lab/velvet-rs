//! Assembles reads in memory: the steps of `velveth` and `velvetg` without files.
use crate::platform::{create_in_memory, delete_from_memory, free};
use crate::reads::{Library, Reads, SHORT_LIBRARIES};
use crate::src::concatenatedPreGraph::{clipTips_pg, concatenatePreGraph_pg};
use crate::src::correctedGraph::{correctGraph, setMaxDivergence, setMaxGaps, setMaxReadLength};
use crate::src::globals::{boolean, Coordinate, IDnum, MAXKMERLENGTH};
use crate::src::graph::{destroyGraph, nodeCount, sortArcs};
use crate::src::graphReConstruction::importPreGraph;
use crate::src::graphStats::{
    findUsedReads, longNodeSequences, maxLength, n50, sequencesReader_st, totalAssemblyLength,
};
use crate::src::kmer::resetWordFilter;
use crate::src::locallyCorrectedGraph::{
    setLocalMaxDivergence, setLocalMaxGaps, setLocalMaxReadLength,
};
use crate::src::preGraph::{destroyPreGraph_pg, exportPreGraph_pg};
use crate::src::preGraphConstruction::newPreGraph_pg;
use crate::src::readCoherentGraph::setMultiplicityCutoff;
use crate::src::readSet::{destroyReadSet, getSequenceLengths};
use crate::src::roadMap::copyRoadMapArray;
use crate::src::run2::{completeSettings, resolveGraph, Settings};
use crate::src::scaffold::{setPairedExpFraction, setUnreliableConnectionCutoff};
use crate::src::splayTable::{collectRoadMaps, destroySplayTable, newSplayTable};
use crate::Error;
use std::ptr::null_mut;

/// The longest k-mers this build can use. The environment variable
/// `VELVET_MAX_KMER_LENGTH` sets it at build time.
pub const MAX_KMER_LENGTH: usize = MAXKMERLENGTH as usize;

/// A k-mer coverage, given or estimated from the reads.
///
/// Reads of length L that cover each base C times cover each k-mer
/// C × (L − k + 1) / L times.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coverage {
    /// The length-weighted median over the graph, or half of that for a cutoff.
    Auto,
    Value(f64),
}

/// The settings of an assembly, with the defaults of `velvetg`.
///
/// Only one assembly runs at a time within a process, and others wait for it,
/// because the translated code keeps its state in global variables. The feature
/// `openmp` makes one assembly use several threads, as many as the environment
/// variable `OMP_NUM_THREADS` says or there are processors. Their number does not
/// change the result.
#[derive(Debug, Clone)]
pub struct Assembler {
    kmer_length: usize,
    strand_specific: bool,
    coverage_cutoff: Option<Coverage>,
    long_coverage_cutoff: Option<f64>,
    max_coverage: Option<f64>,
    expected_coverage: Option<Coverage>,
    min_contig_length: usize,
    /// Mean and standard deviation; long reads come last.
    insert_lengths: [Option<(u32, Option<u32>)>; SHORT_LIBRARIES + 1],
    mate_pairs: [bool; SHORT_LIBRARIES],
    scaffolding: bool,
    track_reads: bool,
    coverage_mask: u32,
    max_branch_length: Option<u32>,
    max_divergence: Option<f64>,
    max_gap_count: Option<u32>,
    min_pair_count: Option<u32>,
    long_multiplicity_cutoff: Option<u32>,
    paired_expected_fraction: Option<f64>,
    conserve_long: bool,
    /// The first setting for a library that does not exist.
    unknown_library: Option<Library>,
}

/// The result of [`Assembler::assemble`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Assembly {
    pub contigs: Vec<Contig>,
    /// The graph the contigs come from, which has shorter nodes as well.
    pub graph: Graph,
    /// The coverage cutoff that was applied.
    pub coverage_cutoff: Option<f64>,
    /// The expected coverage that was used to resolve repeats.
    pub expected_coverage: Option<f64>,
    /// The positions in [`Reads`] of what is in no contig, in order. Known if
    /// [`Assembler::track_reads`] or [`Assembler::expected_coverage`] is set.
    pub unused_reads: Option<Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Contig {
    /// The number of its node in the graph, by which `velvetg` names it.
    pub node: usize,
    /// `N` stands for gaps between scaffolded contigs. Lower case letters are
    /// covered by fewer reads than [`Assembler::coverage_mask`].
    pub sequence: Vec<u8>,
    /// How many reads cover each k-mer on average.
    pub coverage: f64,
}

/// Summary of the final graph. A node of n k-mers has n + k − 1 bases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Graph {
    pub nodes: usize,
    /// Half of all k-mers are in nodes of at least this many k-mers.
    pub n50: usize,
    /// K-mers of the longest node.
    pub longest: usize,
    /// K-mers of all nodes.
    pub total: usize,
}

impl Assembler {
    /// `kmer_length` must be odd, at most [`MAX_KMER_LENGTH`], and shorter than
    /// the reads.
    pub fn new(kmer_length: usize) -> Self {
        Assembler {
            kmer_length,
            strand_specific: false,
            coverage_cutoff: None,
            long_coverage_cutoff: None,
            max_coverage: None,
            expected_coverage: None,
            min_contig_length: 0,
            insert_lengths: [None; SHORT_LIBRARIES + 1],
            mate_pairs: [false; SHORT_LIBRARIES],
            scaffolding: true,
            track_reads: false,
            coverage_mask: 1,
            max_branch_length: None,
            max_divergence: None,
            max_gap_count: None,
            min_pair_count: None,
            long_multiplicity_cutoff: None,
            paired_expected_fraction: None,
            conserve_long: false,
            unknown_library: None,
        }
    }

    /// Keeps the strands apart, for transcripts sequenced from a known strand.
    pub fn strand_specific(mut self, yes: bool) -> Self {
        self.strand_specific = yes;
        self
    }

    /// Removes nodes with less coverage by short reads, which are likely errors.
    pub fn coverage_cutoff(mut self, coverage: Coverage) -> Self {
        self.coverage_cutoff = Some(coverage);
        self
    }

    /// Removes nodes with less coverage by long reads.
    pub fn long_coverage_cutoff(mut self, coverage: f64) -> Self {
        self.long_coverage_cutoff = Some(coverage);
        self
    }

    /// Removes nodes with more coverage.
    pub fn max_coverage(mut self, coverage: f64) -> Self {
        self.max_coverage = Some(coverage);
        self
    }

    /// The coverage of sequence that occurs once in the genome. Without it, neither
    /// long reads nor pairs are used to resolve repeats. [`Coverage::Auto`] also
    /// sets the coverage cutoff, if there is none.
    pub fn expected_coverage(mut self, coverage: Coverage) -> Self {
        self.expected_coverage = Some(coverage);
        self
    }

    /// Leaves out shorter contigs. The least and the default is twice the k-mer length.
    pub fn min_contig_length(mut self, bases: usize) -> Self {
        self.min_contig_length = bases;
        self
    }

    /// The length of the fragments whose ends are the pairs of a library, reads
    /// included. Without it, its pairs are used as single reads. The standard
    /// deviation is a tenth of the mean by default.
    pub fn insert_length(
        mut self,
        library: Library,
        mean: u32,
        standard_deviation: Option<u32>,
    ) -> Self {
        let index = match library {
            Library::Short(number) if number < SHORT_LIBRARIES => number,
            Library::Long => SHORT_LIBRARIES,
            _ => {
                self.unknown_library.get_or_insert(library);
                return self;
            }
        };
        self.insert_lengths[index] = Some((mean, standard_deviation));
        self
    }

    /// Marks a library of short reads as mate pairs, among which there can be
    /// ordinary pairs with a short insert.
    pub fn mate_pairs(mut self, library: Library) -> Self {
        match library {
            Library::Short(number) if number < SHORT_LIBRARIES => self.mate_pairs[number] = true,
            _ => {
                self.unknown_library.get_or_insert(library);
            }
        }
        self
    }

    /// Whether pairs may join contigs across gaps. They do by default.
    pub fn scaffolding(mut self, yes: bool) -> Self {
        self.scaffolding = yes;
        self
    }

    /// Follows short reads through the graph even if no expected coverage is given,
    /// for [`Assembly::unused_reads`] and [`Assembler::coverage_mask`].
    pub fn track_reads(mut self, yes: bool) -> Self {
        self.track_reads = yes;
        self
    }

    /// Contigs are in lower case where fewer reads cover them; 1 by default. This
    /// needs [`Assembler::track_reads`] or [`Assembler::expected_coverage`].
    pub fn coverage_mask(mut self, reads: u32) -> Self {
        self.coverage_mask = reads;
        self
    }

    /// The longest bubble to simplify, in bases; 100 by default.
    pub fn max_branch_length(mut self, bases: u32) -> Self {
        self.max_branch_length = Some(bases);
        self
    }

    /// How much the branches of a bubble may differ, from 0 to 1; 0.2 by default.
    pub fn max_divergence(mut self, fraction: f64) -> Self {
        self.max_divergence = Some(fraction);
        self
    }

    /// The most gaps in the alignment of two branches of a bubble; 3 by default.
    pub fn max_gap_count(mut self, gaps: u32) -> Self {
        self.max_gap_count = Some(gaps);
        self
    }

    /// The fewest pairs that join two long contigs; 5 by default.
    pub fn min_pair_count(mut self, pairs: u32) -> Self {
        self.min_pair_count = Some(pairs);
        self
    }

    /// The fewest long reads that join two contigs; 2 by default.
    pub fn long_multiplicity_cutoff(mut self, reads: u32) -> Self {
        self.long_multiplicity_cutoff = Some(reads);
        self
    }

    /// Ignores connections with fewer pairs than this fraction of the expected
    /// number; 0.1 by default.
    pub fn paired_expected_fraction(mut self, fraction: f64) -> Self {
        self.paired_expected_fraction = Some(fraction);
        self
    }

    /// Keeps nodes that long reads go through.
    pub fn conserve_long(mut self, yes: bool) -> Self {
        self.conserve_long = yes;
        self
    }

    /// Assembles the reads, which can be used again, for example with another
    /// k-mer length.
    ///
    /// Errors in the translated code are passed on by unwinding. Where a panic
    /// aborts, as with `panic = "abort"` and on WebAssembly, they end the process.
    /// The settings and the reads are checked without that.
    pub fn assemble(&self, reads: &Reads) -> Result<Assembly, Error> {
        self.check()?;
        if reads.is_empty() {
            return Ok(Assembly {
                contigs: Vec::new(),
                graph: Graph::default(),
                coverage_cutoff: None,
                expected_coverage: None,
                unused_reads: self.tracks_reads().then(Vec::new),
            });
        }
        // SAFETY: the settings are valid, and the result holds no pointers.
        unsafe { crate::api::run(true, || self.run(reads)) }
    }

    fn check(&self) -> Result<(), Error> {
        if self.kmer_length % 2 == 0 || self.kmer_length > MAX_KMER_LENGTH {
            return Err(Error::new(format!(
                "the k-mer length must be odd and at most {MAX_KMER_LENGTH} in this build, not {}",
                self.kmer_length
            )));
        }
        if let Some(library) = self.unknown_library {
            return Err(Error::new(format!(
                "{library:?} is no library of pairs, or beyond the {SHORT_LIBRARIES} short read \
                 libraries of this build"
            )));
        }
        let value = |coverage| match coverage {
            Some(Coverage::Value(value)) => Some(value),
            _ => None,
        };
        for (name, value, limit) in [
            ("coverage cutoff", value(self.coverage_cutoff), f64::MAX),
            ("expected coverage", value(self.expected_coverage), f64::MAX),
            ("long coverage cutoff", self.long_coverage_cutoff, f64::MAX),
            ("maximum coverage", self.max_coverage, f64::MAX),
            ("maximum divergence", self.max_divergence, 1.0),
            (
                "paired expected fraction",
                self.paired_expected_fraction,
                f64::MAX,
            ),
        ] {
            if let Some(value) = value.filter(|value| !(0.0..=limit).contains(value)) {
                return Err(Error::new(format!("invalid {name}: {value}")));
            }
        }
        let lengths = self.insert_lengths.iter().flatten();
        let counts = [
            Some(self.coverage_mask),
            self.max_branch_length,
            self.max_gap_count,
            self.min_pair_count,
            self.long_multiplicity_cutoff,
        ];
        for number in (lengths.flat_map(|&(mean, deviation)| [Some(mean), deviation]))
            .chain(counts)
            .flatten()
        {
            if number > i32::MAX as u32 {
                return Err(Error::new(format!("{number} is out of range")));
            }
        }
        Ok(())
    }

    fn tracks_reads(&self) -> bool {
        self.track_reads
            || match self.expected_coverage {
                Some(Coverage::Value(coverage)) => coverage > 0.0,
                Some(Coverage::Auto) => true,
                None => false,
            }
    }

    fn settings(&self) -> Settings {
        let value = |coverage| match coverage {
            Some(Coverage::Value(value)) => value,
            _ => -1.0,
        };
        let auto = |coverage| (coverage == Some(Coverage::Auto)) as boolean;
        let mean = |length: Option<(u32, _)>| length.map_or(-1, |(mean, _)| mean.into());
        let deviation = |length: Option<(_, Option<u32>)>| {
            length
                .and_then(|(_, deviation)| deviation)
                .map_or(-1, Coordinate::from)
        };
        let [short @ .., long] = self.insert_lengths;
        Settings {
            coverageCutoff: value(self.coverage_cutoff),
            longCoverageCutoff: self.long_coverage_cutoff.unwrap_or(-1.0),
            maxCoverageCutoff: self.max_coverage.unwrap_or(-1.0),
            expectedCoverage: value(self.expected_coverage),
            estimateCoverage: auto(self.expected_coverage),
            estimateCutoff: auto(self.coverage_cutoff),
            minContigLength: self.min_contig_length.min(i32::MAX as usize) as Coordinate,
            insertLength: short.map(mean),
            std_dev: short.map(deviation),
            insertLengthLong: mean(long),
            std_dev_long: deviation(long),
            shadows: self.mate_pairs.map(boolean::from),
            scaffolding: self.scaffolding.into(),
            conserveLong: self.conserve_long.into(),
        }
    }

    /// Sets the options that the translated code keeps in global variables.
    unsafe fn set_globals(&self) {
        resetWordFilter(self.kmer_length as i32);
        if let Some(length) = self.max_branch_length {
            setMaxReadLength(length as i32);
            setLocalMaxReadLength(length as i32);
        }
        if let Some(divergence) = self.max_divergence {
            setMaxDivergence(divergence);
            setLocalMaxDivergence(divergence);
        }
        if let Some(gaps) = self.max_gap_count {
            setMaxGaps(gaps as i32);
            setLocalMaxGaps(gaps as i32);
        }
        if let Some(pairs) = self.min_pair_count {
            setUnreliableConnectionCutoff(pairs as i32);
        }
        if let Some(reads) = self.long_multiplicity_cutoff {
            setMultiplicityCutoff(reads as i32);
        }
        if let Some(fraction) = self.paired_expected_fraction {
            setPairedExpFraction(fraction);
        }
    }

    unsafe fn run(&self, reads: &Reads) -> Assembly {
        self.set_globals();
        let mut settings = self.settings();
        let sequences = reads.read_set();

        // velveth
        let table = newSplayTable(self.kmer_length as i32, (!self.strand_specific).into());
        let roadmaps = collectRoadMaps(sequences, table, reads.masks());
        destroySplayTable(table);

        // velvetg
        let kept_roadmaps = match reads.references() {
            0 => null_mut(),
            _ => copyRoadMapArray(roadmaps),
        };
        let mut reader: sequencesReader_st = std::mem::zeroed();
        reader.m_bIsBinary = 1;
        reader.m_sequences = sequences;
        let pre_graph = newPreGraph_pg(roadmaps, &raw mut reader);
        concatenatePreGraph_pg(pre_graph);
        if !self.conserve_long {
            clipTips_pg(pre_graph);
        }
        let name = c"PreGraph".as_ptr().cast_mut();
        create_in_memory(name);
        exportPreGraph_pg(name, pre_graph);
        destroyPreGraph_pg(pre_graph);
        let graph = importPreGraph(
            name,
            sequences,
            null_mut(),
            kept_roadmaps,
            self.tracks_reads().into(),
            24,
        );
        delete_from_memory();
        let lengths = getSequenceLengths(sequences, self.kmer_length as i32);
        correctGraph(
            graph,
            lengths,
            (*sequences).categories,
            settings.conserveLong,
        );
        // The program does this when it saves the graph.
        sortArcs(graph);
        completeSettings(graph, &mut settings, null_mut());
        let min_length = resolveGraph(graph, sequences, &settings, 0, null_mut(), null_mut());

        let lengths = getSequenceLengths(sequences, self.kmer_length as i32);
        let mask = match self.tracks_reads() {
            true => self.coverage_mask as IDnum,
            false => 0,
        };
        let contigs = longNodeSequences(graph, min_length, sequences, lengths, mask)
            .into_iter()
            .map(|(node, coverage, sequence)| Contig {
                node: node as usize,
                sequence,
                coverage,
            })
            .collect();
        free(lengths.cast());
        let unused_reads = self.tracks_reads().then(|| {
            let used = findUsedReads(graph, min_length);
            let unused = (0..reads.len())
                .filter(|&read| *used.add(read + 1) == 0)
                .collect();
            free(used.cast());
            unused
        });
        let assembly = Assembly {
            contigs,
            graph: match nodeCount(graph) {
                0 => Graph::default(),
                nodes => Graph {
                    nodes: nodes as usize,
                    n50: n50(graph) as usize,
                    longest: maxLength(graph) as usize,
                    total: totalAssemblyLength(graph) as usize,
                },
            },
            coverage_cutoff: Some(settings.coverageCutoff).filter(|&cutoff| cutoff >= 0.0),
            expected_coverage: Some(settings.expectedCoverage).filter(|&coverage| coverage > 0.0),
            unused_reads,
        };
        destroyGraph(graph);
        destroyReadSet(sequences);
        assembly
    }
}
