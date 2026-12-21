//! The settings: `settings.txt` in the data folder, `name = value` a line,
//! written with the defaults the first time so there is something to edit;
//! any command-line option overrides its line for that run.

use std::path::Path;

use scw_vision::signal::CpuUsage;

/// What the overlay is told.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The pause key: a key (f8), a combination (rctrl+f8) or a joystick
    /// button (joy0.b12). Empty: none, it runs all the time.
    pub key: String,
    /// Seconds a label stays after the game drops its signal number (0 takes
    /// it down at once, as IRIS does).
    pub hold: f64,
    /// The label's letters as a share of the signal's digit height, in %
    /// (IRIS's mining_label_zoom_percent).
    pub size: f64,
    /// IRIS's CPU use: how often a locked signal is followed and read
    /// (normal 40 and 20 times a second, high 60 and 30, ultra 90 and 40).
    pub cpu: CpuUsage,
    /// IRIS's mining tracking boundary: where the signal is looked for
    /// while nothing is locked, in pixels of a 1440-line screen - from
    /// `boundary_top` to `boundary_bottom` down, `boundary_width` wide about
    /// the middle.
    pub boundary_top: i32,
    pub boundary_bottom: i32,
    pub boundary_width: i32,
    /// The game's vertical field of view: `auto` (read from the game's
    /// attributes.xml) or degrees.
    pub fov: String,
    /// The game's folder (StarCitizen/LIVE), for its attributes.xml; empty
    /// to find it.
    pub game_folder: String,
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
            cpu: CpuUsage::Normal,
            boundary_top: 400,
            boundary_bottom: 600,
            boundary_width: 440,
            fov: "auto".into(),
            game_folder: String::new(),
            monitor: 1,
            hdr: "auto".into(),
        }
    }
}

/// 0.2's reading rate, said when a file still has it: IRIS 2.4 sets its
/// rates by its CPU usage.
const RATE_GONE: &str = "rate is gone: 'cpu' (normal, high or ultra) sets how often a signal is read now - \
     this line is left out";

/// 0.2 wrote IRIS 2.3's default width into every file, chosen or not. IRIS
/// 2.4 finds a signal by the pin in front of its number, and looks wider.
const WIDER: &str = "boundary_width = 300 was 0.2's default: IRIS 2.4's 440 is used. To keep 300, put \
     'cpu = normal' in place of the rate line";

/// The file as first written: every setting, with what it does.
pub const TEMPLATE: &str = "\
# sc-mining-overlay's settings. Edit, save, and start it again.
# A command-line option (--key, --hold, --size, --cpu, --fov, --monitor,
# --hdr) overrides its line here for that run.

# The key that pauses the overlay and carries it on: a key (f8), a
# combination (rctrl+f8) or a joystick button (joy0.b12). Empty: none - it
# runs all the time.
key =

# How long a rock's label stays after the game drops its signal number, in
# seconds; another rock's label replaces it at once. 0 takes it down with
# the number, as IRIS does.
hold = 10

# The label's letters, as a share of the signal's own digit height
# (100-200 %, as IRIS's label zoom).
size = 150

# How hard it works once it has a signal (IRIS's CPU usage): normal
# follows the signal 40 times a second and reads its number 20 times;
# high 60 and 30; ultra 90 and 40.
cpu = normal

# Where the signal is looked for while nothing is locked (IRIS's mining
# tracking boundary): from boundary_top to boundary_bottom pixels down,
# boundary_width pixels wide about the screen's middle - in pixels of a
# 1440-line screen, scaled to yours.
boundary_top = 400
boundary_bottom = 600
boundary_width = 440

# The game's vertical field of view, which tilts the label as the game
# tilts its HUD: 'auto' reads it from the game's attributes.xml (as IRIS
# does), or give it in degrees (20-150).
fov = auto

# The game's folder (the one with Bin64 and user in it, e.g.
# C:\\Program Files\\Roberts Space Industries\\StarCitizen\\LIVE), when it is
# not in the launcher's default folder. Empty: looked for there. The overlay
# never looks at the running game itself.
game_folder =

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
        // Written by 0.2: it has a rate, and no cpu.
        let (mut rate, mut cpu) = (false, false);
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((name, value)) = line.split_once('=') else {
                problems.push(format!("line {}: not 'name = value'", n + 1));
                continue;
            };
            rate |= name.trim() == "rate";
            cpu |= name.trim() == "cpu";
            if let Err(e) = s.set(name.trim(), value.trim()) {
                problems.push(format!("line {}: {e}", n + 1));
            }
        }
        if rate && !cpu && s.boundary_width == 300 {
            s.boundary_width = Settings::default().boundary_width;
            problems.push(WIDER.into());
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
            "size" => self.size = number(100.0, 200.0)?,
            "cpu" => {
                self.cpu = match value.to_ascii_lowercase().as_str() {
                    "normal" => CpuUsage::Normal,
                    "high" => CpuUsage::High,
                    "ultra" => CpuUsage::Ultra,
                    _ => return Err(format!("cpu: {value:?} is not normal, high or ultra")),
                }
            }
            "rate" => return Err(RATE_GONE.into()),
            "boundary_top" => self.boundary_top = number(0.0, 1440.0)? as i32,
            "boundary_bottom" => self.boundary_bottom = number(0.0, 1440.0)? as i32,
            "boundary_width" => self.boundary_width = number(100.0, 10000.0)? as i32,
            "fov" => {
                if !value.eq_ignore_ascii_case("auto") {
                    number(20.0, 150.0)?;
                }
                self.fov = value.to_ascii_lowercase();
            }
            "game_folder" => self.game_folder = value.to_string(),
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
             # a comment\nbogus = 1\nmonitor = 0\nhold = soon\njust words\n\
             cpu = High\nfov = 95\nfov = wide\nboundary_width = 20\nrate = 60\n\
             cpu = most\n",
        );
        assert_eq!(s.key, "rctrl+f8");
        assert_eq!(s.hold, 2.5);
        assert_eq!(s.size, 200.0, "clamped");
        assert_eq!(
            s.cpu,
            CpuUsage::High,
            "a bad later line keeps the earlier value"
        );
        assert_eq!(s.fov, "95", "a bad later line keeps the earlier value");
        assert_eq!(s.boundary_width, 100);
        assert_eq!(s.monitor, 2, "a bad later line keeps the earlier value");
        assert_eq!(s.hdr, "off");
        assert_eq!(problems.len(), 7, "{problems:?}");
        assert!(problems[0].starts_with("line 7: no setting"));
        assert!(
            problems[5].starts_with("line 15: rate is gone"),
            "{problems:?}"
        );
        assert!(problems[6].starts_with("line 16: cpu:"), "{problems:?}");
    }

    #[test]
    fn a_file_written_by_0_2_gets_iris_2_4s_search_width() {
        let (s, problems) = Settings::parse("rate = 60\nboundary_width = 300\n");
        assert_eq!(s.boundary_width, 440);
        assert_eq!(problems.len(), 2, "{problems:?}");
        let (s, _) = Settings::parse("rate = 60\nboundary_width = 500\n");
        assert_eq!(s.boundary_width, 500, "a width somebody chose");
        let (s, problems) = Settings::parse("cpu = normal\nboundary_width = 300\n");
        assert_eq!(s.boundary_width, 300, "chosen since");
        assert!(problems.is_empty(), "{problems:?}");
    }
}
