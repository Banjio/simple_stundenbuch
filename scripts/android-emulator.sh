#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/android-env.sh"
emulator -accel-check || { echo "KVM fehlt. SVM im UEFI und Zugriff auf /dev/kvm prüfen." >&2; exit 1; }
exec emulator -avd Stundenbuch_API_36 -cores 2 -memory 2048 -no-metrics
