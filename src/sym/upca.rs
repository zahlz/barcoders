//! Encoder for UPCA barcodes.
//!
//! UPCA barcodes are common in retail in the US.
//!
//! This module defines types for:
//!   * UPC-A

use crate::error::Result;
use crate::sym::{helpers, FixedLenChecksummed, Parse};
use core::ops::Range;
use helpers::Vec;

/// Encoding mappings for UPC barcodes.
/// 1 = bar, 0 = no bar.
///
/// The two indices are:
/// * Left side encodings.
/// * Right side encodings.
pub const ENCODINGS: [[[u8; 7]; 10]; 2] = [
    [
        [0, 0, 0, 1, 1, 0, 1],
        [0, 0, 1, 1, 0, 0, 1],
        [0, 0, 1, 0, 0, 1, 1],
        [0, 1, 1, 1, 1, 0, 1],
        [0, 1, 0, 0, 0, 1, 1],
        [0, 1, 1, 0, 0, 0, 1],
        [0, 1, 0, 1, 1, 1, 1],
        [0, 1, 1, 1, 0, 1, 1],
        [0, 1, 1, 0, 1, 1, 1],
        [0, 0, 0, 1, 0, 1, 1],
    ],
    [
        [1, 1, 1, 0, 0, 1, 0],
        [1, 1, 0, 0, 1, 1, 0],
        [1, 1, 0, 1, 1, 0, 0],
        [1, 0, 0, 0, 0, 1, 0],
        [1, 0, 1, 1, 1, 0, 0],
        [1, 0, 0, 1, 1, 1, 0],
        [1, 0, 1, 0, 0, 0, 0],
        [1, 0, 0, 0, 1, 0, 0],
        [1, 0, 0, 1, 0, 0, 0],
        [1, 1, 1, 0, 1, 0, 0],
    ],
];

/// The left-hand guard pattern.
pub const LEFT_GUARD: [u8; 3] = [1, 0, 1];
/// The middle guard pattern.
pub const MIDDLE_GUARD: [u8; 5] = [0, 1, 0, 1, 0];
/// The right-hand guard pattern.
pub const RIGHT_GUARD: [u8; 3] = [1, 0, 1];

/// The UPCA barcode type.
#[derive(Debug)]
pub struct UPCA(Vec<u8>);

impl UPCA {
    /// Creates a new barcode.
    /// Returns Result<UPCA, Error> indicating parse success.
    pub fn new<T: AsRef<str>>(data: T) -> Result<Self> {
        Self::build(data.as_ref())
    }

    /// Calculates the checksum digit using a modulo-10 weighting algorithm.
    fn checksum_digit(&self) -> u8 {
        helpers::modulo_10_checksum(&self.0[..], false)
    }

    fn checksum_encoding(&self) -> [u8; 7] {
        Self::char_encoding(1, self.checksum_digit())
    }

    const fn char_encoding(side: usize, d: u8) -> [u8; 7] {
        ENCODINGS[side][d as usize]
    }

    fn left_digits(&self) -> &[u8] {
        &self.0[0..6]
    }

    fn right_digits(&self) -> &[u8] {
        &self.0[6..]
    }

    fn left_payload(&self) -> Vec<u8> {
        self.left_digits()
            .iter()
            .flat_map(|d| Self::char_encoding(0, *d))
            .collect()
    }

    fn right_payload(&self) -> Vec<u8> {
        self.right_digits()
            .iter()
            .flat_map(|d| Self::char_encoding(1, *d))
            .collect()
    }

    /// Encodes the barcode.
    /// Returns a Vec<u8> of binary digits.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        helpers::join_slices(
            &[
                &LEFT_GUARD[..],
                &self.left_payload()[..],
                &MIDDLE_GUARD[..],
                &self.right_payload()[..],
                &self.checksum_encoding()[..],
                &RIGHT_GUARD[..],
            ][..],
        )
    }
}

impl FixedLenChecksummed for UPCA {
    const PAYLOAD_LEN: usize = 11;
    const EVEN_START: bool = false;

    fn from_digits(digits: Vec<u8>) -> Self {
        Self(digits)
    }
}

impl Parse for UPCA {
    /// Returns the valid length of data acceptable in this type of barcode.
    fn valid_len() -> Range<usize> {
        11..12
    }
    fn is_valid_char(c: char) -> bool {
        c.is_ascii_digit()
    }
}

#[cfg(test)]
mod tests {
    use crate::error::Error;
    use crate::sym::helpers::collapse_vec;
    use crate::sym::upca::*;

    #[test]
    fn new_upca() {
        let upca = UPCA::new("72527273070");

        assert!(upca.is_ok());
    }

    #[test]
    fn invalid_data_upca() {
        let upca = UPCA::new("012345612a45");

        assert_eq!(upca.err().unwrap(), Error::Character);
    }

    #[test]
    fn invalid_len_upca() {
        let upca = UPCA::new("1234561234589");

        assert_eq!(upca.err().unwrap(), Error::Length);
    }

    #[test]
    fn invalid_checksum_upca() {
        let upca = UPCA::new("725272730705");

        assert_eq!(upca.err().unwrap(), Error::Checksum);
    }

    #[test]
    fn valid_checksum_upca() {
        let upca = UPCA::new("725272730706");

        assert!(upca.is_ok());
    }

    #[test]
    fn upce_encode() {
        let upca1 = UPCA::new("72527273070").unwrap();
        let upca2 = UPCA::new("738312014094").unwrap();
        let upca3 = UPCA::new("095421076611").unwrap();

        assert_eq!(collapse_vec(&upca1.encode()), "10101110110010011011000100100110111011001001101010100010010000101110010100010011100101010000101");
        assert_eq!(collapse_vec(&upca2.encode()), "10101110110111101011011101111010011001001001101010111001011001101011100111001011101001011100101");
        assert_eq!(collapse_vec(&upca3.encode()), "10100011010001011011000101000110010011001100101010111001010001001010000101000011001101100110101");
    }
}
