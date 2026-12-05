# SC-Watch Mining Overlay

IRIS's mining overlay on its own, in Rust. Scan a rock in Star Citizen and a
label just under the scanner's signal - the number above the compass - says
what it is ("Quantainium 2x"), in a click-through window over the game.
Nothing else runs: no name reading, no RSI lookups, no web page.

It is the mining part of [sc-watch](https://github.com/SC-Watch/sc-watch-tool)'s
Rust port (branch `rust-port`), made as small as it can be:

- **Light.** At 2560x1440 it reads a 204x180 band of the screen four times
  a second while it looks for a signal (faster once it has one), and nothing
  else: about 10% of one core on a cloud test machine, 15 MB of memory, a
  3 MB program.
- **IRIS's reader, exactly.** The signal reader, the steadying of reads over
  frames, the label's layout, the digit shapes and the table of rocks are
  IRIS's ([github.com/Niteb1rd/IRIS](https://github.com/Niteb1rd/IRIS),
  GPL-3.0), ported from its C# and held to IRIS's own answers. IRIS's mining
  code is unchanged from 2.1.0 to 2.2.0, so this is IRIS 2.2's.
- **Windows and Linux.** Windows: Desktop Duplication, with Windows HDR
  read and converted. Linux: the Wayland screen-cast portal over PipeWire, or
  X11; the label on the desktop's overlay layer (KDE Plasma, Sway, Hyprland)
  or as an X11 window.

## Use it

Download the zip (Windows) or tar.gz (Linux) from a release or from a CI
run's artifacts, unpack it anywhere, run `sc-mining-overlay`. Its
[README](packaging/README.txt) says the rest: settings in
`data/settings.txt` (a pause key, how long a label stays, its size, the
monitor), the rock table in `data/mining.txt`, `--help` for the options.

## Build

```
cargo build --release -p sc-mining-overlay
cargo test --workspace
```

Rust 1.88 or later. No system libraries: everything on Linux is loaded at
run time (PipeWire) or spoken directly (Wayland, X11, D-Bus).

## Layout

```
crates/sc-mining-overlay   the program: settings, the capture -> read -> draw loop, the pause key
crates/scw-vision          the image type, the OpenCV functions the reader needs, IRIS's mining reader
crates/scw-capture         the screen: Windows Desktop Duplication (8-bit or HDR), Linux portal or X11
crates/scw-overlay         the label drawn, and the click-through window (Windows, Wayland, X11)
crates/scw-input           the pause key: keys, joystick buttons, combinations
models/                    IRIS's digit shapes and table of rocks, built in
packaging/                 the download's script and README
```

`crates/scw-*` are trimmed copies of sc-watch-tool's crates of the same names
(at `rust-port` 8afaea3), kept file for file, so a fix made there can be
carried here by diffing the two. Left out: the name readers (`iris`, `pixel`,
`names`, `pipeline`), the saved-frame source, and the tests that need
sc-watch's own fixtures or real frames. Two deliberate differences, both
improvements worth carrying back:

- `scw-capture/src/x11.rs` grabs only the band asked for (`grab_region`); the
  port grabs the whole window and cuts the band out, 15 MB a read.
- `scw-vision/src/mining/reader.rs`'s pin search (the fallback that runs on
  every read while there is no signal, and most of a read's time) sums a row
  of positions at a time, with AVX2 where the processor has it: the same sums
  to the bit (`correlate_tests`), about twice as fast.

## Tests

`cargo test --workspace` checks the mining reader against IRIS's own answers
on synthetic cases (`crates/scw-vision/tests/mining_units.rs`), the float
resizes against OpenCV's, Windows HDR conversion, key parsing, and the
program's own settings and run. With `SCW_PARITY_DATA` set to sc-watch's
parity folder, `tests/mining_frames.rs` reads real frames of the scanner as
IRIS does (PORT.md in sc-watch-tool describes that data).

## Licence

GPL-3.0-or-later (`LICENSE`), as IRIS and sc-watch. The download's
`licenses/third-party.html` lists every library it is built from.
