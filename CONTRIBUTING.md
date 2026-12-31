# Contributing

Pull requests, bug reports and questions are welcome, in English, Russian or Ukrainian. For a small fix just open a pull request. For something large open an issue first, so that you don't spend an evening on what won't fit.

BudsBar does one thing: it tells whether the headphones will last. It has to stay small, so an idea that brings a dependency, a background service or a new window will most likely get a "no".

## Start

1. Install [rustup](https://rustup.rs) and the toolchain. Visual Studio and the Windows SDK are not needed.

       rustup toolchain install stable-x86_64-pc-windows-gnullvm --profile minimal --component clippy,rustfmt

2. Run the program with fake headphones:

       cargo run --example demo -- "Galaxy Buds2 Pro" 82 81 worn
       cargo run --example demo -- WH-1000XM5 64

3. Before a pull request run `cargo fmt`, `cargo clippy --all-targets` and `cargo test --lib`. GitHub checks the same.

[AGENTS.md](AGENTS.md) has a map of the code and the rules it follows. They are the same for people and for agents.

## Translations

The Russian texts are checked by a native speaker. The other languages were translated by AI and wait for somebody who speaks them. Texts are in `src/lang`, one file per language.

To fix one, edit the file. To add one, copy `en.rs`, translate it and list it in `src/lang/mod.rs`. `cargo test --lib lang` checks the placeholders and `cargo test --lib every_language_fits` checks that nothing gets cut off. To see how it looks:

    cargo run --example snapshot -- pictures de

## Headphones

If your model works, say so [in an issue](https://github.com/megatocha/BudsBar/issues/new?template=headphones.yml): so far only Buds2 Pro have been tested. If it doesn't, attach the text from "Copy report" in the settings.

### A picture of your headphones

[docs/headphones.md](docs/headphones.md) lists the models that have a picture of their own. If yours is not there, or its picture doesn't look like it, [send photos](https://github.com/megatocha/BudsBar/issues/new?template=picture.yml) and it will be drawn and added. You don't need to draw or program anything.

What to write:

- the full name of the model with its generation, as on the box: "Soundcore Liberty 4 NC", not "Soundcore";
- the name Windows shows in Settings, Bluetooth & devices: BudsBar recognizes the model by it. If your own name is in it, leave that part out.

What to photograph:

| Earbuds | Over-ear headphones |
| --- | --- |
| The left one from the outside, the side others see when it is in the ear | From the front, standing or hanging, the way they look on a head |
| The left one from the inside, the side with the tip | The left cup from the outside |
| The left one from the front and from the back | From the side, so that the joint with the headband is seen |
| Both next to each other | Folded, if they fold |
| The case from the front, closed, and from above, open with the earbuds in it | The microphone, if it is on a boom |

How to photograph, so that the shape can be copied:

- one thing in a photo, sharp, and large enough to take most of the frame;
- the camera straight in front of it, not at an angle, from about half a meter with a 2× zoom: up close a phone makes the near parts too big;
- a plain background of another color: white paper under black headphones, something dark under white ones;
- daylight without direct sun and without flash, or glossy plastic turns into one bright spot;
- the original files, not screenshots and not pictures sent through a messenger, which makes them small.

Take the photos yourself, pictures from shops and reviews belong to somebody else. Look for a serial number before you send them: it is often printed inside the lid of the case or on the earbud, cover it with a piece of tape. The photos stay in the issue, only the drawing gets into the program.

To draw it yourself, clone [barkit](https://github.com/megatocha/barkit) next to BudsBar: the pictures are shared with other programs and live there. Add the shape to `src/headphones/looks.rs` and the name to `src/headphones/models.rs` of barkit, and the name to the list in `src/catalog.rs` of BudsBar. The pictures need a pull request in barkit, the list needs one here. This makes a sheet with your picture, large and as small as on the taskbar, and without the folder it updates the list in `docs`:

    cargo run --config "patch.'https://github.com/megatocha/barkit'.barkit.path='../barkit'" --example looks -- pictures liberty
    cargo run --config "patch.'https://github.com/megatocha/barkit'.barkit.path='../barkit'" --release --example looks

The program and its tests need Windows. To draw on a Mac or Linux, use the same sheet in Python 3, from the folder of barkit. It also compares your pictures with the ones before and checks that they fill the cell; GitHub runs the tests when you open a pull request:

    python3 examples/looks.py pictures liberty
    python3 examples/looks.py changes --before origin/main

No logos in the pictures, and say in the pull request which photos you drew from.

### The model itself

A model that is shown with a wrong battery life is one line in `src/headphones/models.rs` of barkit. A brand with its own protocol is a new file in `src/sources`: it takes bytes and returns `Status`, and it needs a test with a recorded frame. Remove serial numbers and addresses from it.

## Checking the forecast

1. Create an empty file `history.txt` in `%APPDATA%\BudsBar` and restart BudsBar. From now on it writes down every change of the charge. The file stays on your computer.
2. Use the headphones for a few days, better down to the last percents.
3. Compare what the forecast promised with what happened:

       cargo run --example accuracy

If you change `src/forecast.rs`, show this table before and after.

## Releases

Only maintainers make them, see [docs/publishing.ru.md](docs/publishing.ru.md) (in Russian).
