[![GitHub release](https://img.shields.io/github/v/release/AARP41298/Crabemoji?include_prereleases)](https://github.com/AARP41298/Crabemoji/releases)
[![Downloads](https://img.shields.io/github/downloads/AARP41298/Crabemoji/total.svg)](https://github.com/AARP41298/Crabemoji/releases)
[![License](https://img.shields.io/github/license/AARP41298/Crabemoji)](LICENSE)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg?style=flat-square)](http://makeapullrequest.com)

<p align="center">
  <img src="app/tauri/src-tauri/icons/crab-tray.svg" alt="Crabemoji" width="96">
</p>

# Crabemoji 🦀
A fast emoji picker for Windows that lives in your tray.

## What is Crabemoji?
Crabemoji makes using emojis on the desktop simpler than ever. Press <kbd>Control</kbd> + <kbd>e</kbd> in any app, type what you're looking for and press <kbd>Enter</kbd>: the emoji is pasted right where you were typing.

It is the continuation of [Geniemoji 🧞‍♂️](https://github.com/virejdasani/Geniemoji), rebuilt with [Tauri](https://tauri.app/) and Rust instead of Electron, so the installer is about 1.5 MB and the app starts instantly.

## How does it work?
- Crabemoji lives in the system tray once it's launched; it doesn't show up in the taskbar
- Summon it with <kbd>Control</kbd> + <kbd>e</kbd> or by clicking its tray icon
- Right-click the tray icon for settings, shortcuts and About

<p align="center">
  <img src="assets/PreviewImg/crab-search-list.png" alt="Crabemoji emoji search in list view" width="352">
  &nbsp;
  <img src="assets/PreviewImg/crab-search-grid.png" alt="Crabemoji emoji search in grid view" width="352">
</p>

## Features
- Up to date with **Unicode Emoji 18.0** (3,963 fully-qualified emoji, including 🫫 🫹 🫺 🫌 🫝 🛙 🪋 🪌 🪍)
- Search in **English** or **Spanish**, with names and keywords from Unicode CLDR (accents optional)
- Recently used emoji show up at the top
- Switch between **list** and **grid** view from the tray menu
- Navigate results with the arrow keys and press <kbd>Enter</kbd> to paste the selected emoji
- Press <kbd>Shift</kbd> + <kbd>Enter</kbd> (or <kbd>Shift</kbd>-click) to collect several emojis, then <kbd>Enter</kbd> to paste them all at once
- **Text shortcuts**: add your own triggers that expand to any emoji or text, like `shrug` → `¯\_(ツ)_/¯`. Type the trigger in the search and press <kbd>Enter</kbd>
- **Export / import shortcuts**: copy all your shortcuts as one code and paste them into Crabemoji on another computer
- **Emoji style**: pick **System**, **Twemoji** or **OpenMoji**. With System, country flags, combined emoji and new emoji that your emoji font can't draw are shown as images. The style only changes how emoji look in Crabemoji; the real emoji is still what gets pasted
- **Game friendly**: while a fullscreen app (game, fullscreen video, presentation) is in front, Crabemoji releases <kbd>Control</kbd> + <kbd>e</kbd> so the game gets the key, and takes it back when you leave. Toggle it with "Pause Ctrl+E in fullscreen apps" in the tray menu
- **Start with Windows** from the tray menu
- **Update notice**: the start screen tells you when a newer release is available
- Coming from Geniemoji? Your language, view, style, shortcuts and recent emoji are imported on the first run

> Twemoji doesn't include the Unicode 18.0 emoji yet, so they are hidden with that style. OpenMoji (and System, through OpenMoji images) already shows them.

### Text shortcuts
<p align="center">
  <img src="assets/PreviewImg/crab-shortcut.png" alt="A text shortcut at the top of the search results" width="352">
</p>

Add, edit and remove shortcuts from **Shortcuts** in the tray menu. A matching shortcut appears first in the results.

One shortcut comes built in and can't be removed: `Oshe zy` → `( ͡° ͜ʖ ͡°)`.

### Export and import shortcuts
<p align="center">
  <img src="assets/PreviewImg/crab-tray-shortcuts.png" alt="Shortcuts menu with Export to clipboard and Import from clipboard" width="552">
</p>

- **Export to clipboard** copies all your shortcuts as one text code (base64). Send it to yourself in a chat, an email or a note
- On the other computer, copy that code and choose **Import from clipboard**. The shortcuts are added to the ones you have; one with the same trigger is replaced

<p align="center">
  <img src="assets/PreviewImg/crab-export.png" alt="Export confirmation" width="403">
</p>

### About
<p align="center">
  <img src="assets/PreviewImg/crab-about.png" alt="About Crabemoji window" width="300">
</p>

Emoji images: [Twemoji](https://github.com/jdecked/twemoji) (CC BY 4.0) and [OpenMoji](https://openmoji.org/) (CC BY-SA 4.0). The crab icon is OpenMoji's 🦀.

## Install
Download `Crabemoji_<version>_x64-setup.exe` from [Releases](https://github.com/AARP41298/Crabemoji/releases) and run it. Releases marked *Pre-release* have the newest features before they become the latest version.

Crabemoji is built and tested on Windows. The code has macOS and Linux paths, but there are no packages for them yet.

## Build from source
Requirements: [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for Windows (WebView2 and the MSVC build tools).

```powershell
cd app/tauri
npm install
npm run dev     # run it
npm run build   # installer in src-tauri/target/release/bundle/nsis/
```

The web UI is shared with the Electron app in `app/windowsNlinux`; `npm run dev` and `npm run build` copy it into `app/tauri/ui` first (`scripts/sync-ui.mjs`).

## Emoji data
- The emoji list lives in `app/*/src/emojis.json` and follows the official [Unicode full emoji list](https://www.unicode.org/emoji/charts/full-emoji-list.html)
- Source files: [`assets/unicode`](assets/unicode) (`emoji-test.txt`, `emoji-sequences.txt`) and Spanish annotations from [CLDR](https://cldr.unicode.org/) in [`assets/cldr`](assets/cldr)

## Antivirus warnings
Some antivirus products may warn about the installer. This is a false positive:
- The installer is not code-signed and is downloaded by few people, so reputation-based protection treats it as "unknown"
- To paste the emoji into the app you were using, Crabemoji presses <kbd>Control</kbd> + <kbd>v</kbd> for you (natively, with Win32 `SendInput`), and it can start with Windows if you enable it. Behavior-based scanners sometimes flag these patterns

You can upload the installer to [VirusTotal](https://www.virustotal.com/) yourself, restore it from quarantine, add an exception, or build it from source.

## Thanks, Geniemoji 🧞‍♂️
Crabemoji exists because of [Geniemoji](https://github.com/virejdasani/Geniemoji), the emoji genie created by [Virej Dasani](https://github.com/virejdasani). The idea, the search, the look and the Ctrl+E habit all come from it. Thank you, Virej, and thanks to everyone who contributed to Geniemoji over the years, including [Tomer Shvueli](https://github.com/tomershvueli) and Thomas Ames.

- The Electron version of Geniemoji is still in this repository in [`app/windowsNlinux`](app/windowsNlinux) and [`app/macos`](app/macos), and the code from before Crabemoji is kept on the [`geniemoji-legacy`](https://github.com/AARP41298/Crabemoji/tree/geniemoji-legacy) branch
- Geniemoji on [YouTube](https://youtu.be/2k41mwqKN9A) and [Softpedia](https://www.softpedia.com/get/Internet/Chat/Other-Chat-Tools/Geniemoji.shtml)

## License
[MIT](LICENSE), like Geniemoji.
