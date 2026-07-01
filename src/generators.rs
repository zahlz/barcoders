//! Supported methods of barcode generation.
//!
//! Each generation option is an optionally-compiled feature, which you must opt-into when
//! compiling.
//!
//! For example:
//!
//! ```toml
//! [dependencies]
//! barcoders = {version = "*", features = ["image"]}
//! ```
//!
//! Features:
//! - `ascii`: Generate ASCII-art barcodes.
//! - `json`: Generate JSON barcodes.
//! - `image`: Generate image-based barcodes in every supported format.
//! - `gif` / `png` / `webp`: Enable a single image format (subset of `image`).
//! - `svg`: Generate SVG barcodes.

#[cfg(feature = "ascii")]
pub mod ascii;

#[cfg(feature = "json")]
pub mod json;

#[cfg(all(
    any(feature = "gif", feature = "png", feature = "webp"),
    feature = "std"
))]
pub mod image;

#[cfg(feature = "svg")]
pub mod svg;

// The `Color` type is shared by the drawing-based generators (SVG and image).
#[cfg(any(
    feature = "svg",
    all(
        any(feature = "gif", feature = "png", feature = "webp"),
        feature = "std"
    )
))]
pub mod color;

#[cfg(any(
    feature = "ascii",
    feature = "json",
    feature = "svg",
    all(
        any(feature = "gif", feature = "png", feature = "webp"),
        feature = "std"
    )
))]
use crate::error::Result;

/// A common interface over the barcode generators.
///
/// Each generator turns an encoded barcode (a slice of `0`/`1` bytes) into some concrete
/// output — a `String` for the ASCII, JSON and SVG generators, or a `Vec<u8>` of encoded
/// image bytes for the image generator. Implementing this trait lets callers write code
/// that is generic over the chosen output format.
#[cfg(any(
    feature = "ascii",
    feature = "json",
    feature = "svg",
    all(
        any(feature = "gif", feature = "png", feature = "webp"),
        feature = "std"
    )
))]
pub trait Generator {
    /// The concrete output produced by this generator.
    type Output;

    /// Generates the given barcode, returning the rendered output or an error.
    fn generate<T: AsRef<[u8]>>(&self, barcode: T) -> Result<Self::Output>;
}
