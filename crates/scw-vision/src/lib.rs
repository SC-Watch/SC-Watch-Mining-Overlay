//! The mining overlay's image work - a trimmed copy of sc-watch-tool's
//! scw-vision crate (SC-Watch/sc-watch-tool, branch rust-port): the image
//! type, the OpenCV functions the mining reader calls ([`cv`], checked byte
//! for byte against OpenCV 5.0.0 there), and IRIS's mining signal reader
//! ([`mining`], ported from IRIS's own C#, github.com/Niteb1rd/IRIS,
//! GPL-3.0 - unchanged from IRIS 2.1 to 2.2). The name readers are left out.

pub mod cv;
pub mod image;
pub mod mining;

pub use image::{Image, Rect};
