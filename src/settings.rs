use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::i18n::Lang;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum VideoCodec {
    Vp9,
    Av1,
    Av2,
}

impl VideoCodec {
    pub const ALL: [VideoCodec; 3] = [VideoCodec::Vp9, VideoCodec::Av1, VideoCodec::Av2];

    pub fn label(self) -> &'static str {
        match self {
            VideoCodec::Vp9 => "VP9",
            VideoCodec::Av1 => "AV1",
            VideoCodec::Av2 => "AV2",
        }
    }

    /// yt-dlp format filter matching this codec's `vcodec` string.
    pub fn filter(self) -> &'static str {
        match self {
            VideoCodec::Vp9 => "[vcodec~='^vp0?9']",
            VideoCodec::Av1 => "[vcodec~='^av0?1']",
            VideoCodec::Av2 => "[vcodec~='^av0?2']",
        }
    }

    /// Classifies a `vcodec` string reported by yt-dlp.
    pub fn from_vcodec(vcodec: &str) -> Option<VideoCodec> {
        let v = vcodec.to_ascii_lowercase();
        if v.starts_with("vp09") || v.starts_with("vp9") {
            Some(VideoCodec::Vp9)
        } else if v.starts_with("av01") || v.starts_with("av1") {
            Some(VideoCodec::Av1)
        } else if v.starts_with("av02") || v.starts_with("av2") {
            Some(VideoCodec::Av2)
        } else {
            None
        }
    }
}

/// Which IP version yt-dlp connects with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum IpVersion {
    #[default]
    Auto,
    V4,
    V6,
}

impl IpVersion {
    pub const ALL: [IpVersion; 3] = [IpVersion::Auto, IpVersion::V4, IpVersion::V6];

    /// yt-dlp option, if any.
    pub fn arg(self) -> Option<&'static str> {
        match self {
            IpVersion::Auto => None,
            IpVersion::V4 => Some("--force-ipv4"),
            IpVersion::V6 => Some("--force-ipv6"),
        }
    }
}

/// Browsers supported by yt-dlp's `--cookies-from-browser`.
pub const COOKIE_BROWSERS: &[(&str, &str)] = &[
    ("firefox", "Firefox"),
    ("chrome", "Google Chrome"),
    ("edge", "Microsoft Edge"),
    ("brave", "Brave"),
    ("opera", "Opera"),
    ("vivaldi", "Vivaldi"),
    ("chromium", "Chromium"),
    ("whale", "Naver Whale"),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Option<Lang>,
    pub save_dir: String,
    /// yt-dlp browser id, empty = no cookies
    pub cookie_browser: String,
    pub video_codec: VideoCodec,
    pub audio_only: bool,
    /// Download every entry when the URL contains a playlist.
    pub playlist: bool,
    pub ip_version: IpVersion,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: None,
            save_dir: default_save_dir().to_string_lossy().into_owned(),
            cookie_browser: String::new(),
            video_codec: VideoCodec::Av1,
            audio_only: false,
            playlist: false,
            ip_version: IpVersion::Auto,
        }
    }
}

const SAVE_SUBDIR: &str = "yt-dlp-simple-webm";

/// `<Videos folder>\yt-dlp-simple-webm`, following the user's Windows
/// setting for the Videos folder (it may have been moved, e.g. to D:).
pub fn default_save_dir() -> PathBuf {
    videos_folder().unwrap_or_else(legacy_videos_folder).join(SAVE_SUBDIR)
}

fn legacy_videos_folder() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Videos")
}

/// Turns the text of the "Save to" field into an absolute folder:
/// expands `%VAR%`, and resolves relative paths against the default
/// folder's parent (helpers run with a different working directory).
pub fn resolve_save_dir(text: &str) -> PathBuf {
    let text = expand_env(text.trim());
    if text.is_empty() {
        return default_save_dir();
    }
    let p = PathBuf::from(&text);
    if p.is_absolute() {
        p
    } else {
        let base = videos_folder().unwrap_or_else(legacy_videos_folder);
        base.join(p)
    }
}

/// Expands Windows-style `%NAME%` variables; unknown ones are left as-is.
fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(v) => out.push_str(&v),
                    Err(_) => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(windows)]
fn videos_folder() -> Option<PathBuf> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    // FOLDERID_Videos {18989B1D-99B5-455B-841C-AB7C74E4DDFC}
    const FOLDERID_VIDEOS: Guid = Guid(0x18989B1D, 0x99B5, 0x455B, [0x84, 0x1C, 0xAB, 0x7C, 0x74, 0xE4, 0xDD, 0xFC]);

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetKnownFolderPath(rfid: *const Guid, flags: u32, token: *mut c_void, path: *mut *mut u16) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoTaskMemFree(pv: *mut c_void);
    }

    let mut ptr: *mut u16 = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(&FOLDERID_VIDEOS, 0, std::ptr::null_mut(), &mut ptr) };
    let result = if hr >= 0 && !ptr.is_null() {
        let len = (0..).take_while(|&i| unsafe { *ptr.add(i) } != 0).count();
        let wide = unsafe { std::slice::from_raw_parts(ptr, len) };
        Some(PathBuf::from(std::ffi::OsString::from_wide(wide)))
    } else {
        None
    };
    if !ptr.is_null() {
        unsafe { CoTaskMemFree(ptr.cast()) };
    }
    result.filter(|p| !p.as_os_str().is_empty())
}

#[cfg(not(windows))]
fn videos_folder() -> Option<PathBuf> {
    None
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Settings>(&b).ok())
            .map(|mut s| {
                // Earlier versions always used %USERPROFILE%\Videos; follow a
                // moved Videos folder unless the user picked a folder.
                let legacy = legacy_videos_folder().join(SAVE_SUBDIR);
                if s.save_dir.trim().is_empty() || Path::new(s.save_dir.trim()) == legacy {
                    s.save_dir = default_save_dir().to_string_lossy().into_owned();
                }
                s
            })
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Ok(json) = serde_json::to_vec_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, path);
            }
        }
    }
}

/// Where the app keeps its helper programs and settings.
#[derive(Clone, Debug)]
pub struct AppPaths {
    pub bin: PathBuf,
    pub settings: PathBuf,
}

impl AppPaths {
    /// Prefers the folder next to the executable (portable); falls back to
    /// %LOCALAPPDATA% when that folder is not writable (e.g. Program Files).
    pub fn resolve() -> AppPaths {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let root = if is_writable(&exe_dir) {
            exe_dir
        } else {
            let base = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir);
            base.join("yt-dlp-simple-webm")
        };
        let bin = root.join("bin");
        let _ = std::fs::create_dir_all(&bin);
        AppPaths {
            settings: root.join("yt-dlp-simple-webm.json"),
            bin,
        }
    }
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(".ysw-write-test");
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_dir_resolution() {
        let up = std::env::var("USERPROFILE").unwrap_or_default();
        assert_eq!(expand_env("%USERPROFILE%\\x"), format!("{up}\\x"));
        assert_eq!(expand_env("a%NO_SUCH_VAR_YSW%b"), "a%NO_SUCH_VAR_YSW%b");
        assert_eq!(expand_env("100%"), "100%");
        assert!(resolve_save_dir("sub").is_absolute());
        assert_eq!(resolve_save_dir("  "), default_save_dir());
    }
}
