# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · **Tiếng Việt** · [Bahasa Indonesia](README.id.md)

Một giao diện đồ họa tối giản cho Windows, dùng [yt-dlp](https://github.com/yt-dlp/yt-dlp) để lưu video dưới dạng **WebM (VP9 / AV1 / AV2 + Opus)** hoặc âm thanh dưới dạng **Opus**.

- Một tệp exe duy nhất (khoảng 6 MB) viết bằng Rust + [egui](https://github.com/emilk/egui)
- Tự động tải các thành phần cần thiết (yt-dlp / FFmpeg / Deno) ở lần chạy đầu
- Tự động cập nhật yt-dlp mỗi lần khởi động
- 16 ngôn ngữ giao diện (theo ngôn ngữ hiển thị của Windows; đổi được ở góc dưới bên phải)

## Cách dùng

1. Đặt `yt-dlp-simple-webm.exe` vào thư mục bất kỳ và chạy. Lần đầu sẽ tải các thành phần (tổng cộng khoảng 200 MB); khi xong, trạng thái hiện “Sẵn sàng”.
2. Nhập URL (hoặc dùng “Dán” / Ctrl+V). Nhiều URL cách nhau bằng dấu cách sẽ được tải lần lượt.
3. Nếu cần, đổi thư mục lưu, cookie hoặc “Chỉ âm thanh”, rồi nhấn “Tải xuống”.

| Mục | Lựa chọn | Mặc định |
| --- | --- | --- |
| Lưu vào | Thư mục bất kỳ | `yt-dlp-simple-webm` trong thư mục Video của Windows |
| Cookie | Không / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Không |
| Chỉ âm thanh | TẮT → `.webm` (video + Opus) / BẬT → `.opus` (`.m4a` nếu chỉ có AAC) | OFF |
| Tải cả danh sách phát | BẬT → lưu cả danh sách phát vào “thư mục lưu\tên danh sách\” / TẮT → chỉ video đó (URL chỉ có danh sách phát sẽ lấy mục đầu tiên) | OFF |

Trong “Hiện chi tiết”:

| Mục | Lựa chọn | Mặc định |
| --- | --- | --- |
| Video | VP9 / AV1 / AV2 | AV1 |
| Kết nối | Mặc định (tự động) / IPv4 / IPv6 | Mặc định (tự động) |
| Nhật ký | Sao chép / Xóa / Tải lại thành phần | |

- Tiến độ được hiển thị bằng thanh tiến trình và một dòng thông báo.
- “Hủy” dừng lượt tải đang chạy (các tệp dở dang sẽ bị xóa).
- Tệp được đặt tên `Tiêu đề [ID video].webm`.
- Nếu một số video trong danh sách phát không lưu được, các video còn lại vẫn được lưu và thông báo hoàn tất cho biết số video thất bại.

### Chọn định dạng và mã hóa lại

1. Ưu tiên **độ phân giải cao nhất** (sau đó là tốc độ khung hình).
2. Nếu cùng một độ phân giải có nhiều codec WebM (AV1 / VP9), codec video chọn trong “Hiện chi tiết” sẽ được ưu tiên. Nếu không dùng được, thông báo hoàn tất sẽ cho biết.
3. Video và âm thanh phù hợp với WebM (AV1 / VP9 / Opus) được lưu **nguyên trạng, không mã hóa lại**.

Chỉ mã hóa lại trong trường hợp hiếm khi không có định dạng nào tương thích với WebM.

| Trường hợp | Xử lý |
| --- | --- |
| Video là H.264, v.v. | Mã hóa lại bằng bộ mã hóa đầu tiên dùng được, theo thứ tự này: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Phần mềm VP9 |
| Âm thanh là AAC, v.v. (có video) | Mã hóa lại thành Opus 128 kbps |
| Âm thanh là AAC (chỉ âm thanh) | Lưu thành `.m4a`, không mã hóa lại |

Sau khi mã hóa lại, thông báo hoàn tất hiển thị ví dụ “Đã mã hóa lại: H.264 → AV1 (NVIDIA)”.

> Khi chọn AV2, AV2 được thử trước. Tính đến tháng 12/2026, YouTube chưa cung cấp AV2 nên thường sẽ lưu bằng AV1.

### Cookie

Hãy chọn trình duyệt để lấy cookie khi video yêu cầu đăng nhập hoặc khi YouTube yêu cầu xác nhận bạn không phải là bot.
Các trình duyệt nhân Chromium (Chrome / Edge, v.v.) có thể không cho đọc cookie khi đang chạy hoặc do cơ chế mã hóa mới (App-Bound Encryption). Nên dùng Firefox để ổn định.

## Tệp

Các mục sau được tạo cạnh tệp exe (nếu thư mục đó không ghi được, sẽ dùng `%LOCALAPPDATA%\yt-dlp-simple-webm`).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … cài đặt (ngôn ngữ, thư mục lưu, cookie, chỉ âm thanh, danh sách phát, codec, kết nối)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (giải các thử thách JavaScript của YouTube)
```

Nếu một thành phần bị hỏng, hãy tải lại bằng “Hiện chi tiết” → “Tải lại thành phần”.

## Ngôn ngữ

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Nếu ngôn ngữ hiển thị của Windows không có trong danh sách này, giao diện sẽ hiển thị bằng tiếng Anh.

## Biên dịch

Cần Rust (stable, bộ công cụ MSVC).

```powershell
.\build-release.ps1
```

Lệnh này tạo `target\release\yt-dlp-simple-webm.exe`. Giống `cargo build --release`, nhưng không để các đường dẫn cục bộ như tên người dùng Windows nằm trong exe.

Ghi chú cho nhà phát triển (CLI gỡ lỗi, cấu trúc mã nguồn) có trong [README tiếng Anh](../README.md#development).

## Giấy phép

[The Unlicense](../LICENSE) (phạm vi công cộng). Tác giả: AV1-Lover

yt-dlp (Unlicense), FFmpeg (bản GPL) và Deno (MIT) được tải về khi chạy, không đi kèm ứng dụng này và tuân theo giấy phép riêng của chúng.

Tệp exe chứa các thư viện Rust theo giấy phép MIT, Apache-2.0 và các giấy phép khác; thông báo giấy phép nằm trong [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
