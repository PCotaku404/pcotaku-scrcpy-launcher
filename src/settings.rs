//! Persistent settings stored as `key=value` lines in `settings.conf`.
//!
//! Paths:
//!  - Windows: `%APPDATA%\ScrcpyLauncher\settings.conf`
//!  - macOS:   `~/Library/Application Support/ScrcpyLauncher/settings.conf`
//!  - Linux:   `$XDG_CONFIG_HOME/ScrcpyLauncher/settings.conf` (or `~/.config/...`)

use std::path::PathBuf;

use crate::i18n::Lang;

#[derive(Clone)]
pub struct Settings {
    pub lang: Option<Lang>,
    /// Transport phone audio to the computer (Android 11+). `audio_transport=on|off`
    pub audio_transport: bool,
    /// `h264` (default) or `h265`.
    pub codec: String,
    /// Manual bitrate mode; when false the auto table is used.
    pub bitrate_manual: bool,
    /// Mbps text while in manual mode (stored as `bitrate=<value>`).
    pub bitrate_value: String,
    /// `mkv` (default) or `mp4`.
    pub container: String,
    /// Restart the main session with `--record` instead of a hidden second session.
    pub low_end: bool,
    /// Windows only: borderless scrcpy window + attached floating toolbar.
    pub custom_bar: bool,
    pub shot_dir: String,
    pub rec_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: None,
            audio_transport: true,
            codec: "h264".into(),
            bitrate_manual: false,
            bitrate_value: String::new(),
            container: "mkv".into(),
            low_end: false,
            custom_bar: true,
            shot_dir: String::new(),
            rec_dir: String::new(),
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(target_os = "linux")]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("ScrcpyLauncher").join("settings.conf"))
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings::default();
        let Some(path) = config_path() else {
            return s;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return s;
        };
        for line in text.lines() {
            let line = line.trim();
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "lang" => s.lang = Lang::from_code(value),
                "audio_transport" => s.audio_transport = value != "off",
                "codec" => {
                    s.codec = if value == "h265" { "h265" } else { "h264" }.into();
                }
                "bitrate" => {
                    if value == "auto" {
                        s.bitrate_manual = false;
                        s.bitrate_value.clear();
                    } else {
                        s.bitrate_manual = true;
                        s.bitrate_value = value.to_string();
                    }
                }
                "container" => {
                    s.container = if value == "mp4" { "mp4" } else { "mkv" }.into();
                }
                "low_end" => s.low_end = value == "on",
                "custom_bar" => s.custom_bar = value != "off",
                "shot_dir" => s.shot_dir = value.to_string(),
                "rec_dir" => s.rec_dir = value.to_string(),
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(path) = config_path() else { return };
        if let Some(dir) = path.parent() {
            if std::fs::create_dir_all(dir).is_err() {
                return;
            }
        }
        let onoff = |b: bool| if b { "on" } else { "off" };
        let one_line = |s: &str| s.replace(['\r', '\n'], " ");
        let bitrate = if self.bitrate_manual {
            self.bitrate_value.trim().to_string()
        } else {
            "auto".to_string()
        };
        let mut body = String::new();
        if let Some(lang) = self.lang {
            body.push_str(&format!("lang={}\n", lang.code()));
        }
        body.push_str(&format!(
            "audio_transport={}\ncodec={}\nbitrate={}\ncontainer={}\nlow_end={}\nshot_dir={}\nrec_dir={}\ncustom_bar={}\n",
            onoff(self.audio_transport),
            self.codec,
            one_line(&bitrate),
            self.container,
            onoff(self.low_end),
            one_line(&self.shot_dir),
            one_line(&self.rec_dir),
            onoff(self.custom_bar),
        ));
        let _ = std::fs::write(path, body);
    }
}
