# Changelog

Versions follow [Semantic Versioning](https://semver.org). What users will notice goes here, the rest is in the commits.

## Unreleased

## 0.7.4 - 2026-12-31

- 155 popular models have a picture of their own on the taskbar and in the window, and so do their cases: Galaxy Buds, AirPods, Beats, Sony, Pixel Buds, Nothing, JBL, Bose, Sennheiser, Marshall, Soundcore, Huawei, Shokz, gaming headsets and others. [The whole list](docs/headphones.md). They follow photos and have not been compared with the real headphones, except Galaxy Buds2 Pro.
- The common picture of earbuds with stems has changed: it now has a tip, and the stems stand closer to the middle.
- At the far end of a crowded taskbar the widget no longer covers the widgets of other programs, such as Barograph: it moves closer to the apps or gets shorter. When there is no room even for the icon, the icon still covers a part of the neighbor.

## 0.7.3 - 2026-12-30

- A click on the version in the settings looks for a new one, installs it and restarts BudsBar at once. It used to open the page with the releases.
- The window is drawn faster, and the picture is the same.
- When the charges of the earbuds are 20% or more apart, each one has its own color: a low left earbud no longer turns a right one with 70% red.

## 0.7.2 - 2026-12-29

- Microsoft Defender mistook version 0.7.1 for a trojan (`Wacatac.H!ml`, a guess of its machine learning) and could remove it. If BudsBar has disappeared, download it again and turn on "Start with Windows" once more. Defender on our computer lets this build through, but on VirusTotal the engine of Microsoft still flags it.
- Updates and the reading of Bluetooth devices now come from [barkit](https://github.com/megatocha/barkit), a library shared with QuickBar. They work the way they did.

## 0.7.1 - 2026-12-29

- The time left follows a change in the drain sooner, which matters most below half of the charge.
- One page of the window gives way to another calmly: they no longer show through each other, and the strip at the bottom no longer jumps.
- The way pages change has been checked on pictures and films, not yet in the live window.

## 0.7.0 - 2026-12-28

- When the widget of TwinkleBar stands on the same side of the taskbar, the widget settings have arrows that swap the two.
- A new charge or state no longer jumps into place: the fill and the color of the headphones move to it, the texts fade, the widget grows and shrinks smoothly.
- Buttons light up and fade smoothly and give way when pressed, the mark of a chosen setting slides to the new one, and the numbers of the chart change softly.
- Gray stripes no longer appear in the window when it has opened by itself and is clicked.
- The transitions between states have been checked with simulated headphones, not yet on a real pair.

## 0.6.2 - 2026-12-27

- In the closed case each earbud has its own estimated charge: its icon is filled to its own level, and the window shows both numbers in the title. The icons are green while they charge there.
- While the headphones charge, the widget shows their charge instead of the word "charging". If it is set to hide the charge, it shows the time until both are full.
- The charge in the closed case no longer goes missing when an earbud says that it is not charging right before the lid closes.
- The new look of the closed case has been checked on pictures, not yet on a real pair.

## 0.6.1 - 2026-12-27

- The volume of the low battery sound can be changed in the settings. The slider follows hearing, so every part of its way changes the loudness equally. Letting it go plays the sound.

## 0.6.0 - 2026-12-26

- The texts of the interface are formal now, in all 13 languages.
- While the headphones charge in the closed case, the widget and the window show about how much they have by now and when they will be full. BudsBar learns the speed from your headphones. This has not been tested on a real pair yet.
- The page with the chart tells how the battery life has changed over the months. The first comparison appears after two months.
- When Windows only tells one common charge, the forecast uses what was learned about each earbud. Before that it started from the specs.
- Anybody can build the same BudsBar.exe as in the release, byte for byte, and check it with the SHA-256.
- Technics EAH-AZ, Sennheiser Accentum True Wireless and Open, HyperX Cirro Buds Pro and Skullcandy Dime, Indy and Sesh Evo are drawn as earbuds, not as over-ear headphones, and the first forecast uses their own battery life. Skullcandy Crusher Evo has its own battery life too.
- A damaged message from Galaxy Buds or a Fast Pair model no longer stops the charge from updating.
- Less memory: about 4 MB instead of 5 after the first check for updates. The check runs in a process of its own for a moment, and closing the window gives back what drawing took.

## 0.5.0 - 2026-12-25

- The time left instead of the number of games: in the title, on the bar, where a piece is now an hour, and in the warning, which comes 30 minutes before the end or whenever you choose. Whoever has settings from an older version keeps counting in games.
- Not only games: count in episodes, videos, podcasts, chapters, workouts or trips. The list opens from the length of a game in the settings, and each of them remembers its own length.
- A page for the widget: the charge of one earbud, of both or none, and a place on the left of the taskbar.
- The window is as tall as its page and changes its height smoothly.
- The low battery signal is louder, higher and plays twice. The old one got lost in the sound of a game.

## 0.4.0 - 2026-12-25

The first public version.

- 13 interface languages. The language follows Windows until you choose another one.
- Updates by itself, with a switch in the settings. The version is next to their title.
- Takes a third of the memory it used to, and the window opens at once.
- The last 20% are forecast from what was measured on either earbud. Before that they were promised to last two to four times longer than they do.
- The forecast follows how fast the charge goes today.

## 0.3.0 - 2026-12-24

- A chart: how many minutes every ten percent lasts, for the left and the right earbud.

## 0.2.3 - 2026-12-24

- When both earbuds are taken off, time stands still and goes on when they are back.

## 0.2.0 - 2026-12-23

- Headphones of other brands: AirPods, Google Fast Pair, everything that tells its charge to Windows.
- "Copy report" in the settings.

## 0.1.0 - 2026-12-23

- The widget for Galaxy Buds with a forecast in games.
