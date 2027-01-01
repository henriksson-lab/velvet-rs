# Upstream bugs fixed in this translation

These bugs are in Velvet 1.2.10 at the
[translated commit](https://github.com/dzerbino/velvet/tree/89292832a4b4aa21cfc6fc35045bc1639cadbcfa)
and are not reproduced here. [tests/upstream_fixes.patch](tests/upstream_fixes.patch)
applies those that ordinary comparisons run into to the original C code, so that
both programs can still be compared byte for byte. See
[DEVIATIONS.md](DEVIATIONS.md) for differences that are not bug fixes.

## Bugs that change the result for valid input

### Reading and hashing (`velveth`)

| Input | What the original does |
| --- | --- |
| Several reference sequences | The lookup never reaches the last one (in sorted order). Reads mapped to it lose their mapping. |
| `-fasta.gz` or `-fmtAuto` references, Ensembl headers, names with `-` | The mappings are lost. |
| Reference given in reverse, `>name:2000-1` | Positions are one too small, which loses mappings inside repeats. With `-strand_specific`, the wrong strand is used. |
| Reference containing `N` | Masked k-mers pass for poly-A. A read loses its annotations from its first poly-A k-mer on. |
| Repeated reference k-mer that sorts last | It counts as unique. |
| Mappings of the last read | They are ignored. |
| Alignments with `=`/`X` operations, or an insertion and a deletion that cancel out | Mappings inside repeats are dropped as ambiguous. |
| Secondary and supplementary SAM/BAM records | They can replace the read, which shortens it, or count as extra reads, which breaks up pairs. They are skipped here. |
| Empty read names, names with tabs | Wrong mappings or a crash. |
| Several k-mer lengths in one run | Filters of a shorter k stay in force. Roadmaps are wrong for some values of `MAXKMERLENGTH`, such as 27, 45, 55 and 200. |
| k above the maximum | Announces the maximum, then also tries a larger k and fails. |
| Small `MAXKMERLENGTH` | Builds with 5 or 15 stop with a false key-length error. |
| `-create_binary` | Fails when the data ends at a 64 KiB boundary. |
| `-fmtAuto` after another file | Reads can be duplicated. |
| A surplus record of a read in a paired SAM/BAM library | It counts as half of a pair, so every later pair is matched with the wrong mate. |
| Truncated FastQ | The last read is dropped silently. It is an error here. |

### Assembly (`velvetg`)

| Input | What the original does |
| --- | --- |
| `-strand_specific` with paired reads | Pre-graph nodes made from second reads are stored on the wrong strand, get no coverage and are removed. Much of the assembly is lost. With `-reference` most of it comes back from the references, but the contigs still differ. |
| `-read_trkg no` after `-exp_cov` or `-unused_reads yes` | Read tracking is off, so pairs are ignored. The order of options does not matter here. |
| `-very_clean yes -clean yes` | Only the weaker cleaning is done. |
| Read tracking | `extractFrontOfNodeReads` writes entries without counting them, so read positions are lost in `Graph2` and `LastGraph`. |
| Several paired libraries | Scaffolding judges library 2 by the insert length of library 1. |
| Several paired libraries | Distances derived from a node behind are applied as if it were ahead. |
| Insert length deviation of 0 | Merging two connections computes 0/0. |
| Read positions on the reverse strand | They are wrong, often 0, after a bubble is merged in pieces. This shows in `Graph2`, `LastGraph` and the AMOS file. |
| Read positions | A read listed twice in a node after a merge gets the position of one entry and the offset of the other. This shows in `LastGraph` and the AMOS file, and rarely in the contigs. |
| Reads with an unknown position | Merging nodes turns the marker for "unknown" into a position. |
| Long reads | Offsets are shifted too far, or twice, when nodes are merged. Covered bases are printed in lower case, and reads go missing from the AMOS file. |
| Long reads | Two passes of a read through a node can be fused into one, and a missing `else` adds false connections. |
| Long reads | Two contigs are joined along the first read found, even if it leaves out the ends of the contigs. About k-1 bases can then be repeated at the join. The read that leaves out the least is used here. |
| Long reads or references | Where a coverage cutoff removed a node, the contig is joined across it, and the bases in between are left out without a sign. They are now taken from the read. |
| Long reads | A read that starts in a node links the next one in both directions at distance 0, so scaffold gaps are too short. |
| Long reads only, `velvetg` run again | Read tracking is off after `Graph2` is loaded, so pairs are ignored and repeats are not resolved. |
| `velvetg` run again | Arcs are loaded in another order than they were saved, so the contigs can differ from those of a fresh run with the same options. |
| `velvetg` run again with `-max_branch_length`, `-max_divergence`, `-max_gap_count` or `-conserveLong` | The saved graph is already corrected, so error correction ignores the new values without a message. There is a warning here. |
| References with `-strand_specific` and paired SAM/BAM | Second reads lose their mapping, or get that of the other strand. |
| References with repeats | For reads without a mapping, the expected position is off by k-1, so the wrong copy of a repeat is chosen, or none. |
| References on both strands with `-strand_specific` | `velveth` can stop with a false "Overlapping reference coordinates". |
| References | When error correction joins nodes, reference markers are merged into unrelated nodes. Many reference alignments are wrong or missing. |
| References | The two paths compared during error correction use sequence numbers 1 and 2, which are taken for those reads. This also reads past an array. |
| Fractional `-cov_cutoff` (also `auto`), `-long_cov_cutoff` and any `-max_coverage` | The mean coverage of a node is cut to a whole number before it is compared, so a cutoff of 5.5 removes a node of coverage 5.96. |
| `-shortMatePaired<n>` with three or more categories | The mate pairs can be ignored without a message. |
| Read counts in `stats.txt` | `short*_nb` counts the reads of one strand only. |
| Coverage mask | Lower case is off by one base, and wrong at the ends of contigs. With long reads and no read tracking, bases covered only by short reads are masked. |
| Joins over a gap | `short*_Ocov` in `stats.txt` leaves out the joined node. |
| `-alignments yes` | Wrong coordinates on the reverse strand and for reversed references, extra columns for references without coordinates, and placeholder names with binary input. |
| `-amos_file yes` | The last piece of a scaffold lacks k-1 bases in its `clr` field. |
| Coverage above 2^31 k-mers | It wraps to a negative number and the contig is dropped. |
| `long-sequences` | Read offsets above 32767 are cut to 16 bits when `Graph2` is read back. |

## Lost or mixed-up files

- Rerunning `velveth` on one directory of a run with several k-mer lengths wrote
  through links into the other directories, replacing or deleting their reads.
- `-reuse_Sequences -create_binary` deleted `Sequences`.
- `velveth DIR k -fasta DIR/Sequences` emptied the file before reading it. It is refused
  here.
- `-reference` with `-create_binary` and several k-mer lengths stopped in the second
  directory.
- `-clean yes` removed `Roadmaps` even with references. Switching read tracking on or off
  in a later run then crashed. The file is now kept.
- An old `Roadmaps` survived a `-noHash` or failed run. `velvetg` then combined it
  with the new reads. It is now removed.
- `velvetg` accepted `Roadmaps` and `Sequences` of different runs.
- A `Graph` or `Graph2` file cut off by an interruption could pass for a whole one. They are
  now written under another name and renamed.
- Failed writes, also of `contigs.fa` and `stats.txt`, ended with exit status 0.

## Crashes, hangs and memory errors

- Missing input files, empty first records, and SAM lines with too few fields
  dereferenced a null pointer.
- Fixed-size buffers overflowed on long names, SAM lines, BAM reads and CIGARs,
  paths, and k-mer length arguments.
- Mapped reads shorter than k were read past their end.
- Reads with many mappings used memory after it was freed.
- `-max_branch_length` above 46339 overflowed the size of the alignment matrix.
- `velvetg` could loop forever when a long read or reference returns along the other
  strand of a node.
- The degree table of the Fibonacci heaps was too small in the worst case.
- The size of the arc table overflowed above 357 million nodes. This is an error that
  names the `big-assembly` feature.
- Read counts, IDs, lengths and positions in `Sequences`, `CnyUnifiedSeq`,
  `Roadmaps`, `PreGraph` and the graph files were not checked. Truncated or edited
  files caused memory errors or endless loops. They are reported as errors.
- Byte 0xFF was taken for the end of a file, and where `char` is unsigned (ARM
  Linux) the end of a file was not recognised.
- Pool allocators returned misaligned pointers.

## Threads

- The passage marker pool moved its table while other threads read it.
- `very-big-assembly` with threads could not run `velvetg`.
- In `velveth`, a k-mer belonged to whichever read was hashed first, and roadmaps were
  written in the order in which threads finished them. Both the files and the contigs
  differed from run to run.
- Reads at repeats were marked by whichever thread came last, so graphs differed
  between runs. Passage markers and the occurrences used to estimate insert lengths
  also depended on thread order.
