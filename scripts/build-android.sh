#!/usr/bin/env bash
# Builds the Oxide client as Android native-activity libraries (.so) for the ABIs
# supported by Android 4.4+ (API 19), then packs and signs an APK. Requires the
# Android NDK (ANDROID_NDK_HOME or ANDROID_NDK_ROOT, or the newest NDK under the
# SDK) and the Android SDK build-tools (ANDROID_HOME or ANDROID_SDK_ROOT).
# Output goes to target/android/jniLibs and target/android/oxide-client.apk.
set -euo pipefail

project_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$project_root"

sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [ -z "$ndk" ] && [ -n "$sdk" ] && [ -d "$sdk/ndk" ]; then
    ndk=$(ls -d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1 || true)
fi
if [ -z "$ndk" ]; then
    echo "Android NDK not found: set ANDROID_NDK_HOME (or ANDROID_NDK_ROOT)." >&2
    exit 1
fi
toolchain="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
if [ ! -d "$toolchain" ]; then
    echo "NDK toolchain not found at $toolchain" >&2
    exit 1
fi

out="$project_root/target/android/jniLibs"
rm -rf "$out"
mkdir -p "$out"

# abi, rust-target, clang-prefix
build_abi() {
    local abi="$1" target="$2" prefix="$3" api="$4"
    echo "Building $abi ($target, API $api)..."
    local envtarget
    envtarget=$(echo "$target" | tr '[:lower:]-' '[:upper:]_')
    local envar
    envar=$(echo "$target" | tr '-' '_')
    export "CC_${envar}=$toolchain/${prefix}${api}-clang"
    export "CXX_${envar}=$toolchain/${prefix}${api}-clang++"
    export "AR_${envar}=$toolchain/llvm-ar"
    export "CARGO_TARGET_${envtarget}_LINKER=$toolchain/${prefix}${api}-clang"
    CARGO_TARGET_DIR="$project_root/target/android-build" \
        cargo build --release --locked -p oxide-client --target "$target"
    local src="$project_root/target/android-build/$target/release/libmain.so"
    mkdir -p "$out/$abi"
    cp "$src" "$out/$abi/libmain.so"
}

build_abi arm64-v8a aarch64-linux-android aarch64-linux-android 21
build_abi armeabi-v7a armv7-linux-androideabi armv7a-linux-androideabi 19
build_abi x86 i686-linux-android i686-linux-android 21
build_abi x86_64 x86_64-linux-android x86_64-linux-android 21

# Package the built libraries into a signed APK (native-activity, no Java code).
package_apk() {
    if [ -z "$sdk" ]; then
        echo "Android SDK not found: set ANDROID_HOME (or ANDROID_SDK_ROOT) to package an APK." >&2
        echo "Libraries were built in $out." >&2
        exit 1
    fi
    local build_tools platform
    build_tools=$(ls -d "$sdk"/build-tools/* 2>/dev/null | sort -V | tail -1)
    platform=$(ls -d "$sdk"/platforms/android-* 2>/dev/null | sort -V | tail -1)
    if [ -z "$build_tools" ] || [ -z "$platform" ]; then
        echo "Android build-tools or platform not found under $sdk." >&2
        echo "Libraries were built in $out." >&2
        exit 1
    fi

    local stage="$project_root/target/android/apk-stage"
    local unsigned="$project_root/target/android/oxide-client.apk"
    local aligned="$project_root/target/android/oxide-client-aligned.apk"
    local signed="$project_root/target/android/oxide-client-signed.apk"
    local keystore="$project_root/target/android/debug.keystore"

    rm -rf "$stage"
    rm -f "$unsigned" "$aligned" "$signed" "$signed.idsig"
    mkdir -p "$stage"
    local abi
    for abi in arm64-v8a armeabi-v7a x86 x86_64; do
        if [ -f "$out/$abi/libmain.so" ]; then
            mkdir -p "$stage/lib/$abi"
            cp "$out/$abi/libmain.so" "$stage/lib/$abi/libmain.so"
        fi
    done

    echo "Packaging APK with $(basename "$build_tools") / $(basename "$platform")..."
    "$build_tools/aapt" package -f -M "$project_root/scripts/android/AndroidManifest.xml" \
        -S "$project_root/scripts/android/res" \
        -I "$platform/android.jar" -F "$unsigned"
    (cd "$stage" && zip -q -X -r "$unsigned" lib)

    "$build_tools/zipalign" -f 4 "$unsigned" "$aligned"

    if [ ! -f "$keystore" ]; then
        keytool -genkeypair -keystore "$keystore" -storepass android -keypass android \
            -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
            -dname "CN=Android Debug,O=Android,C=US" >/dev/null
    fi
    "$build_tools/apksigner" sign --ks "$keystore" --ks-pass pass:android \
        --key-pass pass:android --ks-key-alias androiddebugkey --min-sdk-version 19 \
        --out "$signed" "$aligned"
    "$build_tools/apksigner" verify "$signed"
}

echo "Built Android libraries in $out"
package_apk
echo "APK: target/android/oxide-client-signed.apk (android:minSdkVersion 19)"