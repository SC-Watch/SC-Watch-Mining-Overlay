# SC-Watch Mining Overlay

IRIS 2.3's mining overlay on its own, in Rust. Scan a rock in Star Citizen
and a label just under the scanner's signal box says what it is
("Quantainium 2x"), following the box as your head turns and tilted as the
HUD tilts it, in a click-through window over the game. Nothing else runs: no
name reading, no RSI lookups, no web page.

It is the mining part of [sc-watch](https://github.com/SC-Watch/sc-watch-tool)'s
Rust port (branch `rust-port`), made as small as it can be:

- **Light.** It looks for the signal in IRIS's tracking boundary (300x200
  at 1440 lines, the middle of the screen) eight times a second; once it has
  one, it reads a window round the box at the `rate` setting (60 a second),
  and nothing else. On a 2.1 GHz cloud core at 1920x1080: a search 1.9 ms, a
  tracked look 2.6 ms, a look and a read 4.5 ms - under 2% of one core while
  it looks, about 20% while it follows a box at 60 (`rate = 30` halves it).
  An 8 MB program, most of it IRIS's reading network.
- **IRIS's reader, exactly.** IRIS 2.3's two networks (finder-MF1, which
  finds the box's corners, and reader-MB3-mining, which reads its digits),
  its search and tracking, its label's value, colours and placement - led on
  by the box's speed, warped into the HUD's perspective at the game's field
  of view (read from the game's `attributes.xml`, as IRIS does) - and the
  table of rocks are IRIS's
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
`data/settings.txt` (a pause key, how long a label stays, its size, the
reading rate, IRIS's tracking boundary, the field of view, the monitor), the
rock table in `data/mining.txt`, `--help` for the options.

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
crates/scw-vision          the image type, the OpenCV functions the reader needs, IRIS 2.3's
                           networks and mining reader (signal/), its table of rocks (mining/)
crates/scw-capture         the screen: Windows Desktop Duplication (8-bit or HDR), Linux portal or X11
crates/scw-overlay         the label drawn, and the click-through window (Windows, Wayland, X11)
crates/scw-input           the pause key: keys, joystick buttons, combinations
models/                    IRIS 2.3's mining networks and table of rocks, built in
packaging/                 the download's script and README
```

`crates/scw-*` are trimmed copies of sc-watch-tool's crates of the same names
(`scw-vision/src/signal`, `cv/warp.rs` and `pixel/` as in sc-watch-tool's
branch `claude/serene-faraday-fe9779`, where IRIS 2.3's mining was ported),
kept file for file, so a fix made there can be carried here by diffing the
two. Left out: the name readers (`iris`, `names`, `pipeline`, and of `pixel`
all but the network code the mining networks share), IRIS 2.2's digit
reader, the saved-frame source, and the tests that need sc-watch's own
fixtures. One deliberate difference, worth carrying back:
`scw-capture/src/x11.rs` grabs only the part asked for (`grab_region`); the
port grabs the whole window and cuts the part out, 15 MB a read.

Not IRIS, on purpose: the label stays `hold` seconds after the game drops
its number (0 for IRIS's way, gone with the number), and on a Linux desktop
whose screen capture sees the overlay's own window, the label is filled
over in what is read. On Windows the window is left out of captures, as
IRIS's is.

## Tests

`cargo test --workspace` runs a clip of the signal box (found, followed at 60
frames a second, its value changed, gone, found again) through the tracker
and checks every frame's capture area, look and lock against what IRIS
2.3's own C# did with it (`crates/scw-vision/tests/signal_track.rs`); also
Windows HDR conversion, key parsing, and the program's own settings, field
of view, label placement and run. sc-watch-tool holds each part of the
reader to IRIS on many more pictures (`tests/signal_golden.rs` and PORT.md
there).

## Licence

GPL-3.0-or-later (`LICENSE`), as IRIS and sc-watch. The download's
`licenses/third-party.html` lists every library it is built from.
