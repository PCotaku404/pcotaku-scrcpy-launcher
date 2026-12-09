mod i18n;
mod theme;

use eframe::egui;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
extern "system" {
    fn FreeConsole() -> i32;
}

#[cfg(windows)]
const ADB_BIN: &str = "adb.exe";
#[cfg(windows)]
const SCRCPY_BIN: &str = "scrcpy.exe";
#[cfg(windows)]
const DEV_ROOT: &str = r"E:\pcotaku-scrcpy-launcher\tools\scrcpy-win64-v5.0.1";

#[cfg(target_os = "linux")]
const ADB_BIN: &str = "adb";
#[cfg(target_os = "linux")]
const SCRCPY_BIN: &str = "scrcpy";
#[cfg(target_os = "linux")]
const DEV_ROOT: &str = "/usr/bin";

#[cfg(target_os = "macos")]
const ADB_BIN: &str = "adb";
#[cfg(target_os = "macos")]
const SCRCPY_BIN: &str = "scrcpy";
#[cfg(target_os = "macos")]
const DEV_ROOT: &str = "/opt/homebrew/bin";

const MAX_LOG_LINES: usize = 200;
#[cfg(windows)]
const fn platform_label() -> &'static str {
    " · Windows (x86-64)"
}
#[cfg(target_os = "macos")]
const fn platform_label() -> &'static str {
    " · macOS (Apple Silicon)"
}
#[cfg(target_os = "linux")]
const fn platform_label() -> &'static str {
    " · Linux (x86-64)"
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Resolve a scrcpy runtime binary.
/// Windows: <exe dir>/scrcpy-win64-v5.0.1/<name>, then dev path, then PATH.
/// macOS: <app>/Contents/Resources/scrcpy/<name>, then PATH, then Homebrew path.
fn runtime_binary(name: &str) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(windows)]
            let candidates = [dir.join("scrcpy-win64-v5.0.1").join(name)];
            #[cfg(target_os = "macos")]
            let candidates = [
                dir.join("../Resources/scrcpy").join(name),
                dir.join("scrcpy").join(name),
            ];
            #[cfg(target_os = "linux")]
            let candidates = [
                dir.join("scrcpy").join(name),
                dir.join("../lib/scrcpy").join(name),
            ];
            for p in candidates.iter() {
                if p.is_file() {
                    return p.clone();
                }
            }
        }
    }
    if let Some(p) = find_in_path(name) {
        return p;
    }
    PathBuf::from(DEV_ROOT).join(name)
}

#[derive(Clone)]
struct Device {
    serial: String,
    model: String,
    state: String,
}

impl Device {
    /// adb serial for wireless devices looks like "192.168.1.5:5555".
    fn is_wireless(&self) -> bool {
        self.serial.contains(':') && self.serial.parse::<u64>().is_err()
    }

    /// Android emulator transports are named "emulator-5554" - no colon, so the
    /// wireless check treats them as USB phones, and one-click would happily
    /// run `adb tcpip` against a simulator. Automation tools (MAA and friends)
    /// also reach the same emulator through its adb port as "127.0.0.1:5555".
    fn is_emulator(&self) -> bool {
        self.serial.starts_with("emulator-")
            || self.serial.starts_with("127.0.0.1:")
            || self.serial.starts_with("localhost:")
    }

    /// A physical phone attached over USB: the only kind that supports `adb tcpip`.
    fn is_usb(&self) -> bool {
        !self.is_wireless() && !self.is_emulator()
    }

    /// Short label for the UI.
    fn kind(&self, lang: i18n::Lang) -> &'static str {
        use i18n::K;
        if self.is_emulator() {
            i18n::t(lang, K::KindEmulator)
        } else if self.is_wireless() {
            i18n::t(lang, K::KindWireless)
        } else {
            i18n::t(lang, K::KindUsb)
        }
    }
}

enum AppMsg {
    Devices(Vec<Device>),
    Error(String),
    Log(String),
    /// Wireless operation finished; text is a human-readable result.
    WirelessResult(String),
    /// Android 11+ pairing succeeded; carries the result text and phone IP for pre-filling.
    Paired(String, String),
}

/// Read the device's WLAN IP via adb shell (several fallbacks across ROMs).
fn device_wlan_ip(adb: &std::path::Path, serial: &str) -> Option<String> {
    // Method 1: modern ip command
    if let Ok(out) = hidden_command(adb)
        .args(["-s", serial, "shell", "ip", "-f", "inet", "addr", "show", "wlan0"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("inet ") {
                let ip = rest.split('/').next().unwrap_or("").trim();
                if !ip.is_empty() && ip != "127.0.0.1" {
                    return Some(ip.to_string());
                }
            }
        }
    }
    // Method 2: DHCP property (common on MIUI / older ROMs)
    if let Ok(out) = hidden_command(adb)
        .args(["-s", serial, "shell", "getprop", "dhcp.wlan0.ipaddress"])
        .output()
    {
        let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !ip.is_empty() && ip != "127.0.0.1" {
            return Some(ip);
        }
    }
    None
}

struct LauncherApp {
    devices: Vec<Device>,
    selected: usize,
    rx: Receiver<AppMsg>,
    tx: Sender<AppMsg>,
    scanning: bool,
    resolution: usize,
    custom_size: String,
    fps: usize,
    keep_awake: bool,
    status: String,
    logs: Vec<String>,
    child: Option<Child>,
    /// Manual wireless address input (IP[:port]).
    wireless_addr: String,
    /// Android 11+ pairing: address from "Pair device with pairing code" (IP:pair_port).
    pair_addr: String,
    /// Android 11+ pairing: 6-digit pairing code shown on the phone.
    pair_code: String,
    wireless_busy: bool,
    /// 0 = USB one-click, 1 = pairing code, 2 = manual connect.
    wireless_tab: usize,
    dark: bool,
    show_log: bool,
    scroll_to_log: bool,
    show_about: bool,
    lang: i18n::Lang,
    /// Window title is re-applied only when the language changes.
    title_lang: Option<i18n::Lang>,
}

fn hidden_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    // GUI apps launched by double-click have no valid inherited stdin.
    // Inheriting it into a child with CREATE_NO_WINDOW makes CreateProcess
    // fail with ERROR_NOT_SUPPORTED (os error 50). Always give children a
    // null stdin so spawn works regardless of how the GUI was started.
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Noto Sans SC covers Chinese and Japanese kana but has no Hangul, so a
/// Korean face is registered behind it as the fallback for that script.
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto".to_owned(),
        egui::FontData::from_owned(include_bytes!("../assets/NotoSansSC-VF.ttf").to_vec()).into(),
    );
    fonts.font_data.insert(
        "nanum".to_owned(),
        egui::FontData::from_owned(include_bytes!("../assets/NanumGothic-Regular.ttf").to_vec())
            .into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let list = fonts.families.entry(family).or_default();
        list.insert(0, "noto".to_owned());
        list.insert(1, "nanum".to_owned());
    }
    ctx.set_fonts(fonts);
}

impl LauncherApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let dark = match std::env::var("SCRCPY_GUI_THEME").ok().as_deref() {
            Some("dark") => true,
            Some("light") => false,
            _ => cc.egui_ctx.style().visuals.dark_mode,
        };
        theme::apply(&cc.egui_ctx, dark);
        let lang = i18n::load_lang().unwrap_or_else(i18n::system_lang);
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            devices: Vec::new(),
            selected: 0,
            rx,
            tx,
            scanning: false,
            resolution: 1,
            custom_size: "960".to_owned(),
            fps: 1,
            keep_awake: true,
            status: i18n::t(lang, i18n::K::Ready).to_owned(),
            logs: Vec::new(),
            child: None,
            wireless_addr: String::new(),
            pair_addr: String::new(),
            pair_code: String::new(),
            wireless_busy: false,
            wireless_tab: 0,
            dark,
            show_log: false,
            scroll_to_log: false,
            show_about: false,
            lang,
            title_lang: None,
        };
        app.scan_devices();
        app
    }

    fn scan_devices(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.status = i18n::t(self.lang, i18n::K::Scanning).to_owned();
        let lang = self.lang;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let adb = runtime_binary(ADB_BIN);
            let result = match hidden_command(&adb).args(["devices", "-l"]).output() {
                Ok(out) => {
                    let text = String::from_utf8_lossy(&out.stdout);
                    let mut devices = Vec::new();
                    for line in text.lines().skip(1) {
                        let line = line.trim();
                        if line.is_empty() {
                            continue;
                        }
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.len() < 2 {
                            continue;
                        }
                        let serial = parts[0].to_string();
                        let state = parts[1].to_string();
                        let model = parts
                            .iter()
                            .find_map(|p| p.strip_prefix("model:"))
                            .map(|s| s.replace('_', " "))
                            .unwrap_or_else(|| i18n::tf(lang, i18n::K::DeviceFallback, &[&serial]));
                        devices.push(Device { serial, model, state });
                    }
                    // USB phones first, then wireless, then emulators.
                    devices.sort_by_key(|d| (!d.is_usb(), d.is_emulator()));
                    AppMsg::Devices(devices)
                }
                Err(e) => AppMsg::Error(i18n::tf(lang, i18n::K::ErrAdb, &[&e.to_string()])),
            };
            let _ = tx.send(result);
        });
    }

    fn launch(&mut self) {
        if self.devices.is_empty() {
            self.status = i18n::t(self.lang, i18n::K::NoDevices).to_owned();
            return;
        }
        let device = &self.devices[self.selected];
        if device.state != "device" {
            self.status = i18n::tf(
                self.lang,
                i18n::K::DevUnusable,
                &[&device.serial, &device.state],
            );
            return;
        }

        let size = match self.resolution {
            0 => "720".to_string(),
            1 => "960".to_string(),
            2 => "1280".to_string(),
            3 => "0".to_string(),
            _ => self.custom_size.clone(),
        };

        let mut args: Vec<String> = vec![
            "-s".into(),
            device.serial.clone(),
            "--screen-off-timeout=86400".into(),
        ];
        if self.keep_awake {
            args.push("-w".into());
        }
        if size != "0" {
            args.push(format!("--max-size={}", size));
        }
        match self.fps {
            0 => args.push("--max-fps=15".into()),
            1 => args.push("--max-fps=30".into()),
            2 => args.push("--max-fps=60".into()),
            _ => {}
        }
        args.push("--video-bit-rate=4M".into());

        let serial = device.serial.clone();
        let tx = self.tx.clone();
        let lang = self.lang;
        let size_label = if size == "0" {
            i18n::t(lang, i18n::K::Native)
        } else {
            size.as_str()
        };
        let awake = i18n::t(
            lang,
            if self.keep_awake {
                i18n::K::KeepAwakeOn
            } else {
                i18n::K::KeepAwakeOff
            },
        );
        self.status = i18n::tf(lang, i18n::K::Started, &[&device.model, size_label, awake]);
        self.logs
            .push(i18n::tf(lang, i18n::K::LogLaunch, &[&args.join(" ")]));

        thread::spawn(move || {
            let adb = runtime_binary(ADB_BIN);
            let _ = hidden_command(&adb)
                .args(["-s", &serial, "shell", "input", "keyevent", "224"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        });

        let scrcpy = runtime_binary(SCRCPY_BIN);
        match hidden_command(&scrcpy)
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(mut child) => {
                if let Some(stdout) = child.stdout.take() {
                    let tx = tx.clone();
                    thread::spawn(move || {
                        for line in BufReader::new(stdout).lines() {
                            match line {
                                Ok(line) => {
                                    let _ = tx.send(AppMsg::Log(line));
                                }
                                Err(_) => break,
                            }
                        }
                    });
                }
                if let Some(stderr) = child.stderr.take() {
                    let tx = tx.clone();
                    thread::spawn(move || {
                        for line in BufReader::new(stderr).lines() {
                            match line {
                                Ok(line) => {
                                    let _ = tx.send(AppMsg::Log(line));
                                }
                                Err(_) => break,
                            }
                        }
                    });
                }
                self.child = Some(child);
            }
            Err(e) => {
                let err = e.to_string();
                self.status = i18n::tf(self.lang, i18n::K::LaunchFailed, &[&err]);
                let log = i18n::tf(self.lang, i18n::K::LogLaunchFailed, &[&err]);
                self.logs.push(log);
            }
        }
    }

    fn stop_scrcpy(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.status = i18n::t(self.lang, i18n::K::StoppedStatus).to_owned();
        self.logs
            .push(i18n::t(self.lang, i18n::K::LogStopped).to_owned());
    }

    /// Enable wireless ADB on the selected USB device: tcpip 5555 -> read IP -> connect.
    fn enable_wireless(&mut self) {
        if self.wireless_busy {
            return;
        }
        if self.devices.is_empty() {
            self.status = i18n::t(self.lang, i18n::K::NoUsb).to_owned();
            return;
        }
        // Prefer the selected row, but fall back to any usable USB device: the
        // same phone often shows up twice (USB + wireless), and picking the
        // wireless row used to abort silently with a confusing message.
        let idx = if self.devices[self.selected].is_usb()
            && self.devices[self.selected].state == "device"
        {
            self.selected
        } else {
            match self
                .devices
                .iter()
                .position(|d| d.is_usb() && d.state == "device")
            {
                Some(i) => i,
                None => {
                    // Tell "cable unplugged" apart from "plugged but not ready"
                    // (e.g. the on-phone USB-debugging prompt was not accepted).
                    if let Some(d) = self.devices.iter().find(|d| d.is_usb()) {
                        self.status =
                            i18n::tf(self.lang, i18n::K::UsbNotReady, &[&d.state]);
                    } else {
                        self.status = i18n::t(self.lang, i18n::K::NoCable).to_owned();
                    }
                    return;
                }
            }
        };
        let device = &self.devices[idx];
        let serial = device.serial.clone();
        let model = device.model.clone();
        self.wireless_busy = true;
        let lang = self.lang;
        self.status = i18n::tf(lang, i18n::K::Enabling, &[&model]);
        self.logs.push(i18n::tf(lang, i18n::K::LogEnable, &[&serial]));
        let tx = self.tx.clone();

        thread::spawn(move || {
            let adb = runtime_binary(ADB_BIN);
            let result = (|| -> Result<String, String> {
                // Read the WLAN IP BEFORE `tcpip`: that command restarts adbd in
                // TCP mode and the USB serial becomes unusable for a moment
                // ("error: closed"), so reading afterwards reliably fails.
                let ip = device_wlan_ip(&adb, &serial)
                    .ok_or_else(|| i18n::t(lang, i18n::K::WlanIpFailed).to_string())?;
                let target = format!("{}:5555", ip);

                // Switch device to TCP/IP mode on port 5555
                let out = hidden_command(&adb)
                    .args(["-s", &serial, "tcpip", "5555"])
                    .output()
                    .map_err(|e| i18n::tf(lang, i18n::K::TcpipExecFailed, &[&e.to_string()]))?;
                if !out.status.success() {
                    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    let detail = if err.is_empty() {
                        i18n::t(lang, i18n::K::Unknown)
                    } else {
                        err.as_str()
                    };
                    return Err(i18n::tf(lang, i18n::K::TcpipFailed, &[detail]));
                }

                // adbd restarts in TCP mode asynchronously; the restart takes
                // 1-3s depending on the ROM, so retry instead of a single try.
                let mut last = String::new();
                for attempt in 1..=4 {
                    thread::sleep(Duration::from_millis(if attempt == 1 { 1200 } else { 1500 }));
                    let out = hidden_command(&adb)
                        .args(["connect", &target])
                        .output()
                        .map_err(|e| i18n::tf(lang, i18n::K::ConnectExecFailed, &[&e.to_string()]))?;
                    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    let combined = format!("{} {}", text, stderr).trim().to_string();
                    if combined.contains("connected to") || combined.contains("already connected") {
                        return Ok(i18n::tf(lang, i18n::K::WirelessOn, &[&target, &combined]));
                    }
                    last = combined;
                }
                Err(i18n::tf(lang, i18n::K::ConnectRetried, &[&target, &last]))
            })();
            let _ = tx.send(match result {
                Ok(msg) => AppMsg::WirelessResult(msg),
                Err(e) => AppMsg::Error(e),
            });
        });
    }

    /// Connect to a manually entered IP[:port].
    fn connect_wireless(&mut self) {
        if self.wireless_busy {
            return;
        }
        let addr = self.wireless_addr.trim().to_string();
        if addr.is_empty() {
            self.status = i18n::t(self.lang, i18n::K::EnterIpPort).to_owned();
            return;
        }
        // Android 11+ wireless debugging listens on a random port, not 5555.
        // Silently appending a default port would fail for every modern phone
        // and look like a broken feature, so ask for the full address instead.
        if !addr.contains(':') {
            self.status = i18n::t(self.lang, i18n::K::NeedPort).to_owned();
            return;
        }
        self.wireless_busy = true;
        let lang = self.lang;
        self.status = i18n::tf(lang, i18n::K::Connecting, &[&addr]);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let adb = runtime_binary(ADB_BIN);
            let result = match hidden_command(&adb).args(["connect", &addr]).output() {
                Ok(out) => {
                    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    let combined = format!("{} {}", text, stderr);
                    if combined.contains("connected to") || combined.contains("already connected") {
                        Ok(i18n::tf(lang, i18n::K::Connected, &[&addr]))
                    } else {
                        Err(i18n::tf(lang, i18n::K::ConnectFailed, &[combined.trim()]))
                    }
                }
                Err(e) => Err(i18n::tf(lang, i18n::K::ConnectExecFailed, &[&e.to_string()])),
            };
            let _ = tx.send(match result {
                Ok(msg) => AppMsg::WirelessResult(msg),
                Err(e) => AppMsg::Error(e),
            });
        });
    }

    /// Run `adb pair` once. The bool in the error marks a stale adb server
    /// (protocol fault / empty status), which is worth one retry after
    /// `adb kill-server`.
    fn adb_pair_once(
        adb: &std::path::Path,
        addr: &str,
        code: &str,
        lang: i18n::Lang,
    ) -> Result<String, (String, bool)> {
        match hidden_command(adb).args(["pair", addr, code]).output() {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let combined = format!("{} {}", stdout, stderr).trim().to_string();
                let lower = combined.to_lowercase();
                if lower.contains("successfully paired") || lower.contains("paired to") {
                    Ok(combined)
                } else {
                    let stale = lower.contains("protocol fault")
                        || lower.contains("couldn't read status")
                        || lower.contains("undefined error")
                        || lower.contains("connection refused");
                    let detail = if combined.is_empty() {
                        i18n::t(lang, i18n::K::Unknown)
                    } else {
                        combined.as_str()
                    };
                    Err((i18n::tf(lang, i18n::K::PairFailed, &[detail]), stale))
                }
            }
            Err(e) => Err((i18n::tf(lang, i18n::K::PairExecFailed, &[&e.to_string()]), false)),
        }
    }

    /// Android 11+ wireless debugging: `adb pair IP:pair_port CODE`.
    /// A stale local adb server often answers with `protocol fault`; retry once
    /// after killing the server. On success adb discovers the device over mDNS,
    /// so we just refresh the device list instead of asking for a second port.
    fn pair_wireless(&mut self) {
        if self.wireless_busy {
            return;
        }
        let addr = self.pair_addr.trim().to_string();
        let code = self.pair_code.trim().to_string();
        if addr.is_empty() || code.is_empty() {
            self.status = i18n::t(self.lang, i18n::K::PairNeedInput).to_owned();
            return;
        }
        if !addr.contains(':') {
            self.status = i18n::t(self.lang, i18n::K::PairNeedPort).to_owned();
            return;
        }
        self.wireless_busy = true;
        let lang = self.lang;
        self.status = i18n::tf(lang, i18n::K::Pairing, &[&addr]);
        self.logs.push(format!(">>> adb pair {} {}", addr, code));
        let tx = self.tx.clone();
        let addr_for_log = addr.clone();
        thread::spawn(move || {
            let adb = runtime_binary(ADB_BIN);
            let mut result = Self::adb_pair_once(&adb, &addr, &code, lang);
            let need_retry = matches!(&result, Err((_, stale)) if *stale);
            if need_retry {
                tx.send(AppMsg::Log(
                    i18n::t(lang, i18n::K::PairRetryLog).to_owned(),
                ))
                .ok();
                let _ = hidden_command(&adb).arg("kill-server").output();
                result = Self::adb_pair_once(&adb, &addr, &code, lang);
                if result.is_ok() {
                    tx.send(AppMsg::Log(
                        i18n::t(lang, i18n::K::LogKillServer).to_owned(),
                    ))
                    .ok();
                }
            }
            let msg = match result {
                Ok(detail) => {
                    let ip = addr_for_log.rsplit_once(':').map(|p| p.0).unwrap_or(&addr_for_log).to_string();
                    let msg = i18n::tf(lang, i18n::K::PairedOk, &[&detail]);
                    AppMsg::Paired(msg, ip)
                }
                Err((e, _)) => AppMsg::Error(e),
            };
            let _ = tx.send(msg);
        });
    }

    /// Disconnect the selected wireless device, or the manually entered address.
    fn disconnect_wireless(&mut self) {
        if self.wireless_busy {
            return;
        }
        let target = if self.selected < self.devices.len() && self.devices[self.selected].is_wireless() {
            self.devices[self.selected].serial.clone()
        } else if !self.wireless_addr.trim().is_empty() {
            let mut a = self.wireless_addr.trim().to_string();
            if !a.contains(':') { a.push_str(":5555"); }
            a
        } else {
            self.status = i18n::t(self.lang, i18n::K::PickWireless).to_owned();
            return;
        };
        self.wireless_busy = true;
        let lang = self.lang;
        self.status = i18n::tf(lang, i18n::K::Disconnecting, &[&target]);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let adb = runtime_binary(ADB_BIN);
            let result = match hidden_command(&adb).args(["disconnect", &target]).output() {
                Ok(out) => {
                    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    Ok(i18n::tf(lang, i18n::K::Disconnected, &[&target, &text]))
                }
                Err(e) => Err(i18n::tf(lang, i18n::K::DisconnectExecFailed, &[&e.to_string()])),
            };
            let _ = tx.send(match result {
                Ok(msg) => AppMsg::WirelessResult(msg),
                Err(e) => AppMsg::Error(e),
            });
        });
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // eframe re-applies the OS appearance after startup (and on system
        // theme changes), which silently overrides the visuals pushed by
        // `theme::apply`. The main panel is painted by hand from our palette so
        // it looks fine, but anything egui draws itself - the About dialog,
        // tooltips - then follows the OS theme instead. Keep them in sync.
        if ctx.style().visuals.dark_mode != self.dark {
            theme::apply(ctx, self.dark);
        }
        if self.title_lang != Some(self.lang) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(
                i18n::t(self.lang, i18n::K::AppTitle).to_owned(),
            ));
            self.title_lang = Some(self.lang);
        }
        let mut got_log = false;
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                AppMsg::Devices(devices) => {
                    let count = devices.len();
                    // Keep the user's selection stable across re-sorts (USB rows
                    // now come first, so a raw index would drift).
                    let prev_serial = self.devices.get(self.selected).map(|d| d.serial.clone());
                    self.devices = devices;
                    self.selected = prev_serial
                        .and_then(|s| self.devices.iter().position(|d| d.serial == s))
                        .unwrap_or(0)
                        .min(self.devices.len().saturating_sub(1));
                    self.status = i18n::tf(
                        self.lang,
                        i18n::K::ScanDone,
                        &[&count.to_string()],
                    );
                    self.scanning = false;
                }
                AppMsg::Error(e) => {
                    self.status = e.clone();
                    self.logs.push(format!("!!! {}", e));
                    self.scanning = false;
                    self.wireless_busy = false;
                }
                AppMsg::WirelessResult(msg) => {
                    self.status = msg.clone();
                    self.logs.push(format!(">>> {}", msg));
                    self.wireless_busy = false;
                    // Refresh the device list so the new wireless device shows up.
                    self.scan_devices();
                }
                AppMsg::Paired(msg, ip) => {
                    self.status = msg.clone();
                    self.logs.push(format!(">>> {}", msg));
                    self.wireless_busy = false;
                    // Android 11+ pairing registers the device with the adb
                    // server, which then discovers it over mDNS. No manual
                    // connect is needed - just refresh the device list.
                    if self.wireless_addr.trim().is_empty() {
                        self.wireless_addr = ip.clone();
                    }
                    self.scan_devices();
                }
                AppMsg::Log(line) => {
                    self.logs.push(line);
                    if self.logs.len() > MAX_LOG_LINES {
                        self.logs.drain(..self.logs.len() - MAX_LOG_LINES);
                    }
                    got_log = true;
                }
            }
        }
        if got_log {
            ctx.request_repaint();
        }

        let p = theme::palette(self.dark);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.window).inner_margin(egui::Margin::same(20)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // ---------- Header ----------
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("Scrcpy Launcher")
                                        .size(23.0)
                                        .strong()
                                        .color(p.text),
                                );
                                ui.add_space(2.0);
                                theme::caption(ui, p, i18n::t(self.lang, i18n::K::Subtitle));
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let theme_label = i18n::t(
                                        self.lang,
                                        if self.dark {
                                            i18n::K::ThemeLight
                                        } else {
                                            i18n::K::ThemeDark
                                        },
                                    );
                                    if theme::secondary(ui, p, theme_label, true).clicked() {
                                        self.dark = !self.dark;
                                        theme::apply(ctx, self.dark);
                                        ctx.request_repaint();
                                    }
                                    if theme::secondary(
                                        ui,
                                        p,
                                        i18n::t(self.lang, i18n::K::AboutBtn),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        self.show_about = true;
                                    }
                                    if theme::secondary(ui, p, self.lang.short(), true)
                                        .on_hover_text(i18n::t(self.lang, i18n::K::LangHint))
                                        .clicked()
                                    {
                                        self.lang = self.lang.next();
                                        i18n::save_lang(self.lang);
                                    }
                                },
                            );
                        });

                        ui.add_space(12.0);

                        // ---------- Device ----------
                        theme::card(ui, p, |ui| {
                            theme::section(ui, p, i18n::t(self.lang, i18n::K::SectionDevice));
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                let refresh_w = 66.0;
                                let combo_w = (ui.available_width() - refresh_w - 8.0).max(120.0);
                                if self.scanning {
                                    ui.label(
                                        egui::RichText::new(i18n::t(self.lang, i18n::K::Scanning))
                                            .size(13.0)
                                            .color(p.text_weak),
                                    );
                                } else if self.devices.is_empty() {
                                    ui.label(
                                        egui::RichText::new(i18n::t(self.lang, i18n::K::NoDeviceHint))
                                            .size(13.0)
                                            .color(p.text_weak),
                                    );
                                } else {
                                    let selected = &self.devices[self.selected];
                                    let kind = selected.kind(self.lang);
                                    egui::ComboBox::from_id_salt("device")
                                        .width(combo_w)
                                        .selected_text(format!("{} ({})", selected.model, kind))
                                        .show_ui(ui, |ui| {
                                            for (i, d) in self.devices.iter().enumerate() {
                                                let kind = d.kind(self.lang);
                                                let text = format!(
                                                    "{} ({}) [{}]",
                                                    d.model, kind, d.serial
                                                );
                                                ui.selectable_value(&mut self.selected, i, text);
                                            }
                                        });
                                }
                                if theme::secondary(
                                    ui,
                                    p,
                                    i18n::t(self.lang, i18n::K::Refresh),
                                    !self.scanning,
                                )
                                .clicked()
                                {
                                    self.scan_devices();
                                }
                            });

                            if let Some(d) = self.devices.get(self.selected) {
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    let (kind, color) = if d.is_emulator() {
                                        (
                                            i18n::t(self.lang, i18n::K::KindEmulator),
                                            p.text_weak,
                                        )
                                    } else if d.is_wireless() {
                                        (i18n::t(self.lang, i18n::K::KindWireless), p.accent)
                                    } else {
                                        (i18n::t(self.lang, i18n::K::KindUsb), p.success)
                                    };
                                    theme::pill(ui, p, kind, color);
                                    ui.label(
                                        egui::RichText::new(&d.model).size(12.5).color(p.text),
                                    );
                                    ui.label(
                                        egui::RichText::new(&d.serial)
                                            .size(11.5)
                                            .color(p.text_weak),
                                    );
                                });
                            }
                        });

                        ui.add_space(10.0);

                        // ---------- Session ----------
                        theme::card(ui, p, |ui| {
                            theme::section(ui, p, i18n::t(self.lang, i18n::K::SectionScreen));
                            ui.add_space(10.0);

                            ui.label(
                                egui::RichText::new(i18n::t(self.lang, i18n::K::Resolution))
                                    .size(12.0)
                                    .color(p.text_weak),
                            );
                            ui.add_space(4.0);
                            theme::segmented(
                                ui,
                                p,
                                &mut self.resolution,
                                &[
                                    "720p",
                                    "960p",
                                    "1280p",
                                    i18n::t(self.lang, i18n::K::Native),
                                    i18n::t(self.lang, i18n::K::Custom),
                                ],
                            );
                            if self.resolution == 4 {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(i18n::t(self.lang, i18n::K::Width))
                                            .size(12.0)
                                            .color(p.text_weak),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.custom_size)
                                            .hint_text("960")
                                            .desired_width(80.0),
                                    );
                                });
                            }

                            ui.add_space(12.0);
                            ui.label(
                                egui::RichText::new(i18n::t(self.lang, i18n::K::Fps))
                                    .size(12.0)
                                    .color(p.text_weak),
                            );
                            ui.add_space(4.0);
                            theme::segmented(
                                ui,
                                p,
                                &mut self.fps,
                                &[
                                    "15",
                                    "30",
                                    "60",
                                    i18n::t(self.lang, i18n::K::Native),
                                ],
                            );

                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(i18n::t(self.lang, i18n::K::KeepAwakeLabel))
                                        .size(13.5)
                                        .color(p.text),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        theme::toggle(ui, p, &mut self.keep_awake);
                                    },
                                );
                            });
                        });

                        ui.add_space(10.0);

                        // ---------- Wireless ----------
                        theme::card(ui, p, |ui| {
                            theme::section(ui, p, i18n::t(self.lang, i18n::K::SectionWireless));
                            ui.add_space(10.0);
                            theme::segmented(
                                ui,
                                p,
                                &mut self.wireless_tab,
                                &[
                                    i18n::t(self.lang, i18n::K::TabUsb),
                                    i18n::t(self.lang, i18n::K::TabPair),
                                    i18n::t(self.lang, i18n::K::TabManual),
                                ],
                            );
                            ui.add_space(12.0);

                            match self.wireless_tab {
                                0 => {
                                    theme::caption(
                                        ui,
                                        p,
                                        i18n::t(self.lang, i18n::K::UsbHint),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if theme::tinted(
                                            ui,
                                            p,
                                            i18n::t(self.lang, i18n::K::EnableFromUsb),
                                            !self.wireless_busy,
                                        )
                                        .clicked()
                                        {
                                            self.enable_wireless();
                                        }
                                        if theme::secondary(
                                            ui,
                                            p,
                                            i18n::t(self.lang, i18n::K::Disconnect),
                                            !self.wireless_busy,
                                        )
                                        .clicked()
                                        {
                                            self.disconnect_wireless();
                                        }
                                    });
                                }
                                1 => {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(i18n::t(
                                                self.lang,
                                                i18n::K::PairAddr,
                                            ))
                                                .size(12.0)
                                                .color(p.text_weak),
                                        );
                                        let width = (ui.available_width() - 70.0).max(120.0);
                                        ui.add_enabled(
                                            !self.wireless_busy,
                                            egui::TextEdit::singleline(&mut self.pair_addr)
                                                .hint_text("192.168.1.5:37371")
                                                .desired_width(width),
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(i18n::t(
                                                self.lang,
                                                i18n::K::PairCode,
                                            ))
                                                .size(12.0)
                                                .color(p.text_weak),
                                        );
                                        ui.add_enabled(
                                            !self.wireless_busy,
                                            egui::TextEdit::singleline(&mut self.pair_code)
                                                .hint_text("123456")
                                                .desired_width(90.0),
                                        );
                                        if theme::tinted(
                                            ui,
                                            p,
                                            i18n::t(self.lang, i18n::K::PairBtn),
                                            !self.wireless_busy,
                                        )
                                        .clicked()
                                        {
                                            self.pair_wireless();
                                        }
                                    });
                                    ui.add_space(8.0);
                                    theme::caption(
                                        ui,
                                        p,
                                        i18n::t(self.lang, i18n::K::PairHint),
                                    );
                                }
                                _ => {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(i18n::t(
                                                self.lang,
                                                i18n::K::Addr,
                                            ))
                                                .size(12.0)
                                                .color(p.text_weak),
                                        );
                                        let width = (ui.available_width() - 52.0).max(120.0);
                                        ui.add_enabled(
                                            !self.wireless_busy,
                                            egui::TextEdit::singleline(&mut self.wireless_addr)
                                                .hint_text("192.168.1.5:37541")
                                                .desired_width(width),
                                        );
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if theme::tinted(
                                            ui,
                                            p,
                                            i18n::t(self.lang, i18n::K::ConnectBtn),
                                            !self.wireless_busy,
                                        )
                                        .clicked()
                                        {
                                            self.connect_wireless();
                                        }
                                        if theme::secondary(
                                            ui,
                                            p,
                                            i18n::t(self.lang, i18n::K::Disconnect),
                                            !self.wireless_busy,
                                        )
                                        .clicked()
                                        {
                                            self.disconnect_wireless();
                                        }
                                    });
                                    ui.add_space(8.0);
                                    theme::caption(
                                        ui,
                                        p,
                                        i18n::t(self.lang, i18n::K::ManualHint),
                                    );
                                }
                            }
                        });

                        ui.add_space(12.0);

                        // ---------- Actions ----------
                        let running = self.child.is_some();
                        ui.horizontal(|ui| {
                            let stop_w = 92.0;
                            let start_w = (ui.available_width() - stop_w - 8.0).max(120.0);
                            let start = ui.add_sized(
                                [start_w, 42.0],
                                egui::Button::new(
                                    egui::RichText::new(i18n::t(
                                        self.lang,
                                        i18n::K::StartMirror,
                                    ))
                                        .size(15.0)
                                        .strong()
                                        .color(egui::Color32::WHITE),
                                )
                                .fill(p.accent)
                                .corner_radius(egui::CornerRadius::same(10)),
                            );
                            if start.clicked() {
                                self.launch();
                            }
                            let stop = ui.add_sized(
                                [stop_w, 42.0],
                                egui::Button::new(
                                    egui::RichText::new(i18n::t(self.lang, i18n::K::StopBtn))
                                        .size(14.0)
                                        .color(p.text),
                                )
                                .fill(p.control)
                                .corner_radius(egui::CornerRadius::same(10)),
                            );
                            if stop.clicked() && running {
                                self.stop_scrcpy();
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            theme::pill(
                                ui,
                                p,
                                i18n::t(
                                    self.lang,
                                    if running {
                                        i18n::K::Running
                                    } else {
                                        i18n::K::StoppedBadge
                                    },
                                ),
                                if running { p.success } else { p.text_weak },
                            );
                            ui.label(
                                egui::RichText::new(&self.status)
                                    .size(11.5)
                                    .color(p.text_weak),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let label = i18n::t(
                                        self.lang,
                                        if self.show_log {
                                            i18n::K::HideLog
                                        } else {
                                            i18n::K::ShowLog
                                        },
                                    );
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(label)
                                                    .size(11.5)
                                                    .color(p.text_weak),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        self.show_log = !self.show_log;
                                        if self.show_log {
                                            self.scroll_to_log = true;
                                        }
                                    }
                                    if self.show_log
                                        && ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new(i18n::t(
                                                        self.lang,
                                                        i18n::K::Clear,
                                                    ))
                                                        .size(11.5)
                                                        .color(p.text_weak),
                                                )
                                                .frame(false),
                                            )
                                            .clicked()
                                    {
                                        self.logs.clear();
                                    }
                                },
                            );
                        });

                        if self.show_log {
                            ui.add_space(8.0);
                            let log_frame = egui::Frame::new()
                                .fill(p.control)
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    egui::ScrollArea::vertical()
                                        .max_height(140.0)
                                        .stick_to_bottom(true)
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            if self.logs.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(i18n::t(
                                                        self.lang,
                                                        i18n::K::NoOutput,
                                                    ))
                                                        .size(11.0)
                                                        .color(p.text_weak),
                                                );
                                            }
                                            for line in &self.logs {
                                                ui.label(
                                                    egui::RichText::new(line)
                                                        .monospace()
                                                        .size(11.0)
                                                        .color(p.text_weak),
                                                );
                                            }
                                        });
                                });
                            if self.scroll_to_log {
                                ui.scroll_to_rect(
                                    log_frame.response.rect,
                                    Some(egui::Align::BOTTOM),
                                );
                                self.scroll_to_log = false;
                            }
                        }

                        ui.add_space(8.0);
                    });
            });

        // ---------- About ----------
        if self.show_about {
            // Recompute the palette here: if the theme was toggled this same
            // frame, the outer `p` is one frame stale and the dialog would
            // flash the old colours for a frame.
            let p = theme::palette(self.dark);
            let mut open = true;
            let mut close_clicked = false;
            egui::Window::new(i18n::t(self.lang, i18n::K::AboutBtn))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                // Paint the dialog like a main-window card so it never falls
                // back to egui's stock light/dark window frame.
                .frame(
                    egui::Frame::new()
                        .fill(p.card)
                        .stroke(egui::Stroke::new(1.0_f32, p.separator))
                        .corner_radius(egui::CornerRadius::same(14))
                        .inner_margin(egui::Margin::same(16))
                        .shadow(egui::epaint::Shadow {
                            offset: [0, 4],
                            blur: 24,
                            spread: 0,
                            color: egui::Color32::from_black_alpha(if p.dark { 90 } else { 28 }),
                        }),
                )
                .show(ctx, |ui| {
                    ui.set_max_width(380.0);
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new("Scrcpy Launcher")
                            .size(19.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "v{}{}",
                            env!("CARGO_PKG_VERSION"),
                            platform_label()
                        ))
                        .size(12.0)
                        .color(p.text_weak),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(i18n::t(self.lang, i18n::K::AboutDesc))
                        .size(12.5)
                        .color(p.text),
                    );
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    theme::caption(ui, p, i18n::t(self.lang, i18n::K::SectionLicenses));
                    ui.add_space(6.0);
                    for line in [
                        "scrcpy 5.0.1 · Apache-2.0 · github.com/Genymobile/scrcpy",
                        "Android platform-tools (adb) · Apache-2.0",
                        "eframe / egui · MIT OR Apache-2.0",
                        "Noto Sans SC · SIL OFL 1.1",
                        "Nanum Gothic · SIL OFL 1.1",
                    ] {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(line).size(11.5).color(p.text_weak),
                            )
                            .selectable(true),
                        );
                    }
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(i18n::t(self.lang, i18n::K::Privacy))
                            .size(11.5)
                            .color(p.text_weak),
                    );
                    ui.add_space(10.0);
                    if theme::secondary(ui, p, i18n::t(self.lang, i18n::K::CloseBtn), true)
                        .clicked()
                    {
                        close_clicked = true;
                    }
                });
            self.show_about = open && !close_clicked;
        }

        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

fn app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../assets/128.png");
    let decoder = png::Decoder::new(bytes.as_slice());
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    Some(egui::IconData {
        rgba: buf[..info.buffer_size()].to_vec(),
        width: info.width,
        height: info.height,
    })
}

fn main() -> eframe::Result<()> {
    // Detach from any inherited console (e.g. launched from a terminal),
    // so no empty black window stays behind the GUI.
    #[cfg(windows)]
    unsafe {
        FreeConsole();
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([600.0, 800.0])
        .with_min_inner_size([540.0, 680.0])
        .with_resizable(true);
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Scrcpy Launcher",
        options,
        Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))),
    )
}
