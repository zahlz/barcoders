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
use core::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Dash,
    Dollar,
    Colon,
    Slash,
    Point,
    Plus,
    A,
    B,
    C,
    D,
}

impl Unit {
    const fn pattern(self) -> &'static [u8] {
        match self {
            Self::Zero => &[1, 0, 1, 0, 1, 0, 0, 1, 1],
            Self::One => &[1, 0, 1, 0, 1, 1, 0, 0, 1],
            Self::Two => &[1, 0, 1, 0, 0, 1, 0, 1, 1],
            Self::Three => &[1, 1, 0, 0, 1, 0, 1, 0, 1],
            Self::Four => &[1, 0, 1, 1, 0, 1, 0, 0, 1],
            Self::Five => &[1, 1, 0, 1, 0, 1, 0, 0, 1],
            Self::Six => &[1, 0, 0, 1, 0, 1, 0, 1, 1],
            Self::Seven => &[1, 0, 0, 1, 0, 1, 1, 0, 1],
            Self::Eight => &[1, 0, 0, 1, 1, 0, 1, 0, 1],
            Self::Nine => &[1, 1, 0, 1, 0, 0, 1, 0, 1],
            Self::Dash => &[1, 0, 1, 0, 0, 1, 1, 0, 1],
            Self::Dollar => &[1, 0, 1, 1, 0, 0, 1, 0, 1],
            Self::Colon => &[1, 1, 0, 1, 0, 1, 1, 0, 1, 1],
            Self::Slash => &[1, 1, 0, 1, 1, 0, 1, 0, 1, 1],
            Self::Point => &[1, 1, 0, 1, 1, 0, 1, 1, 0, 1],
            Self::Plus => &[1, 0, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1],
            Self::A => &[1, 0, 1, 1, 0, 0, 1, 0, 0, 1],
            Self::B => &[1, 0, 1, 0, 0, 1, 0, 0, 1, 1],
            Self::C => &[1, 0, 0, 1, 0, 0, 1, 0, 1, 1],
            Self::D => &[1, 0, 1, 0, 0, 1, 1, 0, 0, 1],
        }
    }

    const fn from_char(c: char) -> Option<Self> {
        match c {
            '0' => Some(Self::Zero),
            '1' => Some(Self::One),
            '2' => Some(Self::Two),
            '3' => Some(Self::Three),
            '4' => Some(Self::Four),
            '5' => Some(Self::Five),
            '6' => Some(Self::Six),
            '7' => Some(Self::Seven),
            '8' => Some(Self::Eight),
            '9' => Some(Self::Nine),
            '-' => Some(Self::Dash),
            '$' => Some(Self::Dollar),
            '/' => Some(Self::Slash),
            ':' => Some(Self::Colon),
            '.' => Some(Self::Point),
            '+' => Some(Self::Plus),
            'A' => Some(Self::A),
            'B' => Some(Self::B),
            'C' => Some(Self::C),
            'D' => Some(Self::D),
            _ => None,
        }
    }
}

/// The Codabar barcode type.
#[derive(Debug)]
pub struct Codabar(Vec<Unit>);

impl Codabar {
    /// Creates a new barcode.
    /// Returns Result<Codabar, Error> indicating parse success.
    pub fn new<T: AsRef<str>>(data: T) -> Result<Self> {
        let d = Self::parse(data.as_ref())?;
        let units = d
            .chars()
            .map(|c| Unit::from_char(c).ok_or(Error::Character))
            .collect::<Result<Vec<Unit>>>()?;

        Ok(Self(units))
    }

    /// Encodes the barcode.
    /// Returns a Vec<u8> of binary digits.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let last = self.0.len() - 1;
        let total = self.0.iter().map(|u| u.pattern().len()).sum::<usize>() + last;
        let mut enc: Vec<u8> = Vec::with_capacity(total);

        for (i, u) in self.0.iter().enumerate() {
            enc.extend_from_slice(u.pattern());

            if i < last {
                enc.push(0);
            }
        }

        enc
    }
}

const VALID_CHARS: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '-', '/', '.', ':', '+', '$', 'A', 'B', 'C',
    'D',
];

impl Parse for Codabar {
    /// Returns the valid length of data acceptable in this type of barcode.
    /// Codabar barcodes are variable-length.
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
