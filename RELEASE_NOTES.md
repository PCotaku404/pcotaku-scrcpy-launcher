# Scrcpy Launcher 1.1.1

修复版，仅针对 1.1.0 的无线配对码连接问题。其余功能与 1.1.0 相同。

## 修复：配对码连接失败

1.1.0 中，手机「使用配对码配对设备」显示的地址和配对码都正确，点「配对」却报：

```
配对失败: error: protocol fault (couldn't read status message): Undefined error: 0
```

根因是本机 adb server 长时间运行后状态异常，不是地址、配对码或 GUI 的问题。验证方式是执行 `adb kill-server` 后，用同一组地址和配对码立刻配对成功。

**1.1.1 的处理**：识别这类握手错误（`protocol fault` / `couldn't read status` / `undefined error` / `connection refused`），自动执行 `adb kill-server` 并重试一次；日志里会留下「配对握手失败，正在重启 adb server 后重试...」和「>>> adb kill-server (自动重试)」。注意 `kill-server` 会断开当前所有 adb 连接，配对场景下可接受。

## 修正：配对成功后的操作

1.1.0 配对成功后会跳到「手动连接」页并预填一个带冒号但没有端口的地址，误导用户以为还要再填手机上的另一个端口。

实测 Android 11+ 配对成功后，adb server 会通过 mDNS 自动发现设备，`adb devices` 里直接出现设备，**不需要手动 `adb connect`**。配对端口用完即关，再连它会被拒绝，这是正常的。

1.1.1 改为：配对成功后直接刷新设备列表，在顶部选中新出现的设备即可投屏。

UI 上也补了一句提示：配对码有时效，打开手机配对对话框后请尽快点「配对」。

## 平台说明

| 平台 | 文件 |
|---|---|
| Windows | `ScrcpyLauncher-1.1.1-setup.exe`（当前用户安装，无需管理员权限，中文向导） |
| macOS Apple Silicon | `ScrcpyLauncher-1.1.1-arm64.dmg`（ad-hoc 签名） |
| Linux x86-64 | `scrcpy-launcher_1.1.1_amd64.deb` |

## 沿用 1.1.0 的功能

- 无线投屏三种方式：USB 一键开启（tcpip 5555）、配对码（Android 11+）、手动连接与断开
- 设备自动扫描与选择（标注 USB / 无线）、分辨率 720/960/1280/原生/自定义、帧率 15/30/60/原生、连接时保持亮屏
- Apple 风格界面，浅色 / 深色跟随系统，三端统一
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
