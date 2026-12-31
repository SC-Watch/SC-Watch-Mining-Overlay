# SC-Watch Mining Overlay

IRIS 2.4's mining overlay on its own, in Rust. Scan a rock in Star Citizen
and a label just under the scanner's signal says what it is
("Quantainium 2x"), following the box as your head turns and tilted as the
HUD tilts it, in a click-through window over the game. Nothing else runs: no
name reading, no RSI lookups, no web page.

It is the mining part of [sc-watch](https://github.com/SC-Watch/sc-watch-tool)'s
code, made as small as it can be:

- **Light.** It looks for the signal in IRIS's tracking boundary (440x200
  at 1440 lines, the middle of the screen) eight times a second; once it has
  one, it follows it in a window round the box and reads its number as
  often as IRIS's CPU usage says (the `cpu` setting: normal follows it 40
  times a second and reads it 20 times, high 60 and 30, ultra 90 and 40),
  and nothing else. On a 2.3 GHz cloud core at 1920x1080: a search 6.5 ms, a
  tracked look 1.3 ms, a look and a read 11 ms - about 5% of one core while
  it looks, about a quarter of one while it follows a signal at normal. Of
  the program's 25 MB, 13 are the text models that only run while SC Watch
  MFD asks for the rock.
- **IRIS's reader, exactly.** IRIS 2.4's two networks (finder-MS1, which
  finds the signal's map pin and where its number ends, and reader-MN1,
  which reads the number), its search and tracking, its label's value,
  colours and placement - led on by the signal's speed, frozen when the
  number is lost for a moment, warped into the HUD's perspective at the
  game's field of view (read from the game's `attributes.xml`) - and the
  table of rocks (but for those of Nyx I) are IRIS's
  ([github.com/Niteb1rd/IRIS](https://github.com/Niteb1rd/IRIS), GPL-3.0),
  ported from its C# and held to IRIS's own answers.
- **Windows and Linux.** Windows: Desktop Duplication, with Windows HDR
  read and converted. Linux: the Wayland screen-cast portal over PipeWire, or
  X11; the label on the desktop's overlay layer (KDE Plasma, Sway, Hyprland)
  or as an X11 window.

## Use it

Download the zip (Windows) or tar.gz (Linux, glibc 2.39 or newer) from a
[release](https://github.com/SC-Watch/sc-watch-mining-overlay/releases) or
from a CI run's artifacts, unpack it anywhere, run `sc-mining-overlay`. Or
let [SC All-In-One](https://github.com/SC-Watch/SC-All-In-One-Tool) install,
update, start and stop it as one of its modules. Its
[README](packaging/README.txt) says the rest: settings in
`data/settings.txt` (a pause key, how long a label stays, its size, how
hard it works, IRIS's tracking boundary, the field of view, the monitor),
the rock table in `data/mining.txt`, `--help` for the options.

**On another screen.** While it runs, the overlay also writes the number it
reads to a small file, `sc-watch/scan.json` in your session's own folder
(`$XDG_RUNTIME_DIR` on Linux, the temporary folder on Windows), for
[SC Watch MFD](https://github.com/SC-Watch/sc-watch-mfd) 0.7.0 or later:
its MINING page then shows what is in the rock by itself. The file holds
the number, the time and this program's name, and goes when the overlay is
paused; nothing is sent anywhere. Any other program may read it: see
[`share.rs`](crates/sc-mining-overlay/src/share.rs).

**Can I break it?** While SC Watch MFD 0.10.0 or later runs and you sit in a
mining ship, the overlay also reads the mining HUD's RESULTS panel and puts
the rock's name, mass, resistance, instability and the game's own verdict in
that file, and with them the laser and modules the HUD names, so the MFD
works out by itself whether your laser breaks the rock. The MFD asks for it with a file of its own beside it (`ask.json`). Without the
MFD none of this runs, and its models aren't even loaded: the overlay is the
light label it always was. It was tried with the Golem's HUD and the MOLE's,
in the pilot's seat and in a turret; other ships may draw theirs
differently. At the pilot's seat of a MOLE the HUD names no laser.

**From 0.2:** IRIS 2.4 reads the signal differently - from the map pin in
front of its number, not the box's corners - and sets how often it reads by
its CPU usage, so `rate` is gone: `cpu = normal`, `high` or `ultra` takes
its place (a `rate` line left in settings.txt is reported and ignored).
IRIS 2.4 also widened its tracking boundary to 440 pixels: a settings.txt
written by 0.2 with its default, `boundary_width = 300`, is read as 440; a
width you chose yourself is kept.

The overlay no longer finds the game's folder from the running game, as IRIS
does and 0.2 did: it only reads the screen, and never opens or inspects the
game's process. The field of view comes from the launcher's default folders;
if the game is elsewhere, set `game_folder` (or `fov` in degrees). Without
either, the label is tilted as at 70 degrees.

## Build

```
cargo build --release -p sc-mining-overlay
cargo test --workspace
```

Rust 1.88 or later. No system libraries: everything on Linux is loaded at
run time (PipeWire) or spoken directly (Wayland, X11, D-Bus).

## Layout

```
crates/sc-mining-overlay   the program: settings, the capture -> read -> draw loop, the pause key,
                           the game's field of view
crates/scw-vision          the image type, the OpenCV functions the reader needs, IRIS 2.4's
                           networks and mining reader (signal/), its table of rocks (mining/)
crates/scw-capture         the screen: Windows Desktop Duplication (8-bit or HDR), Linux portal or X11
crates/scw-overlay         the label drawn, and the click-through window (Windows, Wayland, X11)
crates/scw-input           the pause key: keys, joystick buttons, combinations
crates/scw-ocr             the mining HUD's RESULTS panel (panel.rs), read with PP-OCRv3
models/                    IRIS 2.4's mining networks and table of rocks, and PP-OCRv3's, built in
packaging/                 the download's script and README
```

`crates/scw-*` are trimmed copies of sc-watch-tool's crates of the same names
(`scw-vision/src/signal`, `cv/warp.rs` and `pixel/` as in sc-watch-tool 0.5.0,
where IRIS 2.4's mining reader was ported), kept file for file, so a fix made
there can be carried here by diffing the two. Left out: the name readers
(`iris`, `names`, `pipeline`, and of `pixel` all but the network code the
mining networks share), IRIS 2.2's digit reader, the saved-frame source, of
`scw-ocr` the chat and legacy readers, and the tests that need sc-watch's own
fixtures. One deliberate difference, worth
carrying back: `scw-capture/src/x11.rs` grabs only the part asked for
(`grab_region`); the port grabs the whole window and cuts the part out, 15 MB
a read.

Not IRIS, on purpose: the label stays `hold` seconds after the game drops
its number (0 for IRIS's way, gone with the number), and on a Linux desktop
whose screen capture sees the overlay's own window, the label is filled
over in what is read. On Windows the window is left out of captures, as
IRIS's is.

## Tests

`cargo test --workspace` runs a clip of the signal (found, followed at 60
frames a second, its value changed, gone, found again) through the tracker
and checks every frame's capture area, search, tracked look and lock against
what IRIS 2.4's own C# did with it (`crates/scw-vision/tests/signal_track.rs`;
with `SCW_PARITY_DATA` pointing at sc-watch's private test data, five
recorded clips of the game too); also
Windows HDR conversion, key parsing, and the program's own settings, field
of view, label placement and run. sc-watch-tool holds each part of the
reader to IRIS on many more pictures (`tests/signal_golden.rs` and PORT.md
there).

## Licence

GPL-3.0-or-later (`LICENSE`), as IRIS and sc-watch. The download's
`licenses/third-party.html` lists every library it is built from.
