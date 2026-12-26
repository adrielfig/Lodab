<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

목소리가 너무 크면 부드러운 소리로 알려 줍니다. 헤드폰을 쓰면 자기 목소리가 얼마나 큰지 알아채기 어려운 사람을 위한 프로그램입니다.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="820" alt="Lodab 창: 편안한 음량, 큰 목소리, 설정 화면">

**[다운로드](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## 기능

- **놀라지 않는 알림.** 목소리가 한계를 넘으면 부드러운 두 음이 울립니다. 알림 사이의 간격은 최소 3초입니다.
- **나만의 소리.** MP3, M4A, AAC, FLAC, WAV, WMA 파일을 고를 수 있습니다. 기본 소리와 비슷한 음량으로 맞추고 최대 10초까지 재생합니다.
- **실시간 음량 표시.** 한계를 넘으면 측정기가 빨간색으로 바뀌고 회색 표시가 최근 최고치를 보여 주어, 알맞은 한계를 쉽게 찾을 수 있습니다.
- **필요할 때만 알림.** 목소리가 한계를 넘은 채로 얼마나 이어져야 알릴지 즉시부터 5초까지 고를 수 있어, 기침이나 웃음에는 울리지 않게 할 수 있습니다.
- **장치 선택.** 사용할 마이크와 알림음을 재생할 장치를 고르거나 Windows 기본값을 따를 수 있습니다.
- **방해하지 않습니다.** 창을 닫아도 CPU를 거의 쓰지 않고 약 5MB의 메모리만으로 시스템 트레이에서 계속 동작합니다.
- **Windows와 함께 시작.** 원하면 창을 열지 않고 바로 시스템 트레이에서 시작합니다.
- **자동 업데이트.** 하루에 한 번 GitHub에서 새 버전을 확인하고, 내려받은 파일을 검증한 뒤 방해 없이 설치합니다. 설정에서 끄고 대신 버튼으로 업데이트할 수도 있습니다. Lodab은 다른 용도로는 인터넷을 사용하지 않습니다.
- **개인 정보 보호.** 목소리의 크기만 측정하며, 아무것도 녹음하거나 전송하지 않습니다.
- **8개 언어.** 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. Windows 언어를 따르거나 직접 고를 수 있습니다.

## 시작하기

1. [최신 릴리스](https://github.com/adrielfig/Lodab/releases/latest)에서 `Lodab.exe`를 다운로드합니다. 설치할 필요가 없습니다. ARM용 Windows에서는 `Lodab-arm64.exe`, 32비트 Windows에서는 `Lodab-x86.exe`를 고르세요.
2. 실행한 뒤 평소처럼 말하면서 **한계**를 회색 표시보다 조금 위로 설정합니다.
3. 창을 닫습니다. Lodab은 시스템 트레이에 남아 있습니다. 아이콘을 클릭하면 다시 열리고, 마우스 오른쪽 버튼으로 클릭하면 일시정지하거나 종료할 수 있습니다.

숫자는 0부터 100까지이며, 100은 마이크가 받아들일 수 있는 가장 큰 소리입니다. 자신의 목소리를 비교하는 데 알맞지만, 보정된 소음계의 데시벨과는 다릅니다.

x64, x86, ARM64용 Windows에서 쓸 수 있습니다. x64와 x86 버전은 Windows 10에서 테스트했으며, ARM64 버전은 아직 실제 PC에서 테스트하지 못했습니다. 제작자가 직접 만든 인증서로 서명되어 있어 Windows가 알지 못하므로, 처음 실행할 때 경고가 나타날 수 있습니다.

## 기본 설정

| 설정 | 기본값 |
| --- | --- |
| 한계 | 80 dB |
| 알림까지 시간 | 0.5 s |
| 마이크 | Windows 기본값 |
| 알림음 출력 장치 | Windows 기본값 |
| 알림음 | 부드러운 두 음 |
| 알림음 음량 | 50% |
| 자동 업데이트 | 켜짐 |
| Windows 시작 시 실행 | 꺼짐 |
| 언어 | Windows와 동일 |

설정은 `%APPDATA%\Lodab`에 저장됩니다. Lodab을 제거하려면 **Windows 시작 시 실행**을 끄고 종료한 뒤 이 폴더와 프로그램을 삭제하세요.

## 벤치마크

| 상태 | CPU(코어 1개) | CPU(PC 전체) | 전용 메모리 | 작업 집합 |
| --- | ---: | ---: | ---: | ---: |
| 창이 열려 있을 때 | 3.61% | 0.90% | 55.0 MB | 67.2 MB |
| 시스템 트레이에 있을 때 | 0.30% | 0.07% | 5.4 MB | 23.9 MB |

버전 1.4.0을 Intel Core i5-2400, Windows 10에서 상태마다 10초 동안 측정했습니다. 창이 열려 있을 때 메모리의 대부분은 그래픽 드라이버가 사용하며, CPU 사용률은 주변 소리에 따라 코어 하나의 0.5~3.6%였습니다. 결과는 PC에 따라 다릅니다. 직접 측정하려면 Lodab을 종료하고 PowerShell 7을 사용하세요.

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## 소스에서 빌드

[Rust](https://rustup.rs) 1.95 이상과 Visual Studio C++ 빌드 도구가 필요합니다.

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

프로그램은 `target\release\lodab.exe`에 만들어집니다. 언어를 추가하려면 [`src/i18n.rs`](../src/i18n.rs)를 편집하세요. 빠진 부분은 컴파일러가 알려 줍니다.

## 라이선스

[MIT](../LICENSE): 저작권 고지를 유지하면 자유롭게 사용, 수정, 공유, 판매할 수 있습니다.
