//! What the mining HUD's RESULTS panel says of the rock ([`scw_ocr::panel`]),
//! read for another program: SC Watch MFD works out from it whether the
//! player's lasers break the rock. It is read only while that program asks,
//! with a small file beside the one this program writes ([`crate::share`]):
//!
//!   {"format":1,"program":"SC Watch MFD","wants":["rock"],"at":1798400000000}
//!
//! written again every few seconds, `at` in Unix milliseconds. Without it,
//! or once it is old, nothing here runs, and the reader is not even loaded.
//!
//! The reader has a thread of its own, so the label over the rock does not
//! wait for it. What it reads counts once it has read the same twice.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::time::{SystemTime, UNIX_EPOCH};

use scw_ocr::Ocr;
use scw_ocr::panel::{Found, Look, PanelReader, Rock};
use scw_vision::{Image, Rect};

/// How old the other program's file may be.
const LATE_MS: i64 = 12_000;
/// Far more than such a file has.
const MOST_BYTES: u64 = 4096;

/// Seconds between looks at that file.
const ASK_S: f64 = 1.0;
/// Between two searches for the panel, one after the other of [`SEARCHES`].
const SEARCH_S: f64 = 2.0;
/// Between two reads until they say the same, and after that.
const READ_S: f64 = 0.4;
const AGAIN_S: f64 = 1.5;
/// And once it has said the same this many times.
const STEADY: u32 = 5;
const STEADY_S: f64 = 3.0;
/// Reads without the panel before it is searched for again, and before the
/// rock is gone.
const MISSES: u32 = 3;

/// Whether a search is left of the screen's middle, and how it looks. Most
/// panels are on the right.
const SEARCHES: [(bool, Look); 4] = [
    (false, Look::Quick),
    (false, Look::Thorough),
    (true, Look::Quick),
    (true, Look::Thorough),
];

/// A picture to read, from `region` of a screen that is `lines` tall.
struct Job {
    img: Image<u8>,
    region: Rect,
    lines: usize,
    look: Look,
}

/// What was found, in the screen's pixels.
type Answer = Result<Option<Found>, String>;

struct Reader {
    jobs: SyncSender<Job>,
    answers: Receiver<Answer>,
}

impl Reader {
    fn start() -> std::io::Result<Self> {
        let (jobs, to_do) = sync_channel::<Job>(1);
        let (done, answers) = sync_channel::<Answer>(1);
        std::thread::Builder::new()
            .name("rock".into())
            .spawn(move || {
                let reader = Ocr::embedded().map(|ocr| PanelReader::new(ocr.with_threads(1)));
                while let Ok(job) = to_do.recv() {
                    let answer = match &reader {
                        Ok(r) => r.read(&job.img, job.lines, job.look),
                        Err(e) => Err(e.clone()),
                    };
                    let answer = answer.map(|found| {
                        found.map(|mut f| {
                            f.at.x += job.region.x;
                            f.at.y += job.region.y;
                            f
                        })
                    });
                    if done.send(answer).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self { jobs, answers })
    }
}

/// The panel's reader while the program runs.
pub struct RockWatch {
    ask: Option<PathBuf>,
    asked: bool,
    ask_at: f64,
    reader: Option<Reader>,
    /// A picture is being read.
    busy: bool,
    next_at: f64,
    /// Where the panel is.
    at: Option<Rect>,
    /// Where it was last: with the next rock it is mostly there again.
    last: Option<Rect>,
    /// Searches since it was there.
    searches: usize,
    misses: u32,
    /// Reads in a row that said the same as the one before.
    steady: u32,
    /// The last read, until the next one says the same.
    before: Option<Rock>,
    rock: Option<Rock>,
    /// Said once.
    problem: Option<String>,
}

impl RockWatch {
    /// Watching for `ask`; never asked without a file.
    pub fn new(ask: Option<PathBuf>) -> Self {
        Self {
            ask,
            asked: false,
            ask_at: f64::NEG_INFINITY,
            reader: None,
            busy: false,
            next_at: f64::NEG_INFINITY,
            at: None,
            last: None,
            searches: 0,
            misses: 0,
            steady: 0,
            before: None,
            rock: None,
            problem: None,
        }
    }

    /// Whether another program wants the rock.
    pub fn asked(&self) -> bool {
        self.asked
    }

    /// The rock on the panel, once it was read twice.
    pub fn rock(&self) -> Option<&Rock> {
        self.rock.as_ref()
    }

    /// Looks whether it is asked, and takes what was read. Called at every
    /// turn; a line to say when there is one.
    pub fn poll(&mut self, now: f64) -> Option<String> {
        let mut say = None;
        if now - self.ask_at >= ASK_S {
            self.ask_at = now;
            let asked = self
                .ask
                .as_deref()
                .is_some_and(|f| wants_rock(f, unix_ms()));
            if asked != self.asked {
                self.asked = asked;
                self.forget();
                say = Some(
                    if asked {
                        "SC Watch MFD runs: reading the rock's mass, resistance and instability \
                         for it"
                    } else {
                        "SC Watch MFD no longer asks: only the label"
                    }
                    .to_string(),
                );
            }
        }
        let answer = match &self.reader {
            Some(reader) if self.busy => match reader.answers.try_recv() {
                Ok(answer) => answer,
                Err(TryRecvError::Empty) => return say,
                Err(TryRecvError::Disconnected) => Err("the reader has stopped".to_string()),
            },
            _ => return say,
        };
        self.busy = false;
        match answer {
            Ok(found) if self.asked => self.take(found, now),
            Ok(_) => {}
            Err(e) => {
                self.next_at = now + 10.0 * SEARCH_S;
                if self.problem.as_ref() != Some(&e) {
                    say = Some(format!("! the rock's values: {e}"));
                    self.problem = Some(e);
                }
            }
        }
        say
    }

    fn take(&mut self, found: Option<Found>, now: f64) {
        let Some(found) = found else {
            self.misses += 1;
            self.next_at = now + if self.at.is_some() { READ_S } else { SEARCH_S };
            if self.misses >= MISSES {
                self.before = None;
                self.rock = None;
            }
            if self.at.is_none() {
                self.searches += 1;
            } else if self.misses >= MISSES {
                self.at = None;
            }
            return;
        };
        (self.misses, self.searches) = (0, 0);
        (self.at, self.last) = (Some(found.at), Some(found.at));
        let same = self.before.as_ref().is_some_and(|b| alike(b, &found.rock));
        self.steady = if same { self.steady + 1 } else { 0 };
        self.next_at = now
            + match self.steady {
                0 => READ_S,
                1..STEADY => AGAIN_S,
                _ => STEADY_S,
            };
        if same && !self.rock.as_ref().is_some_and(|r| alike(r, &found.rock)) {
            self.rock = Some(found.rock.clone());
        }
        self.before = Some(found.rock);
    }

    /// The next place to look at, close where the panel is or was, else in one
    /// half of the HUD.
    fn next(&self) -> Result<Rect, (bool, Look)> {
        let turn = match (self.at, self.last) {
            (Some(at), _) => return Ok(at),
            (None, Some(last)) if self.searches.is_multiple_of(2) => return Ok(last),
            (None, Some(_)) => self.searches / 2,
            (None, None) => self.searches,
        };
        Err(SEARCHES[turn % SEARCHES.len()])
    }

    /// The part of a `width` x `height` screen to read now, when it is time to.
    pub fn wanted(&self, now: f64, width: i32, height: i32) -> Option<Rect> {
        if !self.asked || self.busy || now < self.next_at || width <= 0 || height <= 0 {
            return None;
        }
        let part = match self.next() {
            // The panel moves as the head turns.
            Ok(at) => {
                let room = height / 40;
                (
                    at.x - room,
                    at.y - room,
                    at.x + at.w + room,
                    at.y + at.h + room,
                )
            }
            Err((left, _)) => {
                let (middle, tenth) = (width / 2, height / 10);
                let from = middle - if left { 9 * tenth } else { tenth };
                (from, tenth, from + 10 * tenth, 17 * height / 20)
            }
        };
        let (x0, y0) = (part.0.max(0), part.1.max(0));
        let (x1, y1) = (part.2.min(width), part.3.min(height));
        (x1 - x0 >= 32 && y1 - y0 >= 32).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
    }

    /// The picture of `region`, of a screen that is `lines` tall.
    pub fn feed(&mut self, img: Image<u8>, region: Rect, lines: i32) {
        if self.reader.is_none() {
            self.reader = Reader::start().ok();
        }
        let job = Job {
            img,
            region,
            lines: lines.max(1) as usize,
            look: self.next().map_or_else(|(_, look)| look, |_| Look::Close),
        };
        self.busy = self
            .reader
            .as_ref()
            .is_some_and(|r| r.jobs.try_send(job).is_ok());
    }

    /// Paused, or no longer asked: what was read goes.
    pub fn forget(&mut self) {
        self.at = None;
        (self.misses, self.searches) = (0, 0);
        self.before = None;
        self.rock = None;
        self.next_at = f64::NEG_INFINITY;
    }
}

/// The numbers are the same: the name and the verdict may have a letter
/// read otherwise.
fn alike(a: &Rock, b: &Rock) -> bool {
    (a.mass, a.resistance, a.instability) == (b.mass, b.resistance, b.instability)
        && (a.resistance_change, a.instability_change)
            == (b.resistance_change, b.instability_change)
}

fn unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Whether the file asks for the rock, and was written just now.
fn wants_rock(file: &Path, now: i64) -> bool {
    std::fs::metadata(file).is_ok_and(|m| m.len() <= MOST_BYTES)
        && std::fs::read_to_string(file).is_ok_and(|text| asks(&text, now))
}

/// The little of the file that matters, whatever its spaces.
fn asks(text: &str, now: i64) -> bool {
    let text: String = text.split_whitespace().collect();
    let after = |key: &str| {
        let rest = text.split_once(key)?.1;
        let end = rest.find(|c: char| !c.is_ascii_digit());
        rest[..end.unwrap_or(rest.len())].parse::<i64>().ok()
    };
    let wants = text
        .split_once("\"wants\":[")
        .and_then(|(_, rest)| rest.split_once(']'));
    after("\"format\":") == Some(1)
        && wants.is_some_and(|(list, _)| list.split(',').any(|w| w == "\"rock\""))
        && after("\"at\":").is_some_and(|at| (now - at).abs() <= LATE_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000_000;

    fn rock(mass: f64) -> Rock {
        Rock {
            name: "GOLD (ORE)".into(),
            mass,
            resistance: 42.0,
            resistance_change: None,
            instability: Some(121.57),
            instability_change: None,
            verdict: "IMPOSSIBLE".into(),
        }
    }

    fn found(mass: f64) -> Option<Found> {
        Some(Found {
            rock: rock(mass),
            at: Rect::new(3170, 440, 330, 190),
        })
    }

    fn asked() -> RockWatch {
        RockWatch {
            asked: true,
            ..RockWatch::new(None)
        }
    }

    #[test]
    fn it_reads_only_while_the_file_asks() {
        let file = |wants: &str, ago: i64| {
            format!(
                "{{\"format\":1,\"program\":\"SC Watch MFD\",\"wants\":[{wants}],\"at\":{}}}\n",
                NOW - ago
            )
        };
        assert!(asks(&file("\"rock\"", 100), NOW));
        assert!(asks(&file("\"cargo\", \"rock\"", 11_000), NOW));
        assert!(!asks(&file("\"rock\"", 13_000), NOW), "it has stopped");
        assert!(!asks(&file("\"rock\"", -13_000), NOW), "the clock was set");
        assert!(!asks(&file("", 100), NOW));
        assert!(!asks(&file("\"rocket\"", 100), NOW));
        let other = file("\"rock\"", 100).replace("\"format\":1", "\"format\":12");
        assert!(!asks(&other, NOW));
        for bad in ["", "{}", "\"at\":", "\"wants\":[\"rock\""] {
            assert!(!asks(bad, NOW), "{bad}");
        }

        let dir = std::env::temp_dir().join(format!("scmo-ask-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ask = dir.join("ask.json");
        let mut w = RockWatch::new(Some(ask.clone()));
        assert_eq!(w.poll(0.0), None);
        assert_eq!(w.wanted(0.0, 5120, 1440), None, "nobody asks");
        let text = file("\"rock\"", NOW - unix_ms());
        std::fs::write(&ask, text).unwrap();
        assert_eq!(w.poll(0.5), None, "looked at once a second");
        assert!(w.poll(1.0).is_some() && w.asked());
        assert!(w.wanted(1.0, 5120, 1440).is_some());
        assert!(w.reader.is_none(), "not loaded before there is a picture");
        std::fs::remove_file(&ask).unwrap();
        assert!(w.poll(2.0).is_some() && !w.asked());
        assert_eq!(w.wanted(2.0, 5120, 1440), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_rock_counts_once_it_was_read_twice() {
        let mut w = asked();
        w.take(found(3122.0), 0.0);
        assert_eq!(w.rock(), None);
        w.take(found(3122.0), 0.5);
        assert_eq!(w.rock(), Some(&rock(3122.0)));
        // It is read less often the longer it stays the same.
        assert!((w.next_at - 0.5 - AGAIN_S).abs() < 1e-9);
        for _ in 0..STEADY {
            w.take(found(3122.0), 1.0);
        }
        assert!((w.next_at - 1.0 - STEADY_S).abs() < 1e-9);
        // One misread changes nothing, another rock does.
        w.take(found(8122.0), 2.0);
        assert!((w.next_at - 2.0 - READ_S).abs() < 1e-9);
        w.take(found(3122.0), 2.5);
        assert_eq!(w.rock().map(|r| r.mass), Some(3122.0));
        w.take(found(19.0), 4.0);
        w.take(found(19.0), 4.5);
        assert_eq!(w.rock().map(|r| r.mass), Some(19.0));
        // It goes a little after the panel does.
        w.take(None, 6.0);
        w.take(None, 6.5);
        assert!(w.rock().is_some());
        w.take(None, 7.0);
        assert_eq!((w.rock(), w.at), (None, None));
    }

    #[test]
    fn it_searches_the_hud_and_then_stays_with_the_panel() {
        let mut w = asked();
        let (right, left) = (
            Rect::new(2416, 144, 1440, 1080),
            Rect::new(1264, 144, 1440, 1080),
        );
        let mut now = 0.0;
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.push((w.wanted(now, 5120, 1440).unwrap(), w.next().unwrap_err().1));
            w.take(None, now);
            assert_eq!(w.wanted(now + 1.0, 5120, 1440), None, "not again at once");
            now += SEARCH_S;
        }
        let (quick, thorough) = (Look::Quick, Look::Thorough);
        let all = [
            (right, quick),
            (right, thorough),
            (left, quick),
            (left, thorough),
        ];
        assert_eq!(seen[..4], all);
        assert_eq!(seen[4], all[0], "and again");
        w.take(found(19.0), now);
        now += READ_S;
        let close = Rect::new(3134, 404, 402, 262);
        assert_eq!(w.wanted(now, 5120, 1440), Some(close));
        // Never past the screen's edge.
        let narrow = w.wanted(now, 3200, 500).unwrap();
        assert_eq!((narrow.x + narrow.w, narrow.y + narrow.h), (3200, 500));
        assert_eq!(w.wanted(now, 10, 10), None);
        w.busy = true;
        assert_eq!(w.wanted(now, 5120, 1440), None, "one at a time");
        w.busy = false;

        // Once it is gone, every other look is where it was.
        for _ in 0..MISSES {
            w.take(None, now);
        }
        let mut seen = Vec::new();
        for _ in 0..4 {
            now += SEARCH_S;
            seen.push(w.wanted(now, 5120, 1440).unwrap());
            w.take(None, now);
        }
        assert_eq!(seen, [close, right, close, right]);
    }

    #[test]
    fn its_thread_answers() {
        let mut w = asked();
        w.ask_at = 0.0;
        let part = Rect::new(0, 0, 200, 120);
        w.feed(Image::new(200, 120, 3), part, 1440);
        assert!(w.busy);
        for _ in 0..600 {
            assert_eq!(w.poll(0.5), None);
            if !w.busy {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(!w.busy, "an answer");
        assert_eq!((w.misses, w.rock()), (1, None));
    }
}
