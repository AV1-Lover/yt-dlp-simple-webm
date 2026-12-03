# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · **Bahasa Indonesia**

Antarmuka grafis minimal untuk Windows yang memakai [yt-dlp](https://github.com/yt-dlp/yt-dlp) untuk menyimpan video sebagai **WebM (VP9 / AV1 / AV2 + Opus)** atau audio sebagai **Opus**.

- Satu berkas exe (sekitar 6 MB) yang dibuat dengan Rust + [egui](https://github.com/emilk/egui)
- Mengunduh komponen yang diperlukan (yt-dlp / FFmpeg / Deno) secara otomatis saat pertama kali dijalankan
- Memperbarui yt-dlp secara otomatis setiap kali aplikasi dijalankan
- 16 bahasa antarmuka (mengikuti bahasa tampilan Windows; dapat diubah di kanan bawah)

## Cara pakai

1. Letakkan `yt-dlp-simple-webm.exe` di folder mana saja lalu jalankan. Saat pertama kali, komponen (total sekitar 200 MB) diunduh; setelah selesai, status menampilkan “Siap”.
2. Masukkan URL (atau gunakan “Tempel” / Ctrl+V). Beberapa URL yang dipisahkan spasi diunduh satu per satu.
3. Bila perlu, ubah folder simpan, cookie, atau “Hanya audio”, lalu tekan “Unduh”.

| Item | Pilihan | Bawaan |
| --- | --- | --- |
| Simpan ke | Folder mana saja | `yt-dlp-simple-webm` di folder Video Windows Anda |
| Cookie | Tidak ada / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Tidak ada |
| Hanya audio | MATI → `.webm` (video + Opus) / NYALA → `.opus` (`.m4a` jika hanya ada AAC) | OFF |
| Unduh seluruh playlist | NYALA → seluruh playlist disimpan ke “folder simpan\nama playlist\” / MATI → hanya video itu (URL yang hanya berupa playlist memberi item pertama) | OFF |

Di “Tampilkan detail”:

| Item | Pilihan | Bawaan |
| --- | --- | --- |
| Video | VP9 / AV1 / AV2 | AV1 |
| Koneksi | Bawaan (otomatis) / IPv4 / IPv6 | Bawaan (otomatis) |
| Log | Salin / Bersihkan / Unduh ulang komponen | |

- Kemajuan ditampilkan dengan bilah kemajuan dan pesan satu baris.
- “Batal” menghentikan unduhan yang sedang berjalan (berkas yang belum selesai dihapus).
- Nama berkas berbentuk `Judul [ID video].webm`.
- Jika sebagian video dalam playlist tidak bisa disimpan, sisanya tetap disimpan dan pesan selesai menampilkan jumlah yang gagal.

### Pemilihan format dan pengodean ulang

1. **Resolusi tertinggi** diutamakan (lalu laju bingkai).
2. Jika pada resolusi yang sama ada beberapa codec WebM (AV1 / VP9), codec video yang dipilih di “Tampilkan detail” diutamakan. Jika tidak bisa dipakai, pesan selesai akan menyebutkannya.
3. Video dan audio yang cocok untuk WebM (AV1 / VP9 / Opus) disimpan **apa adanya, tanpa pengodean ulang**.

Pengodean ulang hanya dilakukan pada kasus langka ketika tidak ada format yang kompatibel dengan WebM.

| Kasus | Yang dilakukan |
| --- | --- |
| Video berupa H.264, dsb. | Dikodekan ulang dengan encoder pertama yang tersedia, dengan urutan ini: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Perangkat lunak VP9 |
| Audio berupa AAC, dsb. (dengan video) | Dikodekan ulang ke Opus 128 kbps |
| Audio berupa AAC (hanya audio) | Disimpan sebagai `.m4a` tanpa pengodean ulang |

Setelah pengodean ulang, pesan selesai menampilkan misalnya “Dikodekan ulang: H.264 → AV1 (NVIDIA)”.

> Jika memilih AV2, AV2 dicoba lebih dulu. Per Desember 2026 YouTube belum menyediakan AV2, jadi biasanya disimpan dalam AV1.

### Cookie

Pilih browser untuk cookie jika video memerlukan login, atau jika YouTube meminta Anda mengonfirmasi bahwa Anda bukan bot.
Browser berbasis Chromium (Chrome / Edge, dsb.) mungkin tidak mengizinkan cookie dibaca saat sedang berjalan atau karena enkripsi barunya (App-Bound Encryption). Firefox disarankan agar andal.

## Berkas

Berikut ini dibuat di samping exe (jika folder itu tidak dapat ditulis, `%LOCALAPPDATA%\yt-dlp-simple-webm` yang dipakai).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … pengaturan (bahasa, folder simpan, cookie, hanya audio, playlist, codec, koneksi)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (menyelesaikan tantangan JavaScript YouTube)
```

Jika sebuah komponen rusak, unduh lagi lewat “Tampilkan detail” → “Unduh ulang komponen”.

## Bahasa

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Jika bahasa tampilan Windows tidak ada dalam daftar ini, antarmuka ditampilkan dalam bahasa Inggris.

## Build

Memerlukan Rust (stable, toolchain MSVC).

```powershell
.\build-release.ps1
```

Perintah ini membuat `target\release\yt-dlp-simple-webm.exe`. Sama dengan `cargo build --release`, tetapi mencegah jalur lokal seperti nama pengguna Windows Anda tersimpan di dalam exe.

Catatan untuk pengembang (CLI debug, struktur kode sumber) ada di [README bahasa Inggris](../README.md#development).

## Lisensi

[The Unlicense](../LICENSE) (domain publik). Pembuat: AV1-Lover

yt-dlp (Unlicense), FFmpeg (build GPL), dan Deno (MIT) diunduh saat aplikasi berjalan, tidak disertakan dalam aplikasi ini, dan tunduk pada lisensinya masing-masing.

Exe berisi pustaka Rust berlisensi MIT, Apache-2.0, dan lainnya; pemberitahuannya ada di [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
