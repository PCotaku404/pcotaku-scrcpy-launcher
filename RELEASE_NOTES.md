# Scrcpy Launcher 1.2.0

本版把重点放在投屏控制与录制：默认参数更贴近真机，画面可调码率 / 编码 / 音频，新增截屏与中途录屏，Windows 换成窗口上方的仿原生标题栏工具条，macOS 启动不再落到后台。

## 默认值调整

- 默认分辨率改为 **原生**（不再默认压到 960）；默认帧率改为 **60fps**
- 去掉写死的 `--video-bit-rate=4M`，改由码率设置决定

## 新增：画面设置

- **码率**：自动（按分辨率 × 帧率查表：720p 2/4/6M、960p 3/5/8M、1280p 4/7/10M、原生 6/10/14M，分别对应 15 / 30 / 60fps）/ 手动填 Mbps，非法值自动回退到表
- **编码**：H.264（默认）/ H.265（提示需系统安装 HEVC 视频播放扩展，部分设备不支持）
- **传输音频**：默认开（Android 11+）；关 = `--no-audio`

## 新增：截屏与录屏

- **截屏**：`adb -s <serial> exec-out screencap -p`，默认保存到 `图片/ScrcpyLauncher/scrcpy-YYYYMMDD-HHMMSS.png`；FLAG_SECURE 界面截出黑图属于系统限制
- **录屏（只做中途开录 / 停录）**
  - 默认：独立隐藏录制会话 `scrcpy --no-window --no-playback --record=<文件>`，其余参数与主窗口相同，规格取点击那一刻；主窗口不闪断。`--no-playback` 只关电脑端播放，音频照常录进文件
  - **低配机模式**（默认关）：录制时优雅关闭主会话，再带 `--record` 重启；停止录制再重启回纯投屏；切换会中断约 1–2 秒，期间禁用参数与设备切换
  - **容器**：默认 **MKV**（抗中断，意外退出也能正常播放），可选 **MP4**（兼容性好，但中断可能损坏，隐藏模式有提示）
- 截图 / 录屏目录可在界面里修改（系统文件夹选择框，校验可写），默认 `图片/ScrcpyLauncher` 与 `视频/ScrcpyLauncher`（macOS 为 `Pictures` / `Movies`，Linux 走 `xdg-user-dir`）

## 新增：Windows 仿原生标题栏工具条

- 自定义工具条默认开启：scrcpy 以 `--window-borderless` 启动，工具条贴在**窗口正上方**（不遮挡画面），整宽、贴边，模仿系统标题栏样式：左侧窗口标题，右侧依次是 旋转 / 截屏 / 录屏 / 最小化 / 关闭
- 拖动标题区域可移动整个 scrcpy 窗口；关闭 = 优雅停止会话；最小化会隐藏整组窗口；窗口旋转/缩放后工具条自动跟随
- 旋转通过把 scrcpy 窗口切到前台并注入 `Alt+→` 实现
- 探测或贴附失败会自动回退到原生标题栏重启；主题跟随启动器深色 / 浅色
- 可在「截屏与录屏」卡片里关闭此功能（下次启动生效）

## macOS / Linux 调整

- 不做跨窗口跟踪或贴附，保留 scrcpy 原生标题栏
- 截屏、录屏按钮与「启动投屏 / 停止」在同一排；旋转按钮置灰并提示：点一下 scrcpy 窗口后按 `Option+→`（macOS）/ `Alt+→`（Linux）
- macOS 修复：从 Finder 启动后窗口落到后台，现在首帧后主动把应用与窗口切到前台

## 修复

- **关掉 scrcpy 窗口后仍显示「投屏中」**：现在轮询子进程，退出即清空句柄、徽标回落，非零退出码写入状态与日志
- **重复点「启动投屏」**会再起一个 scrcpy 并丢句柄：运行中点击改为提示「投屏已在运行」
- **停止改为优雅关闭**：Windows 先发 `WM_CLOSE` 等待再兜底强杀；Unix 先发 SIGINT/SIGTERM 等待再兜底，确保录屏文件（尤其 mp4）正确收尾
- 退出启动器时也会尽量优雅结束主子进程与隐藏录制进程
- 设置卡片中的长说明文字不再被右侧开关遮挡（传输音频 / 保持亮屏 / 低配机模式 / 自定义工具条）
- Windows 工具条图标改用 4 倍超采样绘制，边缘平滑、更接近原生标题栏
- 关于窗口新增作者版权与 GitHub 链接：`© 2026 PCotaku404 · GitHub @PCotaku404`

## 设置持久化

`settings.conf` 新增：`audio_transport`、`codec`、`bitrate`、`container`、`low_end`、`shot_dir`、`rec_dir`、`custom_bar`（与已有 `lang` 一起保存在原位置）

## 平台说明

| 平台 | 文件 |
|---|---|
| Windows | `ScrcpyLauncher-1.2.0-setup.exe`（当前用户安装，无需管理员权限） |
| macOS Apple Silicon | `ScrcpyLauncher-1.2.0-arm64.dmg`（ad-hoc 签名） |
| Linux x86-64 | `scrcpy-launcher_1.2.0_amd64.deb` |

## 已知限制

- 录屏仅支持中途开始 / 停止，不支持启动即录；虚拟摄像头不在本版
- H.265 投屏 / 录像取决于设备编码能力与系统 HEVC 解码支持
- 隐藏录制模式选 MP4 时，若进程被外部强杀或断电，文件可能损坏；重要录制建议保持默认 MKV
- 低配机模式每次开始 / 停止录制会重启主会话（约 1–2 秒中断）
- 启动器与 scrcpy 同秒生成同名文件时自动加 `-2` 后缀
- Windows 工具条为自绘窗口，非系统原生标题栏；高 DPI 下按启动器缩放比绘制
- adb / scrcpy 原始日志不翻译
- 覆盖安装即可从 1.1.x 升级（安装目录与快捷方式不变），升级前请先关闭正在运行的 Scrcpy Launcher
- macOS 首次打开若被 Gatekeeper 拦截：`xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"`
- 在 WSLg 里运行 Linux 版时，若默认 Wayland 启动失败，用
  `env -u WAYLAND_DISPLAY DISPLAY=:0 LIBGL_ALWAYS_SOFTWARE=1 scrcpy-launcher` 强制 X11 + 软件渲染
- Linux 文件夹选择框需要 `zenity` 或 `kdialog`；两者都没有时在输入框里直接填路径即可

## 校验值

见同目录 `SHA256SUMS.txt`。
