#!/bin/bash

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKSPACE_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

TARGET_ARM64="true"
TARGET_ARM32="false"
TARGET_X86="false"

for arg in "$@"
do
    case $arg in
        --all)
            TARGET_ARM64="true"
            TARGET_ARM32="true"
            TARGET_X86="true"
            ;;
        --arm32)
            TARGET_ARM32="true"
            ;;
        --chromeos)
            TARGET_X86="true"
            ;;
        *)
            # Игнорируем неизвестные флаги
            ;;
    esac
done

NDK_TARGETS=""

if [ "$TARGET_ARM64" = "true" ]; then
    NDK_TARGETS="$NDK_TARGETS -t aarch64-linux-android"
    echo "Enabled: ARM64 (v8a) -> Modern Phones"
fi

if [ "$TARGET_ARM32" = "true" ]; then
    NDK_TARGETS="$NDK_TARGETS -t armv7-linux-androideabi"
    echo "Enabled: ARMv7 (Legacy) -> Old Phones"
fi

if [ "$TARGET_X86" = "true" ]; then
    NDK_TARGETS="$NDK_TARGETS -t x86_64-linux-android"
    echo "✅ Enabled: x86_64 -> ChromeOS / Emulator"
fi

echo "Building Android libraries..."

# Запускаем сборку
# shellcheck disable=SC2086
(cd "$SCRIPT_DIR" && cargo ndk $NDK_TARGETS --platform 30 build --release --lib -p example_android)

echo "Done! Artifacts located in:"
if [ "$TARGET_ARM64" = "true" ]; then echo "   - $WORKSPACE_ROOT/target/aarch64-linux-android/release/libapp.so"; fi
if [ "$TARGET_ARM32" = "true" ]; then echo "   - $WORKSPACE_ROOT/target/armv7-linux-androideabi/release/libapp.so"; fi
if [ "$TARGET_X86" = "true" ]; then echo "   - $WORKSPACE_ROOT/target/x86_64-linux-android/release/libapp.so"; fi
