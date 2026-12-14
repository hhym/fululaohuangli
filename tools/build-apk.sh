#!/usr/bin/env bash
# 福禄老黄历 · 安卓包构建（android 分支专用）
#
# 依赖：rustup 装好 aarch64-linux-android / armv7-linux-androideabi 目标、
#      cargo-apk、Android SDK（含 build-tools + apksigner）、NDK。
# 用法：tools/build-apk.sh            # 出通用包（arm64-v8a + armeabi-v7a）
set -euo pipefail

cd "$(dirname "$0")/.."

export ANDROID_HOME="${ANDROID_HOME:-/home/user/android-sdk}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export NDK_HOME="${NDK_HOME:-$ANDROID_HOME/ndk/26.3.11579264}"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"

# release 签名：cargo-apk 从这两个环境变量取密钥库
KEYSTORE="${CARGO_APK_RELEASE_KEYSTORE:-/home/user/keys/laohuangli-release.jks}"
PASSWORD="${CARGO_APK_RELEASE_KEYSTORE_PASSWORD:-laohuangli2026}"
export CARGO_APK_RELEASE_KEYSTORE="$KEYSTORE"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="$PASSWORD"

# --lib 必加：包里同时有 bin（桌面）和 cdylib（安卓），不加 cargo-apk 会挑不出产物
cargo apk build --lib --release "$@"

APK="target/release/apk/fululaohuangli.apk"
echo
echo "产物：$APK"
ls -lh "$APK"
md5sum "$APK"
