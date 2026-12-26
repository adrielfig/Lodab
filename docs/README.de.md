<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

Spielt einen sanften Ton, wenn du zu laut sprichst. Für alle, die Kopfhörer tragen und nicht merken, wie laut sie sind.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="820" alt="Das Lodab-Fenster: ruhig, zu laut und die Einstellungen">

**[Herunterladen](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## Funktionen

- **Ein Hinweis, der nicht erschreckt.** Zwei sanfte Töne erklingen, wenn deine Stimme die Grenze überschreitet, mit mindestens 3 Sekunden Abstand.
- **Dein eigener Ton.** Wähle eine beliebige MP3-, M4A-, AAC-, FLAC-, WAV- oder WMA-Datei. Lodab macht sie etwa so laut wie den Standardton und spielt bis zu 10 Sekunden davon.
- **Dein Pegel live.** Die Anzeige wird über der Grenze rot, und eine graue Markierung zeigt deinen letzten Spitzenwert. So findest du leicht die richtige Grenze.
- **Nur wenn es zählt.** Wähle, wie lange deine Stimme über der Grenze bleiben muss, von sofort bis 5 Sekunden. So zählt ein Husten oder Lachen nicht.
- **Geräte frei wählbar.** Bestimme, welches Mikrofon gemessen wird und wo der Hinweis erklingt, oder folge den Windows-Standards.
- **Bleibt im Hintergrund.** Schließe das Fenster, und Lodab misst im Infobereich weiter, fast ohne CPU-Last und mit etwa 5 MB Speicher.
- **Startet mit Windows,** wenn du willst: direkt im Infobereich, ohne das Fenster zu öffnen.
- **Aktualisiert sich selbst.** Einmal am Tag sucht Lodab auf GitHub nach einer neuen Version, prüft den Download und installiert ihn, ohne dich zu stören. Du kannst das in den Einstellungen ausschalten und dort stattdessen die Schaltfläche verwenden. Für nichts anderes nutzt Lodab das Internet.
- **Privat.** Deine Stimme wird nur gemessen. Nichts wird aufgenommen oder gesendet.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Lodab folgt der Sprache von Windows oder der, die du wählst.

## Erste Schritte

1. Lade `Lodab.exe` aus der [neuesten Version](https://github.com/adrielfig/Lodab/releases/latest) herunter. Eine Installation ist nicht nötig. Für Windows auf ARM nimm `Lodab-arm64.exe`, für 32-Bit-Windows `Lodab-x86.exe`.
2. Öffne das Programm und sprich ganz normal. Stelle **Grenze** etwas über die graue Markierung.
3. Schließe das Fenster. Lodab bleibt im Infobereich: Ein Klick auf das Symbol öffnet es wieder, ein Rechtsklick pausiert oder beendet es.

Die Werte reichen von 0 bis 100, wobei 100 das Lauteste ist, was dein Mikrofon aufnehmen kann. Sie eignen sich zum Vergleich deiner eigenen Stimme, sind aber nicht die Dezibel eines kalibrierten Schallpegelmessers.

Für Windows auf x64, x86 und ARM64. Die Versionen für x64 und x86 wurden unter Windows 10 getestet, die für ARM64 noch nicht auf einem echten PC. Das Programm ist mit einem Zertifikat des Autors signiert, das Windows nicht kennt, daher erscheint beim ersten Start eventuell eine Warnung.

## Standardeinstellungen

| Einstellung | Standard |
| --- | --- |
| Grenze | 80 dB |
| Hinweis nach | 0,5 s |
| Mikrofon | Windows-Standard |
| Hinweis abspielen auf | Windows-Standard |
| Hinweiston | Zwei sanfte Töne |
| Lautstärke des Hinweises | 50 % |
| Automatische Updates | An |
| Mit Windows starten | Aus |
| Sprache | Wie Windows |

Die Einstellungen liegen in `%APPDATA%\Lodab`. Um Lodab zu entfernen, schalte **Mit Windows starten** aus, beende es und lösche diesen Ordner und das Programm.

## Benchmarks

| Zustand | CPU (ein Kern) | CPU (ganzer PC) | Privater Speicher | Arbeitssatz |
| --- | ---: | ---: | ---: | ---: |
| Fenster offen | 3,61% | 0,90% | 55,0 MB | 67,2 MB |
| Im Infobereich | 0,30% | 0,07% | 5,4 MB | 23,9 MB |

Version 1.4.0, je Zustand 10 Sekunden gemessen auf einem Intel Core i5-2400 mit Windows 10. Bei offenem Fenster gehört der größte Teil des Speichers dem Grafiktreiber, und die CPU-Last lag je nach Umgebungsgeräuschen zwischen 0,5 % und 3,6 % eines Kerns. Die Werte hängen vom PC ab. Um selbst zu messen, beende Lodab und verwende PowerShell 7:

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## Aus dem Quellcode erstellen

Du brauchst [Rust](https://rustup.rs) 1.95 oder neuer und die C++-Buildtools von Visual Studio.

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

Das Programm entsteht unter `target\release\lodab.exe`. Um eine Sprache hinzuzufügen, bearbeite [`src/i18n.rs`](../src/i18n.rs); der Compiler zeigt, was noch fehlt.

## Lizenz

[MIT](../LICENSE): frei nutzen, ändern, weitergeben und verkaufen, solange der Copyright-Hinweis erhalten bleibt.
