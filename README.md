# velvet-rs

A Rust translation of [Velvet 1.2.10](https://github.com/dzerbino/velvet/tree/89292832a4b4aa21cfc6fc35045bc1639cadbcfa)
(`8929283`), a short-read de novo assembler. It provides a
library that assembles reads in memory, and a program with the original commands:
`velveth` for hashing, and `velvetg` for the graph and scaffolding.

* 2026-12-29 — Added a library interface without files, and joined the commands into one program.
* 2026-12-29 — Fixed bugs of the original, and removed all C dependencies.
* 2026-12-14 — Added the initial Rust port of both Velvet commands.

## This is an LLM-mediated faithful translation, not the original code

* You can [see how we approach translations here](https://github.com/henriksson-lab/rustification)
* In short, we mostly agree with [this manifesto](https://rewrites.bio/)
* **Check the original GitHub pages for information about the package**. This README is kept sparse on purpose. It is not meant to be the primary source of information.
* Translations are not endorsed by the original authors unless otherwise noted. **Do not send bug
  reports to the original developers**. Use the Rust translation GitHub issues page instead.
* If this is scientific code and you use it for your research:
  * Please cite the original authors
  * Behavior is not guaranteed to be the same as the original version. Be sure to specify the git commit hash of the Rust translation
  * If you like our translations, feel free to also cite [our preprint](https://doi.org/10.48550/arXiv.2608.13029)

## About this translation

This experimental, LLM-assisted port starts from a mechanical translation
with C2Rust 0.22.1. It follows Velvet's packed k-mer and read layouts, splay tables,
pooled allocation, graph traversal, and scaffolding. The OpenMP build uses
the same static loop partitioning, per-thread pools, and double-buffered
annotation writer as upstream, on top of `rayon`. A small Rust layer in
`src/platform` replaces the C library, so the crate links no C code and also
compiles for WebAssembly.

Bugs found in the original are fixed rather than reproduced, and results differ
where those bugs affect them. [BUGS.md](BUGS.md) lists them, and
[DEVIATIONS.md](DEVIATIONS.md) lists the other differences.

[FILES.tsv](FILES.tsv) maps all 65 C and header files under upstream `src/`.
[FUNCTIONS.tsv](FUNCTIONS.tsv) maps 862 function definitions by upstream file,
line, and spelling, and records the build settings where each is present.
The contributed scripts and standalone tools under upstream `contrib/` are
outside this package.
[Henriksson Lab’s Rust translation notes](https://github.com/henriksson-lab/rustification)

## Compatibility

`velvetg` gives the same result for any number of threads. With more than one
thread, `velveth` depends on the order in which reads claim k-mers, as upstream
does. Set `OMP_NUM_THREADS=1` for a reproducible result.

## Build and run

Stable Rust is all that is needed. CI runs the tests on Linux, macOS and Windows.

```sh
cargo build --features cli --release --locked
target/release/velvet velveth assembly 71 -create_binary -shortPaired -fmtAuto -separate R1.fq.gz R2.fq.gz
target/release/velvet velvetg assembly -exp_cov auto -cov_cutoff auto -scaffolding yes
```

Here 71 is the k-mer length. It must be odd and shorter than the reads; 71 suits
reads of 100 bases or more. The contigs are written to `assembly/contigs.fa`.

Set `VELVET_MAX_KMER_LENGTH` and `VELVET_CATEGORIES` at build time to change
the packed k-mer capacity or the number of short-read categories. They
default to 127 and 2. Use `VELVET_MAX_KMER_LENGTH=31` to match Velvet’s
stock makefile configuration.

| Cargo feature | Upstream setting |
| --- | --- |
| `cli` | None. Builds the program `velvet`; without it there is only the library. |
| `openmp` | `OPENMP=1`. Set `OMP_NUM_THREADS` at runtime. |
| `color` | `make color`. The commands are also called `velveth_de` and `velvetg_de`. |
| `long-sequences` | `LONGSEQUENCES=1` |
| `big-assembly` | `BIGASSEMBLY=1` |
| `very-big-assembly` | `VBIGASSEMBLY=1` |
| `single-coverage` | `SINGLE_COV_CAT=1` |
| `debug-assembly` | `DEBUG` diagnostics and allocator settings. Use a Cargo debug build for debug symbols. |

## Use as a library

The library assembles reads in memory. It writes no files and prints nothing.

```sh
cargo add velvet-rs --git https://github.com/henriksson-lab/velvet-rs
```

```rust
use velvet::{Assembler, Coverage, Library, Reads};

let mut reads = Reads::new();
for (first, second) in pairs {
    reads.push_pair(Library::Short(0), &first, &second)?;
}
let assembly = Assembler::new(31)
    .expected_coverage(Coverage::Auto)
    .coverage_cutoff(Coverage::Auto)
    .insert_length(Library::Short(0), 300, None)
    .assemble(&reads)?;
for contig in &assembly.contigs {
    println!("{} bases at {}x", contig.sequence.len(), contig.coverage);
}
```

* Reads are byte slices from any parser. `Reads` packs them into two bits per
  base at once, so the originals can be dropped or their buffer used again.
* Threads can each fill their own `Reads`, which `append` then joins.
* `assemble` borrows the reads, so the same ones can be assembled with several k-mer lengths.
* Assemblies within one process take turns. The feature `openmp` speeds up a single one.

## Verification

[Tests and upstream comparisons](VERIFICATION.md)

## Citing

> Zerbino DR and Birney E. Velvet: Algorithms for de novo short read assembly
> using de Bruijn graphs. *Genome Research* 18(5), 821–829 (2008).
> [doi.org/10.1101/gr.074492.107](https://doi.org/10.1101/gr.074492.107)

When using the Rust port, also cite its repository and the release or Git
commit you ran. [velvet-rs repository](https://github.com/henriksson-lab/velvet-rs)

## License

Velvet is licensed under the GPL, version 2 or later. See the upstream
[license](LICENSE.txt), [credits](CREDITS.txt), and [kseq license](KSEQ-LICENSE.txt).
