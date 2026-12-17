#!/usr/bin/env bash
set -euo pipefail
umask 077
root=$(cd "$(dirname "$0")/.." && pwd)
base="$HOME/.local/share/stundenbuch/vm-tools/usr"
vm="$HOME/.local/share/stundenbuch/windows"
export LD_LIBRARY_PATH="$base/lib:$base/lib/swtpm"
export QEMU_MODULE_DIR="$base/lib/qemu"
firmware="$base/share/edk2/x64"
mode=${1:-start}
case "$mode" in
  start|install)
    [[ -r /dev/kvm && -w /dev/kvm ]] || { echo "KVM fehlt. SVM im UEFI und Zugriff auf /dev/kvm prüfen." >&2; exit 1; }
    options=(-accel kvm -cpu host -smp 4 -m 5G -display gtk -usb -device usb-tablet)
    if [[ $mode == install ]]; then
      [[ -f "$vm/Windows11.iso" ]] || { echo "Windows11.iso fehlt in $vm" >&2; exit 1; }
      options+=(-nic user,model=e1000e)
    else
      options+=(-nic none)
    fi ;;
  check)
    options=(-accel tcg -cpu max -smp 2 -m 2G -display none -nic none -snapshot -monitor stdio) ;;
  *) echo "Aufruf: $0 [install|start|check]" >&2; exit 2 ;;
esac
if [[ $mode == install || ( $mode == check && -f "$vm/Windows11.iso" ) ]]; then
  options+=(-drive "file=$vm/Windows11.iso,media=cdrom,format=raw,if=ide,index=2,readonly=on" -boot once=d)
fi
mkdir -p "$vm"/{tpm,transfer}
cd "$vm"
exec 9>vm.lock
flock -n 9 || { echo "VM ist schon aktiv." >&2; exit 1; }
if [[ ! -e windows.qcow2 ]]; then
  "$base/bin/qemu-img" create -f qcow2 windows.qcow2 96G
fi
if [[ ! -e vars.fd ]]; then cp "$firmware/OVMF_VARS.4m.fd" vars.fd; fi
installer="$root/src-tauri/target/x86_64-pc-windows-gnu/release/bundle/nsis/Stundenbuch_0.1.0_x64-setup.exe"
if [[ -f "$installer" ]]; then cp "$installer" transfer/Stundenbuch-Setup.exe; fi
bsdtar --format iso9660 -cf transfer.iso -C transfer .
tmp=$(mktemp -d)
if [[ $mode == install && ${STUNDENBUCH_VM_MONITOR:-0} == 1 ]]; then
  options+=(-monitor "unix:$tmp/monitor.sock,server=on,wait=off")
  printf "%s\n" "$tmp" > "$vm/monitor-dir"
fi
if [[ $mode == check ]]; then
  mkdir "$tmp/tpm"
  cp vars.fd "$tmp/vars.fd"
  state="$tmp"
else
  state="$vm"
fi
"$base/bin/swtpm" socket --tpm2 --tpmstate dir="$state/tpm" --ctrl type=unixio,path="$tmp/tpm.sock" --terminate &
tpm=$!
trap 'kill "$tpm" 2>/dev/null || true; wait "$tpm" || true' EXIT
for i in {1..100}; do [[ -S "$tmp/tpm.sock" ]] && break; sleep .05; done
"$base/bin/qemu-system-x86_64" -name Stundenbuch -machine q35,smm=on -L "$base/share/qemu" \
  -drive "if=pflash,unit=0,format=raw,readonly=on,file=$firmware/OVMF_CODE.secboot.4m.fd" \
  -drive "if=pflash,unit=1,format=raw,file=$state/vars.fd" \
  -chardev "socket,id=tpm,path=$tmp/tpm.sock" -tpmdev emulator,id=tpm0,chardev=tpm -device tpm-tis,tpmdev=tpm0 \
  -drive file=windows.qcow2,format=qcow2,if=ide,index=0 \
  -drive "file=transfer.iso,media=cdrom,format=raw,if=ide,index=3,readonly=on" "${options[@]}"
