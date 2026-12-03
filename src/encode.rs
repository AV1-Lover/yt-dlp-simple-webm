//! Converts a downloaded file into WebM when it holds streams that WebM
//! cannot contain (e.g. H.264 video or AAC audio).
//!
//! Policy:
//! - VP9 / AV1 video and Opus audio are always copied, never re-encoded.
//! - Other video is re-encoded with the first working encoder of
//!   [`VIDEO_ENCODERS`] (hardware AV1 first, software VP9 last).
//! - Other audio is re-encoded to Opus 128 kbps.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;

use crate::download::Cancel;
use crate::events::{Sink, Status};
use crate::proc;

pub struct VideoEncoder {
    /// ffmpeg encoder name
    pub id: &'static str,
    /// Shown to the user
    pub label: &'static str,
    args: &'static [&'static str],
}

/// Highest priority first.
pub const VIDEO_ENCODERS: &[VideoEncoder] = &[
    VideoEncoder {
        id: "av1_nvenc",
        label: "AV1 (NVIDIA)",
        args: &["-preset", "p6", "-tune", "hq", "-rc", "vbr", "-cq", "30", "-b:v", "0"],
    },
    VideoEncoder {
        id: "av1_amf",
        label: "AV1 (AMD)",
        args: &["-usage", "transcoding", "-quality", "quality", "-rc", "qvbr", "-qvbr_quality_level", "30"],
    },
    VideoEncoder {
        id: "av1_qsv",
        label: "AV1 (Intel)",
        args: &["-preset", "slow", "-global_quality", "30"],
    },
    VideoEncoder {
        id: "vp9_qsv",
        label: "VP9 (Intel)",
        args: &["-global_quality", "30"],
    },
    VideoEncoder {
        id: "libvpx-vp9",
        label: "VP9 (Software)",
        args: &["-crf", "32", "-b:v", "0", "-row-mt", "1", "-deadline", "good", "-cpu-used", "4"],
    },
];

const OPUS_BITRATE: &str = "128k";

/// Codec names (as reported by ffprobe) that WebM can hold.
pub fn webm_video_ok(codec: &str) -> bool {
    matches!(codec, "vp9" | "av1" | "av2" | "vp8")
}

pub fn webm_audio_ok(codec: &str) -> bool {
    matches!(codec, "opus" | "vorbis")
}

/// Human-readable codec name for yt-dlp `vcodec`/`acodec` strings and
/// ffprobe codec names alike.
pub fn display_name(codec: &str) -> String {
    let c = codec.to_ascii_lowercase();
    let head = c.split('.').next().unwrap_or(&c);
    match head {
        "av01" | "av1" => "AV1".into(),
        "av02" | "av2" => "AV2".into(),
        "vp09" | "vp9" => "VP9".into(),
        "vp8" | "vp08" => "VP8".into(),
        "avc1" | "avc3" | "h264" => "H.264".into(),
        "hev1" | "hvc1" | "hevc" | "h265" => "H.265".into(),
        "opus" => "Opus".into(),
        "vorbis" => "Vorbis".into(),
        "mp4a" | "aac" => "AAC".into(),
        "mp3" => "MP3".into(),
        "flac" => "FLAC".into(),
        "ac-3" | "ac3" => "AC-3".into(),
        "ec-3" | "eac3" => "E-AC-3".into(),
        _ => codec.split('.').next().unwrap_or(codec).to_string(),
    }
}

#[derive(Debug, Default)]
pub struct Probe {
    pub video: Option<String>,
    pub audio: Option<String>,
    pub duration: Option<f64>,
}

pub fn probe(bin: &Path, file: &Path) -> Probe {
    let out = proc::command(&bin.join("ffprobe.exe"), bin)
        .args(["-v", "error", "-show_entries", "stream=codec_type,codec_name,disposition:format=duration", "-of", "json"])
        .arg(file)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let Ok(out) = out else { return Probe::default() };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else { return Probe::default() };
    let mut p = Probe {
        duration: v["format"]["duration"].as_str().and_then(|d| d.parse().ok()),
        ..Default::default()
    };
    for s in v["streams"].as_array().into_iter().flatten() {
        let name = s["codec_name"].as_str().map(str::to_owned);
        let cover = s["disposition"]["attached_pic"].as_i64() == Some(1);
        match s["codec_type"].as_str() {
            Some("video") if p.video.is_none() && !cover => p.video = name,
            Some("audio") if p.audio.is_none() => p.audio = name,
            _ => {}
        }
    }
    p
}

/// Indices into [`VIDEO_ENCODERS`] that work on this machine (probed once).
fn working_encoders(bin: &Path, sink: &Sink) -> &'static [usize] {
    static CACHE: OnceLock<Vec<usize>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let ok: Vec<usize> = VIDEO_ENCODERS
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                let status = proc::command(&bin.join("ffmpeg.exe"), bin)
                    .args(["-hide_banner", "-nostdin", "-loglevel", "error", "-f", "lavfi", "-i", "color=c=black:s=320x240:r=30", "-frames:v", "5", "-c:v", e.id])
                    .args(e.args)
                    .args(["-f", "null", "-"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                status.is_ok_and(|s| s.success())
            })
            .map(|(i, _)| i)
            .collect();
        let names: Vec<&str> = ok.iter().map(|&i| VIDEO_ENCODERS[i].id).collect();
        sink.log(format!("[encode] available encoders: {}", names.join(", ")));
        ok
    })
}

pub enum Outcome {
    /// Nothing needed converting.
    Unchanged,
    /// Converted; new path and a description such as "H.264 → AV1 (NVIDIA)".
    Converted(PathBuf, String),
    Cancelled,
}

/// Makes sure `file` is a WebM with WebM-compatible streams.
pub fn ensure_webm(bin: &Path, file: &Path, cancel: &Cancel, sink: &Sink) -> Result<Outcome, String> {
    let p = probe(bin, file);
    sink.log(format!(
        "[encode] streams: video={} audio={}",
        p.video.as_deref().unwrap_or("none"),
        p.audio.as_deref().unwrap_or("none")
    ));
    let is_webm = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("webm"));
    let video_ok = p.video.as_deref().is_none_or(webm_video_ok);
    let audio_ok = p.audio.as_deref().is_none_or(webm_audio_ok);
    if video_ok && audio_ok && is_webm {
        return Ok(Outcome::Unchanged);
    }

    let final_path = file.with_extension("webm");
    let tmp_path = file.with_extension("ysw-tmp.webm");

    let mut desc_audio = None;
    let mut audio_args: Vec<String> = match p.audio.as_deref() {
        None => vec!["-an".into()],
        Some(a) if webm_audio_ok(a) => vec!["-c:a".into(), "copy".into()],
        Some(a) => {
            desc_audio = Some(format!("{} → Opus", display_name(a)));
            vec!["-c:a".into(), "libopus".into(), "-b:a".into(), OPUS_BITRATE.into()]
        }
    };
    audio_args.splice(0..0, ["-map".to_string(), "0:a:0?".to_string()]);

    // Candidate video settings: copy, or each working encoder in order.
    let candidates: Vec<Option<&VideoEncoder>> = match p.video.as_deref() {
        None => vec![None],
        Some(v) if webm_video_ok(v) => vec![None],
        Some(_) => working_encoders(bin, sink).iter().map(|&i| Some(&VIDEO_ENCODERS[i])).collect(),
    };
    if candidates.is_empty() {
        return Err("no usable video encoder".into());
    }

    let mut last_err = String::new();
    for enc in candidates {
        let desc_video = match (enc, p.video.as_deref()) {
            (Some(e), Some(v)) => Some(format!("{} → {}", display_name(v), e.label)),
            _ => None,
        };
        let what = [desc_video.clone(), desc_audio.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
        let what = if what.is_empty() { "WebM".to_string() } else { what };

        let mut args: Vec<String> = vec!["-hide_banner".into(), "-nostdin".into(), "-y".into(), "-i".into()];
        args.push(file.to_string_lossy().into_owned());
        if p.video.is_some() {
            args.extend(["-map".into(), "0:v:0".into()]);
            match enc {
                Some(e) => {
                    args.extend(["-c:v".into(), e.id.into()]);
                    args.extend(e.args.iter().map(|s| s.to_string()));
                }
                None => args.extend(["-c:v".into(), "copy".into()]),
            }
        }
        args.extend(audio_args.iter().cloned());
        args.extend(["-map_metadata".into(), "0".into(), "-progress".into(), "pipe:1".into(), "-nostats".into()]);
        args.extend(["-f".into(), "webm".into()]);
        args.push(tmp_path.to_string_lossy().into_owned());

        sink.log(format!("[encode] ffmpeg {}", args.join(" ")));
        // Without a known duration the bar is shown as indeterminate.
        let start = p.duration.map(|_| 0.0);
        sink.status(Status::Encoding { what: what.clone(), percent: start });
        sink.progress(start);

        match run_ffmpeg(bin, &args, p.duration, &what, cancel, sink) {
            Ok(()) => {
                if final_path != *file {
                    let _ = std::fs::remove_file(&final_path);
                }
                std::fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;
                if final_path != *file {
                    let _ = std::fs::remove_file(file);
                }
                let desc = [desc_video, desc_audio].into_iter().flatten().collect::<Vec<_>>().join(", ");
                return Ok(if desc.is_empty() { Outcome::Unchanged } else { Outcome::Converted(final_path, desc) });
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp_path);
                if cancel.is_cancelled() {
                    return Ok(Outcome::Cancelled);
                }
                sink.log(format!("[encode] failed: {e}"));
                last_err = e;
            }
        }
    }
    Err(last_err)
}

fn run_ffmpeg(bin: &Path, args: &[String], duration: Option<f64>, what: &str, cancel: &Cancel, sink: &Sink) -> Result<(), String> {
    let mut child = proc::command(&bin.join("ffmpeg.exe"), bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    cancel.set_pid(Some(child.id()));
    if cancel.is_cancelled() {
        proc::kill_tree(child.id());
    }

    let err = child.stderr.take().unwrap();
    let err_thread = std::thread::spawn(move || {
        let mut tail: Vec<String> = Vec::new();
        for line in BufReader::new(err).lines().map_while(Result::ok) {
            if !line.trim().is_empty() {
                tail.push(line);
                if tail.len() > 20 {
                    tail.remove(0);
                }
            }
        }
        tail
    });

    let out = child.stdout.take().unwrap();
    let mut last = std::time::Instant::now();
    for line in BufReader::new(out).lines().map_while(Result::ok) {
        if let Some(us) = line.strip_prefix("out_time_us=")
            && let (Ok(us), Some(d)) = (us.trim().parse::<f64>(), duration)
                && d > 0.0 && last.elapsed() >= std::time::Duration::from_millis(200) {
                    last = std::time::Instant::now();
                    let pct = ((us / 1_000_000.0) / d).clamp(0.0, 1.0) as f32;
                    sink.progress(Some(pct));
                    sink.status(Status::Encoding { what: what.to_string(), percent: Some(pct) });
                }
    }
    let status = child.wait();
    cancel.set_pid(None);
    let tail = err_thread.join().unwrap_or_default();
    for l in &tail {
        sink.log(format!("[ffmpeg] {l}"));
    }
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(tail.last().cloned().unwrap_or_else(|| format!("ffmpeg exit code {:?}", s.code()))),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_names() {
        assert_eq!(display_name("avc1.640028"), "H.264");
        assert_eq!(display_name("av01.0.08M.08"), "AV1");
        assert_eq!(display_name("vp09.00.40.08"), "VP9");
        assert_eq!(display_name("mp4a.40.2"), "AAC");
        assert_eq!(display_name("opus"), "Opus");
        assert!(webm_video_ok("av1") && !webm_video_ok("h264"));
        assert!(webm_audio_ok("opus") && !webm_audio_ok("aac"));
    }
}
