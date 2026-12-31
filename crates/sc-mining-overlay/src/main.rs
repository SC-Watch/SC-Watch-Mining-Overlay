//! sc-mining-overlay: IRIS's mining overlay on its own. Finds the mining
//! scanner's signal box in the HUD, follows it as the head turns, reads its
//! number, and draws what the rock is just under it ("Quantainium 2x"),
//! tilted as the HUD is, in a click-through window over the game. Nothing
//! else runs: no name reading, no lookups, no page. Only while SC Watch MFD
//! asks does it also read the HUD's RESULTS panel for it (rock.rs).
//!
//! The mining reader is IRIS 2.4's (github.com/Niteb1rd/IRIS, GPL-3.0): its
//! two networks (finder-MS1, which finds the signal's map pin and where its
//! number ends, and reader-MN1, which reads the number), its tracking and
//! its label placement, ported from its C# in sc-watch's Rust port and held to
//! it by the tests in crates/scw-vision.

mod gamefov;
mod rock;
mod run;
mod settings;
mod share;
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod terminal;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gamefov::GameFov;
use rock::RockWatch;
use run::{ConsoleView, MiningRun, MiningView, window_view};
use scw_capture::{HdrCapture, Source};
use scw_input::{Binding, InputState};
use scw_vision::signal::MiningBoundary;
use scw_vision::signal::tracker::MiningEvent;
use settings::Settings;

const USAGE: &str = "\
sc-mining-overlay - what a scanned rock is, drawn under Star Citizen's mining signal

usage: sc-mining-overlay [options]

  --key K         the key that pauses it and carries it on: f8, rctrl+f8,
                  joy0.b12; 'off' for none
  --hold S        seconds a label stays after the game drops its number
  --size P        the label's letters, % of the signal's digit height
  --cpu C         how hard it works once it has a signal: normal, high or
                  ultra (IRIS's CPU usage)
  --fov D|auto    the game's vertical field of view in degrees, or read it
                  from the game's attributes.xml
  --monitor N     the monitor the game is on, from 1
  --hdr auto|off  Windows: read the HDR picture when Windows HDR is on
  --data DIR      where settings.txt and mining.txt are (default: data\\
                  beside the program)
  --console       no window: say each label in this console instead
  --verbose       say each lock and each signal read
  --list-inputs   the joysticks plugged in, and their buttons' names
  --setup-keys    Linux: let it read keyboard keys (the input group)
  --version, -h, --help

Without options it reads data\\settings.txt (written the first time).
Stop it with Ctrl+C, or by closing its window.
";

/// The command line.
#[derive(Default)]
struct Options {
    set: Vec<(String, String)>,
    data: Option<PathBuf>,
    console: bool,
    verbose: bool,
    list_inputs: bool,
    setup_keys: bool,
}

fn parse_args(args: &[String]) -> Result<Option<Options>, String> {
    let mut o = Options::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(None);
            }
            "--version" => {
                println!("sc-mining-overlay {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--key" | "--hold" | "--size" | "--cpu" | "--fov" | "--monitor" | "--hdr" => {
                let v = value()?;
                o.set.push((a[2..].to_string(), v));
            }
            "--data" => o.data = Some(PathBuf::from(value()?)),
            "--console" => o.console = true,
            "--verbose" => o.verbose = true,
            "--list-inputs" => o.list_inputs = true,
            "--setup-keys" => o.setup_keys = true,
            other => return Err(format!("unknown option {other} (--help lists them)")),
        }
    }
    Ok(Some(o))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Double-clicked on Linux: into a terminal window of its own.
    #[cfg(target_os = "linux")]
    if let Some(rc) = terminal::relaunch(&args) {
        std::process::exit(rc);
    }
    let rc = run(&args);
    terminal::hold_on_error(rc, &|k| std::env::var(k).ok());
    std::process::exit(rc);
}

/// The data folder: `data` beside the program, so the unzipped folder is
/// the whole tool.
fn data_dir(given: Option<PathBuf>) -> PathBuf {
    given.unwrap_or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf))
            .unwrap_or_default()
            .join("data")
    })
}

/// What reads keys and joysticks here.
fn input_state() -> Option<Box<dyn InputState>> {
    #[cfg(windows)]
    return Some(Box::new(scw_input::windows::WindowsInput));
    #[cfg(target_os = "linux")]
    return Some(Box::new(scw_input::linux::LinuxInput::new()));
    #[cfg(not(any(windows, target_os = "linux")))]
    None
}

fn run(args: &[String]) -> i32 {
    let o = match parse_args(args) {
        Ok(Some(o)) => o,
        Ok(None) => return 0,
        Err(e) => {
            eprintln!("sc-mining-overlay: {e}");
            return 2;
        }
    };
    if o.list_inputs {
        let Some(state) = input_state() else {
            eprintln!("no key or joystick reader on this system");
            return 1;
        };
        let devs = state.devices();
        println!("{} joystick(s):", devs.len());
        for d in &devs {
            println!("  {}", d.describe());
        }
        for p in state.problems() {
            println!("! {p}");
        }
        return 0;
    }
    if o.setup_keys {
        let Some(state) = input_state() else {
            eprintln!("no key reader on this system");
            return 1;
        };
        use scw_input::KeyAccess;
        return match state.key_access() {
            None | Some(KeyAccess::Readable) => {
                println!("keyboard keys are read already - nothing to set up");
                0
            }
            Some(KeyAccess::AfterLogin) => {
                println!("set up already: log out of the desktop and back in to finish it");
                0
            }
            Some(KeyAccess::Needed) => {
                println!(
                    "keyboard keys need your user in the 'input' group (any program you run \
                     could then read keystrokes). The desktop asks for your password..."
                );
                match state.grant_key_access() {
                    Ok(()) => {
                        println!("done - log out and back in for it to take effect");
                        0
                    }
                    Err(e) => {
                        eprintln!("! {e}");
                        1
                    }
                }
            }
        };
    }

    let data = data_dir(o.data);
    let (mut s, problems) = Settings::load(&data.join("settings.txt"));
    for p in problems {
        println!("! settings.txt {p}");
    }
    for (name, value) in &o.set {
        if let Err(e) = s.set(name, value) {
            eprintln!("sc-mining-overlay: --{e}");
            return 2;
        }
    }
    if s.key.eq_ignore_ascii_case("off") {
        s.key.clear();
    }

    let rule = "=".repeat(62);
    println!("{rule}");
    println!(
        "  sc-mining-overlay {} - IRIS's mining overlay",
        env!("CARGO_PKG_VERSION")
    );
    let hdr = HdrCapture::parse(&s.hdr).unwrap_or(HdrCapture::Auto);
    let mut src = match open_screen(s.monitor, hdr, &data) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("! {e}");
            return 1;
        }
    };
    println!("  screen: {}", src.describe());

    // The pause key.
    let state = if s.key.is_empty() {
        None
    } else {
        input_state()
    };
    let mut binding = match &state {
        Some(st) => match Binding::new(&s.key, &**st) {
            Ok(b) if !b.is_empty() => {
                for p in st.problems() {
                    println!("! {p}");
                }
                Some(b)
            }
            Ok(_) => None,
            Err(e) => {
                println!("! key {:?}: {e} - it runs without one", s.key);
                None
            }
        },
        None => None,
    };

    let models = match run::models() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("! {e}");
            return 1;
        }
    };
    let view: Box<dyn MiningView> = if o.console {
        Box::new(ConsoleView)
    } else {
        match window_view(src.origin(), s.size / 100.0) {
            Ok(v) => Box::new(v),
            Err(e) => {
                println!("! overlay window: {e} - labels are said here instead");
                Box::new(ConsoleView)
            }
        }
    };
    let mut m = MiningRun::new(view, &models, data.join("mining.txt"));
    m.hold_ms = s.hold * 1000.0;
    let share = share::Share::usual();
    let mut rock = RockWatch::new(share.as_ref().map(share::Share::ask));
    m.set_share(share);
    m.set_cpu(s.cpu);
    m.set_boundary(MiningBoundary {
        top_px: s.boundary_top,
        bottom_px: s.boundary_bottom,
        width_px: s.boundary_width,
    });
    let mut fov = GameFov::new(&s.fov, &s.game_folder);
    let b = m.tracker.boundary.unwrap_or_default();
    println!("  labels: {}", m.describe());
    println!(
        "  reading: IRIS 2.4's networks ({}); looks {}-{} px down, {} px wide (at 1440 lines); \
         locked: followed {:.0} and read {:.0} times a second at most",
        scw_vision::pixel::arithmetic(),
        b.top_px,
        b.bottom_px,
        b.width_px,
        m.tracker.track_max_hz,
        m.tracker.read_hz,
    );
    println!("  field of view: {}", fov.describe());
    println!(
        "  {}; labels stay {:.0} s after the signal goes",
        match &binding {
            Some(b) => format!("{} pauses it", b.label()),
            None => "no pause key".into(),
        },
        s.hold
    );
    println!("  data: {}", data.display());
    println!("  Ctrl+C stops it. Scan a rock in game.");
    println!("{rule}");

    let started = Instant::now();
    let now = || started.elapsed().as_secs_f64();
    let mut said_error: Option<String> = None;
    let mut checked =
        |got: Result<Option<scw_vision::Image<u8>>, scw_capture::CaptureError>| match got {
            Ok(f) => {
                said_error = None;
                f
            }
            Err(e) => {
                let why = e.to_string();
                if said_error.as_deref() != Some(why.as_str()) {
                    println!("  ! capture: {why}");
                    said_error = Some(why);
                }
                None
            }
        };
    loop {
        if let (Some(b), Some(st)) = (binding.as_mut(), state.as_deref())
            && b.pressed(st)
        {
            m.toggle();
            rock.forget();
            println!("  mining {}", m.status());
        }
        let t = now();
        if let Some(msg) = fov.poll(t) {
            println!("  {msg}");
        }
        m.tracker.game_fov_degrees = fov.degrees.unwrap_or(f64::NAN);
        if m.active {
            if let Some(msg) = rock.poll(t) {
                println!("  {msg}");
            }
            m.rock = rock.asked().then(|| rock.rock().cloned());
            m.gear = rock.gear().cloned();
            if let Some((w, h)) = m.size
                && let Some((read, r)) = rock.wanted(t, w, h)
                && let Some(part) =
                    checked(src.grab_region(r.x as usize, r.y as usize, r.w as usize, r.h as usize))
            {
                rock.feed(read, part, r, h);
            }
        }
        if m.due(t) {
            if let Some(msg) = m.reload_table(t) {
                println!("  {msg}");
            }
            let size = m
                .size
                .or_else(|| src.size().map(|(w, h)| (w as i32, h as i32)));
            let got = match size {
                Some((w, h)) => {
                    m.size = Some((w, h));
                    let r = m.wanted(w, h, t * 1000.0);
                    if r.x < 0 || r.y < 0 || r.w <= 0 || r.h <= 0 {
                        None
                    } else {
                        checked(src.grab_region(
                            r.x as usize,
                            r.y as usize,
                            r.w as usize,
                            r.h as usize,
                        ))
                        .map(|c| (c, r, w, h))
                    }
                }
                // The size from one whole frame.
                None => checked(src.grab()).and_then(|f| {
                    let (w, h) = (f.width as i32, f.height as i32);
                    m.size = Some((w, h));
                    let r = m.wanted(w, h, t * 1000.0);
                    scw_capture::crop(&f, r.x as usize, r.y as usize, r.w as usize, r.h as usize)
                        .map(|c| (c, r, w, h))
                }),
            };
            match got {
                Some((mut crop, region, w, h)) => {
                    m.schedule(t);
                    let (event, label) = m.feed(&mut crop, region, w, h, t * 1000.0);
                    if o.verbose {
                        match &event {
                            MiningEvent::Locked(search, label) => println!(
                                "  locked on {} ({})",
                                search.read.text,
                                label.as_deref().unwrap_or("not in the table")
                            ),
                            MiningEvent::Ended(_) => println!("  signal gone"),
                            _ => {}
                        }
                    }
                    if let Some(text) = label {
                        match text {
                            Some(t) => println!("  {t}"),
                            None => println!("  -"),
                        }
                    }
                }
                // Nothing new on the screen yet.
                None => m.retry(t),
            }
        }
        // Grabs come at the tracker's rate; a pause key is looked at every
        // 20 ms in between.
        let most = if binding.is_some() { 0.02 } else { 0.25 };
        let wait = if m.active {
            (m.next_at() - now()).clamp(0.0, most)
        } else {
            most
        };
        std::thread::sleep(Duration::from_secs_f64(wait.max(0.001)));
    }
}

/// The screen: Windows' Desktop Duplication (HDR converted when Windows
/// HDR is on and `hdr` is auto).
#[cfg(windows)]
fn open_screen(monitor: usize, hdr: HdrCapture, _data: &Path) -> Result<Box<dyn Source>, String> {
    use scw_capture::windows::{DesktopSource, state_of};
    let src = DesktopSource::open(monitor, hdr).map_err(|e| e.to_string())?;
    if let Some(h) = state_of(&src.info().device)
        && h.on
    {
        if hdr.wanted(Some(true)) {
            println!(
                "  HDR: Windows HDR is on for {} - the HDR picture is read and converted",
                h.device
            );
        } else {
            println!(
                "  ! HDR: Windows HDR is on for {} and hdr is 'off': bright parts may be blown out",
                h.device
            );
        }
    }
    Ok(Box::new(src))
}

/// Linux: on a Wayland desktop, the screen it shares through its screen-cast
/// portal (asked once, then remembered); on X11, the game's window, else the
/// monitor. `SCW_CAPTURE` (x11 or portal) chooses outright.
#[cfg(target_os = "linux")]
fn open_screen(monitor: usize, _hdr: HdrCapture, data: &Path) -> Result<Box<dyn Source>, String> {
    use scw_capture::LinuxCapture;
    let env = |k: &str| std::env::var(k).ok();
    match LinuxCapture::choose(&env) {
        LinuxCapture::Portal => {
            use scw_capture::screencast::ScreenCastSource;
            let token = data.join("screencast_token.txt");
            let src = ScreenCastSource::open(Some(token), &|s: &str| println!("{s}"))
                .map_err(|e| format!("screen capture: {e}"))?;
            Ok(Box::new(src))
        }
        LinuxCapture::X11 => {
            use scw_capture::x11::{GAME_WINDOW, X11Source};
            let src = X11Source::open(monitor, &GAME_WINDOW).map_err(|e| e.to_string())?;
            Ok(Box::new(src))
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn open_screen(_monitor: usize, _hdr: HdrCapture, _data: &Path) -> Result<Box<dyn Source>, String> {
    Err("screen capture is not built for this system".into())
}
