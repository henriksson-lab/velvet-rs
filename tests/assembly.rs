//! Runs both commands of the program on small synthetic data, and checks that the
//! library assembles the same contigs in memory.
//!
//! The expected digests come from the C version at the upstream commit this
//! crate translates, with `tests/upstream_fixes.patch` applied; `tests/upstream_conformance.py` compares many more cases.
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use velvet::{Assembler, Assembly, Coverage, Library, Reads};

struct Random(u64);
impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % limit
    }
    fn bases(&mut self, count: usize) -> Vec<u8> {
        (0..count).map(|_| b"ACGT"[self.below(4)]).collect()
    }
}

fn reverse_complement(bases: &[u8]) -> Vec<u8> {
    let complement = |&base: &u8| match base {
        b'A' => b'T',
        b'C' => b'G',
        b'G' => b'C',
        _ => b'A',
    };
    bases.iter().rev().map(complement).collect()
}

/// Paired 80-base reads with some errors from a genome with a repeat.
fn reads() -> String {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut genome = random.bases(12_000);
    let repeat = genome[1000..1400].to_vec();
    genome[7000..7400].copy_from_slice(&repeat);
    let mut out = String::new();
    for pair in 0..3000 {
        let start = random.below(genome.len() - 300);
        let insert = 250 + random.below(40);
        let mut fragment = genome[start..start + insert].to_vec();
        if random.below(2) == 0 {
            fragment = reverse_complement(&fragment);
        }
        for (mate, strand) in [(1, fragment.clone()), (2, reverse_complement(&fragment))] {
            let mut read = strand[..80].to_vec();
            if random.below(4) == 0 {
                read[random.below(80)] = b"ACGT"[random.below(4)];
            }
            let read = String::from_utf8(read).unwrap();
            writeln!(out, ">r{pair}/{mate}\n{read}").unwrap();
        }
    }
    out
}

/// The library must give what the program gives with one thread.
fn several_threads() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| std::env::set_var("OMP_NUM_THREADS", "4"));
}

fn directory(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn run(command: &str, args: &[&str]) -> Output {
    run_with_threads(1, command, args)
}
fn run_with_threads(threads: usize, command: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_velvet"))
        .arg(command)
        .args(args)
        .env("OMP_NUM_THREADS", threads.to_string())
        .output()
        .unwrap()
}
fn velvet(command: &str, args: &[&str]) {
    let output = run(command, args);
    assert!(output.status.success(), "{output:?}");
}

/// Checks the contigs of the library against the file of the program.
fn assert_same(assembly: &Assembly, directory: &str) {
    let fasta = fs::read_to_string(Path::new(directory).join("contigs.fa")).unwrap();
    let mut expected = String::new();
    for contig in &assembly.contigs {
        let sequence = std::str::from_utf8(&contig.sequence).unwrap();
        writeln!(expected, ">{}:{:.6}", contig.node, contig.coverage).unwrap();
        writeln!(expected, "{sequence}").unwrap();
    }
    let mut found = String::new();
    for contig in fasta.split_terminator('>').skip(1) {
        let (header, sequence) = contig.split_once('\n').unwrap();
        let fields: Vec<&str> = header.split('_').collect();
        writeln!(found, ">{}:{}", fields[1], fields[5]).unwrap();
        writeln!(found, "{}", sequence.replace('\n', "")).unwrap();
    }
    assert!(!found.is_empty());
    assert!(found == expected, "{found}\n{expected}");
}

fn mates(text: &str) -> Vec<&[u8]> {
    (text.lines().filter(|line| !line.starts_with('>')))
        .map(str::as_bytes)
        .collect()
}

fn digest(path: &Path) -> u64 {
    fs::read(path)
        .unwrap()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        })
}

fn assemble(directory: &Path, reads: &Path) -> Vec<u64> {
    let (directory, reads) = (directory.to_str().unwrap(), reads.to_str().unwrap());
    velvet(
        "velveth",
        &[directory, "31", "-shortPaired", "-fasta", reads],
    );
    velvet(
        "velvetg",
        &[
            directory,
            "-exp_cov",
            "auto",
            "-cov_cutoff",
            "auto",
            "-ins_length",
            "270",
        ],
    );
    [
        "Sequences",
        "Roadmaps",
        "LastGraph",
        "contigs.fa",
        "stats.txt",
    ]
    .map(|name| digest(&Path::new(directory).join(name)))
    .to_vec()
}

#[test]
fn matches_the_original_every_time() {
    let work = directory("assembly with space");
    let input = work.join("reads.fa");
    fs::write(&input, reads()).unwrap();
    let first = assemble(&work.join("one"), &input);
    assert_eq!(assemble(&work.join("two"), &input), first);

    several_threads();
    let text = fs::read_to_string(&input).unwrap();
    let mut reads = Reads::new();
    for pair in mates(&text).chunks(2) {
        reads
            .push_pair(Library::Short(0), pair[0], pair[1])
            .unwrap();
    }
    let assembler = Assembler::new(31)
        .expected_coverage(Coverage::Auto)
        .coverage_cutoff(Coverage::Auto)
        .insert_length(Library::Short(0), 270, None);
    let assembly = assembler.assemble(&reads).unwrap();
    assert_same(&assembly, work.join("one").to_str().unwrap());
    let log = fs::read_to_string(work.join("one/Log")).unwrap();
    let graph = &assembly.graph;
    let summary = format!(
        "Final graph has {} nodes and n50 of {}, max {}, total {}, using {}/{} reads",
        graph.nodes,
        graph.n50,
        graph.longest,
        graph.total,
        reads.len() - assembly.unused_reads.as_ref().unwrap().len(),
        reads.len()
    );
    assert!(log.contains(&summary), "{log}\n{summary}");
    let median = assembly.expected_coverage.unwrap();
    assert!(log.contains(&format!("Median coverage depth = {median:.6}")));
    assert_eq!(assembly.coverage_cutoff, Some(median / 2.0));
    let default_settings = option_env!("VELVET_MAX_KMER_LENGTH").is_none()
        && option_env!("VELVET_CATEGORIES").is_none()
        && !cfg!(any(
            feature = "color",
            feature = "long-sequences",
            feature = "single-coverage"
        ));
    if default_settings {
        assert_eq!(first, EXPECTED, "{first:#x?}");
    }
}

/// Both mates of strand-specific pairs must reach the same assembly. Upstream
/// loses the parts of a transcript that only second reads start in.
#[test]
fn assembles_strand_specific_pairs() {
    let mut random = Random(0x1234_5678_9abc_def1);
    let transcript = random.bases(6000);
    let mut input = String::new();
    for pair in 0..800 {
        let start = random.below(transcript.len() - 250 + 1);
        let fragment = &transcript[start..start + 250];
        for strand in [fragment.to_vec(), reverse_complement(fragment)] {
            let mut read = strand[..75].to_vec();
            if random.below(4) == 0 {
                read[random.below(75)] = b"ACGT"[random.below(4)];
            }
            let read = String::from_utf8(read).unwrap();
            writeln!(input, ">r{pair}\n{read}").unwrap();
        }
    }
    let work = directory("strand specific");
    let reads = work.join("reads.fa");
    fs::write(&reads, &input).unwrap();
    let (out, reads) = (work.join("out"), reads.to_str().unwrap());
    let out = out.to_str().unwrap();
    let hashing = ["-strand_specific", "-shortPaired", "-fasta", reads];
    velvet("velveth", &[&[out, "25"], &hashing[..]].concat());
    let options = ["-exp_cov", "auto", "-cov_cutoff", "4", "-ins_length", "250"];
    velvet("velvetg", &[&[out], &options[..]].concat());

    let contigs = fs::read_to_string(work.join("out/contigs.fa")).unwrap();
    assert_eq!(contigs.matches('>').count(), 1, "{contigs}");
    let contig: String = contigs.lines().skip(1).collect();
    let contig = contig.to_uppercase();
    assert!(contig.len() > 5900, "{}", contig.len());
    assert!(String::from_utf8(transcript).unwrap().contains(&contig));

    several_threads();
    let mut packed = Reads::new();
    for pair in mates(&input).chunks(2) {
        packed
            .push_pair(Library::Short(0), pair[0], pair[1])
            .unwrap();
    }
    let assembly = Assembler::new(25)
        .strand_specific(true)
        .expected_coverage(Coverage::Auto)
        .coverage_cutoff(Coverage::Value(4.0))
        .insert_length(Library::Short(0), 250, None)
        .assemble(&packed)
        .unwrap();
    assert_same(&assembly, out);
}

#[test]
fn reports_errors() {
    let work = directory("errors");
    let missing = work.join("missing.fa");
    let out = work.join("out");
    let arguments = [
        out.to_str().unwrap(),
        "31",
        "-fasta",
        missing.to_str().unwrap(),
    ];
    let output = run("velveth", &arguments);
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("missing.fa"), "{message}");
    assert_eq!(run("unknown", &[]).status.code(), Some(1));
}

/// The saved graph of long reads alone lists no read positions. Upstream then
/// ignores the pairs when velvetg runs again, and leaves the repeat unresolved.
#[test]
fn repeats_the_assembly_of_long_pairs() {
    let mut random = Random(0x0dd0_beef_1234_5677);
    let mut genome = random.bases(12_000);
    let repeat = genome[2000..2700].to_vec();
    genome[7000..7700].copy_from_slice(&repeat);
    let mut input = String::new();
    for pair in 0..500 {
        let start = random.below(genome.len() - 2000 + 1);
        let fragment = &genome[start..start + 2000];
        for strand in [fragment.to_vec(), reverse_complement(fragment)] {
            let read = String::from_utf8(strand[..300].to_vec()).unwrap();
            writeln!(input, ">r{pair}\n{read}").unwrap();
        }
    }
    let work = directory("long pairs");
    let reads = work.join("reads.fa");
    fs::write(&reads, &input).unwrap();
    let out = work.join("out");
    let directory = out.to_str().unwrap();
    velvet(
        "velveth",
        &[
            directory,
            "31",
            "-longPaired",
            "-fasta",
            reads.to_str().unwrap(),
        ],
    );
    let options = [
        "-exp_cov",
        "20",
        "-cov_cutoff",
        "0",
        "-ins_length_long",
        "2000",
    ];
    let [first, second] = [(); 2].map(|()| {
        velvet("velvetg", &[&[directory], &options[..]].concat());
        fs::read_to_string(out.join("contigs.fa")).unwrap()
    });
    // The genome, and what is left of the repeat
    assert_eq!(first.matches('>').count(), 2, "{first}");
    assert_eq!(second, first);

    several_threads();
    let mut packed = Reads::new();
    for pair in mates(&input).chunks(2) {
        packed.push_pair(Library::Long, pair[0], pair[1]).unwrap();
    }
    let assembly = Assembler::new(31)
        .expected_coverage(Coverage::Value(20.0))
        .coverage_cutoff(Coverage::Value(0.0))
        .insert_length(Library::Long, 2000, None)
        .assemble(&packed)
        .unwrap();
    assert_same(&assembly, directory);
}

/// The second read of a pair comes from the other strand of its transcript.
#[test]
fn maps_second_reads_to_the_strand_of_their_transcript() {
    let mut random = Random(0x1357_9bdf_0246_8ace);
    let reference = random.bases(300);
    let text = |bases: &[u8]| String::from_utf8(bases.to_vec()).unwrap();
    let work = directory("strand mapping");
    let (fasta, sam) = (work.join("reference.fa"), work.join("reads.sam"));
    fs::write(&fasta, format!(">chr1:1-300\n{}\n", text(&reference))).unwrap();
    let mut lines = String::new();
    for (flag, start) in [(65, 10), (145, 150)] {
        let bases = text(&reference[start..start + 50]);
        writeln!(
            lines,
            "r\t{flag}\tchr1\t{}\t60\t50M\t*\t0\t0\t{bases}\t*",
            start + 1
        )
        .unwrap();
    }
    fs::write(&sam, lines).unwrap();
    let out = work.join("out");
    velvet(
        "velveth",
        &[
            out.to_str().unwrap(),
            "21",
            "-strand_specific",
            "-reference",
            fasta.to_str().unwrap(),
            "-shortPaired",
            "-sam",
            sam.to_str().unwrap(),
        ],
    );
    let sequences = fs::read_to_string(out.join("Sequences")).unwrap();
    let mappings: Vec<_> = sequences
        .lines()
        .filter(|line| line.starts_with('M'))
        .collect();
    assert_eq!(mappings, ["M\t1\t10", "M\t-1\t150"]);
}

/// The cutoff removes a node that only long reads cover. A contig that they join
/// across it must hold its bases.
#[test]
fn keeps_bases_that_only_long_reads_cover() {
    let mut random = Random(0x0246_8ace_1357_9bdf);
    let mut piece = |length| random.bases(length);
    let (left, middle, right) = (piece(500), piece(100), piece(500));
    let (one, two) = (piece(100), piece(100));
    let genome = [&left[..], &one, &middle, &two, &right].concat();
    // Elsewhere the repeats have other neighbours, two so that they stay apart
    let copies =
        [&one, &one, &two, &two].map(|repeat| [&piece(500)[..], repeat, &piece(500)].concat());
    let text = |bases: &[u8]| String::from_utf8(bases.to_vec()).unwrap();
    let work = directory("long reads");
    let (short, long) = (work.join("short.fa"), work.join("long.fa"));
    let mut lines = String::new();
    let ends = [&genome[..600], &genome[700..]];
    for source in ends.into_iter().chain(copies.iter().map(|copy| &copy[..])) {
        for read in source.windows(60).step_by(2) {
            writeln!(lines, ">s\n{}", text(read)).unwrap();
        }
    }
    fs::write(&short, lines).unwrap();
    let mut lines = String::new();
    for start in [100, 150, 200] {
        writeln!(lines, ">l\n{}", text(&genome[start..start + 900])).unwrap();
    }
    fs::write(&long, lines).unwrap();
    let out = work.join("out");
    let out = out.to_str().unwrap();
    let (short, long) = (short.to_str().unwrap(), long.to_str().unwrap());
    velvet(
        "velveth",
        &[
            out, "21", "-short", "-fasta", short, "-long", "-fasta", long,
        ],
    );
    velvet("velvetg", &[out, "-exp_cov", "20", "-cov_cutoff", "3"]);
    let contigs = fs::read_to_string(Path::new(out).join("contigs.fa")).unwrap();
    let joined = [&left[100..], &one, &middle, &two, &right[..400]].concat();
    assert!(contigs.split('>').any(|contig| {
        let contig: String = contig.lines().skip(1).collect();
        let contig = contig.to_uppercase();
        contig.contains(&text(&joined)) || contig.contains(&text(&reverse_complement(&joined)))
    }));
}

/// Reads claim the k-mers that they share in the order of the input, whichever thread
/// hashes them first. Without `openmp` this only repeats the runs.
#[test]
fn threads_do_not_change_the_files() {
    let mut random = Random(0x2468_ace0_1357_9bdf);
    let genome = random.bases(15_000);
    let text = |bases: &[u8]| String::from_utf8(bases.to_vec()).unwrap();
    let work = directory("threads");
    let path = |name: &str| work.join(name).to_str().unwrap().to_owned();
    let mut write = |name, count, insert: usize, length: usize| {
        let mut fasta = String::new();
        for pair in 0..count {
            let start = random.below(genome.len() - insert);
            let fragment = &genome[start..start + insert];
            for strand in [fragment.to_vec(), reverse_complement(fragment)] {
                let mut read = strand[..length].to_vec();
                for _ in 0..length / 70 {
                    read[random.below(length)] = b"ACGT"[random.below(4)];
                }
                writeln!(fasta, ">r{pair}\n{}", text(&read)).unwrap();
            }
        }
        fs::write(work.join(name), fasta).unwrap();
    };
    write("short.fa", 3000, 300, 80);
    write("apart.fa", 1000, 1500, 70);
    write("long.fa", 60, 2500, 600);
    let mut references = String::new();
    for (number, start) in (0..15_000).step_by(3000).enumerate() {
        let mut bases = genome[start..start + 2000].to_vec();
        bases[900..920].fill(b'N');
        writeln!(references, ">chr{number}:1-2000\n{}", text(&bases)).unwrap();
    }
    fs::write(work.join("references.fa"), references).unwrap();
    let inputs = [
        "-shortPaired -fasta short.fa",
        "-reference -fasta references.fa -shortPaired -fasta short.fa -short -fasta apart.fa \
         -long -fasta long.fa",
        "-create_binary -strand_specific -shortPaired -fasta short.fa -shortPaired2 -fasta \
         apart.fa -longPaired -fasta long.fa",
    ];
    let compare = |number: usize| {
        let input = inputs[number];
        let results = |threads, round| {
            let out = path(&format!("{number} {threads} {round}"));
            let input = input.split_whitespace().map(|word| match word {
                word if word.ends_with(".fa") => path(word),
                word => word.to_owned(),
            });
            let hashing: Vec<_> = [out.clone(), "25".to_owned()]
                .into_iter()
                .chain(input)
                .collect();
            let hashing: Vec<_> = hashing.iter().map(String::as_str).collect();
            let assembly = "-exp_cov auto -cov_cutoff auto -ins_length 300 -ins_length2 1500";
            let assembly: Vec<_> = std::iter::once(&out[..])
                .chain(assembly.split_whitespace())
                .collect();
            for (command, arguments) in [("velveth", hashing), ("velvetg", assembly)] {
                let output = run_with_threads(threads, command, &arguments);
                assert!(output.status.success(), "{output:?}");
            }
            // The log holds times, and so does the header of binary reads.
            let mut files: Vec<_> = fs::read_dir(&out)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .filter(|name| name != "Log" && name != "CnyUnifiedSeq")
                .collect();
            files.sort();
            files
                .into_iter()
                .map(|name| (digest(&Path::new(&out).join(&name)), name))
                .collect::<Vec<_>>()
        };
        let expected = results(1, 0);
        assert!(expected.iter().any(|(_, name)| name == "Roadmaps"));
        for round in 1..=3 {
            for threads in [1, 2, 8] {
                assert_eq!(
                    results(threads, round),
                    expected,
                    "{threads} threads, {input}"
                );
            }
        }
    };
    std::thread::scope(|scope| {
        for number in 0..inputs.len() {
            let compare = &compare;
            scope.spawn(move || compare(number));
        }
    });
}

/// The order of arcs decides which path a contig takes. The program puts them in order
/// when it saves the graph, which the library does not.
#[test]
fn orders_arcs_like_the_program() {
    several_threads();
    let work = directory("arcs");
    for seed in [20, 121] {
        let mut random = Random(seed);
        let mut genome = random.bases(6000);
        for _ in 0..12 {
            let length = 20 + random.below(300);
            let (from, to) = (random.below(5600), random.below(5600));
            let repeat = genome[from..from + length].to_vec();
            genome[to..to + length].copy_from_slice(&repeat);
        }
        let mut other = genome.clone();
        for _ in 0..60 {
            other[random.below(6000)] = b"ACGT"[random.below(4)];
        }
        let mut reads = Reads::new();
        let mut fasta = String::new();
        for _ in 0..700 {
            let start = random.below(genome.len() - 300);
            let fragment = &[&genome, &other][random.below(2)][start..start + 300];
            let pair = [fragment.to_vec(), reverse_complement(fragment)].map(|strand| {
                let mut read = strand[..80].to_vec();
                read[random.below(80)] = b"ACGT"[random.below(4)];
                writeln!(fasta, ">r\n{}", std::str::from_utf8(&read).unwrap()).unwrap();
                read
            });
            reads
                .push_pair(Library::Short(0), &pair[0], &pair[1])
                .unwrap();
        }
        let input = work.join("reads.fa");
        fs::write(&input, fasta).unwrap();
        let out = work.join(seed.to_string());
        let out = out.to_str().unwrap();
        let input = input.to_str().unwrap();
        velvet("velveth", &[out, "31", "-shortPaired", "-fasta", input]);
        velvet("velvetg", &[out, "-exp_cov", "auto", "-cov_cutoff", "auto"]);
        let assembler = Assembler::new(31)
            .expected_coverage(Coverage::Auto)
            .coverage_cutoff(Coverage::Auto);
        assert_same(&assembler.assemble(&reads).unwrap(), out);
    }
}

/// The original empties the file before reading it.
#[test]
fn refuses_to_overwrite_its_input() {
    let work = directory("own input");
    let input = work.join("Sequences");
    fs::write(&input, ">a\nACGTACGTACGTACGTACGTACGTACGTACGT\n").unwrap();
    let before = digest(&input);
    let arguments = [
        work.to_str().unwrap(),
        "21",
        "-fasta",
        input.to_str().unwrap(),
    ];
    assert!(!run("velveth", &arguments).status.success());
    assert_eq!(digest(&input), before);
}

/// The manual says that the order of velvetg's options does not matter.
#[test]
fn option_order_does_not_matter() {
    let work = directory("option order");
    let input = work.join("reads.fa");
    fs::write(&input, reads()).unwrap();
    let options = [["-read_trkg", "no"], ["-unused_reads", "yes"]];
    let results = [[0, 1], [1, 0]].map(|order| {
        let out = work.join(order[0].to_string());
        let out = out.to_str().unwrap();
        velvet(
            "velveth",
            &[out, "31", "-shortPaired", "-fasta", input.to_str().unwrap()],
        );
        velvet(
            "velvetg",
            &[&[out], &order.map(|n| options[n]).concat()[..]].concat(),
        );
        ["contigs.fa", "stats.txt", "UnusedReads.fa"].map(|name| digest(&Path::new(out).join(name)))
    });
    assert_eq!(results[0], results[1]);
}

/// VELVET-B037: later runs ignored settings for error correction.
#[test]
fn a_later_run_uses_new_settings_for_error_correction() {
    let mut random = Random(0x1122_3344_5566_7788);
    let genome = random.bases(12_000);
    let mut variant = genome.clone();
    for position in (200..11_800).step_by(400) {
        for position in [position, position + 20] {
            variant[position] = if variant[position] == b'A' {
                b'C'
            } else {
                b'A'
            };
        }
    }
    let mut short = String::new();
    for number in 0..6000 {
        let source = if number % 3 == 0 { &variant } else { &genome };
        let start = random.below(genome.len() - 80);
        let mut read = source[start..start + 80].to_vec();
        if number % 4 == 0 {
            read[random.below(80)] = b"ACGT"[random.below(4)];
        }
        writeln!(short, ">s{number}\n{}", std::str::from_utf8(&read).unwrap()).unwrap();
    }
    let mut long = String::new();
    for number in 0..40 {
        let start = random.below(genome.len() - 900);
        let mut read = genome[start..start + 900].to_vec();
        // A tip, which -conserveLong keeps
        read.extend(random.bases(25));
        writeln!(long, ">l{number}\n{}", std::str::from_utf8(&read).unwrap()).unwrap();
    }
    let work = directory("later settings");
    let (short_file, long_file) = (work.join("short.fa"), work.join("long.fa"));
    fs::write(&short_file, short).unwrap();
    fs::write(&long_file, long).unwrap();
    let hash = |name: &str| {
        let out = work.join(name).to_str().unwrap().to_owned();
        let short = ["-fasta", "-short", short_file.to_str().unwrap()];
        let long = ["-long", long_file.to_str().unwrap()];
        velvet("velveth", &[&[&out, "21"], &short[..], &long].concat());
        out
    };
    let digests = |out: &str, names: &[&str]| -> Vec<u64> {
        (names.iter().map(|name| digest(&Path::new(out).join(name)))).collect()
    };
    let results = ["contigs.fa", "stats.txt", "LastGraph"];
    for (tracking, saved) in [("no", "Graph"), ("yes", "Graph2")] {
        let common = ["-cov_cutoff", "3", "-read_trkg", tracking];
        let out = hash(&format!("later {tracking}"));
        let later = [&[&out[..]], &common[..]].concat();
        velvet("velvetg", &later);
        let first = digests(&out, &results);
        velvet("velvetg", &later);
        let plain = digests(&out, &results);
        let kept = digests(&out, &[saved, "PreGraph"]);
        for options in [
            ["-max_branch_length", "20"],
            ["-max_divergence", "0.01"],
            ["-max_gap_count", "0"],
            ["-conserveLong", "yes"],
        ] {
            let fresh = hash(&format!("fresh {tracking} {}", options[0]));
            velvet("velvetg", &[&[&fresh[..]], &common[..], &options].concat());
            let expected = digests(&fresh, &results);
            assert_ne!(expected, first, "{options:?}");
            velvet("velvetg", &[&later[..], &options].concat());
            assert_eq!(digests(&out, &results), expected, "{options:?}");
            // Runs without the option go on as before.
            velvet("velvetg", &later);
            assert_eq!(digests(&out, &results), plain);
            assert_eq!(digests(&out, &[saved, "PreGraph"]), kept);
            assert!(!Path::new(&out).join("PreGraph.part").exists());
        }
    }

    // Without the files from before the correction, it is an error.
    let out = hash("cleaned");
    let missing = |options: &[&str]| {
        let output = run("velvetg", &[&[&out[..]], options].concat());
        let message = String::from_utf8(output.stdout).unwrap();
        let file = message.lines().find_map(|line| {
            let (path, _) = line.split_once(" is missing.")?;
            Some(path.rsplit('/').next().unwrap().to_owned())
        });
        assert_eq!(output.status.code(), Some(file.is_some().into()));
        file
    };
    for _ in 0..2 {
        assert_eq!(missing(&["-clean", "yes", "-conserveLong", "yes"]), None);
    }
    assert_eq!(missing(&["-clean", "yes"]), None);
    assert_eq!(missing(&["-max_gap_count", "1"]), None);
    let roadmaps = missing(&["-conserveLong", "no"]);
    assert_eq!(roadmaps.as_deref(), Some("Roadmaps"));
    fs::remove_file(Path::new(&out).join("PreGraph")).unwrap();
    let pre_graph = missing(&["-max_gap_count", "1"]);
    assert_eq!(pre_graph.as_deref(), Some("PreGraph"));
    assert_eq!(missing(&[]), None);
}

/// References with gaps, two libraries of pairs, long reads and every other option.
#[test]
fn assembles_the_same_in_memory_with_every_option() {
    let mut random = Random(0x0f1e_2d3c_4b5a_6978);
    let genome = random.bases(20_000);
    let mut reference = genome[2000..8000].to_vec();
    reference[3000..3040].fill(b'N');
    reference[4000] = b'r';
    let short_reference = &genome[9000..9010];
    let mut pairs = |count, insert: usize, length: usize| -> Vec<Vec<u8>> {
        let mut reads = Vec::new();
        for _ in 0..count {
            let start = random.below(genome.len() - insert);
            let fragment = &genome[start..start + insert];
            for strand in [fragment.to_vec(), reverse_complement(fragment)] {
                let mut read = strand[..length].to_vec();
                read[random.below(length)] = b"ACGTN"[random.below(5)];
                reads.push(read);
            }
        }
        reads
    };
    let sets = [
        (
            "-reference",
            Library::Reference,
            vec![reference, short_reference.to_vec()],
        ),
        ("-shortPaired", Library::Short(0), pairs(1500, 300, 70)),
        // Shorter than the k-mers, so these only take up numbers.
        ("-short", Library::Short(0), pairs(3, 300, 20)),
        ("-longPaired", Library::Long, pairs(40, 3000, 501)),
        ("-shortPaired2", Library::Short(1), pairs(400, 1500, 66)),
    ];
    let work = directory("every option");
    let out = work.join("out");
    let out = out.to_str().unwrap();
    let mut hashing = vec![out.to_owned(), "27".to_owned()];
    let mut reads = Reads::new();
    for (option, library, sequences) in &sets {
        let path = work.join(option);
        let mut fasta = String::new();
        for (number, sequence) in sequences.iter().enumerate() {
            let sequence = std::str::from_utf8(sequence).unwrap();
            writeln!(fasta, ">chr{number}:1-{}\n{sequence}", sequence.len()).unwrap();
        }
        fs::write(&path, fasta).unwrap();
        hashing.extend([option, "-fasta", path.to_str().unwrap()].map(String::from));
        // In parts, as threads would
        for part in sequences.chunks(2) {
            let mut packed = Reads::with_capacity(2, 100);
            match (part, option.ends_with("Paired") || option.ends_with('2')) {
                ([first, second], true) => packed.push_pair(*library, first, second).unwrap(),
                _ => part
                    .iter()
                    .for_each(|read| packed.push(*library, read).unwrap()),
            }
            reads.append(&mut packed).unwrap();
        }
    }
    velvet(
        "velveth",
        &hashing.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    several_threads();

    let simple = ["-cov_cutoff", "auto", "-coverage_mask", "3"];
    let assembler = Assembler::new(27)
        .coverage_cutoff(Coverage::Auto)
        .coverage_mask(3);
    velvet("velvetg", &[&[out], &simple[..]].concat());
    let assembly = assembler.assemble(&reads).unwrap();
    assert_same(&assembly, out);
    assert_eq!(assembly.unused_reads, None);
    fs::remove_file(Path::new(out).join("Graph")).unwrap();

    velvet(
        "velvetg",
        &[&[out, "-unused_reads", "yes"], &simple[..]].concat(),
    );
    let assembly = assembler.track_reads(true).assemble(&reads).unwrap();
    assert_same(&assembly, out);
    assert!(assembly
        .contigs
        .iter()
        .any(|contig| contig.sequence.contains(&b'a')));
    let unused = fs::read_to_string(Path::new(out).join("UnusedReads.fa")).unwrap();
    let unused: Vec<usize> = (unused.lines())
        .filter_map(|line| {
            line.strip_prefix(">SEQUENCE_")?
                .split('_')
                .next()?
                .parse()
                .ok()
        })
        .map(|number: usize| number - 1)
        .collect();
    assert!(!unused.is_empty());
    assert_eq!(assembly.unused_reads.unwrap(), unused);
    for file in ["Graph2", "PreGraph"] {
        fs::remove_file(Path::new(out).join(file)).unwrap();
    }

    let options = "-exp_cov 9.5 -cov_cutoff 2.5 -long_cov_cutoff 0.01 -max_coverage 200 \
        -min_contig_lgth 100 -ins_length 300 -ins_length_sd 20 -ins_length2 1500 \
        -ins_length_long 3000 -ins_length_long_sd 100 -shortMatePaired2 yes -scaffolding yes \
        -coverage_mask 2 -max_branch_length 80 -max_divergence 0.1 -max_gap_count 2 \
        -min_pair_count 4 -long_mult_cutoff 1 -paired_exp_fraction 0.05 -conserveLong yes";
    let options: Vec<&str> = options.split_whitespace().collect();
    velvet("velvetg", &[&[out], &options[..]].concat());
    let assembly = Assembler::new(27)
        .expected_coverage(Coverage::Value(9.5))
        .coverage_cutoff(Coverage::Value(2.5))
        .long_coverage_cutoff(0.01)
        .max_coverage(200.0)
        .min_contig_length(100)
        .insert_length(Library::Short(0), 300, Some(20))
        .insert_length(Library::Short(1), 1500, None)
        .insert_length(Library::Long, 3000, Some(100))
        .mate_pairs(Library::Short(1))
        .scaffolding(true)
        .coverage_mask(2)
        .max_branch_length(80)
        .max_divergence(0.1)
        .max_gap_count(2)
        .min_pair_count(4)
        .long_multiplicity_cutoff(1)
        .paired_expected_fraction(0.05)
        .conserve_long(true)
        .assemble(&reads)
        .unwrap();
    assert_same(&assembly, out);
}

const EXPECTED: [u64; 5] = [
    0x00df_fb57_28ac_e931,
    0xcb51_9ac9_6745_6809,
    0x7992_db17_59f3_d734,
    0xf158_5686_196a_9459,
    0x6f44_830f_e3d7_19cd,
];
