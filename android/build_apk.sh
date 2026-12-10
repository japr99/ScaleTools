#!/bin/zsh
# Compila el APK de ScaleTools para Android (aarch64, firmado con la
# keystore de debug estándar de cargo-apk2).
#
# Requisitos ya instalados en este Mac:
#   - Android SDK/NDK (Homebrew: android-commandlinetools + sdkmanager)
#   - JDK 17 (Homebrew openjdk@17)
#   - Rust target aarch64-linux-android
#   - cargo-apk2
set -euo pipefail

cd "$(dirname "$0")"

export ANDROID_HOME="${ANDROID_HOME:-/opt/homebrew/share/android-commandlinetools}"
# JDK 17 forzado: el Java 8 del sistema rompe la conversión a dex (d8).
export JAVA_HOME="/opt/homebrew/opt/openjdk@17"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$ANDROID_HOME/ndk/30.0.16248370}"

cargo apk2 build --release --target aarch64-linux-android --lib

# La versión sale de Cargo.toml (fuente única): el APK lleva el número en
# su nombre, igual que el DMG de macOS (ScaleTools-<version>.apk).
VERSION=$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([0-9]+\.[0-9]+).*/\1/')
if [ -z "$VERSION" ]; then
    echo "No se pudo leer la versión de Cargo.toml"
    exit 1
fi

APK=$(find target/release/apk -name "ScaleTools.apk" 2>/dev/null | head -1)
cp "$APK" "ScaleTools-$VERSION.apk"
rm -f ScaleTools.apk
echo ""
echo "Listo: $(pwd)/ScaleTools-$VERSION.apk"