//! A trimmed copy of sc-watch-tool's scw-vision mining module: the mining
//! table (IRIS's mining.txt, [`table`]) and the types IRIS 2.3's signal
//! reader ([`crate::signal`]) shares with it. IRIS 2.1 and 2.2's digit
//! reader, which this module also holds there, is left out: IRIS 2.3
//! replaced it.

pub mod table;

/// A colour as the frame stores it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bgr {
    pub b: u8,
    pub g: u8,
    pub r: u8,
}

impl Bgr {
    pub const fn new(b: u8, g: u8, r: u8) -> Self {
        Self { b, g, r }
    }
}

/// A rectangle in window pixels, fractional (IRIS's `PixelRect`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl PixelRect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
}

/// `int.TryParse(s, NumberStyles.None, InvariantCulture)`: ASCII digits
/// only, at least one, within an i32.
pub fn parse_digits(s: &str) -> Option<i32> {
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.bytes().try_fold(0i32, |v, c| {
        v.checked_mul(10)?.checked_add(i32::from(c - b'0'))
    })
}
