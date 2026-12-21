//! A trimmed copy of sc-watch-tool's scw-vision pixel module: IRIS's 8-bit
//! networks (github.com/Niteb1rd/IRIS, GPL-3.0) - the model files and
//! their calibrations ([`files`]), the 8-bit convolutions with IRIS's
//! integer sums ([`quant`]), and the finder's and reader's networks
//! ([`finder`], [`reader`]) - which IRIS 2.4's mining reader
//! ([`crate::signal`]) runs on its own models. The name reading built on
//! them there (plates, rows, colours, frames) is left out.

// IRIS checks values as `!(x > 0)`, so that NaN fails a check; the port
// keeps each check exactly so.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod files;
pub mod finder;
mod path;
pub(crate) mod quant;
pub mod reader;

pub use files::{Calibration, FinderFile, ModelError, ReaderFile};
pub use finder::{FinderCandidate, FinderModel, FinderPass, FinderRow, PlateFinder};
pub use reader::{PixelLetters, PixelReader, ReaderModel};

/// "8-bit" with the AVX2 kernels (as IRIS always runs), or the plain
/// kernels' "8-bit (no AVX2)" - the same results, slower.
pub fn arithmetic() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if std::env::var_os("SCW_NO_AVX2").is_none() && std::arch::is_x86_feature_detected!("avx2") {
        return "8-bit";
    }
    "8-bit (no AVX2)"
}
