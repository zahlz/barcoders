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
