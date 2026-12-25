# Changelog

## 1.3.0

- New look: the main screen only shows the meter and the limit, and everything else is in the settings. The title bar was redrawn too.
- Choose for how long your voice has to stay above the limit before the alert, from an instant to 5 seconds. It starts at half a second, so that a cough does not count.
- Lodab can start with Windows, straight to the system tray.
- Both options are also in the menu of the tray icon.
- The settings show the version of Lodab and a button that looks for a newer one. Lodab only uses the internet when you click it.
- Versions for ARM64 and for 32-bit Windows (x86).

## 1.2.0

- Audio files are now read by Windows itself, without Symphonia. The program went from 9.4 to 7.7 MB.
- WMA files can be used as the alert. OGG files no longer can: if yours is one, convert it or pick another.
- The "N" editions of Windows need the Media Feature Pack from Microsoft to use your own sound.

## 1.1.0

Lydab is now called Lodab.

- In the system tray it uses about 3 MB of memory instead of 54 MB. The window now only exists while it is open.
- With the window open it uses less CPU, because it is only painted again when something changes.
- Pressing a button of the title bar no longer starts to move the window.

## 1.0.0

First release.

- Plays a gentle sound when your voice passes a limit you choose.
- Shows the level of the microphone live, with your recent peak.
- Choice of microphone, of where the alert plays, and of its volume.
- Default alert, or your own MP3, M4A, AAC, FLAC, WAV or OGG file.
- Runs in the system tray, using almost no CPU.
- Window and menu in 8 languages.
