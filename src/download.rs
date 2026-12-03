//! Runs yt-dlp for one URL and turns its output into status events.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::components::{DENO, YTDLP};
use crate::encode;
use crate::events::{FailReason, Sink, Status};
use crate::proc;
use crate::settings::{IpVersion, VideoCodec};

/// Marker that prefixes our machine-readable progress lines.
const PROGRESS_TAG: &str = "YSW-PROGRESS";

pub struct Job {
    pub urls: Vec<String>,
    pub out_dir: PathBuf,
    pub cookie_browser: Option<String>,
    pub codec: VideoCodec,
    pub audio_only: bool,
    pub playlist: bool,
    pub ip_version: IpVersion,
}

/// Lets the UI stop a running job.
#[derive(Clone, Default)]
pub struct Cancel {
    flag: Arc<AtomicBool>,
    pid: Arc<Mutex<Option<u32>>>,
}

impl Cancel {
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
        if let Some(pid) = *self.pid.lock().unwrap() {
            proc::kill_tree(pid);
        }
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    pub(crate) fn set_pid(&self, pid: Option<u32>) {
        *self.pid.lock().unwrap() = pid;
    }
}

/// Video codecs that can go into WebM without re-encoding.
const WEBM_VIDEO: &str = "[vcodec~='^(av0?1|av0?2|vp0?9)']";

/// Format selection, in order of preference:
/// 1. WebM-compatible video + Opus audio (no re-encoding at all)
/// 2. WebM-compatible video + other audio (audio is re-encoded to Opus)
/// 3. Any video (e.g. H.264 only; video is re-encoded afterwards)
///
/// Within each step the highest resolution wins (see [`sort_order`]); the
/// chosen codec only breaks ties. AV2 is unknown to yt-dlp's codec ranking,
/// so when it is chosen it is tried explicitly first.
pub fn format_selector(codec: VideoCodec, audio_only: bool) -> String {
    if audio_only {
        return "ba[acodec=opus]/ba/b".to_string();
    }
    let general = format!("bv{WEBM_VIDEO}+ba[acodec=opus]/bv{WEBM_VIDEO}+ba/bv+ba[acodec=opus]/bv+ba/b");
    if codec == VideoCodec::Av2 {
        let f = codec.filter();
        format!("bv{f}+ba[acodec=opus]/bv{f}+ba/{general}")
    } else {
        general
    }
}

/// yt-dlp `-S`: resolution and frame rate first, then the preferred codec.
pub fn sort_order(codec: VideoCodec) -> String {
    let pref = match codec {
        VideoCodec::Vp9 => "vp9",
        VideoCodec::Av1 | VideoCodec::Av2 => "av01",
    };
    format!("res,fps,vcodec:{pref},acodec:opus")
}

pub fn build_args(job: &Job, home: &Path, bin: &Path, path_file: &Path) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut push = |s: &str| a.push(s.to_string());

    push("--ignore-config");
    if job.playlist {
        // Each playlist gets its own folder named after the playlist.
        // Outside a playlist the folder part becomes "." (= the save folder).
        push("--yes-playlist");
    } else {
        // Only the video itself; a playlist-only URL yields its first entry.
        push("--no-playlist");
        push("--playlist-items");
        push("1");
    }
    push("--newline");
    push("--color");
    push("never");
    push("--no-mtime");
    push("--embed-metadata");
    push("--ffmpeg-location");
    push(&bin.to_string_lossy());
    push("--js-runtimes");
    push(&format!("deno:{}", bin.join(DENO).to_string_lossy()));
    push("-P");
    push(&home.to_string_lossy());
    push("-o");
    if job.playlist {
        push("%(playlist_title,playlist_id|.).100B/%(title).150B [%(id)s].%(ext)s");
    } else {
        push("%(title).150B [%(id)s].%(ext)s");
    }
    push("--progress-template");
    push(&format!(
        "download:{PROGRESS_TAG}|%(info.vcodec)s|%(info.acodec)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s|%(info.playlist_index)s|%(info.n_entries,info.playlist_count)s"
    ));
    push("--print-to-file");
    push("after_move:filepath");
    push(&path_file.to_string_lossy());
    push("-f");
    push(&debug_format_override().unwrap_or_else(|| format_selector(job.codec, job.audio_only)));
    push("-S");
    push(&sort_order(job.codec));
    if job.audio_only {
        // Opus is kept as .opus; AAC is kept as-is in .m4a (no re-encoding);
        // anything else becomes Opus.
        push("-x");
        push("--audio-format");
        // (yt-dlp matches the downloaded file's extension: AAC arrives as .m4a)
        push("m4a>m4a/aac>m4a/opus");
        push("--audio-quality");
        push("128K");
    } else {
        // mkv is only used when the streams can't go into WebM; such files
        // are re-encoded to WebM afterwards (see encode.rs).
        push("--merge-output-format");
        push("webm/mkv");
    }
    if let Some(ip) = job.ip_version.arg() {
        push(ip);
    }
    if let Some(b) = &job.cookie_browser {
        push("--cookies-from-browser");
        push(b);
    }
    if cfg!(debug_assertions) {
        // Debug builds: extra yt-dlp options for testing (e.g. "--playlist-items 1-2").
        for x in std::env::var("YSW_EXTRA").unwrap_or_default().split_whitespace() {
            push(x);
        }
    }
    push("--");
    for u in &job.urls {
        push(u);
    }
    a
}

/// Debug builds: `YSW_FORMAT` replaces the format selector (to test re-encoding).
fn debug_format_override() -> Option<String> {
    if cfg!(debug_assertions) {
        std::env::var("YSW_FORMAT").ok().filter(|s| !s.is_empty())
    } else {
        None
    }
}

enum Line {
    Out(String),
    Err(String),
}

/// Runs the job to completion. Always ends with a final status.
pub fn run(job: Job, bin: PathBuf, cancel: Cancel, sink: Sink) {
    sink.status(Status::Starting);
    sink.progress(None);

    if let Err(e) = std::fs::create_dir_all(&job.out_dir) {
        sink.status(Status::Failed(FailReason::SaveDir(e.to_string())));
        return;
    }

    // Audio-only jobs run in a private work folder. In the save folder,
    // yt-dlp would take an existing video "<title> [<id>].webm" for the
    // already-downloaded audio, extract from it and then delete the video.
    // The results are moved into the save folder afterwards.
    if job.audio_only {
        remove_stale_work_dirs(&job.out_dir);
        let work = job.out_dir.join(format!("{WORK_PREFIX}{}-{}", std::process::id(), crate::settings::now_secs()));
        if let Err(e) = std::fs::create_dir_all(&work) {
            sink.status(Status::Failed(FailReason::SaveDir(e.to_string())));
            return;
        }
        run_in(&job, &work, &bin, &cancel, &sink);
        let _ = std::fs::remove_dir_all(&work);
    } else {
        run_in(&job, &job.out_dir, &bin, &cancel, &sink);
    }
}

const WORK_PREFIX: &str = ".ysw-work-";

/// Deletes work folders left behind by a crash (older than 12 hours, so a
/// second running instance is never disturbed).
fn remove_stale_work_dirs(out_dir: &Path) {
    let Ok(rd) = std::fs::read_dir(out_dir) else { return };
    for e in rd.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > std::time::Duration::from_secs(12 * 3600));
        if old && e.file_name().to_string_lossy().starts_with(WORK_PREFIX) && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Moves a finished file from the work folder to the same relative place in
/// the save folder, replacing a file of the same name.
fn move_out(file: &Path, work: &Path, out_dir: &Path) -> std::io::Result<PathBuf> {
    let rel = file.strip_prefix(work).map(Path::to_path_buf).unwrap_or_else(|_| file.file_name().map(PathBuf::from).unwrap_or_default());
    let dest = out_dir.join(rel);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if std::fs::rename(file, &dest).is_err() {
        std::fs::copy(file, &dest)?;
        let _ = std::fs::remove_file(file);
    }
    Ok(dest)
}

/// Runs yt-dlp with `home` as its output folder.
fn run_in(job: &Job, home: &Path, bin: &Path, cancel: &Cancel, sink: &Sink) {
    let path_file = std::env::temp_dir().join(format!("ysw-{}-{}.txt", std::process::id(), crate::settings::now_secs()));
    let _ = std::fs::remove_file(&path_file);
    let args = build_args(job, home, bin, &path_file);
    sink.log(format!("[app] yt-dlp {}", args.iter().map(|s| quote(s)).collect::<Vec<_>>().join(" ")));

    let mut child = match proc::command(&bin.join(YTDLP), bin)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            sink.status(Status::Failed(FailReason::Other(e.to_string())));
            return;
        }
    };
    cancel.set_pid(Some(child.id()));
    if cancel.is_cancelled() {
        proc::kill_tree(child.id());
    }

    let (tx, rx) = std::sync::mpsc::channel::<Line>();
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let tx2 = tx.clone();
    let t1 = std::thread::spawn(move || pump(out, |l| { let _ = tx.send(Line::Out(l)); }));
    let t2 = std::thread::spawn(move || pump(err, |l| { let _ = tx2.send(Line::Err(l)); }));

    let requested = if job.audio_only { None } else { Some(job.codec) };
    let mut used: Option<VideoCodec> = None;
    let mut errors: Vec<String> = Vec::new();
    let mut destinations: Vec<PathBuf> = Vec::new();
    let mut last_progress = std::time::Instant::now() - std::time::Duration::from_secs(1);

    for line in rx {
        let (text, is_err) = match line {
            Line::Out(t) => (t, false),
            Line::Err(t) => (t, true),
        };
        if let Some(rest) = text.strip_prefix(PROGRESS_TAG) {
            let p = parse_progress(rest);
            let video = !job.audio_only && p.vcodec.as_deref().is_some_and(|v| v != "none");
            if video
                && let Some(c) = p.vcodec.as_deref().and_then(VideoCodec::from_vcodec) {
                    used = Some(c);
                }
            let codec = if video { p.vcodec.as_deref() } else { p.acodec.as_deref() }
                .filter(|c| *c != "none")
                .map(encode::display_name);
            let done = p.percent.is_some_and(|x| x >= 1.0);
            if done || last_progress.elapsed() >= std::time::Duration::from_millis(120) {
                last_progress = std::time::Instant::now();
                sink.progress(p.percent);
                sink.status(Status::Downloading { video, codec, percent: p.percent, speed: p.speed, eta: p.eta, item: p.item });
            }
            continue;
        }

        if let Some(dest) = text.strip_prefix("[download] Destination: ") {
            destinations.push(PathBuf::from(dest.trim()));
        }
        if text.starts_with("[Merger]") {
            sink.status(Status::Merging);
            sink.progress(None);
        } else if text.starts_with("[ExtractAudio]") {
            sink.status(Status::Converting);
            sink.progress(None);
        }
        if is_err && text.starts_with("ERROR:") {
            errors.push(text.clone());
        }
        sink.log(text);
    }
    let _ = t1.join();
    let _ = t2.join();
    let status = child.wait();
    cancel.set_pid(None);

    let files: Vec<PathBuf> = std::fs::read_to_string(&path_file)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    let _ = std::fs::remove_file(&path_file);

    if cancel.is_cancelled() {
        remove_partials(&destinations);
        sink.progress(None);
        sink.status(Status::Cancelled);
        return;
    }

    let files: Vec<PathBuf> = if home == job.out_dir {
        files
    } else {
        let mut moved = Vec::new();
        for f in files {
            match move_out(&f, home, &job.out_dir) {
                Ok(d) => moved.push(d),
                Err(e) => {
                    sink.progress(None);
                    sink.status(Status::Failed(FailReason::SaveDir(e.to_string())));
                    return;
                }
            }
        }
        moved
    };

    let ok = status.as_ref().is_ok_and(|s| s.success());
    // A playlist keeps going after an entry fails; count those failures
    // instead of failing the whole job when something was saved.
    let failed_items = if ok { 0 } else { errors.len().max(1) };
    if files.is_empty() {
        if ok {
            // Success without a moved file (e.g. already downloaded / nothing matched).
            sink.progress(Some(1.0));
            sink.status(Status::Done { file: String::new(), used, requested, reencoded: None, failed_items: 0 });
        } else {
            sink.progress(None);
            sink.status(Status::Failed(classify(&errors, status.ok().and_then(|s| s.code()))));
        }
        return;
    }

    let mut saved: Vec<PathBuf> = Vec::new();
    let mut reencoded = None;
    for file in files {
        if cancel.is_cancelled() {
            sink.progress(None);
            sink.status(Status::Cancelled);
            return;
        }
        let mut file = file;
        if !job.audio_only {
            match encode::ensure_webm(bin, &file, cancel, sink) {
                Ok(encode::Outcome::Unchanged) => {}
                Ok(encode::Outcome::Converted(path, desc)) => {
                    file = path;
                    reencoded = Some(desc);
                }
                Ok(encode::Outcome::Cancelled) => {
                    sink.progress(None);
                    sink.status(Status::Cancelled);
                    return;
                }
                Err(e) => {
                    sink.progress(None);
                    sink.status(Status::Failed(FailReason::Other(e)));
                    return;
                }
            }
        }
        sink.log(format!("[app] saved: {}", file.display()));
        saved.push(file);
    }

    let last = saved.last().cloned().unwrap_or_default();
    if !job.audio_only && (used.is_none() || reencoded.is_some()) {
        used = probe_codec(bin, &last);
    }
    let file_name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = if saved.len() > 1 {
        // Playlist: show its folder and how many files were saved.
        let folder = last.parent().filter(|d| *d != job.out_dir).map(file_name);
        format!("{} ({})", folder.unwrap_or_else(|| file_name(&last)), saved.len())
    } else {
        file_name(&last)
    };
    sink.progress(Some(1.0));
    sink.status(Status::Done { file: name, used, requested, reencoded, failed_items });
}

/// Deletes the temporary files of a cancelled download.
fn remove_partials(destinations: &[PathBuf]) {
    for d in destinations {
        let name = d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        for suffix in [".part", ".ytdl", ".temp"] {
            let _ = std::fs::remove_file(d.with_file_name(format!("{name}{suffix}")));
        }
        // Per-format intermediates (title [id].f401.mp4) are never final output.
        if name.rsplit('.').nth(1).is_some_and(|f| f.len() > 1 && f.starts_with('f') && f[1..].chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
            let _ = std::fs::remove_file(d);
        }
    }
}

fn pump<R: Read>(r: R, mut f: impl FnMut(String)) {
    let mut reader = BufReader::new(r);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let s = String::from_utf8_lossy(&buf);
                // yt-dlp may redraw with carriage returns; keep the last segment.
                let s = s.trim_end_matches(['\r', '\n']);
                let s = s.rsplit('\r').next().unwrap_or(s).trim_end();
                if !s.is_empty() {
                    f(s.to_string());
                }
            }
        }
    }
}

struct Progress {
    item: Option<(u32, u32)>,
    vcodec: Option<String>,
    acodec: Option<String>,
    percent: Option<f32>,
    speed: Option<f64>,
    eta: Option<u64>,
}

fn parse_progress(rest: &str) -> Progress {
    let parts: Vec<&str> = rest.trim_start_matches('|').split('|').collect();
    let get = |i: usize| parts.get(i).copied().filter(|s| !s.is_empty() && *s != "NA" && *s != "None");
    let num = |i: usize| get(i).and_then(|s| s.parse::<f64>().ok());
    let downloaded = num(2);
    let total = num(3).or(num(4));
    let percent = match (downloaded, total) {
        (Some(d), Some(t)) if t > 0.0 => Some((d / t).clamp(0.0, 1.0) as f32),
        _ => None,
    };
    Progress {
        vcodec: get(0).map(str::to_owned),
        acodec: get(1).map(str::to_owned),
        percent,
        speed: num(5),
        eta: num(6).map(|e| e.max(0.0) as u64),
        item: match (num(7), num(8)) {
            (Some(i), Some(n)) if n > 1.0 => Some((i as u32, n as u32)),
            _ => None,
        },
    }
}

fn classify(errors: &[String], code: Option<i32>) -> FailReason {
    let all = errors.join("\n");
    let lower = all.to_lowercase();
    if lower.contains("requested format is not available") {
        FailReason::NoFormat
    } else if lower.contains("cookie") && (lower.contains("could not") || lower.contains("failed to")) {
        FailReason::Cookies
    } else if lower.contains("sign in to confirm") || lower.contains("--cookies") {
        FailReason::SignIn
    } else if let Some(last) = errors.last() {
        FailReason::Other(last.trim_start_matches("ERROR:").trim().to_string())
    } else {
        FailReason::Other(format!("exit code {}", code.map(|c| c.to_string()).unwrap_or("?".into())))
    }
}

/// Asks ffprobe which video codec ended up in the file.
fn probe_codec(bin: &Path, file: &Path) -> Option<VideoCodec> {
    let line = proc::first_line(
        &bin.join("ffprobe.exe"),
        bin,
        &[
            "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=codec_name",
            "-of", "default=nw=1:nk=1", &file.to_string_lossy(),
        ],
    )?;
    match line.as_str() {
        "vp9" => Some(VideoCodec::Vp9),
        "av1" => Some(VideoCodec::Av1),
        s if s.starts_with("av2") => Some(VideoCodec::Av2),
        _ => None,
    }
}

fn quote(s: &str) -> String {
    if s.is_empty() || s.contains([' ', '|', '&', '\'', '"', '[', ']', '(', ')']) {
        format!("\"{}\"", s.replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_prefers_webm_then_any_video() {
        let s = format_selector(VideoCodec::Av1, false);
        assert!(s.starts_with("bv[vcodec~='^(av0?1|av0?2|vp0?9)']+ba[acodec=opus]/"));
        assert!(s.ends_with("/bv+ba/b"));
        assert_eq!(format_selector(VideoCodec::Av1, true), "ba[acodec=opus]/ba/b");
        assert!(format_selector(VideoCodec::Av2, false).starts_with("bv[vcodec~='^av0?2']+ba[acodec=opus]/"));
        assert_eq!(sort_order(VideoCodec::Vp9), "res,fps,vcodec:vp9,acodec:opus");
    }

    #[test]
    fn progress_parsing() {
        let p = parse_progress("|av01.0.08M.08|none|500|1000|NA|2048.5|12");
        assert_eq!(p.percent, Some(0.5));
        assert_eq!(p.eta, Some(12));
        assert_eq!(VideoCodec::from_vcodec(p.vcodec.as_deref().unwrap()), Some(VideoCodec::Av1));
        let p = parse_progress("|none|opus|10|NA|40|NA|NA");
        assert_eq!(p.acodec.as_deref(), Some("opus"));
        assert_eq!(p.item, None);
        let p = parse_progress("|vp9|opus|10|NA|40|NA|NA|3|12");
        assert_eq!(p.item, Some((3, 12)));
        assert_eq!(p.percent, Some(0.25));
        assert_eq!(p.speed, None);
    }
}
