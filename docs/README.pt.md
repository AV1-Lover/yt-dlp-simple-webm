# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Português** · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

Uma interface gráfica mínima para Windows que usa o [yt-dlp](https://github.com/yt-dlp/yt-dlp) para salvar vídeos como **WebM (VP9 / AV1 / AV2 + Opus)** ou áudio como **Opus**.

- Um único executável (cerca de 6 MB) feito com Rust + [egui](https://github.com/emilk/egui)
- Baixa automaticamente os componentes necessários (yt-dlp / FFmpeg / Deno) na primeira execução
- Atualiza o yt-dlp automaticamente sempre que é iniciado
- 16 idiomas de interface (segue o idioma do Windows; pode ser alterado no canto inferior direito)

## Como usar

1. Coloque `yt-dlp-simple-webm.exe` em qualquer pasta e execute. Na primeira execução os componentes (cerca de 200 MB no total) são baixados; ao terminar, o status mostra “Pronto”.
2. Digite uma URL (ou use “Colar” / Ctrl+V). Várias URLs separadas por espaços são baixadas uma após a outra.
3. Se necessário, altere a pasta, os cookies ou “Somente áudio” e clique em “Baixar”.

| Item | Opções | Padrão |
| --- | --- | --- |
| Salvar em | Qualquer pasta | `yt-dlp-simple-webm` dentro da sua pasta Vídeos do Windows |
| Cookies | Nenhum / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Nenhum |
| Somente áudio | DESLIGADO → `.webm` (vídeo + Opus) / LIGADO → `.opus` (`.m4a` se só houver AAC) | OFF |
| Baixar a playlist inteira | LIGADO → a playlist inteira é salva em “pasta\nome da playlist\” / DESLIGADO → só esse vídeo (uma URL só de playlist dá o primeiro item) | OFF |

Em “Mostrar detalhes”:

| Item | Opções | Padrão |
| --- | --- | --- |
| Vídeo | VP9 / AV1 / AV2 | AV1 |
| Conexão | Padrão (automático) / IPv4 / IPv6 | Padrão (automático) |
| Log | Copiar / Limpar / Baixar componentes novamente | |

- O progresso é mostrado com uma barra e uma mensagem de uma linha.
- “Cancelar” interrompe um download em andamento (arquivos parciais são apagados).
- Os arquivos se chamam `Título [ID do vídeo].webm`.
- Se alguns vídeos de uma playlist não puderem ser salvos, o restante é salvo mesmo assim e a mensagem final mostra quantos falharam.

### Escolha do formato e recodificação

1. Vence a **maior resolução** (depois, a taxa de quadros).
2. Quando há vários codecs WebM (AV1 / VP9) na mesma resolução, é preferido o codec de vídeo escolhido em “Mostrar detalhes”. Se ele não puder ser usado, a mensagem final informa.
3. Vídeo e áudio compatíveis com WebM (AV1 / VP9 / Opus) são salvos **como estão, sem recodificação**.

A recodificação só acontece no caso raro de não haver nenhum formato compatível com WebM.

| Situação | O que acontece |
| --- | --- |
| Vídeo em H.264 etc. | Recodificado com o primeiro codificador disponível, nesta ordem: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Software VP9 |
| Áudio em AAC etc. (com vídeo) | Recodificado para Opus 128 kbps |
| Áudio em AAC (somente áudio) | Salvo como `.m4a` sem recodificação |

Após recodificar, a mensagem final mostra por exemplo “Recodificado: H.264 → AV1 (NVIDIA)”.

> Ao escolher AV2, o AV2 é tentado primeiro. Em dezembro de 2026 o YouTube não oferece AV2, então normalmente é salvo em AV1.

### Cookies

Escolha um navegador para os cookies quando um vídeo exigir login ou quando o YouTube pedir para confirmar que você não é um robô.
Navegadores baseados em Chromium (Chrome / Edge etc.) podem não permitir a leitura de cookies enquanto estão abertos ou por causa da nova criptografia (App-Bound Encryption). Para uso confiável, recomenda-se o Firefox.

## Arquivos

Os itens abaixo são criados ao lado do exe (se a pasta não permitir gravação, usa-se `%LOCALAPPDATA%\yt-dlp-simple-webm`).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … configurações (idioma, pasta, cookies, somente áudio, playlist, codec, conexão)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (resolve os desafios JavaScript do YouTube)
```

Se um componente estiver danificado, baixe-o novamente em “Mostrar detalhes” → “Baixar componentes novamente”.

## Idiomas

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Se o idioma de exibição do Windows não estiver nesta lista, a interface é mostrada em inglês.

## Compilação

Requer Rust (stable, toolchain MSVC).

```powershell
.\build-release.ps1
```

Isso gera `target\release\yt-dlp-simple-webm.exe`. É o mesmo que `cargo build --release`, mas evita que caminhos locais, como seu nome de usuário do Windows, fiquem no exe.

As notas para desenvolvedores (CLI de depuração, estrutura do código) estão no [README em inglês](../README.md#development).

## Licença

[The Unlicense](../LICENSE) (domínio público). Autor: AV1-Lover

yt-dlp (Unlicense), FFmpeg (build GPL) e Deno (MIT) são baixados durante a execução, não acompanham este aplicativo e seguem suas próprias licenças.

O exe contém bibliotecas Rust sob as licenças MIT, Apache-2.0 e outras; os avisos estão em [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
