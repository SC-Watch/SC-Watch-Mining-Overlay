//! IRIS 2.4's mining tracker against IRIS's own C#, end to end: a clip of
//! the scanner's signal (found, followed at 60 frames a second, its value
//! changed, gone past the label's hold, found again) run through IRIS's
//! ScanWorker search and MiningWorker by sc-watch-tool's reference bench
//! (iris24_bench there), and through MiningTracker here. Each frame's crop
//! is the area IRIS asked for; the area, the search's look, the worker's
//! trace line for each tracked look and the lock must agree to the bit.
//!
//! sc-watch-tool holds each part of the reader to IRIS on many more
//! pictures (its tests/signal_golden.rs); this copy checks the whole of it
//! here. With SCW_PARITY_DATA set (the private test data), real clips of
//! game frames are checked the same way.

use std::path::{Path, PathBuf};

use scw_vision::Image;
use scw_vision::signal::tracker::{MiningEvent, TrackLook};
use scw_vision::signal::{
    Bgr, BoxCorners, MiningFinder, MiningModels, MiningPin, MiningSearch, MiningSettings,
    MiningState, MiningTable, MiningTracker, PixelRect, Point2d, SignalRead,
};
use serde_json::{Value, json};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn models() -> MiningModels {
    let dir = root().join("../../models/iris-2.4");
    let file = |n: &str| std::fs::read(dir.join(n)).unwrap();
    let text = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
    MiningModels::load(
        &file("finder-MS1.bin"),
        &text("finder-MS1-calib.json"),
        &file("reader-MN1.bin"),
        &text("reader-MN1-calib.json"),
    )
    .expect("models/iris-2.4")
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
        if n < 3 {
            data.extend([px[0]; 3]);
        } else {
            data.extend([px[2], px[1], px[0]]);
        }
    }
    Image::from_vec(info.width as usize, info.height as usize, 3, data)
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

fn jsonl(path: &Path) -> Vec<Value> {
    lines(path)
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// A double as the bench writes it: NaN as null, infinities as strings.
fn d(v: f64) -> Value {
    if v.is_nan() {
        Value::Null
    } else if v.is_infinite() {
        json!(if v > 0.0 { "inf" } else { "-inf" })
    } else {
        json!(v)
    }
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

fn pin(p: &MiningPin) -> Value {
    json!([d(p.centre.x), d(p.centre.y), d(p.width), d(p.height)])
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
        "pin": pin(&r.pin),
        "hasNumber": d(r.has_number),
        "end": r.end,
        "readArea": rect(r.read_area),
    })
}

fn search(s: &MiningSearch) -> Value {
    json!({
        "read": read(&s.read),
        "locked": s.locked,
        "rank": s.rank,
        "candidates": s.candidates,
        "others": s.others.iter().map(|(rank, r)| json!({"rank": rank, "read": read(r)})).collect::<Vec<_>>(),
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

/// .NET's Math.Round(v, decimals) as IRIS's trace writes it (NaN and
/// infinities as null).
fn rounded(v: f64, decimals: i32) -> Value {
    if !v.is_finite() {
        return Value::Null;
    }
    let p = 10f64.powi(decimals);
    json!((v * p).round_ties_even() / p)
}

/// MiningWorker's trace line for a look (without its timings), the frame
/// taken at `ms` and looked at 5 ms later.
fn trace(ms: f64, r: &SignalRead, look: &TrackLook) -> Value {
    let found = r.found();
    let at = |v: f64, decimals: i32| {
        if found {
            rounded(v, decimals)
        } else {
            Value::Null
        }
    };
    let centre = r.corners.centre();
    let mut t = json!({
        "t": rounded(ms + 5.0, 2),
        "thr": "mng",
        "ev": "read",
        "seq": 0,
        "fms": rounded(ms, 2),
        "state": r.state.as_str(),
        "text": r.text,
        "score": rounded(r.score, 3),
        "margin": rounded(r.min_margin, 2),
        "x": at(centre.x, 1),
        "y": at(centre.y, 1),
        "dh": rounded(r.digit_height, 1),
        "pw": at(r.pin.width, 1),
        "ph": at(r.pin.height, 1),
        "hn": rounded(r.has_number, 2),
        "end": r.end,
        "rx": look.ink_centre.map_or(Value::Null, |p| rounded(p.x, 1)),
        "ry": look.ink_centre.map_or(Value::Null, |p| rounded(p.y, 1)),
        "fov": rounded(look.fov, 2),
        "read": r.read,
        "moved": look.moved,
        "label": look.label,
        "ended": look.ended,
        "stage": look.stage.as_str(),
        "frozen": look.frozen,
        "stopped": look.stopped,
    });
    if found {
        t["corners"] = r
            .corners
            .coordinates()
            .iter()
            .map(|&v| rounded(v, 1))
            .collect();
    }
    t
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

/// What a clip did, beside agreeing with IRIS.
struct Clip {
    locks: usize,
    ended: usize,
    labels: Vec<String>,
}

/// The clip `sequence` (its first line "windowWidth windowHeight interval
/// fov", then "png ms" a frame, "-" for an empty one) as IRIS's pipeline
/// runs it, against the bench's track mode in `want`: searched while
/// nothing is locked, then followed in a track window round where the box
/// should be. The captures are read from `crops` when given (the bench
/// saved them), else cut from the frames.
fn check_track(name: &str, sequence: &Path, want: &Path, crops: Option<&Path>) -> Clip {
    let m = models();
    let dir = sequence.parent().unwrap();
    let head = lines(sequence)[0].clone();
    let h: Vec<f64> = head
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    assert_eq!(h.len(), 4, "a clip with its own tracking boundary");
    let (ww, wh, interval, fov) = (h[0] as i32, h[1] as i32, h[2], h[3]);
    let want = jsonl(want);
    let mut tracker = MiningTracker::new(MiningSettings::default(), &m, MiningTable::embedded());
    tracker.game_fov_degrees = fov;
    let empty = || {
        let p = dir.join("seq_empty.png");
        if p.is_file() {
            read_bgr(&p)
        } else {
            Image::new(ww as usize, wh as usize, 3)
        }
    };
    let mut latest = f64::NEG_INFINITY;
    let mut clip = Clip {
        locks: 0,
        ended: 0,
        labels: Vec::new(),
    };
    let mut traced = 0;
    for (n, w) in want.iter().enumerate() {
        let ms = w["ms"].as_f64().unwrap_or(f64::NAN);
        let searching = tracker.locked().is_none();
        let area = tracker.wanted(ww, wh, latest, interval);
        let image = match crops {
            Some(c) => read_bgr(&c.join(w["crop"].as_str().unwrap())),
            None => {
                let frame = w["frame"].as_str().unwrap();
                let full = if frame == "-" {
                    empty()
                } else {
                    read_bgr(&dir.join(frame))
                };
                full.crop(
                    area.x as usize,
                    area.y as usize,
                    area.w as usize,
                    area.h as usize,
                )
            }
        };
        assert_eq!(
            (image.width, image.height),
            (area.w as usize, area.h as usize),
            "{name} frame {n}: the area asked for"
        );
        let event = tracker.feed(&image, area, ww, wh, ms, ms + 5.0);
        let look = match &event {
            MiningEvent::Searching(s) | MiningEvent::Locked(s, _) => search(s),
            _ => Value::Null,
        };
        let line = match (&event, &tracker.look) {
            (MiningEvent::Tracked { read, .. } | MiningEvent::Ended(read), Some(l)) => {
                traced += 1;
                trace(ms, read, l)
            }
            _ => Value::Null,
        };
        clip.locks += usize::from(matches!(event, MiningEvent::Locked(..)));
        clip.ended += usize::from(matches!(event, MiningEvent::Ended(_)));
        if let Some(l) = tracker.label().map(|l| l.text)
            && clip.labels.last() != Some(&l)
        {
            clip.labels.push(l);
        }
        latest = ms;
        let got = json!({
            "frame": w["frame"],
            "ms": d(ms),
            "mode": if searching { "search" } else { "track" },
            "rect": [area.x, area.y, area.w, area.h],
            "crop": w["crop"],
            "look": look,
            "trace": line,
            "mining": lock(tracker.locked()),
            "boxAt": tracker.box_at(ms + 8.0).map(|b| quad(&b)),
        });
        let mut diffs = Vec::new();
        differences(w, &got, String::new(), &mut diffs);
        for x in diffs.iter().take(8) {
            eprintln!("  {name} frame {n} {x}");
        }
        assert!(diffs.is_empty(), "{name} frame {n} differs from IRIS's");
    }
    eprintln!(
        "{name}: {} frames, {traced} tracked looks, {} locks, labels {:?}, {} ended",
        want.len(),
        clip.locks,
        clip.labels,
        clip.ended
    );
    clip
}

#[test]
fn the_models_load() {
    let m = models();
    assert!(
        MiningFinder::new(m.finder.clone(), 640, 320, 0, 0).is_some(),
        "the finder takes a 640x320 track window"
    );
}

#[test]
fn tracker_follows_as_iris_does() {
    let fixtures = root().join("tests/fixtures/signal");
    let dir = fixtures.join("track");
    let clip = check_track(
        "clip",
        &dir.join("sequence.txt"),
        &fixtures.join("out/track.jsonl"),
        Some(&dir),
    );
    assert!(
        clip.locks >= 2 && clip.ended >= 1 && clip.labels.len() >= 2,
        "the clip no longer locks, reads, changes and ends"
    );
}

/// The tracker on real clips of game frames (iris24/track/*.txt and the
/// bench's answers in iris24/track/out, when SCW_PARITY_DATA has them).
#[test]
fn tracker_follows_real_clips_as_iris_does() {
    let Some(data) = std::env::var_os("SCW_PARITY_DATA").map(PathBuf::from) else {
        eprintln!("SCW_PARITY_DATA not set: the real clips are not checked");
        return;
    };
    let dir = data.join("iris24");
    if !dir.join("track/out/steady.jsonl").is_file() {
        eprintln!("no iris24/track/out in SCW_PARITY_DATA: skipped");
        return;
    }
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir.join("track"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    names.sort();
    for sequence in names {
        let stem = sequence.file_stem().unwrap().to_string_lossy().into_owned();
        let want = dir.join("track/out").join(format!("{stem}.jsonl"));
        if want.is_file() {
            check_track(&format!("real {stem}"), &sequence, &want, None);
        }
    }
}
