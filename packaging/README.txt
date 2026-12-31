sc-mining-overlay
=================
(@COMMIT@)

IRIS 2.4's mining overlay on its own. Scan a rock in Star Citizen and a
label just under the scanner's signal says what it is, e.g.
"Quantainium 2x", following the signal as your head turns. Nothing else runs:
no name reading, no lookups, no web page. Nothing to install: this folder
is the whole program.

HOW TO RUN

  Run the game in a window or borderless (not exclusive fullscreen), then
  double-click sc-mining-overlay (sc-mining-overlay.exe on Windows). A
  console window opens and says what it is doing; close it, or press
  Ctrl+C in it, to stop. Each new label is also written there.

  Windows may warn about an unrecognised publisher: the build is not
  code-signed. Choose "More info", then "Run anyway".

  Linux, on a Wayland desktop (KDE Plasma's default): the first time, the
  desktop asks which screen to share - pick the one the game is on, and
  let it remember the choice. On KDE Plasma (and Sway, Hyprland) the label
  is drawn over the game; on GNOME, which has no overlay layer, labels are
  written in the console only.

SETTINGS

  The first run writes data/settings.txt beside the program. Open it in a
  text editor; each setting says what it does:

    key      a key that pauses the overlay and carries it on - f8,
             rctrl+f8, or a joystick button such as joy0.b12 (empty: none)
    hold     seconds a label stays after the game drops its number (10)
    size     the label's letters, % of the signal's digit height
             (100-200, 150)
    cpu      how hard it works once it has a signal, as IRIS's CPU
             usage: normal follows it 40 times a second and reads its
             number 20 times; high 60 and 30; ultra 90 and 40 (normal)
    boundary_top, boundary_bottom, boundary_width
             where it looks for the signal, in pixels of a 1440-line
             screen (IRIS's tracking boundary: 400 to 600 down, 440 wide)
    fov      the game's field of view: 'auto' reads it from the game's
             attributes.xml, as IRIS does; or degrees
    game_folder  the game's folder (the one with Bin64 and user in it),
             if it is not in the launcher's default folder. Without it
             the label is tilted as at a field of view of 70
    monitor  which monitor the game is on, from 1
    hdr      Windows: 'auto' reads the HDR picture when Windows HDR is on

  Save it and start the overlay again. Each can also be given once on the
  command line: sc-mining-overlay --key f8 --size 200. --help lists the
  options; --list-inputs names your joysticks' buttons.

  From 0.2: 'rate' is gone - 'cpu' takes its place (a rate line left in
  the file is reported and ignored), and 0.2's default boundary_width,
  300, is read as IRIS 2.4's 440. And the game's folder is no longer
  found from the running game: the overlay only reads the screen and
  never looks at the game's process. If the game is not in the
  launcher's default folder, set game_folder.

  Linux: keyboard keys need your user in the 'input' group (joystick
  buttons work as they are). sc-mining-overlay --setup-keys sets that up -
  the desktop asks for your password - then log out and back in.

THE ROCKS

  data/mining.txt is IRIS's table of signals, and the rocks of Nyx I: base
  signal, name, and how many rocks make each total. Edit it and the overlay
  reads it again within a second. Delete it to get the built-in table back.

  The rocks of Nyx I show about half the usual signal, so two of them can
  show what one shows elsewhere: "Copper 1x / 2x" is one copper rock, or
  two on Nyx I.

ON ANOTHER SCREEN

  While it runs, the overlay writes the number it reads to a small file,
  sc-watch/scan.json in your session's own folder ($XDG_RUNTIME_DIR; on
  Windows the temporary folder). SC Watch MFD 0.7.0 or later
  (github.com/SC-Watch/sc-watch-mfd) reads it there and shows what is in
  the rock on its MINING page. Nothing is sent anywhere.

  While SC Watch MFD 0.10.0 or later runs and you sit in a mining ship, the
  overlay also reads the mining HUD's RESULTS panel (the rock's name, mass,
  resistance and instability) and the laser and modules the HUD names, and
  writes them there too, so the MFD can say by itself whether your laser
  breaks the rock. Without the MFD it doesn't. There is nothing to set. It
  was tried in the Golem and the MOLE; in other ships the MFD may still need
  the numbers typed in.

WHERE IT COMES FROM

  The mining reader is IRIS 2.4's (github.com/Niteb1rd/IRIS, by Niteb1rd,
  GPL-3.0) - its two networks, its tracking and its label - ported to Rust
  in sc-watch (github.com/SC-Watch/sc-watch-tool). licenses/ lists
  everything it is built from. sc-mining-overlay is GPL-3.0 too:
  LICENSE.txt.
