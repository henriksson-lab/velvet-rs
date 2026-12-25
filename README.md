# velvet-rs

A Rust translation of [Velvet 1.2.10](https://github.com/dzerbino/velvet/tree/89292832a4b4aa21cfc6fc35045bc1639cadbcfa)
(`8929283`), a short-read de novo assembler. It provides the `velveth`
hashing command and the `velvetg` graph and scaffolding command.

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
annotation writer as upstream. The Rust writer uses atomic handoff between
producer and consumer threads.

[FILES.tsv](FILES.tsv) maps all 65 C and header files under upstream `src/`.
[FUNCTIONS.tsv](FUNCTIONS.tsv) maps 862 function definitions by upstream file,
line, and spelling, and records the build settings where each is present.
The contributed scripts and standalone tools under upstream `contrib/` are
outside this package. The executables link the platform C library and zlib.
[Henriksson Lab’s Rust translation notes](https://github.com/henriksson-lab/rustification)

## Compatibility

With multiple OpenMP workers, the order in which reads claim k-mers can
change the result.

## Build and run

The tested platform is x86-64 Linux with glibc. Install the zlib development
package. The pinned Rust nightly supports the C variadic functions used for
Velvet's logging. An OpenMP build additionally requires GNU libgomp.

```sh
cargo build --features cli --release --locked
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
