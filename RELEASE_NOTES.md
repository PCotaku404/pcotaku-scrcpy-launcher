# Scrcpy Launcher 1.1.2

承接 1.1.1 的配对码修复，本版修通「USB 一键开启无线」，并新增「关于」页面。所有核心逻辑跨平台，三端同步。

## 修复：USB 一键开启无线失败

1.1.1 里插好 USB 点「从 USB 开启无线」，稳定报「读取设备 WLAN IP 失败」。终端里手动 `tcpip 5555` + `connect` 却能成功。

**根因是执行顺序**：旧代码先 `tcpip 5555` 再读 IP。这个命令会让 adbd 重启到 TCP 模式，USB 序列号短暂失效，紧接着用原序列号读 IP 必然拿到 `error: closed`。

1.1.2 改为**先读 IP，再 `tcpip`**；同时因为 adbd 重启耗时随 ROM 不同（1–3 秒），`adb connect` 改为重试 4 次（1.2s + 1.5s × 3），不再单次即放弃。

已在小米 24129PN74C（Android 16）实机验证通过：`connected to 192.168.2.254:5555`。

## 修复：一键按钮选错设备

同一台手机在设备列表里会同时出现 USB 和无线两条。选中无线那条再点一键，旧代码直接退出并提示「当前选中的是无线设备」，看起来像功能坏了。

现在选中项不是可用 USB 设备时，自动回退到第一台可用的 USB 手机。无可用 USB 时区分两种情况：

| 情况 | 提示 |
|---|---|
| 真没插线 | 没有通过 USB 连接的设备，请先插好数据线再点 |
| 插了但未授权 | USB 设备状态为 unauthorized，请在手机上点「允许 USB 调试」后重试 |

## 修复：模拟器被误判成 USB 手机

旧逻辑只看序列号有没有冒号，`emulator-5554` 被当成 USB 手机，一键按钮会拿模拟器去跑 `adb tcpip`。现在设备分三类：USB、无线、模拟器（`emulator-*` / `127.0.0.1:*` / `localhost:*`），一键只作用于实体 USB 手机。

设备列表排序改为 USB → 无线 → 模拟器，标签也按三类显示。排序变化后选中项按序列号记忆，不再漂移。

「断开」不受影响，选中哪条都能断。

## 修复：手动连接不再自动补 5555

Android 11+ 无线调试的连接端口是 30000–49999 的随机端口，不是 5555。旧代码给不带端口的地址自动补 `:5555`，必然连不上。现在直接拦下并提示把手机「无线调试」页的「IP 地址和端口」整行照抄进来；输入框占位提示也改成了 `192.168.1.5:37541`。

## 新增：关于页面

Header 右侧「关于」按钮打开窗口，显示版本、简介、组件与许可。版本号用 `env!("CARGO_PKG_VERSION")` 自动取，平台名按编译目标显示（Windows / macOS Apple Silicon / Linux x86-64）。许可文本可选中复制。

同时修了一个主题问题：eframe 会在启动后按系统外观重刷 visuals，覆盖掉程序设置的主题，导致 egui 自绘的窗口（如关于页）配色和主界面不一致。现在每次更新先纠正一次，关于窗口也套用与卡片一致的配色。

## 平台说明

| 平台 | 文件 |
|---|---|
| Windows | `ScrcpyLauncher-1.1.2-setup.exe`（当前用户安装，无需管理员权限，中文向导） |
| macOS Apple Silicon | `ScrcpyLauncher-1.1.2-arm64.dmg`（ad-hoc 签名） |
| Linux x86-64 | `scrcpy-launcher_1.1.2_amd64.deb` |

## 已知限制

- `tcpip` 方式不持久：手机重启后 5555 监听消失，需重新插 USB 点一次一键
- 手机同时开着「无线调试」时，可能显示 `IP:5555` 和 `IP:随机端口` 两条，属正常
- 5555 端口无认证，同网段知道 IP 即可连接，用完建议断开
- 部分定制 ROM 有限制：小米需开「USB 调试（安全设置）」；个别华为/三星可能出现「tcpip 成功但 shell 被拒」
- macOS 版为 ad-hoc 签名，首次打开若被 Gatekeeper 拦截，执行：
  `xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"`
- 在 WSLg 里运行 Linux 版时，若默认 Wayland 启动失败，用
  `env -u WAYLAND_DISPLAY DISPLAY=:0 LIBGL_ALWAYS_SOFTWARE=1 scrcpy-launcher` 强制 X11 + 软件渲染
- 目前只有简体中文界面

## 校验值

见同目录 `SHA256SUMS.txt`。
