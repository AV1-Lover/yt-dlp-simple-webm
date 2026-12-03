# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · **Türkçe** · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

[yt-dlp](https://github.com/yt-dlp/yt-dlp) kullanarak videoları **WebM (VP9 / AV1 / AV2 + Opus)**, sesi ise **Opus** olarak kaydeden, yalnızca temel özelliklere sahip bir Windows arayüzü.

- Rust + [egui](https://github.com/emilk/egui) ile yapılmış tek bir exe (yaklaşık 6 MB)
- İlk açılışta gerekli bileşenleri (yt-dlp / FFmpeg / Deno) otomatik indirir
- yt-dlp'yi her açılışta otomatik günceller
- 16 arayüz dili (Windows görüntüleme dilini izler; sağ alttan değiştirilebilir)

## Kullanım

1. `yt-dlp-simple-webm.exe` dosyasını herhangi bir klasöre koyup çalıştırın. İlk açılışta bileşenler (toplam yaklaşık 200 MB) indirilir; bitince durum “Hazır” olur.
2. Bir URL girin (veya “Yapıştır” / Ctrl+V kullanın). Boşlukla ayrılmış birden çok URL sırayla indirilir.
3. Gerekirse kayıt yerini, çerezleri veya “Yalnızca ses” seçeneğini değiştirip “İndir” düğmesine basın.

| Ayar | Seçenekler | Varsayılan |
| --- | --- | --- |
| Kayıt yeri | Herhangi bir klasör | Windows Videolar klasöründeki `yt-dlp-simple-webm` |
| Çerezler | Yok / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Yok |
| Yalnızca ses | KAPALI → `.webm` (video + Opus) / AÇIK → `.opus` (yalnızca AAC varsa `.m4a`) | OFF |
| Tüm oynatma listesini indir | AÇIK → tüm oynatma listesi “kayıt yeri\liste adı\” klasörüne kaydedilir / KAPALI → yalnızca o video (yalnızca listeden oluşan URL'de ilk öğe) | OFF |

“Ayrıntıları göster” altında:

| Ayar | Seçenekler | Varsayılan |
| --- | --- | --- |
| Video | VP9 / AV1 / AV2 | AV1 |
| Bağlantı | Varsayılan (otomatik) / IPv4 / IPv6 | Varsayılan (otomatik) |
| Günlük | Kopyala / Temizle / Bileşenleri yeniden indir | |

- İlerleme bir çubuk ve tek satırlık bir mesajla gösterilir.
- “İptal” süren bir indirmeyi durdurur (yarım kalan dosyalar silinir).
- Dosya adları `Başlık [video kimliği].webm` biçimindedir.
- Bir oynatma listesindeki bazı videolar kaydedilemezse geri kalanlar yine kaydedilir ve tamamlanma mesajı kaç tanesinin başarısız olduğunu gösterir.

### Biçim seçimi ve yeniden kodlama

1. **En yüksek çözünürlük** önceliklidir (ardından kare hızı).
2. Aynı çözünürlükte birden fazla WebM kodeki (AV1 / VP9) varsa “Ayrıntıları göster” altında seçilen video kodeki tercih edilir. Kullanılamadıysa tamamlanma mesajında belirtilir.
3. WebM'e sığan video ve ses (AV1 / VP9 / Opus) **olduğu gibi, yeniden kodlanmadan** kaydedilir.

Yeniden kodlama yalnızca WebM uyumlu hiçbir biçimin bulunmadığı nadir durumlarda yapılır.

| Durum | Yapılan işlem |
| --- | --- |
| Video H.264 vb. | Şu sırayla, kullanılabilen ilk kodlayıcıyla yeniden kodlanır: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Yazılım VP9 |
| Ses AAC vb. (videolu) | Opus 128 kbps'ye yeniden kodlanır |
| Ses AAC (yalnızca ses) | Yeniden kodlanmadan `.m4a` olarak kaydedilir |

Yeniden kodlama yapıldığında tamamlanma mesajı örneğin “Yeniden kodlandı: H.264 → AV1 (NVIDIA)” şeklinde görünür.

> AV2 seçildiğinde önce AV2 aranır. Aralık 2026 itibarıyla YouTube AV2 sunmadığı için genellikle AV1 kaydedilir.

### Çerezler

Bir video oturum açmayı gerektiriyorsa veya YouTube bot olmadığınızı doğrulamanızı isterse, çerezler için bir tarayıcı seçin.
Chromium tabanlı tarayıcılar (Chrome / Edge vb.) açıkken veya yeni şifrelemeleri (App-Bound Encryption) nedeniyle çerezlerin okunmasına izin vermeyebilir. Güvenilir kullanım için Firefox önerilir.

## Dosyalar

Aşağıdakiler exe'nin yanında oluşturulur (klasör yazılabilir değilse `%LOCALAPPDATA%\yt-dlp-simple-webm` kullanılır).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … ayarlar (dil, kayıt yeri, çerezler, yalnızca ses, oynatma listesi, kodek, bağlantı)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (YouTube'un JavaScript doğrulamalarını çözer)
```

Bir bileşen bozulursa “Ayrıntıları göster” → “Bileşenleri yeniden indir” ile yeniden indirebilirsiniz.

## Diller

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Windows görüntüleme dili bu listede yoksa arayüz İngilizce gösterilir.

## Derleme

Rust (stable, MSVC araç zinciri) gerekir.

```powershell
.\build-release.ps1
```

`target\release\yt-dlp-simple-webm.exe` oluşturulur. `cargo build --release` ile aynıdır, ancak Windows kullanıcı adınız gibi yerel yolların exe'de kalmasını önler.

Geliştirici notları (hata ayıklama CLI'si, kaynak kod yapısı) [İngilizce README](../README.md#development) dosyasındadır.

## Lisans

[The Unlicense](../LICENSE) (kamu malı). Yazar: AV1-Lover

yt-dlp (Unlicense), FFmpeg (GPL derlemesi) ve Deno (MIT) çalışma sırasında indirilir, bu uygulamayla birlikte dağıtılmaz ve kendi lisanslarına tabidir.

Exe, MIT, Apache-2.0 ve diğer lisanslara sahip Rust kütüphaneleri içerir; bunların bildirimleri [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt) dosyasındadır.
