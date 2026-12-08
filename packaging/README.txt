sc-mining-overlay
=================
(@COMMIT@)

IRIS 2.3's mining overlay on its own. Scan a rock in Star Citizen and a
label just under the scanner's signal box says what it is, e.g.
"Quantainium 2x", following the box as your head turns. Nothing else runs:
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
    rate     reads a second once it has a box (60; 0 for every frame,
             30 for half the work)
    boundary_top, boundary_bottom, boundary_width
             where it looks for the box, in pixels of a 1440-line screen
             (IRIS's tracking boundary: 400 to 600 down, 300 wide)
    fov      the game's field of view: 'auto' reads it from the game's
             attributes.xml, as IRIS does; or degrees
    game_folder  the game's folder, if it is not found from the game
    monitor  which monitor the game is on, from 1
    hdr      Windows: 'auto' reads the HDR picture when Windows HDR is on

  Save it and start the overlay again. Each can also be given once on the
  command line: sc-mining-overlay --key f8 --size 200. --help lists the
  options; --list-inputs names your joysticks' buttons.

  Linux: keyboard keys need your user in the 'input' group (joystick
  buttons work as they are). sc-mining-overlay --setup-keys sets that up -
  the desktop asks for your password - then log out and back in.

THE ROCKS

  data/mining.txt is IRIS's table of signals: base signal, name, and how
  many rocks make each total. Edit it and the overlay reads it again within
  a second. Delete it to get the built-in table back.

WHERE IT COMES FROM

  The mining reader is IRIS 2.3's (github.com/Niteb1rd/IRIS, by Niteb1rd,
  GPL-3.0) - its two networks, its tracking and its label - ported to Rust
  in sc-watch (github.com/SC-Watch/sc-watch-tool). licenses/ lists
  everything it is built from. sc-mining-overlay is GPL-3.0 too:
  LICENSE.txt.
