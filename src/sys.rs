//! Small platform helpers: timestamps, default folders, folder pickers,
//! graceful child shutdown and (macOS) app activation.

use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

// ------------------------------------------------------------------ timestamp

#[cfg(unix)]
mod unix_time {
    use std::os::raw::{c_char, c_int, c_long};

    #[repr(C)]
    pub struct Tm {
        pub tm_sec: c_int,
        pub tm_min: c_int,
        pub tm_hour: c_int,
        pub tm_mday: c_int,
        pub tm_mon: c_int,
        pub tm_year: c_int,
        pub tm_wday: c_int,
        pub tm_yday: c_int,
        pub tm_isdst: c_int,
        pub tm_gmtoff: c_long,
        pub tm_zone: *const c_char,
    }

    extern "C" {
        fn time(t: *mut i64) -> i64;
        fn localtime_r(t: *const i64, tm: *mut Tm) -> *mut Tm;
    }

    /// (year, month 1-12, day, hour, minute, second)
    pub fn now() -> (i32, u32, u32, u32, u32, u32) {
        unsafe {
            let t = time(std::ptr::null_mut());
            let mut tm: Tm = std::mem::zeroed();
            if localtime_r(&t, &mut tm).is_null() {
                return (1970, 1, 1, 0, 0, 0);
            }
            (
                tm.tm_year + 1900,
                (tm.tm_mon + 1) as u32,
                tm.tm_mday as u32,
                tm.tm_hour as u32,
                tm.tm_min as u32,
                tm.tm_sec as u32,
            )
        }
    }
}

/// Local time formatted as `YYYYMMDD-HHMMSS`, used for file names.
pub fn local_stamp() -> String {
    #[cfg(windows)]
    let (y, mo, d, h, mi, s) = {
        #[repr(C)]
        struct SystemTime {
            w_year: u16,
            w_month: u16,
            w_day_of_week: u16,
            w_day: u16,
            w_hour: u16,
            w_minute: u16,
            w_second: u16,
            w_millis: u16,
        }
        extern "system" {
            fn GetLocalTime(st: *mut SystemTime);
        }
        let mut st: SystemTime = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut st) };
        (
            st.w_year as i32,
            st.w_month as u32,
            st.w_day as u32,
            st.w_hour as u32,
            st.w_minute as u32,
            st.w_second as u32,
        )
    };
    #[cfg(unix)]
    let (y, mo, d, h, mi, s) = unix_time::now();
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", y, mo, d, h, mi, s)
}

// ------------------------------------------------------------------ default dirs

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(windows)]
fn win_known_folder(id: &[u32; 4]) -> Option<PathBuf> {
    let path = crate::wintool::known_folder(id)?;
    Some(PathBuf::from(path))
}

pub fn default_shot_dir() -> String {
    #[cfg(windows)]
    {
        // FOLDERID_Pictures
        let pictures = win_known_folder(&[0x33E28130, 0x46764E1E, 0x39985A83, 0xBBC33B5C])
            .unwrap_or_else(|| home_dir().join("Pictures"));
        return pictures.join("ScrcpyLauncher").to_string_lossy().into_owned();
    }
    #[cfg(target_os = "macos")]
    {
        return home_dir()
            .join("Pictures")
            .join("ScrcpyLauncher")
            .to_string_lossy()
            .into_owned();
    }
    #[cfg(target_os = "linux")]
    {
        let base = xdg_user_dir("PICTURES")
            .filter(|p| p.starts_with('/'))
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("Pictures"));
        return base.join("ScrcpyLauncher").to_string_lossy().into_owned();
    }
    #[allow(unreachable_code)]
    home_dir().join("Pictures").join("ScrcpyLauncher").to_string_lossy().into_owned()
}

pub fn default_rec_dir() -> String {
    #[cfg(windows)]
    {
        // FOLDERID_Videos
        let videos = win_known_folder(&[0x18989B1D, 0x455B99B5, 0x7CAB1C84, 0xFCDDE474])
            .unwrap_or_else(|| home_dir().join("Videos"));
        return videos.join("ScrcpyLauncher").to_string_lossy().into_owned();
    }
    #[cfg(target_os = "macos")]
    {
        return home_dir()
            .join("Movies")
            .join("ScrcpyLauncher")
            .to_string_lossy()
            .into_owned();
    }
    #[cfg(target_os = "linux")]
    {
        let base = xdg_user_dir("VIDEOS")
            .filter(|p| p.starts_with('/'))
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("Videos"));
        return base.join("ScrcpyLauncher").to_string_lossy().into_owned();
    }
    #[allow(unreachable_code)]
    home_dir().join("Videos").join("ScrcpyLauncher").to_string_lossy().into_owned()
}

#[cfg(target_os = "linux")]
fn xdg_user_dir(kind: &str) -> Option<String> {
    let out = std::process::Command::new("xdg-user-dir")
        .arg(kind)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

// ------------------------------------------------------------------ files

/// Create the directory (if needed) and verify it is writable.
/// Err carries the OS error text.
pub fn ensure_dir_writable(dir: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(dir.trim());
    if path.as_os_str().is_empty() {
        return Err("empty path".into());
    }
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    let probe = path.join(".scrcpy-launcher-write-test");
    std::fs::write(&probe, b"ok").map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&probe);
    Ok(path)
}

/// `dir/scrcpy-<stamp>.<ext>`, avoiding collisions inside the same second.
pub fn unique_path(dir: &Path, ext: &str) -> PathBuf {
    let stamp = local_stamp();
    let first = dir.join(format!("scrcpy-{}.{}", stamp, ext));
    if !first.exists() {
        return first;
    }
    for n in 2..1000 {
        let p = dir.join(format!("scrcpy-{}-{}.{}", stamp, n, ext));
        if !p.exists() {
            return p;
        }
    }
    first
}

// ------------------------------------------------------------------ stop child

/// Ask the child to exit gracefully, then fall back to a hard kill.
/// `has_window`: the child owns a native window (main scrcpy session).
/// `false`: hidden recording session (`--no-window`) - use a console break /
/// SIGINT so the recorder finalizes its file.
pub fn graceful_stop(child: &mut Child, has_window: bool) {
    #[cfg(windows)]
    let sent = {
        if has_window {
            crate::wintool::post_close_to_pid(child.id())
        } else {
            crate::wintool::console_break(child.id())
        }
    };
    #[cfg(unix)]
    let sent = {
        let _ = has_window;
        unsafe_ext::kill_sigint(child.id() as i32)
    };

    if sent {
        let deadline = Instant::now() + Duration::from_millis(2500);
        loop {
            match child.try_wait() {
                Ok(Some(_)) => return,
                _ => {}
            }
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(unix)]
mod unsafe_ext {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    pub fn kill_sigint(pid: i32) -> bool {
        unsafe { kill(pid, 2) == 0 }
    }
}

// ------------------------------------------------------------------ folder picker

/// Show a folder picker. `owner` is a native parent window handle (Windows),
/// ignored elsewhere. Returns Ok(None) when cancelled.
pub fn pick_folder(owner: usize, start: &str) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let _ = start;
        let hwnd = owner as crate::wintool::HWND;
        return crate::wintool::pick_folder(hwnd);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = owner;
        let script = format!(
            "POSIX path of (choose folder with prompt \"{}\")",
            start.replace('\\', "\\\\").replace('"', "\\\"")
        );
        let out = std::process::Command::new("/usr/bin/osascript")
            .args(["-e", &script])
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().trim_end_matches('/').to_string();
            if p.is_empty() {
                Ok(None)
            } else {
                Ok(Some(p))
            }
        } else {
            // osascript exits 1 on "User canceled"; treat as cancel.
            Ok(None)
        }
    }
    #[cfg(target_os = "linux")]
    {
        let _ = owner;
        let start_slash = if start.ends_with('/') {
            start.to_string()
        } else {
            format!("{}/", start)
        };
        let attempts: [(&str, Vec<String>); 3] = [
            (
                "zenity",
                vec![
                    "--file-selection".into(),
                    "--directory".into(),
                    format!("--filename={}", start_slash),
                ],
            ),
            (
                "kdialog",
                vec!["--getexistingdirectory".into(), start.to_string()],
            ),
            (
                "yad",
                vec![
                    "--file-selection".into(),
                    "--directory".into(),
                    format!("--filename={}", start_slash),
                ],
            ),
        ];
        for (prog, args) in attempts {
            match std::process::Command::new(prog).args(&args).output() {
                Ok(out) => {
                    if out.status.success() {
                        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        return Ok(if p.is_empty() { None } else { Some(p) });
                    }
                    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    if err.is_empty() {
                        return Ok(None); // user cancelled
                    }
                    return Err(err);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err(String::new())
    }
}

// ------------------------------------------------------------------ macOS activation

/// Bring the app to the foreground (macOS: NSApplication activate).
#[cfg(target_os = "macos")]
pub fn activate_app() {
    use std::ffi::c_void;
    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const std::ffi::c_char) -> *mut c_void;
        fn sel_registerName(name: *const std::ffi::c_char) -> *mut c_void;
        fn objc_msgSend();
    }
    unsafe {
        let cls = objc_getClass(b"NSApplication\0".as_ptr() as *const _);
        if cls.is_null() {
            return;
        }
        let base = objc_msgSend as *const ();
        let shared: extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(base);
        let sel_shared = sel_registerName(b"sharedApplication\0".as_ptr() as *const _);
        let app = shared(cls, sel_shared);
        if app.is_null() {
            return;
        }
        let sel_responds = sel_registerName(b"respondsToSelector:\0".as_ptr() as *const _);
        let sel_activate = sel_registerName(b"activate\0".as_ptr() as *const _);
        let responds: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> u8 =
            std::mem::transmute(base);
        if responds(app, sel_responds, sel_activate) != 0 {
            let activate: extern "C" fn(*mut c_void, *mut c_void) = std::mem::transmute(base);
            activate(app, sel_activate);
        } else {
            let sel_legacy =
                sel_registerName(b"activateIgnoringOtherApps:\0".as_ptr() as *const _);
            let legacy: extern "C" fn(*mut c_void, *mut c_void, u8) =
                std::mem::transmute(base);
            legacy(app, sel_legacy, 1);
        }
    }
}
