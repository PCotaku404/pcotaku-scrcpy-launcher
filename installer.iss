; Scrcpy Launcher - Inno Setup installer script
; Installs per-user (no admin rights required).

#define MyAppName "Scrcpy Launcher"
#define MyAppVersion "1.1.3"
#define MyAppPublisher "Scrcpy Launcher contributors"
#define MyAppExeName "ScrcpyLauncher.exe"
#define MyAppData "E:\pcotaku-scrcpy-launcher"
#define MyScrcpyData MyAppData + "\tools\scrcpy-win64-v5.0.1"
#define MyGuiData MyAppData + "\scrcpy-gui"

[Setup]
AppId={{A7C4E9F2-6B3D-4E18-9F2A-3D5C8B1E6F40}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\ScrcpyLauncher
DefaultGroupName={#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName} {#MyAppVersion}
OutputDir={#MyAppData}\installer-output
OutputBaseFilename=ScrcpyLauncher-{#MyAppVersion}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64
DisableProgramGroupPage=yes
LicenseFile={#MyGuiData}\third-party-licenses\scrcpy-Apache-2.0.txt
InfoBeforeFile={#MyGuiData}\THIRD_PARTY_NOTICES.txt
SetupIconFile={#MyAppData}\assets\logo.ico

[Languages]
; Official Simplified Chinese translation (Inno Setup 6.5.0+, from the
; jrsoftware/issrc repository). Written by Zhenghan Yang, used unmodified.
; Keeping English as a fallback for non-Chinese systems.
Name: "chinesesimplified"; MessagesFile: "{#MyGuiData}\ChineseSimplified.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "japanese"; MessagesFile: "{#MyGuiData}\Japanese.isl"
Name: "korean"; MessagesFile: "{#MyGuiData}\Korean.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
; Main launcher (rename GUI exe to branded name)
Source: "{#MyAppData}\scrcpy-gui.exe"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion

; App icon (used by shortcuts)
Source: "{#MyAppData}\assets\logo.ico"; DestDir: "{app}"; Flags: ignoreversion

; scrcpy runtime bundle (all files, including DLLs, server, license, assets)
Source: "{#MyScrcpyData}\*"; DestDir: "{app}\scrcpy-win64-v5.0.1"; Flags: ignoreversion recursesubdirs createallsubdirs

; Legal notices
Source: "{#MyGuiData}\THIRD_PARTY_NOTICES.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#MyGuiData}\LICENSE"; DestDir: "{app}\licenses"; DestName: "LICENSE-MIT.txt"; Flags: ignoreversion
Source: "{#MyGuiData}\third-party-licenses\scrcpy-Apache-2.0.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#MyGuiData}\third-party-licenses\noto-sans-sc-OFL-1.1.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#MyGuiData}\third-party-licenses\nanum-gothic-OFL-1.1.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\logo.ico"
Name: "{group}\Third Party Notices"; Filename: "{app}\licenses\THIRD_PARTY_NOTICES.txt"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\logo.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
; Nothing extra - all files are tracked by Inno Setup.
