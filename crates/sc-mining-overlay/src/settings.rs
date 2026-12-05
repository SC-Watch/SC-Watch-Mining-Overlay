//! The settings: `settings.txt` in the data folder, `name = value` a line,
//! written with the defaults the first time so there is something to edit;
//! any command-line option overrides its line for that run.

use std::path::Path;

/// What the overlay is told.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The pause key: a key (f8), a combination (rctrl+f8) or a joystick
    /// button (joy0.b12). Empty: none, it runs all the time.
    pub key: String,
    /// Seconds a label stays after the game drops its signal number (0 takes
    /// it down at once, as IRIS does).
    pub hold: f64,
    /// The label's letters as a share of the signal's digit height, in %.
    pub size: f64,
    /// The monitor the game is on, from 1 (Windows; Linux on X11).
    pub monitor: usize,
    /// Windows: read the HDR picture when Windows HDR is on (`auto`), or
    /// never (`off`).
    pub hdr: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            key: String::new(),
            hold: 10.0,
            size: 150.0,
            monitor: 1,
            hdr: "auto".into(),
        }
    }
}

/// The file as first written: every setting, with what it does.
pub const TEMPLATE: &str = "\
# sc-mining-overlay's settings. Edit, save, and start it again.
# A command-line option (--key, --hold, --size, --monitor, --hdr) overrides
# its line here for that run.

# The key that pauses the overlay and carries it on: a key (f8), a
# combination (rctrl+f8) or a joystick button (joy0.b12). Empty: none - it
# runs all the time.
key =

# How long a rock's label stays after the game drops its signal number, in
# seconds; another rock's label replaces it at once. 0 takes it down with
# the number, as IRIS does.
hold = 10

# The label's letters, as a share of the signal's own digit height (50-400 %).
size = 150

# The monitor the game is on: 1 for the first (Windows; Linux on X11 - on a
# Wayland desktop you choose the screen when it asks).
monitor = 1

# Windows: with Windows HDR on, read the HDR picture and convert it ('auto'),
# or take the picture Windows gives ('off').
hdr = auto
";

impl Settings {
    /// From the file's text: unknown names and bad values are reported and
    /// the default kept.
    pub fn parse(text: &str) -> (Settings, Vec<String>) {
        let mut s = Settings::default();
        let mut problems = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((name, value)) = line.split_once('=') else {
                problems.push(format!("line {}: not 'name = value'", n + 1));
                continue;
            };
            if let Err(e) = s.set(name.trim(), value.trim()) {
                problems.push(format!("line {}: {e}", n + 1));
            }
        }
        (s, problems)
    }

    /// One setting from text, checked.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let number = |lo: f64, hi: f64| -> Result<f64, String> {
            match value.parse::<f64>() {
                Ok(v) if v.is_finite() => Ok(v.clamp(lo, hi)),
                _ => Err(format!("{name}: {value:?} is not a number")),
            }
        };
        match name {
            "key" => self.key = value.to_string(),
            "hold" => self.hold = number(0.0, 60.0)?,
            "size" => self.size = number(50.0, 400.0)?,
            "monitor" => match value.parse::<usize>() {
                Ok(v) if v >= 1 => self.monitor = v,
                _ => return Err(format!("monitor: {value:?} is not 1 or more")),
            },
            "hdr" => match value {
                "auto" | "off" => self.hdr = value.to_string(),
                _ => return Err(format!("hdr: {value:?} is not 'auto' or 'off'")),
            },
            _ => return Err(format!("no setting called {name:?}")),
        }
        Ok(())
    }

    /// The file's settings; the file written with the defaults first when
    /// there is none.
    pub fn load(path: &Path) -> (Settings, Vec<String>) {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => {
                let mut problems = Vec::new();
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = std::fs::write(path, TEMPLATE) {
                    problems.push(format!("{} could not be written: {e}", path.display()));
                }
                (Settings::default(), problems)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_template_is_the_defaults() {
        assert_eq!(Settings::parse(TEMPLATE), (Settings::default(), vec![]));
    }

    #[test]
    fn values_are_read_and_checked() {
        let (s, problems) = Settings::parse(
            "key = rctrl+f8\nhold = 2.5\nsize = 900\nmonitor = 2\nhdr = off\n\
             # a comment\nbogus = 1\nmonitor = 0\nhold = soon\njust words\n",
        );
        assert_eq!(s.key, "rctrl+f8");
        assert_eq!(s.hold, 2.5);
        assert_eq!(s.size, 400.0, "clamped");
        assert_eq!(s.monitor, 2, "a bad later line keeps the earlier value");
        assert_eq!(s.hdr, "off");
        assert_eq!(problems.len(), 4, "{problems:?}");
        assert!(problems[0].starts_with("line 7: no setting"));
    }
}
