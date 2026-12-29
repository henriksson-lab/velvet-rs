//! Rust translation of the Velvet short-read assembler.
//!
//! [`velveth`] and [`velvetg`] run the two programs with the arguments their
//! command lines take, and return errors instead of ending the process.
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
#[cfg(feature = "cli")]
#[doc(hidden)]
pub use api::command;
pub use api::{velvetg, velveth, Error};
