# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · **Polski** · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

Minimalny interfejs graficzny dla Windows, który za pomocą [yt-dlp](https://github.com/yt-dlp/yt-dlp) zapisuje wideo jako **WebM (VP9 / AV1 / AV2 + Opus)** lub dźwięk jako **Opus**.

- Pojedynczy plik wykonywalny (ok. 6 MB) napisany w Rust + [egui](https://github.com/emilk/egui)
- Przy pierwszym uruchomieniu automatycznie pobiera potrzebne komponenty (yt-dlp / FFmpeg / Deno)
- Automatycznie aktualizuje yt-dlp przy każdym uruchomieniu
- 16 języków interfejsu (zgodnie z językiem Windows; można zmienić w prawym dolnym rogu)

## Użycie

1. Umieść `yt-dlp-simple-webm.exe` w dowolnym folderze i uruchom. Przy pierwszym uruchomieniu pobierane są komponenty (łącznie ok. 200 MB); po zakończeniu status pokazuje „Gotowe”.
2. Wpisz adres URL (lub użyj „Wklej” / Ctrl+V). Kilka adresów oddzielonych spacjami jest pobieranych po kolei.
3. W razie potrzeby zmień folder, ciasteczka lub „Tylko dźwięk”, a następnie kliknij „Pobierz”.

| Ustawienie | Opcje | Domyślnie |
| --- | --- | --- |
| Zapisz w | Dowolny folder | `yt-dlp-simple-webm` w folderze Wideo systemu Windows |
| Ciasteczka | Brak / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Brak |
| Tylko dźwięk | WYŁ. → `.webm` (wideo + Opus) / WŁ. → `.opus` (`.m4a`, gdy dostępny jest tylko AAC) | OFF |
| Pobierz całą playlistę | WŁ. → cała playlista trafia do „folder\nazwa playlisty\” / WYŁ. → tylko to wideo (adres samej playlisty daje pierwszy element) | OFF |

W „Pokaż szczegóły”:

| Ustawienie | Opcje | Domyślnie |
| --- | --- | --- |
| Wideo | VP9 / AV1 / AV2 | AV1 |
| Połączenie | Domyślne (automatycznie) / IPv4 / IPv6 | Domyślne (automatycznie) |
| Dziennik | Kopiuj / Wyczyść / Pobierz komponenty ponownie | |

- Postęp jest pokazywany jako pasek i jednowierszowy komunikat.
- „Anuluj” zatrzymuje trwające pobieranie (niekompletne pliki są usuwane).
- Pliki mają nazwy `Tytuł [ID wideo].webm`.
- Jeśli części filmów z playlisty nie da się zapisać, pozostałe i tak są zapisywane, a komunikat końcowy podaje liczbę nieudanych.

### Wybór formatu i ponowne kodowanie

1. Wygrywa **najwyższa rozdzielczość** (potem liczba klatek na sekundę).
2. Gdy w tej samej rozdzielczości jest kilka kodeków WebM (AV1 / VP9), preferowany jest kodek wideo wybrany w „Pokaż szczegóły”. Jeśli nie dało się go użyć, komunikat końcowy o tym informuje.
3. Wideo i dźwięk zgodne z WebM (AV1 / VP9 / Opus) są zapisywane **bez zmian, bez ponownego kodowania**.

Ponowne kodowanie następuje tylko w rzadkim przypadku, gdy nie ma żadnego formatu zgodnego z WebM.

| Sytuacja | Co się dzieje |
| --- | --- |
| Wideo w H.264 itp. | Kodowane ponownie pierwszym dostępnym koderem, w tej kolejności: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → programowy VP9 |
| Dźwięk w AAC itp. (z wideo) | Kodowany ponownie do Opus 128 kb/s |
| Dźwięk w AAC (tylko dźwięk) | Zapisywany jako `.m4a` bez ponownego kodowania |

Po ponownym kodowaniu komunikat końcowy pokazuje np. „Ponownie zakodowano: H.264 → AV1 (NVIDIA)”.

> Po wybraniu AV2 najpierw szukany jest AV2. Według stanu na grudzień 2026 YouTube nie udostępnia AV2, więc zwykle zapisywany jest AV1.

### Ciasteczka

Wybierz przeglądarkę do ciasteczek, gdy film wymaga zalogowania lub YouTube prosi o potwierdzenie, że nie jesteś botem.
Przeglądarki oparte na Chromium (Chrome / Edge itp.) mogą nie udostępniać ciasteczek, gdy są uruchomione, lub z powodu nowego szyfrowania (App-Bound Encryption). Do niezawodnego użycia zalecany jest Firefox.

## Pliki

Obok pliku exe tworzone są następujące elementy (jeśli folder nie jest zapisywalny, używany jest `%LOCALAPPDATA%\yt-dlp-simple-webm`).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … ustawienia (język, folder, ciasteczka, tylko dźwięk, playlista, kodek, połączenie)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (rozwiązuje wyzwania JavaScript YouTube)
```

Jeśli komponent jest uszkodzony, pobierz go ponownie przez „Pokaż szczegóły” → „Pobierz komponenty ponownie”.

## Języki

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Jeśli języka Windows nie ma na tej liście, interfejs jest wyświetlany po angielsku.

## Kompilacja

Wymaga Rust (stable, zestaw narzędzi MSVC).

```powershell
.\build-release.ps1
```

Powstaje `target\release\yt-dlp-simple-webm.exe`. To samo co `cargo build --release`, ale lokalne ścieżki, np. nazwa użytkownika Windows, nie trafiają do pliku exe.

Informacje dla programistów (CLI do debugowania, struktura kodu) są w [README po angielsku](../README.md#development).

## Licencja

[The Unlicense](../LICENSE) (domena publiczna). Autor: AV1-Lover

yt-dlp (Unlicense), FFmpeg (wersja GPL) i Deno (MIT) są pobierane podczas działania, nie są dołączone do tej aplikacji i podlegają własnym licencjom.

Plik exe zawiera biblioteki Rust na licencjach MIT, Apache-2.0 i innych; ich informacje licencyjne są w [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
