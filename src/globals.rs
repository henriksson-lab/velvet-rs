// Configuration constants from Velvet src/globals.h and its Makefile.
include!(concat!(env!("OUT_DIR"), "/velvet_config.rs"));

#[inline]
pub fn reverse_symbol(nucleotide: i8) -> i8 {
    if cfg!(feature = "color") {
        nucleotide
    } else {
        3 - nucleotide
    }
}

pub type boolean = i8;
pub type Nucleotide = i8;
pub type Descriptor = u8;
#[cfg(feature = "big-assembly")]
pub type IDnum = i64;
#[cfg(not(feature = "big-assembly"))]
pub type IDnum = i32;
pub type Coordinate = i64;
#[cfg(feature = "long-sequences")]
pub type ShortLength = i32;
#[cfg(not(feature = "long-sequences"))]
pub type ShortLength = i16;
pub type Time = f64;
pub type Quality = u8;
pub type Probability = f64;
pub type Category = i8;
#[cfg(feature = "very-big-assembly")]
pub type ArrayIdx = u64;
#[cfg(not(feature = "very-big-assembly"))]
pub type ArrayIdx = u32;
pub type KmerKey = u64;

#[cfg(feature = "big-assembly")]
pub type AtomicIDnum = std::sync::atomic::AtomicI64;
#[cfg(not(feature = "big-assembly"))]
pub type AtomicIDnum = std::sync::atomic::AtomicI32;

#[inline]
pub fn exit_debug(status: i32) -> ! {
    if cfg!(feature = "debug-assembly") {
        std::process::abort()
    } else {
        std::process::exit(status)
    }
}
