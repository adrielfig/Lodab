<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

Reproduce un sonido suave cuando hablas demasiado alto. Hecho para quienes usan auriculares y no notan lo alto que hablan.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="820" alt="La ventana de Lodab: en calma, hablando alto y los ajustes">

**[Descargar](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## Funciones

- **Un aviso que no asusta.** Suenan dos notas suaves cuando tu voz supera el límite, con al menos 3 segundos entre avisos.
- **Tu propio sonido.** Elige cualquier archivo MP3, M4A, AAC, FLAC, WAV o WMA. Lodab lo deja con un volumen parecido al del sonido predeterminado y reproduce hasta 10 segundos.
- **Tu nivel en directo.** El medidor se pone rojo al superar el límite y una marca gris muestra tu pico reciente, así que es fácil encontrar el límite adecuado.
- **Solo cuando importa.** Elige cuánto tiempo debe seguir tu voz por encima del límite, desde al instante hasta 5 segundos, para que una tos o una risa no cuenten.
- **Elige los dispositivos.** Decide qué micrófono escuchar y dónde suena el aviso, o usa los predeterminados de Windows.
- **No estorba.** Cierra la ventana y seguirá escuchando desde la bandeja del sistema, casi sin usar la CPU y con unos 5 MB de memoria.
- **Se inicia con Windows,** si quieres: directo en la bandeja del sistema, sin abrir la ventana.
- **Se actualiza solo.** Una vez al día, Lodab busca una versión nueva en GitHub, comprueba la descarga y la instala sin interrumpirte. Puedes desactivarlo en los ajustes y usar allí el botón. Lodab no usa internet para nada más.
- **Privado.** Tu voz solo se mide. Nada se graba ni se envía.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. Sigue el idioma de Windows o el que elijas.

## Primeros pasos

1. Descarga `Lodab.exe` de la [última versión](https://github.com/adrielfig/Lodab/releases/latest). No hay que instalar nada. En Windows para ARM, elige `Lodab-arm64.exe`; en Windows de 32 bits, `Lodab-x86.exe`.
2. Ábrelo y habla como siempre. Pon **Límite** un poco por encima de la marca gris.
3. Cierra la ventana. Lodab sigue en la bandeja del sistema: haz clic en su icono para volver a abrirlo, o clic derecho para pausar o salir.

Los números van de 0 a 100, donde 100 es lo más alto que tu micrófono puede captar. Sirven para comparar tu propia voz, pero no son los decibelios de un sonómetro calibrado.

Hecho para Windows en x64, x86 y ARM64. Las versiones x64 y x86 se probaron en Windows 10; la de ARM64 todavía no se ha probado en un PC real. El programa está firmado con un certificado creado por su autor, que Windows no conoce, así que puede mostrar una advertencia la primera vez.

## Configuración predeterminada

| Opción | Predeterminado |
| --- | --- |
| Límite | 80 dB |
| Avisar después de | 0,5 s |
| Micrófono | Predeterminado de Windows |
| Reproducir el aviso en | Predeterminado de Windows |
| Sonido del aviso | Dos notas suaves |
| Volumen del aviso | 50 % |
| Actualización automática | Sí |
| Iniciar con Windows | No |
| Idioma | Igual que Windows |

La configuración se guarda en `%APPDATA%\Lodab`. Para quitar Lodab, desactiva **Iniciar con Windows**, ciérralo y borra esa carpeta y el programa.

## Rendimiento

| Estado | CPU (un núcleo) | CPU (todo el PC) | Memoria privada | Espacio de trabajo |
| --- | ---: | ---: | ---: | ---: |
| Ventana abierta | 3,61% | 0,90% | 55,0 MB | 67,2 MB |
| En la bandeja | 0,30% | 0,07% | 5,4 MB | 23,9 MB |

Versión 1.4.0, medida durante 10 segundos en cada estado en un Intel Core i5-2400 con Windows 10. Con la ventana abierta, la mayor parte de la memoria es del controlador gráfico, y el uso de CPU varió entre el 0,5 % y el 3,6 % de un núcleo según los sonidos del entorno. Los resultados varían según el PC. Para medir el tuyo, cierra Lodab y usa PowerShell 7:

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## Compilar desde el código

Necesitas [Rust](https://rustup.rs) 1.95 o posterior y las herramientas de compilación de C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

El programa se crea en `target\release\lodab.exe`. Para añadir un idioma, edita [`src/i18n.rs`](../src/i18n.rs); el compilador indica lo que falte.

## Licencia

[MIT](../LICENSE): úsalo, modifícalo, compártelo y véndelo libremente, conservando el aviso de copyright.
