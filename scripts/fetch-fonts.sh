#!/usr/bin/env bash
# 取回编译所需的字体（体积大，不放进仓库）。
# 用法：bash scripts/fetch-fonts.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/scrcpy-gui/assets"
mkdir -p "$DEST"

fetch() {
    local url="$1" out="$2"
    if [ -s "$out" ]; then
        echo "已存在，跳过: $out"
        return
    fi
    echo "下载 $(basename "$out") ..."
    # -C - 支持断点续传，网络中断后重跑即可
    for _ in 1 2 3 4 5; do
        if curl -fsSL -C - --retry 3 --retry-delay 2 -o "$out" "$url"; then
            echo "完成: $out ($(wc -c <"$out") 字节)"
            return
        fi
        echo "  重试..."
        sleep 1
    done
    echo "下载失败: $url" >&2
    return 1
}

# Noto Sans SC（中/日文字体）
fetch \
    "https://raw.githubusercontent.com/notofonts/noto-cjk/main/Sans/Variable/TTF/Subset/NotoSansSC-VF.ttf" \
    "$DEST/NotoSansSC-VF.ttf"

# Nanum Gothic（韩文字体，SIL OFL 1.1）
fetch \
    "https://raw.githubusercontent.com/google/fonts/main/ofl/nanumgothic/NanumGothic-Regular.ttf" \
    "$DEST/NanumGothic-Regular.ttf"

echo "字体就绪，可以编译了。"
