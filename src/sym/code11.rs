//! Encoder for Code11 (USD-8) barcodes.
//!
//! Code11 is able to encode all of the decimal digits and the dash character. It is mainly
//! used in the telecommunications industry.
//!
//! Code11 is a discrete symbology. This encoder always provides a C checksum. For barcodes longer
//! than 10 characters, a second checksum digit (K) is appended.

use crate::error::{Error, Result};
use crate::sym::{helpers, Parse};
use core::iter::once;
use core::ops::Range;
use helpers::{vec, Vec};

// Character -> Binary mappings for each of the allowable characters.
// The special "full-ASCII" characters are represented with (, ), [, ].
const CHARS: [(char, &[u8]); 11] = [
    ('0', &[1, 0, 1, 0, 1, 1]),
    ('1', &[1, 1, 0, 1, 0, 1, 1]),
    ('2', &[1, 0, 0, 1, 0, 1, 1]),
    ('3', &[1, 1, 0, 0, 1, 0, 1]),
    ('4', &[1, 0, 1, 1, 0, 1, 1]),
    ('5', &[1, 1, 0, 1, 1, 0, 1]),
    ('6', &[1, 0, 0, 1, 1, 0, 1]),
    ('7', &[1, 0, 1, 0, 0, 1, 1]),
    ('8', &[1, 1, 0, 1, 0, 0, 1]),
    ('9', &[1, 1, 0, 1, 0, 1]),
    ('-', &[1, 0, 1, 1, 0, 1]),
];

// Code11 barcodes must start and end with a special character.
const GUARD: [u8; 7] = [1, 0, 1, 1, 0, 0, 1];
const SEPARATOR: [u8; 1] = [0];

/// The Code11 barcode type.
///
/// The payload is stored as indices into the `CHARS` table so that encoding and checksum
/// computation are O(1) lookups rather than repeated linear scans.
#[derive(Debug)]
pub struct Code11(Vec<usize>);

/// The USD-8 barcode type.
pub type USD8 = Code11;

impl Code11 {
    /// Creates a new barcode.
    /// Returns Result<Code11, Error> indicating parse success.
    pub fn new<T: AsRef<str>>(data: T) -> Result<Self> {
        let indices = Self::parse(data.as_ref())?
            .chars()
            .map(|c| CHARS.iter().position(|t| t.0 == c).ok_or(Error::Character))
            .collect::<Result<Vec<usize>>>()?;

        Ok(Self(indices))
    }

    /// Calculates a checksum index using a weighted modulo-11 algorithm over `CHARS` indices.
    ///
    /// Some sources suggest that the C checksum should use modulo-11, whilst the K
    /// checksum should use modulo-9. But most generators always use modulo-11.
    /// This algorithm currently just uses 11 for both checksums, but can be easily
    /// changed at a later date.
    fn checksum_index(
        indices: impl DoubleEndedIterator<Item = usize>,
        weight_threshold: usize,
    ) -> usize {
        let sum: usize = indices
            .rev()
            .enumerate()
            .map(|(i, pos)| {
                let weight = match (i + 1) % weight_threshold {
                    0 => weight_threshold,
                    n => n,
                };
                weight * pos
            })
            .sum();

        sum % CHARS.len()
    }

    /// Calculates the C checksum index using a weighted modulo-11 algorithm.
    fn c_checksum_index(&self) -> usize {
        Self::checksum_index(self.0.iter().copied(), 10)
    }

    /// Calculates the K checksum index using a weighted modulo-11 algorithm.
    fn k_checksum_index(&self, c_checksum: usize) -> usize {
        Self::checksum_index(self.0.iter().copied().chain(once(c_checksum)), 9)
    }

    fn push_encoding(into: &mut Vec<u8>, from: &[u8]) {
        into.extend_from_slice(from);
        into.extend_from_slice(&SEPARATOR);
    }

    fn payload(&self) -> Vec<u8> {
        let mut enc = vec![];
        let c_checksum = self.c_checksum_index();

        for &idx in &self.0 {
            Self::push_encoding(&mut enc, CHARS[idx].1);
        }

        Self::push_encoding(&mut enc, CHARS[c_checksum].1);

        // K-checksum is only appended on barcodes greater than 10 characters.
        if self.0.len() > 10 {
            let k_checksum = self.k_checksum_index(c_checksum);

            Self::push_encoding(&mut enc, CHARS[k_checksum].1);
        }

        enc
    }

    /// Encodes the barcode.
    /// Returns a Vec<u8> of encoded binary digits.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let guard = &GUARD[..];

        Ok(helpers::join_slices(
            &[guard, &SEPARATOR, &self.payload()[..], guard][..],
        ))
    }
}

const VALID_CHARS: &[char] = &['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '-'];

impl Parse for Code11 {
    /// Returns the valid length of data acceptable in this type of barcode.
    /// Code11 barcodes are variable-length.
    fn valid_len() -> Range<usize> {
        1..256
    }

    /// Returns the set of valid characters allowed in this type of barcode.
    fn is_valid_char(c: char) -> bool {
        VALID_CHARS.contains(&c)
    }
}

#[cfg(test)]
mod tests {
    use crate::error::Error;
    use crate::sym::code11::*;
    use crate::sym::helpers::collapse_vec;

    #[test]
    fn invalid_length_code11() {
        let code11 = Code11::new("");

        assert_eq!(code11.err().unwrap(), Error::Length);
    }

    #[test]
    fn invalid_data_code11() {
        let code11 = Code11::new("NOTDIGITS");

        assert_eq!(code11.err().unwrap(), Error::Character);
    }

    #[test]
    fn code11_encode_less_than_10_chars() {
        let code111 = Code11::new("123-45").unwrap();
        let code112 = Code11::new("666").unwrap();
        let code113 = Code11::new("12-9").unwrap();

        assert_eq!(
            collapse_vec(&code111.encode().unwrap()),
            "1011001011010110100101101100101010110101011011011011010110110101011001"
        );
        assert_eq!(
            collapse_vec(&code112.encode().unwrap()),
            "10110010100110101001101010011010110010101011001"
        );
        assert_eq!(
            collapse_vec(&code113.encode().unwrap()),
            "10110010110101101001011010110101101010100110101011001"
        );
    }

    #[test]
    fn code11_encode_more_than_10_chars() {
        let code111 = Code11::new("1234-5678-4321").unwrap();

        assert_eq!(collapse_vec(&code111.encode().unwrap()), "101100101101011010010110110010101011011010110101101101010011010101001101101001010110101011011011001010100101101101011011011010100110101011001");
    }
}
