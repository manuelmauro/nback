# Dual-N-Back

A [Dual-N-Back] working-memory trainer written in [Rust] with the [Bevy] game
engine. It runs natively on desktop and in the browser: **[play it online]**,
or install it from there as an app on Android.

Each round shows a tile on a 3×3 grid and plays a spoken letter. Press the
matching button when the current cue repeats the one shown **N rounds
earlier** on any of up to four channels: position, color, shape and sound.

<p align="center">
  <img src="screenshots/menu.png" alt="Main menu" width="30%">
  <img src="screenshots/game.png" alt="A game in progress" width="30%">
  <img src="screenshots/progress.png" alt="Progress chart" width="30%">
</p>

More in [`screenshots/`](screenshots): the how-to-play steps, the pause
screen and the itch.io covers.

## Playing

- Pick the level (N) and the channels to train in the menu, then press
  **PLAY**. At least one channel is always enabled.
- A game has `20 + N²` rounds of 3 seconds. The first N rounds can't match
  and are not scored. About a quarter of the remaining rounds match on each
  channel.
- Your score is the F1 score of your answers over all enabled channels.
  After a game the level goes up at 80% or more and down at 50% or less
  (between 1 and 9).
- The last 50 games are listed in the menu.

### Controls

| Key            | Action                                   |
| -------------- | ---------------------------------------- |
| `A`            | Position match                           |
| `S`            | Color match                              |
| `D`            | Shape match                              |
| `F`            | Sound match                              |
| `Esc`          | Pause / resume                           |
| `Tab`, `Enter` | Move focus between buttons and press one |

Buttons can also be clicked or tapped.

### Saved data

Settings and scores are saved automatically:

- **Desktop:** an SQLite database `nback/nback.db` in the platform data
  directory (`~/.local/share` on Linux, `~/Library/Application Support` on
  macOS, `%APPDATA%` on Windows). An unreadable database is renamed to
  `nback.db.corrupt-<timestamp>` and a fresh one is created.
- **Browser:** the page's `localStorage`.
- **Android:** an SQLite database in the app's private storage.

Nothing leaves the device: the game has no accounts, ads or analytics and
makes no network requests. See the [privacy policy].

## Building

You need [rustup] (the pinned toolchain in `rust-toolchain.toml` is installed
automatically) and [just]. On Linux, Bevy also needs a few
[system libraries][bevy-linux].

```bash
just setup   # rustfmt, clippy, the wasm target, wasm-bindgen-cli, git hooks
just dev     # run a dev build (Bevy dynamically linked, dev only)
just release # run an optimized build
just web     # build the browser version into target/web and target/nback-web.zip
just web-serve # ... and serve it on http://localhost:8000
just ci      # format, lint (native + wasm), test and build
```

`just --list` shows all recipes. `cargo run` works too.

The game logs milestones (start, database location, screen changes, app
lifecycle, game results) at `info`; other crates only log warnings and
errors. `RUST_LOG` adds to that filter, e.g. per-round detail and storage
outcomes with `RUST_LOG=nback_app=debug just dev`, or wgpu's own logs with
`RUST_LOG=wgpu=info`. On Android the same logs go to logcat:
`adb logcat --pid=$(adb shell pidof dev.nutsandbolts.nback)`. On the iOS
simulator, launch with `SIMCTL_CHILD_RUST_LOG=nback_app=debug` and read the
unified log with `xcrun simctl spawn booted log stream --level debug
--predicate 'sender == "nback"'`: without `--level debug` (or `--debug
--info` for `log show`) Apple's log hides debug lines.

The browser version is an installable web app, deployed to [GitHub Pages][play it online]
on every push to `main` (`.github/workflows/pages.yaml`). Served over HTTPS
from its own origin, Chrome on Android offers **Install app** in its menu, and the game
then opens full screen from the home screen and starts offline from the last
copy it loaded. The shell lives in `wasm/` (`manifest.webmanifest`, `sw.js`
and `icons/`). Pages embedded in another site, such as itch.io's player, can't
be installed.

### Android

Building the APK needs the Android SDK and NDK (with `ANDROID_HOME` set), a
JDK 17+ and `cargo install cargo-ndk`. The game is built as a native library
(`android-release` profile) and packaged by the Gradle project in `android/`.

```bash
just android         # debug-signed APK in target/nback-debug.apk
just android-run     # ... installed and started on the connected device
just android-release # signed release APK and App Bundle (for Google Play) in
                     # target/nback-release.apk and target/nback-release.aab
```

`just android-release` signs with the keystore given by `ANDROID_KEYSTORE_PATH`,
`ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD`.
The release workflow (`.github/workflows/release.yaml`) builds both for every
`v*` tag and attaches them to the GitHub release, with the version taken from
the tag. It needs these repository secrets, and is skipped without them:

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | the keystore file, base64-encoded |
| `ANDROID_KEYSTORE_PASSWORD` | the keystore's password |
| `ANDROID_KEY_ALIAS` | the signing key's alias |
| `ANDROID_KEY_PASSWORD` | the signing key's password |

Keep the keystore safe: updates to an installed app must be signed with the
same key.

The Google Play listing (texts, icon, feature graphic, screenshots) is in
`fastlane/metadata/android/`, and [`fastlane/PLAY_STORE.md`](fastlane/PLAY_STORE.md)
lists the steps to publish it.

## Contributing

Bug reports and pull requests are welcome. `just setup` installs [lefthook]
hooks that run `just ci` before every commit and check that commit messages
follow [Conventional Commits] (`type(scope): description`).

The n-back rules live in `src/nback/` as plain Rust with unit tests; the
Bevy systems in `src/game/` only time rounds and present cues. The 3D scene
behind every screen (the floating board, stars, nebulae, bloom) is in
`src/space/`, and the UI's palette and animated widget skins in `src/theme.rs`.

## License

The code is available under the GPL-3.0 ([COPYING](COPYING)); see also
[LICENSE](LICENSE). The Rajdhani font is under the SIL Open Font License
([assets/fonts/Rajdhani-OFL.txt](assets/fonts/Rajdhani-OFL.txt)).

All sound is synthesized for the game, so it carries no third-party rights:
the spoken letters by [eSpeak NG] (`just letters`, `scripts/synth-letters.sh`)
and the soundtrack, "Drift", by the small synthesizer in `tools/soundtrack`
(`just soundtrack`). Press M to mute the music.

[Dual-N-Back]: https://en.wikipedia.org/wiki/N-back
[eSpeak NG]: https://github.com/espeak-ng/espeak-ng
[play it online]: https://manuelmauro.github.io/nback/
[privacy policy]: https://manuelmauro.github.io/nback/privacy.html
[Rust]: https://www.rust-lang.org/
[Bevy]: https://bevy.org/
[rustup]: https://rustup.rs/
[just]: https://just.systems/
[bevy-linux]: https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md
[lefthook]: https://lefthook.dev/
[Conventional Commits]: https://www.conventionalcommits.org/
