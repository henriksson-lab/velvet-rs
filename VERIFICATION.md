# Verification

## Tests

`cargo test --release --features cli` assembles small synthetic data sets with the
program and compares the files with digests taken from the C program. It then checks that
the library gives the same contigs from memory, for every type of read and option. Other
tests cover the order of arcs, repeated and concurrent runs, errors, and strand-specific
pairs. CI runs all of them on Linux, Windows and macOS, with and without the feature
`openmp`.

With `--features cli,openmp`, one test runs both commands several times with 1, 2 and 8
threads, and requires the same files each time: for pairs, for references with short and
long reads, and for strand-specific reads in the binary format. The library uses four
threads in the tests, and the program it is compared with uses one.

## Compare with upstream

[tests/upstream_conformance.py](tests/upstream_conformance.py) compares every output
file of both commands byte for byte, except for `Log` and the timestamp in binary
reads. It covers fifteen combinations of formats and options on generated data.

[tests/upstream_fixes.patch](tests/upstream_fixes.patch) repairs, in the C code, the
[bugs](UPSTREAM_BUGS.md) that these cases run into. Without it, results differ where the
original is wrong.

```sh
git clone https://github.com/dzerbino/velvet.git /tmp/velvet-reference
git -C /tmp/velvet-reference checkout 89292832a4b4aa21cfc6fc35045bc1639cadbcfa
patch -d /tmp/velvet-reference -p1 < tests/upstream_fixes.patch
make -C /tmp/velvet-reference MAXKMERLENGTH=31 velveth velvetg
VELVET_MAX_KMER_LENGTH=31 cargo build --release --features cli
python3 tests/upstream_conformance.py /tmp/velvet-reference target/release
```

Add `R1.fq.gz R2.fq.gz` to compare an assembly of your own reads, and `--merged` to
include a FASTQ of stitched reads. Both programs need the same build settings. With a
build that has the feature `openmp`, `--threads 8` runs the port on eight threads. The
original always runs on one, as its result depends on timing otherwise.
