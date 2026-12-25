<div align="center">

<img src="../assets/lydab.png" width="96" alt="">

# Lydab

声が大きすぎるとき、やさしい音で知らせます。ヘッドホンをしていて自分の声の大きさに気づきにくい人のためのアプリです。

[![Release](https://img.shields.io/github/v/release/adrielfig/Lydab?color=2ea060)](https://github.com/adrielfig/Lydab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/ja.png" width="820" alt="Lydab のウィンドウ: 左は落ち着いた音量、右は大きな声">

**[ダウンロード](https://github.com/adrielfig/Lydab/releases/latest)**

</div>

## 特長

- **驚かせない通知。** 声が上限を超えると、やさしい 2 つの音が鳴ります。通知の間隔は 3 秒以上です。
- **好きな音を使えます。** MP3、M4A、AAC、FLAC、WAV、OGG のファイルを選べます。音量は既定の音とほぼ同じにそろえられ、最長 10 秒まで再生されます。
- **声の大きさをその場で確認。** 上限を超えるとバーが赤くなり、灰色の印が最近のピークを示すので、ちょうどよい上限がすぐに見つかります。
- **デバイスを選択。** 使用するマイクと通知音の出力先を選べます。Windows の既定に合わせることもできます。
- **じゃまになりません。** ウィンドウを閉じても、CPU をほとんど使わずにシステムトレイで動き続けます。
- **プライバシーを守ります。** 声の大きさを測るだけで、録音や送信は一切しません。
- **8 言語に対応。** 英語、ドイツ語、スペイン語、フランス語、ポルトガル語、中国語、日本語、韓国語。Windows の言語に合わせるか、自分で選べます。

## はじめに

1. [最新リリース](https://github.com/adrielfig/Lydab/releases/latest)から `Lydab.exe` をダウンロードします。インストールは不要です。
2. 起動して普段どおりに話し、**上限**を灰色の印より少し上に設定します。
3. ウィンドウを閉じます。Lydab はシステムトレイに残ります。アイコンをクリックするとまた開き、右クリックすると一時停止や終了ができます。

数値は 0 から 100 までで、100 はマイクが拾える最大の音です。自分の声を比べるためのもので、校正された騒音計のデシベルとは異なります。

64 ビット版 Windows 用で、Windows 10 で動作を確認しています。作者が作成した証明書で署名していますが、Windows には登録されていないため、初回に警告が出ることがあります。

## 初期設定

| 設定 | 初期値 |
| --- | --- |
| 上限 | 80 dB |
| マイク | Windows の既定 |
| 通知音の出力先 | Windows の既定 |
| 通知音 | やさしい 2 音 |
| 通知音の音量 | 50% |
| 言語 | Windows と同じ |

設定は `%APPDATA%\Lydab` に保存されます。Lydab を削除するには、終了してからこのフォルダーとプログラムを削除してください。

## ベンチマーク

| 状態 | CPU（1 コア） | CPU（PC 全体） | プライベートメモリ | ワーキングセット |
| --- | ---: | ---: | ---: | ---: |
| ウィンドウを表示中 | 5.99% | 1.50% | 53.6 MB | 60.1 MB |
| システムトレイで動作中 | 0.31% | 0.08% | 54.4 MB | 61.0 MB |

バージョン 1.0.0 を Intel Core i5-2400、Windows 10 の環境で、各状態 10 秒間測定しました。結果は PC によって変わります。自分の PC で測るには、Lydab を終了して PowerShell 7 を使います。

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## ソースからビルド

[Rust](https://rustup.rs) 1.95 以降と、Visual Studio の C++ ビルドツールが必要です。

```powershell
git clone https://github.com/adrielfig/Lydab.git
cd Lydab
cargo test
cargo build --release
```

プログラムは `target\release\lydab.exe` に作成されます。言語を追加するには [`src/i18n.rs`](../src/i18n.rs) を編集します。足りないものはコンパイラが教えてくれます。

## ライセンス

[MIT](../LICENSE): 著作権表示を残せば、自由に使用、変更、共有、販売できます。音声ファイルの読み込みには、MPL-2.0 の [Symphonia](https://github.com/pdeljanov/Symphonia) を使用しています。
