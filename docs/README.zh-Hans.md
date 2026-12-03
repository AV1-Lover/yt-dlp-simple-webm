# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · **简体中文** · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

一个只保留最基本功能的 Windows 图形界面，使用 [yt-dlp](https://github.com/yt-dlp/yt-dlp) 将视频保存为 **WebM（VP9 / AV1 / AV2 + Opus）**，或将音频保存为 **Opus**。

- 使用 Rust + [egui](https://github.com/emilk/egui) 制作的单个 exe（约 6 MB）
- 首次启动时自动下载所需组件（yt-dlp / FFmpeg / Deno）
- 每次启动时自动更新 yt-dlp
- 支持 16 种界面语言（跟随 Windows 显示语言，可在右下角切换）

## 使用方法

1. 将 `yt-dlp-simple-webm.exe` 放在任意文件夹中并运行。首次启动会下载组件（共约 200 MB），完成后状态显示为“就绪”。
2. 输入 URL（或使用“粘贴”/ Ctrl+V）。用空格分隔多个 URL 时会依次下载。
3. 根据需要选择保存位置、Cookie 和“仅音频”，然后点击“下载”。

| 项目 | 选项 | 默认值 |
| --- | --- | --- |
| 保存到 | 任意文件夹 | Windows“视频”文件夹中的 `yt-dlp-simple-webm` |
| Cookie | 无 / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | 无 |
| 仅音频 | 关 → `.webm`（视频 + Opus）/ 开 → `.opus`（只有 AAC 时为 `.m4a`） | OFF |
| 下载整个播放列表 | 开 → 将整个播放列表保存到“保存位置\播放列表名称\” / 关 → 只保存该视频（仅含播放列表的 URL 保存第一个） | OFF |

点击“显示详细信息”后显示：

| 项目 | 选项 | 默认值 |
| --- | --- | --- |
| 视频 | VP9 / AV1 / AV2 | AV1 |
| 连接方式 | 不指定（默认） / IPv4 / IPv6 | 不指定（默认） |
| 日志 | 复制 / 清除 / 重新下载组件 | |

- 进度以进度条和一行消息显示。
- 下载过程中可以点击“取消”停止（未完成的文件会被删除）。
- 文件名为 `标题 [视频ID].webm`。
- 如果播放列表中有部分视频无法保存，其余视频仍会保存，完成消息中会显示失败的数量。

### 格式选择与重新编码

1. 优先选择**分辨率最高**的格式（其次是帧率）。
2. 同一分辨率下有多种 WebM 编码（AV1 / VP9）时，优先使用在“显示详细信息”中选择的视频编码。如果无法使用所选编码，完成消息中会注明。
3. 能放入 WebM 的视频和音频（AV1 / VP9 / Opus）会**直接保存，不重新编码**。

只有在极少数没有 WebM 兼容格式的情况下才会重新编码。

| 情况 | 处理 |
| --- | --- |
| 视频为 H.264 等 | 按以下顺序使用第一个可用的编码器重新编码: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → 软件 VP9 |
| 音频为 AAC 等（有视频） | 重新编码为 Opus 128 kbps |
| 音频为 AAC（仅音频） | 不重新编码，保存为 `.m4a` |

重新编码后，完成消息中会显示例如“已重新编码：H.264 → AV1 (NVIDIA)”。

> 选择 AV2 时会优先查找 AV2。截至 2026 年 12 月，YouTube 尚未提供 AV2，因此通常会保存为 AV1。

### 关于 Cookie

对于需要登录的视频，或出现“确认您不是机器人”的提示时，请选择用于 Cookie 的浏览器。
Chromium 系浏览器（Chrome / Edge 等）在运行时或由于新的加密方式（App-Bound Encryption）可能无法读取 Cookie。如需稳定使用，推荐 Firefox。

## 文件位置

以下文件会创建在 exe 所在的文件夹中（如果该文件夹不可写，则使用 `%LOCALAPPDATA%\yt-dlp-simple-webm`）。

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … 设置（语言、保存位置、Cookie、仅音频、播放列表、编码、连接方式）
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (用于解决 YouTube 的 JavaScript 验证)
```

组件损坏时，可通过“显示详细信息”→“重新下载组件”重新获取。

## 支持的语言

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

如果 Windows 显示语言不在此列表中，界面将以英语显示。

## 构建

需要 Rust（stable，MSVC 工具链）。

```powershell
.\build-release.ps1
```

会生成 `target\release\yt-dlp-simple-webm.exe`。与 `cargo build --release` 相同，但不会在 exe 中留下 Windows 用户名等本地路径。

开发者说明（调试用命令行、源代码结构）请参阅[英文 README](../README.md#development)。

## 许可证

[The Unlicense](../LICENSE)（公有领域）。作者: AV1-Lover

yt-dlp（Unlicense）、FFmpeg（GPL 版本）和 Deno（MIT）在运行时下载，不随本应用分发，并遵循各自的许可证。

exe 中包含采用 MIT、Apache-2.0 等许可证的 Rust 库，其许可声明见 [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt)。
