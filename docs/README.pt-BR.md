<div align="center">

<img src="../assets/lodab.png" width="96" alt="">

# Lodab

Toca um som suave quando você fala alto demais. Feito para quem usa fone de ouvido e não percebe o quão alto está falando.

[![Release](https://img.shields.io/github/v/release/adrielfig/Lodab?color=2ea060)](https://github.com/adrielfig/Lodab/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/pt-BR.png" width="820" alt="A janela do Lodab: volume tranquilo à esquerda, falando alto à direita">

**[Baixar](https://github.com/adrielfig/Lodab/releases/latest)**

</div>

## Recursos

- **Um aviso que não assusta.** Duas notas suaves tocam quando sua voz passa do limite, com pelo menos 3 segundos entre um aviso e outro.
- **Seu próprio som.** Escolha qualquer arquivo MP3, M4A, AAC, FLAC, WAV ou OGG. O Lodab o deixa com volume parecido com o do som padrão e toca até 10 segundos dele.
- **Seu nível ao vivo.** A barra fica vermelha acima do limite e um risco cinza mostra seu pico recente, então é fácil achar o limite certo.
- **Escolha os dispositivos.** Defina qual microfone ouvir e onde o aviso toca, ou siga os padrões do Windows.
- **Não atrapalha.** Feche a janela e ele continua ouvindo pela bandeja do sistema, quase sem usar a CPU e com cerca de 3 MB de memória.
- **Privado.** Sua voz é apenas medida. Nada é gravado nem enviado.
- **8 idiomas.** Inglês, alemão, espanhol, francês, português, chinês, japonês e coreano. Segue o idioma do Windows ou o que você escolher.

## Primeiros passos

1. Baixe o `Lodab.exe` da [versão mais recente](https://github.com/adrielfig/Lodab/releases/latest). Não precisa instalar nada.
2. Abra-o e fale normalmente. Deixe o **Limite** um pouco acima do risco cinza.
3. Feche a janela. O Lodab continua na bandeja do sistema: clique no ícone para abri-lo de novo ou use o botão direito para pausar ou sair.

Os números vão de 0 a 100, em que 100 é o som mais alto que seu microfone consegue captar. Eles servem para comparar a sua própria voz, mas não são os decibéis de um medidor calibrado.

Feito para Windows de 64 bits e testado no Windows 10. O programa é assinado com um certificado criado pelo autor, que o Windows não conhece, então pode aparecer um aviso na primeira vez.

## Configurações padrão

| Opção | Padrão |
| --- | --- |
| Limite | 80 dB |
| Microfone | Padrão do Windows |
| Tocar o aviso em | Padrão do Windows |
| Som do aviso | Duas notas suaves |
| Volume do aviso | 50% |
| Idioma | Igual ao Windows |

As configurações ficam em `%APPDATA%\Lodab`. Para remover o Lodab, saia dele e apague essa pasta e o programa.

## Desempenho

| Estado | CPU (um núcleo) | CPU (PC inteiro) | Memória privada | Memória em uso |
| --- | ---: | ---: | ---: | ---: |
| Janela aberta | 3,94% | 0,98% | 103,9 MB | 112,7 MB |
| Na bandeja | 0,35% | 0,09% | 3,1 MB | 15,4 MB |

Versão 1.1.0, medida por 10 segundos em cada estado em um Intel Core i5-2400 com Windows 10. Com a janela aberta, a maior parte da memória é do driver de vídeo e variou de 52 a 104 MB entre as medições. Os resultados variam com o PC. Para medir no seu, saia do Lodab e use o PowerShell 7:

```powershell
cargo build --release
.\scripts\benchmark.ps1
```

## Compilar o código

Você precisa do [Rust](https://rustup.rs) 1.95 ou mais novo e das ferramentas de compilação C++ do Visual Studio.

```powershell
git clone https://github.com/adrielfig/Lodab.git
cd Lodab
cargo test
cargo build --release
```

O programa é criado em `target\release\lodab.exe`. Para adicionar um idioma, edite [`src/i18n.rs`](../src/i18n.rs); o compilador aponta o que faltar.

## Licença

[MIT](../LICENSE): use, modifique, compartilhe e venda livremente, mantendo o aviso de copyright. Os arquivos de áudio são lidos pelo [Symphonia](https://github.com/pdeljanov/Symphonia), sob a MPL-2.0.
