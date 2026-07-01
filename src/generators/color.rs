//! A shared RGBA color type used by the drawing-based barcode generators (SVG and image).

/// Represents a RGBA color for the barcode foreground and background.
#[derive(Copy, Clone, Debug)]
pub struct Color {
    /// Red, Green, Blue, Alpha value.
    pub rgba: [u8; 4],
}

impl Color {
    /// Constructor.
    #[must_use]
    pub const fn new(rgba: [u8; 4]) -> Self {
        Self { rgba }
    }

    /// Constructor for black (#000000).
    #[must_use]
    pub const fn black() -> Self {
        Self::new([0, 0, 0, 255])
    }

    /// Constructor for white (#FFFFFF).
    #[must_use]
    pub const fn white() -> Self {
        Self::new([255, 255, 255, 255])
    }
}
