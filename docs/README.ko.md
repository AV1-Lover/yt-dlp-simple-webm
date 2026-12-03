# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · **한국어** · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

[yt-dlp](https://github.com/yt-dlp/yt-dlp)를 사용해 동영상을 **WebM(VP9 / AV1 / AV2 + Opus)** 으로, 오디오를 **Opus** 로 저장하는, 꼭 필요한 기능만 갖춘 Windows용 GUI입니다.

- Rust + [egui](https://github.com/emilk/egui)로 만든 단일 exe(약 6 MB)
- 처음 실행할 때 필요한 구성 요소(yt-dlp / FFmpeg / Deno)를 자동으로 받음
- yt-dlp는 실행할 때마다 자동 업데이트
- 16개 언어 지원(Windows 표시 언어를 따르며, 오른쪽 아래에서 변경 가능)

## 사용 방법

1. `yt-dlp-simple-webm.exe`를 원하는 폴더에 두고 실행합니다. 처음에는 구성 요소(총 약 200 MB)를 받으며, 끝나면 상태가 “준비 완료”로 바뀝니다.
2. URL을 입력합니다(또는 “붙여넣기” / Ctrl+V). 여러 URL을 공백으로 구분해 넣으면 차례로 저장합니다.
3. 필요하면 저장 위치, 쿠키, “오디오만”를 고른 뒤 “다운로드”를 누릅니다.

| 항목 | 선택지 | 기본값 |
| --- | --- | --- |
| 저장 위치 | 원하는 폴더 | Windows “동영상” 폴더 안의 `yt-dlp-simple-webm` |
| 쿠키 | 없음 / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | 없음 |
| 오디오만 | 끔 → `.webm`(영상 + Opus) / 켬 → `.opus`(AAC만 있으면 `.m4a`) | OFF |
| 재생목록 전체 다운로드 | 켬 → 재생목록 전체를 “저장 위치\재생목록 이름\”에 저장 / 끔 → 해당 동영상만(재생목록만 있는 URL은 첫 번째 항목) | OFF |

“자세히 표시”를 누르면 나타나는 항목:

| 항목 | 선택지 | 기본값 |
| --- | --- | --- |
| 영상 | VP9 / AV1 / AV2 | AV1 |
| 연결 방식 | 지정 안 함 (기본값) / IPv4 / IPv6 | 지정 안 함 (기본값) |
| 로그 | 복사 / 지우기 / 구성 요소 다시 받기 | |

- 진행 상황은 진행 막대와 한 줄 메시지로 표시됩니다.
- 다운로드 중에는 “취소”으로 멈출 수 있습니다(중간 파일은 삭제됩니다).
- 파일 이름은 `제목 [동영상 ID].webm`입니다.
- 재생목록의 일부 동영상을 저장하지 못하면 나머지는 저장하고, 완료 메시지에 실패한 개수를 표시합니다.

### 형식 선택과 재인코딩

1. **해상도가 가장 높은 것**을 우선합니다(그다음은 프레임 레이트).
2. 같은 해상도에 WebM 코덱(AV1 / VP9)이 여러 개 있으면 “자세히 표시”에서 고른 영상 코덱을 우선합니다. 고른 코덱을 쓸 수 없었으면 완료 메시지에 표시합니다.
3. WebM에 들어가는 영상·오디오(AV1 / VP9 / Opus)는 **재인코딩하지 않고 그대로** 저장합니다.

WebM과 호환되는 형식이 없는 드문 경우에만 재인코딩합니다.

| 상황 | 처리 |
| --- | --- |
| 영상이 H.264 등 | 다음 순서로, 사용할 수 있는 첫 번째 인코더로 재인코딩: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → 소프트웨어 VP9 |
| 오디오가 AAC 등(영상 있음) | Opus 128 kbps로 재인코딩 |
| 오디오가 AAC(오디오만) | 재인코딩하지 않고 `.m4a`로 저장 |

재인코딩한 경우 완료 메시지에 “재인코딩함: H.264 → AV1 (NVIDIA)”처럼 표시합니다.

> AV2를 고르면 AV2를 가장 먼저 찾습니다. 2026년 12월 현재 YouTube는 AV2를 제공하지 않으므로 보통 AV1로 저장됩니다.

### 쿠키

로그인이 필요한 동영상이거나 “봇이 아님을 확인” 메시지가 나오면 쿠키를 가져올 브라우저를 선택하세요.
Chromium 계열 브라우저(Chrome / Edge 등)는 실행 중이거나 새로운 암호화 방식(App-Bound Encryption) 때문에 쿠키를 읽지 못할 수 있습니다. 안정적으로 쓰려면 Firefox를 권장합니다.

## 파일 위치

exe와 같은 폴더에 다음을 만듭니다(쓸 수 없는 폴더이면 `%LOCALAPPDATA%\yt-dlp-simple-webm`을 사용).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … 설정(언어, 저장 위치, 쿠키, 오디오만, 재생목록, 코덱, 연결 방식)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (YouTube의 JavaScript 챌린지 해결용)
```

구성 요소가 손상되면 “자세히 표시” → “구성 요소 다시 받기”로 다시 받을 수 있습니다.

## 지원 언어

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Windows 표시 언어가 이 목록에 없으면 영어로 표시합니다.

## 빌드

Rust(stable, MSVC 툴체인)가 필요합니다.

```powershell
.\build-release.ps1
```

`target\release\yt-dlp-simple-webm.exe`가 만들어집니다. `cargo build --release`와 같지만, Windows 사용자 이름 같은 로컬 경로가 exe에 남지 않게 합니다.

개발자용 정보(디버그용 명령줄, 소스 구성)는 [영어 README](../README.md#development)를 참고하세요.

## 라이선스

[The Unlicense](../LICENSE) (퍼블릭 도메인). 만든 이: AV1-Lover

yt-dlp(Unlicense), FFmpeg(GPL 빌드), Deno(MIT)는 실행 중에 내려받으며 이 앱에 포함되어 있지 않고, 각각의 라이선스를 따릅니다.

exe에는 MIT, Apache-2.0 등의 라이선스를 따르는 Rust 라이브러리가 포함되어 있으며, 해당 고지는 [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt)에 있습니다.
