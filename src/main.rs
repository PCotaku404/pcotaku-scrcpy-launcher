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
const DEV_ROOT: &str = r"C:\Users\29682\WorkBuddy\2026-11-27-21-06-48\tools\scrcpy-win64-v5.0.1";

#[cfg(target_os = "macos")]
const ADB_BIN: &str = "adb";
#[cfg(target_os = "macos")]
const SCRCPY_BIN: &str = "scrcpy";
#[cfg(target_os = "macos")]
const DEV_ROOT: &str = "/opt/homebrew/bin";

const MAX_LOG_LINES: usize = 200;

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

enum AppMsg {
    Devices(Vec<Device>),
    Error(String),
    Log(String),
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

fn install_chinese_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto".to_owned(),
        egui::FontData::from_owned(include_bytes!("../assets/NotoSansSC-VF.ttf").to_vec()).into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "noto".to_owned());
    }
    ctx.set_fonts(fonts);
}

impl LauncherApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_chinese_font(&cc.egui_ctx);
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
            status: "准备就绪".to_owned(),
            logs: Vec::new(),
            child: None,
        };
        app.scan_devices();
        app
    }

    fn scan_devices(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.status = "正在扫描设备...".to_owned();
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
                            .unwrap_or_else(|| format!("设备 {}", serial));
                        devices.push(Device { serial, model, state });
                    }
                    AppMsg::Devices(devices)
                }
                Err(e) => AppMsg::Error(format!("adb 执行失败: {}", e)),
            };
            let _ = tx.send(result);
        });
    }

    fn launch(&mut self) {
        if self.devices.is_empty() {
            self.status = "没有可用设备".to_owned();
            return;
        }
        let device = &self.devices[self.selected];
        if device.state != "device" {
            self.status = format!("设备 {} 状态为 {}，无法连接", device.serial, device.state);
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
        self.status = format!(
            "已启动: {} (分辨率 {}, {})",
            device.model,
            if size == "0" { "原生" } else { &size },
            if self.keep_awake { "保持亮屏" } else { "不保持亮屏" }
        );
        self.logs.push(format!(">>> 启动 scrcpy: {}", args.join(" ")));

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
                self.status = format!("启动失败: {}", e);
                self.logs.push(format!("!!! 启动失败: {}", e));
            }
        }
    }

    fn stop_scrcpy(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.status = "已停止 scrcpy".to_owned();
        self.logs.push(">>> 已停止 scrcpy".to_owned());
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut got_log = false;
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                AppMsg::Devices(devices) => {
                    let count = devices.len();
                    self.devices = devices;
                    self.selected = self.selected.min(self.devices.len().saturating_sub(1));
                    self.status = format!("扫描完成，发现 {} 台设备", count);
                    self.scanning = false;
                }
                AppMsg::Error(e) => {
                    self.status = e;
                    self.scanning = false;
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

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("scrcpy 启动器");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("设备:");
                if self.scanning {
                    ui.label("扫描中...");
                } else if self.devices.is_empty() {
                    ui.label("(未发现设备)");
                } else {
                    let selected_text = &self.devices[self.selected].model;
                    egui::ComboBox::from_id_salt("device")
                        .selected_text(selected_text)
                        .show_ui(ui, |ui| {
                            for (i, d) in self.devices.iter().enumerate() {
                                let text = format!("{}  [{}]", d.model, d.serial);
                                ui.selectable_value(&mut self.selected, i, text);
                            }
                        });
                }
                if ui.button("刷新").clicked() {
                    self.scan_devices();
                }
            });

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("分辨率:");
                egui::ComboBox::from_id_salt("resolution")
                    .selected_text(match self.resolution {
                        0 => "720p (轻量)".to_string(),
                        1 => "960p (推荐)".to_string(),
                        2 => "1280p (高清)".to_string(),
                        3 => "原生 (不缩放)".to_string(),
                        _ => format!("自定义: {}", self.custom_size),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.resolution, 0, "720p (轻量)");
                        ui.selectable_value(&mut self.resolution, 1, "960p (推荐)");
                        ui.selectable_value(&mut self.resolution, 2, "1280p (高清)");
                        ui.selectable_value(&mut self.resolution, 3, "原生 (不缩放)");
                        ui.selectable_value(&mut self.resolution, 4, "自定义");
                    });
                if self.resolution == 4 {
                    ui.text_edit_singleline(&mut self.custom_size);
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("帧率:");
                egui::ComboBox::from_id_salt("fps")
                    .selected_text(match self.fps {
                        0 => "15 fps (省电)",
                        1 => "30 fps (推荐)",
                        2 => "60 fps (高流畅)",
                        _ => "原生 (不限)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.fps, 0, "15 fps (省电)");
                        ui.selectable_value(&mut self.fps, 1, "30 fps (推荐)");
                        ui.selectable_value(&mut self.fps, 2, "60 fps (高流畅)");
                        ui.selectable_value(&mut self.fps, 3, "原生 (不限)");
                    });
            });

            ui.add_space(6.0);
            ui.checkbox(&mut self.keep_awake, "连接时保持亮屏");

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("启动投屏").clicked() {
                    self.launch();
                }
                let stop = ui.button("停止");
                if stop.clicked() && self.child.is_some() {
                    self.stop_scrcpy();
                }
            });

            ui.add_space(12.0);
            ui.separator();
            ui.label(&self.status);

            if !self.devices.is_empty() {
                ui.add_space(4.0);
                ui.label(format!(
                    "当前选择: {} ({})",
                    self.devices[self.selected].model, self.devices[self.selected].serial
                ));
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label("运行输出:");
                if ui.small_button("清空").clicked() {
                    self.logs.clear();
                }
            });
            egui::ScrollArea::vertical()
                .max_height(150.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in &self.logs {
                        ui.monospace(line);
                    }
                });
        });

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
        .with_inner_size([520.0, 500.0])
        .with_resizable(true);
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "scrcpy 启动器",
        options,
        Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))),
    )
}
