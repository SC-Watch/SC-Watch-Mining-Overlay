//! The mining overlay's image work - a trimmed copy of sc-watch-tool's
//! scw-vision crate (SC-Watch/sc-watch-tool, branch rust-port): the image
//! type, the OpenCV functions IRIS's mining reader calls ([`cv`], checked
//! byte for byte against OpenCV there), IRIS's 8-bit networks ([`pixel`])
//! and IRIS 2.3's mining signal reader ([`signal`]) with its table
//! ([`mining`]) - all ported from IRIS's own C# (github.com/Niteb1rd/IRIS,
//! GPL-3.0) and held to it there. The name readers are left out.

pub mod cv;
pub mod image;
pub mod mining;
pub mod pixel;
pub mod signal;

pub use image::{Image, Rect};
