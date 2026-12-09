//! Four-language UI text: 简体中文 / English / 日本語 / 한국어.
//!
//! Default language follows the OS UI language; a manual pick is stored in a
//! small config file so it survives restarts.

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Zh,
    En,
    Ja,
    Ko,
}

impl Lang {
    /// One click on the header button = next language, cycling Zh → En → Ja → Ko.
    pub fn next(self) -> Lang {
        match self {
            Lang::Zh => Lang::En,
            Lang::En => Lang::Ja,
            Lang::Ja => Lang::Ko,
            Lang::Ko => Lang::Zh,
        }
    }

    /// Compact label for the header button.
    pub fn short(self) -> &'static str {
        match self {
            Lang::Zh => "中",
            Lang::En => "EN",
            Lang::Ja => "日",
            Lang::Ko => "한",
        }
    }

    fn code(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
        }
    }

    fn from_code(s: &str) -> Option<Lang> {
        match s {
            "zh" => Some(Lang::Zh),
            "en" => Some(Lang::En),
            "ja" => Some(Lang::Ja),
            "ko" => Some(Lang::Ko),
            _ => None,
        }
    }
}

/// Every user-visible string. Values may contain `{}` placeholders; use
/// [`tf`] for those, [`t`] otherwise.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum K {
    AppTitle,
    Subtitle,
    Ready,
    Scanning,
    ScanDone,
    NoDevices,
    DevUnusable,
    DeviceFallback,
    ErrAdb,
    KindUsb,
    KindWireless,
    KindEmulator,
    SectionDevice,
    Refresh,
    NoDeviceHint,
    SectionScreen,
    Resolution,
    Custom,
    Width,
    Fps,
    Native,
    KeepAwakeLabel,
    SectionWireless,
    TabUsb,
    TabPair,
    TabManual,
    UsbHint,
    EnableFromUsb,
    Disconnect,
    PairAddr,
    PairCode,
    PairBtn,
    PairHint,
    Addr,
    ConnectBtn,
    ManualHint,
    StartMirror,
    StopBtn,
    Running,
    StoppedBadge,
    ShowLog,
    HideLog,
    Clear,
    NoOutput,
    AboutBtn,
    LangHint,
    ThemeLight,
    ThemeDark,
    AboutDesc,
    SectionLicenses,
    Privacy,
    CloseBtn,
    Started,
    KeepAwakeOn,
    KeepAwakeOff,
    LogLaunch,
    LaunchFailed,
    LogLaunchFailed,
    StoppedStatus,
    LogStopped,
    NoUsb,
    UsbNotReady,
    NoCable,
    Enabling,
    LogEnable,
    WlanIpFailed,
    TcpipExecFailed,
    TcpipFailed,
    Unknown,
    ConnectExecFailed,
    WirelessOn,
    ConnectRetried,
    EnterIpPort,
    NeedPort,
    Connecting,
    Connected,
    ConnectFailed,
    PairFailed,
    PairExecFailed,
    PairNeedInput,
    PairNeedPort,
    Pairing,
    PairRetryLog,
    LogKillServer,
    PairedOk,
    PickWireless,
    Disconnecting,
    Disconnected,
    DisconnectExecFailed,
}

pub fn t(lang: Lang, k: K) -> &'static str {
    use K::*;
    match lang {
        Lang::Zh => match k {
            AppTitle => "scrcpy 启动器",
            Subtitle => "scrcpy 图形启动器",
            Ready => "准备就绪",
            Scanning => "正在扫描设备...",
            ScanDone => "扫描完成，发现 {} 台设备",
            NoDevices => "没有可用设备",
            DevUnusable => "设备 {} 状态为 {}，无法连接",
            DeviceFallback => "设备 {}",
            ErrAdb => "adb 执行失败: {}",
            KindUsb => "USB",
            KindWireless => "无线",
            KindEmulator => "模拟器",
            SectionDevice => "设备",
            Refresh => "刷新",
            NoDeviceHint => "未发现设备，先用 USB 连上手机",
            SectionScreen => "画面",
            Resolution => "分辨率",
            Custom => "自定义",
            Width => "宽度",
            Fps => "帧率",
            Native => "原生",
            KeepAwakeLabel => "连接时保持亮屏",
            SectionWireless => "无线连接",
            TabUsb => "USB 一键",
            TabPair => "配对码",
            TabManual => "手动",
            UsbHint => "插 USB 线执行一次，自动切到 5555 端口并连上",
            EnableFromUsb => "从 USB 开启无线",
            Disconnect => "断开",
            PairAddr => "配对地址",
            PairCode => "配对码",
            PairBtn => "配对",
            PairHint => "手机：开发者选项 → 无线调试 → 使用配对码配对设备（配对码有时效，尽快点配对）",
            Addr => "地址",
            ConnectBtn => "连接",
            ManualHint => "手机与电脑须在同一 WiFi；配对端口与连接端口不同",
            StartMirror => "启动投屏",
            StopBtn => "停止",
            Running => "投屏中",
            StoppedBadge => "已停止",
            ShowLog => "运行日志",
            HideLog => "收起日志",
            Clear => "清空",
            NoOutput => "暂无输出",
            AboutBtn => "关于",
            LangHint => "切换界面语言",
            ThemeLight => "浅色",
            ThemeDark => "深色",
            AboutDesc => "用 Rust + egui 写的 scrcpy 图形启动器，只负责界面与参数拼装，投屏和控制全部由 scrcpy 完成。",
            SectionLicenses => "组件与许可",
            Privacy => "本程序不修改手机内容，也不收集任何数据。",
            CloseBtn => "关闭",
            Started => "已启动: {} (分辨率 {}, {})",
            KeepAwakeOn => "保持亮屏",
            KeepAwakeOff => "不保持亮屏",
            LogLaunch => ">>> 启动 scrcpy: {}",
            LaunchFailed => "启动失败: {}",
            LogLaunchFailed => "!!! 启动失败: {}",
            StoppedStatus => "已停止 scrcpy",
            LogStopped => ">>> 已停止 scrcpy",
            NoUsb => "没有可用设备，请先用 USB 连接手机",
            UsbNotReady => "USB 设备状态为 {}，请在手机上点「允许 USB 调试」后重试",
            NoCable => "没有通过 USB 连接的设备，请先插好数据线再点",
            Enabling => "正在为 {} 开启无线...",
            LogEnable => ">>> 开启无线: {} (tcpip 5555)",
            WlanIpFailed => "读取设备 WLAN IP 失败，请确认手机已连接 WiFi",
            TcpipExecFailed => "tcpip 执行失败: {}",
            TcpipFailed => "tcpip 失败: {}",
            Unknown => "未知错误",
            ConnectExecFailed => "connect 执行失败: {}",
            WirelessOn => "无线已开启: {} ({})",
            ConnectRetried => "连接 {} 未成功（已重试 4 次）: {}",
            EnterIpPort => "请输入设备 IP 和端口，例如 192.168.1.5:37541",
            NeedPort => "请连同端口一起填写：把手机「无线调试」页的「IP 地址和端口」整行照抄进来",
            Connecting => "正在连接 {}...",
            Connected => "已连接: {}",
            ConnectFailed => "连接失败: {}",
            PairFailed => "配对失败: {}",
            PairExecFailed => "pair 执行失败: {}",
            PairNeedInput => "请填写配对地址和配对码",
            PairNeedPort => "配对地址需要带端口，例如 192.168.1.5:37371",
            Pairing => "正在配对 {}...",
            PairRetryLog => "配对握手失败，正在重启 adb server 后重试...",
            LogKillServer => ">>> adb kill-server (自动重试)",
            PairedOk => "配对成功（{}）。正在发现设备...",
            PickWireless => "请选择无线设备或输入地址",
            Disconnecting => "正在断开 {}...",
            Disconnected => "已断开 {}: {}",
            DisconnectExecFailed => "disconnect 执行失败: {}",
        },
        Lang::En => match k {
            AppTitle => "Scrcpy Launcher",
            Subtitle => "A GUI front-end for scrcpy",
            Ready => "Ready",
            Scanning => "Scanning for devices...",
            ScanDone => "Scan finished: {} device(s) found",
            NoDevices => "No device available",
            DevUnusable => "Device {} is in state {} - cannot connect",
            DeviceFallback => "Device {}",
            ErrAdb => "adb failed: {}",
            KindUsb => "USB",
            KindWireless => "Wireless",
            KindEmulator => "Emulator",
            SectionDevice => "Device",
            Refresh => "Refresh",
            NoDeviceHint => "No device found - connect a phone over USB first",
            SectionScreen => "Display",
            Resolution => "Resolution",
            Custom => "Custom",
            Width => "Width",
            Fps => "Frame rate",
            Native => "Native",
            KeepAwakeLabel => "Keep screen awake while mirroring",
            SectionWireless => "Wireless",
            TabUsb => "USB one-click",
            TabPair => "Pairing code",
            TabManual => "Manual",
            UsbHint => "Plug in USB once: switches to port 5555 and connects automatically",
            EnableFromUsb => "Enable wireless over USB",
            Disconnect => "Disconnect",
            PairAddr => "Pairing address",
            PairCode => "Pairing code",
            PairBtn => "Pair",
            PairHint => "Phone: Developer options → Wireless debugging → Pair device with pairing code (the code expires quickly)",
            Addr => "Address",
            ConnectBtn => "Connect",
            ManualHint => "Phone and PC must share a Wi-Fi network; the pairing port differs from the connect port",
            StartMirror => "Start mirroring",
            StopBtn => "Stop",
            Running => "Mirroring",
            StoppedBadge => "Stopped",
            ShowLog => "Log",
            HideLog => "Hide log",
            Clear => "Clear",
            NoOutput => "No output yet",
            AboutBtn => "About",
            LangHint => "Change language",
            ThemeLight => "Light",
            ThemeDark => "Dark",
            AboutDesc => "A scrcpy launcher written in Rust + egui. It only builds the command line and draws the UI - mirroring and control are all done by scrcpy.",
            SectionLicenses => "Components and licenses",
            Privacy => "This app does not modify anything on your phone and collects no data.",
            CloseBtn => "Close",
            Started => "Started: {} (size {}, {})",
            KeepAwakeOn => "keep awake",
            KeepAwakeOff => "allow sleep",
            LogLaunch => ">>> Launching scrcpy: {}",
            LaunchFailed => "Launch failed: {}",
            LogLaunchFailed => "!!! Launch failed: {}",
            StoppedStatus => "scrcpy stopped",
            LogStopped => ">>> scrcpy stopped",
            NoUsb => "No device available - connect a phone over USB first",
            UsbNotReady => "USB device is in state {} - tap “Allow USB debugging” on the phone and retry",
            NoCable => "No USB device connected - plug in the cable first",
            Enabling => "Enabling wireless for {}...",
            LogEnable => ">>> Enable wireless: {} (tcpip 5555)",
            WlanIpFailed => "Could not read the phone's WLAN IP - make sure it is connected to Wi-Fi",
            TcpipExecFailed => "tcpip failed: {}",
            TcpipFailed => "tcpip error: {}",
            Unknown => "unknown error",
            ConnectExecFailed => "connect failed: {}",
            WirelessOn => "Wireless enabled: {} ({})",
            ConnectRetried => "Could not connect to {} (4 attempts): {}",
            EnterIpPort => "Enter the device IP and port, e.g. 192.168.1.5:37541",
            NeedPort => "Include the port: copy the whole “IP address & port” line from the phone's Wireless debugging screen",
            Connecting => "Connecting to {}...",
            Connected => "Connected: {}",
            ConnectFailed => "Connection failed: {}",
            PairFailed => "Pairing failed: {}",
            PairExecFailed => "pair failed: {}",
            PairNeedInput => "Enter the pairing address and code",
            PairNeedPort => "The pairing address needs a port, e.g. 192.168.1.5:37371",
            Pairing => "Pairing with {}...",
            PairRetryLog => "Pairing handshake failed - restarting adb server and retrying...",
            LogKillServer => ">>> adb kill-server (automatic retry)",
            PairedOk => "Paired successfully ({}). Discovering devices...",
            PickWireless => "Select a wireless device or enter an address",
            Disconnecting => "Disconnecting {}...",
            Disconnected => "Disconnected {}: {}",
            DisconnectExecFailed => "disconnect failed: {}",
        },
        Lang::Ja => match k {
            AppTitle => "scrcpy ランチャー",
            Subtitle => "scrcpy の GUI フロントエンド",
            Ready => "準備完了",
            Scanning => "デバイスをスキャン中...",
            ScanDone => "スキャン完了: {} 台のデバイス",
            NoDevices => "利用可能なデバイスがありません",
            DevUnusable => "デバイス {} は状態 {} のため接続できません",
            DeviceFallback => "デバイス {}",
            ErrAdb => "adb の実行に失敗: {}",
            KindUsb => "USB",
            KindWireless => "ワイヤレス",
            KindEmulator => "エミュレータ",
            SectionDevice => "デバイス",
            Refresh => "更新",
            NoDeviceHint => "デバイスが見つかりません。まず USB でスマートフォンを接続してください",
            SectionScreen => "画面",
            Resolution => "解像度",
            Custom => "カスタム",
            Width => "幅",
            Fps => "フレームレート",
            Native => "ネイティブ",
            KeepAwakeLabel => "ミラーリング中は画面をオンのままにする",
            SectionWireless => "ワイヤレス接続",
            TabUsb => "USB 一括",
            TabPair => "ペアリングコード",
            TabManual => "手動",
            UsbHint => "USB を一度接続するだけで、ポート 5555 に切り替えて自動接続します",
            EnableFromUsb => "USB からワイヤレスを有効化",
            Disconnect => "切断",
            PairAddr => "ペアリングアドレス",
            PairCode => "ペアリングコード",
            PairBtn => "ペアリング",
            PairHint => "スマートフォン: 開発者向けオプション → ワイヤレスデバッグ → ペア設定コードによるデバイスのペア設定（コードは有効期限が短いので早めに実行）",
            Addr => "アドレス",
            ConnectBtn => "接続",
            ManualHint => "スマートフォンと PC は同じ Wi-Fi に接続してください。ペアリングポートと接続ポートは別物です",
            StartMirror => "ミラーリング開始",
            StopBtn => "停止",
            Running => "ミラーリング中",
            StoppedBadge => "停止",
            ShowLog => "ログ",
            HideLog => "ログを閉じる",
            Clear => "クリア",
            NoOutput => "出力はまだありません",
            AboutBtn => "このアプリについて",
            LangHint => "表示言語を切り替え",
            ThemeLight => "ライト",
            ThemeDark => "ダーク",
            AboutDesc => "Rust + egui で書かれた scrcpy のグラフィカルランチャーです。UI と引数の組み立てのみを担当し、ミラーリングと操作はすべて scrcpy が行います。",
            SectionLicenses => "コンポーネントとライセンス",
            Privacy => "本アプリはスマートフォンの内容を変更せず、いかなるデータも収集しません。",
            CloseBtn => "閉じる",
            Started => "起動しました: {} (解像度 {}, {})",
            KeepAwakeOn => "画面オンを維持",
            KeepAwakeOff => "画面オフを許可",
            LogLaunch => ">>> scrcpy を起動: {}",
            LaunchFailed => "起動に失敗: {}",
            LogLaunchFailed => "!!! 起動に失敗: {}",
            StoppedStatus => "scrcpy を停止しました",
            LogStopped => ">>> scrcpy を停止しました",
            NoUsb => "利用可能なデバイスがありません。まず USB でスマートフォンを接続してください",
            UsbNotReady => "USB デバイスの状態が {} です。スマートフォンで「USB デバッグを許可」をタップして再試行してください",
            NoCable => "USB 接続されたデバイスがありません。ケーブルを接続してから押してください",
            Enabling => "{} のワイヤレスを有効化しています...",
            LogEnable => ">>> ワイヤレスを有効化: {} (tcpip 5555)",
            WlanIpFailed => "デバイスの WLAN IP を取得できません。スマートフォンが Wi-Fi に接続されているか確認してください",
            TcpipExecFailed => "tcpip の実行に失敗: {}",
            TcpipFailed => "tcpip エラー: {}",
            Unknown => "不明なエラー",
            ConnectExecFailed => "connect の実行に失敗: {}",
            WirelessOn => "ワイヤレスを有効化しました: {} ({})",
            ConnectRetried => "{} に接続できませんでした（4 回試行）: {}",
            EnterIpPort => "デバイスの IP とポートを入力してください（例: 192.168.1.5:37541）",
            NeedPort => "ポートも含めて入力してください。スマートフォンの「ワイヤレスデバッグ」画面の「IP アドレスとポート」を丸ごとコピーしてください",
            Connecting => "{} に接続しています...",
            Connected => "接続しました: {}",
            ConnectFailed => "接続に失敗: {}",
            PairFailed => "ペアリングに失敗: {}",
            PairExecFailed => "pair の実行に失敗: {}",
            PairNeedInput => "ペアリングアドレスとコードを入力してください",
            PairNeedPort => "ペアリングアドレスにはポートが必要です（例: 192.168.1.5:37371）",
            Pairing => "{} とペアリングしています...",
            PairRetryLog => "ペアリングのハンドシェイクに失敗しました。adb サーバーを再起動して再試行します...",
            LogKillServer => ">>> adb kill-server (自動再試行)",
            PairedOk => "ペアリング成功（{}）。デバイスを検出しています...",
            PickWireless => "ワイヤレスデバイスを選択するか、アドレスを入力してください",
            Disconnecting => "{} から切断しています...",
            Disconnected => "{} から切断しました: {}",
            DisconnectExecFailed => "disconnect の実行に失敗: {}",
        },
        Lang::Ko => match k {
            AppTitle => "scrcpy 런처",
            Subtitle => "scrcpy 그래픽 런처",
            Ready => "준비됨",
            Scanning => "장치 검색 중...",
            ScanDone => "검색 완료: 장치 {}대 발견",
            NoDevices => "사용 가능한 장치가 없습니다",
            DevUnusable => "장치 {}의 상태가 {}이므로 연결할 수 없습니다",
            DeviceFallback => "장치 {}",
            ErrAdb => "adb 실행 실패: {}",
            KindUsb => "USB",
            KindWireless => "무선",
            KindEmulator => "에뮬레이터",
            SectionDevice => "장치",
            Refresh => "새로고침",
            NoDeviceHint => "장치를 찾지 못했습니다. 먼저 USB로 휴대폰을 연결하세요",
            SectionScreen => "화면",
            Resolution => "해상도",
            Custom => "사용자 지정",
            Width => "너비",
            Fps => "프레임률",
            Native => "원본",
            KeepAwakeLabel => "미러링 중 화면 켜짐 유지",
            SectionWireless => "무선 연결",
            TabUsb => "USB 원클릭",
            TabPair => "페어링 코드",
            TabManual => "수동",
            UsbHint => "USB를 한 번 연결하면 5555 포트로 전환하고 자동으로 연결합니다",
            EnableFromUsb => "USB로 무선 켜기",
            Disconnect => "연결 끊기",
            PairAddr => "페어링 주소",
            PairCode => "페어링 코드",
            PairBtn => "페어링",
            PairHint => "휴대폰: 개발자 옵션 → 무선 디버깅 → 페어링 코드로 기기 페어링 (코드는 곧 만료되니 빠르게 실행)",
            Addr => "주소",
            ConnectBtn => "연결",
            ManualHint => "휴대폰과 PC가 같은 Wi-Fi에 있어야 합니다. 페어링 포트와 연결 포트는 다릅니다",
            StartMirror => "미러링 시작",
            StopBtn => "중지",
            Running => "미러링 중",
            StoppedBadge => "중지됨",
            ShowLog => "로그",
            HideLog => "로그 접기",
            Clear => "지우기",
            NoOutput => "출력이 없습니다",
            AboutBtn => "정보",
            LangHint => "언어 변경",
            ThemeLight => "라이트",
            ThemeDark => "다크",
            AboutDesc => "Rust + egui로 만든 scrcpy 그래픽 런처입니다. UI와 인자 구성만 담당하며 미러링과 제어는 모두 scrcpy가 수행합니다.",
            SectionLicenses => "구성 요소 및 라이선스",
            Privacy => "이 프로그램은 휴대폰 내용을 수정하지 않으며 어떤 데이터도 수집하지 않습니다.",
            CloseBtn => "닫기",
            Started => "시작됨: {} (해상도 {}, {})",
            KeepAwakeOn => "화면 켜짐 유지",
            KeepAwakeOff => "화면 꺼짐 허용",
            LogLaunch => ">>> scrcpy 시작: {}",
            LaunchFailed => "시작 실패: {}",
            LogLaunchFailed => "!!! 시작 실패: {}",
            StoppedStatus => "scrcpy 중지됨",
            LogStopped => ">>> scrcpy 중지됨",
            NoUsb => "사용 가능한 장치가 없습니다. 먼저 USB로 휴대폰을 연결하세요",
            UsbNotReady => "USB 장치 상태가 {}입니다. 휴대폰에서 “USB 디버깅 허용”을 누른 뒤 다시 시도하세요",
            NoCable => "USB로 연결된 장치가 없습니다. 케이블을 먼저 연결하세요",
            Enabling => "{}의 무선 연결을 켜는 중...",
            LogEnable => ">>> 무선 켜기: {} (tcpip 5555)",
            WlanIpFailed => "장치의 WLAN IP를 읽지 못했습니다. 휴대폰이 Wi-Fi에 연결되어 있는지 확인하세요",
            TcpipExecFailed => "tcpip 실행 실패: {}",
            TcpipFailed => "tcpip 오류: {}",
            Unknown => "알 수 없는 오류",
            ConnectExecFailed => "connect 실행 실패: {}",
            WirelessOn => "무선 연결 켜짐: {} ({})",
            ConnectRetried => "{}에 연결하지 못했습니다(4회 시도): {}",
            EnterIpPort => "장치 IP와 포트를 입력하세요. 예: 192.168.1.5:37541",
            NeedPort => "포트까지 함께 입력하세요. 휴대폰의 “무선 디버깅” 화면에 있는 “IP 주소 및 포트”를 그대로 복사하세요",
            Connecting => "{}에 연결 중...",
            Connected => "연결됨: {}",
            ConnectFailed => "연결 실패: {}",
            PairFailed => "페어링 실패: {}",
            PairExecFailed => "pair 실행 실패: {}",
            PairNeedInput => "페어링 주소와 코드를 입력하세요",
            PairNeedPort => "페어링 주소에는 포트가 필요합니다. 예: 192.168.1.5:37371",
            Pairing => "{}와(과) 페어링 중...",
            PairRetryLog => "페어링 핸드셰이크 실패 - adb 서버를 다시 시작하고 재시도합니다...",
            LogKillServer => ">>> adb kill-server (자동 재시도)",
            PairedOk => "페어링 성공({}). 장치를 찾는 중...",
            PickWireless => "무선 장치를 선택하거나 주소를 입력하세요",
            Disconnecting => "{}에서 연결을 끊는 중...",
            Disconnected => "{} 연결 끊김: {}",
            DisconnectExecFailed => "disconnect 실행 실패: {}",
        },
    }
}

/// Fill `{}` placeholders left to right.
pub fn tf(lang: Lang, k: K, args: &[&str]) -> String {
    let tpl = t(lang, k);
    let mut out = String::with_capacity(tpl.len() + 32);
    let mut rest = tpl;
    let mut i = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.get(i) {
            out.push_str(a);
        }
        i += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------- detection

fn lang_from_tag(tag: &str) -> Option<Lang> {
    let t = tag.trim().to_ascii_lowercase();
    if t.starts_with("zh") {
        Some(Lang::Zh)
    } else if t.starts_with("ja") {
        Some(Lang::Ja)
    } else if t.starts_with("ko") {
        Some(Lang::Ko)
    } else if t.starts_with("en") {
        Some(Lang::En)
    } else {
        None
    }
}

fn lang_from_env() -> Option<Lang> {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() {
                if let Some(l) = lang_from_tag(&v) {
                    return Some(l);
                }
            }
        }
    }
    None
}

#[cfg(windows)]
extern "system" {
    /// kernel32!GetUserDefaultUILanguage - returns an LCID whose low 10 bits
    /// are the primary language id.
    fn GetUserDefaultUILanguage() -> u16;
}

/// Best-effort OS UI language. Falls back to English.
pub fn system_lang() -> Lang {
    if let Some(l) = lang_from_env() {
        return l;
    }
    #[cfg(windows)]
    {
        let lcid = unsafe { GetUserDefaultUILanguage() } as u32;
        return match lcid & 0x3ff {
            0x04 => Lang::Zh,
            0x09 => Lang::En,
            0x11 => Lang::Ja,
            0x12 => Lang::Ko,
            _ => Lang::En,
        };
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
        {
            if let Some(l) = lang_from_tag(&String::from_utf8_lossy(&out.stdout)) {
                return l;
            }
        }
        if let Ok(out) = std::process::Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleLanguages"])
            .output()
        {
            if let Some(l) = lang_from_tag(&String::from_utf8_lossy(&out.stdout)) {
                return l;
            }
        }
        return Lang::En;
    }
    #[allow(unreachable_code)]
    Lang::En
}

// ------------------------------------------------------------------ storing

fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(target_os = "linux")]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("ScrcpyLauncher").join("settings.conf"))
}

/// Language the user picked last time, if any.
pub fn load_lang() -> Option<Lang> {
    let path = config_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("lang=") {
            return Lang::from_code(v.trim());
        }
    }
    None
}

pub fn save_lang(lang: Lang) {
    let Some(path) = config_path() else { return };
    if let Some(dir) = path.parent() {
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
    }
    let body = format!("lang={}\n", lang.code());
    let _ = std::fs::write(path, body);
}
