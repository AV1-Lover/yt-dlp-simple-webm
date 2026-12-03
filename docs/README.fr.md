# yt-dlp Simple WebM

[English](../README.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md)

Une interface graphique minimale pour Windows qui utilise [yt-dlp](https://github.com/yt-dlp/yt-dlp) pour enregistrer les vidéos en **WebM (VP9 / AV1 / AV2 + Opus)** ou l'audio en **Opus**.

- Un seul exécutable (environ 6 Mo) écrit en Rust + [egui](https://github.com/emilk/egui)
- Télécharge automatiquement les composants nécessaires (yt-dlp / FFmpeg / Deno) au premier lancement
- Met à jour yt-dlp automatiquement à chaque démarrage
- 16 langues d'interface (suit la langue d'affichage de Windows ; modifiable en bas à droite)

## Utilisation

1. Placez `yt-dlp-simple-webm.exe` dans n'importe quel dossier et lancez-le. Au premier lancement, les composants (environ 200 Mo au total) sont téléchargés ; ensuite l'état affiche « Prêt ».
2. Saisissez une URL (ou utilisez « Coller » / Ctrl+V). Plusieurs URL séparées par des espaces sont téléchargées l'une après l'autre.
3. Si besoin, changez le dossier, les cookies ou « Audio seul », puis cliquez sur « Télécharger ».

| Élément | Choix | Par défaut |
| --- | --- | --- |
| Enregistrer dans | N'importe quel dossier | `yt-dlp-simple-webm` dans votre dossier Vidéos de Windows |
| Cookies | Aucun / Firefox / Chrome / Edge / Brave / Opera / Vivaldi / Chromium / Whale | Aucun |
| Audio seul | NON → `.webm` (vidéo + Opus) / OUI → `.opus` (`.m4a` si seul l'AAC est disponible) | OFF |
| Télécharger toute la playlist | OUI → toute la playlist est enregistrée dans « dossier\nom de la playlist\ » / NON → seulement cette vidéo (une URL de playlist seule donne le premier élément) | OFF |

Dans « Afficher les détails » :

| Élément | Choix | Par défaut |
| --- | --- | --- |
| Vidéo | VP9 / AV1 / AV2 | AV1 |
| Connexion | Par défaut (automatique) / IPv4 / IPv6 | Par défaut (automatique) |
| Journal | Copier / Effacer / Retélécharger les composants | |

- La progression s'affiche avec une barre et un message d'une ligne.
- « Annuler » arrête un téléchargement en cours (les fichiers partiels sont supprimés).
- Les fichiers sont nommés `Titre [ID de la vidéo].webm`.
- Si certaines vidéos d'une playlist ne peuvent pas être enregistrées, les autres le sont quand même et le message final indique combien ont échoué.

### Choix du format et réencodage

1. La **plus haute résolution** l'emporte (puis la fréquence d'images).
2. Si plusieurs codecs WebM (AV1 / VP9) existent dans la même résolution, le codec vidéo choisi dans « Afficher les détails » est préféré. S'il n'a pas pu être utilisé, le message final l'indique.
3. La vidéo et l'audio compatibles WebM (AV1 / VP9 / Opus) sont enregistrés **tels quels, sans réencodage**.

Le réencodage n'a lieu que dans le cas rare où aucun format compatible WebM n'est disponible.

| Cas | Traitement |
| --- | --- |
| Vidéo en H.264, etc. | Réencodée avec le premier encodeur disponible, dans cet ordre: NVIDIA HW AV1 → AMD HW AV1 → Intel HW AV1 → Intel HW VP9 → logiciel VP9 |
| Audio en AAC, etc. (avec vidéo) | Réencodé en Opus 128 kbit/s |
| Audio en AAC (audio seul) | Enregistré en `.m4a` sans réencodage |

Après un réencodage, le message final affiche par exemple « Réencodé : H.264 → AV1 (NVIDIA) ».

> Si vous choisissez AV2, AV2 est essayé en premier. En décembre 2026, YouTube ne propose pas l'AV2, l'AV1 est donc généralement enregistré.

### Cookies

Choisissez un navigateur pour les cookies si une vidéo nécessite une connexion, ou si YouTube vous demande de confirmer que vous n'êtes pas un robot.
Les navigateurs basés sur Chromium (Chrome / Edge, etc.) peuvent refuser la lecture des cookies lorsqu'ils sont ouverts ou à cause de leur nouveau chiffrement (App-Bound Encryption). Firefox est recommandé pour une utilisation fiable.

## Fichiers

Les éléments suivants sont créés à côté de l'exe (si ce dossier n'est pas accessible en écriture, `%LOCALAPPDATA%\yt-dlp-simple-webm` est utilisé).

```
yt-dlp-simple-webm.exe
yt-dlp-simple-webm.json   … réglages (langue, dossier, cookies, audio seul, playlist, codec, connexion)
bin\
  yt-dlp.exe              … https://github.com/yt-dlp/yt-dlp
  ffmpeg.exe, ffprobe.exe … https://github.com/yt-dlp/FFmpeg-Builds
  deno.exe                … https://github.com/denoland/deno (résout les défis JavaScript de YouTube)
```

Si un composant est endommagé, récupérez-le avec « Afficher les détails » → « Retélécharger les composants ».

## Langues

English / 日本語 / 简体中文 / 繁體中文 / 한국어 / Español / Français / Deutsch / Português / Italiano / Русский / Українська / Polski / Türkçe / Tiếng Việt / Bahasa Indonesia

Si la langue d'affichage de Windows ne figure pas dans cette liste, l'interface s'affiche en anglais.

## Compilation

Nécessite Rust (stable, chaîne d'outils MSVC).

```powershell
.\build-release.ps1
```

Cela crée `target\release\yt-dlp-simple-webm.exe`. C'est équivalent à `cargo build --release`, mais les chemins locaux comme votre nom d'utilisateur Windows ne restent pas dans l'exe.

Les notes pour les développeurs (CLI de débogage, organisation du code) se trouvent dans le [README en anglais](../README.md#development).

## Licence

[The Unlicense](../LICENSE) (domaine public). Auteur : AV1-Lover

yt-dlp (Unlicense), FFmpeg (version GPL) et Deno (MIT) sont téléchargés à l'exécution, ne sont pas fournis avec cette application et sont soumis à leurs propres licences.

L'exe contient des bibliothèques Rust sous licences MIT, Apache-2.0 et autres ; leurs mentions se trouvent dans [THIRD_PARTY_LICENSES.txt](../THIRD_PARTY_LICENSES.txt).
