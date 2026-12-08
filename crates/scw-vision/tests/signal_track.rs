//! IRIS 2.3's mining tracker against IRIS's own C#, end to end: a clip of
//! the scanner's signal box (found, followed at 60 frames a second, its
//! value changed, gone past the label's hold, found again) run through
//! IRIS's ScanWorker search and MiningWorker by sc-watch-tool's reference
//! bench (tests/fixtures/iris23_bench there), and through MiningTracker
//! here. Each frame's crop is the area IRIS asked for; the area, the
//! search's look and the lock must agree to the bit.
//!
//! The finder's tau is lowered to 0.1 for the clip, whose boxes are drawn,
//! not the game's: IRIS's 0.5 takes few of them. sc-watch-tool holds each
//! part of the reader to IRIS on many more pictures (tests/signal_golden.rs);
//! this copy checks the whole of it here.

use std::path::{Path, PathBuf};

use scw_vision::Image;
use scw_vision::signal::tracker::MiningEvent;
use scw_vision::signal::{
    Bgr, BoxCorners, MiningModels, MiningSettings, MiningState, MiningTable, MiningTracker,
    PixelRect, Point2d, SignalRead,
};
use serde_json::{Value, json};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn models() -> MiningModels {
    let dir = root().join("../../models/iris-2.3");
    let file = |n: &str| std::fs::read(dir.join(n)).unwrap();
    let text = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
    MiningModels::load(
        &file("finder-MF1.bin"),
        &text("finder-MF1-calib.json"),
        &file("reader-MB3-mining.bin"),
        &text("reader-MB3-mining-calib.json"),
    )
    .expect("models/iris-2.3")
}

fn read_bgr(path: &Path) -> Image<u8> {
    let mut dec = png::Decoder::new(std::fs::File::open(path).unwrap());
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).unwrap();
    let n = info.color_type.samples();
    let mut data = Vec::with_capacity(info.width as usize * info.height as usize * 3);
    for px in buf[..info.buffer_size()].chunks_exact(n) {
        data.extend([px[2], px[1], px[0]]);
    }
    Image::from_vec(info.width as usize, info.height as usize, 3, data)
}

/// A double as the bench writes it: NaN as null.
fn d(v: f64) -> Value {
    if v.is_nan() { Value::Null } else { json!(v) }
}

fn pt(p: Point2d) -> Value {
    json!([d(p.x), d(p.y)])
}

fn quad(c: &BoxCorners) -> Value {
    json!([
        pt(c.top_left),
        pt(c.top_right),
        pt(c.bottom_right),
        pt(c.bottom_left)
    ])
}

fn rect(r: PixelRect) -> Value {
    json!([d(r.x), d(r.y), d(r.w), d(r.h)])
}

fn colour(c: Bgr) -> Value {
    json!([c.b, c.g, c.r])
}

fn read(r: &SignalRead) -> Value {
    json!({
        "state": r.state.as_str(),
        "text": r.text,
        "value": r.value,
        "corners": quad(&r.corners),
        "box": rect(r.signal_box),
        "digit": d(r.digit_height),
        "textColour": colour(r.text_colour),
        "backColour": colour(r.back_colour),
        "score": d(r.score),
        "margin": d(r.min_margin),
        "read": r.read,
    })
}

fn lock(m: Option<&MiningState>) -> Value {
    let Some(m) = m else { return Value::Null };
    json!({
        "lockedMs": d(m.locked_ms),
        "corners": quad(&m.corners),
        "box": rect(m.signal_box),
        "digit": d(m.digit_height),
        "textColour": colour(m.text_colour),
        "backColour": colour(m.back_colour),
        "value": m.value,
        "label": m.label,
        "cornersMs": d(m.corners_ms),
        "velocity": [d(m.velocity_x), d(m.velocity_y)],
        "place": [d(m.place_x), d(m.place_y)],
    })
}

/// Every difference between two documents. The fixtures are IRIS's C# on
/// Linux; elsewhere the C runtime's exp may round a last bit differently,
/// so there numbers may differ by a few parts in 10^7 (every decision must
/// still be the same).
fn differences(a: &Value, b: &Value, path: String, out: &mut Vec<String>) {
    let rel = if cfg!(target_os = "linux") { 0.0 } else { 1e-6 };
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                match (x.get(k), y.get(k)) {
                    (Some(p), Some(q)) => differences(p, q, format!("{path}.{k}"), out),
                    _ => out.push(format!("{path}.{k}: only in one")),
                }
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                out.push(format!("{path}: length {} vs {}", x.len(), y.len()));
            }
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                differences(p, q, format!("{path}[{i}]"), out);
            }
        }
        (Value::Number(x), Value::Number(y)) => {
            let (p, q) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            if p != q && (p - q).abs() > rel * p.abs().max(q.abs()) {
                out.push(format!("{path}: {x} vs {y}"));
            }
        }
        _ => {
            if a != b {
                out.push(format!("{path}: {a} vs {b}"));
            }
        }
    }
}

#[test]
fn the_models_load() {
    let m = models();
    let finder = scw_vision::signal::MiningFinder::new(m.finder.clone(), 640, 320, 1440);
    assert!(
        finder.is_some(),
        "the finder takes a 1440-line track window"
    );
}

#[test]
fn tracker_follows_as_iris_does() {
    let m = models();
    let dir = root().join("tests/fixtures/signal/track");
    let seq = std::fs::read_to_string(dir.join("sequence.txt")).unwrap();
    let h: Vec<f64> = seq
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    let (ww, wh, interval, fov) = (h[0] as i32, h[1] as i32, h[2], h[3]);
    let want: Vec<Value> =
        std::fs::read_to_string(root().join("tests/fixtures/signal/out/track.jsonl"))
            .unwrap()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
    let settings = MiningSettings {
        finder_tau: 0.1,
        ..MiningSettings::default()
    };
    let mut tracker = MiningTracker::new(settings, &m, MiningTable::embedded());
    tracker.game_fov_degrees = fov;
    let mut latest = f64::NEG_INFINITY;
    let (mut labels, mut ended, mut locks) = (Vec::new(), 0, 0);
    for (n, w) in want.iter().enumerate() {
        let ms = w["ms"].as_f64().unwrap();
        let searching = tracker.locked().is_none();
        let area = tracker.wanted(ww, wh, latest, interval);
        let crop = w["crop"].as_str().unwrap();
        let image = read_bgr(&dir.join(crop));
        assert_eq!(
            (image.width, image.height),
            (area.w as usize, area.h as usize),
            "frame {n}: the area asked for"
        );
        let event = tracker.feed(&image, area, ww, wh, ms, ms + 5.0);
        let look = match &event {
            MiningEvent::Searching(r) | MiningEvent::Locked(r, _) => read(r),
            _ => Value::Null,
        };
        locks += usize::from(matches!(event, MiningEvent::Locked(..)));
        ended += usize::from(matches!(event, MiningEvent::Ended(_)));
        if let Some(l) = tracker.label().map(|l| l.text)
            && labels.last() != Some(&l)
        {
            labels.push(l);
        }
        latest = ms;
        let got = json!({
            "frame": w["frame"],
            "ms": d(ms),
            "mode": if searching { "search" } else { "track" },
            "rect": [area.x, area.y, area.w, area.h],
            "crop": crop,
            "look": look,
            "mining": lock(tracker.locked()),
            "boxAt": tracker.box_at(ms + 8.0).map(|b| quad(&b)),
        });
        let mut diffs = Vec::new();
        differences(w, &got, String::new(), &mut diffs);
        for x in diffs.iter().take(8) {
            eprintln!("  frame {n}{x}");
        }
        assert!(diffs.is_empty(), "frame {n} differs from IRIS's");
    }
    eprintln!(
        "{} frames: {locks} locks, labels {labels:?}, {ended} ended",
        want.len()
    );
    assert!(locks >= 2 && ended >= 1 && labels.len() >= 2);
}
