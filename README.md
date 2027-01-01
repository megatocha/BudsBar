<p align="center"><img src="assets/logo.png" width="96" alt=""></p>

<h1 align="center">BudsBar <a href="https://github.com/megatocha"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/leafen/title-dark.svg"><img align="right" src=".github/leafen/title-light.svg" width="20%" alt="leafen.eu" title="leafen.eu"></picture></a><picture><img align="left" src=".github/leafen/gap.svg" width="20%" alt=""></picture></h1>

<p align="center">Headphone battery on the Windows 11 taskbar: percent and the time left.</p>

<p align="center">
  <a href="https://github.com/megatocha/BudsBar/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/v/release/megatocha/BudsBar?label=version&style=for-the-badge&color=268043&labelColor=262b33&logo=github&logoColor=white"><img src="https://img.shields.io/github/v/release/megatocha/BudsBar?label=version&style=for-the-badge&color=268043&labelColor=e6e9ed&logo=github&logoColor=1f2328" height="28" alt="Latest version"></picture></a>
  <a href="https://github.com/megatocha/BudsBar/actions/workflows/ci.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/actions/workflow/status/megatocha/BudsBar/ci.yml?branch=main&label=tests&style=for-the-badge&color=268043&labelColor=262b33&logo=githubactions&logoColor=white"><img src="https://img.shields.io/github/actions/workflow/status/megatocha/BudsBar/ci.yml?branch=main&label=tests&style=for-the-badge&color=268043&labelColor=e6e9ed&logo=githubactions&logoColor=1f2328" height="28" alt="Tests"></picture></a>
  <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/license-MIT-268043?style=for-the-badge&color=268043&labelColor=262b33&logo=opensourceinitiative&logoColor=white"><img src="https://img.shields.io/badge/license-MIT-268043?style=for-the-badge&color=268043&labelColor=e6e9ed&logo=opensourceinitiative&logoColor=1f2328" height="28" alt="MIT license"></picture></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://skillicons.dev/icons?i=rust%2Cwindows%2Cpowershell%2Cgithubactions&theme=dark">
    <img src="https://skillicons.dev/icons?i=rust,windows,powershell,githubactions&theme=light" height="40" alt="Built with Rust, the Windows API, PowerShell and GitHub Actions">
  </picture>
</p>

<p align="center"><b>English</b> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a></p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/images/en/hero-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/en/hero-light.png">
    <img src="docs/images/en/film.webp" width="495" alt="A walk through BudsBar: the window over the widget, the battery chart, the settings, languages, the charge going down, charging in the case, the light theme and other headphones">
  </picture>
</p>

<h3 align="center"><a href="https://github.com/megatocha/BudsBar/releases/latest/download/BudsBar.exe">Download BudsBar.exe</a></h3>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.8 MB</h3>one file,<br>nothing to install</td>
    <td align="center" width="25%"><h3>4 MB</h3>of memory<br>while it runs</td>
    <td align="center" width="25%"><h3>0%</h3>of the processor<br>while nothing changes</td>
    <td align="center" width="25%"><h3>0</h3>accounts, ads<br>and telemetry</td>
  </tr>
</table>

<sub>Measured on Windows 11 24H2 with version 0.5.0: private memory of the process, and its processor time over 45 seconds with nothing going on. When any window opens or closes, BudsBar looks for free room on the taskbar, that takes about 10 ms of one core. How it stays small is described [below](#why-it-is-small).</sub>

## What it shows

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/en/states-dark.png">
    <img src="docs/images/en/states-light.png" alt="Six looks of the widget: time left, both earbuds, over-ear headphones, games, low charge, charging">
  </picture>
</p>

- The widget stands on the taskbar, next to the clock or on the left. A left click opens the window, a right click opens the settings.
- The window has the time left, the charge of both earbuds and the case, and a bar where every part is an hour.
- Instead of time it can count games, episodes, videos, podcasts, chapters, workouts or trips. You set how long one of them lasts.
- The widget shows the charge of one earbud or of both, and the second line can be turned off.
- Half an hour before the end, or whenever you choose, the widget turns red and a short sound plays. Nothing pops up over a full-screen game.
- The chart shows how many minutes every ten percent lasts, for the left and the right earbud separately. A worn battery loses its last percents several times faster, and here it is visible.
- While they charge in the closed case, the widget shows about how much they have by now, and the window shows it for each earbud and tells when both will be full. BudsBar learns the speed from your headphones.
- After two months the chart also tells how the battery life has changed.
- 13 languages, light, dark and high-contrast themes, any scale, taskbar at any edge of the screen.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/en/windows-dark.png">
    <img src="docs/images/en/windows-light.png" alt="The battery chart, the settings and the window that counts episodes">
  </picture>
</p>

## Every model has its own picture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/headphones/all-dark.png">
    <img src="docs/images/headphones/all-light.png" width="840" alt="12 of the models BudsBar draws, from AirPods Pro 3 to Marshall Major V">
  </picture>
</p>

BudsBar draws your own headphones and their case, not just some earbuds. The pictures are made by hand after photos of the real models. [Find yours in the list of 155](docs/headphones.md). If it isn't there, [send photos](CONTRIBUTING.md#a-picture-of-your-headphones), and it will be added.

## Which headphones work

| Headphones | What is visible | Where from |
| --- | --- | --- |
| Galaxy Buds, every model since 2019 | Left, right and case, to one percent | Samsung's own channel |
| AirPods, AirPods Pro, AirPods Max, Beats Solo3, Beats Fit Pro | Left, right and case, in steps of 10% | Their Bluetooth advertisements |
| Models with Google Fast Pair: some of Pixel Buds, Sony, JBL, Nothing, OnePlus, Soundcore and others | Left, right and case | Google's open protocol |
| Others with Bluetooth and a microphone | One percentage for everything | Windows |

So far only Galaxy Buds2 Pro have been tested on a real pair. The rest follow the descriptions of their protocols. If you have another model, [tell how it went](https://github.com/megatocha/BudsBar/issues/new?template=headphones.yml), both when it works and when it doesn't.

Headsets with a 2.4 GHz USB receiver are not supported: every brand has a protocol of its own.

## Install

1. Download [BudsBar.exe](https://github.com/megatocha/BudsBar/releases/latest/download/BudsBar.exe) and put it into any folder you can write to.
2. Run it. The widget appears when the headphones are connected.
3. Turn on "Start with Windows" in the settings if you want it to start by itself.

### Is it safe

The exe has no code signing certificate, so Windows may show "Windows protected your PC": press "More info" and "Run anyway". You don't have to take my word for what is inside:

- GitHub builds every release from the code in this repository, not my computer. The [log of each build](https://github.com/megatocha/BudsBar/actions/workflows/release.yml) is open.
- GitHub signs where the file came from. Check it with [GitHub CLI](https://cli.github.com): `gh attestation verify BudsBar.exe --repo megatocha/BudsBar`
- The SHA-256 is in the description of every release. Compare it with `Get-FileHash BudsBar.exe`
- Since version 0.6.0 you can build the same file yourself, byte for byte: get the code of the release, run `./build.ps1` and compare the SHA-256. The version of Rust has to be the one in the description of the release.
- Some antivirus engines may report the program as a trojan. These are false positives. Microsoft Defender detected earlier versions as `Wacatac` with the suffix `!ml`, which denotes a machine learning verdict rather than a known virus. Microsoft has reviewed version 0.7.4 and removed the detection. Later versions may be detected again. Every release is scanned on VirusTotal, and the result is available in the [release log](https://github.com/megatocha/BudsBar/actions/workflows/release.yml). If Defender has removed the file, this is the most likely reason.
- It doesn't ask for administrator rights and doesn't inject anything into other programs.

### Scoop

With [Scoop](https://scoop.sh), which also takes care of updates:

    scoop bucket add budsbar https://github.com/megatocha/BudsBar
    scoop install budsbar/budsbar

It needs Windows 11 on a 64-bit x86 processor. On ARM it should run through emulation, but nobody has checked.

To remove it, turn off "Start with Windows", quit the program from the settings and delete the exe together with the folder `%APPDATA%\BudsBar`.

### Updates

BudsBar asks GitHub about a new version every four hours, checks the SHA-256 of the file, replaces itself and restarts when no full-screen game is running and its window is closed. "Update automatically" in the settings turns this off. A click on the version there looks for a new one at once.

## Privacy

The only thing BudsBar ever sends is a request to GitHub about a new version. With updates turned off it uses the network only when you click the version in the settings. It also sends nothing to the headphones, it only listens to what they report by themselves, and it doesn't take them away from your phone.

The settings and the learned drain are in `%APPDATA%\BudsBar\BudsBar.ini`. More in [PRIVACY.md](PRIVACY.md).

## How the time is counted

The drain is measured separately for each earbud and for every ten percent of the charge, because a battery doesn't go down evenly. Until a part has been measured, the forecast takes the same part of the other earbud, then the average speed, then the battery life from the specs, and says "about". It also watches how today differs from the usual: a call drains faster than music.

You can check the forecast on your own headphones, see [CONTRIBUTING.md](CONTRIBUTING.md#checking-the-forecast).

## Why it is small

- No Electron, no browser, no .NET. It is Rust and the Windows API, and the only dependency is Microsoft's `windows` crate.
- It draws by itself. Direct2D was removed because it brings Direct3D with a thread pool: that alone was 12 MB of memory.
- It sleeps until something happens. Galaxy Buds and Fast Pair models report changes by themselves, the rest are checked once or twice a minute. Only what has changed is drawn again.
- It is a regular child window of the taskbar. Nothing gets injected into Explorer.

## Build

You need [rustup](https://rustup.rs) and nothing else: no Visual Studio, no Windows SDK. The script installs the toolchain, runs the tests and puts the program into `dist`.

    ./build.ps1

You can try the program without headphones:

    cargo run --example demo -- "Galaxy Buds2 Pro" 82 81 worn

## Contributing

Pull requests are welcome, small ones too. Good places to start: check a translation (all of them except Russian were made by AI), try your headphones, or take an [open issue](https://github.com/megatocha/BudsBar/issues). [CONTRIBUTING.md](CONTRIBUTING.md) explains how things work here, [AGENTS.md](AGENTS.md) does the same for coding agents.

## License <a href="https://github.com/megatocha"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/leafen/line-dark.svg"><img align="right" src=".github/leafen/line-light.svg" height="38" alt="leafen.eu" title="leafen.eu"></picture></a>

[MIT](LICENSE). Galaxy Buds, AirPods, Beats, Fast Pair and other names belong to their owners. BudsBar is not affiliated with them.
