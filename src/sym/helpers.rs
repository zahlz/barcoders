#[cfg(not(feature = "std"))]
pub use alloc::vec;
#[cfg(not(feature = "std"))]
pub use alloc::vec::Vec;
#[cfg(feature = "std")]
pub use std::vec;
#[cfg(feature = "std")]
pub use std::vec::Vec;

use crate::error::{Error, Result};
#[cfg(all(test, not(feature = "std")))]
use alloc::string::String;

/// Joins and flattens the given slice of &[u8] slices into a Vec<u8>.
pub fn join_slices(slices: &[&[u8]]) -> Vec<u8> {
    let total: usize = slices.iter().map(|s| s.len()).sum();
    let mut out = Vec::with_capacity(total);
    for s in slices {
        out.extend_from_slice(s);
    }
    out
}

/// Converts a string of decimal characters into a Vec of their numeric (0-9) values.
/// Returns `Error::Character` if any character is not a decimal digit.
#[allow(clippy::cast_possible_truncation)]
pub fn to_digits(data: &str) -> Result<Vec<u8>> {
    data.chars()
        .map(|c| c.to_digit(10).map(|n| n as u8).ok_or(Error::Character))
        .collect()
}

/// Calculates the checksum digit using a modulo-10 weighting algorithm.
pub fn modulo_10_checksum(data: &[u8], even_start: bool) -> u8 {
    let mut odds = 0;
    let mut evens = 0;

    for (i, d) in data.iter().enumerate() {
        match i % 2 {
            1 => odds += *d,
            _ => evens += *d,
        }
    }

    // EAN-13 (and some others?) barcodes use EVEN-first weighting to maintain
    // backwards compatibility.
    if even_start {
        odds *= 3;
    } else {
        evens *= 3;
    }

    match 10 - ((odds + evens) % 10) {
        10 => 0,
        n => n,
    }
}

/// Collapses a slice of binary digits into a `String` (e.g. `[1, 0, 1]` -> `"101"`).
/// Shared test helper used by the symbology unit tests.
#[cfg(test)]
#[allow(clippy::cast_lossless)]
pub(crate) fn collapse_vec(v: &[u8]) -> String {
    v.iter()
        .map(|d| core::char::from_digit(u32::from(*d), 10).unwrap())
        .collect()
}
