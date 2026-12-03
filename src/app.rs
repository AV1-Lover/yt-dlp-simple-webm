use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver};

use eframe::egui::{self, Align, Color32, Layout, RichText, TextEdit};

use crate::components;
use crate::download::{self, Cancel, Job};
use crate::events::{Event, Sink, Status};
use crate::fonts::FontCache;
use crate::i18n::{K, Lang};
use crate::proc;
use crate::settings::{AppPaths, COOKIE_BROWSERS, IpVersion, Settings, VideoCodec, resolve_save_dir};

pub const COMPACT_SIZE: [f32; 2] = [620.0, 262.0];
const DETAILS_EXTRA_HEIGHT: f32 = 334.0;
const LOG_LIMIT: usize = 5000;
const LABEL_WIDTH: f32 = 110.0;
const ROW_HEIGHT: f32 = 26.0;

pub struct App {
    paths: AppPaths,
    settings: Settings,
    saved: Settings,
    lang: Lang,
    url: String,

    rx: Receiver<Event>,
    sink: Sink,

    status: Status,
    progress: Option<f32>,
    log: VecDeque<String>,
    show_details: bool,

    setup_running: bool,
    ready: bool,
    cancel: Option<Cancel>,

    fonts: FontCache,
    font_lang: Option<Lang>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let paths = AppPaths::resolve();
        let settings = Settings::load(&paths.settings);
        let lang = settings.language.unwrap_or_else(Lang::detect);

        let (tx, rx) = mpsc::channel();
        let sink = Sink::new(tx, Some(cc.egui_ctx.clone()));

        cc.egui_ctx.all_styles_mut(|s| {
            s.spacing.item_spacing = egui::vec2(8.0, 8.0);
            s.spacing.button_padding = egui::vec2(10.0, 4.0);
        });

        let mut app = App {
            paths,
            saved: settings.clone(),
            settings,
            lang,
            url: String::new(),
            rx,
            sink,
            status: Status::Checking,
            progress: None,
            log: VecDeque::new(),
            show_details: false,
            setup_running: false,
            ready: false,
            cancel: None,
            fonts: FontCache::default(),
            font_lang: None,
        };
        app.apply_fonts(&cc.egui_ctx);
        app.start_setup(false);
        app
    }

    fn t(&self, k: K) -> &'static str {
        self.lang.t(k)
    }

    fn apply_fonts(&mut self, ctx: &egui::Context) {
        if self.font_lang != Some(self.lang) {
            self.fonts.apply(ctx, self.lang);
            self.font_lang = Some(self.lang);
        }
    }

    fn busy(&self) -> bool {
        self.cancel.is_some()
    }

    fn start_setup(&mut self, force: bool) {
        if self.setup_running || self.busy() {
            return;
        }
        self.setup_running = true;
        self.ready = false;
        let bin = self.paths.bin.clone();
        // yt-dlp updates itself on every launch (freshly downloaded copies are already current).
        let check_update = !force && components::all_present(&bin);
        let sink = self.sink.clone();
        self.push_log(format!("[app] components folder: {}", bin.display()));
        std::thread::spawn(move || {
            let result = components::prepare(&bin, force, check_update, &sink);
            match result {
                Ok(()) => {
                    sink.status(Status::Ready);
                    sink.send(Event::SetupFinished { ok: true });
                }
                Err(e) => {
                    sink.log(format!("[setup] ERROR: {e}"));
                    sink.status(Status::SetupFailed(e));
                    sink.send(Event::SetupFinished { ok: false });
                }
            }
        });
    }

    fn start_download(&mut self) {
        if self.busy() {
            return;
        }
        if !self.ready {
            self.status = Status::NotReady;
            return;
        }
        // Several URLs separated by spaces are downloaded one after another.
        let urls: Vec<String> = self.url.split_whitespace().map(str::to_owned).collect();
        if urls.is_empty() {
            self.status = Status::NeedUrl;
            return;
        }
        let out_dir = resolve_save_dir(&self.settings.save_dir);
        let job = Job {
            urls,
            out_dir,
            cookie_browser: Some(self.settings.cookie_browser.clone()).filter(|s| !s.is_empty()),
            codec: self.settings.video_codec,
            audio_only: self.settings.audio_only,
            playlist: self.settings.playlist,
            ip_version: self.settings.ip_version,
        };
        let cancel = Cancel::default();
        self.cancel = Some(cancel.clone());
        self.progress = None;
        let bin = self.paths.bin.clone();
        let sink = self.sink.clone();
        std::thread::spawn(move || {
            download::run(job, bin, cancel, sink.clone());
            sink.send(Event::JobFinished);
        });
    }

    fn push_log(&mut self, line: String) {
        if self.log.len() >= LOG_LIMIT {
            self.log.pop_front();
        }
        self.log.push_back(line);
    }

    fn drain_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Status(s) => self.status = s,
                Event::Progress(p) => self.progress = p,
                Event::Log(l) => self.push_log(l),
                Event::SetupFinished { ok } => {
                    self.setup_running = false;
                    self.ready = ok;
                }
                Event::JobFinished => self.cancel = None,
            }
        }
    }

    fn persist_settings(&mut self) {
        let changed = serde_json::to_string(&self.settings).ok() != serde_json::to_string(&self.saved).ok();
        if changed {
            self.settings.save(&self.paths.settings);
            self.saved = self.settings.clone();
        }
    }

    fn form(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let lang = self.lang;

        // URL
        ui.horizontal(|ui| {
            label(ui, lang, K::Url);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!busy, egui::Button::new(lang.t(K::Paste))).clicked()
                    && let Some(text) = crate::clipboard::read_text() {
                        self.url = text.trim().to_string();
                    }
                let resp = ui.add_enabled(
                    !busy,
                    TextEdit::singleline(&mut self.url)
                        .hint_text(lang.t(K::UrlHint))
                        .desired_width(ui.available_width())
                        .min_size(egui::vec2(0.0, ROW_HEIGHT - 4.0)),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.start_download();
                }
            });
        });

        // Save folder
        ui.horizontal(|ui| {
            label(ui, lang, K::SaveTo);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(lang.t(K::OpenFolder)).clicked() {
                    let dir = resolve_save_dir(&self.settings.save_dir);
                    let _ = std::fs::create_dir_all(&dir);
                    proc::open_folder(&dir);
                }
                if ui.add_enabled(!busy, egui::Button::new(lang.t(K::Browse))).clicked() {
                    let mut dialog = rfd::FileDialog::new();
                    let current = resolve_save_dir(&self.settings.save_dir);
                    if current.is_dir() {
                        dialog = dialog.set_directory(current);
                    }
                    if let Some(dir) = dialog.pick_folder() {
                        self.settings.save_dir = dir.to_string_lossy().into_owned();
                    }
                }
                ui.add_enabled(
                    !busy,
                    TextEdit::singleline(&mut self.settings.save_dir)
                        .desired_width(ui.available_width())
                        .min_size(egui::vec2(0.0, ROW_HEIGHT - 4.0)),
                );
            });
        });

        // Cookies
        ui.horizontal(|ui| {
            label(ui, lang, K::Cookies);
            let none = lang.t(K::None);
            let selected = COOKIE_BROWSERS
                .iter()
                .find(|(id, _)| *id == self.settings.cookie_browser)
                .map(|(_, name)| *name)
                .unwrap_or(none);
            ui.add_enabled_ui(!busy, |ui| {
                egui::ComboBox::from_id_salt("cookies")
                    .selected_text(selected)
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.settings.cookie_browser, String::new(), none);
                        for (id, name) in COOKIE_BROWSERS {
                            ui.selectable_value(&mut self.settings.cookie_browser, id.to_string(), *name);
                        }
                    });
            });
        });

        // Audio only (.webm ↔ .opus) / whole playlist
        ui.horizontal(|ui| {
            ui.add_space(LABEL_WIDTH + ui.spacing().item_spacing.x);
            ui.add_enabled_ui(!busy, |ui| {
                ui.checkbox(&mut self.settings.audio_only, lang.t(K::AudioOnly));
                ui.add_space(16.0);
                ui.checkbox(&mut self.settings.playlist, lang.t(K::PlaylistAll));
            });
        });
    }

    fn action_area(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let (text, enabled) = if self.busy() {
                (self.t(K::Cancel), true)
            } else {
                (self.t(K::Download), self.ready)
            };
            let btn = egui::Button::new(RichText::new(text).strong()).min_size(egui::vec2(140.0, 30.0));
            if ui.add_enabled(enabled, btn).clicked() {
                if let Some(c) = &self.cancel {
                    c.cancel();
                } else {
                    self.start_download();
                }
            }

            let animate = self.progress.is_none() && (self.busy() || self.setup_running);
            let bar = egui::ProgressBar::new(self.progress.unwrap_or(0.0))
                .desired_height(30.0)
                .desired_width(ui.available_width())
                .animate(animate);
            // Idle: draw only the empty track (no leading fill cap).
            let bar = if self.progress.is_none() && !animate { bar.fill(Color32::TRANSPARENT) } else { bar };
            ui.add(bar);
        });

        let line = self.lang.status(&self.status);
        let color = match self.status {
            Status::Failed(_) | Status::SetupFailed(_) => Some(ui.visuals().error_fg_color),
            Status::Done { .. } => Some(if ui.visuals().dark_mode {
                Color32::from_rgb(120, 210, 140)
            } else {
                Color32::from_rgb(20, 130, 50)
            }),
            _ => None,
        };
        let mut rt = RichText::new(line.clone());
        if let Some(c) = color {
            rt = rt.color(c);
        }
        ui.add(egui::Label::new(rt).truncate()).on_hover_text(line);
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let toggle = if self.show_details {
                self.t(K::HideDetails).to_string()
            } else {
                self.t(K::ShowDetails).to_string()
            };
            if ui.button(toggle).clicked() {
                self.show_details = !self.show_details;
                let size = ui.ctx().content_rect().size();
                let h = if self.show_details { size.y + DETAILS_EXTRA_HEIGHT } else { (size.y - DETAILS_EXTRA_HEIGHT).max(COMPACT_SIZE[1]) };
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(size.x, h)));
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut lang = self.lang;
                egui::ComboBox::from_id_salt("language")
                    .selected_text(lang.native_name())
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for l in Lang::ALL {
                            ui.selectable_value(&mut lang, l, l.native_name());
                        }
                    });
                ui.label(self.t(K::Language));
                if lang != self.lang {
                    self.lang = lang;
                    self.settings.language = Some(lang);
                }
            });
        });
    }

    fn details_view(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let lang = self.lang;

        // Video codec (used when several WebM codecs exist at the same resolution)
        ui.horizontal(|ui| {
            label(ui, lang, K::Video);
            ui.add_enabled_ui(!busy && !self.settings.audio_only, |ui| {
                for c in VideoCodec::ALL {
                    let r = ui.radio_value(&mut self.settings.video_codec, c, c.label());
                    if c == VideoCodec::Av2 {
                        r.on_hover_text(lang.t(K::Av2Hint));
                    }
                }
            });
        });

        // Connection (IPv4 / IPv6)
        ui.horizontal(|ui| {
            label(ui, lang, K::Connection);
            let name = |v: IpVersion| match v {
                IpVersion::Auto => lang.t(K::ConnDefault),
                IpVersion::V4 => "IPv4",
                IpVersion::V6 => "IPv6",
            };
            ui.add_enabled_ui(!busy, |ui| {
                egui::ComboBox::from_id_salt("connection")
                    .selected_text(name(self.settings.ip_version))
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        for v in IpVersion::ALL {
                            ui.selectable_value(&mut self.settings.ip_version, v, name(v));
                        }
                    });
            });
        });
        ui.separator();

        ui.horizontal(|ui| {
            if ui.button(self.t(K::CopyLog)).clicked() {
                let text = self.log.iter().cloned().collect::<Vec<_>>().join("\n");
                ui.ctx().copy_text(text);
            }
            if ui.button(self.t(K::ClearLog)).clicked() {
                self.log.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let enabled = !self.busy() && !self.setup_running;
                if ui.add_enabled(enabled, egui::Button::new(self.t(K::Redownload))).clicked() {
                    self.start_setup(true);
                }
            });
        });

        egui::Frame::group(ui.style())
            .fill(ui.visuals().extreme_bg_color)
            .show(ui, |ui| {
                let row_h = ui.text_style_height(&egui::TextStyle::Monospace);
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show_rows(ui, row_h, self.log.len(), |ui, range| {
                        for line in self.log.range(range) {
                            ui.add(egui::Label::new(RichText::new(line).monospace().size(12.0)).extend());
                        }
                    });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.apply_fonts(ui.ctx());

        egui::CentralPanel::default().show(ui, |ui| {
            self.form(ui);
            ui.separator();
            self.action_area(ui);
            ui.separator();
            self.bottom_bar(ui);
            if self.show_details {
                self.details_view(ui);
            }
        });

        self.persist_settings();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_settings();
        if let Some(c) = self.cancel.take() {
            c.cancel();
            // Give the worker a moment to delete partial files.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
                match self.rx.recv_timeout(left) {
                    Ok(Event::JobFinished) | Err(_) => break,
                    Ok(_) => {}
                }
            }
        }
    }
}

fn label(ui: &mut egui::Ui, lang: Lang, k: K) {
    ui.allocate_ui_with_layout(
        egui::vec2(LABEL_WIDTH, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(LABEL_WIDTH, ROW_HEIGHT));
            ui.add(egui::Label::new(lang.t(k)).truncate());
        },
    );
}
