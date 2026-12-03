# yt-dlp Simple WebM

[English](../README.md) · **日本語** · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

[yt-dlp](https://github.com/yt-dlp/yt-dlp) を使って動画を **WebM（VP9 / AV1 / AV2 + Opus）** または **Opus 音声** として保存する、必要最低限の機能だけを持つ Windows 向け GUI です。

- Rust + [egui](https://github.com/emilk/egui) 製の単体 exe（約 6 MB）
- 初回起動時に必要なコンポーネント（yt-dlp / FFmpeg / Deno）を自動で取得
- yt-dlp は起動のたびに自動更新
- 16 言語対応（Windows の表示言語を自動判別、画面右下で切り替え可能）

## 使い方

1. `yt-dlp-simple-webm.exe` を任意のフォルダに置いて起動します。初回はコンポーネントのダウンロード（合計 約 200 MB）が行われ、完了すると「準備完了」になります。
2. URL を入力（または「貼り付け」/ Ctrl+V）します。スペースで区切って複数の URL を入れると順番に保存します。
3. 必要に応じて保存先・Cookie・「音声のみ」を選び、「ダウンロード」を押します。

| 項目 | 選択肢 | 既定値 |
| --- | --- | --- |
| 保存先 | 任意のフォルダ | Windows の「ビデオ」フォルダ内の `yt-dlp-simple-webm` |
| Cookie | なし / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | なし |
| 音声のみ | OFF → `.webm`（映像 + Opus）/ ON → `.opus`（AAC しか無い場合は `.m4a`） | OFF |
| プレイリストをまとめてダウンロード | ON → プレイリスト全体を「保存先\プレイリスト名\」に保存 / OFF → その動画だけ（プレイリストだけの URL は先頭の 1 本） | OFF |

「詳細を表示」で開く欄:

| 項目 | 選択肢 | 既定値 |
| --- | --- | --- |
| 映像 | VP9 / AV1 / AV2 | AV1 |
| 接続方法 | 指定なし (デフォルト) / IPv4 / IPv6 | 指定なし (デフォルト) |
| ログ | コピー / クリア / コンポーネントを再取得 | |

- 進捗は進捗バーと 1 行のメッセージで表示します。
- ダウンロード中は「中止」ボタンで停止できます（途中のファイルは削除されます）。
- 保存ファイル名は `タイトル [動画ID].webm` です。
- プレイリストの一部の動画を保存できなかった場合は、残りを保存したうえで完了メッセージに失敗した件数を表示します。

### 形式の選び方と再エンコード

1. **解像度が最大のもの**を優先します（次にフレームレート）。
2. 同じ解像度に複数の WebM 対応コーデック（AV1 / VP9）があるときは、「詳細を表示」で選んだ映像コーデックを優先します。選んだコーデックを使えなかった場合は完了メッセージに表示します。
3. 映像・音声とも、WebM に入るもの（AV1 / VP9 / Opus）は**再エンコードせずそのまま**保存します。

まれに WebM に入らない形式しか無い場合だけ、再エンコードします。

| 状況 | 処理 |
| --- | --- |
| 映像が H.264 など | 次の順で、使える最初のエンコーダーで再エンコード: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → ソフトウェア VP9 |
| 音声が AAC など（映像あり） | Opus 128 kbps に再エンコード |
| 音声が AAC（音声のみ） | 再エンコードせず `.m4a` で保存 |

再エンコードした場合は完了メッセージに「再エンコード: H.264 → AV1 (NVIDIA)」のように表示します。

> AV2 を選んだ場合は AV2 を最優先で探します。2026 年 12 月時点で YouTube は AV2 を配信していないため、通常は AV1 で保存されます。

### Cookie について

ログインが必要な動画や、「ボットではないことを確認」と表示される場合はブラウザの Cookie を指定してください。
Chromium 系ブラウザ（Chrome / Edge など）は、起動中や、新しい暗号化方式（App-Bound Encryption）のために Cookie を読み取れないことがあります。確実に使いたい場合は Firefox をおすすめします。

## ファイルの配置

exe と同じフォルダに以下を作成します（書き込めない場所に置いた場合は `%LOCALAPPDATA%\yt-dlp-simple-webm` を使用）。

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … 設定（言語・保存先・Cookie・音声のみ・プレイリスト・コーデック・接続方法）
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (YouTube の JS チャレンジ解決用)
```

コンポーネントが壊れた場合は「詳細を表示」→「コンポーネントを再取得」で取り直せます。

## 対応言語

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Windows の表示言語がこの一覧に無い場合は、英語で表示します。

## ビルド

Rust（stable, MSVC ツールチェーン）が必要です。

```powershell
.\build-release.ps1
```

`target\release\yt-dlp-simple-webm.exe` が生成されます（`cargo build --release` と同じですが、ビルドした PC のユーザー名などのパスが exe に残らないようにしています）。

## 開発者向け

デバッグビルドでは GUI を使わずに動作確認できます。

```powershell
cargo run -- --cli "https://www.youtube.com/watch?v=jNQXAC9IVRw" av1
```

2 番目の引数は `vp9` / `av1` / `av2` / `audio`、3 番目にはブラウザ名（Cookie 用）を指定できます。
デバッグビルドでは次の環境変数も使えます。

| 変数 | 効果 |
| --- | --- |
| `YSW_FORMAT` | 形式指定（`-f`）を上書き。例: `bv[vcodec^=avc1]+ba[acodec^=mp4a]`（再エンコードの確認用） |
| `YSW_PLAYLIST=1` | プレイリスト ON |
| `YSW_EXTRA` | yt-dlp への追加オプション。例: `--playlist-items 1-2` |

- 画面の翻訳は [src/i18n.rs](../src/i18n.rs) にあります。各言語は同じ長さの配列なので、文字列の過不足はコンパイルエラーになります。
- README は [tools/readme_gen.py](../tools/readme_gen.py) で生成しています（画面の文言は `src/i18n.rs` から取得）。
- アイコンはビルド時に [src/icon.rs](../src/icon.rs) から生成して埋め込みます。

| ファイル | 内容 |
| --- | --- |
| `src/app.rs` | 画面とイベント処理 |
| `src/components.rs` | yt-dlp / FFmpeg / Deno の取得・展開・更新 |
| `src/download.rs` | yt-dlp の引数生成（形式の選択）、出力の解析、中止処理 |
| `src/encode.rs` | WebM に入らない映像・音声の再エンコード |
| `src/i18n.rs` | 翻訳と OS 言語の判別 |
| `src/fonts.rs` | 言語に合わせた Windows フォントの読み込み |
| `src/settings.rs` | 設定の保存・読み込み、コーデック定義 |
| `src/events.rs` | ワーカースレッドから画面への通知 |

## ライセンス

[The Unlicense](../LICENSE)（パブリックドメイン）。作者: AV1-Lover

自動取得される yt-dlp（Unlicense）、FFmpeg（GPL ビルド）、Deno（MIT）は本アプリに同梱しておらず、それぞれのライセンスに従います。

exe には MIT・Apache-2.0 などのライセンスの Rust ライブラリが含まれます。それらの表記は [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt) にあります。
