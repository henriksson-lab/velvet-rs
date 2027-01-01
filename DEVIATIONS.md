# Deviations from upstream Velvet

- Format: 1
- Upstream: Velvet 1.2.10, commit 89292832a4b4
- Audited: 2026-12-29, unknown rounds
- Not covered: unknown

Differences that are not bug fixes. For those, see [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md).

### VELVET-D001: No C libraries
- Reason: portability
- Output: none
- Upstream: uses the C library and zlib
- Here: Rust code only

The crate links no C library and also compiles for WebAssembly.

### VELVET-D002: Order of equal elements when sorting
- Reason: determinism
- Output: content
- Upstream: `qsort`, whose order of equal elements depends on the platform
- Here: `sort`, with a fixed order

With `-reference` or `-strand_specific`, a k-mer that occurs more than once can therefore be resolved
differently.

### VELVET-D003: Fixed buffer size of the binary format
- Reason: determinism
- Output: none
- Upstream: asks the operating system for its page size
- Here: the size is fixed

### VELVET-D004: Contents of `Log`
- Reason: portability
- Output: formatting
- Upstream: local time, and the program as it was called
- Here: dates are in UTC, and the command line names the program without its path

### VELVET-D005: `erf` and `exp` come from `libm`
- Reason: portability
- Output: numeric
- Upstream: uses those of the C library
- Here: uses the crate `libm`

Results could differ from another C library in the last digit. No difference was seen in any output.

### VELVET-D006: `-fmtAuto` decompresses gzip itself
- Reason: portability
- Output: none
- Upstream: runs an installed program
- Here: reads gzip itself, and runs a program only for bzip2, such as `pbunzip2` or `bunzip2`

### VELVET-D007: Reads with only a secondary or supplementary record
- Reason: safety
- Output: content
- Upstream: uses such records as reads
- Here: a file that holds only the secondary or supplementary SAM/BAM record of a read does not yield that read

This follows from skipping those records, see VELVET-B009 in [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md).

### VELVET-D008: Long sequence names are cut
- Reason: safety
- Output: content
- Upstream: copies names into fixed-size buffers, which long names overflow
- Here: names are cut to 4000 characters

See VELVET-B067 in [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md).

### VELVET-D009: Contigs can contain reference sequence that no read covers
- Reason: feature
- Output: content
- Upstream: leaves such stretches out without a sign, even where the sample has them
- Here: takes them from the reference, also where the sample has a deletion

This happens with `-reference` and `-long_mult_cutoff 1`. See VELVET-B033 in
[UPSTREAM_BUGS.md](UPSTREAM_BUGS.md).

### VELVET-D010: One program
- Reason: api
- Output: none
- Upstream: two programs, `velveth` and `velvetg`
- Here: one program, `velvet`, with these two as commands

Their arguments and files are those of the original programs.

### VELVET-D011: The library assembles in memory
- Reason: api
- Output: none
- Upstream: has no library
- Here: gives the same contigs as the two commands

Roadmaps are passed on directly, and only the small preliminary graph is still written out as text, to memory.
Calls run one at a time, because the translated code keeps its state in global variables.

One process now holds what two did in turn. The peak of live memory stays about the same, but allocators that
keep freed memory, as on macOS, make it look larger.

### VELVET-D012: The library refuses an even or too long k-mer length
- Reason: api
- Output: none
- Upstream: `velveth` changes it instead
- Here: the library returns an error, the command changes it as the original does

### VELVET-D013: Some results are only available from the commands
- Reason: unsupported
- Output: none
- Upstream: not applicable, as it has no library
- Here: the library lacks SAM/BAM alignments to references, the AMOS and alignment files, and the filtered contigs

### VELVET-D014: Errors of the library are returned by unwinding
- Reason: api
- Output: none
- Upstream: exits
- Here: the library returns an error

With `panic = "abort"`, and by default on WebAssembly, an error ends the process instead. The library checks
settings and reads before that, and returns those errors in any case.

### VELVET-D015: `rayon` instead of OpenMP
- Reason: portability
- Output: none
- Upstream: OpenMP
- Here: `rayon`; `OMP_NUM_THREADS` has the same meaning

### VELVET-D016: The result is the same for any number of threads
- Reason: determinism
- Output: content
- Upstream: depends on the number of threads and on timing, see VELVET-B080 and VELVET-B081 in [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md)
- Here: that of `velveth` is also the same as without `openmp`, and as that of the original with one thread

With paired reads, `velvetg` can differ slightly from a build without `openmp`, which uses the order of the
original.

`velveth` takes the reads in batches. Within a batch, threads look up k-mers in any order, but each k-mer goes
to the first read that holds it. The threads then number the k-mers of each read and write the roadmaps, which
are put into the file in order.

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
- A later run without `-max_branch_length`, `-max_divergence`, `-max_gap_count` and `-conserveLong`
  uses the saved graph, which was corrected with the settings of the run that made it. Give the
  options again to be sure of their values, also if these are the defaults (VELVET-B037).
- Without read tracking, the `short*_nb` columns of `stats.txt` hold 0 in a first run and
  N/A in a later one.
- `-max_divergence` of 0.4 or more together with `-max_gap_count` of 20 or more can
  take very large amounts of memory and time at small k.
- `-paired_exp_fraction` expects too many pairs between nodes that hold gaps, so true links between
  distant nodes can be dropped. The original applies the wrong insert length to
  libraries after the first, which partly hides this. In simulations both do equally well.
- Without the `long-sequences` feature, reads are limited to 32,767 bases.

## Same as the original

- Text is classified as in the C locale, whatever the user's locale. The original never calls `setlocale`.
