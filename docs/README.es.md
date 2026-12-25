<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

Reproduce un sonido suave cuando hablas demasiado alto. Hecho para quienes usan auriculares y no notan lo alto que hablan.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="820" alt="La ventana de Lodab: en calma a la izquierda, hablando alto a la derecha">

**[Descargar](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## Funciones

- **Un aviso que no asusta.** Suenan dos notas suaves cuando tu voz supera el límite, con al menos 3 segundos entre avisos.
- **Tu propio sonido.** Elige cualquier archivo MP3, M4A, AAC, FLAC, WAV u OGG. Lodab lo deja con un volumen parecido al del sonido predeterminado y reproduce hasta 10 segundos.
- **Tu nivel en directo.** La barra se pone roja al superar el límite y una marca gris muestra tu pico reciente, así que es fácil encontrar el límite adecuado.
- **Elige los dispositivos.** Decide qué micrófono escuchar y dónde suena el aviso, o usa los predeterminados de Windows.
- **No estorba.** Cierra la ventana y seguirá escuchando desde la bandeja del sistema, casi sin usar la CPU y con unos 3 MB de memoria.
- **Privado.** Tu voz solo se mide. Nada se graba ni se envía.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. Sigue el idioma de Windows o el que elijas.

## Primeros pasos

1. Descarga `Lodab.exe` de la [última versión](https://github.com/adrielfig/Lodab/releases/latest). No hay que instalar nada.
2. Ábrelo y habla como siempre. Pon **Límite** un poco por encima de la marca gris.
3. Cierra la ventana. Lodab sigue en la bandeja del sistema: haz clic en su icono para volver a abrirlo, o clic derecho para pausar o salir.

Los números van de 0 a 100, donde 100 es lo más alto que tu micrófono puede captar. Sirven para comparar tu propia voz, pero no son los decibelios de un sonómetro calibrado.

Hecho para Windows de 64 bits y probado en Windows 10. El programa está firmado con un certificado creado por su autor, que Windows no conoce, así que puede mostrar una advertencia la primera vez.

## Configuración predeterminada

| Opción | Predeterminado |
| --- | --- |
| Límite | 80 dB |
| Micrófono | Predeterminado de Windows |
| Reproducir el aviso en | Predeterminado de Windows |
| Sonido del aviso | Dos notas suaves |
| Volumen del aviso | 50 % |
| Idioma | Igual que Windows |

La configuración se guarda en `%APPDATA%\Lodab`. Para quitar Lodab, ciérralo y borra esa carpeta y el programa.

## Rendimiento

| Estado | CPU (un núcleo) | CPU (todo el PC) | Memoria privada | Espacio de trabajo |
| --- | ---: | ---: | ---: | ---: |
| Ventana abierta | 3,94% | 0,98% | 103,9 MB | 112,7 MB |
| En la bandeja | 0,35% | 0,09% | 3,1 MB | 15,4 MB |

Versión 1.1.0, medida durante 10 segundos en cada estado en un Intel Core i5-2400 con Windows 10. Con la ventana abierta, la mayor parte de la memoria es del controlador gráfico y varió entre 52 y 104 MB de una medición a otra. Los resultados varían según el PC. Para medir el tuyo, cierra Lodab y usa PowerShell 7:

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

[MIT](../LICENSE): úsalo, modifícalo, compártelo y véndelo libremente, conservando el aviso de copyright. Los archivos de audio los lee [Symphonia](https://github.com/pdeljanov/Symphonia), con licencia MPL-2.0.
