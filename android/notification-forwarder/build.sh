#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sdk="${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK directory}"
tools="$sdk/build-tools/35.0.0"
platform="$sdk/platforms/android-35/android.jar"
export JAVA_HOME="${JAVA_HOME:?Set JAVA_HOME to a JDK 21 directory}"
export PATH="$JAVA_HOME/bin:$PATH"
ndk="${ANDROID_NDK_HOME:-$(ls -d "$sdk/ndk"/* 2>/dev/null | sort -V | tail -1 || true)}"
if [ -z "$ndk" ] || [ ! -d "$ndk" ]; then
    echo "Android NDK not found — set ANDROID_NDK_HOME or install one under $sdk/ndk" >&2
    exit 1
fi
export ANDROID_NDK_HOME="$ndk"
command -v cargo-ndk >/dev/null || { echo "cargo-ndk not found — run: cargo install cargo-ndk" >&2; exit 1; }
(cd native && cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release)
out="$PWD/build"
mkdir -p "$out"
scratch="$(mktemp -d "$out/work.XXXXXX")"
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/classes" "$scratch/dex"
"$tools/aapt2" compile --dir res -o "$scratch/res.zip"
manifest_flags=()
if [ -n "${FORWARDER_KEYSTORE:-}" ]; then
    signing_flags=(--ks "$FORWARDER_KEYSTORE")
else
    manifest_flags=(--debug-mode)
    if [ ! -f "$out/debug.keystore" ]; then
        keytool -genkeypair -keystore "$out/debug.keystore" -storepass android -keypass android \
            -alias xpay-forwarder-debug -dname "CN=xPay Local Development" -keyalg RSA -keysize 2048 -validity 3650
    fi
    signing_flags=(--ks "$out/debug.keystore" --ks-pass pass:android)
fi
"$tools/aapt2" link ${manifest_flags[@]+"${manifest_flags[@]}"} --manifest AndroidManifest.xml \
    -I "$platform" -o "$scratch/unsigned.apk" "$scratch/res.zip"
javac --release 11 -classpath "$platform" -d "$scratch/classes" src/io/xpay/forwarder/*.java
jar cf "$scratch/forwarder.jar" -C "$scratch/classes" .
"$tools/d8" --lib "$platform" --min-api 26 --output "$scratch/dex" "$scratch/forwarder.jar"
(cd "$scratch/dex" && zip -q -j "$scratch/unsigned.apk" classes.dex)
mkdir -p "$scratch/lib/arm64-v8a" "$scratch/lib/armeabi-v7a" "$scratch/lib/x86_64"
cp native/target/aarch64-linux-android/release/libxpay_forwarder_core.so "$scratch/lib/arm64-v8a/"
cp native/target/armv7-linux-androideabi/release/libxpay_forwarder_core.so "$scratch/lib/armeabi-v7a/"
cp native/target/x86_64-linux-android/release/libxpay_forwarder_core.so "$scratch/lib/x86_64/"
(cd "$scratch" && zip -q -r "$scratch/unsigned.apk" lib)
"$tools/zipalign" -f 4 "$scratch/unsigned.apk" "$scratch/aligned.apk"
"$tools/apksigner" sign "${signing_flags[@]}" --out "$scratch/xpay-notification-forwarder.apk" "$scratch/aligned.apk"
"$tools/apksigner" verify "$scratch/xpay-notification-forwarder.apk"
mv "$scratch/xpay-notification-forwarder.apk" "$out/"
printf '%s\n' "$out/xpay-notification-forwarder.apk"
