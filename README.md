# yt-dlp Simple WebM

**English** · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-Hans.md) · [繁體中文](docs/README.zh-Hant.md) · [한국어](docs/README.ko.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Português](docs/README.pt.md) · [Italiano](docs/README.it.md) · [Русский](docs/README.ru.md) · [Українська](docs/README.uk.md) · [Polski](docs/README.pl.md) · [Türkçe](docs/README.tr.md) · [Tiếng Việt](docs/README.vi.md) · [Bahasa Indonesia](docs/README.id.md)

A minimal Windows GUI for [yt-dlp](https://github.com/yt-dlp/yt-dlp) that saves videos as **WebM (VP9 / AV1 / AV2 + Opus)** or audio as **Opus**.

- A single executable (about 6 MB) built with Rust + [egui](https://github.com/emilk/egui)
- Downloads the required components (yt-dlp / FFmpeg / Deno) automatically on first launch
- Updates yt-dlp automatically every time the app starts
- 16 UI languages (follows the Windows display language; can be changed at the bottom right)

## Usage

1. Put `yt-dlp-simple-webm.exe` in any folder and run it. On first launch the components (about 200 MB in total) are downloaded; when finished, the status shows “Ready”.
2. Enter a URL (or use “Paste” / Ctrl+V). Several URLs separated by spaces are downloaded one after another.
3. Change the save folder, cookies or “Audio only” if needed, then press “Download”.

| Item | Options | Default |
| --- | --- | --- |
| Save to | Any folder | `yt-dlp-simple-webm` in your Windows Videos folder |
| Cookies | None / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | None |
| Audio only | OFF → `.webm` (video + Opus) / ON → `.opus` (`.m4a` if only AAC is available) | OFF |
| Download whole playlist | ON → the whole playlist is saved to “save folder\playlist name\” / OFF → only that video (a playlist-only URL gives its first entry) | OFF |

Under “Show details”:

| Item | Options | Default |
| --- | --- | --- |
| Video | VP9 / AV1 / AV2 | AV1 |
| Connection | Default (automatic) / IPv4 / IPv6 | Default (automatic) |
| Log | Copy / Clear / Re-download components | |

- Progress is shown as a progress bar and a one-line message.
- “Cancel” stops a running download (partial files are deleted).
- Files are named `Title [video ID].webm`.
- If some videos of a playlist cannot be saved, the rest are still saved and the completion message shows how many failed.

### Format selection and re-encoding

1. The **highest resolution** wins (then the frame rate).
2. When several WebM codecs (AV1 / VP9) exist at the same resolution, the video codec chosen under “Show details” is preferred. If it could not be used, the completion message says so.
3. Video and audio that fit in WebM (AV1 / VP9 / Opus) are saved **as they are, without re-encoding**.

Re-encoding happens only in the rare case that no WebM-compatible format is available.

| Case | What happens |
| --- | --- |
| Video is H.264 etc. | Re-encoded with the first available encoder, in this order: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Software VP9 |
| Audio is AAC etc. (with video) | Re-encoded to Opus 128 kbps |
| Audio is AAC (audio only) | Saved as `.m4a` without re-encoding |

After re-encoding, the completion message shows e.g. “Re-encoded: H.264 → AV1 (NVIDIA)”.

> When AV2 is chosen, AV2 is tried first. As of December 2026 YouTube does not offer AV2, so AV1 is usually saved instead.

### Cookies

Choose a browser for cookies when a video needs a login, or when YouTube asks you to sign in to confirm you are not a bot.
Chromium-based browsers (Chrome / Edge etc.) may refuse to give out cookies while running or because of their newer encryption (App-Bound Encryption). Firefox is recommended for reliable use.

## Files

These are created next to the exe (if that folder is not writable, `%LOCALAPPDATA%\yt-dlp-simple-webm` is used instead).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … settings (language, save folder, cookies, audio only, playlist, codec, connection)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (solves YouTube's JavaScript challenges)
```

If a component is broken, get it again with “Show details” → “Re-download components”.

## Languages

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

If the Windows display language is not in this list, the UI is shown in English.

## Build

Requires Rust (stable, MSVC toolchain).

```powershell
.\build-release.ps1
```

This creates `target\release\yt-dlp-simple-webm.exe`. It is the same as `cargo build --release`, but keeps local paths such as your Windows user name out of the exe.

## Development

Debug builds can be tested without the GUI:

```powershell
cargo run -- --cli "https://www.youtube.com/watch?v=jNQXAC9IVRw" av1
```

The second argument is `vp9` / `av1` / `av2` / `audio`; the third is an optional browser name for cookies.
Debug builds also read these environment variables:

| Variable | Effect |
| --- | --- |
| `YSW_FORMAT` | Replaces the format selector (`-f`), e.g. `bv[vcodec^=avc1]+ba[acodec^=mp4a]` to test re-encoding |
| `YSW_PLAYLIST=1` | Turns on the playlist option |
| `YSW_EXTRA` | Extra yt-dlp options, e.g. `--playlist-items 1-2` |

- UI translations are in [src/i18n.rs](src/i18n.rs). Every language is a fixed-size array, so a missing or extra string is a compile error.
- The READMEs are generated by [tools/readme_gen.py](tools/readme_gen.py) (UI labels are taken from `src/i18n.rs`).
- The icon is drawn by [src/icon.rs](src/icon.rs) and embedded at build time.

| File | Purpose |
| --- | --- |
| `src/app.rs` | Window and event handling |
| `src/components.rs` | Downloading, extracting and updating yt-dlp / FFmpeg / Deno |
| `src/download.rs` | yt-dlp arguments (format selection), output parsing, cancelling |
| `src/encode.rs` | Re-encoding video/audio that WebM cannot hold |
| `src/i18n.rs` | Translations and OS language detection |
| `src/fonts.rs` | Loading Windows fonts for the UI language |
| `src/settings.rs` | Saving/loading settings, codec definitions |
| `src/events.rs` | Messages from worker threads to the window |

## License

[The Unlicense](LICENSE) (public domain). Author: AV1-Lover

yt-dlp (Unlicense), FFmpeg (GPL build) and Deno (MIT) are downloaded at runtime, are not bundled with this app, and are covered by their own licenses.

The exe contains Rust libraries under MIT, Apache-2.0 and other licenses; their notices are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
