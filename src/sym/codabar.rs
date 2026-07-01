//! Encoder for Codabar barcodes.
//!
//! Codabar is a simple, self-checking symbology without a standard for a checksum digit.
//!
//! Codabar is used in the USA by `FedEx`, some Hospitals, and photo labs.
//!
//! Barcodes of this variant should start and end with either A, B, C, or D depending on
//! the industry.

use super::helpers::Vec;
use crate::error::{Error, Result};
use crate::sym::Parse;

/// The Codabar barcode type.
///
/// The payload is stored as the resolved bit-pattern for each character so that encoding is a
/// direct copy rather than a per-symbol lookup.
#[derive(Debug)]
pub struct Codabar(Vec<&'static [u8]>);

impl Codabar {
    /// Maps a character to its Codabar bit-pattern, or `None` if it is not encodable.
    /// This is the single source of truth for both the valid alphabet and the encodings.
    const fn char_pattern(c: char) -> Option<&'static [u8]> {
        match c {
            '0' => Some(&[1, 0, 1, 0, 1, 0, 0, 1, 1]),
            '1' => Some(&[1, 0, 1, 0, 1, 1, 0, 0, 1]),
            '2' => Some(&[1, 0, 1, 0, 0, 1, 0, 1, 1]),
            '3' => Some(&[1, 1, 0, 0, 1, 0, 1, 0, 1]),
            '4' => Some(&[1, 0, 1, 1, 0, 1, 0, 0, 1]),
            '5' => Some(&[1, 1, 0, 1, 0, 1, 0, 0, 1]),
            '6' => Some(&[1, 0, 0, 1, 0, 1, 0, 1, 1]),
            '7' => Some(&[1, 0, 0, 1, 0, 1, 1, 0, 1]),
            '8' => Some(&[1, 0, 0, 1, 1, 0, 1, 0, 1]),
            '9' => Some(&[1, 1, 0, 1, 0, 0, 1, 0, 1]),
            '-' => Some(&[1, 0, 1, 0, 0, 1, 1, 0, 1]),
            '$' => Some(&[1, 0, 1, 1, 0, 0, 1, 0, 1]),
            ':' => Some(&[1, 1, 0, 1, 0, 1, 1, 0, 1, 1]),
            '/' => Some(&[1, 1, 0, 1, 1, 0, 1, 0, 1, 1]),
            '.' => Some(&[1, 1, 0, 1, 1, 0, 1, 1, 0, 1]),
            '+' => Some(&[1, 0, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1]),
            'A' => Some(&[1, 0, 1, 1, 0, 0, 1, 0, 0, 1]),
            'B' => Some(&[1, 0, 1, 0, 0, 1, 0, 0, 1, 1]),
            'C' => Some(&[1, 0, 0, 1, 0, 0, 1, 0, 1, 1]),
            'D' => Some(&[1, 0, 1, 0, 0, 1, 1, 0, 0, 1]),
            _ => None,
        }
    }

    /// Creates a new barcode.
    /// Returns Result<Codabar, Error> indicating parse success.
    pub fn new<T: AsRef<str>>(data: T) -> Result<Self> {
        let patterns = Self::parse(data.as_ref())?
            .chars()
            .map(|c| Self::char_pattern(c).ok_or(Error::Character))
            .collect::<Result<Vec<_>>>()?;

        Ok(Self(patterns))
    }

    /// Encodes the barcode.
    /// Returns a Vec<u8> of binary digits.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let last = self.0.len() - 1;
        let total = self.0.iter().map(|p| p.len()).sum::<usize>() + last;
        let mut enc: Vec<u8> = Vec::with_capacity(total);

        for (i, &pattern) in self.0.iter().enumerate() {
            enc.extend_from_slice(pattern);

            if i < last {
                enc.push(0);
            }
        }

        enc
    }
}

impl Parse for Codabar {
    const MIN_LEN: usize = 1;
    const MAX_LEN: usize = 256;

    /// A character is valid iff it has a Codabar encoding.
    fn is_valid_char(c: char) -> bool {
        Self::char_pattern(c).is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::error::Error;
    use crate::sym::codabar::*;
    use crate::sym::helpers::collapse_vec;

    #[test]
    fn invalid_length_codabar() {
        let codabar = Codabar::new("");

        assert_eq!(codabar.err().unwrap(), Error::Length);
    }

    #[test]
    fn invalid_data_codabar() {
        let codabar = Codabar::new("A12345G");

        assert_eq!(codabar.err().unwrap(), Error::Character);
    }

    #[test]
    fn codabar_encode() {
        let codabar_a = Codabar::new("A1234B").unwrap();
        let codabar_b = Codabar::new("A40156B").unwrap();

        assert_eq!(
            collapse_vec(&codabar_a.encode()),
            "1011001001010101100101010010110110010101010110100101010010011"
        );
        assert_eq!(
            collapse_vec(&codabar_b.encode()),
            "10110010010101101001010101001101010110010110101001010010101101010010011"
        );
    }
}
