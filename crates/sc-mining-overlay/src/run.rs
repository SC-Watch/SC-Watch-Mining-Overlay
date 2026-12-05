//! The overlay's turn, as sc-watch's watcher gives it (scw-watch's
//! mining.rs, without the page and the session log): IRIS's mining tracker
//! fed the band of the screen it asks for, at its own rate; its label shown
//! in a click-through window - or, where no window can open, said in the
//! console - and kept up a while after the game drops its own number. The
//! table is IRIS's, written to the data folder as mining.txt the first time
//! so it can be edited, and read again when it changes.

use std::path::PathBuf;
use std::time::SystemTime;

use scw_vision::mining::MiningSettings;
use scw_vision::mining::table::{EMBEDDED_TEXT, MiningTable};
use scw_vision::mining::tracker::{MiningEvent, MiningLabel, MiningTracker};
use scw_vision::{Image, Rect};

/// A table file larger than this is not read (IRIS 2.1's limit).
const TABLE_MAX_BYTES: u64 = 1024 * 1024;

/// Where the label is shown.
pub trait MiningView {
    /// Shows the label, or nothing.
    fn show(&mut self, label: Option<&MiningLabel>);
    /// The captured screen's size, once known (which monitor to draw on).
    fn screen(&mut self, _w: i32, _h: i32) {}
    /// For the start-up lines.
    fn describe(&self) -> String;
}

/// The overlay window.
pub struct WindowView {
    painter: scw_overlay::Painter,
    window: scw_overlay::OverlayWindow,
    scale: f64,
}

/// The overlay window over a monitor at `origin` on the desktop, its
/// letters `scale` times the signal's digit height.
pub fn window_view(origin: (i32, i32), scale: f64) -> Result<WindowView, String> {
    let painter = scw_overlay::Painter::system()?;
    let window = scw_overlay::OverlayWindow::open(origin.0, origin.1)?;
    Ok(WindowView {
        painter,
        window,
        scale,
    })
}

fn to_overlay(l: &MiningLabel) -> scw_overlay::Label {
    scw_overlay::Label {
        text: l.text.clone(),
        signal: [l.signal.x, l.signal.y, l.signal.w, l.signal.h],
        digit_height: l.digit_height,
        text_bgr: [l.text_colour.b, l.text_colour.g, l.text_colour.r],
        back_bgr: [l.back_colour.b, l.back_colour.g, l.back_colour.r],
    }
}

impl MiningView for WindowView {
    fn show(&mut self, label: Option<&MiningLabel>) {
        let drawn = label.and_then(|l| self.painter.draw(&to_overlay(l), self.scale));
        self.window.show(drawn);
    }

    fn screen(&mut self, w: i32, h: i32) {
        self.window.set_screen(w.max(0) as u32, h.max(0) as u32);
    }

    fn describe(&self) -> String {
        format!(
            "a window over the game ({}), letters at {:.0}% (font {})",
            self.window.kind(),
            self.scale * 100.0,
            self.painter.font_path.display()
        )
    }
}

/// No window: each new label said in the console (the label lines the
/// program prints anyway are all there is).
pub struct ConsoleView;

impl MiningView for ConsoleView {
    fn show(&mut self, _label: Option<&MiningLabel>) {}

    fn describe(&self) -> String {
        "this console only".into()
    }
}

/// The overlay while it runs.
pub struct MiningRun {
    pub tracker: MiningTracker,
    view: Box<dyn MiningView>,
    /// Not paused by its key.
    pub active: bool,
    next_at: f64,
    /// The captured screen's size, once known.
    pub size: Option<(i32, i32)>,
    table_path: PathBuf,
    /// The table file's time when last read; Some(None) when it was missing.
    table_stamp: Option<Option<SystemTime>>,
    table_checked: f64,
    shown: Option<MiningLabel>,
    /// The screen size the view was told.
    told_screen: Option<(i32, i32)>,
    /// When the tracker last had a label (ms).
    label_seen_ms: f64,
    /// How long a label stays after the tracker lost it (ms).
    pub hold_ms: f64,
}

impl MiningRun {
    /// With IRIS's table, written to `table_path` first when there is no
    /// file there to edit.
    pub fn new(view: Box<dyn MiningView>, table_path: PathBuf) -> Self {
        if !table_path.exists() {
            if let Some(dir) = table_path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&table_path, EMBEDDED_TEXT);
        }
        Self {
            tracker: MiningTracker::new(MiningSettings::default(), MiningTable::embedded()),
            view,
            active: true,
            next_at: f64::NEG_INFINITY,
            size: None,
            table_path,
            table_stamp: None,
            table_checked: f64::NEG_INFINITY,
            shown: None,
            told_screen: None,
            label_seen_ms: f64::NEG_INFINITY,
            hold_ms: 10_000.0,
        }
    }

    pub fn describe(&self) -> String {
        self.view.describe()
    }

    /// What it is doing, in a few words.
    pub fn status(&self) -> String {
        if !self.active {
            "paused".into()
        } else if let Some(l) = &self.shown {
            format!("showing {}", l.text)
        } else if self.tracker.locked().is_some() {
            "reading".into()
        } else {
            "looking".into()
        }
    }

    /// Time for a read (monotonic seconds)?
    pub fn due(&self, now: f64) -> bool {
        self.active && now >= self.next_at
    }

    /// When the next read is due.
    pub fn next_at(&self) -> f64 {
        self.next_at
    }

    /// The next read at the tracker's rate: 4 a second while it looks, its
    /// lock rate once it has the signal.
    pub fn schedule(&mut self, now: f64) {
        self.next_at = now + 1.0 / self.tracker.rate_hz();
    }

    /// The key was pressed: paused or carrying on; true when now on. A
    /// pause forgets the lock and takes the label down.
    pub fn toggle(&mut self) -> bool {
        self.active = !self.active;
        if !self.active {
            self.tracker.reset();
            self.set_shown(None);
        }
        self.active
    }

    /// The table file read again when it changed (checked once a second,
    /// as IRIS's MiningTableSource); a line to say when it was.
    pub fn reload_table(&mut self, now: f64) -> Option<String> {
        if now - self.table_checked < 1.0 {
            return None;
        }
        self.table_checked = now;
        let meta = std::fs::metadata(&self.table_path).ok();
        let stamp = meta.as_ref().and_then(|m| m.modified().ok());
        if self.table_stamp == Some(stamp) {
            return None;
        }
        self.table_stamp = Some(stamp);
        let Some(meta) = meta else {
            self.tracker.set_table(MiningTable::embedded());
            return Some("no mining.txt - using the table built in".into());
        };
        if meta.len() > TABLE_MAX_BYTES {
            return Some(format!(
                "mining.txt is larger than {} MB and was not read; the table before it stays",
                TABLE_MAX_BYTES / (1024 * 1024)
            ));
        }
        match std::fs::read_to_string(&self.table_path) {
            Ok(text) => {
                let table = MiningTable::parse(&text);
                let n = table.resources.len();
                let msg = if table.errors.is_empty() {
                    format!("using mining.txt ({n} resources)")
                } else {
                    format!(
                        "using mining.txt ({n} resources); lines left out: {}",
                        table
                            .errors
                            .iter()
                            .take(5)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("; ")
                    )
                };
                let outdated = MiningTable::is_outdated(Some(&text));
                self.tracker.set_table(table);
                Some(if outdated {
                    format!("{msg} - older than the table built in: delete it to get the new one")
                } else {
                    msg
                })
            }
            Err(e) => {
                self.table_stamp = None;
                Some(format!(
                    "mining.txt could not be read ({e}); the table before it stays"
                ))
            }
        }
    }

    /// The part of a `width` x `height` screen to capture next.
    pub fn wanted(&self, width: i32, height: i32) -> Rect {
        self.tracker.wanted(width, height)
    }

    /// One crop read. The event, and the label's new text when the text
    /// shown changed (Some(None): taken down).
    pub fn feed(
        &mut self,
        crop: &Image<u8>,
        region: Rect,
        width: i32,
        height: i32,
        now_ms: f64,
    ) -> (MiningEvent, Option<Option<String>>) {
        if self.told_screen != Some((width, height)) {
            self.view.screen(width, height);
            self.told_screen = Some((width, height));
        }
        let event = self
            .tracker
            .feed(crop, region, width, height, now_ms, now_ms);
        // The game drops and flashes its own number: the last rock's label
        // stays up for the hold after it went, unless another replaces it
        // (not IRIS, whose label goes with the lock).
        let mut label = self.tracker.label();
        if label.is_some() {
            self.label_seen_ms = now_ms;
        } else if self.shown.is_some() && now_ms - self.label_seen_ms < self.hold_ms {
            label = self.shown.clone();
        }
        let text_changed = label.as_ref().map(|l| &l.text) != self.shown.as_ref().map(|l| &l.text);
        if label != self.shown {
            self.set_shown(label.clone());
        }
        (event, text_changed.then(|| label.map(|l| l.text)))
    }

    fn set_shown(&mut self, label: Option<MiningLabel>) {
        self.view.show(label.as_ref());
        self.shown = label;
    }
}

impl Drop for MiningRun {
    fn drop(&mut self) {
        self.view.show(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Remembers what it was told to show.
    struct Seen(Rc<RefCell<Vec<Option<String>>>>);

    impl MiningView for Seen {
        fn show(&mut self, label: Option<&MiningLabel>) {
            self.0.borrow_mut().push(label.map(|l| l.text.clone()));
        }
        fn describe(&self) -> String {
            "seen".into()
        }
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("scmo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn the_table_is_written_once_and_read_when_it_changes() {
        let d = dir("table");
        let path = d.join("mining.txt");
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mut run = MiningRun::new(Box::new(Seen(seen.clone())), path.clone());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EMBEDDED_TEXT);
        let first = run.reload_table(0.0).unwrap();
        assert!(first.starts_with("using mining.txt ("), "{first}");
        assert_eq!(run.reload_table(0.5), None, "once a second");
        assert_eq!(run.reload_table(2.0), None, "unchanged");
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            run.reload_table(3.0).as_deref(),
            Some("no mining.txt - using the table built in")
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_pause_takes_the_label_down_and_waits() {
        let d = dir("pause");
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mut run = MiningRun::new(Box::new(Seen(seen.clone())), d.join("mining.txt"));
        assert!(run.due(0.0));
        assert_eq!(run.status(), "looking");
        assert!(!run.toggle());
        assert_eq!(run.status(), "paused");
        assert!(!run.due(100.0), "nothing is read while paused");
        assert_eq!(*seen.borrow(), vec![None], "taken down");
        assert!(run.toggle());
        run.schedule(1.0);
        assert!(
            !run.due(1.1) && run.due(1.25),
            "4 reads a second while looking"
        );
        // A blank band: nothing found, nothing shown.
        let (event, label) = run.feed(
            &Image::new(400, 120, 3),
            Rect::new(0, 0, 400, 120),
            2560,
            1440,
            0.0,
        );
        assert_eq!(event, MiningEvent::Searching);
        assert_eq!(label, None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
