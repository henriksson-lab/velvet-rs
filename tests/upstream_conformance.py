#!/usr/bin/env python3
"""Compare serial Velvet and its Rust port on paired FASTQ inputs."""

import argparse
from pathlib import Path
import subprocess
import tempfile
import time


def run(binaries, output, args):
    reads = ["-shortPaired", "-fmtAuto", "-separate", args.r1, args.r2]
    if args.merged is not None:
        reads += ["-short2", "-fmtAuto", args.merged]

    commands = [
        [binaries / "velveth", output, str(args.kmer), "-create_binary", *reads],
        [binaries / "velvetg", output, "-exp_cov", "auto", "-cov_cutoff", "auto",
         "-scaffolding", "yes"],
    ]
    for command in commands:
        start = time.monotonic()
        result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        elapsed = time.monotonic() - start
        if result.returncode:
            raise RuntimeError(result.stdout.decode(errors="replace"))
        print(f"{binaries.name}/{command[0].name} took {elapsed:.3f}s")


def comparable_bytes(path):
    data = path.read_bytes()
    if path.name == "CnyUnifiedSeq":
        # The LP64 CnyUnifiedSeqFileHeader writes a u64 Unix timestamp at byte 24.
        if len(data) < 32 or data[4:8] != b"CSQ0":
            raise ValueError(f"{path} lacks the expected CSQ0 header")
        return data[:24] + bytes(8) + data[32:]
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("upstream_bin", type=Path)
    parser.add_argument("rust_bin", type=Path)
    parser.add_argument("r1", type=Path)
    parser.add_argument("r2", type=Path)
    parser.add_argument("--merged", type=Path)
    parser.add_argument("--kmer", type=int, default=71)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="velvet-parity-") as directory:
        native = Path(directory) / "native"
        rust = Path(directory) / "rust"
        run(args.upstream_bin.resolve(), native, args)
        run(args.rust_bin.resolve(), rust, args)
        for name in ("CnyUnifiedSeq", "CnyUnifiedSeq.names", "Roadmaps", "PreGraph",
                     "Graph2", "LastGraph", "contigs.fa", "stats.txt"):
            if comparable_bytes(native / name) != comparable_bytes(rust / name):
                raise SystemExit(f"DIFF {name}")
            print(f"MATCH {name}")


if __name__ == "__main__":
    main()
