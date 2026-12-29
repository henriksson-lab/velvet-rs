//! Runs both programs on small synthetic data, within one process.
//!
//! The expected digests come from the C version at the upstream commit this
//! crate translates, with `tests/upstream_fixes.patch` applied; `tests/upstream_conformance.py` compares many more cases.
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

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

fn directory(name: &str) -> PathBuf {
    // More than one worker makes velveth depend on timing, as upstream. The
    // first run in the process fixes their number, whichever test it is in.
    static ONE_WORKER: std::sync::Once = std::sync::Once::new();
    ONE_WORKER.call_once(|| std::env::set_var("OMP_NUM_THREADS", "1"));
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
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
    velvet::velveth([directory, "31", "-shortPaired", "-fasta", reads]).unwrap();
    velvet::velvetg([
        directory,
        "-exp_cov",
        "auto",
        "-cov_cutoff",
        "auto",
        "-ins_length",
        "270",
    ])
    .unwrap();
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
    // Global state left by a run, finished or failed, must not affect the next.
    assert!(velvet::velvetg([work.join("missing")]).is_err());
    assert_eq!(assemble(&work.join("two"), &input), first);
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
    fs::write(&reads, input).unwrap();
    let (out, reads) = (work.join("out"), reads.to_str().unwrap());
    let out = out.to_str().unwrap();
    let hashing = ["-strand_specific", "-shortPaired", "-fasta", reads];
    velvet::velveth([&[out, "25"], &hashing[..]].concat()).unwrap();
    let options = ["-exp_cov", "auto", "-cov_cutoff", "4", "-ins_length", "250"];
    velvet::velvetg([&[out], &options[..]].concat()).unwrap();

    let contigs = fs::read_to_string(work.join("out/contigs.fa")).unwrap();
    assert_eq!(contigs.matches('>').count(), 1, "{contigs}");
    let contig: String = contigs.lines().skip(1).collect();
    let contig = contig.to_uppercase();
    assert!(contig.len() > 5900, "{}", contig.len());
    assert!(String::from_utf8(transcript).unwrap().contains(&contig));
}

#[test]
fn reports_errors() {
    let work = directory("errors");
    let missing = work.join("missing.fa");
    let error = velvet::velveth([
        work.join("out").to_str().unwrap(),
        "31",
        "-fasta",
        missing.to_str().unwrap(),
    ])
    .unwrap_err();
    assert_eq!(error.status, 1);
    assert!(error.to_string().contains("missing.fa"), "{error}");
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
    fs::write(&reads, input).unwrap();
    let out = work.join("out");
    let directory = out.to_str().unwrap();
    velvet::velveth([
        directory,
        "31",
        "-longPaired",
        "-fasta",
        reads.to_str().unwrap(),
    ])
    .unwrap();
    let options = [
        "-exp_cov",
        "20",
        "-cov_cutoff",
        "0",
        "-ins_length_long",
        "2000",
    ];
    let [first, second] = [(); 2].map(|()| {
        velvet::velvetg([&[directory], &options[..]].concat()).unwrap();
        fs::read_to_string(out.join("contigs.fa")).unwrap()
    });
    // The genome, and what is left of the repeat
    assert_eq!(first.matches('>').count(), 2, "{first}");
    assert_eq!(second, first);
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
    velvet::velveth([
        out.to_str().unwrap(),
        "21",
        "-strand_specific",
        "-reference",
        fasta.to_str().unwrap(),
        "-shortPaired",
        "-sam",
        sam.to_str().unwrap(),
    ])
    .unwrap();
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
    velvet::velveth([
        out, "21", "-short", "-fasta", short, "-long", "-fasta", long,
    ])
    .unwrap();
    velvet::velvetg([out, "-exp_cov", "20", "-cov_cutoff", "3"]).unwrap();
    let contigs = fs::read_to_string(Path::new(out).join("contigs.fa")).unwrap();
    let joined = [&left[100..], &one, &middle, &two, &right[..400]].concat();
    assert!(contigs.split('>').any(|contig| {
        let contig: String = contig.lines().skip(1).collect();
        let contig = contig.to_uppercase();
        contig.contains(&text(&joined)) || contig.contains(&text(&reverse_complement(&joined)))
    }));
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
    assert!(velvet::velveth(arguments).is_err());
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
        velvet::velveth([out, "31", "-shortPaired", "-fasta", input.to_str().unwrap()]).unwrap();
        velvet::velvetg([&[out], &order.map(|n| options[n]).concat()[..]].concat()).unwrap();
        ["contigs.fa", "stats.txt", "UnusedReads.fa"].map(|name| digest(&Path::new(out).join(name)))
    });
    assert_eq!(results[0], results[1]);
}

/// The thread numbers of a caller's own pool must not be taken for ours.
#[cfg(feature = "openmp")]
#[test]
fn runs_inside_another_thread_pool() {
    let work = directory("other pool");
    let input = work.join("reads.fa");
    fs::write(&input, reads()).unwrap();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(8)
        .build()
        .unwrap();
    pool.broadcast(|context| {
        if context.index() == 7 {
            assemble(&work.join("out"), &input);
        }
    });
}

const EXPECTED: [u64; 5] = [
    0x00df_fb57_28ac_e931,
    0xcb51_9ac9_6745_6809,
    0x7992_db17_59f3_d734,
    0xf158_5686_196a_9459,
    0x6f44_830f_e3d7_19cd,
];
