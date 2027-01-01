# Bugs in upstream Velvet

- Format: 1
- Upstream: Velvet 1.2.10, commit 89292832a4b4
- Audited: 2026-12-29, unknown rounds
- Not covered: unknown

These bugs are in Velvet 1.2.10 at the
[translated commit](https://github.com/dzerbino/velvet/tree/89292832a4b4aa21cfc6fc35045bc1639cadbcfa), and
unless an entry says otherwise, they are not reproduced here ("Rust" says what this port does).
[tests/upstream_fixes.patch](tests/upstream_fixes.patch) applies those that ordinary comparisons run into to
the original C code, so that both programs can still be compared byte for byte. For which of them the original
was run without the patch was not recorded, so their evidence is `read`. See [DEVIATIONS.md](DEVIATIONS.md)
for differences that are not bug fixes.

## Reading and hashing (`velveth`)

### VELVET-B001: The last of several reference sequences is never found
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:180-203, findReferenceCoordinate
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Several reference sequences: the lookup never reaches the last one (in sorted order). Reads mapped to it lose
their mapping.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B002: Mappings to compressed and `-fmtAuto` references are lost
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:491, fillReferenceCoordinateTable (reads the file as plain text)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-fasta.gz` or `-fmtAuto` references: the mappings are lost.

**Rust:** not reproduced.

### VELVET-B003: Mappings to references with `-` in the name are lost
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:491, fillReferenceCoordinateTable (splits the header at `:` and `-`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Ensembl headers, and names with `-`: the mappings are lost.

**Rust:** not reproduced.

### VELVET-B004: Positions are one too small for a reference given in reverse
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:736, 753, addMapping
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Reference given in reverse, `>name:2000-1`: positions are one too small, which loses mappings inside repeats.
With `-strand_specific`, the wrong strand is used.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B005: Masked k-mers of a reference pass for poly-A
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: kmerOccurenceTable.c:164, sortKmerOccurenceTable (also sorts the unused entries)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Reference containing `N`: masked k-mers pass for poly-A. A read loses its annotations from its first poly-A
k-mer on.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B006: A repeated reference k-mer that sorts last counts as unique
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: kmerOccurenceTable.c:203, sortKmerOccurenceTable (the loop starts at 1)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

A repeated reference k-mer that sorts last counts as unique.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B007: Mappings of the last read are ignored
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: splayTable.c:1225, inputSequenceArrayIntoSplayTableAndArchive (`mapCount` is not set)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

The mappings of the last read are ignored.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B008: The same mapping given twice counts as ambiguous
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: splayTable.c:328, getMostAppropriateHit
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Alignments with `=`/`X` operations, or an insertion and a deletion that cancel out: mappings inside repeats
are dropped as ambiguous.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B009: Secondary and supplementary SAM/BAM records are used as reads
- Type: logic
- Effect: wrong-result
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:851, readSAMFile; :1003, readBAMFile
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Secondary and supplementary SAM/BAM records can replace the read, which shortens it, or count as extra reads,
which breaks up pairs.

**Rust:** they are skipped. See VELVET-D007 in [DEVIATIONS.md](DEVIATIONS.md).

### VELVET-B010: Empty read names and names with tabs break the mappings
- Type: validation
- Effect: crash
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c, writeSeqName, writeMappedSequence; splayTable.c, parsing of the name lines
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Empty read names, names with tabs: wrong mappings or a crash.

**Rust:** not reproduced.

### VELVET-B011: Filters of a shorter k stay in force
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: kmer.c:61, resetWordFilter (the filters are only ever narrowed)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Several k-mer lengths in one run: filters of a shorter k stay in force. Roadmaps are wrong for some values of
`MAXKMERLENGTH`, such as 27, 45, 55 and 200.

**Rust:** not reproduced.

### VELVET-B012: k above the maximum fails after all
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:142, main (`hashLengthMax` is set before k is lowered at :159)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

k above the maximum: announces the maximum, then also tries a larger k and fails.

**Rust:** not reproduced.

### VELVET-B013: False key-length error with a small `MAXKMERLENGTH`
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: kmer.c:149, resetKeyFilter
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Small `MAXKMERLENGTH`: builds with 5 or 15 stop with a false key-length error.

**Rust:** not reproduced.

### VELVET-B014: `-create_binary` fails when the data ends at a 64 KiB boundary
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: binarySequences.c, writing and reading of the last buffer
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-create_binary` fails when the data ends at a 64 KiB boundary.

**Rust:** not reproduced.

### VELVET-B015: Reads can be duplicated by `-fmtAuto`
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: autoOpen.c:20, popenNoStderr (`fork` with unwritten output)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-fmtAuto` after another file: reads can be duplicated.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B016: A surplus record shifts all later pairs
- Type: logic
- Effect: wrong-result
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:914, readSAMFile; :1112, readBAMFile (`previous_paired`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

A surplus record of a read in a paired SAM/BAM library: it counts as half of a pair, so every later pair is
matched with the wrong mate.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B017: The last read of a truncated FastQ is dropped silently
- Type: error-handling
- Effect: false-success
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c, readFastXFile (stops at any negative value of `kseq_read`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Truncated FastQ: the last read is dropped silently.

**Rust:** an error.

## Assembly (`velvetg`)

### VELVET-B018: Nodes made from second reads are stored on the wrong strand
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: preGraphConstruction.c:386, createPreNodes
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-strand_specific` with paired reads: pre-graph nodes made from second reads are stored on the wrong strand,
get no coverage and are removed. Much of the assembly is lost. With `-reference` most of it comes back from
the references, but the contigs still differ.

**Rust:** not reproduced.

### VELVET-B019: Read tracking depends on the order of options
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c, main, parsing of `-read_trkg`, `-exp_cov` and `-unused_reads`
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-read_trkg no` after `-exp_cov` or `-unused_reads yes`: read tracking is off, so pairs are ignored.

**Rust:** the order of options does not matter.

### VELVET-B020: `-clean yes` undoes `-very_clean yes`
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c, main, parsing of `-clean` and `-very_clean`
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-very_clean yes -clean yes`: only the weaker cleaning is done.

**Rust:** not reproduced.

### VELVET-B021: Read positions are not counted and get lost
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c:3130, extractFrontOfNodeReads
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Read tracking: `extractFrontOfNodeReads` writes entries without counting them, so read positions are lost in
`Graph2` and `LastGraph`.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B022: Scaffolding uses the insert length of another library
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: scaffold.c:241, expectedNumberOfConnections; :1664, countShortReads (`cat` instead of `2 * cat`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Several paired libraries: scaffolding judges library 2 by the insert length of library 1.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B023: Distances from a node behind are applied in the wrong direction
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: shortReadPairs.c:492 (`integrateDerivativeDistances(..., true)`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Several paired libraries: distances derived from a node behind are applied as if it were ahead.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B024: An insert length deviation of 0 gives 0/0
- Type: numeric
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: scaffold.c:242, expectedNumberOfConnections; :1356, projectFromReadPair
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Insert length deviation of 0: merging two connections computes 0/0.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B025: Wrong read positions on the reverse strand after bubble merging
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: correctedGraph.c:1114
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Read positions on the reverse strand are wrong, often 0, after a bubble is merged in pieces. This shows in
`Graph2`, `LastGraph` and the AMOS file.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B026: Position and offset of a read are taken from different entries
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c:3510, injectShortReads
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Read positions: a read listed twice in a node after a merge gets the position of one entry and the offset of
the other. This shows in `LastGraph` and the AMOS file, and rarely in the contigs.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B027: The marker for "unknown" is turned into a position
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readCoherentGraph.c:368, adjustShortReads
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Reads with an unknown position: merging nodes turns the marker for "unknown" into a position.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B028: Offsets of long reads are shifted too far
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readCoherentGraph.c:339-345, admitGroupies; :299-310, updateMembers
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads: offsets are shifted too far when nodes are merged. Covered bases are printed in lower case, and
reads go missing from the AMOS file.

The old list had this together with VELVET-B029, with the same consequences for both.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B029: Offsets of long reads are shifted twice
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: shortReadPairs.c:713-725 (start and finish of both twins are moved)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads: offsets are shifted twice when nodes are merged. Covered bases are printed in lower case, and
reads go missing from the AMOS file.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B030: Two passes of a long read through a node can be fused
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: shortReadPairs.c:613, goesToNode; :713
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads: two passes of a read through a node can be fused into one.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B031: A missing `else` adds false connections
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: scaffold.c:1332, projectFromSingleRead
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads: a missing `else` adds false connections.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B032: Contigs are joined along the first read found
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readCoherentGraph.c:156-175, uniqueNodesConnect
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads: two contigs are joined along the first read found, even if it leaves out the ends of the contigs.
About k-1 bases can then be repeated at the join.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** the read that leaves out the least is used.

### VELVET-B033: Bases of removed nodes are left out of contigs
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readCoherentGraph.c:379-423, bypass
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads or references: where a coverage cutoff removed a node, the contig is joined across it, and the
bases in between are left out without a sign.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** they are taken from the read. See VELVET-D009 in [DEVIATIONS.md](DEVIATIONS.md).

### VELVET-B034: A read that starts in a node gives links at distance 0
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: scaffold.c:1295, projectFromSingleRead
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads: a read that starts in a node links the next one in both directions at distance 0, so scaffold gaps
are too short.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B035: Pairs are ignored when `velvetg` runs again on long reads
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c:409, main, after importGraph
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Long reads only, `velvetg` run again: read tracking is off after `Graph2` is loaded, so pairs are ignored and
repeats are not resolved.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B036: A saved graph is loaded with another order of arcs
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c:2186, importGraph
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`velvetg` run again: arcs are loaded in another order than they were saved, so the contigs can differ from
those of a fresh run with the same options.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B037: New settings for error correction are ignored in a later run
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c:310-318, 409, main
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`velvetg` run again with `-max_branch_length`, `-max_divergence`, `-max_gap_count` or `-conserveLong`: the
saved graph is already corrected, so error correction ignores the new values without a message.

The patch adds the same warning to the original.

**Rust:** if one of these options is given, the saved graph is not used. The run starts from `ConnectedGraph` or
`PreGraph`, which are from before the correction, and gives the same result as a first run with these options. Tips are
already removed from `PreGraph`, so `-conserveLong` starts from `Roadmaps`. `-clean yes` therefore keeps `Roadmaps` if
`-conserveLong` is given. If the file is missing, the run stops with an error.

`Graph`, `Graph2` and `PreGraph` stay as they are. A later run without the options uses them, as in the original: it then
has the settings of the run that made them, which the files do not tell.

### VELVET-B038: Second reads lose their mapping with `-strand_specific`
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:920, readSAMFile; :1118, readBAMFile
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

References with `-strand_specific` and paired SAM/BAM: second reads lose their mapping, or get that of the
other strand.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B039: The wrong copy of a repeat is chosen for reads without a mapping
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: splayTable.c:397, findOrInsertOccurenceInSplayTable
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

References with repeats: for reads without a mapping, the expected position is off by k-1, so the wrong copy
of a repeat is chosen, or none.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B040: False "Overlapping reference coordinates"
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:115, compareRefCoords (never returns a negative value for strands)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

References on both strands with `-strand_specific`: `velveth` can stop with a false "Overlapping reference
coordinates".

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B041: Reference markers are merged into unrelated nodes
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: correctedGraph.c:1971-2004, concatenateNodesAndVaccinate
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

References: when error correction joins nodes, reference markers are merged into unrelated nodes. Many
reference alignments are wrong or missing.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B042: The paths of error correction are taken for reads 1 and 2
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: correctedGraph.c:2187-2193, pathContainsReference
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

References: the two paths compared during error correction use sequence numbers 1 and 2, which are taken for
those reads. This also reads past an array.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B043: Mean coverage is cut to a whole number
- Type: integer
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:1258, 1276, 1316, 1363, 1381, 1423
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Fractional `-cov_cutoff` (also `auto`), `-long_cov_cutoff` and any `-max_coverage`: the mean coverage of a
node is cut to a whole number before it is compared, so a cutoff of 5.5 removes a node of coverage 5.96.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B044: `-shortMatePaired<n>` can be ignored
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c:616, main (`pebbleRounds`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-shortMatePaired<n>` with three or more categories: the mate pairs can be ignored without a message.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B045: Read counts in `stats.txt` cover one strand only
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:429-444, printShortCounts
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Read counts in `stats.txt`: `short*_nb` counts the reads of one strand only.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B046: Lower case of the coverage mask is off by one base
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:759-788, lowCoverageRegions
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Coverage mask: lower case is off by one base, and wrong at the ends of contigs.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B047: Bases covered only by short reads are masked
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c:638, main; graphStats.c:965, exportLongNodeSequences
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Coverage mask: with long reads and no read tracking, bases covered only by short reads are masked.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B048: `short*_Ocov` leaves out nodes joined over a gap
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: shortReadPairs.c:1049, pushNeighbours
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Joins over a gap: `short*_Ocov` in `stats.txt` leaves out the joined node.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B049: Wrong coordinates in the alignment file
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:2054-2063, velvetFprintfReferenceMapping
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-alignments yes`: wrong coordinates on the reverse strand and for reversed references.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B050: Extra columns in the alignment file
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:1995, collectReferenceCoords
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-alignments yes`: extra columns for references without coordinates.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B051: Placeholder names in the alignment file with binary input
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: database
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:1956, collectReferenceCoords
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-alignments yes`: placeholder names with binary input.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B052: The last piece of a scaffold is too short in the AMOS file
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graphStats.c:1663, exportAMOSNode
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-amos_file yes`: the last piece of a scaffold lacks k-1 bases in its `clr` field.

**Rust:** not reproduced.

### VELVET-B053: Coverage above 2^31 k-mers wraps
- Type: integer
- Effect: wrong-result
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c:54-57, 1522-1580 (`IDnum virtualCoverage`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Coverage above 2^31 k-mers: it wraps to a negative number and the contig is dropped.

**Rust:** not reproduced.

### VELVET-B054: Read offsets above 32767 are cut when `Graph2` is read back
- Type: integer
- Effect: wrong-result
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c:2242, importGraph (`%hd`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`long-sequences` (`LONGSEQUENCES=1` upstream): read offsets above 32767 are cut to 16 bits when `Graph2` is
read back.

**Rust:** not reproduced.

## Lost or mixed-up files

### VELVET-B055: Rerunning `velveth` replaces the reads of other directories
- Type: validation
- Effect: false-success
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:234-285, main (files are written through links)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Rerunning `velveth` on one directory of a run with several k-mer lengths wrote through links into the other
directories, replacing or deleting their reads.

**Rust:** not reproduced.

### VELVET-B056: `-reuse_Sequences -create_binary` deletes `Sequences`
- Type: logic
- Effect: false-success
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:234-239, main
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-reuse_Sequences -create_binary` deleted `Sequences`.

**Rust:** not reproduced.

### VELVET-B057: `velveth` empties its own input file
- Type: validation
- Effect: false-success
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c, parseDataAndReadFiles (the output is opened first)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`velveth DIR k -fasta DIR/Sequences` emptied the file before reading it.

**Rust:** it is refused.

### VELVET-B058: `-reference` with binary files and several k-mer lengths stops
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:262-285, main (the `.names` file is not linked)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-reference` with `-create_binary` and several k-mer lengths stopped in the second directory.

**Rust:** not reproduced.

### VELVET-B059: `-clean yes` removes a file that later runs need
- Type: logic
- Effect: crash
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c:674, main
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-clean yes` removed `Roadmaps` even with references. Switching read tracking on or off in a later run then
crashed.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** the file is kept.

### VELVET-B060: An old `Roadmaps` is combined with new reads
- Type: logic
- Effect: wrong-result
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:206-219, main (`Roadmaps` is not among the files that are removed)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

An old `Roadmaps` survived a `-noHash` or failed run. `velvetg` then combined it with the new reads.

**Rust:** it is removed.

### VELVET-B061: `Roadmaps` and `Sequences` of different runs are accepted
- Type: validation
- Effect: wrong-result
- Trigger: malformed-file
- Input: local
- Severity: medium
- Security: no
- Evidence: read
- Location: run2.c, main, choice of input files
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`velvetg` accepted `Roadmaps` and `Sequences` of different runs.

**Rust:** not reproduced.

### VELVET-B062: An incomplete graph file can pass for a whole one
- Type: error-handling
- Effect: false-success
- Trigger: environment
- Input: local
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c, exportGraph (writes under the final name)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

A `Graph` or `Graph2` file cut off by an interruption could pass for a whole one.

**Rust:** they are written under another name and renamed.

### VELVET-B063: Failed writes end with exit status 0
- Type: error-handling (CWE-252)
- Effect: false-success
- Trigger: environment
- Input: local
- Severity: medium
- Security: no
- Evidence: read
- Location: utility.c:124, velvetFprintf (only checks the formatting into the buffer); `fclose` in all exporting functions
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Failed writes, also of `contigs.fa` and `stats.txt`, ended with exit status 0.

**Rust:** a read, write or decompression that fails is an error.

## Crashes, hangs and memory errors

### VELVET-B064: A missing input file dereferences a null pointer
- Type: memory (CWE-476)
- Effect: crash
- Trigger: environment
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c, openFastXFile
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Missing input files dereferenced a null pointer.

**Rust:** not reproduced.

### VELVET-B065: An empty first record dereferences a null pointer
- Type: memory (CWE-476)
- Effect: crash
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c, readFastXFile, writing of the sequence
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Empty first records dereferenced a null pointer.

**Rust:** not reproduced.

### VELVET-B066: SAM lines with too few fields dereference a null pointer
- Type: memory (CWE-476)
- Effect: crash
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: readSet.c:851, readSAMFile (`strtok`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

SAM lines with too few fields dereferenced a null pointer.

**Rust:** not reproduced.

### VELVET-B067: Long names, SAM lines, BAM reads and CIGARs overflow fixed-size buffers
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: rare-valid-input
- Input: user
- Severity: high
- Security: possible
- Evidence: read
- Location: readSet.c, writeSeqName, readSAMFile, readBAMFile (buffers of 5000 and 5001 bytes)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Fixed-size buffers overflowed on long names, SAM lines, BAM reads and CIGARs.

**Rust:** not reproduced.

### VELVET-B068: Long paths and k-mer length arguments overflow fixed-size buffers
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:138, main (`strcpy` to `buffer[100]`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Fixed-size buffers overflowed on long paths and k-mer length arguments. Only the command line can cause this.

**Rust:** not reproduced.

### VELVET-B069: Mapped reads shorter than k are read past their end
- Type: memory (CWE-125)
- Effect: memory-read
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: possible
- Evidence: read
- Location: splayTable.c:611, computeClearHSPs (reads k-1 bases without comparing the length)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Mapped reads shorter than k were read past their end.

**Rust:** not reproduced.

### VELVET-B070: Reads with many mappings use memory after it was freed
- Type: memory (CWE-416)
- Effect: memory-write
- Trigger: rare-valid-input
- Input: user
- Severity: high
- Security: possible
- Evidence: read
- Location: readSet.c:757, addMapping (the caller keeps the old pointer after `reallocOrExit`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Reads with many mappings used memory after it was freed. The next mapping of the read is written to the old
buffer.

**Rust:** not reproduced.

### VELVET-B071: The size of the alignment matrix overflows
- Type: integer (CWE-190)
- Effect: memory-write
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: correctedGraph.c:2556 (`(MAXREADLENGTH + 1) * (MAXREADLENGTH + 1)`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`-max_branch_length` above 46339 overflowed the size of the alignment matrix.

**Rust:** not reproduced.

### VELVET-B072: Endless loop when a read returns along the other strand
- Type: logic
- Effect: hang
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: possible
- Evidence: read
- Location: readCoherentGraph.c:308, updateMembers
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`velvetg` could loop forever when a long read or reference returns along the other strand of a node.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** not reproduced.

### VELVET-B073: The degree table of the Fibonacci heaps is too small
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: rare-valid-input
- Input: user
- Severity: high
- Security: possible
- Evidence: read
- Location: fib.c:576, fh_checkcons; :426, fh_consolidate (`a[d] = x`); dfib.c, the same functions
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

The degree table of the Fibonacci heaps was too small in the worst case. `fh_consolidate` reads and writes the
table at the degree of a node, without comparing it with the size. The entry was found by reading, and no
input that gets there is known.

**Rust:** not reproduced.

### VELVET-B074: The size of the arc table overflows above 357 million nodes
- Type: integer (CWE-190)
- Effect: crash
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: graph.c:1611, activateArcLookupTable
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

The size of the arc table overflowed above 357 million nodes.

Corrected in [tests/upstream_fixes.patch](tests/upstream_fixes.patch).

**Rust:** an error that names the `big-assembly` feature.

### VELVET-B075: Numbers in intermediate files are not checked
- Type: memory
- Effect: memory-error
- Trigger: malformed-file
- Input: database
- Severity: medium
- Security: possible
- Evidence: read
- Location: readSet.c, binarySequences.c, roadMap.c, preGraphConstruction.c and graph.c, functions that import files
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Read counts, IDs, lengths and positions in `Sequences`, `CnyUnifiedSeq`, `Roadmaps`, `PreGraph` and the graph
files were not checked. Truncated or edited files caused memory errors or endless loops.

**Rust:** they are reported as errors.

### VELVET-B076: The end of a file is compared as `char`
- Type: portability
- Effect: hang
- Trigger: option
- Input: user
- Severity: medium
- Security: possible
- Evidence: read
- Location: `char c` in graph.c:2053, 2275, 2438; graphReConstruction.c:472; preGraphConstruction.c:404; readSet.c:558; splayTable.c:868, 913, 1006
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Byte 0xFF was taken for the end of a file, and where `char` is unsigned (ARM Linux) the end of a file was not
recognised. Reading a reference then never ends. Elsewhere a file with the byte 0xFF is cut off there.

**Rust:** not reproduced.

### VELVET-B077: Pool allocators return misaligned pointers
- Type: portability
- Effect: none
- Trigger: default
- Input: user
- Severity: low
- Security: no
- Evidence: read
- Location: recycleBin.c, allocatePointer; allocArray.c
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Pool allocators returned misaligned pointers.

**Rust:** not reproduced.

## Threads

### VELVET-B078: The passage marker pool moves its table while threads read it
- Type: concurrency
- Effect: memory-read
- Trigger: option
- Input: local
- Severity: medium
- Security: possible
- Evidence: read
- Location: allocArray.c:131 (`reallocOrExit(array->blocks)`), used by passageMarker.c
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

The passage marker pool moved its table while other threads read it. This needs a build with `OPENMP=1`, and
can then happen with ordinary data.

**Rust:** not reproduced.

### VELVET-B079: `very-big-assembly` with threads cannot run `velvetg`
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: allocArray.c, newAllocArrayArray
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

`very-big-assembly` (`VBIGASSEMBLY=1` upstream) with threads could not run `velvetg`.

**Rust:** not reproduced.

### VELVET-B080: With threads, the output of `velveth` differs from run to run
- Type: nondeterminism
- Effect: wrong-result
- Trigger: option
- Input: local
- Severity: medium
- Security: no
- Evidence: reproduced
- Location: splayTable.c:62-160, and the parallel loop of inputSequenceArrayIntoSplayTableAndArchive
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2027-01-01); reported: unknown
- Port: fixed

In `velveth`, a k-mer belonged to whichever read was hashed first, and roadmaps were written in the order in
which threads finished them. Both the files and the contigs differed from run to run.

Measured on 1 January 2027 with upstream 1.2.10, built with OpenMP, on 250,000 read pairs of E. coli: 20 runs
with 8 threads gave 20 different sets of contigs. With 1 thread there was only one.

**Rust:** not reproduced.

### VELVET-B081: With threads, graphs differ between runs
- Type: nondeterminism
- Effect: wrong-result
- Trigger: option
- Input: local
- Severity: medium
- Security: no
- Evidence: read
- Location: graphReConstruction.c:1141, 1415, parallel loops over the reads
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Reads at repeats were marked by whichever thread came last, so graphs differed between runs. Passage markers
and the occurrences used to estimate insert lengths also depended on thread order.

**Rust:** not reproduced.

## Commands and options

### VELVET-B082: Directory names are passed to a shell without quotes
- Type: injection (CWE-78)
- Effect: rejects-valid
- Trigger: option
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: run.c:264-277, main (`system("rm -f ...")`, `system("ln -s ...")`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

With several k-mer lengths, `velveth` removes and links files with shell commands that contain the directory
name as it is. Names with spaces or other special characters fail, or are run as commands. Only the command
line can cause this. This was listed in DEVIATIONS.md before.

**Rust:** links and removals call the file system directly, so paths may contain spaces and other special
characters.

### VELVET-B083: `velveth` exits with 0 for an invalid k-mer length
- Type: error-handling
- Effect: false-success
- Trigger: invalid-option
- Input: option
- Severity: low
- Security: no
- Evidence: read
- Location: run.c:163-179, main (`return 0`)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

For an invalid k-mer length `velveth` prints its usage and exits with 0, without any output. This was listed
in DEVIATIONS.md before.

**Rust:** exits with status 1.

### VELVET-B084: Option values are not checked
- Type: validation
- Effect: wrong-result
- Trigger: invalid-option
- Input: option
- Severity: low
- Security: no
- Evidence: read
- Location: run2.c, main (results of `sscanf` are ignored)
- Upstream: found in 89292832a4b4; latest checked: 89292832a4b4 (2026-12-29); reported: unknown
- Port: fixed

Values that are not numbers are ignored, and the default or an earlier value is used. This was listed in
DEVIATIONS.md before.

**Rust:** option values that are not numbers, categories that do not exist, and insert lengths out of range
are refused.
