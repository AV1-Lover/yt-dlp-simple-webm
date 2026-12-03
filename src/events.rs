use std::sync::mpsc::Sender;

use crate::settings::VideoCodec;

/// Why a download failed, so the message can be shown in the UI language.
#[derive(Clone, Debug)]
pub enum FailReason {
    NoFormat,
    Cookies,
    SignIn,
    SaveDir(String),
    Other(String),
}

/// The single status line shown under the progress bar.
#[derive(Clone, Debug)]
pub enum Status {
    Checking,
    Fetching { name: &'static str, index: usize, total: usize },
    Extracting { name: &'static str },
    UpdatingYtdlp,
    SetupFailed(String),
    Ready,
    Starting,
    /// `codec` is the display name of the stream's codec (e.g. "AV1", "Opus").
    /// `item` is (index, count) inside a playlist.
    Downloading { video: bool, codec: Option<String>, percent: Option<f32>, speed: Option<f64>, eta: Option<u64>, item: Option<(u32, u32)> },
    Merging,
    Converting,
    /// Re-encoding to WebM; `what` describes the conversion (e.g. "H.264 → AV1 (NVIDIA)").
    Encoding { what: String, percent: Option<f32> },
    /// `reencoded` is set when streams had to be converted (e.g. "AAC → Opus").
    /// `failed_items` counts playlist entries that could not be saved.
    Done { file: String, used: Option<VideoCodec>, requested: Option<VideoCodec>, reencoded: Option<String>, failed_items: usize },
    Failed(FailReason),
    Cancelled,
    NeedUrl,
    NotReady,
}

pub enum Event {
    Status(Status),
    /// `None` hides the bar's fill (idle / indeterminate).
    Progress(Option<f32>),
    Log(String),
    SetupFinished { ok: bool },
    JobFinished,
}

/// Sends events to the UI thread and wakes it up.
#[derive(Clone)]
pub struct Sink {
    tx: Sender<Event>,
    ctx: Option<eframe::egui::Context>,
}

impl Sink {
    /// ctx is `None` for headless use (no UI to wake up).
    pub fn new(tx: Sender<Event>, ctx: Option<eframe::egui::Context>) -> Self {
        Sink { tx, ctx }
    }

    pub fn send(&self, ev: Event) {
        let _ = self.tx.send(ev);
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }

    pub fn status(&self, s: Status) {
        self.send(Event::Status(s));
    }

    pub fn progress(&self, p: Option<f32>) {
        self.send(Event::Progress(p));
    }

    pub fn log(&self, line: impl Into<String>) {
        self.send(Event::Log(line.into()));
    }
}
