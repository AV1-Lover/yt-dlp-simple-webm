#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod clipboard;
mod components;
mod download;
mod encode;
mod events;
mod fonts;
mod i18n;
mod icon;
mod proc;
mod settings;

use eframe::egui;

pub const APP_NAME: &str = "yt-dlp Simple WebM";

/// Debug-only headless mode used for testing:
/// `yt-dlp-simple-webm --cli <URL> [vp9|av1|av2|audio] [browser]`
#[cfg(debug_assertions)]
fn cli(args: &[String]) {
    use events::{Event, Sink};
    let paths = settings::AppPaths::resolve();
    let (tx, rx) = std::sync::mpsc::channel();
    let sink = Sink::new(tx, None);
    let printer = std::thread::spawn(move || {
        let lang = i18n::Lang::detect();
        for ev in rx {
            match ev {
                Event::Status(s) => println!("STATUS  {}", lang.status(&s)),
                Event::Log(l) => println!("LOG     {l}"),
                Event::Progress(_) => {}
                Event::SetupFinished { ok } => println!("SETUP   ok={ok}"),
                Event::JobFinished => println!("JOB     finished"),
            }
        }
    });
    let ok = components::prepare(&paths.bin, false, false, &sink).is_ok();
    if ok
        && let Some(url) = args.first() {
            let mode = args.get(1).map(String::as_str).unwrap_or("av1");
            let job = download::Job {
                urls: vec![url.clone()],
                out_dir: std::env::temp_dir().join("ysw-test-out"),
                cookie_browser: args.get(2).cloned(),
                codec: match mode {
                    "vp9" => settings::VideoCodec::Vp9,
                    "av2" => settings::VideoCodec::Av2,
                    _ => settings::VideoCodec::Av1,
                },
                audio_only: mode == "audio",
                playlist: std::env::var_os("YSW_PLAYLIST").is_some(),
                ip_version: settings::IpVersion::Auto,
            };
            download::run(job, paths.bin.clone(), download::Cancel::default(), sink.clone());
        }
    drop(sink);
    let _ = printer.join();
}

fn main() -> eframe::Result {
    #[cfg(debug_assertions)]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().map(String::as_str) == Some("--cli") {
            cli(&args[1..]);
            return Ok(());
        }
    }

    let icon_size = 64;
    let icon = egui::IconData {
        rgba: icon::render_icon(icon_size),
        width: icon_size,
        height: icon_size,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size(app::COMPACT_SIZE)
            .with_min_inner_size([480.0, app::COMPACT_SIZE[1]])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(APP_NAME, options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
