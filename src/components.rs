//! Prepares the helper programs (yt-dlp, FFmpeg, Deno) next to the app.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::events::{Sink, Status};
use crate::proc;

const USER_AGENT: &str = concat!("yt-dlp-simple-webm/", env!("CARGO_PKG_VERSION"));

enum Source {
    /// A single executable downloaded as-is.
    Exe { url: &'static str, file: &'static str },
    /// A zip archive; each `(suffix, file)` copies the entry whose path ends
    /// with `suffix` to `bin/file`.
    Zip { url: &'static str, entries: &'static [(&'static str, &'static str)] },
}

struct Component {
    name: &'static str,
    source: Source,
}

impl Component {
    fn files(&self) -> Vec<&'static str> {
        match &self.source {
            Source::Exe { file, .. } => vec![*file],
            Source::Zip { entries, .. } => entries.iter().map(|(_, f)| *f).collect(),
        }
    }
}

const COMPONENTS: &[Component] = &[
    Component {
        name: "yt-dlp",
        source: Source::Exe {
            url: "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
            file: "yt-dlp.exe",
        },
    },
    Component {
        name: "FFmpeg",
        source: Source::Zip {
            url: "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
            entries: &[("/bin/ffmpeg.exe", "ffmpeg.exe"), ("/bin/ffprobe.exe", "ffprobe.exe")],
        },
    },
    Component {
        name: "Deno",
        source: Source::Zip {
            url: "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip",
            entries: &[("deno.exe", "deno.exe")],
        },
    },
];

pub const YTDLP: &str = "yt-dlp.exe";
pub const DENO: &str = "deno.exe";

/// True when every helper program is present.
pub fn all_present(bin: &Path) -> bool {
    COMPONENTS
        .iter()
        .flat_map(|c| c.files())
        .all(|f| bin.join(f).is_file())
}

/// Downloads missing components (or all of them when `force`), then
/// optionally lets yt-dlp update itself.
pub fn prepare(bin: &Path, force: bool, check_update: bool, sink: &Sink) -> Result<(), String> {
    sink.status(Status::Checking);
    sink.progress(None);
    std::fs::create_dir_all(bin).map_err(|e| format!("{}: {e}", bin.display()))?;
    cleanup_temp(bin);

    let todo: Vec<&Component> = COMPONENTS
        .iter()
        .filter(|c| force || !c.files().iter().all(|f| bin.join(f).is_file()))
        .collect();
    let fresh_ytdlp = todo.iter().any(|c| c.name == "yt-dlp");

    for (i, comp) in todo.iter().enumerate() {
        sink.status(Status::Fetching { name: comp.name, index: i + 1, total: todo.len() });
        sink.progress(Some(0.0));
        install(comp, bin, sink).map_err(|e| format!("{}: {e}", comp.name))?;
        sink.log(format!("[setup] {} ready", comp.name));
    }

    if check_update && !fresh_ytdlp {
        sink.status(Status::UpdatingYtdlp);
        sink.progress(None);
        update_ytdlp(bin, sink);
    }

    log_versions(bin, sink);
    sink.progress(None);
    Ok(())
}

fn install(comp: &Component, bin: &Path, sink: &Sink) -> io::Result<()> {
    match &comp.source {
        Source::Exe { url, file } => {
            let tmp = bin.join(format!("{file}.download"));
            download(url, &tmp, sink)?;
            replace(&tmp, &bin.join(file))
        }
        Source::Zip { url, entries } => {
            let tmp = bin.join(format!("{}.zip.download", comp.name.to_ascii_lowercase()));
            download(url, &tmp, sink)?;
            sink.status(Status::Extracting { name: comp.name });
            sink.progress(None);
            let result = extract(&tmp, bin, entries);
            let _ = std::fs::remove_file(&tmp);
            result
        }
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(USER_AGENT)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        // Generous limit for the ~150 MB FFmpeg archive on slow lines, but
        // never hang forever on a stalled connection.
        .timeout_recv_body(Some(Duration::from_secs(30 * 60)))
        .build()
        .into()
}

fn download(url: &str, dest: &Path, sink: &Sink) -> io::Result<()> {
    sink.log(format!("[setup] GET {url}"));
    let resp = agent().get(url).call().map_err(io::Error::other)?;
    let total = resp.body().content_length();
    let mut reader = resp.into_body().into_reader();
    let mut out = BufWriter::new(File::create(dest)?);

    let mut buf = vec![0u8; 256 * 1024];
    let mut done: u64 = 0;
    let mut last = Instant::now();
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        done += n as u64;
        if last.elapsed() >= Duration::from_millis(100) {
            last = Instant::now();
            sink.progress(total.map(|t| (done as f32 / t.max(1) as f32).min(1.0)));
        }
    }
    out.flush()?;
    if let Some(t) = total
        && done != t {
            return Err(io::Error::other(format!("incomplete download ({done}/{t} bytes)")));
        }
    sink.progress(Some(1.0));
    sink.log(format!("[setup] {} bytes", done));
    Ok(())
}

fn extract(zip_path: &Path, bin: &Path, entries: &[(&str, &str)]) -> io::Result<()> {
    let mut archive = zip::ZipArchive::new(BufReader::new(File::open(zip_path)?))
        .map_err(io::Error::other)?;
    let mut found = vec![false; entries.len()];

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(io::Error::other)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(io::Error::other)?.replace('\\', "/");
        let Some(idx) = entries.iter().position(|(suffix, file)| {
            name.ends_with(suffix) || name == *file
        }) else {
            continue;
        };
        let file = entries[idx].1;
        let tmp = bin.join(format!("{file}.extract"));
        {
            let mut out = BufWriter::new(File::create(&tmp)?);
            io::copy(&mut entry, &mut out)?;
            out.flush()?;
        }
        replace(&tmp, &bin.join(file))?;
        found[idx] = true;
    }

    if let Some(missing) = entries.iter().zip(&found).find(|(_, f)| !**f) {
        return Err(io::Error::other(format!("{} not found in archive", missing.0 .1)));
    }
    Ok(())
}

fn replace(tmp: &Path, dest: &Path) -> io::Result<()> {
    if dest.exists() {
        // A running exe cannot be overwritten, but it can be renamed away.
        let old = dest.with_extension("old");
        let _ = std::fs::remove_file(&old);
        if std::fs::remove_file(dest).is_err() {
            std::fs::rename(dest, &old)?;
        }
    }
    std::fs::rename(tmp, dest)
}

fn cleanup_temp(bin: &Path) {
    if let Ok(rd) = std::fs::read_dir(bin) {
        for e in rd.flatten() {
            let p = e.path();
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(ext, "download" | "extract" | "old") {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

/// Lets yt-dlp update itself; gives up after two minutes so a stalled
/// network never keeps the app from becoming ready.
fn update_ytdlp(bin: &Path, sink: &Sink) {
    let exe = bin.join(YTDLP);
    let child = proc::command(&exe, bin)
        .arg("-U")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            sink.log(format!("[yt-dlp -U] {e}"));
            return;
        }
    };
    let pid = child.id();
    let out = child.stdout.take();
    let err = child.stderr.take();
    let readers = [out.map(|r| Box::new(r) as Box<dyn Read + Send>), err.map(|r| Box::new(r) as Box<dyn Read + Send>)]
        .into_iter()
        .flatten()
        .map(|r| {
            let sink = sink.clone();
            std::thread::spawn(move || {
                let mut text = String::new();
                let _ = BufReader::new(r).read_to_string(&mut text);
                for line in text.lines().filter(|l| !l.trim().is_empty()) {
                    sink.log(format!("[yt-dlp -U] {line}"));
                }
            })
        })
        .collect::<Vec<_>>();
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(200)),
            _ => {
                sink.log("[yt-dlp -U] timed out");
                proc::kill_tree(pid);
                let _ = child.wait();
                break;
            }
        }
    }
    for r in readers {
        let _ = r.join();
    }
}

fn log_versions(bin: &Path, sink: &Sink) {
    let probes: [(&str, &str, &[&str]); 3] = [
        ("yt-dlp", YTDLP, &["--version"]),
        ("ffmpeg", "ffmpeg.exe", &["-hide_banner", "-version"]),
        ("deno", DENO, &["--version"]),
    ];
    for (label, file, args) in probes {
        let v = proc::first_line(&bin.join(file), bin, args).unwrap_or_else(|| "?".into());
        sink.log(format!("[setup] {label}: {v}"));
    }
}
