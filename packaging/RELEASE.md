IRIS 2.4's mining overlay on its own. Scan a rock in Star Citizen and a label just under the scanner's signal says what it is, e.g. **Quantainium 2x**, following the signal as your head turns and tilted as the HUD tilts it, in a click-through window over the game. Nothing else runs: no name reading, no lookups, no web page.

## Download

- **Windows:** `sc-mining-overlay-v0.4.0-windows-x86_64.zip`
- **Linux:** `sc-mining-overlay-v0.4.0-linux-x86_64.tar.gz` (Bazzite and other immutable systems included; glibc 2.39 or newer, as on Ubuntu 24.04 and Fedora 40 on)

Unpack it anywhere and run `sc-mining-overlay` - nothing to install. Run the game in a window or borderless, not exclusive fullscreen. A console window says what it is doing; close it, or press Ctrl+C in it, to stop.

Windows may warn about an unrecognised publisher, because the build is not code-signed: choose *More info*, then *Run anyway*.

On a Linux Wayland desktop the first start asks which screen to share: pick the game's and let it remember. The label is drawn over the game on KDE Plasma, Sway and Hyprland; GNOME has no overlay layer, so there it is written in the console.

Or let [SC All-In-One](https://github.com/SC-Watch/SC-All-In-One-Tool) do it: turn on the Mining overlay under its Settings, Modules, and it downloads, updates, starts and stops the overlay from its own tab. It also keeps the overlay closed while [sc-watch](https://github.com/SC-Watch/sc-watch-tool) runs, which has the same overlay built in (its *Mining* setting).

## Settings

The first start writes `data/settings.txt` beside the program, each setting explained: a pause key (`f8`, `rctrl+f8`, or a joystick button like `joy0.b12`), how long a label stays after the game drops its number, the label's size, how hard it works once it has a signal (IRIS's CPU usage: `cpu = normal`, `high` or `ultra`), IRIS's tracking boundary, the game's field of view (read from the game's settings file by default), the monitor, and HDR. `data/mining.txt` is the table of rocks, IRIS's and those of Nyx I; edits are read again within a second. `sc-mining-overlay --help` lists the command-line options.

## Light

It looks for the signal in a 440x200 part of the middle of the screen eight times a second, and once it has one follows it 40 times a second and reads its number 20 times (at `cpu = normal`), and nothing else unless SC Watch MFD asks for the rock: about 5% of one core while it looks, about a quarter of one while it follows a signal.

## New in 0.4.0: "Can I break it" fills itself in

With [SC Watch MFD](https://github.com/SC-Watch/sc-watch-mfd) 0.10.0 or later running, the overlay also reads the mining HUD's RESULTS panel - the rock's name, mass, resistance and instability, and the game's own word for how hard it is - and the laser and modules the HUD names. The MFD's MINING page then works out by itself whether your laser breaks the rock. Nothing to type and nothing to set.

- **Only while the MFD asks.** The MFD asks while it runs and you sit in a mining ship. Otherwise the overlay does what it always did: the rock's name under the signal, and nothing else. Even the text models stay unloaded.
- **Tried in the Golem and the MOLE**, there in the pilot's seat and in a turret. The pilot's HUD of a MOLE names no laser, so the MFD takes the ones you set there. Other mining ships may draw their HUD differently. If yours isn't read, a full-size screenshot of it helps.
- **The download is bigger** by the text models it reads the panel with (PaddleOCR's PP-OCRv3, the ones SC Watch reads chat with).
- What it reads goes into the same small file on your computer as the scan number. Nothing is sent anywhere, and it still only looks at the screen, never at the game's process.

## New in 0.4.0: the rocks of Nyx I

The rocks on Nyx I, new in Star Citizen 5.0, show about half the usual signal: gold is 1,782 there and 3,585 anywhere else. The overlay had no name for them. Now it does, for all 14.

- Two rocks on Nyx I can show what one shows elsewhere. The label then says both: **Copper 1x / 2x** is one copper rock, or two on Nyx I.
- `data/mining.txt` gets the new rocks by itself, unless you edited it. Then the overlay says so in its console: delete the file to get the new table.

## New in 0.3.1: it tells SC Watch MFD what it reads

[SC Watch MFD](https://github.com/SC-Watch/sc-watch-mfd) 0.7.0 has a MINING page that says what is in a rock, where such rocks are and whether your laser breaks it. While the overlay runs, that page now gets the scan number by itself. The overlay writes it to a small file on your computer, `sc-watch/scan.json` in your session's own folder (`$XDG_RUNTIME_DIR` on Linux, the temporary folder on Windows): the number, the time and the program's name, nothing else. Nothing is sent anywhere, and there is nothing to set.

## New in 0.3.0: IRIS 2.4's reader

IRIS 2.4 reads the signal from the map pin in front of its number, with two new networks, and freezes the label in place for a moment when the number is lost instead of letting it jump. The `rate` setting is gone: `cpu` (normal, high or ultra, as IRIS's CPU usage) takes its place, and a `rate` line left in settings.txt is reported and ignored. IRIS 2.4 looks 440 pixels wide for the signal: 0.2's default, `boundary_width = 300`, is read as 440, and a width you chose yourself is kept.

## New in 0.3.0: it never looks at the game's process

0.2 found the game's folder by asking Windows where the running `StarCitizen.exe` is, as IRIS does (on Linux, from the Wine process). That is gone: the overlay only reads the screen, and the game's settings file for the field of view. It looks for that file in the launcher's default folders. **If your game is installed elsewhere, set `game_folder` in settings.txt** (or `fov` in degrees); without either, the label is tilted as at 70 degrees.

## Credits

The mining reader - IRIS 2.4's two networks, its tracking and its label - and the table of rocks are [IRIS](https://github.com/Niteb1rd/IRIS)'s, by Niteb1rd (GPL-3.0), ported to Rust in [sc-watch](https://github.com/SC-Watch/sc-watch-tool). The RESULTS panel is read with [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR)'s PP-OCRv3 (Apache-2.0). sc-mining-overlay is GPL-3.0 too; `licenses/` in the download lists everything it is built from.
