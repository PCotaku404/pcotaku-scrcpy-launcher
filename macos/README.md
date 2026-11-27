# Scrcpy Launcher — macOS ARM 版

功能和 Windows 版一致：选设备、选分辨率、选帧率、连接时保持亮屏、启动/停止投屏、运行日志。

## 为什么要到 Mac 上构建

macOS 二进制必须在 macOS 上链接（需要 Apple 的 SDK 和代码签名工具），Windows 本机无法产出。这个项目已经把 **源码、图标、scrcpy ARM 运行时、构建脚本** 全部备好，在 Mac 上只需执行一条命令。

## 前置条件（Mac 上一次性操作）

1. 安装 Xcode Command Line Tools：

   ```bash
   xcode-select --install
   ```

2. 安装 Rust（若未安装）：

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. 把整个工作区目录（含 `scrcpy-gui/`、`assets/`、`macos/`、`installer-output/`）拷贝到 Mac，例如 `~/ScrcpyLauncher/`。`macos/runtime/` 里已经放好官方 `scrcpy-macos-aarch64-v5.0.1` 的 adb、scrcpy 和 scrcpy-server，不需要再下载。

## 构建

```bash
cd ~/ScrcpyLauncher
bash macos/build-app.sh
```

脚本会自动：装 Rust 的 aarch64-apple-darwin 目标 → 编译 GUI → 组装 `Scrcpy Launcher.app`（内置运行时、图标、许可证）→ ad-hoc 签名 → 生成 DMG。

产物：
- `macos/Scrcpy Launcher.app`
- `installer-output/ScrcpyLauncher-1.0.0-arm64.dmg`

## 使用与常见问题

- 把 `.app` 拖进「应用程序」即可；首次打开若提示「无法打开，因为来自身份不明的开发者」，执行：

  ```bash
  xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"
  ```

- 手机需用 USB 连接并开启「USB 调试」；首次连接请在手机上确认授权。
- 如果 GUI 里扫描不到设备，检查 adb 是否被 macOS 拦截（系统设置 → 隐私与安全性 → 开发者工具）。
- 运行时二进制查找顺序：App 内 `Contents/Resources/scrcpy/` → PATH → `/opt/homebrew/bin/`。

## 第三方署名

与 Windows 版相同，见 `scrcpy-gui/THIRD_PARTY_NOTICES.txt`；许可证全文在 `Contents/Resources/`。macOS 包内额外包含官方 scrcpy 5.0.1 的 `LICENSE`。
