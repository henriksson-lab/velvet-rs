# Verification

## Verification snapshot

On Shovill’s paired-read fixture, the Rust and upstream executables produced
matching binary reads after clearing the timestamp, identical Roadmaps,
intermediate graphs, LastGraph, contigs, and statistics. The comparison passed
for serial, colorspace, single coverage, wide IDs, long reads, debug mode,
and OpenMP with `OMP_NUM_THREADS=1`. It also passed with maximum k-mer lengths
27, 45, and 127 and with two and three short-read categories. All five upstream
tests passed. A reference-guided Columbus run also matched the native graph,
contigs, and statistics for both SAM and BAM input.

Repeated four-thread native runs on the Shovill fixture produced different
assemblies.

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
