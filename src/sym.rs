//! Supported barcode symbologies.
//!
//! Symbologies are separated into logical modules and thus you must `use` the appropriate one(s).
//!
//! For example:
//!
//! ```rust
//! use barcoders::sym::ean13::*;
//!
//! let barcode = EAN13::new("750103131130").unwrap();
//! let encoded = barcode.encode();
//! ```
//! Each encoder accepts a `String` to be encoded. Valid data is barcode-specific and thus
//! constructors return an Option<T>.

pub mod codabar;
pub mod code11;
pub mod code128;
pub mod code39;
pub mod code93;
pub mod ean13;
pub mod ean8;
pub mod ean_supp;
mod helpers;
pub mod tf;
pub mod upca;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::error::Error;
use core::iter::Iterator;
use core::ops::Range;

trait Parse {
    fn is_valid_char(c: char) -> bool;
    fn valid_len() -> Range<usize>;

    fn parse(data: &str) -> Result<&str, Error> {
        let len = data.chars().count();
        let valid_len = Self::valid_len();

        if len < valid_len.start || len > valid_len.end {
            return Err(Error::Length);
        }

        match data.chars().find(|&c| !Self::is_valid_char(c)) {
            Some(_) => Err(Error::Character),
            None => Ok(data),
        }
    }
}

/// Shared constructor logic for the fixed-length, modulo-10 checksummed EAN/UPC family
/// (EAN-13, EAN-8, UPC-A). These barcodes only differ in their payload length and the
/// weighting order used by the checksum, so the parse/convert/verify flow lives here.
trait FixedLenChecksummed: Parse + Sized {
    /// Number of data digits (excluding the optional trailing checksum digit).
    const PAYLOAD_LEN: usize;
    /// Whether the modulo-10 checksum weights odd-indexed digits first (EAN-13) or
    /// even-indexed digits first (EAN-8, UPC-A).
    const EVEN_START: bool;

    /// Builds the concrete type from exactly `PAYLOAD_LEN` validated digits.
    fn from_digits(digits: Vec<u8>) -> Self;

    /// Parses `data`, converts it to digits, verifies the checksum digit when supplied,
    /// and constructs the barcode from the payload digits.
    fn build(data: &str) -> Result<Self, Error> {
        let mut digits = helpers::to_digits(Self::parse(data)?)?;

        // If the checksum digit is provided, verify it before dropping it.
        if digits.len() == Self::PAYLOAD_LEN + 1 {
            let expected =
                helpers::modulo_10_checksum(&digits[..Self::PAYLOAD_LEN], Self::EVEN_START);

            if expected != digits[Self::PAYLOAD_LEN] {
                return Err(Error::Checksum);
            }
        }

        digits.truncate(Self::PAYLOAD_LEN);
        Ok(Self::from_digits(digits))
    }
}

/// A common interface over all barcode symbologies.
///
/// Every symbology exposes an inherent `encode` method, but some are infallible
/// (`-> Vec<u8>`) while others can fail (`-> Result<Vec<u8>>`). This trait unifies them
/// behind a single fallible signature so callers can be generic over the barcode type — for
/// example, to feed any barcode into any [`generators::Generator`](crate::generators::Generator).
///
/// The inherent `encode` methods are unchanged; importing this trait simply makes the uniform
/// `Encode::encode` available alongside them.
pub trait Encode {
    /// Encodes the barcode into its binary (`0`/`1`) representation.
    fn encode(&self) -> Result<Vec<u8>, Error>;
}

/// Implements [`Encode`] for symbologies whose inherent `encode` is infallible.
macro_rules! impl_infallible_encode {
    ($($t:ty),+ $(,)?) => {
        $(
            impl Encode for $t {
                fn encode(&self) -> Result<Vec<u8>, Error> {
                    Ok(<$t>::encode(self))
                }
            }
        )+
    };
}

/// Implements [`Encode`] for symbologies whose inherent `encode` already returns a `Result`.
macro_rules! impl_fallible_encode {
    ($($t:ty),+ $(,)?) => {
        $(
            impl Encode for $t {
                fn encode(&self) -> Result<Vec<u8>, Error> {
                    <$t>::encode(self)
                }
            }
        )+
    };
}

impl_infallible_encode![
    ean13::EAN13,
    ean8::EAN8,
    upca::UPCA,
    ean_supp::EANSUPP,
    code128::Code128,
    codabar::Codabar,
    tf::TF,
];

impl_fallible_encode![code39::Code39, code93::Code93, code11::Code11];

#[cfg(test)]
mod tests {
    use super::Encode;
    use crate::sym::code39::Code39;
    use crate::sym::ean13::EAN13;

    #[test]
    fn encode_trait_matches_inherent_infallible() {
        let bc = EAN13::new("750103131130").unwrap();

        assert_eq!(Encode::encode(&bc).unwrap(), bc.encode());
    }

    #[test]
    fn encode_trait_matches_inherent_fallible() {
        let bc = Code39::new("1234").unwrap();

        assert_eq!(Encode::encode(&bc).unwrap(), bc.encode().unwrap());
    }
}
