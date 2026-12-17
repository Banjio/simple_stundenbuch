# Stundenbuch auf diesem Arch-Linux-Rechner testen

Alle Befehle im Projektordner `~/ws/stundenbuch_proto` ausführen. Die Skripte nutzen die auf diesem Rechner eingerichteten Werkzeuge im Benutzerprofil. Die vorhandene Android-Installation unter `/opt` bleibt unverändert. Bei 16 GB Arbeitsspeicher Windows und Android am besten nacheinander starten.

## SVM und KVM prüfen

SVM ist auf diesem Rechner aktiviert. KVM wurde am 17.12.2026 mit Android 36 und dem Windows-11-Setup erfolgreich geprüft. Die folgenden BIOS-Schritte sind nur bei erneuter Deaktivierung nötig.

Der Kernel meldete am 17.12.2026 `SVM disabled (by BIOS) in MSR_VM_CR`. Beim MSI B450 TOMAHAWK MAX mit Ryzen 5 3600 ist SVM eine Einstellung der CPU.

1. Arbeit speichern und Rechner neu starten. Sofort mehrmals **Entf** drücken.
2. Falls der EZ Mode erscheint, mit **F7** in den Advanced Mode wechseln.
3. **OC → CPU Features → SVM Mode** öffnen und **Enabled** wählen.
4. Mit **F10** die Änderung prüfen und bestätigen. Andere Einstellungen unverändert lassen.

Siehe [MSI-Handbuch, insbesondere S. 53–56](https://download-2.msi.com/archive/mnu_exe/mb/B450TOMAHAWKMAX.pdf#page=56).

Nach dem Neustart prüfen.

```bash
cd ~/ws/stundenbuch_proto
source scripts/android-env.sh
emulator -accel-check
ls -l /dev/kvm
```

Der Emulator sollte KVM als nutzbar melden. Falls das Gerät fehlt, bei sichtbarem `svm` in `lscpu` das Modul mit `sudo modprobe kvm_amd` laden. Bei fehlendem Benutzerzugriff die Berechtigungen von /dev/kvm prüfen.

## Linux

`npm start` öffnet die App mit dem eigenen Bestand. Für automatisierte Tests mit separatem Profil stattdessen Folgendes ausführen.

```bash
npm run build
cargo build --locked --manifest-path src-tauri/Cargo.toml
python3 tests/native.py
```

## Windows 11 x64

```bash
./scripts/windows-vm.sh install
```

Beim ersten Start im VM-Fenster eine Taste drücken, wenn die DVD dazu auffordert. Windows einrichten und Lizenzbedingungen selbst prüfen. Die VM verwendet eine eigene dynamisch wachsende 96-GiB-Platte, 5 GiB RAM, 4 virtuelle CPUs, UEFI und ein virtuelles TPM. Der Installationsmodus bietet Netzwerkzugriff über NAT. Nach der Einrichtung Windows herunterfahren. Für den Offline-Test anschließend so starten.

```bash
./scripts/windows-vm.sh start
```

Im Explorer auf dem zweiten virtuellen Datenträger `Stundenbuch-Setup.exe` öffnen. WebView2 wird vorausgesetzt. Den Testablauf im [README](../../README.md#windows-x64) verwenden. Der virtuelle Rechner liegt unter `~/.local/share/stundenbuch/windows`. Die Festplatte, die UEFI-Variablen und den TPM-Ordner zusammen aufbewahren. Die VM-Werkzeuge liegen im Nachbarordner `vm-tools`. Das deutsche [Windows-ISO](https://www.microsoft.com/de-de/software-download/windows11) stammt von Microsoft.

## Android

```bash
./scripts/android-emulator.sh
```

In einem zweiten Terminal prüfen.

```bash
cd ~/ws/stundenbuch_proto
source scripts/android-env.sh
adb devices -l
adb shell getprop sys.boot_completed
```

Der Emulator sollte als `device` erscheinen und die zweite Abfrage `1` liefern. Alternativ ein Android-Gerät mit aktiviertem USB-Debugging anschließen und den eigenen Rechner am Gerät bestätigen. Die APK und die nativen App-Tests stehen noch aus.

Die Umgebung verwendet JDK 21, API 36, NDK 27.3.13750724 und ein virtuelles Pixel 6 mit AOSP x86_64. Für neue Terminals setzt `source scripts/android-env.sh` die passenden Pfade. Das Skript wirkt nur im jeweiligen Terminal.
