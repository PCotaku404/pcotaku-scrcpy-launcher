# Scrcpy Launcher 1.1.0

1.1.0 是 1.0.0 之后的一次集中更新：无线投屏、配对码、Apple 风格界面，以及 Linux 版。

## 新增：无线投屏（三种方式）

- **USB 一键开启**：选中 USB 设备点一下，自动执行 `tcpip 5555`、读取手机 WLAN IP 并建立无线连接，拔线后即可投屏；兼容旧机型，首次需插线
- **配对码（Android 11+）**：手机「开发者选项 → 无线调试 → 使用配对码配对设备」，填入配对地址和 6 位配对码执行 `adb pair`，全程无需 USB
  - 注意配对端口和连接端口不是同一个：配对成功后，用手机无线调试主界面显示的地址再点连接
- **手动连接 / 断开**：已知 `IP[:端口]` 直接连接，一键断开当前无线设备

## 新增：Apple 风格界面

- 卡片式布局、iOS 风格分段控件与开关、单一蓝色强调色
- 浅色 / 深色跟随系统，右上角可手动切换
- Windows / macOS / Linux 使用同一套视觉与字号

## 新增：Linux 版

- 提供 `scrcpy-launcher_1.1.0_amd64.deb`，安装后出现在应用菜单
- 依赖系统 `adb` 与 `scrcpy`（apt 会自动装）
- 源码构建：`bash linux-build.sh`，打包：`bash linux-package.sh`

## 平台说明

| 平台 | 文件 |
|---|---|
| Windows | `ScrcpyLauncher-1.1.0-setup.exe`（当前用户安装，无需管理员权限，中文向导） |
| macOS Apple Silicon | `ScrcpyLauncher-1.1.0-arm64.dmg`（ad-hoc 签名） |
| Linux x86-64 | `scrcpy-launcher_1.1.0_amd64.deb` |

## 沿用 1.0.0 的功能

- 设备自动扫描与选择、分辨率 720/960/1280/原生/自定义、帧率 15/30/60/原生、连接时保持亮屏
- 启动 / 停止投屏，底部运行日志，子进程不弹控制台窗口
- 完整第三方署名：scrcpy / adb / SDL / FFmpeg / libusb / Noto Sans SC / egui

## 已知事项

- 目前只有简体中文界面
- macOS 版为 ad-hoc 签名，首次打开若被 Gatekeeper 拦截，执行：
  `xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"`
- Linux 包依赖发行版提供的 scrcpy；Ubuntu 22.04 及以上版本参数兼容
- 在 WSLg 里运行 Linux 版时，若默认 Wayland 启动失败，用
  `env -u WAYLAND_DISPLAY DISPLAY=:0 LIBGL_ALWAYS_SOFTWARE=1 scrcpy-launcher` 强制 X11 + 软件渲染
- 个人小工具，随缘维护

## 校验值

见同目录 `SHA256SUMS.txt`。
