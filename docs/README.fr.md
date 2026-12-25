<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

Joue un son doux quand vous parlez trop fort. Pour celles et ceux qui portent un casque et ne se rendent pas compte du volume de leur voix.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/fr.png" width="820" alt="La fenêtre de Lodab : volume calme à gauche, voix forte à droite">

**[Télécharger](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## Fonctionnalités

- **Une alerte qui ne fait pas sursauter.** Deux notes douces retentissent quand votre voix dépasse la limite, avec au moins 3 secondes entre deux alertes.
- **Votre propre son.** Choisissez un fichier MP3, M4A, AAC, FLAC, WAV ou OGG. Lodab ajuste son volume à celui du son par défaut et en joue jusqu’à 10 secondes.
- **Votre niveau en direct.** La barre devient rouge au-delà de la limite et un repère gris indique votre pic récent : la bonne limite est facile à trouver.
- **Choisissez les appareils.** Sélectionnez le microphone à écouter et la sortie de l’alerte, ou suivez les choix par défaut de Windows.
- **Discret.** Fermez la fenêtre : il continue d’écouter depuis la zone de notification, presque sans utiliser le processeur et avec environ 3 Mo de mémoire.
- **Privé.** Votre voix est seulement mesurée. Rien n’est enregistré ni envoyé.
- **8 langues.** Anglais, allemand, espagnol, français, portugais, chinois, japonais et coréen. Il suit la langue de Windows ou celle que vous choisissez.

## Pour commencer

1. Téléchargez `Lodab.exe` depuis la [dernière version](https://github.com/adrielfig/Lodab/releases/latest). Il n’y a rien à installer.
2. Ouvrez-le et parlez normalement. Placez **Limite** un peu au-dessus du repère gris.
3. Fermez la fenêtre. Lodab reste dans la zone de notification : cliquez sur son icône pour le rouvrir, ou faites un clic droit pour le mettre en pause ou le quitter.

Les valeurs vont de 0 à 100, 100 étant le son le plus fort que votre microphone peut capter. Elles servent à comparer votre propre voix, mais ne sont pas les décibels d’un sonomètre étalonné.

Conçu pour Windows 64 bits et testé sous Windows 10. Le programme est signé avec un certificat créé par son auteur, que Windows ne connaît pas : un avertissement peut s’afficher la première fois.

## Réglages par défaut

| Réglage | Par défaut |
| --- | --- |
| Limite | 80 dB |
| Microphone | Par défaut de Windows |
| Jouer l’alerte sur | Par défaut de Windows |
| Son de l’alerte | Deux notes douces |
| Volume de l’alerte | 50 % |
| Langue | Comme Windows |

Les réglages se trouvent dans `%APPDATA%\Lodab`. Pour supprimer Lodab, quittez-le puis effacez ce dossier et le programme.

## Performances

| État | CPU (un cœur) | CPU (tout le PC) | Mémoire privée | Plage de travail |
| --- | ---: | ---: | ---: | ---: |
| Fenêtre ouverte | 3,94% | 0,98% | 103,9 MB | 112,7 MB |
| Zone de notification | 0,35% | 0,09% | 3,1 MB | 15,4 MB |

Version 1.1.0, mesurée pendant 10 secondes dans chaque état sur un Intel Core i5-2400 sous Windows 10. Fenêtre ouverte, l’essentiel de la mémoire revient au pilote graphique et a varié de 52 à 104 Mo d’une mesure à l’autre. Les résultats varient selon le PC. Pour mesurer chez vous, quittez Lodab et utilisez PowerShell 7 :

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## Compiler depuis les sources

Il faut [Rust](https://rustup.rs) 1.95 ou plus récent et les outils de compilation C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

Le programme est créé dans `target\release\lodab.exe`. Pour ajouter une langue, modifiez [`src/i18n.rs`](../src/i18n.rs) ; le compilateur signale ce qui manque.

## Licence

[MIT](../LICENSE) : utilisez-le, modifiez-le, partagez-le et vendez-le librement, en conservant la mention de copyright. Les fichiers audio sont lus par [Symphonia](https://github.com/pdeljanov/Symphonia), sous licence MPL-2.0.
