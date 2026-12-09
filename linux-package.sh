#!/usr/bin/env bash
# 把已编译的 Linux 二进制打成 .deb
# 用法：bash linux-package.sh [二进制路径]
# 默认使用 linux-build.sh 的产物 ~/.cache/scrcpy-gui-target/release/scrcpy-gui
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
BIN="${1:-$HOME/.cache/scrcpy-gui-target/release/scrcpy-gui}"
VERSION="1.1.3"

if [ ! -x "$BIN" ]; then
    echo "找不到可执行文件: $BIN"
    echo "先跑 linux-build.sh，或把二进制路径作为第一个参数传入"
    exit 1
fi

ARCH="$(dpkg --print-architecture)"
STAGE="$HOME/.cache/scrcpy-launcher-deb-stage"
OUT="$ROOT/installer-output"
mkdir -p "$OUT"

rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" \
         "$STAGE/usr/bin" \
         "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/icons/hicolor/256x256/apps" \
         "$STAGE/usr/share/doc/scrcpy-launcher"

install -m 0755 "$BIN" "$STAGE/usr/bin/scrcpy-launcher"
install -m 0644 "$ROOT/linux/scrcpy-launcher.desktop" "$STAGE/usr/share/applications/scrcpy-launcher.desktop"
install -m 0644 "$ROOT/assets/256.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/scrcpy-launcher.png"

# License texts: MIT for this program, Apache-2.0 for scrcpy/adb,
# OFL for the embedded Noto Sans SC and Nanum Gothic fonts.
install -m 0644 "$ROOT/scrcpy-gui/LICENSE" \
    "$STAGE/usr/share/doc/scrcpy-launcher/LICENSE-MIT.txt"
install -m 0644 "$ROOT/scrcpy-gui/THIRD_PARTY_NOTICES.txt" \
    "$STAGE/usr/share/doc/scrcpy-launcher/THIRD_PARTY_NOTICES.txt"
for f in scrcpy-Apache-2.0.txt noto-sans-sc-OFL-1.1.txt nanum-gothic-OFL-1.1.txt; do
    install -m 0644 "$ROOT/scrcpy-gui/third-party-licenses/$f" \
        "$STAGE/usr/share/doc/scrcpy-launcher/$f"
done

cat > "$STAGE/DEBIAN/control" <<EOF
Package: scrcpy-launcher
Version: $VERSION
Section: utils
Priority: optional
Architecture: $ARCH
Depends: adb, scrcpy, libc6, libx11-6, libxkbcommon0, libgl1, libegl1, libwayland-client0, libfontconfig1, libxcursor1, libxrandr2, libxi6
Maintainer: PCotaku <pcotaku@users.noreply.github.com>
Description: Graphical launcher for scrcpy
 Apple-style GUI front-end for scrcpy: device picker, resolution, frame rate,
 keep-awake, and wired/wireless ADB (USB one-click, pairing code, manual IP).
EOF

DEB="$OUT/scrcpy-launcher_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$STAGE" "$DEB"

echo ""
echo "完成: $DEB"
echo "安装: sudo apt install ./$(basename "$DEB")"
