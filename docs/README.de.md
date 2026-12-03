# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

Eine minimale Windows-Oberfläche für [yt-dlp](https://github.com/yt-dlp/yt-dlp), die Videos als **WebM (VP9 / AV1 / AV2 + Opus)** oder Audio als **Opus** speichert.

- Eine einzelne EXE-Datei (ca. 6 MB), gebaut mit Rust + [egui](https://github.com/emilk/egui)
- Lädt die benötigten Komponenten (yt-dlp / FFmpeg / Deno) beim ersten Start automatisch herunter
- Aktualisiert yt-dlp automatisch bei jedem Start
- 16 Sprachen (folgt der Windows-Anzeigesprache; unten rechts umschaltbar)

## Verwendung

1. Lege `yt-dlp-simple-webm.exe` in einen beliebigen Ordner und starte sie. Beim ersten Start werden die Komponenten (insgesamt ca. 200 MB) heruntergeladen; danach zeigt der Status „Bereit“.
2. Gib eine URL ein (oder nutze „Einfügen“ / Strg+V). Mehrere durch Leerzeichen getrennte URLs werden nacheinander heruntergeladen.
3. Ändere bei Bedarf Speicherort, Cookies oder „Nur Audio“ und klicke auf „Herunterladen“.

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Speichern in | Beliebiger Ordner | `yt-dlp-simple-webm` in deinem Windows-Ordner „Videos“ |
| Cookies | Keine / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Keine |
| Nur Audio | AUS → `.webm` (Video + Opus) / AN → `.opus` (`.m4a`, wenn nur AAC verfügbar ist) | OFF |
| Ganze Playlist herunterladen | AN → die ganze Playlist wird in „Speicherort\Playlist-Name\“ gespeichert / AUS → nur dieses Video (eine reine Playlist-URL liefert den ersten Eintrag) | OFF |

Unter „Details anzeigen“:

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Video | VP9 / AV1 / AV2 | AV1 |
| Verbindung | Standard (automatisch) / IPv4 / IPv6 | Standard (automatisch) |
| Protokoll | Kopieren / Leeren / Komponenten neu laden | |

- Der Fortschritt wird als Balken und einzeilige Meldung angezeigt.
- „Abbrechen“ stoppt einen laufenden Download (unvollständige Dateien werden gelöscht).
- Dateien heißen `Titel [Video-ID].webm`.
- Wenn einige Videos einer Playlist nicht gespeichert werden können, werden die übrigen trotzdem gespeichert und die Abschlussmeldung zeigt, wie viele fehlgeschlagen sind.

### Formatauswahl und Neukodierung

1. Die **höchste Auflösung** gewinnt (danach die Bildrate).
2. Gibt es bei gleicher Auflösung mehrere WebM-Codecs (AV1 / VP9), wird der unter „Details anzeigen“ gewählte Videocodec bevorzugt. Konnte er nicht verwendet werden, steht das in der Abschlussmeldung.
3. Video und Audio, die in WebM passen (AV1 / VP9 / Opus), werden **unverändert, ohne Neukodierung** gespeichert.

Neu kodiert wird nur im seltenen Fall, dass kein WebM-kompatibles Format verfügbar ist.

| Fall | Was passiert |
| --- | --- |
| Video ist H.264 o. Ä. | Neukodierung mit dem ersten verfügbaren Encoder in dieser Reihenfolge: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Software- VP9 |
| Audio ist AAC o. Ä. (mit Video) | Neukodierung zu Opus 128 kbit/s |
| Audio ist AAC (nur Audio) | Wird ohne Neukodierung als `.m4a` gespeichert |

Nach einer Neukodierung zeigt die Abschlussmeldung z. B. „Neu kodiert: H.264 → AV1 (NVIDIA)“.

> Bei Auswahl von AV2 wird zuerst AV2 gesucht. Stand Dezember 2026 bietet YouTube kein AV2 an, daher wird meist AV1 gespeichert.

### Cookies

Wähle einen Browser für Cookies, wenn ein Video eine Anmeldung erfordert oder YouTube dich auffordert, zu bestätigen, dass du kein Bot bist.
Chromium-basierte Browser (Chrome / Edge usw.) geben Cookies möglicherweise nicht heraus, solange sie laufen, oder wegen ihrer neueren Verschlüsselung (App-Bound Encryption). Für zuverlässige Nutzung wird Firefox empfohlen.

## Dateien

Folgendes wird neben der EXE-Datei angelegt (ist der Ordner nicht beschreibbar, wird `%LOCALAPPDATA%\yt-dlp-simple-webm` verwendet).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … Einstellungen (Sprache, Speicherort, Cookies, nur Audio, Playlist, Codec, Verbindung)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (löst die JavaScript-Challenges von YouTube)
```

Ist eine Komponente beschädigt, lade sie über „Details anzeigen“ → „Komponenten neu laden“ erneut.

## Sprachen

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Ist die Windows-Anzeigesprache nicht in dieser Liste, wird die Oberfläche auf Englisch angezeigt.

## Kompilieren

Benötigt Rust (stable, MSVC-Toolchain).

```powershell
.\build-release.ps1
```

Dadurch entsteht `target\release\yt-dlp-simple-webm.exe`. Das entspricht `cargo build --release`, hält aber lokale Pfade wie deinen Windows-Benutzernamen aus der EXE-Datei heraus.

Hinweise für Entwickler (Debug-CLI, Aufbau des Quellcodes) stehen in der [englischen README](../README.md#development).

## Lizenz

[The Unlicense](../LICENSE) (gemeinfrei). Autor: AV1-Lover

yt-dlp (Unlicense), FFmpeg (GPL-Build) und Deno (MIT) werden zur Laufzeit heruntergeladen, sind nicht in dieser App enthalten und unterliegen ihren eigenen Lizenzen.

Die EXE-Datei enthält Rust-Bibliotheken unter MIT-, Apache-2.0- und weiteren Lizenzen; ihre Hinweise stehen in [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
