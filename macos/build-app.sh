#!/bin/bash
# Scrcpy Launcher - macOS ARM 一键构建脚本
# 在 Apple Silicon Mac 上运行：bash macos/build-app.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="$ROOT/macos/Scrcpy Launcher.app"
CONTENTS="$APP/Contents"
RUNTIME="$ROOT/macos/runtime"
EXE="$ROOT/scrcpy-gui/target/aarch64-apple-darwin/release/scrcpy-gui"

echo "[1/5] 检查编译目标"
if ! rustup target list --installed | grep -q '^aarch64-apple-darwin$'; then
    rustup target add aarch64-apple-darwin
fi

echo "[2/5] 编译 GUI (aarch64-apple-darwin)"
cargo build --release --target aarch64-apple-darwin \
    --manifest-path "$ROOT/scrcpy-gui/Cargo.toml"

echo "[3/5] 组装 App Bundle"
rm -rf "$APP"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources/scrcpy"
cp "$EXE" "$CONTENTS/MacOS/ScrcpyLauncher"
cp -R "$RUNTIME"/. "$CONTENTS/Resources/scrcpy/"
cp "$ROOT/assets/logo.icns" "$CONTENTS/Resources/AppIcon.icns"
cp "$ROOT/macos/Info.plist" "$CONTENTS/Info.plist"
cp "$ROOT/scrcpy-gui/LICENSE" "$CONTENTS/Resources/LICENSE-MIT.txt"
cp "$ROOT/scrcpy-gui/THIRD_PARTY_NOTICES.txt" "$CONTENTS/Resources/"
for f in scrcpy-Apache-2.0.txt noto-sans-sc-OFL-1.1.txt nanum-gothic-OFL-1.1.txt; do
    cp "$ROOT/scrcpy-gui/third-party-licenses/$f" "$CONTENTS/Resources/"
done
chmod +x "$CONTENTS/MacOS/ScrcpyLauncher"
chmod +x "$CONTENTS/Resources/scrcpy/adb"
chmod +x "$CONTENTS/Resources/scrcpy/scrcpy"

echo "[4/5] 签名并移除隔离属性"
codesign --force --deep --sign - "$APP"
xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true
xattr -dr com.apple.quarantine "$CONTENTS/Resources/scrcpy" 2>/dev/null || true

echo "[5/5] 生成 DMG"
mkdir -p "$ROOT/installer-output"
hdiutil create -volname "Scrcpy Launcher" -srcfolder "$APP" -ov \
    -format UDZO "$ROOT/installer-output/ScrcpyLauncher-1.1.3-arm64.dmg"

echo ""
echo "完成:"
echo "  App: $APP"
echo "  DMG: $ROOT/installer-output/ScrcpyLauncher-1.1.3-arm64.dmg"
