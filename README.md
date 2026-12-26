<div align="center">

<img src="assets/lodab.png" width="96" alt="">

# Lodab

Plays a gentle sound when you speak too loudly. Made for people who wear headphones and do not notice how loud they are.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](LICENSE)

<b>English</b> · <a href="docs/README.de.md">Deutsch</a> · <a href="docs/README.es.md">Español</a> · <a href="docs/README.fr.md">Français</a> · <a href="docs/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.ko.md">한국어</a>

<img src="assets/preview/en.png" width="820" alt="The Lodab window: calm, speaking loudly, and the settings">

**[Download](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## Features

- **An alert that does not startle.** Two soft notes play when your voice passes the limit, with at least 3 seconds between alerts.
- **Your own sound.** Pick any MP3, M4A, AAC, FLAC, WAV or WMA file. Lodab makes it about as loud as the default sound and plays up to 10 seconds of it.
- **See your level live.** The meter turns red past the limit, and a gray mark shows your recent peak, so the right limit is easy to find.
- **Only when it matters.** Choose for how long your voice has to stay above the limit, from an instant to 5 seconds, so that a cough or a laugh does not count.
- **Choose the devices.** Pick the microphone to listen to and where the alert plays, or follow the Windows defaults.
- **Stays out of the way.** Close the window and it keeps listening from the system tray, using almost no CPU and about 5 MB of memory.
- **Starts with Windows,** if you want it to: straight to the system tray, without opening the window.
- **Updates itself.** Once a day, Lodab looks for a new version on GitHub, checks the download and installs it, without interrupting you. You can turn this off in the settings and use the button there instead. Lodab uses the internet for nothing else.
- **Private.** Your voice is only measured. Nothing is recorded or sent anywhere.
- **8 languages.** English, German, Spanish, French, Portuguese, Chinese, Japanese and Korean. It follows the language of Windows, or the one you choose.

## Getting started

1. Download `Lodab.exe` from the [latest release](https://github.com/adrielfig/Lodab/releases/latest). There is nothing to install. On Windows for ARM, pick `Lodab-arm64.exe`; on 32-bit Windows, `Lodab-x86.exe`.
2. Open it and speak as you normally would. Set **Limit** a little above the gray mark.
3. Close the window. Lodab stays in the system tray: click its icon to open it again, or right-click to pause or exit.

The numbers go from 0 to 100, where 100 is the loudest your microphone can capture. They are good for comparing your own voice, but are not the decibels of a calibrated sound meter.

Made for Windows on x64, x86 and ARM64. The x64 and x86 versions were tested on Windows 10; the ARM64 one has not been tested on a real PC yet. The program is signed with a certificate made by its author, which Windows does not know, so it may show a warning the first time.

## Default settings

| Setting | Default |
| --- | --- |
| Limit | 80 dB |
| Alert after | 0.5 s |
| Microphone | Windows default |
| Play the alert on | Windows default |
| Alert sound | Two soft notes |
| Alert volume | 50% |
| Update automatically | On |
| Start with Windows | Off |
| Language | Same as Windows |

Settings are kept in `%APPDATA%\Lodab`. To remove Lodab, turn off **Start with Windows**, exit it and delete that folder and the program.

## Benchmarks

| State | CPU (one core) | CPU (whole PC) | Private memory | Working set |
| --- | ---: | ---: | ---: | ---: |
| Window open | 3.61% | 0.90% | 55.0 MB | 67.2 MB |
| In the tray | 0.30% | 0.07% | 5.4 MB | 23.9 MB |

Version 1.4.0, measured over 10 seconds in each state on an Intel Core i5-2400 with Windows 10. With the window open, most of the memory belongs to the graphics driver, and CPU use went from 0.5% to 3.6% of one core between runs, depending on the sounds around. Results vary with the PC. To measure yours, exit Lodab and use PowerShell 7:

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## Build from source

You need [Rust](https://rustup.rs) 1.95 or newer and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

The program is created at `target\release\lodab.exe`. To add a language, edit [`src/i18n.rs`](src/i18n.rs); the compiler points out whatever is missing.

## License

[MIT](LICENSE): use, change, share and sell it freely, keeping the copyright notice.
