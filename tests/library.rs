//! Assembles in memory, without the command line program.
use velvet::{Assembler, Assembly, Coverage, Library, Reads, MAX_KMER_LENGTH, SHORT_LIBRARIES};

fn genome(length: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    let mut base = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        b"ACGT"[(state >> 60) as usize % 4]
    };
    (0..length).map(|_| base()).collect()
}

/// More than one thread makes the result depend on timing.
fn one_thread() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| std::env::set_var("OMP_NUM_THREADS", "1"));
}

fn reads(genome: &[u8]) -> Reads {
    let mut reads = Reads::new();
    for read in genome.windows(70).step_by(5) {
        reads.push(Library::Short(0), read).unwrap();
    }
    reads
}

fn assemble(reads: &Reads, k: usize) -> Assembly {
    one_thread();
    let assembler = Assembler::new(k).expected_coverage(Coverage::Auto);
    assembler.assemble(reads).unwrap()
}

#[test]
fn restores_the_genome() {
    let genome = genome(3000, 0x1234_5678_9abc_def1);
    let reads = reads(&genome);
    assert_eq!(reads.bases(), reads.len() * 70);
    // The same reads work for any length.
    for k in [21, 31] {
        let assembly = assemble(&reads, k);
        let [contig] = &assembly.contigs[..] else {
            panic!("{assembly:?}")
        };
        let forward = contig.sequence.to_ascii_uppercase();
        let complement = |base: &u8| b"TGCA"[b"ACGT".iter().position(|b| b == base).unwrap()];
        let reverse: Vec<u8> = forward.iter().rev().map(complement).collect();
        let holds = |part: &[u8]| genome.windows(part.len()).any(|window| window == part);
        assert!(forward.len() > 2800 && (holds(&forward) || holds(&reverse)));
        assert_eq!(assembly.graph.longest, forward.len() + 1 - k);
    }
}

/// Assemblies take turns, and neither they nor failures affect the next one.
#[test]
fn concurrent_assemblies_are_independent() {
    let inputs = [(1, 21), (2, 25), (3, 31)].map(|(seed, k)| (reads(&genome(2000, seed * 99)), k));
    let expected = inputs.each_ref().map(|(reads, k)| assemble(reads, *k));
    std::thread::scope(|scope| {
        for round in 0..6 {
            let ((reads, k), expected) = (&inputs[round % 3], &expected[round % 3]);
            scope.spawn(move || assert_eq!(&assemble(reads, *k), expected));
        }
    });
}

/// The thread numbers of a caller's own pool must not be taken for ours.
#[cfg(feature = "openmp")]
#[test]
fn runs_inside_another_thread_pool() {
    let reads = reads(&genome(2000, 77));
    let expected = assemble(&reads, 31);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(8)
        .build()
        .unwrap();
    pool.broadcast(|context| {
        if context.index() == 7 {
            assert_eq!(assemble(&reads, 31), expected);
        }
    });
}

#[test]
fn handles_input_without_contigs() {
    let tracked = |reads: &Reads| {
        one_thread();
        let assembler = Assembler::new(31).track_reads(true);
        let assembly = assembler.assemble(reads).unwrap();
        assert_eq!(assembly.contigs, []);
        assert_eq!(assembly.graph.nodes, 0);
        assembly.unused_reads.unwrap()
    };
    assert_eq!(tracked(&Reads::new()), []);
    let mut reads = Reads::new();
    reads.push(Library::Short(0), b"").unwrap();
    reads.push(Library::Short(0), b"ACGTACGTACG").unwrap();
    assert_eq!(tracked(&reads), [0, 1]);
    let mut reads = Reads::new();
    reads.push(Library::Reference, &genome(500, 5)).unwrap();
    tracked(&reads);
    reads.push(Library::Short(0), b"ACGT").unwrap();
    tracked(&reads);
}

#[test]
fn packs_letters_like_the_program() {
    let assemble = |genome: &[u8]| assemble(&reads(genome), 31);
    let upper = genome(1500, 9);
    let mut other = upper.to_ascii_lowercase();
    let unknown = upper.iter().position(|&base| base == b'A').unwrap();
    other[unknown] = b'N';
    assert_eq!(assemble(&other), assemble(&upper));
}

#[test]
fn reports_errors() {
    let mut reads = Reads::new();
    let mut fails = |library, sequence: &[u8], message: &str| {
        let error = reads.push(library, sequence).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
        assert!(reads.is_empty());
    };
    fails(Library::Short(SHORT_LIBRARIES), b"ACGT", "library");
    fails(Library::Short(0), &vec![b'A'; 70_000], "70000 bases");
    assert!(reads.push_pair(Library::Reference, b"A", b"C").is_err());
    let mut reference = Reads::new();
    reference.push(Library::Reference, b"ACGT").unwrap();
    reads.push(Library::Long, b"ACGT").unwrap();
    assert!(reads.push(Library::Reference, b"ACGT").is_err());
    assert!(reads.append(&mut reference).is_err());
    assert_eq!((reads.len(), reference.len()), (1, 1));

    let assembler = Assembler::new(21);
    for wrong in [
        Assembler::new(0),
        Assembler::new(22),
        Assembler::new(MAX_KMER_LENGTH + 1 + MAX_KMER_LENGTH % 2),
        (assembler.clone()).insert_length(Library::Short(SHORT_LIBRARIES), 300, None),
        assembler.clone().mate_pairs(Library::Long),
        (assembler.clone()).coverage_cutoff(Coverage::Value(f64::NAN)),
        assembler.clone().expected_coverage(Coverage::Value(-1.0)),
        assembler.clone().max_divergence(1.5),
        assembler.clone().max_gap_count(u32::MAX),
    ] {
        assert!(wrong.assemble(&reads).is_err(), "{wrong:?}");
    }
}
