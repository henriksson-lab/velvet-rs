# Deviations from the original

Differences that are not bug fixes. For those, see [BUGS.md](BUGS.md).

## Platform

- The original's use of the C library and zlib is replaced by Rust code, so the crate
  links no C library and also compiles for WebAssembly.
- `sort` replaces `qsort`, whose order of equal elements depends on the platform.
  The order is fixed here. With `-reference` or `-strand_specific`, a k-mer that
  occurs more than once can therefore be resolved differently.
- The buffer size of the binary format is fixed. The original asks the operating
  system for its page size.
- Text is classified as in the C locale, whatever the user's locale.
- Dates in `Log` are in UTC, and the command line there names the program without its
  path.
- `erf` and `exp` come from `libm`. Results could differ from another C
  library in the last digit. No difference was seen in any output.

## Files and commands

- Links and removals call the file system directly instead of a shell, so paths may
  contain spaces and other special characters.
- `-fmtAuto` decompresses gzip itself. For bzip2 it still runs an installed program,
  such as `pbunzip2` or `bunzip2`.
- A read, write or decompression that fails is an error.
- A file that holds only the secondary or supplementary SAM/BAM record of a read does
  not yield that read, because those records are skipped.
- Sequence names are cut to 4000 characters.
- `velveth` exits with status 1 for an invalid k-mer length.
- Option values that are not numbers, categories that do not exist, and insert lengths
  out of range are refused.
- With `-reference` and `-long_mult_cutoff 1`, contigs can contain reference sequence that
  no read covers, also where the sample has a deletion. The original leaves such stretches
  out without a sign, even where the sample has them.

## Program and library

- There is one program, `velvet`, with `velveth` and `velvetg` as commands. Their
  arguments and files are those of the original programs.
- The library does the same in memory and gives the same contigs as the two commands.
  Roadmaps are passed on directly, and only the small preliminary graph is still
  written out as text, to memory. Calls run one at a time, because the translated code
  keeps its state in global variables.
- The library refuses an even or too long k-mer length, which `velveth` changes instead.
- SAM/BAM alignments to references, the AMOS and alignment files, and the filtered
  contigs are only available from the commands.
- One process now holds what two did in turn. The peak of live memory stays about the
  same, but allocators that keep freed memory, as on macOS, make it look larger.
- Errors are returned by unwinding. With `panic = "abort"`, and by default on
  WebAssembly, an error ends the process instead. The library checks settings and reads
  before that, and returns those errors in any case.

## Threads

- OpenMP is replaced by `rayon`. `OMP_NUM_THREADS` has the same meaning.
- The result is the same for any number of threads. That of `velveth` is also the same
  as without `openmp`, and as that of the original with one thread. With paired reads,
  `velvetg` can differ slightly from a build without `openmp`, which uses the order of
  the original.
- `velveth` takes the reads in batches. Within a batch, threads look up k-mers in any
  order, but each k-mer goes to the first read that holds it. The threads then number the
  k-mers of each read and write the roadmaps, which are put into the file in order.

## Known limitations shared with the original

- With `-reference`, some reads through repeated reference sequence are followed only
  part of the way.
- Letters other than A, C, G and T are read as A. This includes the U of RNA reads.
- With `-strand_specific`, the read of a pair that comes first in a SAM/BAM file is taken
  as the sense read. List the sense mates first, and leave out other mates without a partner.
- The end of a read after its last k-mer that occurs twice in the data is left out of the
  graph. A single read therefore gives an empty graph if it is as long as the k-mer.
- `velveth` leaves out some k-mers next to `N` gaps in references.
- With long reads, running `velvetg` again in the same directory can give slightly
  different contigs, because it starts from the saved graph.
- To change `-max_branch_length`, `-max_divergence`, `-max_gap_count` or `-conserveLong`
  for a later run, remove `Graph` and `Graph2` first; for `-conserveLong` also `PreGraph`.
- Without read tracking, the `short*_nb` columns of `stats.txt` hold 0 in a first run and
  N/A in a later one.
- `-max_divergence` of 0.4 or more together with `-max_gap_count` of 20 or more can
  take very large amounts of memory and time at small k.
- `-paired_exp_fraction` expects too many pairs between nodes that hold gaps, so true links between
  distant nodes can be dropped. The original applies the wrong insert length to
  libraries after the first, which partly hides this. In simulations both do equally well.
- Without the `long-sequences` feature, reads are limited to 32,767 bases.
