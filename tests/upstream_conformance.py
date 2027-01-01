#!/usr/bin/env python3
"""Compare the original Velvet with its Rust port, byte for byte.

Without reads, generates a small data set and runs about fifteen combinations of
formats and options. With R1 and R2, assembles those reads instead. Both builds
need the same settings, such as MAXKMERLENGTH. Apply upstream_fixes.patch to the
original first: it repairs the bugs that these cases run into, which the port
does not reproduce. This is not part of CI because it needs the original's
executables.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import gzip
import os
from pathlib import Path
import random
import subprocess
import tempfile

COMPLEMENT = str.maketrans("ACGT", "TGCA")


def reverse_complement(bases):
    return bases[::-1].translate(COMPLEMENT)


def mutate(rng, bases, rate):
    return "".join(rng.choice("ACGT") if rng.random() < rate else c for c in bases)


def write_pairs(rng, genome, data, name, coverage, insert, deviation):
    length = 100
    with open(data / f"{name}_1.fq", "w") as first, open(data / f"{name}_2.fq", "w") as second, \
            open(data / f"{name}.fa", "w") as both:
        for i in range(len(genome) * coverage // (2 * length)):
            size = max(length, int(rng.gauss(insert, deviation)))
            start = rng.randrange(len(genome) - size)
            fragment = genome[start:start + size]
            if rng.random() < 0.5:
                fragment = reverse_complement(fragment)
            ends = [mutate(rng, end[:length], 0.005)
                    for end in (fragment, reverse_complement(fragment))]
            for mate, out, bases in zip("12", (first, second), ends):
                out.write(f"@r{i}/{mate}\n{bases}\n+\n{'I' * length}\n")
                both.write(f">r{i}/{mate}\n{bases}\n")
    for mate in "12":
        plain = (data / f"{name}_{mate}.fq").read_bytes()
        (data / f"{name}_{mate}.fq.gz").write_bytes(gzip.compress(plain, mtime=0))


def generate(data):
    rng = random.Random(7)
    genome = [rng.choice("ACGT") for _ in range(60000)]
    repeats = ["".join(rng.choice("ACGT") for _ in range(700)) for _ in range(3)]
    for i in range(12):
        start = rng.randrange(59000)
        genome[start:start + 700] = repeats[i % 3]
    genome = "".join(genome)
    write_pairs(rng, genome, data, "pairs", 35, 300, 30)
    write_pairs(rng, genome, data, "mates", 10, 2500, 200)
    with open(data / "raw.txt", "w") as out:
        out.writelines(line for line in open(data / "pairs.fa") if line[0] != ">")
    with open(data / "long.fa", "w") as out:
        for i in range(250):
            start = rng.randrange(58500)
            bases = genome[start:start + rng.randrange(400, 1500)]
            out.write(f">l{i}\n{mutate(rng, bases, 0.01)}\n")
    references = [genome[i:i + 20000] for i in range(0, 60000, 20000)]
    with open(data / "references.fa", "w") as out:
        for n, bases in enumerate(references):
            lines = "\n".join(bases[i:i + 60] for i in range(0, len(bases), 60))
            out.write(f">ref{n}\n{lines}\n")
    with open(data / "mapped.sam", "w") as out:
        for n in range(3):
            out.write(f"@SQ\tSN:ref{n}\tLN:20000\n")
        for i in range(6000):
            n = i % 3
            start = rng.randrange(19500)
            for flag, at, mate, size in ((99, start, start + 200, 300),
                                         (147, start + 200, start, -300)):
                bases = mutate(rng, references[n][at:at + 100], 0.004)
                out.write(f"s{i}\t{flag}\tref{n}\t{at + 1}\t60\t100M\t=\t{mate + 1}\t{size}"
                          f"\t{bases}\t{'I' * 100}\n")


def scenarios(data):
    """Arguments of velveth after the directory, and of velvetg."""
    def files(*names):
        return [str(data / name) for name in names]

    pairs = ["-shortPaired", "-separate", "-fastq", *files("pairs_1.fq", "pairs_2.fq")]
    zipped = files("pairs_1.fq.gz", "pairs_2.fq.gz")
    long = ["-long", "-fasta", *files("long.fa")]
    auto = ["-exp_cov", "auto", "-cov_cutoff", "auto"]
    return {
        "single": (["21", "-short", "-fasta", *files("pairs.fa")], ["-cov_cutoff", "4"]),
        "raw": (["21", "-short", "-raw", *files("raw.txt")], ["-cov_cutoff", "4"]),
        "paired": (["31", *pairs], [*auto, "-ins_length", "300"]),
        "binary": (["31", "-create_binary", *pairs], auto),
        "gzip": (["29", "-shortPaired", "-separate", "-fastq.gz", *zipped],
                 [*auto, "-min_contig_lgth", "200"]),
        "detected": (["25", "-shortPaired", "-separate", "-fmtAuto", *zipped], auto),
        "interleaved": (["25", "-shortPaired", "-fasta", "-interleaved", *files("pairs.fa")],
                        [*auto, "-amos_file", "yes", "-read_trkg", "yes", "-unused_reads", "yes"]),
        "mates": (["27", *pairs, "-shortPaired2", "-separate", "-fastq",
                   *files("mates_1.fq", "mates_2.fq")],
                  [*auto, "-ins_length", "300", "-ins_length2", "2500", "-ins_length2_sd", "200",
                   "-shortMatePaired2", "yes"]),
        "long": (["31", *pairs, *long], [*auto, "-long_mult_cutoff", "1", "-exportFiltered", "yes"]),
        "long-binary": (["31", "-create_binary", *pairs, *long], auto),
        "long-only": (["21", *long], ["-read_trkg", "yes"]),
        "mapped": (["31", "-reference", *files("references.fa"), "-shortPaired", "-sam",
                    *files("mapped.sam")], [*auto, "-ins_length", "300"]),
        "stranded": (["23", "-strand_specific", "-short", "-fasta", *files("pairs.fa")],
                     ["-cov_cutoff", "3", "-max_branch_length", "50", "-max_divergence", "0.1",
                      "-max_gap_count", "2"]),
        "coverage": (["21", "-short", "-fasta", *files("pairs.fa")],
                     ["-exp_cov", "20", "-max_coverage", "60", "-coverage_mask", "2",
                      "-scaffolding", "no", "-paired_exp_fraction", "0.2", "-clean", "yes"]),
        # No spaces in names: the original links files through an unquoted shell command.
        "multiple-k": (["21,31,4", *pairs], auto),
    }


def run(binaries, threads, work, hashing, assembly):
    """Exit codes and every output file of one scenario."""
    work.mkdir(parents=True)
    environment = dict(os.environ, OMP_NUM_THREADS=str(threads))

    def call(program, *args):
        # The original has two programs, the port one with two subcommands.
        one = binaries / ("velvet.exe" if os.name == "nt" else "velvet")
        command = [one, program] if one.exists() else [binaries / program]
        return subprocess.run([*command, *args], cwd=work, env=environment,
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode

    codes = [call("velveth", "assembly", *hashing)]
    if codes[0] == 0:
        codes += [call("velvetg", path.name, *assembly) for path in sorted(work.iterdir())]
    outputs = {path.relative_to(work): comparable_bytes(path)
               for path in work.rglob("*") if path.is_file() and path.name != "Log"}
    return codes, outputs


def comparable_bytes(path):
    data = path.read_bytes()
    if path.name == "CnyUnifiedSeq":
        # CnyUnifiedSeqFileHeader has a u64 Unix timestamp at byte 24.
        return data[:24] + bytes(8) + data[32:]
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("upstream_bin", type=Path)
    parser.add_argument("rust_bin", type=Path)
    parser.add_argument("r1", type=Path, nargs="?")
    parser.add_argument("r2", type=Path, nargs="?")
    parser.add_argument("--merged", type=Path, help="FASTQ of stitched reads, used with R1 and R2")
    parser.add_argument("--kmer", type=int, default=71, help="k-mer length used with R1 and R2")
    parser.add_argument("--threads", type=int, default=1,
                        help="threads for the port, if built with the feature openmp")
    args = parser.parse_args()
    if (args.r1 is None) != (args.r2 is None):
        parser.error("give both R1 and R2, or neither")

    with tempfile.TemporaryDirectory(prefix="velvet-parity-") as directory:
        directory = Path(directory)
        if args.r1:
            reads = ["-shortPaired", "-fmtAuto", "-separate",
                     str(args.r1.resolve()), str(args.r2.resolve())]
            if args.merged:
                reads += ["-short2", "-fmtAuto", str(args.merged.resolve())]
            cases = {"reads": ([str(args.kmer), "-create_binary", *reads],
                               ["-exp_cov", "auto", "-cov_cutoff", "auto", "-scaffolding", "yes"])}
        else:
            generate(directory)
            cases = scenarios(directory)

        def compare(name):
            # Threads make the output of the original depend on timing.
            results = [run(binaries.resolve(), threads, directory / name / label, *cases[name])
                       for label, binaries, threads in (("c", args.upstream_bin, 1),
                                                        ("rust", args.rust_bin, args.threads))]
            (c_codes, c_files), (rust_codes, rust_files) = results
            differing = [str(path) for path in sorted(c_files.keys() | rust_files.keys())
                         if c_files.get(path) != rust_files.get(path)]
            if c_codes != rust_codes:
                differing.insert(0, f"exit codes {c_codes} and {rust_codes}")
            elif any(c_codes):
                differing.insert(0, f"both failed with {c_codes}")
            return name, len(c_files), differing

        failed = False
        with ThreadPoolExecutor(min(4, os.cpu_count() or 1)) as pool:
            for name, count, differing in pool.map(compare, cases):
                failed |= bool(differing)
                print(f"DIFF  {name}: {', '.join(differing)}" if differing
                      else f"MATCH {name}: {count} files")
    raise SystemExit(failed)


if __name__ == "__main__":
    main()
