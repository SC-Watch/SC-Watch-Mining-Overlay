//! Where a mining read's time goes: the search band's size and one read of
//! it, on a dark band with noise (nothing to find - the common case).
//!
//!   cargo run --release -p scw-vision --example profile_mining -- 2560 1440
use scw_vision::Image;
use scw_vision::mining::MiningSettings;
use scw_vision::mining::table::MiningTable;
use scw_vision::mining::tracker::MiningTracker;
use std::time::Instant;

fn main() {
    let a: Vec<usize> = std::env::args()
        .skip(1)
        .map(|v| v.parse().unwrap())
        .collect();
    let (w, h) = (a[0] as i32, a[1] as i32);
    let mut t = MiningTracker::new(MiningSettings::default(), MiningTable::embedded());
    let r = t.wanted(w, h);
    let (bw, bh) = (r.w as usize, r.h as usize);
    let mut noise = Image::new(bw, bh, 3);
    let mut s = 7u32;
    for v in noise.data.iter_mut() {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        *v = (s >> 28) as u8 * 4;
    }
    let mut ground = Image::new(bw, bh, 3);
    for y in 0..bh {
        for x in 0..bw {
            for c in 0..3 {
                ground.set(x, y, c, (40 + (x * 60 / bw) + (y * 40 / bh) + c * 10) as u8);
            }
        }
    }
    for (what, band) in [
        ("dark", Image::new(bw, bh, 3)),
        ("smooth ground", ground),
        ("noise", noise),
    ] {
        let n = 40;
        let started = Instant::now();
        for k in 0..n {
            std::hint::black_box(t.feed(&band, r, w, h, k as f64 * 250.0, k as f64 * 250.0));
        }
        println!(
            "{w}x{h}, band {}x{} at ({}, {}), {what}: {:.2} ms a read",
            r.w,
            r.h,
            r.x,
            r.y,
            started.elapsed().as_secs_f64() * 1e3 / n as f64
        );
    }
}
