# Scrcpy Launcher

一个给 [scrcpy](https://github.com/Genymobile/scrcpy) 用的轻量图形启动器。选设备、选分辨率、选帧率、连接时保持亮屏，点一下就开始投屏。

![界面截图](assets/readme-screenshot.png)

## 它解决什么问题

scrcpy 本身是命令行工具，每次投屏都要敲一长串参数。这个启动器把这些常用配置做成几个下拉框，并把 adb、scrcpy 和运行时文件一起打包成安装包——装完就能用，不用配 PATH，不用记参数。

它是个人小工具，随缘维护，不是 scrcpy 官方项目。

## 功能

- 自动扫描 adb 设备，下拉选择（显示型号和序列号）
- 分辨率：720 / 960 / 1280 / 原生 / 自定义
- 帧率：15 / 30 / 60 / 原生
- 连接时保持亮屏（用 scrcpy 的 `--screen-off-timeout`，断开后自动恢复原锁屏时间）
- 启动 / 停止投屏
- 底部实时运行日志；子进程无控制台窗口

默认参数是 `960 / 30fps / 4Mbps`，针对性能较弱的手机降低负载。

## 下载

到本仓库页面的 **Releases**（右侧栏）下载对应平台的安装包：

| 平台 | 文件 | 说明 |
|---|---|---|
| Windows | `ScrcpyLauncher-1.0.0-setup.exe` | 当前用户安装，无需管理员权限 |
| macOS (Apple Silicon) | `ScrcpyLauncher-1.0.0-arm64.dmg` | 拖进「应用程序」即可 |

Windows 安装包带简体中文安装向导；macOS 的 DMG 已做 ad-hoc 签名。

## 使用

1. 手机开启「USB 调试」，用 USB 连上电脑，首次连接时在手机上点「允许」。
2. 打开 Scrcpy Launcher，点「刷新」选择设备。
3. 选好分辨率和帧率，点「启动投屏」。

如果 macOS 上提示「无法打开，因为来自身份不明的开发者」：

```bash
xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"
```

## 从源码构建

需要 Rust（MSVC 或 macOS 的 Xcode Command Line Tools）。

Windows：

```bash
cargo build --release --manifest-path scrcpy-gui/Cargo.toml
```

macOS (Apple Silicon)：

```bash
rustup target add aarch64-apple-darwin
bash macos/build-app.sh
```

macOS 构建脚本会自动下载官方 scrcpy ARM 运行时、组装 `.app`、签名并生成 DMG。

## 第三方组件与许可

本项目的代码使用 MIT 许可证（见 [LICENSE](LICENSE)）。以下第三方组件随发行包分发，版权归各自所有者：

- **scrcpy 5.0.1** — Genymobile SAS，Apache-2.0
- **Android Debug Bridge (adb)** — Google / AOSP，Apache-2.0
- **SDL 3.4.18** — Sam Lantinga，zlib
- **FFmpeg / libusb** — LGPL-2.1-or-later
- **Noto Sans SC** — Google / Noto 项目，SIL OFL 1.1
- **egui / eframe 0.32** — Emil Ernerfeldt，MIT OR Apache-2.0

完整署名见 [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt)，许可证全文在 `licenses/` 目录。安装包和 DMG 内也包含这些文件。
