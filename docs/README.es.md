# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

Una interfaz gráfica mínima para Windows que usa [yt-dlp](https://github.com/yt-dlp/yt-dlp) para guardar vídeos como **WebM (VP9 / AV1 / AV2 + Opus)** o audio como **Opus**.

- Un único ejecutable (unos 6 MB) hecho con Rust + [egui](https://github.com/emilk/egui)
- Descarga automáticamente los componentes necesarios (yt-dlp / FFmpeg / Deno) en el primer inicio
- Actualiza yt-dlp automáticamente cada vez que se inicia
- 16 idiomas de interfaz (sigue el idioma de Windows; se puede cambiar abajo a la derecha)

## Uso

1. Coloca `yt-dlp-simple-webm.exe` en cualquier carpeta y ejecútalo. En el primer inicio se descargan los componentes (unos 200 MB en total); al terminar, el estado muestra «Listo».
2. Escribe una URL (o usa «Pegar» / Ctrl+V). Si pones varias URL separadas por espacios, se descargan una tras otra.
3. Si hace falta, cambia la carpeta de destino, las cookies o «Solo audio», y pulsa «Descargar».

| Opción | Valores | Predeterminado |
| --- | --- | --- |
| Guardar en | Cualquier carpeta | `yt-dlp-simple-webm` dentro de tu carpeta Vídeos de Windows |
| Cookies | Ninguno / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Ninguno |
| Solo audio | NO → `.webm` (vídeo + Opus) / SÍ → `.opus` (`.m4a` si solo hay AAC) | OFF |
| Descargar toda la lista | SÍ → toda la lista se guarda en «carpeta de destino\nombre de la lista\» / NO → solo ese vídeo (una URL que solo es una lista da su primer elemento) | OFF |

En «Mostrar detalles»:

| Opción | Valores | Predeterminado |
| --- | --- | --- |
| Vídeo | VP9 / AV1 / AV2 | AV1 |
| Conexión | Predeterminado (automático) / IPv4 / IPv6 | Predeterminado (automático) |
| Registro | Copiar / Borrar / Volver a descargar componentes | |

- El progreso se muestra con una barra y un mensaje de una línea.
- «Cancelar» detiene una descarga en curso (los archivos parciales se borran).
- Los archivos se llaman `Título [ID del vídeo].webm`.
- Si algunos vídeos de una lista no se pueden guardar, el resto se guarda igualmente y el mensaje final indica cuántos fallaron.

### Selección de formato y recodificación

1. Gana la **resolución más alta** (y después la tasa de fotogramas).
2. Si en la misma resolución hay varios códecs WebM (AV1 / VP9), se prefiere el códec de vídeo elegido en «Mostrar detalles». Si no se pudo usar, el mensaje final lo indica.
3. El vídeo y el audio que caben en WebM (AV1 / VP9 / Opus) se guardan **tal cual, sin recodificar**.

Solo se recodifica en el raro caso de que no haya ningún formato compatible con WebM.

| Caso | Qué ocurre |
| --- | --- |
| El vídeo es H.264, etc. | Se recodifica con el primer codificador disponible, en este orden: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → Software VP9 |
| El audio es AAC, etc. (con vídeo) | Se recodifica a Opus 128 kbps |
| El audio es AAC (solo audio) | Se guarda como `.m4a` sin recodificar |

Tras recodificar, el mensaje final muestra por ejemplo «Recodificado: H.264 → AV1 (NVIDIA)».

> Si eliges AV2, se intenta AV2 primero. A diciembre de 2026 YouTube no ofrece AV2, así que normalmente se guarda en AV1.

### Cookies

Elige un navegador para las cookies si un vídeo requiere iniciar sesión o si YouTube te pide confirmar que no eres un bot.
Los navegadores basados en Chromium (Chrome / Edge, etc.) pueden no permitir leer sus cookies mientras están abiertos o por su nuevo cifrado (App-Bound Encryption). Para un uso fiable se recomienda Firefox.

## Archivos

Se crean junto al exe (si esa carpeta no admite escritura, se usa `%LOCALAPPDATA%\yt-dlp-simple-webm`).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … ajustes (idioma, carpeta, cookies, solo audio, lista, códec, conexión)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (resuelve los desafíos JavaScript de YouTube)
```

Si un componente se daña, vuelve a obtenerlo con «Mostrar detalles» → «Volver a descargar componentes».

## Idiomas

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Si el idioma de Windows no está en esta lista, la interfaz se muestra en inglés.

## Compilación

Requiere Rust (stable, toolchain MSVC).

```powershell
.\build-release.ps1
```

Genera `target\release\yt-dlp-simple-webm.exe`. Es lo mismo que `cargo build --release`, pero evita que rutas locales como tu nombre de usuario de Windows queden dentro del exe.

Las notas para desarrolladores (CLI de depuración, estructura del código) están en el [README en inglés](../README.md#development).

## Licencia

[The Unlicense](../LICENSE) (dominio público). Autor: AV1-Lover

yt-dlp (Unlicense), FFmpeg (compilación GPL) y Deno (MIT) se descargan al ejecutar, no se incluyen con esta aplicación y se rigen por sus propias licencias.

El exe contiene bibliotecas de Rust bajo MIT, Apache-2.0 y otras licencias; sus avisos están en [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
