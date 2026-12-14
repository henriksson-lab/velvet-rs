# velvet-rs

A Rust translation of [Velvet 1.2.10](https://github.com/dzerbino/velvet/tree/89292832a4b4aa21cfc6fc35045bc1639cadbcfa)
(`8929283`), a short-read de novo assembler. It provides the `velveth`
hashing command and the `velvetg` graph and scaffolding command.

* 2026-12-14 — Added the initial Rust port of both Velvet commands.

## About this translation

This experimental, LLM-assisted port starts from a mechanical translation
with C2Rust 0.22.1. It follows Velvet's packed k-mer and read layouts, splay tables,
pooled allocation, graph traversal, and scaffolding. The OpenMP build uses
the same static loop partitioning, per-thread pools, and double-buffered
annotation writer as upstream. The Rust writer uses atomic handoff between
producer and consumer threads.

[FILES.tsv](FILES.tsv) maps all 65 C and header files under upstream `src/`.
[FUNCTIONS.tsv](FUNCTIONS.tsv) maps 862 function definitions by upstream file,
line, and spelling, and records the build settings where each is present.
The contributed scripts and standalone tools under upstream `contrib/` are
outside this package. The executables link the platform C library and zlib.
[Henriksson Lab’s Rust translation notes](https://github.com/henriksson-lab/rustification)

## Verification snapshot

On Shovill’s paired-read fixture, the Rust and upstream executables produced
matching binary reads after clearing the timestamp, identical Roadmaps,
intermediate graphs, LastGraph, contigs, and statistics. The comparison passed
for serial, colorspace, single coverage, wide IDs, long reads, debug mode,
and OpenMP with `OMP_NUM_THREADS=1`. It also passed with maximum k-mer lengths
27, 45, and 127 and with two and three short-read categories. All five upstream
tests passed. A reference-guided Columbus run also matched the native graph,
contigs, and statistics for both SAM and BAM input.

With multiple OpenMP workers, the order in which reads claim k-mers can
change the result. Repeated four-thread native runs on the Shovill fixture
also produced different assemblies.

## Build and run

The tested platform is x86-64 Linux with glibc. Install the zlib development
package. The pinned Rust nightly supports the C variadic functions used for
Velvet's logging. An OpenMP build additionally requires GNU libgomp.

```sh
cargo build --release --locked
target/release/velveth assembly 71 -create_binary -shortPaired -fmtAuto -separate R1.fq.gz R2.fq.gz
target/release/velvetg assembly -exp_cov auto -cov_cutoff auto -scaffolding yes
```

Set `VELVET_MAX_KMER_LENGTH` and `VELVET_CATEGORIES` at build time to change
the packed k-mer capacity or the number of short-read categories. They
default to 127 and 2. Use `VELVET_MAX_KMER_LENGTH=31` to match Velvet’s
stock makefile configuration.

| Cargo feature | Upstream setting |
| --- | --- |
| `openmp` | `OPENMP=1`. Set `OMP_NUM_THREADS` at runtime. |
| `color` | `make color`. Adds the `velveth_de` and `velvetg_de` command names. |
| `long-sequences` | `LONGSEQUENCES=1` |
| `big-assembly` | `BIGASSEMBLY=1` |
| `very-big-assembly` | `VBIGASSEMBLY=1` |
| `single-coverage` | `SINGLE_COV_CAT=1` |
| `debug-assembly` | `DEBUG` diagnostics and allocator settings. Use a Cargo debug build for debug symbols. |

## Verify against upstream

```sh
git clone https://github.com/dzerbino/velvet.git /tmp/velvet-reference
git -C /tmp/velvet-reference checkout 89292832a4b4aa21cfc6fc35045bc1639cadbcfa
make -C /tmp/velvet-reference MAXKMERLENGTH=127 velveth velvetg
python3 tests/upstream_conformance.py /tmp/velvet-reference target/release R1.fq.gz R2.fq.gz
```

Use `--merged` to include a separate FASTQ of stitched reads. Set the same
build settings on both executables before comparing them. Use
`OMP_NUM_THREADS=1` when checking an OpenMP build for byte parity.

## License

Velvet is licensed under the GPL, version 2 or later. See the upstream
[license](LICENSE.txt), [credits](CREDITS.txt), and [kseq license](KSEQ-LICENSE.txt).
