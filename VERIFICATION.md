# Verification

## Tests

`cargo test --release --features cli` assembles small synthetic data sets with the
program and compares the files with digests taken from the C program. It then checks that
the library gives the same contigs from memory, for every type of read and option. Other
tests cover repeated and concurrent runs, errors, and strand-specific pairs. CI runs all of
them on Linux, Windows and macOS.

## Compare with upstream

[tests/upstream_conformance.py](tests/upstream_conformance.py) compares every output
file of both commands byte for byte, except for `Log` and the timestamp in binary
reads. It covers fifteen combinations of formats and options on generated data.

[tests/upstream_fixes.patch](tests/upstream_fixes.patch) repairs, in the C code, the
[bugs](BUGS.md) that these cases run into. Without it, results differ where the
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
include a FASTQ of stitched reads. Both programs need the same build settings.
