//! Rust translation of the Velvet short-read assembler.
//!
//! Add reads to [`Reads`], then let an [`Assembler`] turn them into contigs. All
//! of it happens in memory: nothing is written to disk or printed.
//!
//! ```
//! use velvet::{Assembler, Coverage, Library, Reads};
//!
//! # fn main() -> Result<(), velvet::Error> {
//! # let mut state = 1u64;
//! # let genome: Vec<u8> = std::iter::repeat_with(|| {
//! #     state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
//! #     b"ACGT"[(state >> 60) as usize % 4]
//! # }).take(2000).collect();
//! # let pairs = (0..1700).step_by(3).map(|start| {
//! #     let mate = genome[start + 200..start + 300].iter().rev().map(|base| match base {
//! #         b'A' => b'T', b'C' => b'G', b'G' => b'C', _ => b'A' });
//! #     (genome[start..start + 100].to_vec(), mate.collect::<Vec<u8>>())
//! # });
//! let mut reads = Reads::new();
//! for (first, second) in pairs {
//!     reads.push_pair(Library::Short(0), &first, &second)?;
//! }
//! let assembly = Assembler::new(31)
//!     .coverage_cutoff(Coverage::Auto)
//!     .expected_coverage(Coverage::Auto)
//!     .insert_length(Library::Short(0), 300, None)
//!     .assemble(&reads)?;
//! for contig in &assembly.contigs {
//!     println!("{} bases at {}x", contig.sequence.len(), contig.coverage);
//! }
//! # assert_eq!(assembly.contigs.len(), 1);
//! # Ok(())
//! # }
//! ```
#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(static_mut_refs)]
#![allow(unused_assignments)]
#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_variables)]

#[macro_use]
#[path = "src/platform.rs"]
mod platform;

mod src {
    pub mod allocArray;
    pub mod allocArray_h;
    pub mod autoOpen;
    pub mod autoOpen_h;
    pub mod binarySequences;
    pub mod binarySequences_h;
    pub mod concatenatedGraph;
    pub mod concatenatedGraph_h;
    pub mod concatenatedPreGraph;
    pub mod concatenatedPreGraph_h;
    pub mod correctedGraph;
    pub mod correctedGraph_h;
    pub mod dfib;
    pub mod dfibHeap;
    pub mod dfibHeap_h;
    pub mod dfib_h;
    pub mod dfibpriv_h;
    pub mod fib;
    pub mod fibHeap;
    pub mod fibHeap_h;
    pub mod fib_h;
    pub mod fibpriv_h;
    pub mod globals;
    pub mod graph;
    pub mod graphReConstruction;
    pub mod graphReConstruction_h;
    pub mod graphStats;
    pub mod graphStats_h;
    pub mod graph_h;
    pub mod kmer;
    pub mod kmerOccurenceTable;
    pub mod kmerOccurenceTable_h;
    pub mod kmer_h;
    pub mod locallyCorrectedGraph;
    pub mod locallyCorrectedGraph_h;
    pub mod passageMarker;
    pub mod passageMarker_h;
    pub mod preGraph;
    pub mod preGraphConstruction;
    pub mod preGraphConstruction_h;
    pub mod preGraph_h;
    pub mod readCoherentGraph;
    pub mod readCoherentGraph_h;
    pub mod readSet;
    pub mod readSet_h;
    pub mod recycleBin;
    pub mod recycleBin_h;
    pub mod roadMap;
    pub mod roadMap_h;
    pub mod run;
    pub mod run2;
    pub mod run_h;
    pub mod scaffold;
    pub mod scaffold_h;
    pub mod shortReadPairs;
    pub mod shortReadPairs_h;
    pub mod splay;
    pub mod splayTable;
    pub mod splayTable_h;
    pub mod splay_h;
    pub mod tightString;
    pub mod tightString_h;
    pub mod utility;
    pub mod utility_h;
} // mod src

#[cfg(feature = "openmp")]
#[path = "src/omp.rs"]
mod omp;

#[path = "src/api.rs"]
mod api;
#[path = "src/assembler.rs"]
mod assembler;
#[path = "src/reads.rs"]
mod reads;
#[cfg(feature = "cli")]
#[doc(hidden)]
pub use api::command;
pub use api::Error;
pub use assembler::{Assembler, Assembly, Contig, Coverage, Graph, MAX_KMER_LENGTH};
pub use reads::{Library, Reads, SHORT_LIBRARIES};
