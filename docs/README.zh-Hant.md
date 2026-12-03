# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · **繁體中文** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

一個只保留最基本功能的 Windows 圖形介面，使用 [yt-dlp](https://github.com/yt-dlp/yt-dlp) 將影片儲存為 **WebM（VP9 / AV1 / AV2 + Opus）**，或將音訊儲存為 **Opus**。

- 使用 Rust + [egui](https://github.com/emilk/egui) 製作的單一 exe（約 6 MB）
- 首次啟動時自動下載所需元件（yt-dlp / FFmpeg / Deno）
- 每次啟動時自動更新 yt-dlp
- 支援 16 種介面語言（依 Windows 顯示語言自動選擇，可在右下角切換）

## 使用方式

1. 將 `yt-dlp-simple-webm.exe` 放在任意資料夾中並執行。首次啟動會下載元件（共約 200 MB），完成後狀態會顯示「就緒」。
2. 輸入網址（或使用「貼上」/ Ctrl+V）。以空格分隔多個網址時會依序下載。
3. 視需要選擇儲存位置、Cookie 與「僅音訊」，然後按「下載」。

| 項目 | 選項 | 預設值 |
| --- | --- | --- |
| 儲存位置 | 任意資料夾 | Windows「影片」資料夾中的 `yt-dlp-simple-webm` |
| Cookie | 無 / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | 無 |
| 僅音訊 | 關 → `.webm`（影片 + Opus）/ 開 → `.opus`（只有 AAC 時為 `.m4a`） | OFF |
| 下載整個播放清單 | 開 → 將整個播放清單儲存到「儲存位置\播放清單名稱\」 / 關 → 只儲存該影片（只含播放清單的網址會儲存第一部） | OFF |

按「顯示詳細資訊」後顯示：

| 項目 | 選項 | 預設值 |
| --- | --- | --- |
| 影片 | VP9 / AV1 / AV2 | AV1 |
| 連線方式 | 不指定（預設） / IPv4 / IPv6 | 不指定（預設） |
| 記錄 | 複製 / 清除 / 重新下載元件 | |

- 進度以進度列和一行訊息顯示。
- 下載中可以按「取消」停止（未完成的檔案會被刪除）。
- 檔名為 `標題 [影片ID].webm`。
- 若播放清單中有部分影片無法儲存，其餘影片仍會儲存，完成訊息會顯示失敗的數量。

### 格式選擇與重新編碼

1. 優先選擇**解析度最高**的格式（其次是影格率）。
2. 同一解析度有多種 WebM 編碼（AV1 / VP9）時，優先使用在「顯示詳細資訊」中選擇的影片編碼。若無法使用所選編碼，完成訊息中會註明。
3. 可放入 WebM 的影片與音訊（AV1 / VP9 / Opus）會**直接儲存，不重新編碼**。

只有在極少數沒有 WebM 相容格式的情況下才會重新編碼。

| 情況 | 處理 |
| --- | --- |
| 影片為 H.264 等 | 依下列順序使用第一個可用的編碼器重新編碼: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → 軟體 VP9 |
| 音訊為 AAC 等（有影片） | 重新編碼為 Opus 128 kbps |
| 音訊為 AAC（僅音訊） | 不重新編碼，儲存為 `.m4a` |

重新編碼後，完成訊息會顯示例如「已重新編碼：H.264 → AV1 (NVIDIA)」。

> 選擇 AV2 時會優先尋找 AV2。截至 2026 年 12 月，YouTube 尚未提供 AV2，因此通常會儲存為 AV1。

### 關於 Cookie

對於需要登入的影片，或出現「確認您不是機器人」的提示時，請選擇用於 Cookie 的瀏覽器。
Chromium 系瀏覽器（Chrome / Edge 等）在執行中或因新的加密方式（App-Bound Encryption）可能無法讀取 Cookie。如需穩定使用，建議使用 Firefox。

## 檔案位置

以下檔案會建立在 exe 所在的資料夾中（若該資料夾無法寫入，則使用 `%LOCALAPPDATA%\yt-dlp-simple-webm`）。

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … 設定（語言、儲存位置、Cookie、僅音訊、播放清單、編碼、連線方式）
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (用於解決 YouTube 的 JavaScript 驗證)
```

元件損壞時，可透過「顯示詳細資訊」→「重新下載元件」重新取得。

## 支援的語言

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

若 Windows 顯示語言不在此清單中，介面將以英文顯示。

## 建置

需要 Rust（stable，MSVC 工具鏈）。

```powershell
.\build-release.ps1
```

會產生 `target\release\yt-dlp-simple-webm.exe`。與 `cargo build --release` 相同，但不會在 exe 中留下 Windows 使用者名稱等本機路徑。

開發者說明（除錯用命令列、原始碼結構）請參閱[英文 README](../README.md#development)。

## 授權

[The Unlicense](../LICENSE)（公眾領域）。作者: AV1-Lover

yt-dlp（Unlicense）、FFmpeg（GPL 版本）與 Deno（MIT）於執行時下載，不隨本應用程式散布，並遵循各自的授權。

exe 中包含採用 MIT、Apache-2.0 等授權的 Rust 函式庫，其授權聲明請見 [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt)。
