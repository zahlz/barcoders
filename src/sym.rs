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
