<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

当你说话声音过大时，播放轻柔的提示音。适合戴着耳机、不知道自己说话有多大声的人。

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/zh-CN.png" width="820" alt="Lodab 窗口：音量适中、声音偏大和设置">

**[下载](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## 功能

- **不会吓到你的提示。** 声音超过上限时，会响起两个柔和的音符，两次提示之间至少间隔 3 秒。
- **使用自己的声音。** 可选择任意 MP3、M4A、AAC、FLAC、WAV 或 WMA 文件。Lodab 会把它调整到与默认提示音相近的音量，最多播放 10 秒。
- **实时查看音量。** 超过上限时音量表变红，灰色标记显示你最近的峰值，很容易找到合适的上限。
- **只在需要时提示。** 可选择声音需要持续超过上限多久才提示，从立即到 5 秒，这样咳嗽或笑声就不会触发。
- **自选设备。** 选择要监听的麦克风和播放提示音的设备，也可以跟随 Windows 默认设备。
- **不打扰你。** 关闭窗口后，它会在系统托盘中继续监听，几乎不占用 CPU，仅使用约 5 MB 内存。
- **随 Windows 启动。** 可自行开启：直接进入系统托盘，不打开窗口。
- **自动更新。** Lodab 每天在 GitHub 上检查一次新版本，校验下载的文件后自动安装，不会打扰你。你可以在设置中关闭此功能，改用那里的按钮。除此之外，Lodab 不会使用网络。
- **保护隐私。** 只测量你的声音，不录音，也不发送任何内容。
- **8 种语言。** 英语、德语、西班牙语、法语、葡萄牙语、中文、日语和韩语。跟随 Windows 的语言，或使用你选择的语言。

## 开始使用

1. 从[最新版本](https://github.com/adrielfig/Lodab/releases/latest)下载 `Lodab.exe`，无需安装。ARM 版 Windows 请选择 `Lodab-arm64.exe`，32 位 Windows 请选择 `Lodab-x86.exe`。
2. 打开它并正常说话，把**上限**设在灰色标记稍上方。
3. 关闭窗口。Lodab 会留在系统托盘中：点击图标可重新打开，右键点击可暂停或退出。

数值范围为 0 到 100，100 表示麦克风能采集到的最大声音。它适合用来比较你自己的声音，但并不是经过校准的声级计所测的分贝。

适用于 x64、x86 和 ARM64 的 Windows。x64 和 x86 版本已在 Windows 10 上测试；ARM64 版本尚未在真实电脑上测试。程序使用作者自制的证书签名，Windows 不认识该证书，因此首次打开时可能会显示警告。

## 默认设置

| 设置 | 默认值 |
| --- | --- |
| 上限 | 80 dB |
| 提示延迟 | 0.5 s |
| 麦克风 | Windows 默认设备 |
| 提示音播放设备 | Windows 默认设备 |
| 提示音 | 两个柔和的音符 |
| 提示音音量 | 50% |
| 自动更新 | 开启 |
| 随 Windows 启动 | 关闭 |
| 语言 | 与 Windows 相同 |

设置保存在 `%APPDATA%\Lodab` 中。要移除 Lodab，请先关闭**随 Windows 启动**并退出，再删除该文件夹和程序。

## 性能测试

| 状态 | CPU（单核） | CPU（整机） | 专用内存 | 工作集 |
| --- | ---: | ---: | ---: | ---: |
| 窗口打开 | 3.61% | 0.90% | 55.0 MB | 67.2 MB |
| 在系统托盘中 | 0.30% | 0.07% | 5.4 MB | 23.9 MB |

版本 1.4.0，在 Intel Core i5-2400、Windows 10 上每种状态测量 10 秒。窗口打开时，大部分内存由显卡驱动占用；CPU 占用随周围声音变化，为单个核心的 0.5% 到 3.6%。结果因电脑而异。要在你的电脑上测量，请退出 Lodab 并使用 PowerShell 7：

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## 从源代码构建

需要 [Rust](https://rustup.rs) 1.95 或更新版本，以及 Visual Studio 的 C++ 生成工具。

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

程序生成在 `target\release\lodab.exe`。要添加语言，请编辑 [`src/i18n.rs`](../src/i18n.rs)，编译器会指出缺少的内容。

## 许可证

[MIT](../LICENSE)：可自由使用、修改、分享和销售，只需保留版权声明。
