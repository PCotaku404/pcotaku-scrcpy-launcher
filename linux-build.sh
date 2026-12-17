#!/usr/bin/env bash
# 在 WSL2 / Ubuntu 上构建 Linux 版 Scrcpy Launcher
# 用法：bash linux-build.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"

echo "[1/3] 安装图形与编译依赖"
sudo apt-get update
sudo apt-get install -y \
    build-essential pkg-config \
    libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
    libgl1-mesa-dev libegl1-mesa-dev \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev

echo "[2/3] 检查 Rust 工具链"
if ! command -v cargo >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env"

echo "[3/3] 编译 release"
export CARGO_TARGET_DIR="$HOME/.cache/scrcpy-gui-target"
cargo build --release --manifest-path "$ROOT/scrcpy-gui/Cargo.toml"

echo ""
echo "完成: $CARGO_TARGET_DIR/release/scrcpy-gui"
echo "运行前确保已安装 adb 与 scrcpy：sudo apt install -y adb scrcpy"
