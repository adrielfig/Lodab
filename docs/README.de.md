<div align="center">

<img src="../assets/lydab.png" width="96" alt="">

# Lydab

Spielt einen sanften Ton, wenn du zu laut sprichst. Für alle, die Kopfhörer tragen und nicht merken, wie laut sie sind.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lydab?color=2ea060)](https://github.com/adrielfig/Lydab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="820" alt="Das Lydab-Fenster: links ruhig, rechts zu laut">

**[Herunterladen](https://github.com/adrielfig/Lydab/releases/latest)**

</div>

## Funktionen

- **Ein Hinweis, der nicht erschreckt.** Zwei sanfte Töne erklingen, wenn deine Stimme die Grenze überschreitet, mit mindestens 3 Sekunden Abstand.
- **Dein eigener Ton.** Wähle eine beliebige MP3-, M4A-, AAC-, FLAC-, WAV- oder OGG-Datei. Lydab macht sie etwa so laut wie den Standardton und spielt bis zu 10 Sekunden davon.
- **Dein Pegel live.** Der Balken wird über der Grenze rot, und eine graue Markierung zeigt deinen letzten Spitzenwert. So findest du leicht die richtige Grenze.
- **Geräte frei wählbar.** Bestimme, welches Mikrofon gemessen wird und wo der Hinweis erklingt, oder folge den Windows-Standards.
- **Bleibt im Hintergrund.** Schließe das Fenster, und Lydab misst im Infobereich weiter, fast ohne CPU-Last.
- **Privat.** Deine Stimme wird nur gemessen. Nichts wird aufgenommen oder gesendet.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Lydab folgt der Sprache von Windows oder der, die du wählst.

## Erste Schritte

1. Lade `Lydab.exe` aus der [neuesten Version](https://github.com/adrielfig/Lydab/releases/latest) herunter. Eine Installation ist nicht nötig.
2. Öffne das Programm und sprich ganz normal. Stelle **Grenze** etwas über die graue Markierung.
3. Schließe das Fenster. Lydab bleibt im Infobereich: Ein Klick auf das Symbol öffnet es wieder, ein Rechtsklick pausiert oder beendet es.

Die Werte reichen von 0 bis 100, wobei 100 das Lauteste ist, was dein Mikrofon aufnehmen kann. Sie eignen sich zum Vergleich deiner eigenen Stimme, sind aber nicht die Dezibel eines kalibrierten Schallpegelmessers.

Für 64-Bit-Windows, getestet unter Windows 10. Das Programm ist mit einem Zertifikat des Autors signiert, das Windows nicht kennt, daher erscheint beim ersten Start eventuell eine Warnung.

## Standardeinstellungen

| Einstellung | Standard |
| --- | --- |
| Grenze | 80 dB |
| Mikrofon | Windows-Standard |
| Hinweis abspielen auf | Windows-Standard |
| Hinweiston | Zwei sanfte Töne |
| Lautstärke des Hinweises | 50 % |
| Sprache | Wie Windows |

Die Einstellungen liegen in `%APPDATA%\Lydab`. Um Lydab zu entfernen, beende es und lösche diesen Ordner und das Programm.

## Benchmarks

| Zustand | CPU (ein Kern) | CPU (ganzer PC) | Privater Speicher | Arbeitssatz |
| --- | ---: | ---: | ---: | ---: |
| Fenster offen | 5,99% | 1,50% | 53,6 MB | 60,1 MB |
| Im Infobereich | 0,31% | 0,08% | 54,4 MB | 61,0 MB |

Version 1.0.0, je Zustand 10 Sekunden gemessen auf einem Intel Core i5-2400 mit Windows 10. Die Werte hängen vom PC ab. Um selbst zu messen, beende Lydab und verwende PowerShell 7:

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## Aus dem Quellcode erstellen

Du brauchst [Rust](https://rustup.rs) 1.95 oder neuer und die C++-Buildtools von Visual Studio.

```powershell
git clone https://github.com/adrielfig/Lydab.git
cd Lydab
cargo test
cargo build --release
```

Das Programm entsteht unter `target\release\lydab.exe`. Um eine Sprache hinzuzufügen, bearbeite [`src/i18n.rs`](../src/i18n.rs); der Compiler zeigt, was noch fehlt.

## Lizenz

[MIT](../LICENSE): frei nutzen, ändern, weitergeben und verkaufen, solange der Copyright-Hinweis erhalten bleibt. Audiodateien liest [Symphonia](https://github.com/pdeljanov/Symphonia), lizenziert unter der MPL-2.0.
