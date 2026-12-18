IRIS 2.3's mining overlay on its own. Scan a rock in Star Citizen and a label just under the scanner's signal box says what it is, e.g. **Quantainium 2x**, following the box as your head turns and tilted as the HUD tilts it, in a click-through window over the game. Nothing else runs: no name reading, no lookups, no web page.

## Download

- **Windows:** `sc-mining-overlay-v0.2.0-windows-x86_64.zip`
- **Linux:** `sc-mining-overlay-v0.2.0-linux-x86_64.tar.gz` (Bazzite and other immutable systems included; glibc 2.39 or newer, as on Ubuntu 24.04 and Fedora 40 on)

Unpack it anywhere and run `sc-mining-overlay` - nothing to install. Run the game in a window or borderless, not exclusive fullscreen. A console window says what it is doing; close it, or press Ctrl+C in it, to stop.

Windows may warn about an unrecognised publisher, because the build is not code-signed: choose *More info*, then *Run anyway*.

On a Linux Wayland desktop the first start asks which screen to share: pick the game's and let it remember. The label is drawn over the game on KDE Plasma, Sway and Hyprland; GNOME has no overlay layer, so there it is written in the console.

Or let [SC All-In-One](https://github.com/SC-Watch/SC-All-In-One-Tool) do it: turn on the Mining overlay under its Settings, Modules, and it downloads, updates, starts and stops the overlay from its own tab. It also keeps the overlay closed while [sc-watch](https://github.com/SC-Watch/sc-watch-tool) runs, which has the same overlay built in (its *Mining* setting).

## Settings

The first start writes `data/settings.txt` beside the program, each setting explained: a pause key (`f8`, `rctrl+f8`, or a joystick button like `joy0.b12`), how long a label stays after the game drops its number, the label's size, how often a followed box is read, IRIS's tracking boundary, the game's field of view (read from the game by default), the monitor, and HDR. `data/mining.txt` is IRIS's table of rocks; edits are read again within a second. `sc-mining-overlay --help` lists the command-line options.

## Light

It looks for the signal in a 300x200 part of the middle of the screen eight times a second, and once it has a box reads a window round it 60 times a second (the `rate` setting), and nothing else: under 2% of one core while it looks, about 20% while it follows a box.

## Credits

The mining reader - IRIS 2.3's two networks, its tracking and its label - and the table of rocks are [IRIS](https://github.com/Niteb1rd/IRIS)'s, by Niteb1rd (GPL-3.0), ported to Rust in [sc-watch](https://github.com/SC-Watch/sc-watch-tool). sc-mining-overlay is GPL-3.0 too; `licenses/` in the download lists everything it is built from.
