# BudsBar for coding agents

A widget with the headphone battery on the Windows 11 taskbar. Rust 2024 and the Windows API, one exe, no installer.

## Commands

```powershell
cargo fmt
cargo clippy --all-targets          # must print no warnings
cargo test --lib                    # a second or two; tests marked `ignored` need Bluetooth or the network
cargo run --example snapshot -- <folder> [en|ru|...]    # every state of the interface as PNG files
cargo run --example looks -- <folder> [name]            # drawn models on a sheet, large and as on the taskbar
cargo run --release --example looks                     # docs/headphones.md in three languages and its pictures
cargo run --example demo -- "Galaxy Buds2 Pro" 82 81 worn   # the real program with fake headphones
./build.ps1                         # tests and dist\BudsBar.exe
bash docs/shoot.sh                  # all pictures and videos again; Git Bash, ffmpeg and Edge
bash promo/ad/render.sh             # the vertical ad, dist/promotion/video/ad.mp4; also Node
```

If cargo says `target tuple in channel name`, the toolchain is not installed yet. `build.ps1` installs it, or do it by hand:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnullvm --profile minimal --component clippy,rustfmt
```

Visual Studio and the Windows SDK are not needed.

## Where things are

| File | What it does |
| --- | --- |
| `src/app.rs` | Windows, the message loop, input, when to draw |
| `src/view.rs` | Turns the state into what is shown: texts, colors, the bar. No Windows API |
| `src/ui.rs` | Lays out and draws the widget and the pages |
| `src/catalog.rs` | Names of the drawn models for `docs/headphones.md`. Not in the exe |
| `src/forecast.rs` | Learns the drain and tells the time left. No Windows API |
| `src/refill.rs` | Learns how fast they charge and tells the charge in the closed case. No Windows API |
| `src/wear.rs` | Remembers the battery life of every month. No Windows API |
| `src/link.rs` | Finds the headphones and chooses where to read the charge from |
| `src/sources/` | Samsung, Apple, Fast Pair and Windows: each only parses its own data |
| `src/lang/` | Texts, one file per language |
| `src/settings.rs` | `%APPDATA%\BudsBar\BudsBar.ini` |
| `src/lib.rs` | `PROGRAM`: where updates come from. Only builds of `build.ps1` update themselves |
| [barkit](https://github.com/megatocha/barkit) | A library shared with QuickBar, in a repository of its own: the canvas, the themes, the animations, the taskbar and the room left on it, the start with Windows, updates, events of the Bluetooth adapter, connected devices and their charge, the pictures of headphones and their cases (`headphones.rs`, `headphones/looks.rs`), the names of models with their picture and battery life (`headphones/models.rs`), the only instance, the settings file. What both programs need goes there and not into both |

## Rules

- **Stay light.** The exe is under 1 MB, the process takes about 4 MB of its own memory and no processor time while nothing changes. No new dependencies, no timers that poll, no redrawing of what hasn't changed. If a change adds memory or size, write how much in the pull request.
- **Never send anything to the headphones** and never add network requests. The only ones are in `update` of barkit, and [PRIVACY.md](PRIVACY.md) promises that.
- **Texts live only in `src/lang`.** A new line goes into every language file: the compiler finds the missing ones, and `every_language_fits` checks that they fit. The tone is formal and neutral: no familiar address ("ты", "du", "tú"), no colloquial words, no jokes. Say in the pull request which translations a machine made.
- **Keep logic apart from Windows.** What can be tested without a window goes to `view.rs`, `forecast.rs` or a source, with a test next to it.
- **Look at what you changed.** After any change in the interface run `snapshot` and open the pictures: light, dark and high contrast, and a long language such as German.
- **Pictures and videos show the program as it is now.** Once a change in the interface is ready, run `docs/shoot.sh`, open what it made and commit it together with the change: the video and the pictures in every README, the promo sheets, the social preview. If something new is not seen in the film, propose a scene for `examples/film.rs`. If you can't run it, say so in the pull request.
- **A picture of a model follows photos of the real one**, from several sides, and has no logos. Draw it in `src/headphones/looks.rs` of barkit, give it to the names in `src/headphones/models.rs` there and list it here in `src/catalog.rs`: tests check that it fills its cell, and that the list promises only what is shown. Look at it on the sheet of `looks`, on the taskbar scale too; `examples/looks.py` of barkit makes the same sheet on a Mac or Linux. Until barkit is pushed, build with `--config "patch.'https://github.com/megatocha/barkit'.barkit.path='../barkit'"`. The name of a look is in the settings of users, so don't rename it. When the number of models changes, correct it in the READMEs.
- **Don't guess protocols.** A new offset or message needs a source or a recorded frame. Without real headphones write "not tested on a real pair".
- **No personal data** in tests, logs and issues: no Bluetooth addresses, no serial numbers, no device names with people's names, no paths with a user name.
- Comments explain why, not what. English, short sentences. No `unwrap` on anything that comes from outside: the program must survive garbage from the radio and a broken settings file.
- One change per pull request. A commit starts with a verb: `Add`, `Fix`, `Draw`. If users will notice it, add a line to `CHANGELOG.md` under "Unreleased".
- Don't change the version, don't make tags or releases: maintainers do that. If a maintainer asks you for a release, follow [docs/publishing.ru.md](docs/publishing.ru.md) from the first step.

## Before you say it is done

1. `cargo fmt`, `cargo clippy --all-targets` and `cargo test --lib` are clean.
2. The pictures or the demo show what you meant, and `docs/shoot.sh` has updated the ones in the repository.
3. You told what you did not check.
