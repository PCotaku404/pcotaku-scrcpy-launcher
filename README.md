# Scrcpy Launcher

一个给 [scrcpy](https://github.com/Genymobile/scrcpy) 用的轻量图形启动器。选设备、选分辨率、选帧率、连接时保持亮屏，点一下就开始投屏。Apple 风格界面，简中 / English / 日本語 / 한국어 四语言，Windows / macOS / Linux 三端一套视觉。

![界面截图](assets/readme-screenshot.png)

## 它解决什么问题

scrcpy 本身是命令行工具，每次投屏都要敲一长串参数。这个启动器把这些常用配置做成几个下拉框，并把 adb、scrcpy 和运行时文件一起打包成安装包——装完就能用，不用配 PATH，不用记参数。

它是个人小工具，随缘维护，不是 scrcpy 官方项目。

## 功能

- Apple 风格卡片界面，浅色 / 深色跟随系统，右上角可切换，三端一致
- **四语言界面**：简中 / English / 日本語 / 한국어，默认跟随系统，右上角按钮点一下循环切换并记住选择
- 自动扫描 adb 设备，下拉选择（显示型号和序列号，标注 USB / 无线）
- 分辨率：720 / 960 / 1280 / **原生（默认）** / 自定义；帧率：15 / 30 / 60（默认）/ 原生
- 画面设置：
  - **码率**：自动（按分辨率 × 帧率查表：720p 2/4/6M、960p 3/5/8M、1280p 4/7/10M、原生 6/10/14M）或手动填 Mbps，非法值自动回退
  - **编码**：H.264（默认）/ H.265（需系统装 HEVC 视频扩展，部分设备不支持）
  - **传输音频**：默认开（Android 11+）；关 = `--no-audio`
- 连接时保持亮屏（用 scrcpy 的 `--screen-off-timeout`，断开后自动恢复原锁屏时间）
- **截屏**：`adb exec-out screencap -p`，默认存到 `图片/ScrcpyLauncher/scrcpy-时间.png`
- **录屏（中途开录/停录）**：
  - 默认独立隐藏录制会话（`scrcpy --no-window --no-playback --record=...`），规格取点击那一刻，主画面不闪断；音频照常录进文件
  - **低配机模式**（可选）：优雅关闭主会话后带 `--record` 重启录制，停录再重启回纯投屏（切换中断约 1–2 秒）
  - 容器默认 **MKV**（意外退出也能播），可选 MP4；截图/录屏目录可在界面里改
- **Windows 仿原生标题栏工具条**：去掉 scrcpy 原标题栏，工具条贴在窗口正上方（不遮画面），左侧窗口标题 + 右侧旋转 / 截屏 / 录屏 / 最小化 / 关闭；拖标题区域移动窗口；异常自动回退原生标题栏
- **macOS / Linux**：保留 scrcpy 原生标题栏，截屏、录屏按钮与「启动投屏 / 停止」同排；旋转按钮置灰并提示用 scrcpy 快捷键（`Option+→` / `Alt+→`）
- **无线投屏**，三种方式按手机系统选：
  - 方式一 · USB 一键开启：`tcpip 5555` + 自动读取手机 IP 连接（兼容旧机型，首次需插线）
  - 方式二 · 配对码（Android 11+）：手机「开发者选项 → 无线调试 → 使用配对码配对设备」，填配对地址和配对码执行 `adb pair`，全程无需 USB；配对后用手机显示的连接地址连接
  - 方式三 · 手动连接：已知 `IP:端口` 直接连接，并可一键断开
- 启动 / 停止投屏（优雅关闭子进程，确保录屏正常收尾）；子进程退出后状态自动回落并记录退出码
- 底部实时运行日志；子进程无控制台窗口
- 设置持久化在 `settings.conf`（语言、码率/编码/音频、容器、低配机模式、目录、工具条开关等）

## 下载

到本仓库页面的 **Releases**（右侧栏）下载对应平台的安装包：

| 平台 | 文件 | 说明 |
|---|---|---|
| Windows | `ScrcpyLauncher-1.2.0-setup.exe` | 当前用户安装，无需管理员权限 |
| macOS (Apple Silicon) | `ScrcpyLauncher-1.2.0-arm64.dmg` | 拖进「应用程序」即可 |
| Linux (x86-64) | `scrcpy-launcher_1.2.0_amd64.deb` | `sudo apt install ./scrcpy-launcher_1.2.0_amd64.deb` |

Windows 安装包向导支持简中 / English / 日本語 / 한국어；macOS 的 DMG 已做 ad-hoc 签名；Linux 包依赖系统自带的 `adb` 与 `scrcpy`，apt 会自动安装。校验值见 `SHA256SUMS.txt`。

## 使用

1. 手机开启「USB 调试」，用 USB 连上电脑，首次连接时在手机上点「允许」。
2. 打开 Scrcpy Launcher，点「刷新」选择设备。
3. 按需调整分辨率、帧率、码率、编码、是否传输音频，点「启动投屏」。
4. Windows 上 scrcpy 窗口顶部会出现仿原生标题栏工具条：旋转、截屏、录屏、最小化、关闭；拖动标题区域可移动窗口。macOS / Linux 用启动器底部的同排按钮（旋转请点一下 scrcpy 窗口后按 `Option+→` / `Alt+→`）。

无线投屏（Android 11+，无需 USB）：手机打开「开发者选项 → 无线调试 → 使用配对码配对设备」，记下配对地址和 6 位配对码；在启动器「方式二」填入后点「配对」。配对完成后回到手机的无线调试主界面查看「IP 地址和端口」（与配对端口不同），填入「方式三」的地址框点「连接」，最后在顶部设备列表选中该设备即可投屏。

如果 macOS 上提示「无法打开，因为来自身份不明的开发者」：

```bash
xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"
```

## 从源码构建

需要 Rust（Windows 用 MSVC，macOS 用 Xcode Command Line Tools，Linux 用 build-essential）。

字体不在仓库里（体积太大），首次构建前先取一次：

```bash
bash scripts/fetch-fonts.sh
```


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

Linux (Ubuntu / Debian)：

```bash
bash linux-build.sh      # 装依赖并编译，产物在 ~/.cache/scrcpy-gui-target/release/scrcpy-gui
bash linux-package.sh    # 打成 .deb，输出到 installer-output/
```

Linux 版运行依赖系统 `adb` 与 `scrcpy`：`sudo apt install -y adb scrcpy`。界面里的文件夹选择框需要 `zenity` 或 `kdialog`（没装时可直接在输入框里手填路径）。

## 作者

PCotaku404 · [github.com/PCotaku404](https://github.com/PCotaku404)

## 第三方组件与许可

本项目的代码使用 MIT 许可证（见 [LICENSE](LICENSE)）。以下第三方组件随发行包分发，版权归各自所有者：

- **scrcpy 5.0.1** — Genymobile SAS，Apache-2.0
- **Android Debug Bridge (adb)** — Google / AOSP，Apache-2.0
- **SDL 3.4.18** — Sam Lantinga，zlib
- **FFmpeg / libusb** — LGPL-2.1-or-later
- **Noto Sans SC** — Google / Noto 项目，SIL OFL 1.1
- **Nanum Gothic** — NHN Corporation，SIL OFL 1.1（韩文回退字体）
- **egui / eframe 0.32** — Emil Ernerfeldt，MIT OR Apache-2.0

完整署名见 [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt)，第三方许可证全文在 [third-party-licenses/](third-party-licenses/) 目录。安装后的程序把副本放在 `licenses/` 目录里（Windows: 安装目录、macOS: `.app/Contents/Resources`、Linux: `/usr/share/doc/scrcpy-launcher`）。
