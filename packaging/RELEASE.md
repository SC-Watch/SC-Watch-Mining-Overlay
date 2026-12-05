IRIS's mining overlay on its own. Scan a rock in Star Citizen and a label just under the scanner's signal - the number above the compass - says what it is, e.g. **Quantainium 2x**, in a click-through window over the game. Nothing else runs: no name reading, no lookups, no web page.

## Download

- **Windows:** `sc-mining-overlay-…-windows-x86_64.zip`
- **Linux:** `sc-mining-overlay-…-linux-x86_64.tar.gz` (Bazzite and other immutable systems included)

Unpack it anywhere and run `sc-mining-overlay` - nothing to install. Run the game in a window or borderless, not exclusive fullscreen. A console window says what it is doing; close it, or press Ctrl+C in it, to stop.

Windows may warn about an unrecognised publisher, because the build is not code-signed: choose *More info*, then *Run anyway*.

On a Linux Wayland desktop the first start asks which screen to share: pick the game's and let it remember. The label is drawn over the game on KDE Plasma, Sway and Hyprland; GNOME has no overlay layer, so there it is written in the console.

## Settings

The first start writes `data/settings.txt` beside the program, each setting explained: a pause key (`f8`, `rctrl+f8`, or a joystick button like `joy0.b12`), how long a label stays after the game drops its number, the label's size, the monitor, and HDR. `data/mining.txt` is IRIS's table of rocks; edits are read again within a second. `sc-mining-overlay --help` lists the command-line options.

## Light

It reads a small band of the screen - 204x180 at 2560x1440 - four times a second while it looks for a signal, and nothing else: a 1 MB program on Windows, about 15 MB of memory.

## Credits

The mining reader, its digit shapes and the table of rocks are [IRIS](https://github.com/Niteb1rd/IRIS)'s, by Niteb1rd (GPL-3.0), ported to Rust in [sc-watch](https://github.com/SC-Watch/sc-watch-tool); IRIS's mining code is the same in 2.1.0 and 2.2.0. sc-mining-overlay is GPL-3.0 too; `licenses/` in the download lists everything it is built from.
