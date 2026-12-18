//! A trimmed copy of sc-watch-tool's pixel/path.rs (IRIS's PixelReadPath,
//! a plate's name read): only what the reader's model checks use. The
//! mining overlay reads no names.

/// Every letter a distance line uses (DistanceFormat.Alphabet).
pub const DISTANCE_ALPHABET: &str = "0123456789.kms[]/- ";
