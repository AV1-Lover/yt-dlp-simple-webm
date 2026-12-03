# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · **Italiano** · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

Un'interfaccia grafica minimale per Windows che usa [yt-dlp](https://github.com/yt-dlp/yt-dlp) per salvare i video come **WebM (VP9 / AV1 / AV2 + Opus)** o l'audio come **Opus**.

- Un singolo eseguibile (circa 6 MB) scritto in Rust + [egui](https://github.com/emilk/egui)
- Scarica automaticamente i componenti necessari (yt-dlp / FFmpeg / Deno) al primo avvio
- Aggiorna yt-dlp automaticamente a ogni avvio
- 16 lingue dell'interfaccia (segue la lingua di Windows; modificabile in basso a destra)

## Utilizzo

1. Metti `yt-dlp-simple-webm.exe` in una cartella qualsiasi e avvialo. Al primo avvio vengono scaricati i componenti (circa 200 MB in totale); al termine lo stato mostra «Pronto».
2. Inserisci un URL (oppure usa «Incolla» / Ctrl+V). Più URL separati da spazi vengono scaricati uno dopo l'altro.
3. Se serve, cambia cartella, cookie o «Solo audio», poi premi «Scarica».

| Voce | Scelte | Predefinito |
| --- | --- | --- |
| Salva in | Qualsiasi cartella | `yt-dlp-simple-webm` nella cartella Video di Windows |
| Cookie | Nessuno / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Nessuno |
| Solo audio | NO → `.webm` (video + Opus) / SÌ → `.opus` (`.m4a` se è disponibile solo AAC) | OFF |
| Scarica l'intera playlist | SÌ → l'intera playlist viene salvata in «cartella\nome della playlist\» / NO → solo quel video (un URL di sola playlist dà il primo elemento) | OFF |

In «Mostra dettagli»:

| Voce | Scelte | Predefinito |
| --- | --- | --- |
| Video | VP9 / AV1 / AV2 | AV1 |
| Connessione | Predefinito (automatico) / IPv4 / IPv6 | Predefinito (automatico) |
| Log | Copia / Cancella / Riscarica i componenti | |

- L'avanzamento è mostrato con una barra e un messaggio di una riga.
- «Annulla» interrompe un download in corso (i file parziali vengono eliminati).
- I file si chiamano `Titolo [ID del video].webm`.
- Se alcuni video di una playlist non possono essere salvati, gli altri vengono salvati comunque e il messaggio finale indica quanti non sono riusciti.

### Scelta del formato e ricodifica

1. Vince la **risoluzione più alta** (poi la frequenza dei fotogrammi).
2. Se alla stessa risoluzione ci sono più codec WebM (AV1 / VP9), si preferisce il codec video scelto in «Mostra dettagli». Se non è stato possibile usarlo, il messaggio finale lo indica.
3. Video e audio compatibili con WebM (AV1 / VP9 / Opus) vengono salvati **così come sono, senza ricodifica**.

La ricodifica avviene solo nel raro caso in cui non sia disponibile alcun formato compatibile con WebM.

| Caso | Cosa succede |
| --- | --- |
| Video H.264 ecc. | Ricodificato con il primo encoder disponibile, in questo ordine: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Software VP9 |
| Audio AAC ecc. (con video) | Ricodificato in Opus 128 kbps |
| Audio AAC (solo audio) | Salvato come `.m4a` senza ricodifica |

Dopo una ricodifica, il messaggio finale mostra ad esempio «Ricodificato: H.264 → AV1 (NVIDIA)».

> Se scegli AV2, viene cercato prima AV2. A dicembre 2026 YouTube non offre AV2, quindi di solito viene salvato in AV1.

### Cookie

Scegli un browser per i cookie quando un video richiede l'accesso o quando YouTube chiede di confermare che non sei un bot.
I browser basati su Chromium (Chrome / Edge ecc.) possono non consentire la lettura dei cookie mentre sono aperti o a causa della nuova crittografia (App-Bound Encryption). Per un uso affidabile si consiglia Firefox.

## File

Vengono creati accanto all'exe (se la cartella non è scrivibile, si usa `%LOCALAPPDATA%\yt-dlp-simple-webm`).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … impostazioni (lingua, cartella, cookie, solo audio, playlist, codec, connessione)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (risolve le sfide JavaScript di YouTube)
```

Se un componente è danneggiato, scaricalo di nuovo con «Mostra dettagli» → «Riscarica i componenti».

## Lingue

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Se la lingua di visualizzazione di Windows non è in questo elenco, l'interfaccia viene mostrata in inglese.

## Compilazione

Richiede Rust (stable, toolchain MSVC).

```powershell
.\build-release.ps1
```

Viene creato `target\release\yt-dlp-simple-webm.exe`. Equivale a `cargo build --release`, ma evita che percorsi locali come il tuo nome utente di Windows restino nell'exe.

Le note per sviluppatori (CLI di debug, struttura del codice) sono nel [README in inglese](../README.md#development).

## Licenza

[The Unlicense](../LICENSE) (pubblico dominio). Autore: AV1-Lover

yt-dlp (Unlicense), FFmpeg (build GPL) e Deno (MIT) vengono scaricati durante l'esecuzione, non sono inclusi in questa app e sono soggetti alle rispettive licenze.

L'exe contiene librerie Rust con licenze MIT, Apache-2.0 e altre; le relative note sono in [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
