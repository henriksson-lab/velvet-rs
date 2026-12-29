//! Reads as the library takes them, packed for the translated code.
use crate::platform::{c_uchar, size_t};
use crate::src::globals::{Category, Coordinate, IDnum, ShortLength, CATEGORIES};
use crate::src::graphStats::{readSet_st, tString_st};
use crate::src::readSet::{computeSecondInPair, newReadSet};
use crate::src::utility::mallocOrExit3;
use crate::Error;

/// How many libraries of short reads there can be. The environment variable
/// `VELVET_CATEGORIES` sets it at build time.
pub const SHORT_LIBRARIES: usize = CATEGORIES as usize;

/// Where a read comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Library {
    /// Short reads. Libraries with different insert lengths need different numbers,
    /// from 0 to [`SHORT_LIBRARIES`] - 1.
    Short(usize),
    /// Long reads or contigs of another assembly.
    Long,
    /// Reference sequences, which guide the assembly and are not part of it.
    Reference,
}

/// Reads to assemble, packed into two bits per base as they are added.
///
/// Letters other than `ACGTacgt` are read as `A`. In references they are gaps.
///
/// ```
/// # fn main() -> Result<(), velvet::Error> {
/// use velvet::{Library, Reads};
///
/// let mut reads = Reads::new();
/// reads.push(Library::Short(0), b"ACGTTGCAAC")?;
/// reads.push_pair(Library::Short(1), b"TTGACCA", b"GGCATTA")?;
/// assert_eq!(reads.len(), 3);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Reads {
    /// Every read starts on a new byte.
    packed: Vec<u8>,
    lengths: Vec<u32>,
    categories: Vec<Category>,
    references: usize,
    /// Unknown letters in references: sequence, first and last.
    masks: Vec<(usize, Coordinate, Coordinate)>,
}

/// Up to this length, the translated code can count the bases of a read.
fn longest(library: Library) -> usize {
    match library {
        // Positions in short reads have 16 bits in every build.
        Library::Short(_) => (ShortLength::MAX as usize).min(u16::MAX as usize),
        _ => (ShortLength::MAX as usize).min(i32::MAX as usize - 3),
    }
}

impl Reads {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reserves room for this many reads and bases.
    pub fn with_capacity(reads: usize, bases: usize) -> Self {
        Reads {
            packed: Vec::with_capacity(bases / 4 + reads),
            lengths: Vec::with_capacity(reads),
            categories: Vec::with_capacity(reads),
            ..Self::default()
        }
    }

    /// Adds a read without a partner, or a reference. References come first.
    pub fn push(&mut self, library: Library, sequence: &[u8]) -> Result<(), Error> {
        let category = self.category(library)?;
        self.check(library, sequence, 1)?;
        self.add(category, sequence);
        Ok(())
    }

    /// Adds both reads of a pair, which face each other.
    pub fn push_pair(
        &mut self,
        library: Library,
        first: &[u8],
        second: &[u8],
    ) -> Result<(), Error> {
        if library == Library::Reference {
            return Err(Error::new("references have no pairs"));
        }
        let category = self.category(library)? + 1;
        self.check(library, first, 2)?;
        self.check(library, second, 2)?;
        self.add(category, first);
        self.add(category, second);
        Ok(())
    }

    /// Moves the reads of `other` to the end. Threads can thus each pack a part.
    pub fn append(&mut self, other: &mut Reads) -> Result<(), Error> {
        self.check_count(other.len())?;
        if other.references > 0 && self.references < self.len() {
            return Err(Error::new(REFERENCES_FIRST));
        }
        let offset = self.len();
        self.masks.extend(
            (other.masks.drain(..)).map(|(index, first, last)| (index + offset, first, last)),
        );
        self.references += std::mem::take(&mut other.references);
        self.packed.append(&mut other.packed);
        self.lengths.append(&mut other.lengths);
        self.categories.append(&mut other.categories);
        Ok(())
    }

    /// The number of sequences, counting both reads of a pair and references.
    pub fn len(&self) -> usize {
        self.lengths.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lengths.is_empty()
    }

    /// The number of bases in all sequences.
    pub fn bases(&self) -> usize {
        self.lengths.iter().map(|&length| length as usize).sum()
    }

    /// Upstream's number for unpaired reads of a library; pairs have the next one.
    fn category(&self, library: Library) -> Result<Category, Error> {
        match library {
            Library::Short(number) if number < SHORT_LIBRARIES => Ok(2 * number as Category),
            Library::Short(number) => Err(Error::new(format!(
                "there is no short read library {number}: this build has {SHORT_LIBRARIES}, \
                 numbered from 0 (VELVET_CATEGORIES)"
            ))),
            Library::Long => Ok(2 * CATEGORIES as Category),
            Library::Reference if self.references == self.len() => {
                Ok(2 * CATEGORIES as Category + 2)
            }
            Library::Reference => Err(Error::new(REFERENCES_FIRST)),
        }
    }

    fn check(&self, library: Library, sequence: &[u8], count: usize) -> Result<(), Error> {
        if sequence.len() > longest(library) {
            let hint = match library {
                Library::Short(_) if cfg!(feature = "long-sequences") => "Library::Long takes them",
                _ if cfg!(feature = "long-sequences") => "split it",
                _ => "enable the feature long-sequences",
            };
            return Err(Error::new(format!(
                "sequence {} has {} bases, more than the {} possible: {hint}",
                self.len(),
                sequence.len(),
                longest(library)
            )));
        }
        self.check_count(count)
    }

    fn check_count(&self, more: usize) -> Result<(), Error> {
        // The translated code counts one further, and negates the numbers.
        if self.len() + more >= IDnum::MAX as usize {
            return Err(Error::new(
                "there are too many reads for this build: enable the feature big-assembly",
            ));
        }
        Ok(())
    }

    fn add(&mut self, category: Category, sequence: &[u8]) {
        if category == 2 * CATEGORIES as Category + 2 {
            self.mask(sequence);
            self.references += 1;
        }
        let pack = |bases: &[u8]| {
            (bases.iter().rev()).fold(0, |codon, &base| codon << 2 | CODES[base as usize])
        };
        let codons = sequence.chunks_exact(4);
        let rest = codons.remainder();
        self.packed.extend(codons.map(pack));
        if !rest.is_empty() {
            self.packed.push(pack(rest));
        }
        self.lengths.push(sequence.len() as u32);
        self.categories.push(category);
    }

    fn mask(&mut self, sequence: &[u8]) {
        let index = self.len();
        let mut open = false;
        for (position, base) in sequence.iter().enumerate() {
            let known = matches!(base, b'A' | b'C' | b'G' | b'T' | b'a' | b'c' | b'g' | b't');
            let position = position as Coordinate;
            match self.masks.last_mut() {
                _ if known => {}
                Some((_, _, last)) if open => *last = position,
                _ => self.masks.push((index, position, position)),
            }
            open = !known;
        }
    }

    pub(crate) fn references(&self) -> usize {
        self.references
    }

    pub(crate) fn masks(&self) -> &[(usize, Coordinate, Coordinate)] {
        &self.masks
    }

    /// The reads for the translated code, which refer to the bases held here.
    ///
    /// # Safety
    /// The result must not outlive `self`, and its bases must not be written to.
    pub(crate) unsafe fn read_set(&self) -> *mut readSet_st {
        let count = self.len();
        let strings = mallocOrExit3(
            count as size_t,
            size_of::<tString_st>(),
            c"TightString".as_ptr(),
        ) as *mut tString_st;
        let mut start = self.packed.as_ptr();
        for (index, &length) in self.lengths.iter().enumerate() {
            strings.add(index).write(tString_st {
                sequence: start as *mut c_uchar,
                length: length as IDnum,
            });
            start = start.add(length.div_ceil(4) as usize);
        }
        let categories = mallocOrExit3(count, size_of::<Category>(), c"Category".as_ptr());
        let categories = categories as *mut Category;
        categories.copy_from_nonoverlapping(self.categories.as_ptr(), count);
        let reads = newReadSet();
        (*reads).tSequences = strings;
        (*reads).categories = categories;
        (*reads).readCount = count as IDnum;
        computeSecondInPair(reads);
        reads
    }
}

const REFERENCES_FIRST: &str = "references must be added before any reads";

/// The two bits of each letter.
static CODES: [u8; 256] = {
    let mut codes = [0; 256];
    let mut code = 0;
    while code < 4 {
        codes[b"ACGT"[code] as usize] = code as u8;
        codes[b"acgt"[code] as usize] = code as u8;
        code += 1;
    }
    codes
};
