#!/usr/bin/env bash
# 福禄老黄历 · 安卓包构建（android 分支专用）
#
# 依赖：rustup 装好 aarch64-linux-android / armv7-linux-androideabi 目标、
#      cargo-apk、Android SDK（含 build-tools + apksigner）、NDK。
# 用法：tools/build-apk.sh            # 出通用包（arm64-v8a + armeabi-v7a）
#      tools/build-apk.sh --eink      # 出墨水屏包（白底黑字、静态、黑白图标）
#
# 流程：cargo-apk 只负责编译 native 库和生成清单（它不支持配图标），
#      所以编译完再用 aapt2 把 android/res 里的图标资源重新打壳、签名。
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$(pwd)"

# 把 --eink 摘出来，剩下的参数照旧透传给 cargo apk
EINK=0
CARGO_ARGS=()
for a in "$@"; do
    if [ "$a" = "--eink" ]; then EINK=1; else CARGO_ARGS+=("$a"); fi
done
if [ "$EINK" = "1" ]; then
    export FLH_EINK=1
    RES_DIR="android/res-eink"
    LABEL="福禄老黄历·墨"
else
    RES_DIR="android/res"
    LABEL="福禄老黄历"
fi

export ANDROID_HOME="${ANDROID_HOME:-/home/user/android-sdk}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export NDK_HOME="${NDK_HOME:-$ANDROID_HOME/ndk/26.3.11579264}"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"

BT="$ANDROID_HOME/build-tools/36.0.0"
PLATFORM="$ANDROID_HOME/platforms/android-34/android.jar"
AAPT2="$BT/aapt2"
ZIPALIGN="$BT/zipalign"
APKSIGNER="$BT/apksigner"

# release 签名：cargo-apk 从这两个环境变量取密钥库
KEYSTORE="${CARGO_APK_RELEASE_KEYSTORE:-/home/user/keys/laohuangli-release.jks}"
PASSWORD="${CARGO_APK_RELEASE_KEYSTORE_PASSWORD:-laohuangli2026}"
export CARGO_APK_RELEASE_KEYSTORE="$KEYSTORE"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="$PASSWORD"

# --lib 必加：包里同时有 bin（桌面）和 cdylib（安卓），不加 cargo-apk 会挑不出产物
cargo apk build -p fulu-huangli --lib --release "${CARGO_ARGS[@]}"

APK="$ROOT/target/release/apk/fululaohuangli.apk"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# ---- 1. 清单：在 cargo-apk 生成的清单上加图标 ----
sed -e 's|<application |<application android:icon="@mipmap/ic_launcher" android:roundIcon="@mipmap/ic_launcher_round" android:extractNativeLibs="true" |' \
    -e "s|android:label=\"[^\"]*\"|android:label=\"$LABEL\"|" \
    target/release/apk/AndroidManifest.xml > "$WORK/AndroidManifest.xml"

# ---- 2. 图标资源 ----
"$AAPT2" compile --dir "$RES_DIR" -o "$WORK/res.zip" >/dev/null
"$AAPT2" link \
    -o "$WORK/base.apk" \
    -I "$PLATFORM" \
    --manifest "$WORK/AndroidManifest.xml" \
    -R "$WORK/res.zip" \
    --auto-add-overlay \
    --min-sdk-version 26 \
    --target-sdk-version 34 >/dev/null

# ---- 3. 把已经编好的 .so 塞回去 ----
rm -rf "$WORK/lib" && mkdir -p "$WORK/lib"
unzip -q -o "$APK" 'lib/*' -d "$WORK"
( cd "$WORK" && zip -q -r base.apk lib )

# ---- 4. 对齐 + 签名 ----
"$ZIPALIGN" -f -p 4 "$WORK/base.apk" "$WORK/aligned.apk"
"$APKSIGNER" sign \
    --ks "$KEYSTORE" \
    --ks-key-alias laohuangli \
    --ks-pass "pass:$PASSWORD" \
    --key-pass "pass:$PASSWORD" \
    --out "$WORK/signed.apk" "$WORK/aligned.apk"

cp "$WORK/signed.apk" "$APK"
echo
echo "产物：$APK"
ls -lh "$APK"
md5sum "$APK"
"$AAPT2" dump badging "$APK" | head -4
