//! User interface translations.
//!
//! Every language is a fixed-size array indexed by [`K`], so a missing or
//! extra string is a compile error.

use serde::{Deserialize, Serialize};

use crate::events::{FailReason, Status};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "zh-Hans")]
    ZhHans,
    #[serde(rename = "zh-Hant")]
    ZhHant,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "uk")]
    Uk,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "vi")]
    Vi,
    #[serde(rename = "id")]
    Id,
}

impl Lang {
    pub const ALL: [Lang; 16] = [
        Lang::En, Lang::Ja, Lang::ZhHans, Lang::ZhHant, Lang::Ko, Lang::Es, Lang::Fr, Lang::De,
        Lang::Pt, Lang::It, Lang::Ru, Lang::Uk, Lang::Pl, Lang::Tr, Lang::Vi, Lang::Id,
    ];

    fn table(self) -> &'static Table {
        match self {
            Lang::En => &EN,
            Lang::Ja => &JA,
            Lang::ZhHans => &ZH_HANS,
            Lang::ZhHant => &ZH_HANT,
            Lang::Ko => &KO,
            Lang::Es => &ES,
            Lang::Fr => &FR,
            Lang::De => &DE,
            Lang::Pt => &PT,
            Lang::It => &IT,
            Lang::Ru => &RU,
            Lang::Uk => &UK,
            Lang::Pl => &PL,
            Lang::Tr => &TR,
            Lang::Vi => &VI,
            Lang::Id => &ID,
        }
    }

    pub fn t(self, k: K) -> &'static str {
        self.table()[k as usize]
    }

    pub fn native_name(self) -> &'static str {
        self.t(K::LangName)
    }

    /// Picks the UI language from the Windows display language.
    pub fn detect() -> Lang {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultUILanguage() -> u16;
            }
            let id = unsafe { GetUserDefaultUILanguage() };
            Lang::from_langid(id)
        }
        #[cfg(not(windows))]
        {
            Lang::En
        }
    }

    fn from_langid(id: u16) -> Lang {
        match id & 0x3ff {
            0x11 => Lang::Ja,
            0x04 => match id {
                0x0404 | 0x0c04 | 0x1404 | 0x7c04 => Lang::ZhHant,
                _ => Lang::ZhHans,
            },
            0x12 => Lang::Ko,
            0x0a => Lang::Es,
            0x0c => Lang::Fr,
            0x07 => Lang::De,
            0x16 => Lang::Pt,
            0x10 => Lang::It,
            0x19 => Lang::Ru,
            0x22 => Lang::Uk,
            0x15 => Lang::Pl,
            0x1f => Lang::Tr,
            0x2a => Lang::Vi,
            0x21 => Lang::Id,
            _ => Lang::En,
        }
    }

    /// Renders a status line in this language.
    pub fn status(self, s: &Status) -> String {
        let t = |k| self.t(k);
        match s {
            Status::Checking => t(K::StChecking).into(),
            Status::Fetching { name, index, total } => {
                fill(t(K::StFetching), &[name, &index.to_string(), &total.to_string()])
            }
            Status::Extracting { name } => fill(t(K::StExtracting), &[name]),
            Status::UpdatingYtdlp => t(K::StUpdating).into(),
            Status::SetupFailed(e) => fill(t(K::StSetupFailed), &[e]),
            Status::Ready => t(K::StReady).into(),
            Status::Starting => t(K::StStarting).into(),
            Status::Downloading { video, codec, percent, speed, eta, item } => {
                let mut parts = Vec::new();
                if let Some((i, n)) = item {
                    parts.push(format!("[{i}/{n}]"));
                }
                let base = if *video { t(K::StVideo) } else { t(K::StAudio) };
                parts.push(match codec {
                    Some(c) => format!("{base} ({c})"),
                    None => base.to_string(),
                });
                if let Some(p) = percent {
                    parts.push(format!("{:.1}%", p * 100.0));
                }
                if let Some(sp) = speed {
                    parts.push(format!("{}/s", human_bytes(*sp)));
                }
                if let Some(e) = eta {
                    parts.push(format!("{} {}", t(K::StEta), human_time(*e)));
                }
                parts.join("  ·  ")
            }
            Status::Merging => t(K::StMerging).into(),
            Status::Converting => t(K::StConverting).into(),
            Status::Encoding { what, percent } => {
                let mut line = fill(t(K::StEncoding), &[what]);
                if let Some(p) = percent {
                    line.push_str(&format!("  ·  {:.1}%", p * 100.0));
                }
                line
            }
            Status::Done { file, used, requested, reencoded, failed_items } => {
                let mut line = if file.is_empty() {
                    t(K::StDoneNoFile).to_string()
                } else {
                    fill(t(K::StDone), &[file])
                };
                if let Some(r) = reencoded {
                    line.push_str("  ·  ");
                    line.push_str(&fill(t(K::StReencoded), &[r]));
                } else if let (Some(u), Some(r)) = (used, requested)
                    && u != r {
                        line.push_str("  ·  ");
                        line.push_str(&fill(t(K::StFallback), &[r.label(), u.label()]));
                    }
                if *failed_items > 0 {
                    line.push_str("  ·  ");
                    line.push_str(&fill(t(K::StSomeFailed), &[&failed_items.to_string()]));
                }
                line
            }
            Status::Failed(reason) => {
                let why = match reason {
                    FailReason::NoFormat => t(K::ErrNoFormat).to_string(),
                    FailReason::Cookies => t(K::ErrCookies).to_string(),
                    FailReason::SignIn => t(K::ErrSignIn).to_string(),
                    FailReason::SaveDir(e) => fill(t(K::ErrSaveDir), &[e]),
                    FailReason::Other(e) => e.clone(),
                };
                fill(t(K::StFailed), &[&why])
            }
            Status::Cancelled => t(K::StCancelled).into(),
            Status::NeedUrl => t(K::StNeedUrl).into(),
            Status::NotReady => t(K::StNotReady).into(),
        }
    }
}

/// Replaces `{0}`, `{1}`, ... with the given arguments.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut s = template.to_string();
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), a);
    }
    s
}

fn human_bytes(b: f64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut v = b;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 { format!("{v:.0} {}", UNITS[u]) } else { format!("{v:.1} {}", UNITS[u]) }
}

fn human_time(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum K {
    LangName,
    Language,
    Url,
    UrlHint,
    Paste,
    SaveTo,
    Browse,
    OpenFolder,
    Cookies,
    None,
    Video,
    StEncoding,
    AudioOnly,
    StReencoded,
    Download,
    Cancel,
    ShowDetails,
    HideDetails,
    CopyLog,
    ClearLog,
    Redownload,
    Av2Hint,
    StChecking,
    StFetching,
    StExtracting,
    StUpdating,
    StSetupFailed,
    StReady,
    StStarting,
    StVideo,
    StAudio,
    StEta,
    StMerging,
    StConverting,
    StDone,
    StDoneNoFile,
    StFallback,
    StFailed,
    StCancelled,
    StNeedUrl,
    StNotReady,
    ErrNoFormat,
    ErrCookies,
    ErrSignIn,
    ErrSaveDir,
    Connection,
    ConnDefault,
    PlaylistAll,
    StSomeFailed,
}

const N: usize = K::StSomeFailed as usize + 1;
type Table = [&'static str; N];

const EN: Table = [
    "English", "Language", "URL", "Paste a video URL", "Paste", "Save to", "Browse…", "Open",
    "Cookies", "None", "Video", "Re-encoding ({0})…", "Audio only", "Re-encoded: {0}", "Download", "Cancel",
    "Show details", "Hide details", "Copy", "Clear", "Re-download components",
    "If AV2 isn't available, AV1 or VP9 is used instead.",
    "Checking components…", "Downloading {0}… ({1}/{2})", "Extracting {0}…",
    "Checking for yt-dlp updates…", "Could not prepare components: {0}", "Ready", "Starting…",
    "Video", "Audio", "ETA", "Merging video and audio…", "Converting audio…", "Done: {0}", "Done",
    "{0} was not available, so {1} was saved instead", "Failed: {0}", "Cancelled",
    "Please enter a URL", "Components are still being prepared",
    "No matching format was found",
    "Could not read cookies from the browser (close the browser and try again)",
    "Sign-in required. Try selecting a browser for cookies",
    "Cannot create the save folder ({0})",
    "Connection", "Default (automatic)", "Download whole playlist", "{0} item(s) failed (see the log)",
];

const JA: Table = [
    "日本語", "言語", "URL", "動画のURLを貼り付け", "貼り付け", "保存先", "参照…", "開く",
    "Cookie", "なし", "映像", "再エンコード中 ({0})…", "音声のみ", "再エンコード: {0}", "ダウンロード", "中止",
    "詳細を表示", "詳細を隠す", "コピー", "クリア", "コンポーネントを再取得",
    "AV2が無い場合はAV1またはVP9で保存します。",
    "コンポーネントを確認中…", "{0} をダウンロード中… ({1}/{2})", "{0} を展開中…",
    "yt-dlp の更新を確認中…", "コンポーネントを準備できませんでした: {0}", "準備完了", "開始しています…",
    "映像", "音声", "残り", "映像と音声を結合中…", "音声を変換中…", "完了: {0}", "完了",
    "{0} が無かったため {1} で保存しました", "失敗しました: {0}", "中止しました",
    "URLを入力してください", "コンポーネントを準備中です",
    "該当する形式が見つかりませんでした",
    "ブラウザからCookieを読み込めませんでした（ブラウザを閉じて再試行してください）",
    "ログインが必要です。Cookieのブラウザを選択してください",
    "保存先フォルダを作成できません ({0})",
    "接続方法", "指定なし (デフォルト)", "プレイリストをまとめてダウンロード", "{0} 件は失敗しました（ログを参照）",
];

const ZH_HANS: Table = [
    "简体中文", "语言", "URL", "粘贴视频链接", "粘贴", "保存到", "浏览…", "打开",
    "Cookie", "无", "视频", "正在重新编码（{0}）…", "仅音频", "已重新编码：{0}", "下载", "取消",
    "显示详细信息", "隐藏详细信息", "复制", "清除", "重新下载组件",
    "如果没有 AV2，将改用 AV1 或 VP9。",
    "正在检查组件…", "正在下载 {0}… ({1}/{2})", "正在解压 {0}…",
    "正在检查 yt-dlp 更新…", "无法准备组件：{0}", "就绪", "正在开始…",
    "视频", "音频", "剩余", "正在合并视频和音频…", "正在转换音频…", "完成：{0}", "完成",
    "没有 {0}，已改为保存 {1}", "失败：{0}", "已取消",
    "请输入 URL", "组件仍在准备中",
    "未找到匹配的格式",
    "无法从浏览器读取 Cookie（请关闭浏览器后重试）",
    "需要登录。请选择用于 Cookie 的浏览器",
    "无法创建保存文件夹（{0}）",
    "连接方式", "不指定（默认）", "下载整个播放列表", "{0} 项失败（请查看日志）",
];

const ZH_HANT: Table = [
    "繁體中文", "語言", "URL", "貼上影片網址", "貼上", "儲存位置", "瀏覽…", "開啟",
    "Cookie", "無", "影片", "正在重新編碼（{0}）…", "僅音訊", "已重新編碼：{0}", "下載", "取消",
    "顯示詳細資訊", "隱藏詳細資訊", "複製", "清除", "重新下載元件",
    "若沒有 AV2，將改用 AV1 或 VP9。",
    "正在檢查元件…", "正在下載 {0}… ({1}/{2})", "正在解壓縮 {0}…",
    "正在檢查 yt-dlp 更新…", "無法準備元件：{0}", "就緒", "正在開始…",
    "影片", "音訊", "剩餘", "正在合併影片與音訊…", "正在轉換音訊…", "完成：{0}", "完成",
    "沒有 {0}，已改為儲存 {1}", "失敗：{0}", "已取消",
    "請輸入網址", "元件仍在準備中",
    "找不到符合的格式",
    "無法從瀏覽器讀取 Cookie（請關閉瀏覽器後再試）",
    "需要登入。請選擇用於 Cookie 的瀏覽器",
    "無法建立儲存資料夾（{0}）",
    "連線方式", "不指定（預設）", "下載整個播放清單", "{0} 項失敗（請查看記錄）",
];

const KO: Table = [
    "한국어", "언어", "URL", "동영상 URL 붙여넣기", "붙여넣기", "저장 위치", "찾아보기…", "열기",
    "쿠키", "없음", "영상", "재인코딩 중 ({0})…", "오디오만", "재인코딩함: {0}", "다운로드", "취소",
    "자세히 표시", "자세히 숨기기", "복사", "지우기", "구성 요소 다시 받기",
    "AV2가 없으면 AV1 또는 VP9로 저장합니다.",
    "구성 요소 확인 중…", "{0} 다운로드 중… ({1}/{2})", "{0} 압축 해제 중…",
    "yt-dlp 업데이트 확인 중…", "구성 요소를 준비할 수 없습니다: {0}", "준비 완료", "시작하는 중…",
    "영상", "오디오", "남은 시간", "영상과 오디오 병합 중…", "오디오 변환 중…", "완료: {0}", "완료",
    "{0}이(가) 없어 {1}(으)로 저장했습니다", "실패: {0}", "취소됨",
    "URL을 입력하세요", "구성 요소를 준비하는 중입니다",
    "일치하는 형식을 찾을 수 없습니다",
    "브라우저에서 쿠키를 읽을 수 없습니다 (브라우저를 닫고 다시 시도하세요)",
    "로그인이 필요합니다. 쿠키용 브라우저를 선택하세요",
    "저장 폴더를 만들 수 없습니다 ({0})",
    "연결 방식", "지정 안 함 (기본값)", "재생목록 전체 다운로드", "{0}개 항목 실패 (로그 참조)",
];

const ES: Table = [
    "Español", "Idioma", "URL", "Pega la URL de un vídeo", "Pegar", "Guardar en", "Examinar…", "Abrir",
    "Cookies", "Ninguno", "Vídeo", "Recodificando ({0})…", "Solo audio", "Recodificado: {0}", "Descargar", "Cancelar",
    "Mostrar detalles", "Ocultar detalles", "Copiar", "Borrar", "Volver a descargar componentes",
    "Si AV2 no está disponible, se usará AV1 o VP9.",
    "Comprobando componentes…", "Descargando {0}… ({1}/{2})", "Extrayendo {0}…",
    "Buscando actualizaciones de yt-dlp…", "No se pudieron preparar los componentes: {0}", "Listo", "Iniciando…",
    "Vídeo", "Audio", "Restante", "Uniendo vídeo y audio…", "Convirtiendo audio…", "Completado: {0}", "Completado",
    "{0} no estaba disponible; se guardó en {1}", "Error: {0}", "Cancelado",
    "Introduce una URL", "Los componentes aún se están preparando",
    "No se encontró un formato compatible",
    "No se pudieron leer las cookies del navegador (ciérralo e inténtalo de nuevo)",
    "Se requiere iniciar sesión. Selecciona un navegador para las cookies",
    "No se puede crear la carpeta de destino ({0})",
    "Conexión", "Predeterminado (automático)", "Descargar toda la lista", "{0} elemento(s) fallaron (ver el registro)",
];

const FR: Table = [
    "Français", "Langue", "URL", "Collez l'URL d'une vidéo", "Coller", "Enregistrer dans", "Parcourir…", "Ouvrir",
    "Cookies", "Aucun", "Vidéo", "Réencodage ({0})…", "Audio seul", "Réencodé : {0}", "Télécharger", "Annuler",
    "Afficher les détails", "Masquer les détails", "Copier", "Effacer", "Retélécharger les composants",
    "Si AV2 n'est pas disponible, AV1 ou VP9 est utilisé.",
    "Vérification des composants…", "Téléchargement de {0}… ({1}/{2})", "Extraction de {0}…",
    "Recherche de mises à jour de yt-dlp…", "Impossible de préparer les composants : {0}", "Prêt", "Démarrage…",
    "Vidéo", "Audio", "Restant", "Fusion de la vidéo et de l'audio…", "Conversion de l'audio…", "Terminé : {0}", "Terminé",
    "{0} indisponible, enregistré en {1}", "Échec : {0}", "Annulé",
    "Veuillez saisir une URL", "Les composants sont en cours de préparation",
    "Aucun format correspondant trouvé",
    "Impossible de lire les cookies du navigateur (fermez-le et réessayez)",
    "Connexion requise. Choisissez un navigateur pour les cookies",
    "Impossible de créer le dossier de destination ({0})",
    "Connexion", "Par défaut (automatique)", "Télécharger toute la playlist", "{0} élément(s) en échec (voir le journal)",
];

const DE: Table = [
    "Deutsch", "Sprache", "URL", "Video-URL einfügen", "Einfügen", "Speichern in", "Durchsuchen…", "Öffnen",
    "Cookies", "Keine", "Video", "Neukodierung ({0})…", "Nur Audio", "Neu kodiert: {0}", "Herunterladen", "Abbrechen",
    "Details anzeigen", "Details ausblenden", "Kopieren", "Leeren", "Komponenten neu laden",
    "Ist AV2 nicht verfügbar, wird AV1 oder VP9 verwendet.",
    "Komponenten werden geprüft…", "{0} wird heruntergeladen… ({1}/{2})", "{0} wird entpackt…",
    "Suche nach yt-dlp-Updates…", "Komponenten konnten nicht vorbereitet werden: {0}", "Bereit", "Wird gestartet…",
    "Video", "Audio", "Verbleibend", "Video und Audio werden zusammengeführt…", "Audio wird konvertiert…", "Fertig: {0}", "Fertig",
    "{0} war nicht verfügbar, stattdessen als {1} gespeichert", "Fehlgeschlagen: {0}", "Abgebrochen",
    "Bitte eine URL eingeben", "Komponenten werden noch vorbereitet",
    "Kein passendes Format gefunden",
    "Cookies konnten nicht aus dem Browser gelesen werden (Browser schließen und erneut versuchen)",
    "Anmeldung erforderlich. Wählen Sie einen Browser für Cookies",
    "Zielordner kann nicht erstellt werden ({0})",
    "Verbindung", "Standard (automatisch)", "Ganze Playlist herunterladen", "{0} Element(e) fehlgeschlagen (siehe Protokoll)",
];

const PT: Table = [
    "Português", "Idioma", "URL", "Cole a URL de um vídeo", "Colar", "Salvar em", "Procurar…", "Abrir",
    "Cookies", "Nenhum", "Vídeo", "Recodificando ({0})…", "Somente áudio", "Recodificado: {0}", "Baixar", "Cancelar",
    "Mostrar detalhes", "Ocultar detalhes", "Copiar", "Limpar", "Baixar componentes novamente",
    "Se AV2 não estiver disponível, AV1 ou VP9 será usado.",
    "Verificando componentes…", "Baixando {0}… ({1}/{2})", "Extraindo {0}…",
    "Verificando atualizações do yt-dlp…", "Não foi possível preparar os componentes: {0}", "Pronto", "Iniciando…",
    "Vídeo", "Áudio", "Restante", "Juntando vídeo e áudio…", "Convertendo áudio…", "Concluído: {0}", "Concluído",
    "{0} não estava disponível; salvo em {1}", "Falhou: {0}", "Cancelado",
    "Digite uma URL", "Os componentes ainda estão sendo preparados",
    "Nenhum formato compatível encontrado",
    "Não foi possível ler os cookies do navegador (feche-o e tente novamente)",
    "É necessário fazer login. Selecione um navegador para os cookies",
    "Não é possível criar a pasta de destino ({0})",
    "Conexão", "Padrão (automático)", "Baixar a playlist inteira", "{0} item(ns) falharam (veja o log)",
];

const IT: Table = [
    "Italiano", "Lingua", "URL", "Incolla l'URL di un video", "Incolla", "Salva in", "Sfoglia…", "Apri",
    "Cookie", "Nessuno", "Video", "Ricodifica ({0})…", "Solo audio", "Ricodificato: {0}", "Scarica", "Annulla",
    "Mostra dettagli", "Nascondi dettagli", "Copia", "Cancella", "Riscarica i componenti",
    "Se AV2 non è disponibile, viene usato AV1 o VP9.",
    "Verifica dei componenti…", "Download di {0}… ({1}/{2})", "Estrazione di {0}…",
    "Ricerca aggiornamenti di yt-dlp…", "Impossibile preparare i componenti: {0}", "Pronto", "Avvio…",
    "Video", "Audio", "Rimanente", "Unione di video e audio…", "Conversione dell'audio…", "Completato: {0}", "Completato",
    "{0} non disponibile, salvato in {1}", "Non riuscito: {0}", "Annullato",
    "Inserisci un URL", "Preparazione dei componenti in corso",
    "Nessun formato corrispondente trovato",
    "Impossibile leggere i cookie del browser (chiudilo e riprova)",
    "Accesso richiesto. Seleziona un browser per i cookie",
    "Impossibile creare la cartella di destinazione ({0})",
    "Connessione", "Predefinito (automatico)", "Scarica l'intera playlist", "{0} elementi non riusciti (vedi il log)",
];

const RU: Table = [
    "Русский", "Язык", "URL", "Вставьте ссылку на видео", "Вставить", "Сохранять в", "Обзор…", "Открыть",
    "Cookies", "Нет", "Видео", "Перекодирование ({0})…", "Только аудио", "Перекодировано: {0}", "Скачать", "Отмена",
    "Подробнее", "Скрыть подробности", "Копировать", "Очистить", "Скачать компоненты заново",
    "Если AV2 недоступен, используется AV1 или VP9.",
    "Проверка компонентов…", "Загрузка {0}… ({1}/{2})", "Распаковка {0}…",
    "Проверка обновлений yt-dlp…", "Не удалось подготовить компоненты: {0}", "Готово к работе", "Запуск…",
    "Видео", "Аудио", "Осталось", "Объединение видео и аудио…", "Преобразование аудио…", "Готово: {0}", "Готово",
    "{0} недоступен, сохранено в {1}", "Ошибка: {0}", "Отменено",
    "Введите URL", "Компоненты ещё подготавливаются",
    "Подходящий формат не найден",
    "Не удалось прочитать cookies браузера (закройте его и повторите попытку)",
    "Требуется вход. Выберите браузер для cookies",
    "Не удаётся создать папку сохранения ({0})",
    "Подключение", "По умолчанию (авто)", "Скачать весь плейлист", "Не удалось: {0} (см. журнал)",
];

const UK: Table = [
    "Українська", "Мова", "URL", "Вставте посилання на відео", "Вставити", "Зберігати в", "Огляд…", "Відкрити",
    "Cookies", "Немає", "Відео", "Перекодування ({0})…", "Лише аудіо", "Перекодовано: {0}", "Завантажити", "Скасувати",
    "Докладніше", "Сховати подробиці", "Копіювати", "Очистити", "Завантажити компоненти знову",
    "Якщо AV2 недоступний, використовується AV1 або VP9.",
    "Перевірка компонентів…", "Завантаження {0}… ({1}/{2})", "Розпакування {0}…",
    "Перевірка оновлень yt-dlp…", "Не вдалося підготувати компоненти: {0}", "Готово до роботи", "Запуск…",
    "Відео", "Аудіо", "Залишилось", "Об'єднання відео та аудіо…", "Перетворення аудіо…", "Готово: {0}", "Готово",
    "{0} недоступний, збережено в {1}", "Помилка: {0}", "Скасовано",
    "Введіть URL", "Компоненти ще готуються",
    "Відповідний формат не знайдено",
    "Не вдалося прочитати cookies браузера (закрийте його та повторіть спробу)",
    "Потрібен вхід. Виберіть браузер для cookies",
    "Не вдається створити папку збереження ({0})",
    "Підключення", "За замовчуванням (авто)", "Завантажити весь плейлист", "Не вдалося: {0} (див. журнал)",
];

const PL: Table = [
    "Polski", "Język", "URL", "Wklej adres URL filmu", "Wklej", "Zapisz w", "Przeglądaj…", "Otwórz",
    "Ciasteczka", "Brak", "Wideo", "Ponowne kodowanie ({0})…", "Tylko dźwięk", "Ponownie zakodowano: {0}", "Pobierz", "Anuluj",
    "Pokaż szczegóły", "Ukryj szczegóły", "Kopiuj", "Wyczyść", "Pobierz komponenty ponownie",
    "Jeśli AV2 jest niedostępny, zostanie użyty AV1 lub VP9.",
    "Sprawdzanie komponentów…", "Pobieranie {0}… ({1}/{2})", "Rozpakowywanie {0}…",
    "Sprawdzanie aktualizacji yt-dlp…", "Nie udało się przygotować komponentów: {0}", "Gotowe", "Uruchamianie…",
    "Wideo", "Dźwięk", "Pozostało", "Łączenie wideo i dźwięku…", "Konwertowanie dźwięku…", "Gotowe: {0}", "Gotowe",
    "{0} niedostępny, zapisano jako {1}", "Błąd: {0}", "Anulowano",
    "Wpisz adres URL", "Komponenty są jeszcze przygotowywane",
    "Nie znaleziono pasującego formatu",
    "Nie można odczytać ciasteczek z przeglądarki (zamknij ją i spróbuj ponownie)",
    "Wymagane logowanie. Wybierz przeglądarkę dla ciasteczek",
    "Nie można utworzyć folderu docelowego ({0})",
    "Połączenie", "Domyślne (automatycznie)", "Pobierz całą playlistę", "Nieudane: {0} (zobacz dziennik)",
];

const TR: Table = [
    "Türkçe", "Dil", "URL", "Video URL'sini yapıştırın", "Yapıştır", "Kayıt yeri", "Gözat…", "Aç",
    "Çerezler", "Yok", "Video", "Yeniden kodlanıyor ({0})…", "Yalnızca ses", "Yeniden kodlandı: {0}", "İndir", "İptal",
    "Ayrıntıları göster", "Ayrıntıları gizle", "Kopyala", "Temizle", "Bileşenleri yeniden indir",
    "AV2 yoksa AV1 veya VP9 kullanılır.",
    "Bileşenler denetleniyor…", "{0} indiriliyor… ({1}/{2})", "{0} çıkarılıyor…",
    "yt-dlp güncellemeleri denetleniyor…", "Bileşenler hazırlanamadı: {0}", "Hazır", "Başlatılıyor…",
    "Video", "Ses", "Kalan", "Video ve ses birleştiriliyor…", "Ses dönüştürülüyor…", "Tamamlandı: {0}", "Tamamlandı",
    "{0} bulunamadı, {1} olarak kaydedildi", "Başarısız: {0}", "İptal edildi",
    "Lütfen bir URL girin", "Bileşenler hâlâ hazırlanıyor",
    "Uygun biçim bulunamadı",
    "Tarayıcıdan çerezler okunamadı (tarayıcıyı kapatıp yeniden deneyin)",
    "Oturum açmak gerekiyor. Çerezler için bir tarayıcı seçin",
    "Kayıt klasörü oluşturulamıyor ({0})",
    "Bağlantı", "Varsayılan (otomatik)", "Tüm oynatma listesini indir", "{0} öğe başarısız (günlüğe bakın)",
];

const VI: Table = [
    "Tiếng Việt", "Ngôn ngữ", "URL", "Dán URL video", "Dán", "Lưu vào", "Duyệt…", "Mở",
    "Cookie", "Không", "Video", "Đang mã hóa lại ({0})…", "Chỉ âm thanh", "Đã mã hóa lại: {0}", "Tải xuống", "Hủy",
    "Hiện chi tiết", "Ẩn chi tiết", "Sao chép", "Xóa", "Tải lại thành phần",
    "Nếu không có AV2, sẽ dùng AV1 hoặc VP9.",
    "Đang kiểm tra thành phần…", "Đang tải {0}… ({1}/{2})", "Đang giải nén {0}…",
    "Đang kiểm tra cập nhật yt-dlp…", "Không thể chuẩn bị thành phần: {0}", "Sẵn sàng", "Đang bắt đầu…",
    "Video", "Âm thanh", "Còn lại", "Đang ghép video và âm thanh…", "Đang chuyển đổi âm thanh…", "Hoàn tất: {0}", "Hoàn tất",
    "Không có {0}, đã lưu bằng {1}", "Thất bại: {0}", "Đã hủy",
    "Vui lòng nhập URL", "Các thành phần đang được chuẩn bị",
    "Không tìm thấy định dạng phù hợp",
    "Không đọc được cookie từ trình duyệt (hãy đóng trình duyệt rồi thử lại)",
    "Cần đăng nhập. Hãy chọn trình duyệt để lấy cookie",
    "Không thể tạo thư mục lưu ({0})",
    "Kết nối", "Mặc định (tự động)", "Tải cả danh sách phát", "{0} mục thất bại (xem nhật ký)",
];

const ID: Table = [
    "Bahasa Indonesia", "Bahasa", "URL", "Tempel URL video", "Tempel", "Simpan ke", "Telusuri…", "Buka",
    "Cookie", "Tidak ada", "Video", "Mengodekan ulang ({0})…", "Hanya audio", "Dikodekan ulang: {0}", "Unduh", "Batal",
    "Tampilkan detail", "Sembunyikan detail", "Salin", "Bersihkan", "Unduh ulang komponen",
    "Jika AV2 tidak tersedia, AV1 atau VP9 akan digunakan.",
    "Memeriksa komponen…", "Mengunduh {0}… ({1}/{2})", "Mengekstrak {0}…",
    "Memeriksa pembaruan yt-dlp…", "Gagal menyiapkan komponen: {0}", "Siap", "Memulai…",
    "Video", "Audio", "Sisa", "Menggabungkan video dan audio…", "Mengonversi audio…", "Selesai: {0}", "Selesai",
    "{0} tidak tersedia, disimpan sebagai {1}", "Gagal: {0}", "Dibatalkan",
    "Masukkan URL", "Komponen masih disiapkan",
    "Format yang cocok tidak ditemukan",
    "Tidak dapat membaca cookie dari browser (tutup browser lalu coba lagi)",
    "Perlu masuk. Pilih browser untuk cookie",
    "Tidak dapat membuat folder tujuan ({0})",
    "Koneksi", "Bawaan (otomatis)", "Unduh seluruh playlist", "{0} item gagal (lihat log)",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_match_english() {
        for lang in Lang::ALL {
            for i in 0..N {
                for p in ["{0}", "{1}", "{2}"] {
                    assert_eq!(
                        EN[i].contains(p),
                        lang.table()[i].contains(p),
                        "{lang:?} string #{i} placeholder {p}"
                    );
                }
            }
        }
    }
}
