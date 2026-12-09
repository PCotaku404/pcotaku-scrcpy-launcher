# Scrcpy Launcher 1.1.3

本版加了四语言界面，其余功能与 1.1.2 一致。

## 新增：四语言界面

界面支持 **简体中文 / English / 日本語 / 한국어** 四种语言。

- **默认跟随系统**：首次启动按系统界面语言自动选择（Windows 取 `GetUserDefaultUILanguage`，macOS 取 `AppleLocale` / `AppleLanguages`，Linux 取 `LANG` / `LC_ALL`），都没有匹配时回落英文
- **手动切换**：标题栏右侧新增语言按钮（显示当前语言：中 / EN / 日 / 한），点一下切到下一种，顺序 中 → EN → 日 → 한 循环
- **记住选择**：手选结果写入配置文件，下次启动沿用。位置按平台：
  - Windows `%APPDATA%\ScrcpyLauncher\settings.conf`
  - macOS `~/Library/Application Support/ScrcpyLauncher/settings.conf`
  - Linux `$XDG_CONFIG_HOME/ScrcpyLauncher/settings.conf`（默认 `~/.config/...`）
- 语言切换同时更新窗口标题
- 日志里的 adb / scrcpy 原始输出不翻译，保留英文原文便于排查；程序自己生成的提示与状态行全部本地化

## 新增：韩文字体

内嵌的 Noto Sans SC 不含谚文，之前韩文界面会显示成方块。现在额外内嵌 **Nanum Gothic**（SIL OFL 1.1，2.0 MB）作为回退字体，韩文正常渲染。中日文字体仍是 Noto Sans SC。

## 新增：安装向导四语言

Windows 安装包的语言列表加入日语与韩语，向导可按 简体中文 / English / 日本語 / 한국어 显示（`Japanese.isl`、`Korean.isl` 取自 Inno Setup 官方发行包，未修改）。

## 平台说明

| 平台 | 文件 |
|---|---|
| Windows | `ScrcpyLauncher-1.1.3-setup.exe`（当前用户安装，无需管理员权限） |
| macOS Apple Silicon | `ScrcpyLauncher-1.1.3-arm64.dmg`（ad-hoc 签名） |
| Linux x86-64 | `scrcpy-launcher_1.1.3_amd64.deb` |

## 已知限制

- 从 1.1.2 覆盖安装即可升级，安装目录与快捷方式不变；升级前请先关闭正在运行的 Scrcpy Launcher
- 界面切换语言后，上一次操作留在状态行的文本不会即时重译，下一次操作即更新
- adb / scrcpy 的原始日志不翻译
- `tcpip` 方式不持久：手机重启后 5555 监听消失，需重新插 USB 点一次一键
- 手机同时开着「无线调试」时，可能显示 `IP:5555` 和 `IP:随机端口` 两条，属正常
- 5555 端口无认证，同网段知道 IP 即可连接，用完建议断开
- 部分定制 ROM 有限制：小米需开「USB 调试（安全设置）」；个别华为/三星可能出现「tcpip 成功但 shell 被拒」
- macOS 版为 ad-hoc 签名，首次打开若被 Gatekeeper 拦截，执行：
  `xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"`
- 在 WSLg 里运行 Linux 版时，若默认 Wayland 启动失败，用
  `env -u WAYLAND_DISPLAY DISPLAY=:0 LIBGL_ALWAYS_SOFTWARE=1 scrcpy-launcher` 强制 X11 + 软件渲染

## 打包修正（同一版本内重打）

首次发布的 1.1.3 包在许可文件上有三处不严谨，已重新打包替换，版本号不变：

- Debian 包此前完全没有附带许可文本，现在 `/usr/share/doc/scrcpy-launcher/` 内含 MIT、Apache-2.0（scrcpy/adb）与两份 OFL（Noto Sans SC、Nanum Gothic）
- Windows 安装包与 macOS App 内此前缺项目自身的 MIT LICENSE，现在一并放入 `licenses/`（Windows）与 `Contents/Resources/`（macOS）
- 第三方声明里的 FFmpeg 库版本写错了一处：`libswresample` 实际是 7.1.102，此前误写 9.0.2（9.0.2 是 FFmpeg 发行版本号）

包内的 `LICENSE` 也换成了与仓库逐字一致的 MIT 原文（首批包里多了一段附注，会让 GitHub 把仓库识别成
“Other” 许可证）。因此下方三个资产的 SHA256 与首批 1.1.3 不同，以 `SHA256SUMS.txt` 为准。

## 校验值

见同目录 `SHA256SUMS.txt`。
