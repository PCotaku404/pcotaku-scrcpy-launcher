# Scrcpy Launcher 1.0.0

第一个公开版本。把 scrcpy 的常用参数做成图形界面，连同 adb 一起打包，装完即可投屏。

## 本次包含

- Windows 安装包（当前用户安装，无需管理员权限，中文安装向导）
- macOS Apple Silicon DMG（拖进应用程序即可）
- 设备选择、分辨率 720/960/1280/原生/自定义、帧率 15/30/60/原生、连接时保持亮屏
- 底部运行日志；子进程不弹控制台窗口
- 完整第三方署名：scrcpy / adb / SDL / FFmpeg / libusb / Noto Sans SC / egui

## 校验值（SHA256）

见同目录 `SHA256SUMS.txt`。

## 已知事项

- 目前只有简体中文界面；英文/日文/韩文尚未加入
- macOS 版为 ad-hoc 签名，首次打开若被 Gatekeeper 拦截，执行：
  `xattr -dr com.apple.quarantine "/Applications/Scrcpy Launcher.app"`
- 个人小工具，随缘维护
