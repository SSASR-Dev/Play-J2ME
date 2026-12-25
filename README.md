# SSASR-J2ME: Web & Native Ports

The J2ME version of SSASR, ported to Rust. It runs in your web browser, Windows or Linux PC and Android phone, fits
screens of any shape, and takes touch, keyboard and controllers. It also has the two tracks that only the smaller phones had.

This is an unofficial fan project. It is not made, sponsored, approved or supported by SEGA or Gameloft. SEGA and Sonic & SEGA
All-Stars Racing are trademarks of SEGA Corporation; the original game is © 2010 Gameloft.

## Building

The repository does not contain the original games, and nothing can be built without them. Put these two files into `orig/`;
`orig.sha256` has their checksums, which the build verifies:

- `SonicRacing_Samsung_GT_S8000_EN_IGP_EU_TS_128.jar`: the game itself
- `SonicRacing_1M_LG_KU990_EN_IGP_EU_TS_117.jar`: Tokyo-TO and Carnival Town

Then, with Python 3 (`pip install pillow numpy`) and [Rust](https://rustup.rs):

```sh
python3 build.py                # the program for this computer
python3 build.py web            # or [linux], [windows], [android], [all]
```

| Result | Needs besides |
|---|---|
| `dist/web/` for any web server; use HTTPS, or there are no controllers | `rustup target add wasm32-unknown-unknown` |
| `dist/linux/ssasr-j2me` | headers of ALSA and udev (Debian: `libasound2-dev libudev-dev`) |
| `dist/windows/ssasr-j2me.exe` | on Windows nothing; elsewhere `rustup target add x86_64-pc-windows-gnu`, `pip install cargo-zigbuild ziglang` |
| `dist/android/ssasr-j2me.apk` (Android 5 or newer) | Java 17, Android SDK with build-tools, a platform and an NDK; the three Rust targets named in `build.py` |

With cargo-zigbuild, the Linux program also runs on older systems (glibc 2.28). The APK is signed with Android's debug key unless
`KEYSTORE` and `KEYSTORE_PASSWORD` name another one.

**Everything in `build/` and `dist/` contains the pictures, tracks and music of the original game.** Git ignores both. Whoever
publishes a finished build publishes those too.

## Playing

| Action | Keyboard | Controller | Touch |
|---|---|---|---|
| Steer, choose | arrows, W A S D | stick, D-pad | arrows in the picture |
| Jump, OK | Space | A | jump button |
| Use item (hold: shoot backwards) | Enter, X, E | X, LB, RB | item box |
| Ring boost | Shift, Up, W, C | Y, RT | ring gauge |
| Brake | Down, S, Z | B, LT | the car |
| Pause, back | Esc, P | Start (B in menus) | pause button |

Sound, vibration, speed, sharp or smooth pixels and full screen are in the game's Options. F11 also switches the full screen on
Windows and Linux. Saved games are in `%APPDATA%\SSASR-J2ME` or `~/.local/share/SSASR-J2ME`.

At its first start on Linux the game adds itself to the application menu and puts a shortcut on the desktop. Deleted ones
stay deleted. Wayland desktops such as KDE Plasma take the icon of the window from the menu entry.

## Source

| Place | Content |
|---|---|
| `src/s8000/` | the game. It began as a translation of the decompiled Java, hence names like `um_a_64`; it is now the source. `hd.rs` has what the port adds, all of it behind `EXTRAS` |
| `src/rt/` | the parts of Java and the phone that the game uses |
| `src/front.rs`, `src/input.rs` | shared by all systems: timing, picture size, options, controls |
| `src/synth.rs`, `src/mixer.rs`, `src/scale.rs` | MIDI music, sound effects, enlarging the picture |
| `src/web.rs` + `web/`, `desktop/`, `android/` | one thin shell for each system |
| `data/` | makes `build/game.data` from the two JARs |
| `texts/EN.json` | all texts of the game, with the credits of the port. The game finds texts by number, so do not add or remove any |
| `assets/` | the SoundFont of OpenJDK that FreeJ2ME-Plus uses (GPL version 2 with Classpath exception) |

## Checking against the original

`tests/check.sh` plays the scripts in `tests/scripts` with the original classes from the JAR, with the port on this computer and with
the port in WebAssembly, and compares every picture. The additions are off for this. `python3 tests/midi.py` compares the music
with OpenJDK's. Both need Java 17; `check.sh` also needs Node.

## Differences from the phone

- 25 frames per second; the option `SPEED: PHONE` gives 12. The game measures time itself, so races are as fast.
- Tracks and cups have the order of the smaller version. The minimaps of the last two original tracks were mixed up and are right here.
- A press skips the logos. Texts name the controls that the player uses. The advertising is gone.
- Sound effects are the original recordings, made louder.
